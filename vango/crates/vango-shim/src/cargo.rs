//! The shim installed as `cargo`: the next `cargo` on `PATH`, with this executable as its rustc wrapper.

use std::{env, ffi::OsString, fs, path::Path, process::Command, process::ExitCode};

use crate::{replace, state::State};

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
	let real = env::var_os("PATH")
		.iter()
		.flat_map(env::split_paths)
		.map(|dir| dir.join(&name))
		.find(|candidate| candidate.is_file() && fs::canonicalize(candidate).is_ok_and(|path| path != exe));
	let Some(real) = real else {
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
