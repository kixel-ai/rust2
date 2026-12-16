//! Shared compiler identity, tracing, build-script execution and trampolines for Vango and Cargo.

mod background;
use vango_cache::cache;
mod cargo;
mod cc;
mod compile;
pub mod link;
mod native;
mod report;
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

#[cfg(target_os = "linux")]
pub use cc::umask;
pub use compile::{identity, traced_digest, traced_kind};
pub use native::{Found, claim, key as action_key};
pub use roots::Roots;
pub use rustc::{Tool, libraries, native_search};
pub use script::{Reuse, Script, directives, native_env};
pub use state::State;

/// Dispatch a compiler or linker trampoline only when this executable was its intended child.
pub fn trampoline() -> Option<ExitCode> {
	let args: Vec<_> = env::args_os().collect();
	if link::invoked(&args) {
		return Some(link::run(args));
	}
	cc::invoked(&args).map(|chosen| telemetry::run(|| cc::run(chosen, args)))
}

/// Run Cargo's wrapper entry point.
pub fn shim() -> ExitCode {
	if let Some(code) = trampoline() {
		return code;
	}
	let args: Vec<OsString> = env::args_os().collect();
	#[cfg(windows)]
	let args = background::arguments(args);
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
	vango_cache::which_in(program, &[])
}
