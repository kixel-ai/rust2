//! Translate the fixture crate and compare it, the dependencies it reaches, and its census of
//! refusals, with the expected files beside it. `RUST2_LEAN_BLESS=1` rewrites them instead.

use std::path::{Path, PathBuf};
use std::process::Command;

const FIXTURE: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixture");

/// Run rust2-lean on the fixture, in a target directory and cargo home of its own, so no test's
/// run of the package or its clean of it meets another's.
fn run(name: &str, args: &[&str]) {
	let tmp = PathBuf::from(env!("CARGO_TARGET_TMPDIR"));
	let target = tmp.join(format!("lean-{name}"));
	let status = Command::new(env!("CARGO_BIN_EXE_rust2-lean"))
		.args(args)
		.arg("--manifest-path")
		.arg(Path::new(FIXTURE).join("Cargo.toml"))
		.env("CARGO_TARGET_DIR", target)
		// The fixture has only path dependencies, so a test-local home keeps its cargo off the
		// shared `~/.cargo/.package-cache` lock, which concurrent cargos on a host can hold past
		// nextest's timeout. Rustup's toolchain lookup uses `RUSTUP_HOME`, not this.
		.env("CARGO_HOME", tmp.join(format!("lean-cargo-home-{name}")))
		.status()
		.unwrap();
	assert!(status.success(), "rust2-lean {args:?} failed");
}

fn compare(expected: &str, actual: &Path) {
	let expected = Path::new(FIXTURE).join(expected);
	let got = std::fs::read_to_string(actual).unwrap();
	if std::env::var_os("RUST2_LEAN_BLESS").is_some() {
		std::fs::write(&expected, got).unwrap();
		return;
	}
	let want = std::fs::read_to_string(&expected).unwrap();
	assert!(
		want == got,
		"{} differs from what rust2-lean wrote:\n{got}",
		expected.display()
	);
}

#[test]
fn translates() {
	let out = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("lean-out-{}", std::process::id()));
	run(
		"out",
		&[
			"--out",
			out.to_str().unwrap(),
			"--start-from",
			"crate::Session",
			"--start-from",
			"crate::cases",
			"--start-from",
			"fixture_dep::bodiless",
		],
	);
	// Each crate the translation reaches, in a file of its own.
	let mut written: Vec<String> = std::fs::read_dir(&out)
		.unwrap()
		.map(|e| e.unwrap().file_name().into_string().unwrap())
		.collect();
	written.sort();
	assert_eq!(written, ["Fixture.lean", "FixtureDep.lean", "Kio.lean", "Rust.lean"]);
	for module in ["Fixture.lean", "FixtureDep.lean", "Kio.lean"] {
		compare(module, &out.join(module));
	}
	let prelude = include_str!("../lean/Rust.lean");
	assert_eq!(std::fs::read_to_string(out.join("Rust.lean")).unwrap(), prelude);
}

#[test]
fn refuses() {
	let census = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("lean-census-{}.txt", std::process::id()));
	run(
		"census",
		&[
			"--census",
			census.to_str().unwrap(),
			"--start-from",
			"crate::refused",
			// Named exactly, bodiless functions are refused at their span.
			"--start-from",
			"fixture_dep::bodiless::abs",
			"--start-from",
			"fixture_dep::bodiless::Named::name",
		],
	);
	compare("census.txt", &census);
}
