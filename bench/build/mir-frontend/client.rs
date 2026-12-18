// Vango still discovers the toolchain through the real release driver.
use std::env;
use std::io::{Read, Write};
use std::os::unix::net::UnixStream;
use std::os::unix::process::CommandExt;
use std::process::{Command, ExitCode};

fn main() -> std::io::Result<ExitCode> {
	let args: Vec<_> = env::args().skip(1).collect();
	if args[0] != "--vango" {
		return Err(Command::new(env::var_os("MIR_DRIVER").unwrap()).args(args).exec());
	}
	let mut stream = UnixStream::connect(env::var_os("MIR_SOCKET").unwrap())?;
	let mut fields = vec![env::current_dir()?.to_str().unwrap().to_owned()];
	// Only the pinned workloads' compile-time environment. Never forward jobserver FDs.
	for (k, v) in env::vars() {
		if k.starts_with("CARGO_PKG_")
			|| matches!(
				k.as_str(),
				"CARGO_CRATE_NAME"
					| "CARGO_MANIFEST_DIR"
					| "CARGO_MANIFEST_PATH"
					| "CARGO_PRIMARY_PACKAGE"
					| "OUT_DIR" | "VALUE"
					| "SCRIPT"
			) {
			fields.push(format!("{k}={v}"));
		}
	}
	fields.push(String::new());
	fields.extend_from_slice(&args);
	stream.write_all(fields.join("\0").as_bytes())?;
	stream.shutdown(std::net::Shutdown::Write)?;
	let mut result = [0];
	stream.read_exact(&mut result)?;
	let output = std::path::Path::new(&args[2]).with_extension("macro");
	std::io::copy(&mut std::fs::File::open(output)?, &mut std::io::stdout())?;
	Ok(ExitCode::from(result[0]))
}
