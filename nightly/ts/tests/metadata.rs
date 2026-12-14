//! A crate the driver compiles incrementally writes the metadata a compile from an empty
//! incremental directory writes, after edits that keep every item's line and column, which
//! rustc alone answers with the last session's metadata. The check is the driver front
//! end's (nightly/driver/src/metadata.rs), which rust2-ffi shares.

use std::path::{Path, PathBuf};
use std::process::Command;

use rust2_step::Tests;

/// The tests of rust2-ts, whose driver they build.
static TESTS: Tests = rust2_step::tests!("rust2-ts");

/// The crate's module, through edits rustc's query hashes all miss: a longer comment above
/// the item, another after it, and back.
const EDITS: [&str; 4] = [
	"// a\npub fn f() -> u32 { 1 }\n",
	"// a longer comment\npub fn f() -> u32 { 1 }\n",
	"// a longer comment\npub fn f() -> u32 { 1 }\n// after\n",
	"// a\npub fn f() -> u32 { 1 }\n",
];

#[test]
fn warm_metadata_names_current_sources() {
	let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("metadata-{}", std::process::id()));
	let _ = std::fs::remove_dir_all(&dir);
	std::fs::create_dir_all(dir.join("src")).unwrap();
	std::fs::write(dir.join("src/lib.rs"), "pub mod m;\n").unwrap();
	// As cargo runs it, wrapping rustc, for a crate it compiles plainly: no translation is configured.
	let exe = TESTS.driver();
	let driver = || {
		let mut cmd = Command::new(exe);
		// Exercise the driver's own incremental state. An inherited compiler cache can
		// queue each edit separately or answer without running the driver.
		cmd.arg("rustc")
			.env_remove("RUST2_TS_CONFIG")
			.env_remove("RUSTC_WRAPPER")
			.env_remove("RUST2_DRIVER_CACHE");
		cmd
	};
	let sysroot = driver().arg("--print").arg("sysroot").output().unwrap();
	assert!(sysroot.status.success());
	let rustc = Path::new(String::from_utf8(sysroot.stdout).unwrap().trim()).join("bin/rustc");

	let compile = |cmd: &mut Command, incremental: &str, out: &str| {
		let _ = std::fs::remove_file(dir.join(out));
		let status = cmd
			.args([
				"--edition",
				"2024",
				"--crate-type",
				"lib",
				"--crate-name",
				"a",
				"--emit=metadata",
			])
			.arg("-Cincremental=".to_string() + incremental)
			.args(["src/lib.rs", "-o", out])
			.current_dir(&dir)
			.status()
			.unwrap();
		assert!(status.success());
		std::fs::read(dir.join(out)).unwrap()
	};
	// rustc itself, which the driver's check stands in for while rustc reuses the metadata.
	let mut reused = false;
	for (at, edit) in EDITS.iter().enumerate() {
		std::fs::write(dir.join("src/m.rs"), edit).unwrap();
		let fresh = format!("fresh-{at}");
		let clean = compile(&mut driver(), &fresh, "clean.rmeta");
		std::fs::remove_dir_all(dir.join(&fresh)).unwrap();
		assert_eq!(compile(&mut driver(), "warm", "warm.rmeta"), clean, "edit {at}");
		let clean = compile(&mut Command::new(&rustc), &fresh, "clean.rmeta");
		reused |= compile(&mut Command::new(&rustc), "plain", "plain.rmeta") != clean;
		std::fs::remove_dir_all(dir.join(&fresh)).unwrap();
	}
	assert!(
		reused,
		"rustc wrote current metadata after every edit: drop the driver's check (driver/src/metadata.rs)"
	);
	std::fs::remove_dir_all(&dir).unwrap();
}
