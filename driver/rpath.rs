//! The build script of each binary that links rustc_driver: rust2-ffi, rust2-lean,
//! rust2-pub, and rust2-ts. On Linux and macOS it embeds the sysroot's library directory
//! so the binaries can run directly. macOS also drops `DYLD_*` variables across a
//! SIP-protected shell, such as the one Cargo uses to start a rustc wrapper.

use std::process::Command;

fn main() {
	// Cargo reruns this when its source changes and rebuilds it under a new rustc; the
	// sysroot it links depends on nothing else.
	println!("cargo::rerun-if-env-changed=RUSTC");
	if !matches!(std::env::var("CARGO_CFG_TARGET_OS").as_deref(), Ok("linux" | "macos")) {
		return;
	}
	let rustc = std::env::var_os("RUSTC").expect("cargo sets RUSTC for build scripts");
	let output = Command::new(&rustc)
		.args(["--print", "sysroot"])
		.output()
		.unwrap_or_else(|err| panic!("running {} --print sysroot: {err}", rustc.display()));
	assert!(
		output.status.success(),
		"{} --print sysroot failed: {}",
		rustc.display(),
		String::from_utf8_lossy(&output.stderr)
	);
	let sysroot = String::from_utf8(output.stdout).expect("the sysroot path is UTF-8");
	println!("cargo::rustc-link-arg-bins=-Wl,-rpath,{}/lib", sysroot.trim_end());
}
