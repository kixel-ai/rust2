//! Run built test binaries and doctests in Cargo's order and environment.

use std::{
	env,
	ffi::OsString,
	path::PathBuf,
	process::{Command, ExitCode},
};

use crate::package::TargetKind;
use anyhow::{Context, Result};
use vango_cache::telemetry::Outcome;

use crate::{
	Session,
	exec::Outputs,
	link,
	rustc::{self, DepView},
	unit::{Mode, Unit},
};

/// Run each test root: lib tests, then binaries, then integration tests, then doctests, per package.
pub fn run(session: &Session, outputs: &Outputs, args: &[String], no_fail_fast: bool) -> Result<ExitCode> {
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
	let mut failed = Vec::new();
	for root in roots {
		let unit = &graph.units[root];
		let mut action = crate::explain::Action::test(session, root, unit.mode == Mode::Doctest);
		let result = run_one(session, outputs, root, args, &mut action);
		if let Ok((_, cpu)) = &result {
			action.cpu(*cpu);
		}
		let outcome = if result.as_ref().is_ok_and(|(status, _)| status.success()) {
			Outcome::Bypassed
		} else {
			Outcome::Failed
		};
		action.finish(session, outcome);
		let (status, _) = result?;
		if !status.success() {
			let name = format!(
				"{} `{}`",
				if unit.mode == Mode::Doctest { "doctests" } else { "test" },
				unit.target.name
			);
			if !no_fail_fast {
				eprintln!("error: {name} failed with {status}");
				return Ok(ExitCode::FAILURE);
			}
			failed.push(name);
		}
	}
	if failed.is_empty() {
		return Ok(ExitCode::SUCCESS);
	}
	eprintln!("error: {} target(s) failed: {}", failed.len(), failed.join(", "));
	Ok(ExitCode::FAILURE)
}

fn run_one(
	session: &Session,
	outputs: &Outputs,
	root: usize,
	args: &[String],
	action: &mut crate::explain::Action,
) -> Result<(std::process::ExitStatus, std::time::Duration)> {
	let unit = &session.graph.units[root];
	match unit.mode {
		Mode::Doctest => {
			eprintln!("   Doc-tests {}", unit.target.name.replace('-', "_"));
			let deps = views(session, outputs, unit);
			let mounts = outputs
				.mounts
				.as_ref()
				.filter(|_| crate::exec::mountable(session, unit));
			let invocation = rustc::doctest(session, &outputs.layouts, unit, &deps, args, mounts)?;
			let mut command = Command::new(&invocation.program);
			command
				.args(&invocation.args)
				.envs(&invocation.env)
				.current_dir(&invocation.cwd);
			command.env_remove("VANGO_SUMMARY_DIR");
			command.env(library_path_var(), library_path(session, outputs, unit, &deps, mounts)?);
			action.command(&session.trace, &invocation, vec![], &deps, None)?;
			match mounts {
				Some(mounts) => Ok(mounts.status(command, &invocation.cwd)?),
				None => Ok(vango_cache::wait(&mut command.spawn()?)?),
			}
		}
		_ => {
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
			let deps = views(session, outputs, unit);
			let mounts = outputs.mounts.as_ref().filter(|_| launch.mounted);
			let mut env = rustc::runtime_env(session, package, unit, &deps)?;
			if let Some(mounts) = mounts {
				rustc::mount_env(&mut env, mounts)?;
			}
			let mut command = Command::new(mounts.map_or_else(|| exe.clone(), |m| m.guest(exe)));
			action.invocation.program = command.get_program().into();
			action.invocation.cwd = package_dir.to_owned();
			action.invocation.args = args.to_vec();
			action.invocation.env.clone_from(&env);
			command.args(args).envs(env);
			if let Some(id) = &launch.test_id {
				action.invocation.env.insert(link::TEST_ID.into(), id.clone());
				command.env(link::TEST_ID, id);
			}
			command.env_remove("VANGO_SUMMARY_DIR");
			command.env(library_path_var(), library_path(session, outputs, unit, &deps, mounts)?);
			match mounts {
				Some(mounts) => mounts.status(command, package_dir),
				None => command
					.current_dir(package_dir)
					.spawn()
					.and_then(|mut child| vango_cache::wait(&mut child)),
			}
			.with_context(|| format!("running {}", exe.display()))
		}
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
