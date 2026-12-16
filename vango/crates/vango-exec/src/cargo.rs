//! The shim installed as `cargo`: the next `cargo` on `PATH`, with this executable as its rustc wrapper and
//! its rustdoc.

use std::{env, ffi::OsString, fs, path::Path, process::Command, process::ExitCode};

use crate::{next_on_path, replace, state::State};

pub fn run(args: Vec<OsString>) -> ExitCode {
	let exe = match env::current_exe().and_then(fs::canonicalize) {
		Ok(exe) => exe,
		Err(error) => {
			eprintln!("vango-shim: finding this executable: {error}");
			return ExitCode::FAILURE;
		}
	};
	let name = args.first().cloned().unwrap_or_else(|| "cargo".into());
	let name = Path::new(&name).file_name().unwrap_or(name.as_ref()).to_os_string();
	let Some(real) = next_on_path(&name) else {
		eprintln!("vango-shim: no other {} on PATH", name.display());
		return ExitCode::FAILURE;
	};
	let mut command = Command::new(real);
	command.args(&args[1..]);
	// A wrapper someone already chose in the environment, such as a driver that forwards to this one,
	// stays. Cargo ranks `RUSTC_WRAPPER` above its config, so one set only in a config file is replaced.
	if ["RUSTC_WRAPPER", "CARGO_BUILD_RUSTC_WRAPPER"]
		.iter()
		.all(|var| env::var_os(var).is_none_or(|wrapper| wrapper.is_empty()))
	{
		match wrapper(&exe) {
			Ok(wrapper) => {
				command.env("RUSTC_WRAPPER", wrapper);
			}
			Err(error) => eprintln!("vango-shim: building without the cache: {error}"),
		}
	}
	// Cargo runs rustdoc by `RUSTDOC`, not through the wrapper, so the shim stands in for it by a trampoline
	// named `rustdoc`. A rustdoc chosen in the environment stays, as a wrapper does.
	if ["RUSTDOC", "CARGO_BUILD_RUSTDOC"]
		.iter()
		.all(|var| env::var_os(var).is_none_or(|rustdoc| rustdoc.is_empty()))
	{
		match State::open().and_then(|state| state.trampoline("rustdoc")) {
			Ok(rustdoc) => {
				command.env("RUSTDOC", rustdoc);
			}
			Err(error) => eprintln!("vango-shim: documenting without the cache: {error}"),
		}
	}
	replace(command)
}

/// A path that runs this executable as the wrapper: Cargo runs `RUSTC_WRAPPER` by that name, and a hard
/// link or copy named `cargo` would run as this shim again.
fn wrapper(exe: &Path) -> std::io::Result<std::path::PathBuf> {
	if exe.file_stem().is_some_and(|stem| stem != "cargo") {
		return Ok(exe.to_path_buf());
	}
	State::open()?.trampoline("vango-shim")
}
