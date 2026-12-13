//! `vango`: build, check, and test Cargo workspaces by driving stock `rustc` through the Vango cache.

mod cache;
mod config;
mod dedup;
mod exec;
mod feature;
mod harness;
mod layout;
mod link;
mod process;
mod profile;
mod rustc;
mod script;
mod toolchain;
mod unit;
mod workspace;

use std::{
	env,
	path::{Path, PathBuf},
	process::ExitCode,
};

use anyhow::{Context, Result};
use clap::{Args, Parser, Subcommand};
use vango_graph::{discover, lock, manifest, package, source};

use crate::{
	config::Config,
	feature::Request,
	package::PackageId,
	profile::Profiles,
	toolchain::Toolchain,
	unit::{Command as UnitCommand, Graph},
	workspace::Workspace,
};

#[derive(Parser)]
#[command(version, about)]
struct Cli {
	#[command(subcommand)]
	command: Command,
}

#[derive(Subcommand)]
enum Command {
	/// Compile the selected packages' libraries and binaries.
	Build(Common),
	/// Type-check the selected packages' libraries and binaries.
	Check(Common),
	/// Build and run the selected packages' tests.
	Test {
		#[command(flatten)]
		common: Common,
		/// Run every test binary even after one fails.
		#[arg(long)]
		no_fail_fast: bool,
		/// Build the test binaries without running them.
		#[arg(long)]
		no_run: bool,
		/// Only run tests whose names contain this filter.
		filter: Option<String>,
		/// Arguments passed to each test binary.
		#[arg(last = true)]
		args: Vec<String>,
	},
	/// Print the action graph a command would build as JSON, in Cargo's `--unit-graph` shape.
	Units {
		#[command(flatten)]
		common: Common,
		/// The command whose graph to print: `build`, `check`, or `test`.
		#[arg(long, default_value = "build")]
		of: String,
	},
	/// Check each workspace's manifests against its sources and `Cargo.lock` in one pass: sorting as
	/// `cargo sort --no-format` orders it, unused and misplaced dependencies as `cargo shear` finds
	/// them, and path and publish boundaries. Exits 1 when anything remains.
	Lint {
		/// Sort manifests, remove unused dependencies, and move misplaced ones to dev-dependencies.
		#[arg(long)]
		fix: bool,
		/// Each workspace's directory, by default the current one's workspace.
		dirs: Vec<PathBuf>,
	},
	/// Print the package graph vango read, in the shape of `cargo metadata`.
	Metadata {
		/// The workspace or package manifest to read.
		#[arg(long)]
		manifest_path: Option<PathBuf>,
	},
}

#[derive(Args)]
struct Common {
	/// Build only these workspace members.
	#[arg(short, long = "package")]
	packages: Vec<String>,
	/// Build every workspace member.
	#[arg(long)]
	workspace: bool,
	/// Use the release profile.
	#[arg(short, long)]
	release: bool,
	/// Use this profile, such as a `[profile.<name>]` that inherits `dev` or `release`.
	#[arg(long, value_name = "NAME", value_parser = Profiles::validate_name, conflicts_with = "release")]
	profile: Option<String>,
	/// Features to enable on the selected packages.
	#[arg(short = 'F', long)]
	features: Vec<String>,
	#[arg(long)]
	all_features: bool,
	#[arg(long)]
	no_default_features: bool,
	/// Cross-compile for this target triple, overriding `build.target`.
	#[arg(long)]
	target: Option<String>,
	/// The workspace or package manifest to build.
	#[arg(long)]
	manifest_path: Option<PathBuf>,
	/// Concurrent actions, by default the available parallelism.
	#[arg(short, long)]
	jobs: Option<std::num::NonZeroUsize>,
	/// The daemon's socket or named pipe, by default the single-user endpoint.
	#[arg(long, conflicts_with = "no_cache")]
	socket: Option<PathBuf>,
	/// Build without the Vango cache daemon.
	#[arg(long)]
	no_cache: bool,
	/// Report each action and where its result came from.
	#[arg(short, long)]
	verbose: bool,
}

/// Everything a command needs after loading the workspace.
pub struct Session {
	pub workspace: Workspace,
	pub config: Config,
	pub toolchain: Toolchain,
	/// The driver that compiles libraries' unit tests over the libraries, when one matches the toolchain.
	pub driver: Option<dedup::Driver>,
	pub graph: Graph,
	pub profile_dir: String,
	pub jobs: usize,
	pub verbose: bool,
}

fn main() -> ExitCode {
	if let Some(code) = link::trampoline() {
		return code;
	}
	match run(Cli::parse()) {
		Ok(code) => code,
		Err(error) => {
			eprintln!("error: {error:#}");
			ExitCode::FAILURE
		}
	}
}

fn run(cli: Cli) -> Result<ExitCode> {
	match cli.command {
		Command::Build(common) => build(common, UnitCommand::Build),
		Command::Check(common) => build(common, UnitCommand::Check),
		Command::Test {
			common,
			no_fail_fast,
			no_run,
			filter,
			args,
		} => {
			let session = load(&common, UnitCommand::Test)?;
			if !no_run {
				// Only the platforms tests run on can need a runner; a proc macro's tests run on the host.
				for &root in &session.graph.roots {
					let unit = &session.graph.units[root];
					if matches!(unit.mode, unit::Mode::Test | unit::Mode::Doctest) {
						let platform = session.toolchain.platform(unit.kind);
						session.config.validate_runner(&platform.triple, &platform.cfg)?;
					}
				}
			}
			let outputs = exec::run(&session, &common)?;
			if no_run {
				return Ok(ExitCode::SUCCESS);
			}
			let mut args = args;
			if let Some(filter) = filter {
				args.insert(0, filter);
			}
			harness::run(&session, &outputs, &args, no_fail_fast)
		}
		Command::Units { common, of } => {
			let command = match of.as_str() {
				"build" => UnitCommand::Build,
				"check" => UnitCommand::Check,
				"test" => UnitCommand::Test,
				of => anyhow::bail!("unknown command `{of}`"),
			};
			let session = load(&common, command)?;
			println!("{}", serde_json::to_string(&exec::unit_graph(&session))?);
			Ok(ExitCode::SUCCESS)
		}
		Command::Lint { fix, dirs } => {
			let dirs = if dirs.is_empty() {
				vec![PathBuf::from(".")]
			} else {
				dirs
			};
			// The configuration names the registries a declaration may name.
			let config = Config::load(&env::current_dir()?)?;
			let clean = vango_graph::lint::run(&dirs, fix, &config.sources)?;
			Ok(if clean { ExitCode::SUCCESS } else { ExitCode::FAILURE })
		}
		Command::Metadata { manifest_path } => {
			let cwd = env::current_dir()?;
			// The configuration says where packages come from, and refuses tables vango cannot honor.
			let config = Config::load(&cwd)?;
			let workspace = Workspace::load(manifest_path.as_deref(), &cwd, &config.sources)?;
			println!("{}", serde_json::to_string(&workspace.metadata())?);
			Ok(ExitCode::SUCCESS)
		}
	}
}

fn build(common: Common, command: UnitCommand) -> Result<ExitCode> {
	let session = load(&common, command)?;
	exec::run(&session, &common)?;
	Ok(ExitCode::SUCCESS)
}

fn load(common: &Common, command: UnitCommand) -> Result<Session> {
	let cwd = env::current_dir()?;
	let config = Config::load(&cwd)?;
	let workspace = Workspace::load(common.manifest_path.as_deref(), &cwd, &config.sources)?;
	let profiles = Profiles::new(&workspace.profiles, &config.profiles, config.incremental)?;
	let requested = if common.release {
		Some("release")
	} else {
		common.profile.as_deref()
	};
	// clippy-driver turns off MIR optimizations, so a release build through it is not a release build.
	if let Some(name) = requested
		&& config.lint_driver.is_some()
		&& profiles.inherits_release(name)?
	{
		anyhow::bail!(
			"vango does not run `RUSTC_WORKSPACE_WRAPPER` on profile `{name}`, which builds as `release`; unset it for release builds"
		);
	}
	let target = config::select_target(common.target.as_deref(), &config.target)?;
	let toolchain = Toolchain::probe(&config, &workspace.root, target)?;
	let roots = select(&workspace, common, &cwd)?;
	let request = Request {
		features: common.features.clone(),
		all_features: common.all_features,
		no_default_features: common.no_default_features,
	};
	let resolved = feature::resolve(
		&workspace,
		&toolchain.host,
		toolchain.platform(unit::CompileKind::Target),
		&roots,
		&request,
		command == UnitCommand::Test,
	)?;
	let build = |overlay: &std::collections::HashSet<crate::package::PackageId>| {
		let options = unit::Options {
			command,
			profile: requested,
			cross: toolchain.target.is_some(),
			// Cargo's own switch, which takes effect only where rustc accepts `-Z` flags.
			abort_tests: config.panic_abort_tests && toolchain.unstable,
			overlay,
		};
		unit::build(&workspace, &resolved, &profiles, &options, &roots)
	};
	let mut graph = build(&Default::default())?;
	let driver = dedup::Driver::find(&toolchain)?;
	if driver.is_some() {
		let overlay = dedup::overlays(&workspace, &graph);
		if !overlay.is_empty() {
			graph = build(&overlay)?;
		}
	}
	let profile_dir = graph
		.units
		.first()
		.map(|u| Profiles::dir_name(&u.profile.name).to_owned())
		.unwrap_or_else(|| "debug".into());
	let jobs = match common.jobs.map(std::num::NonZeroUsize::get).or(config.jobs) {
		Some(jobs) => jobs,
		None => std::thread::available_parallelism()?.get(),
	};
	Ok(Session {
		workspace,
		config,
		toolchain,
		driver,
		graph,
		profile_dir,
		jobs,
		verbose: common.verbose,
	})
}

/// Packages to build: `-p`, `--workspace`, the member containing `cwd`, or the default members.
fn select(workspace: &Workspace, common: &Common, cwd: &Path) -> Result<Vec<PackageId>> {
	if common.workspace {
		return Ok(workspace.members.clone());
	}
	if !common.packages.is_empty() {
		return workspace.select(&common.packages);
	}
	let manifest = match &common.manifest_path {
		Some(path) => Some(std::fs::canonicalize(path).context("finding --manifest-path")?),
		None => cwd
			.ancestors()
			.map(|dir| dir.join("Cargo.toml"))
			.find(|path| path.is_file()),
	};
	if let Some(manifest) = manifest
		&& let Some(id) = workspace
			.members
			.iter()
			.find(|id| workspace.package(id).manifest_path == manifest)
	{
		return Ok(vec![id.clone()]);
	}
	Ok(workspace.default_members.clone())
}
