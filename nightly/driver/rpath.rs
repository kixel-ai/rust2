//! The build script of each binary that links rustc_driver and runs without a launcher:
//! rust2-cancel, rust2-extract, rust2-lite, rust2-pure, rust2-vm and vango-driver. On Linux and macOS it embeds the sysroot's library
//! directory so the binaries can run directly. macOS also drops `DYLD_*` variables across a SIP-protected shell, such as
//! the one Cargo uses to start a rustc wrapper.

use std::process::Command;

fn main() {
	// Cargo reruns this when its source changes or under a new rustc. The dev shell sets no
	// `RUSTC`, and a toolchain bump can move the same rustc's sysroot, so it also reruns when
	// the library the binaries link changes or disappears.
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
	let lib = format!("{}/lib", sysroot.trim_end());
	// Only the driver's library: cargo would walk the whole directory, rustlib included.
	let driver = std::fs::read_dir(&lib)
		.unwrap_or_else(|err| panic!("reading {lib}: {err}"))
		.filter_map(Result::ok)
		.map(|entry| entry.path())
		.find(|path| {
			path.file_name()
				.is_some_and(|name| name.to_string_lossy().starts_with("librustc_driver-"))
		})
		.unwrap_or_else(|| panic!("{lib} holds no librustc_driver"));
	println!("cargo::rerun-if-changed={}", driver.display());
	println!("cargo::rustc-link-arg-bins=-Wl,-rpath,{lib}");
}
