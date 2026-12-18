//! Embed the target's deterministic test library alongside the runner.
use std::{env, path::PathBuf, process::Command};

fn main() {
	println!("cargo::rerun-if-changed=preload");
	let target = env::var("TARGET").unwrap();
	let mut rustc = Command::new(env::var_os("RUSTC").unwrap());
	let source = match target.as_str() {
		"x86_64-unknown-linux-gnu" | "aarch64-unknown-linux-gnu" => {
			rustc.args(["-Clinker=rust-lld", "-Clinker-flavor=ld.lld"]);
			"preload/preload.rs"
		}
		t if t.ends_with("-apple-darwin") => "preload/test_interpose.rs",
		_ => return,
	};
	if target.ends_with("-linux-gnu") {
		let object = PathBuf::from(env::var_os("OUT_DIR").unwrap()).join("coverage.o");
		let mut coverage = Command::new(env::var_os("RUSTC").unwrap());
		if target == "aarch64-unknown-linux-gnu" {
			// rustc appends this object after ld.bfd has searched compiler_builtins.
			// Inline the atomic loop so it needs neither a helper nor LSE.
			coverage.arg("-Ctarget-feature=-outline-atomics");
		}
		let status = coverage
			.args([
				"--crate-type=lib",
				"--edition=2024",
				"--emit=obj",
				"-Cpanic=abort",
				"-Copt-level=3",
				"--target",
				&target,
				"preload/coverage.rs",
				"-o",
			])
			.arg(object)
			.status()
			.unwrap();
		assert!(status.success(), "building coverage runtime: {status}");
	}
	let out = PathBuf::from(env::var_os("OUT_DIR").unwrap()).join("preload");
	let status = rustc
		.args([
			"--crate-type=cdylib",
			"--edition=2024",
			"-Cpanic=abort",
			"-Copt-level=3",
			"-Cstrip=debuginfo",
			"--target",
			&target,
			source,
			"-o",
		])
		.arg(out)
		.status()
		.unwrap();
	assert!(status.success(), "building {source}: {status}");
}
