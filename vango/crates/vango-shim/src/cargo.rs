//! The shim installed as `cargo`: the next `cargo` on `PATH`, with this executable as its rustc wrapper.

use std::{env, ffi::OsString, fs, process::Command, process::ExitCode};

use crate::replace;

pub fn run(args: Vec<OsString>) -> ExitCode {
	let exe = match env::current_exe().and_then(fs::canonicalize) {
		Ok(exe) => exe,
		Err(error) => {
			eprintln!("vango-shim: finding this executable: {error}");
			return ExitCode::FAILURE;
		}
	};
	let name = args.first().cloned().unwrap_or_else(|| "cargo".into());
	let name = std::path::Path::new(&name)
		.file_name()
		.unwrap_or(name.as_ref())
		.to_os_string();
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
	// A wrapper someone already chose, such as a driver that forwards to this one, stays.
	if env::var_os("RUSTC_WRAPPER").is_none_or(|wrapper| wrapper.is_empty()) {
		command.env("RUSTC_WRAPPER", &exe);
	}
	replace(command)
}
