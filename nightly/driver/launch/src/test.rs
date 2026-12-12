use std::path::{Path, PathBuf};

use super::{CHANNEL, Component, Driver, TOOLCHAIN, Toolchain};

const DRIVER: Driver = Driver {
	tool: "tool",
	driver: "tool-driver",
	components: &[Component::RustSrc],
	sysroot: &[],
};

/// A scratch directory of this test's own.
fn scratch(name: &str) -> PathBuf {
	let dir = std::env::temp_dir().join(format!("rust2-launch-{name}-{}", std::process::id()));
	let _ = std::fs::remove_dir_all(&dir);
	std::fs::create_dir_all(&dir).unwrap();
	dir
}

/// A toolchain root holding rustc and each of `files`.
fn toolchain(name: &str, files: &[&str]) -> PathBuf {
	let root = scratch(name);
	let rustc = format!("bin/rustc{}", std::env::consts::EXE_SUFFIX);
	for file in files.iter().copied().chain([rustc.as_str()]) {
		let path = root.join(file);
		std::fs::create_dir_all(path.parent().unwrap()).unwrap();
		std::fs::write(path, "").unwrap();
	}
	root
}

/// The channel the launcher looks for is the one the drivers build on, which sh/canary.sh
/// rewrites both of.
#[test]
fn channel_is_the_toolchain_files() {
	let manifest = std::env::var_os("CARGO_MANIFEST_DIR").expect("cargo runs the tests");
	let file = Path::new(&manifest).join("../../rust-toolchain.toml");
	let text = std::fs::read_to_string(&file).unwrap();
	let channel = text
		.lines()
		.find_map(|line| line.strip_prefix("channel = \""))
		.and_then(|rest| rest.strip_suffix('"'))
		.expect("the toolchain file names a channel");
	assert_eq!(CHANNEL, channel, "sh/canary.sh rewrites both");
	let canary = std::fs::read_to_string(Path::new(&manifest).join("../../../sh/canary.sh")).unwrap();
	assert!(
		canary.contains("nightly/driver/launch/src/lib.rs"),
		"sh/canary.sh rewrites the channel here too"
	);
}

/// The command a missing component names installs exactly what the driver needs.
#[test]
fn install_names_every_component() {
	assert_eq!(
		DRIVER.install(),
		format!("rustup toolchain install {CHANNEL} --profile minimal --component rust-src")
	);
}

#[test]
fn a_whole_toolchain_resolves() {
	let root = toolchain("whole", &["lib/rustlib/src/rust/library/Cargo.lock"]);
	let resolved = Toolchain::check(root.clone(), &DRIVER, false).unwrap();
	assert_eq!(resolved.root(), root);
	std::fs::remove_dir_all(root).unwrap();
}

/// rustup's toolchain without a component fails with the command that installs it, and one
/// the variable names says so.
#[test]
fn a_missing_component_names_the_command() {
	let root = toolchain("missing", &[]);
	let err = Toolchain::check(root.clone(), &DRIVER, false).err().unwrap();
	assert!(err.contains("lacks rust-src"), "{err}");
	assert!(err.ends_with(&format!("\n    {}", DRIVER.install())), "{err}");
	let err = Toolchain::check(root.clone(), &DRIVER, true).err().unwrap();
	assert_eq!(err, format!("{TOOLCHAIN} is {}, which lacks rust-src", root.display()));
	std::fs::remove_dir_all(root).unwrap();
}

#[test]
fn a_root_without_rustc_fails() {
	let root = scratch("empty");
	let err = Toolchain::check(root.clone(), &DRIVER, true).err().unwrap();
	assert!(err.contains("holds no"), "{err}");
	std::fs::remove_dir_all(root).unwrap();
}

/// The driver's environment puts the toolchain's binaries first on `PATH` and pins its cargo
/// and rustc.
#[test]
fn the_environment_pins_the_toolchain() {
	let root = toolchain("env", &["lib/rustlib/src/rust/library/Cargo.lock"]);
	let resolved = Toolchain::check(root.clone(), &DRIVER, true).unwrap();
	let env = resolved.env();
	let get = |key: &str| env.iter().find(|(k, _)| *k == key).map(|(_, v)| v.clone()).unwrap();
	assert_eq!(get(TOOLCHAIN), root.as_os_str());
	assert_eq!(get("RUSTC"), resolved.bin("rustc").as_os_str());
	let path = get("PATH");
	assert_eq!(std::env::split_paths(&path).next(), Some(root.join("bin")));
	if cfg!(target_os = "linux") {
		let lib = get("LD_LIBRARY_PATH");
		assert_eq!(std::env::split_paths(&lib).next(), Some(root.join("lib")));
	}
	std::fs::remove_dir_all(root).unwrap();
}
