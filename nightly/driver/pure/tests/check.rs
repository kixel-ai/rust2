//! Run the Cargo surface, including selection changes with shared build artifacts.
use std::{path::PathBuf, process::Command};

fn check(args: &[&str], pass: bool, expected: &[&str]) {
	let fixture = PathBuf::from(std::env::var_os("CARGO_MANIFEST_DIR").unwrap()).join("tests/fixture/Cargo.toml");
	let output = Command::new(env!("CARGO_BIN_EXE_rust2-pure"))
		.arg("--manifest-path")
		.arg(fixture)
		.args(args)
		.env(
			"CARGO_TARGET_DIR",
			PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("pure"),
		)
		.env("RUSTC_WRAPPER", "")
		.output()
		.unwrap();
	let stderr = String::from_utf8(output.stderr).unwrap();
	assert_eq!(output.status.success(), pass, "{args:?}\n{stderr}");
	for pattern in expected {
		assert!(stderr.contains(pattern), "missing {pattern:?} for {args:?}\n{stderr}");
	}
}

#[test]
fn workspace() {
	check(
		&["--verbose", "--", "--locked", "-p", "good"],
		true,
		&[
			"conditional: pure if `R: Read` is pure",
			"R::chunk",
			"audited register barrier",
			"audited return",
		],
	);
	check(
		&["--", "--locked", "-p", "clock"],
		false,
		&[
			"clock::Clock::now",
			"clock::Clock::elapsed",
			"lib.rs:1:",
			"foreign import",
		],
	);
	check(
		&["--deny-impure", "--", "--locked", "-p", "bad"],
		false,
		&[
			"bad::map",
			"hashmap_random_keys",
			"bad::random_state",
			"bad::clock",
			"bad::wall",
			"bad::file",
			"bad::env",
			"bad::thread",
			"bad::assembly",
			"bad::naked",
			"bad::generic`",
			"bad::closure",
			"bad::via_static",
			"bad::generic_drop",
			"bad::impure_pointer",
			"bad::concrete",
			"bad::owned",
			"bad::unknown",
			"bad::object",
			"bad::forwarded",
			"bad::Timer::now",
			"bad::drop_error` reaches foreign import `outside`",
			"bad::through_vtable` reaches foreign import `outside`",
			"bad::future",
			"bad::generic_object",
			"bad::before_panic",
			"unresolved function pointer",
			"foreign import `outside`",
			"inner",
			"lib.rs:",
			"asm!",
		],
	);
	check(
		&["--annotated-only", "--", "--locked", "-p", "bad"],
		false,
		&[
			"selected",
			"collection::select_module",
			"Boundary::select_impl",
			"foreign import `outside`",
		],
	);
	check(
		&["--", "--locked", "-p", "empty", "--bin", "entry"],
		false,
		&["main", "foreign import", "entry.rs:"],
	);
	let mixed = ["--annotated-only", "--", "--locked", "-p", "empty", "-p", "mixed"];
	check(&mixed, true, &[]);
	check(&mixed, true, &[]);
	check(
		&["--annotated-only", "--", "--locked", "-p", "empty"],
		false,
		&["no annotated root"],
	);
}
