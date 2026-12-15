//! Run built test binaries and doctests in Cargo's order and environment.

mod batch;
#[cfg(unix)]
pub(crate) mod native;
mod report;
#[cfg(target_os = "linux")]
mod sandbox;
mod verdict;

use std::{
	env,
	ffi::OsString,
	path::PathBuf,
	process::{Command, ExitCode},
	time::{Duration, Instant},
};

use anyhow::{Context, Result};
use vango_cache::{Mounts, telemetry::Outcome};

use crate::{
	Session,
	exec::Outputs,
	link,
	package::TargetKind,
	rustc::{self, DepView, Invocation},
	unit::{Mode, Unit},
};

use report::Suite;

#[derive(clap::Args)]
pub struct Options {
	/// Delegate the build and execution to cross with a container init process.
	#[arg(long,conflicts_with_all=["socket","explain","clippy","deny_warnings","junit","timeout"])]
	pub cross: bool,
	/// Run native Linux tests without filesystem and network isolation.
	#[arg(long)]
	no_sandbox: bool,
	/// Allow host clocks, randomness and timed waits.
	#[arg(long)]
	real_time: bool,
	/// Limit time to the first libtest completion (including startup), between
	/// observed completions (including setup), and from the last to exit.
	/// Custom harnesses and doctest runs each get one interval.
	#[arg(long, default_value = "60s", value_parser = duration)]
	timeout: Duration,
	/// Write JUnit XML to this file.
	#[arg(long)]
	junit: Option<PathBuf>,
	/// Lint workspace crates through clippy-driver.
	#[arg(long)]
	pub clippy: bool,
	/// Fail the build on warnings.
	#[arg(long)]
	pub deny_warnings: bool,
}

fn duration(text: &str) -> Result<Duration> {
	let duration = [("ms", 1), ("s", 1000), ("m", 60000)]
		.into_iter()
		.find_map(|(suffix, scale)| text.strip_suffix(suffix)?.parse::<u64>().ok()?.checked_mul(scale))
		.map(Duration::from_millis)
		.filter(|d| !d.is_zero() && Instant::now().checked_add(*d).is_some())
		.context("expected a positive timeout such as 500ms, 60s or 5m")?;
	Ok(duration)
}

pub fn run(
	session: &Session,
	outputs: &Outputs,
	args: &[String],
	no_fail_fast: bool,
	options: &Options,
) -> Result<ExitCode> {
	let graph = &session.graph;
	let mut roots: Vec<usize> = graph
		.roots
		.iter()
		.copied()
		.filter(|r| matches!(graph.units[*r].mode, Mode::Test | Mode::Doctest))
		.collect();
	roots.sort_by_key(|r| {
		let unit = &graph.units[*r];
		let package = session.workspace.package(&unit.package);
		(package.name.to_string(), order(unit), unit.target.name.clone())
	});
	let mut suites = Vec::new();
	let mut failed = false;
	let mut error = None;
	for root in roots {
		let unit = &graph.units[root];
		let doc = unit.mode == Mode::Doctest;
		let package = session.workspace.package(&unit.package);
		let mut name = package.name.clone();
		if doc {
			name.push_str("::doctests");
		} else if !crate::unit::is_lib(&unit.target) {
			name.push_str(&format!("::{}", unit.target.name));
		}
		if suites.iter().any(|s: &Suite| s.name == name) {
			name.push_str(&format!("::{root}"));
		}
		let mut action = crate::explain::Action::test(session, root, doc);
		let result = run_one(session, outputs, root, args, options, &mut action);
		let success = result.as_ref().is_ok_and(|run| run.success());
		if let Ok(run) = &result {
			action.cpu(run.cpu);
		}
		action.finish(session, if success { Outcome::Bypassed } else { Outcome::Failed });
		let run = match result {
			Ok(run) => run,
			Err(e) => {
				error = Some(e);
				break;
			}
		};
		if !success {
			failed = true;
			eprintln!("error: test `{name}` failed with {}", run.reason());
		}
		suites.push(Suite { name, cases: run.cases });
		if failed && !no_fail_fast {
			break;
		}
	}
	outputs.cache.drain()?;
	if let Some(path) = &options.junit {
		report::write(path, &suites)?;
	}
	if let Some(error) = error {
		return Err(error);
	}
	Ok(if failed { ExitCode::FAILURE } else { ExitCode::SUCCESS })
}

struct Launch<'a> {
	verdict: Option<verdict::Target<'a>>,
	runner: &'a [String],
	#[cfg(unix)]
	target_tmp: PathBuf,
	workspace: Option<&'a std::path::Path>,
	library: Option<tempfile::TempDir>,
	invocation: Invocation,
	libraries: OsString,
	mounts: Option<&'a Mounts>,
	timeout: Duration,
}

impl Launch<'_> {
	fn command(&self, batch: &std::path::Path) -> Result<Command> {
		let mut command = if let Some((program, args)) = self.runner.split_first() {
			let mut cmd = Command::new(program);
			cmd.args(args).arg(&self.invocation.program);
			cmd
		} else if self.workspace.is_some() || self.library.is_some() {
			#[cfg(unix)]
			{
				let mut cmd = Command::new(env::current_exe()?);
				cmd.arg(native::HELPER)
					.arg(batch)
					.arg(&self.target_tmp)
					.arg(self.workspace.unwrap_or(std::path::Path::new("")))
					.arg(
						self.library
							.as_ref()
							.map(|dir| dir.path().join("preload"))
							.unwrap_or_default(),
					)
					.arg(&self.invocation.program);
				cmd
			}
			#[cfg(not(unix))]
			unreachable!()
		} else {
			Command::new(&self.invocation.program)
		};
		command
			.current_dir(&self.invocation.cwd)
			.envs(&self.invocation.env)
			.env_remove("VANGO_SUMMARY_DIR")
			.env(library_path_var(), &self.libraries);
		#[cfg(unix)]
		{
			for key in ["VANGO_TEST_SEED", "VANGO_TEST_WARP", "VANGO_TEST_LOADED_FD"] {
				command.env_remove(key);
			}
			if self.workspace.is_some() {
				let tmp = batch.join("tmp");
				std::fs::create_dir(&tmp)?;
				for key in env::vars_os()
					.map(|(k, _)| k)
					.chain(self.invocation.env.keys().map(OsString::from))
					.filter(|k| native::ephemeral(k))
				{
					command.env_remove(key);
				}
				for key in ["TMPDIR", "TEMP", "TMP", "HOME"] {
					command.env(key, &tmp);
				}
			}
		}
		Ok(command)
	}

	fn execute(
		&self,
		command: Command,
		batch: &std::path::Path,
		capture: Option<vango_cache::Capture<'_>>,
		trace: Option<&mut Option<vango_cache::Reads>>,
	) -> Result<(vango_cache::Timed, Duration)> {
		let result = vango_cache::timed(command, self.mounts, self.timeout, capture, trace).with_context(|| {
			if self.runner.is_empty() {
				format!("running {}", self.invocation.program.display())
			} else {
				format!("launching test runner {:?}", self.runner)
			}
		})?;
		if self.library.is_some() && matches!(result.0,vango_cache::Timed::Exited(status) if status.success()) {
			anyhow::ensure!(
				std::fs::read(batch.join("loaded")).is_ok_and(|v| v == b"1"),
				"test did not load the deterministic preload, pass --real-time for static executables"
			);
		}
		Ok(result)
	}
}

fn run_one(
	session: &Session,
	outputs: &Outputs,
	root: usize,
	args: &[String],
	options: &Options,
	action: &mut crate::explain::Action,
) -> Result<batch::Run> {
	let unit = &session.graph.units[root];
	let deps = views(session, outputs, unit);
	let doc = unit.mode == Mode::Doctest;
	let (invocation, mounts) = if doc {
		eprintln!("   Doc-tests {}", unit.target.name.replace('-', "_"));
		let mounts = outputs
			.mounts
			.as_ref()
			.filter(|_| crate::exec::mountable(session, unit));
		(
			rustc::doctest(session, &outputs.layouts, unit, &deps, args, mounts)?,
			mounts,
		)
	} else {
		let launch = outputs
			.tests
			.iter()
			.find(|l| l.unit == root)
			.context("the test has no executable")?;
		let exe = &launch.executable;
		let package = session.workspace.package(&unit.package);
		// Cargo's header: the path under the package, and `unittests` for a target that is not
		// itself a test or bench file. `bench/build/vango-parity.py` compares these lines.
		let package_dir = package.manifest_path.parent().context("manifest has no directory")?;
		let src = &unit.target.src_path;
		let kind = if unit
			.target
			.kind
			.iter()
			.any(|k| matches!(k, TargetKind::Test | TargetKind::Bench))
		{
			""
		} else {
			"unittests "
		};
		eprintln!(
			"     Running {kind}{} ({})",
			src.strip_prefix(package_dir).unwrap_or(src).display(),
			exe.display()
		);
		let mounts = if launch.mounted {
			Some(outputs.mounts.as_ref().context("missing test mounts")?)
		} else {
			None
		};
		let mut env = rustc::runtime_env(session, package, unit, &deps)?;
		if let Some(mounts) = mounts {
			rustc::mount_env(&mut env, mounts)?;
		}
		if let Some(id) = &launch.test_id {
			env.insert(link::TEST_ID.into(), id.clone());
		}
		(
			Invocation {
				program: mounts.map_or_else(|| exe.clone(), |m| m.guest(exe)),
				cwd: package_dir.to_owned(),
				args: args.to_vec(),
				env,
				removed: &[],
			},
			mounts,
		)
	};
	action.command(&session.trace, &invocation, vec![], if doc { &deps } else { &[] }, None)?;
	let platform = session.toolchain.platform(unit.kind);
	let runner = if doc {
		&[][..]
	} else {
		session.config.runner(&platform.triple, &platform.cfg)?
	};
	let native = !doc && runner.is_empty() && platform.triple == session.toolchain.host.triple;
	#[cfg(unix)]
	let library = if native {
		native::library(options.real_time)?
	} else {
		None
	};
	#[cfg(not(unix))]
	let library = None;
	let sandbox = native && cfg!(target_os = "linux") && !options.no_sandbox;
	let verdict = if sandbox
		&& outputs.cache.enabled()
		&& let Some(lib) = &library
		&& vango_cache::Trace::probe().is_ok()
	{
		verdict::Target::new(session, outputs, root, lib.path())?
	} else {
		None
	};
	let launch = Launch {
		verdict,
		#[cfg(unix)]
		target_tmp: mounts.map_or_else(
			|| outputs.layouts.host.tmp.clone(),
			|m| m.guest(&outputs.layouts.host.tmp),
		),
		runner,
		library,
		workspace: sandbox.then_some(&session.workspace.root),
		invocation,
		mounts,
		timeout: options.timeout,
		libraries: library_path(session, outputs, unit, &deps, mounts)?,
	};
	let info = args.iter().any(|a| matches!(a.as_str(), "--list" | "--help" | "-h"));
	if doc || !unit.target.harness || info {
		batch::whole(&launch, (!info).then_some(&unit.target.name))
	} else {
		batch::shard(&launch, session.jobs)
	}
}

fn order(unit: &Unit) -> u8 {
	let kind = &unit.target.kind;
	if unit.mode == Mode::Doctest {
		3
	} else if crate::unit::is_lib(&unit.target) {
		0
	} else if kind.contains(&TargetKind::Bin) {
		1
	} else {
		2
	}
}

fn views<'a>(session: &'a Session, outputs: &'a Outputs, unit: &'a Unit) -> Vec<DepView<'a>> {
	unit.deps
		.iter()
		.map(|dep| DepView {
			unit: &session.graph.units[dep.unit],
			built: &outputs.built[dep.unit],
			extern_name: dep.extern_name.as_deref(),
		})
		.collect()
}

fn library_path_var() -> &'static str {
	if cfg!(windows) {
		"PATH"
	} else if cfg!(target_os = "macos") {
		"DYLD_FALLBACK_LIBRARY_PATH"
	} else {
		"LD_LIBRARY_PATH"
	}
}

/// Native directories inside the target directory, the unhashed libraries the unit links, `deps/`, and
/// the toolchain's libraries, ahead of the caller's own search path.
fn library_path(
	session: &Session,
	outputs: &Outputs,
	unit: &Unit,
	deps: &[DepView],
	mounts: Option<&vango_cache::Mounts>,
) -> Result<OsString> {
	let layout = outputs.layouts.get(unit.kind);
	let target_root = &layout.root;
	let mut paths: Vec<PathBuf> = rustc::native_dirs(deps)
		.into_iter()
		.map(|dir| PathBuf::from(dir.split_once('=').map_or(dir.as_str(), |(_, path)| path)))
		.filter(|dir| dir.starts_with(target_root))
		.collect();
	paths.extend(rustc::dylib_dirs(deps).into_iter().map(PathBuf::from));
	paths.push(layout.deps.clone());
	if let Some(mounts) = mounts {
		for path in &mut paths {
			*path = mounts.guest(path);
		}
	}
	paths.push(
		session
			.toolchain
			.sysroot
			.join("lib/rustlib")
			.join(&session.toolchain.platform(unit.kind).triple)
			.join("lib"),
	);
	if let Some(existing) = env::var_os(library_path_var()) {
		paths.extend(env::split_paths(&existing));
	}
	Ok(env::join_paths(paths)?)
}

/// Cross owns both the toolchain in its image and the runner it configures.
/// Keep all Cargo arguments, including an argument named --cross after --.
pub fn cross() -> Result<ExitCode> {
	let mut command = Command::new("cross");
	let mut cargo = true;
	for arg in env::args_os().skip(1) {
		if arg == "--" {
			cargo = false
		}
		if cargo
			&& matches!(
				arg.to_str(),
				Some("--cross" | "--no-cache" | "--no-sandbox" | "--real-time")
			) {
			continue;
		}
		command.arg(arg);
	}
	let mut opts = env::var_os("CROSS_CONTAINER_OPTS").unwrap_or_default();
	if !opts
		.as_encoded_bytes()
		.split(u8::is_ascii_whitespace)
		.any(|word| word == b"--init")
	{
		if !opts.is_empty() {
			opts.push(" ")
		}
		opts.push("--init");
	}
	let status = command
		.env("CROSS_CONTAINER_OPTS", opts)
		.status()
		.context("running cross test")?;
	Ok(if status.success() {
		ExitCode::SUCCESS
	} else {
		ExitCode::FAILURE
	})
}
