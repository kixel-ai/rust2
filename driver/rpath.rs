//! The build script of each binary that links rustc_driver: rust2-ffi, rust2-lean,
//! rust2-pub, and rust2-ts. On macOS it links them with an rpath to the sysroot's libraries, where
//! rustc_driver loads from, so they run however they start. A `DYLD_LIBRARY_PATH` would not
//! do: macOS drops `DYLD_*` variables across a SIP-protected shell, such as the one cargo
//! starts a rustc wrapper through. Linux's loader keeps `LD_LIBRARY_PATH`, which the
//! recipes set.

use std::process::Command;

fn main() {
	// Cargo reruns this when its source changes and rebuilds it under a new rustc; the
	// sysroot it links depends on nothing else.
	println!("cargo::rerun-if-env-changed=RUSTC");
	if std::env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("macos") {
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
