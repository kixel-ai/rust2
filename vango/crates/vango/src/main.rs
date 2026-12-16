//! `vango`: build, check, and test Cargo workspaces by driving stock `rustc` through the Vango cache.

mod cache;
mod config;
mod dedup;
mod exec;
mod explain;
mod feature;
mod foreign;
mod harness;
mod layout;
mod link;
mod mir;
mod process;
mod profile;
mod rustc;
mod script;
mod splice;
mod toolchain;
mod unit;

use std::{
	env,
	path::{Path, PathBuf},
	process::ExitCode,
};

use anyhow::{Context, Result};
use clap::{Args, Parser, Subcommand};
use vango_graph::{package, source, workspace};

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
	/// Run a deterministic, relocatable foreign action with exclusively owned outputs.
	Exec(foreign::Action),
	/// Explain the most recent build, check or test in this target directory.
	Explain {
		#[arg(long, required = true)]
		last: bool,
		#[arg(long)]
		json: bool,
		#[arg(long)]
		manifest_path: Option<PathBuf>,
	},
	/// Compile the selected packages' libraries and binaries.
	Build(Common),
	/// Type-check the selected packages' libraries and binaries.
	Check(Common),
	/// Build and run the selected packages' tests.
	Test {
		#[command(flatten)]
		common: Common,
		#[command(flatten)]
		options: Box<harness::Options>,
		/// Run every test binary even after one fails.
		#[arg(long)]
		no_fail_fast: bool,
		/// Build the test binaries without running them.
		#[arg(long)]
		no_run: bool,
		/// Only run tests whose names contain this filter.
		filter: Vec<String>,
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
	/// Print cache causes and the critical path after the command.
	#[arg(long)]
	explain: bool,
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
	/// The daemon's socket or named pipe, by default the user endpoint then an accessible Linux role socket.
	#[arg(long, conflicts_with = "no_cache")]
	socket: Option<PathBuf>,
	/// Build without the Vango cache daemon.
	#[arg(long)]
	no_cache: bool,
	/// Report each action and where its result came from.
	#[arg(short, long)]
	verbose: bool,
}

enum Build {
	Ordinary,
	Pristine(String),
	Instrumented(harness::affected::Instrumentation),
}

/// Everything a command needs after loading the workspace.
pub struct Session {
	build: Build,
	mir: Option<mir::Driver>,
	trace: explain::Trace,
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
	if let Some(code) = vango_exec::trampoline().or_else(link::trampoline) {
		return code;
	}
	#[cfg(unix)]
	let result = if env::args_os().nth(1).is_some_and(|arg| arg == harness::native::HELPER) {
		harness::native::exec().map(|()| ExitCode::SUCCESS)
	} else if env::args_os().nth(1).is_some_and(|arg| arg == "__vango_coverage") {
		let args = [std::ffi::OsString::from("vango"), "test".into()]
			.into_iter()
			.chain(env::args_os().skip(2));
		run(Cli::parse_from(args), true)
	} else {
		run(Cli::parse(), false)
	};
	#[cfg(not(unix))]
	let result = run(Cli::parse(), false);
	match result {
		Ok(code) => code,
		Err(error) => {
			eprintln!("error: {error:#}");
			ExitCode::FAILURE
		}
	}
}

fn run(cli: Cli, producer: bool) -> Result<ExitCode> {
	match cli.command {
		Command::Exec(action) => action.run(),
		Command::Explain {
			manifest_path, json, ..
		} => {
			explain::last(manifest_path, json)?;
			Ok(ExitCode::SUCCESS)
		}
		Command::Build(common) => build(common, UnitCommand::Build),
		Command::Check(common) => build(common, UnitCommand::Check),
		Command::Test {
			common,
			mut options,
			no_fail_fast,
			no_run,
			filter,
			args,
		} => {
			anyhow::ensure!(
				options.vm.enabled() || filter.len() <= 1,
				"pass additional native test filters after --"
			);
			let args: Vec<_> = filter.into_iter().chain(args).collect();
			if producer {
				anyhow::ensure!(
					options.can_index() && !common.no_cache && !no_run && args.is_empty(),
					"coverage producer requires a complete native test run with vangod"
				);
			}
			options.vm.select(&args)?;
			if options.cross {
				return harness::cross();
			}
			let mut session = load(&common, UnitCommand::Test, Some(&options))?;
			options.compile(&session)?;
			if !no_run && session.mir.is_none() {
				// Only the platforms tests run on can need a runner; a proc macro's tests run on the host.
				for &root in &session.graph.roots {
					let unit = &session.graph.units[root];
					if matches!(unit.mode, unit::Mode::Test | unit::Mode::Doctest) {
						let platform = session.toolchain.platform(unit.kind);
						session.config.runner(&platform.triple, &platform.cfg)?;
					}
				}
			}
			if producer {
				session.build = Build::Pristine(harness::affected::clean(&session)?);
			}
			let result = exec::run(&session, &common).and_then(|outputs| {
				if no_run || session.mir.is_some() {
					return Ok(ExitCode::SUCCESS);
				}
				let paired = if producer {
					Some(harness::affected::build(&mut session, &common, &outputs)?)
				} else {
					None
				};
				harness::run(&session, &outputs, &args, no_fail_fast, &options, paired.as_ref())
			});
			session.trace.publish(
				&session,
				UnitCommand::Test,
				!result.as_ref().is_ok_and(|code| *code == ExitCode::SUCCESS),
				common.explain,
			);
			result
		}
		Command::Units { common, of } => {
			let command = match of.as_str() {
				"build" => UnitCommand::Build,
				"check" => UnitCommand::Check,
				"test" => UnitCommand::Test,
				of => anyhow::bail!("unknown command `{of}`"),
			};
			anyhow::ensure!(!common.explain, "--explain requires build, check or test");
			let session = load(&common, command, None)?;
			println!("{}", serde_json::to_string(&exec::unit_graph(&session))?);
			Ok(ExitCode::SUCCESS)
		}
		Command::Lint { fix, dirs } => {
			let dirs = if dirs.is_empty() {
				vec![PathBuf::from(".")]
			} else {
				dirs
			};
			let clean = vango_graph::lint::run(&dirs, fix)?;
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
	let session = load(&common, command, None)?;
	let result = exec::run(&session, &common);
	session
		.trace
		.publish(&session, command, result.is_err(), common.explain);
	result.map(|_| ExitCode::SUCCESS)
}

fn load(common: &Common, command: UnitCommand, options: Option<&harness::Options>) -> Result<Session> {
	let cwd = env::current_dir()?;
	let mut config = Config::load(&cwd)?;
	if let Some(options) = options {
		config.deny_warnings |= options.deny_warnings;
		if options.clippy {
			config.lint_driver.get_or_insert_with(|| "clippy-driver".into());
		}
	}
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
		if options.is_some_and(|options| options.clippy) {
			anyhow::bail!("--clippy cannot run on profile `{name}`, which builds as `release`; omit --clippy");
		}
		anyhow::bail!(
			"vango does not run `RUSTC_WORKSPACE_WRAPPER` on profile `{name}`, which builds as `release`; unset it for release builds"
		);
	}
	let target = config::select_target(common.target.as_deref(), &config.target)?.map(str::to_owned);
	let mir = options
		.filter(|o| o.vm.enabled())
		.map(|o| mir::Driver::find(&o.vm, &mut config))
		.transpose()?;
	let mut toolchain = Toolchain::probe(
		&config,
		&workspace.root,
		if mir.is_some() {
			Some("host-tuple")
		} else {
			target.as_deref()
		},
	)?;
	if let Some(driver) = &mir {
		anyhow::ensure!(
			target
				.as_deref()
				.is_none_or(|t| t == "host-tuple" || t == toolchain.host.triple),
			"MIR tests require the host target"
		);
		driver.configure(&mut toolchain)?;
	}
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
			mir: mir.is_some(),
			// Cargo's own switch, which takes effect only where rustc accepts `-Z` flags.
			abort_tests: config.panic_abort_tests && toolchain.unstable,
			overlay,
		};
		unit::build(&workspace, &resolved, &profiles, &options, &roots)
	};
	let mut graph = build(&Default::default())?;
	let driver = if mir.is_some() {
		anyhow::ensure!(!graph.roots.is_empty(), "no library unit tests selected for the MIR VM");
		None
	} else {
		dedup::Driver::find(&toolchain)?
	};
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
	// The explicit host target gives build scripts different flags and paths.
	// Keep their fingerprints warm when alternating native and VM tests.
	let profile_dir = if mir.is_some() {
		format!("mir-{profile_dir}")
	} else {
		profile_dir
	};
	let jobs = match common.jobs.map(std::num::NonZeroUsize::get).or(config.jobs) {
		Some(jobs) => jobs,
		None => std::thread::available_parallelism()?.get(),
	};
	Ok(Session {
		build: Build::Ordinary,
		mir,
		trace: explain::Trace::new(&graph),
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
