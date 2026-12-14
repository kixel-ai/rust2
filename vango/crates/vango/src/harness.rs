//! Run built test binaries and doctests in Cargo's order and environment.

mod batch;
mod report;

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
	if let Some(path) = &options.junit {
		report::write(path, &suites)?;
	}
	if let Some(error) = error {
		return Err(error);
	}
	Ok(if failed { ExitCode::FAILURE } else { ExitCode::SUCCESS })
}

struct Launch<'a> {
	invocation: Invocation,
	libraries: OsString,
	mounts: Option<&'a Mounts>,
	timeout: Duration,
}

impl Launch<'_> {
	fn command(&self) -> Command {
		let mut command = Command::new(&self.invocation.program);
		command
			.current_dir(&self.invocation.cwd)
			.envs(&self.invocation.env)
			.env_remove("VANGO_SUMMARY_DIR")
			.env(library_path_var(), &self.libraries);
		command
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
	let launch = Launch {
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
