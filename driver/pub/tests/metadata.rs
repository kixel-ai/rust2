//! A crate the driver compiles incrementally, plainly or with its job, writes the metadata a
//! compile from an empty incremental directory writes, after edits that keep every item's
//! line and column, which rustc alone answers with the last session's metadata.

use std::path::{Path, PathBuf};
use std::process::Command;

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
	// The collect job runs for a local package's crate, named canonically as the CLI names it.
	std::fs::create_dir_all(dir.join("facts")).unwrap();
	let local = [std::fs::canonicalize(&dir).unwrap()];
	std::fs::write(dir.join("local.json"), serde_json::to_vec(&local).unwrap()).unwrap();
	let driver = |job: bool| {
		let mut cmd = Command::new(env!("CARGO_BIN_EXE_rust2-pub"));
		cmd.arg("rustc");
		if job {
			cmd.env("RUST2_PUB_FACTS", dir.join("facts"))
				.env("RUST2_PUB_LOCAL", dir.join("local.json"))
				.env("CARGO_MANIFEST_DIR", &dir);
		}
		cmd
	};
	let sysroot = driver(false).arg("--print").arg("sysroot").output().unwrap();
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
		let clean = compile(&mut driver(false), &fresh, "clean.rmeta");
		std::fs::remove_dir_all(dir.join(&fresh)).unwrap();
		assert_eq!(
			compile(&mut driver(false), "warm", "warm.rmeta"),
			clean,
			"plain, edit {at}"
		);
		// Each job compile, its retry included, writes the crate's facts once.
		std::fs::remove_dir_all(dir.join("facts")).unwrap();
		std::fs::create_dir(dir.join("facts")).unwrap();
		assert_eq!(compile(&mut driver(true), "job", "job.rmeta"), clean, "job, edit {at}");
		assert_eq!(
			std::fs::read_dir(dir.join("facts")).unwrap().count(),
			1,
			"facts, edit {at}"
		);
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
