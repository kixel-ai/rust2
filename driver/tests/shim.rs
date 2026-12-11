//! rust2-rustc, the rustc a workspace check names cargo's: it answers a build script's probe
//! with the rustc a driver names, and otherwise compiles as rustc, short of reusing metadata
//! that names stale sources.

use std::path::{Path, PathBuf};
use std::process::Command;

fn scratch(name: &str) -> PathBuf {
	let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("shim-{name}-{}", std::process::id()));
	let _ = std::fs::remove_dir_all(&dir);
	std::fs::create_dir_all(&dir).unwrap();
	dir
}

fn shim() -> Command {
	let mut cmd = Command::new(env!("CARGO_BIN_EXE_rust2-rustc"));
	for var in [
		"CARGO_CFG_TARGET_ARCH",
		"RUST2_DRIVER_PROBE_RUSTC",
		"RUST2_DRIVER_PROBE_ADDED",
	] {
		cmd.env_remove(var);
	}
	cmd
}

/// A build script's probe runs the named rustc without the driver's own rustflags; with none
/// named, or outside a build script, the shim answers as its nightly.
#[cfg(unix)]
#[test]
fn probes_the_named_rustc() {
	let dir = scratch("probe");
	let named = dir.join("rustc");
	std::fs::write(&named, "#!/bin/sh\necho \"named $*\"\n").unwrap();
	std::fs::set_permissions(&named, std::os::unix::fs::PermissionsExt::from_mode(0o755)).unwrap();
	let run = |cmd: &mut Command| {
		let output = cmd.args(["-vV", "-x", "-y"]).output().unwrap();
		assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
		String::from_utf8(output.stdout).unwrap()
	};
	let probe = |cmd: &mut Command| {
		cmd.env("CARGO_CFG_TARGET_ARCH", "x86_64")
			.env("RUST2_DRIVER_PROBE_RUSTC", &named)
			.env("RUST2_DRIVER_PROBE_ADDED", "-x\x1f-y");
	};
	let mut probed = shim();
	probe(&mut probed);
	assert_eq!(run(&mut probed), "named -vV\n");
	// Its own nightly, as a probe from a driver that names none, such as rust2-lean's, gets.
	let mut unnamed = shim();
	unnamed.args(["-vV"]).env("CARGO_CFG_TARGET_ARCH", "x86_64");
	let own = unnamed.output().unwrap();
	assert!(own.status.success() && String::from_utf8(own.stdout).unwrap().contains("-nightly"));
	// Outside a build script, the named rustc is not run.
	let mut outside = shim();
	probe(&mut outside);
	outside.env_remove("CARGO_CFG_TARGET_ARCH").args(["-vV"]);
	let own = outside.output().unwrap();
	assert!(own.status.success() && String::from_utf8(own.stdout).unwrap().starts_with("rustc "));
	std::fs::remove_dir_all(&dir).unwrap();
}

/// A crate the shim compiles incrementally writes the metadata a compile from an empty
/// incremental directory writes, after edits that keep every item's line and column, which
/// rustc alone answers with the last session's metadata, as rust2-pub's `metadata` test
/// shows of rustc.
#[test]
fn warm_metadata_names_current_sources() {
	let dir = scratch("metadata");
	std::fs::create_dir_all(dir.join("src")).unwrap();
	std::fs::write(dir.join("src/lib.rs"), "pub mod m;\n").unwrap();
	let compile = |incremental: &Path, out: &str| {
		let _ = std::fs::remove_file(dir.join(out));
		let status = shim()
			.args([
				"--edition",
				"2024",
				"--crate-type",
				"lib",
				"--crate-name",
				"a",
				"--emit=metadata",
			])
			.arg(format!("-Cincremental={}", incremental.display()))
			.args(["src/lib.rs", "-o", out])
			.current_dir(&dir)
			.status()
			.unwrap();
		assert!(status.success());
		std::fs::read(dir.join(out)).unwrap()
	};
	for (at, edit) in [
		"// a\npub fn f() -> u32 { 1 }\n",
		"// a longer comment\npub fn f() -> u32 { 1 }\n",
		"// a longer comment\npub fn f() -> u32 { 1 }\n// after\n",
		"// a\npub fn f() -> u32 { 1 }\n",
	]
	.iter()
	.enumerate()
	{
		std::fs::write(dir.join("src/m.rs"), edit).unwrap();
		let fresh = dir.join(format!("fresh-{at}"));
		let clean = compile(&fresh, "clean.rmeta");
		std::fs::remove_dir_all(&fresh).unwrap();
		assert_eq!(compile(&dir.join("warm"), "warm.rmeta"), clean, "edit {at}");
	}
	std::fs::remove_dir_all(&dir).unwrap();
}
