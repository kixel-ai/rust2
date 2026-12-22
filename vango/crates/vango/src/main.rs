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
mod message;
mod mir;
mod process;
mod profile;
mod rustc;
mod script;
mod splice;
mod targets;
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
	package::PackageId,
	profile::Profiles,
	toolchain::Toolchain,
	unit::{Command as UnitCommand, Graph},
	workspace::Workspace,
};
use harness::affected::Collection;

#[derive(Parser)]
#[command(version, about)]
struct Cli {
	#[command(subcommand)]
	command: Command,
}

#[derive(clap::Args)]
struct Lints {
	/// Compile without clippy-driver.
	#[arg(long)]
	no_clippy: bool,
	/// Report workspace warnings without failing the build.
	#[arg(long)]
	allow_warnings: bool,
}

enum Policy<'a> {
	Configured,
	Build { allow_warnings: bool },
	Check(&'a Lints),
	Test(&'a harness::Options),
}

#[derive(Subcommand)]
enum Command {
	/// Run a deterministic, relocatable foreign action with exclusively owned outputs.
	Exec(foreign::Action),
	/// Explain the most recent build, check or test in this target directory.
	Explain {
		#[arg(long)]
		target_dir: Option<PathBuf>,
		#[arg(long)]
		json: bool,
		#[arg(long)]
		manifest_path: Option<PathBuf>,
	},
	/// Compile the selected packages' libraries and binaries.
	Build {
		#[command(flatten)]
		common: Common,
		/// Report workspace warnings without failing the build.
		#[arg(long)]
		allow_warnings: bool,
	},
	/// Type-check the selected packages' libraries and binaries.
	Check {
		#[command(flatten)]
		common: Common,
		#[command(flatten)]
		lints: Lints,
	},
	/// Run a binary or example.
	Run {
		#[command(flatten)]
		common: Common,
		#[arg(trailing_var_arg = true)]
		args: Vec<std::ffi::OsString>,
	},
	/// Build and run benchmarks sequentially.
	Bench {
		#[command(flatten)]
		common: Common,
		#[arg(long)]
		no_run: bool,
		/// Only run benchmarks whose names contain this filter.
		filter: Option<std::ffi::OsString>,
		#[arg(last = true)]
		args: Vec<std::ffi::OsString>,
	},
	/// Build and run the selected packages' tests.
	Test {
		#[command(flatten)]
		common: Common,
		#[command(flatten)]
		options: Box<harness::Options>,
		/// Stop after the first failing test binary.
		#[arg(long)]
		fail_fast: bool,
		/// Build the test binaries without running them.
		#[arg(long, conflicts_with = "doc")]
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
		/// The command whose graph to print.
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
	/// Render diagnostics using Cargo's message protocol.
	#[arg(long, value_enum, value_delimiter = ',')]
	message_format: Vec<message::OptionName>,
	#[command(flatten)]
	targets: targets::Targets,
	#[arg(long, requires = "workspace", value_name = "SPEC")]
	exclude: Vec<String>,
	#[arg(long)]
	target_dir: Option<PathBuf>,
	#[arg(long)]
	keep_going: bool,
	#[arg(long)]
	frozen: bool,
	#[arg(long)]
	offline: bool,
	#[arg(long)]
	locked: bool,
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
	keep_going: bool,
	command: UnitCommand,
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
	message_format: message::Format,
}

fn main() -> ExitCode {
	if let Some(code) = vango_exec::trampoline().or_else(link::trampoline) {
		return code;
	}
	#[cfg(unix)]
	let result = if env::args_os().nth(1).is_some_and(|arg| arg == harness::native::HELPER) {
		harness::native::exec().map(|()| ExitCode::SUCCESS)
	} else if let Some(collection) = env::args_os().nth(1).and_then(|name| match name.to_str()? {
		"__vango_coverage" => Some(Collection::Clean),
		"__vango_dirty" => Some(Collection::Dirty),
		"__vango_oracle" => Some(Collection::Oracle),
		_ => None,
	}) {
		let args = [std::ffi::OsString::from("vango"), "test".into()]
			.into_iter()
			.chain(env::args_os().skip(2));
		run(Cli::parse_from(args), Some(collection))
	} else {
		run(Cli::parse(), None)
	};
	#[cfg(not(unix))]
	let result = run(Cli::parse(), None);
	match result {
		Ok(code) => code,
		Err(error) => {
			eprintln!("error: {error:#}");
			ExitCode::FAILURE
		}
	}
}

fn run(cli: Cli, collection: Option<Collection>) -> Result<ExitCode> {
	match cli.command {
		Command::Exec(action) => action.run(),
		Command::Explain {
			manifest_path,
			json,
			target_dir,
		} => {
			explain::last(manifest_path, target_dir, json)?;
			Ok(ExitCode::SUCCESS)
		}
		Command::Build { common, allow_warnings } => {
			execute(common, UnitCommand::Build, Policy::Build { allow_warnings }, None)
		}
		Command::Check { common, lints } => execute(common, UnitCommand::Check, Policy::Check(&lints), None),
		Command::Run { common, args } => execute(common, UnitCommand::Run, Policy::Configured, Some(args)),
		Command::Bench {
			common,
			no_run,
			filter,
			args,
		} => execute(
			common,
			UnitCommand::Bench,
			Policy::Configured,
			(!no_run).then(|| filter.into_iter().chain(args).collect()),
		),
		Command::Test {
			common,
			mut options,
			fail_fast,
			no_run,
			filter,
			args,
		} => {
			anyhow::ensure!(
				!(options.vm.enabled() && !common.message_format.is_empty()),
				"--message-format is unsupported with --mir"
			);
			anyhow::ensure!(
				options.vm.enabled() || filter.len() <= 1,
				"pass additional native test filters after --"
			);
			let args: Vec<_> = filter.into_iter().chain(args).collect();
			if collection.is_some() {
				anyhow::ensure!(
					options.can_index() && !common.no_cache && !no_run && args.is_empty(),
					"coverage producer requires a complete native test run with vangod"
				);
			}
			options.vm.select(&args)?;
			if options.cross {
				return harness::cross(&options.lints, fail_fast);
			}
			let mut session = load(&common, UnitCommand::Test, Policy::Test(&options))?;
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
			let result = (|| {
				let ordinary = match collection {
					Some(Collection::Dirty) => None,
					_ => {
						match collection {
							Some(Collection::Clean) => {
								session.build = Build::Pristine(harness::affected::clean(&session)?)
							}
							_ => {}
						}
						Some(exec::run(&session, &common)?)
					}
				};
				if no_run || session.mir.is_some() {
					return Ok(ExitCode::SUCCESS);
				}
				let paired = collection
					.map(|kind| harness::affected::build(&mut session, &common, ordinary.as_ref(), &options, kind))
					.transpose()?;
				let outputs = ordinary.as_ref().unwrap_or_else(|| &paired.as_ref().unwrap().outputs);
				harness::run(&session, outputs, &args, fail_fast, &options, paired.as_ref())
			})();
			session.trace.publish(
				&session,
				UnitCommand::Test,
				!result.as_ref().is_ok_and(|code| *code == ExitCode::SUCCESS),
				common.explain,
			);
			result
		}
		Command::Units { common, of } => {
			anyhow::ensure!(
				common.message_format.is_empty(),
				"--message-format is unsupported with `units`"
			);
			let command = match of.as_str() {
				"build" => UnitCommand::Build,
				"check" => UnitCommand::Check,
				"test" => UnitCommand::Test,
				"run" => UnitCommand::Run,
				"bench" => UnitCommand::Bench,
				of => anyhow::bail!("unknown command `{of}`"),
			};
			anyhow::ensure!(!common.explain, "--explain requires executing a build");
			let session = load(&common, command, Policy::Configured)?;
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

fn execute(
	common: Common,
	command: UnitCommand,
	policy: Policy<'_>,
	args: Option<Vec<std::ffi::OsString>>,
) -> Result<ExitCode> {
	let session = load(&common, command, policy)?;
	let result = exec::run(&session, &common).and_then(|outputs| match args {
		Some(args) => harness::direct(&session, outputs, &args),
		None => Ok(ExitCode::SUCCESS),
	});
	session.trace.publish(
		&session,
		command,
		!result.as_ref().is_ok_and(|code| *code == ExitCode::SUCCESS),
		common.explain,
	);
	result
}

fn load(common: &Common, command: UnitCommand, policy: Policy<'_>) -> Result<Session> {
	let message_format = message::Format::parse(&common.message_format)?;
	let cwd = env::current_dir()?;
	let mut config = Config::load(&cwd)?;
	if let Some(dir) = &common.target_dir {
		config.target_dir = Some(cwd.join(dir));
	}
	let read = || Workspace::load(common.manifest_path.as_deref(), &cwd, &config.sources);
	let workspace = match read() {
		Err(error)
			if !common.offline
				&& !common.frozen
				&& error
					.downcast_ref::<source::Missing>()
					.is_some_and(|missing| !common.locked || matches!(missing, source::Missing::Package)) =>
		{
			let mut cargo = std::process::Command::new(env::var_os("CARGO").unwrap_or_else(|| "cargo".into()));
			cargo.arg("fetch");
			if common.locked {
				cargo.arg("--locked");
			}
			if let Some(path) = &common.manifest_path {
				cargo.arg("--manifest-path").arg(path);
			}
			let status = cargo.status().context("running cargo fetch")?;
			anyhow::ensure!(status.success(), "cargo fetch failed with {status}");
			read()?
		}
		result => result?,
	};
	let profiles = Profiles::new(&workspace.profiles, &config.profiles, config.incremental)?;
	let requested = if common.release {
		Some("release")
	} else if command == UnitCommand::Bench && common.profile.is_none() {
		Some("bench")
	} else {
		common.profile.as_deref()
	};
	let vm = match policy {
		Policy::Test(options) if options.vm.enabled() => Some(&options.vm),
		_ => None,
	};
	// clippy-driver disables MIR optimizations, even for profiles derived from release.
	let release = requested
		.map(|name| profiles.inherits_release(name))
		.transpose()?
		.unwrap_or(false);
	match policy {
		Policy::Check(lints) | Policy::Test(harness::Options { lints, .. }) => {
			config.deny_warnings = !lints.allow_warnings;
			if lints.no_clippy || release || vm.is_some() {
				config.lint_driver = None;
				if !lints.no_clippy {
					let reason = if vm.is_some() { "--mir" } else { "release profile" };
					eprintln!("vango: skipping clippy-driver for {reason}");
				}
			} else {
				config.lint_driver.get_or_insert_with(|| "clippy-driver".into());
			}
		}
		Policy::Build { allow_warnings } => config.deny_warnings = !allow_warnings,
		Policy::Configured => {}
	}
	if let Some(name) = requested
		&& release
		&& config.lint_driver.is_some()
	{
		anyhow::bail!(
			"vango does not run `RUSTC_WORKSPACE_WRAPPER` on profile `{name}`, which builds as `release`; unset it for release builds"
		);
	}
	let target = config::select_target(common.target.as_deref(), &config.target)?.map(str::to_owned);
	let mir = vm.map(|vm| mir::Driver::find(vm, &mut config)).transpose()?;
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
	let requests = common.targets.requests(command, &workspace, &roots, mir.is_some())?;
	let features = feature::Request {
		features: common.features.clone(),
		all_features: common.all_features,
		no_default_features: common.no_default_features,
	};
	let resolved = feature::resolve(
		&workspace,
		&toolchain.host,
		toolchain.platform(unit::CompileKind::Target),
		&roots,
		&features,
		requests.iter().any(|r| r.mode.dev(r.target)),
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
		unit::build(&workspace, &resolved, &profiles, &options, &requests)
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
		command,
		keep_going: common.keep_going,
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
		message_format,
	})
}

/// Packages to build: `-p`, `--workspace`, the member containing `cwd`, or the default members.
fn select(workspace: &Workspace, common: &Common, cwd: &Path) -> Result<Vec<PackageId>> {
	if common.workspace {
		let mut exclude = std::collections::HashSet::new();
		for spec in &common.exclude {
			if spec.contains(['*', '?', '[']) {
				let pattern =
					glob::Pattern::new(spec).with_context(|| format!("invalid --exclude pattern `{spec}`"))?;
				exclude.extend(
					workspace
						.members
						.iter()
						.filter(|id| pattern.matches(&workspace.package(id).name))
						.cloned(),
				);
			} else {
				exclude.extend(workspace.select(std::slice::from_ref(spec))?);
			}
		}
		let selected: Vec<_> = workspace
			.members
			.iter()
			.filter(|id| !exclude.contains(*id))
			.cloned()
			.collect();
		anyhow::ensure!(!selected.is_empty(), "all workspace members excluded");
		return Ok(selected);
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
