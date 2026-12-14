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
	if args.contains(&"--bin") {
		assert!(!stderr.contains("conditional:"), "{stderr}");
	}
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
			"conditional: pure if function pointer",
			"conditional: pure if dynamic call `<dyn Read",
			"conditional: pure if dynamic call `dyn for<",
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
			"bad::DefaultClock::tick` reaches foreign import",
			"bad::ImpureDefault::tick` reaches foreign import",
			"bad::Incoming::next` reaches foreign import",
			"bad::System::read` reaches foreign import",
			"bad::generic_callback` reaches foreign import `outside`",
			"bad::generic_owner` reaches foreign import `outside`",
			"bad::PUBLIC_CLOCK` reaches foreign import",
			"bad::generic_map` reaches foreign import",
			"bad::bounded` reaches foreign import `outside`",
			"bad::callback` reaches foreign import `outside`",
			"bad::lazy` reaches foreign import `outside`",
			"bad::deferred` reaches foreign import `outside`",
			"bad::make_obj` reaches foreign import `outside`",
			"bad::reify` reaches foreign import `outside`",
			"bad::dynamic_caller` reaches foreign import `outside`",
			"bad::owner` reaches foreign import `outside`",
			"bad::render` reaches foreign import `outside`",
			"Handle::read` reaches foreign import `outside`",
			"bad::Timer::now",
			"bad::drop_error` reaches foreign import `outside`",
			"bad::through_vtable` reaches foreign import `outside`",
			"bad::future",
			"bad::generic_object` reaches foreign import `outside`",
			"bad::before_panic",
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
	check(
		&["--", "--locked", "-p", "empty", "--lib", "--features", "invalid"],
		false,
		&["unknown rust_pure attribute", "rust_pure::pure requires", "lib.rs:"],
	);
}
