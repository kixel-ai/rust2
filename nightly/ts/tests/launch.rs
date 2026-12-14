//! The `rust2-ts` launcher, which starts wherever the pinned nightly is, and without it fails
//! with the `rustup` command that installs it.

use std::path::{Path, PathBuf};
use std::process::{Command, Output};

use rust2_step::Tests;

/// The tests of rust2-ts, whose launcher and driver they build.
static TESTS: Tests = rust2_step::tests!("rust2-ts");

/// The channel the launcher looks for, which its crate's test holds to the toolchain file.
fn channel() -> String {
	let file = TESTS.driver_dir().join("../rust-toolchain.toml");
	let text = std::fs::read_to_string(file).unwrap();
	let line = text.lines().find_map(|line| line.strip_prefix("channel = \"")).unwrap();
	line.trim_end_matches('"').to_string()
}

/// A scratch directory of this test's own in this process, so concurrent runs of the tests
/// never share one, removed when dropped.
struct Scratch(PathBuf);

impl Scratch {
	fn new(name: &str) -> Self {
		let dir = Path::new(env!("CARGO_TARGET_TMPDIR"))
			.join("rust2-ts")
			.join("launch")
			.join(format!("{name}-{}", std::process::id()));
		// A directory a killed run of the same process ID left.
		let _ = std::fs::remove_dir_all(&dir);
		std::fs::create_dir_all(&dir).unwrap();
		Self(dir)
	}
}

impl std::ops::Deref for Scratch {
	type Target = Path;

	fn deref(&self) -> &Path {
		&self.0
	}
}

impl Drop for Scratch {
	fn drop(&mut self) {
		let _ = std::fs::remove_dir_all(&self.0);
	}
}

/// The launcher run with `PATH` alone `path` and no toolchain named, failing with what it says.
fn launch_without_toolchain(path: &Path) -> String {
	let output: Output = Command::new(TESTS.driver())
		.args(["--config", "ts.toml", "--out", "out"])
		.env("PATH", path)
		.env_remove("RUST2_TOOLCHAIN")
		.output()
		.expect("running rust2-ts");
	assert!(!output.status.success());
	String::from_utf8(output.stderr).unwrap()
}

/// The launcher links nothing of rustc's, so it starts without the nightly: only the driver
/// beside it names `librustc_driver`, as every platform's loader reads it.
#[test]
fn launcher_links_no_rustc() {
	let launcher = std::fs::read(TESTS.driver()).unwrap();
	let needle = b"rustc_driver";
	assert!(
		!launcher.windows(needle.len()).any(|w| w == needle),
		"the launcher names rustc_driver"
	);
	let driver = TESTS
		.driver()
		.with_file_name(format!("rust2-ts-driver{}", std::env::consts::EXE_SUFFIX));
	let driver = std::fs::read(driver).unwrap();
	assert!(
		driver.windows(needle.len()).any(|w| w == needle),
		"the driver links no rustc_driver"
	);
}

/// Without rustup or a named toolchain, the launcher says how to get either.
#[test]
fn no_rustup_names_the_command() {
	let stderr = launch_without_toolchain(&Scratch::new("no-rustup"));
	let install = format!(
		"rustup toolchain install {} --profile minimal --component rust-src",
		channel()
	);
	assert!(stderr.starts_with("rust2-ts: rustup is not on PATH"), "{stderr}");
	assert!(stderr.contains(&format!("\n    {install}\n")), "{stderr}");
	assert!(stderr.contains("RUST2_TOOLCHAIN"), "{stderr}");
	assert!(stderr.contains("`rust2-ts setup`"), "{stderr}");
}

/// rustup without the nightly fails with the exact command that installs it and what rust2-ts
/// needs of it, and the launcher asks rustup to install nothing itself.
#[cfg(unix)]
#[test]
fn missing_toolchain_names_the_command() {
	use std::os::unix::fs::PermissionsExt;
	let dir = Scratch::new("missing");
	let rustup = dir.join("rustup");
	std::fs::write(
		&rustup,
		"#!/bin/sh\n[ \"$RUSTUP_AUTO_INSTALL\" = 0 ] || { echo 'asked to install' >&2; exit 2; }\necho \"error: toolchain '$3' is not installed\" >&2\nexit 1\n",
	)
	.unwrap();
	std::fs::set_permissions(&rustup, std::fs::Permissions::from_mode(0o755)).unwrap();
	let stderr = launch_without_toolchain(&dir);
	let channel = channel();
	assert_eq!(
		stderr,
		format!(
			"rust2-ts: rust2-ts needs the {channel} toolchain, which rustup has not installed (error: toolchain '{channel}' is not installed): install it with\n\n    rustup toolchain install {channel} --profile minimal --component rust-src\n\nor run `rust2-ts setup`, which also builds its std\n"
		)
	);
}

/// A named toolchain without std's sources fails before the driver runs.
#[test]
fn missing_component_fails() {
	let root = Scratch::new("component");
	let rustc = root.join(format!("bin/rustc{}", std::env::consts::EXE_SUFFIX));
	std::fs::create_dir_all(rustc.parent().unwrap()).unwrap();
	std::fs::write(&rustc, "").unwrap();
	let output = Command::new(TESTS.driver())
		.arg("--help")
		.env("RUST2_TOOLCHAIN", &*root)
		.output()
		.expect("running rust2-ts");
	let stderr = String::from_utf8_lossy(&output.stderr);
	assert!(!output.status.success());
	assert!(
		stderr.starts_with(&format!(
			"rust2-ts: RUST2_TOOLCHAIN is {}, which lacks rust-src",
			root.display()
		)),
		"{stderr}"
	);
}

/// The compiler must see the caller's loader path after loading the nightly. In particular,
/// the host linker it starts for build scripts must be free to load its own LLVM.
#[cfg(unix)]
#[test]
fn driver_restores_loader_path() {
	let key = if cfg!(target_os = "macos") {
		"DYLD_LIBRARY_PATH"
	} else {
		"LD_LIBRARY_PATH"
	};
	let dir = Scratch::new("loader");
	for value in [None, Some(""), Some("/first:/second")] {
		let source = format!("fn main() {{ assert_eq!(option_env!({key:?}), {value:?}); }}");
		std::fs::write(dir.join("build.rs"), source).unwrap();
		let mut cmd = Command::new(TESTS.driver());
		cmd.current_dir(&*dir)
			.args(["rustc", "build.rs", "-o", "build"])
			.env_remove("RUSTC_WRAPPER")
			.env_remove("RUST2_DRIVER_CACHE")
			.env_remove(key);
		if let Some(value) = value {
			cmd.env(key, value);
		}
		assert!(cmd.status().unwrap().success());
		assert!(Command::new(dir.join("build")).status().unwrap().success());
	}
}
