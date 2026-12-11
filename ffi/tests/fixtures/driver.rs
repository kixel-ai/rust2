//! A driver's binary for its tests, which live in a package of their own.

use std::path::{Path, PathBuf};
use std::process::Command;

/// The binary of `name`, the nightly workspace's package in `dir`, as cargo builds it now, so
/// no test runs a stale one, failing with cargo's errors where it does not build. Cargo gives a
/// package's tests no other package's binary, and an artifact dependency on the driver would be
/// fingerprinted, rebuilding the tests on every edit to it. It builds in the tests' profile and
/// target directory and in their environment, wrappers included, so it reuses what another
/// `cargo build --bin` of it there built, as ffi/justfile's exporter does.
pub(crate) fn build(name: &str, dir: &Path) -> PathBuf {
	// The tests' profile, which their debug assertions tell: `dev`, or `release`, as
	// `just ffi corpus` builds in to time the exporter.
	let profile = if cfg!(debug_assertions) { "dev" } else { "release" };
	let target = Path::new(env!("CARGO_TARGET_TMPDIR")).parent().unwrap();
	let mut cmd = Command::new(std::env::var_os("CARGO").unwrap_or_else(|| "cargo".into()));
	cmd.args([
		"build",
		"--locked",
		"--quiet",
		"--message-format=json-render-diagnostics",
	])
	.args(["--profile", profile, "--package", name, "--bin", name])
	.arg("--target-dir")
	.arg(target)
	.current_dir(dir);
	let output = cmd.output().unwrap_or_else(|err| panic!("running {cmd:?}: {err}"));
	assert!(
		output.status.success(),
		"{cmd:?} failed with {}:\n{}",
		output.status,
		String::from_utf8_lossy(&output.stderr)
	);
	let built: Vec<PathBuf> = (output.stdout.split(|&b| b == b'\n'))
		.filter_map(|line| serde_json::from_slice::<serde_json::Value>(line).ok())
		.filter(|message| message["reason"] == "compiler-artifact" && message["target"]["name"] == name)
		.filter_map(|message| message["executable"].as_str().map(PathBuf::from))
		.collect();
	match &built[..] {
		[driver] => driver.clone(),
		_ => panic!("{cmd:?} built {built:?}, not one {name}"),
	}
}
