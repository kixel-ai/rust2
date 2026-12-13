//! `vango-shim`: Cargo's `RUSTC_WRAPPER` and `RUSTDOC` backed by `vangod`, the linker it interposes, and a
//! `cargo` that sets itself as both.

mod background;
mod cache;
mod cargo;
mod cc;
mod compile;
mod depfile;
mod link;
mod native;
mod roots;
mod rustc;
mod rustdoc;
mod script;
mod state;
mod telemetry;

use std::{
	env,
	ffi::{OsStr, OsString},
	fs, io,
	path::{Path, PathBuf},
	process::{Command, ExitCode, ExitStatus},
};

fn main() -> ExitCode {
	let args: Vec<OsString> = env::args_os().collect();
	#[cfg(windows)]
	let args = background::arguments(args);
	if link::invoked(&args) {
		return link::run(args);
	}
	if let Some(chosen) = cc::invoked(&args) {
		return telemetry::run(|| cc::run(chosen, args));
	}
	if let Some(real) = script::invoked(&args) {
		return telemetry::run(|| script::run(real));
	}
	let name = args
		.first()
		.map(Path::new)
		.and_then(Path::file_stem)
		.unwrap_or_default();
	if name == "cargo" {
		return cargo::run(args);
	}
	if name == "rustdoc" {
		return telemetry::run(|| rustdoc::run(args));
	}
	match rustc::Call::split(args) {
		Some(call) => telemetry::run(|| compile::run(call)),
		None => {
			eprintln!("vango-shim: run as Cargo's RUSTC_WRAPPER, with the compiler and its arguments");
			ExitCode::FAILURE
		}
	}
}

/// Run a command in place of this process, as if Cargo had run it.
fn replace(mut command: Command) -> ExitCode {
	telemetry::bypass();
	#[cfg(unix)]
	{
		use std::os::unix::process::CommandExt;
		// A successful exec never returns. The replacement is outside wrapper coverage.
		telemetry::finish(ExitCode::SUCCESS);
		let error = command.exec();
		eprintln!("vango-shim: running {}: {error}", command.get_program().display());
		ExitCode::FAILURE
	}
	#[cfg(not(unix))]
	match command.status() {
		Ok(status) => exit(status),
		Err(error) => {
			eprintln!("vango-shim: running {}: {error}", command.get_program().display());
			ExitCode::FAILURE
		}
	}
}

/// The exit code a child's status maps to. A signal becomes a failure.
fn exit(status: ExitStatus) -> ExitCode {
	match status.code().and_then(|code| u8::try_from(code).ok()) {
		Some(code) => ExitCode::from(code),
		None => ExitCode::FAILURE,
	}
}

/// The next file on `PATH` named `name` that does not run this executable, which the shim stands in for.
fn next_on_path(name: &OsStr) -> Option<PathBuf> {
	let exe = env::current_exe().and_then(fs::canonicalize).ok()?;
	env::var_os("PATH")
		.iter()
		.flat_map(env::split_paths)
		.map(|dir| dir.join(name))
		.find(|candidate| candidate.is_file() && fs::canonicalize(candidate).is_ok_and(|path| path != exe))
}

/// The file a program name runs: a path as is, or a bare name through `PATH`.
fn which(program: &OsStr) -> io::Result<PathBuf> {
	which_in(program, &[])
}

/// The file a program name runs with `first` ahead of `PATH`, as rustc puts its sysroot's tools ahead of
/// `PATH` for the linker.
fn which_in(program: &OsStr, first: &[PathBuf]) -> io::Result<PathBuf> {
	let path = Path::new(program);
	if path.components().count() > 1 {
		return Ok(path.to_path_buf());
	}
	let exts: Vec<OsString> = if cfg!(windows) && path.extension().is_none() {
		env::var_os("PATHEXT")
			.map(|exts| env::split_paths(&exts).map(|ext| ext.into_os_string()).collect())
			.unwrap_or_else(|| vec![".exe".into()])
	} else {
		vec![OsString::new()]
	};
	let path_dirs = env::var_os("PATH");
	first
		.iter()
		.cloned()
		.chain(path_dirs.iter().flat_map(env::split_paths))
		.flat_map(|dir| {
			exts.iter().map(move |ext| {
				let mut name = program.to_os_string();
				name.push(ext);
				dir.join(name)
			})
		})
		.find(|candidate| candidate.is_file())
		.ok_or_else(|| io::Error::new(io::ErrorKind::NotFound, format!("{} is not on PATH", path.display())))
}
