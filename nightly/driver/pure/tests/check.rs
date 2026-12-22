//! Run the Cargo surface, including selection changes with shared build artifacts.
use std::{path::PathBuf, process::Command};

fn check(args: &[&str], pass: bool, expected: &[&str]) -> String {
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
	if args.contains(&"--bin") && !args.contains(&"--annotated-only") {
		assert!(!stderr.contains("conditional:"), "{stderr}");
	}
	assert_eq!(output.status.success(), pass, "{args:?}\n{stderr}");
	for pattern in expected {
		assert!(stderr.contains(pattern), "missing {pattern:?} for {args:?}\n{stderr}");
	}
	stderr
}

#[test]
fn workspace() {
	check(
		&["--allow-panic", "--verbose", "--", "--locked", "-p", "good"],
		true,
		&[
			"conditional: pure if `R: Read` (R::chunk) is pure",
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
		&["--allow-panic", "--", "--locked", "-p", "bad"],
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
			"bad::waker` reaches foreign import `outside`",
			"bad::associated` reaches foreign import `outside`",
			"bad::table` reaches foreign import `outside`",
			"bad::CALLBACKS` reaches foreign import `outside`",
			"bad::item` reaches foreign import `outside`",
			"bad::ids` reaches foreign import `outside`",
			"bad::pass_item` reaches foreign import `outside`",
			"Ticks as std::iter::Iterator>::next` reaches foreign import `outside`",
			"bad::Projected::now` reaches foreign import",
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
	check(
		&["--annotated-only", "--", "--locked", "-p", "empty", "--bin", "entry"],
		true,
		&["conditional: pure if function pointer", "entry.rs:"],
	);
	check(
		&["--annotated-only", "--verbose", "--", "--locked", "-p", "mixed"],
		true,
		&["audited dependency"],
	);
	let mixed = [
		"--annotated-only",
		"--",
		"--locked",
		"--lib",
		"-p",
		"empty",
		"-p",
		"mixed",
	];
	check(&mixed, true, &[]);
	check(&mixed, true, &[]);
	check(
		&["--annotated-only", "--", "--locked", "-p", "empty", "--lib"],
		false,
		&["no annotated root"],
	);
	check(
		&["--", "--locked", "-p", "empty", "--lib", "--features", "invalid"],
		false,
		&[
			"unknown rust_pure attribute",
			"requires a nonempty reason",
			"rust_pure::no_panic takes no arguments",
			"rust_pure::pure requires",
			"unknown rust_pure lint",
			"requires a function body",
			"allow(rust_pure::linear) requires a function body",
			"lib.rs:",
		],
	);
}

#[test]
fn panic_paths() {
	let run = |flags: &[&str], feature, pass, expected: &[&str]| {
		check(
			&[
				flags,
				&["--", "--locked", "-p", "empty", "--lib", "--features", feature],
			]
			.concat(),
			pass,
			expected,
		)
	};
	run(&["--verbose"], "parsers", true, &["caller validates length"]);
	run(&["--annotated-only"], "parsers", true, &[]);
	run(&["--annotated-only"], "item", true, &[]);
	run(&["--no-llvm-proof"], "guard", false, &["guarded", "MIR", "slice"]);
	// Inline hints and the optimization level both shape the symbol the proof looks up.
	for release in [&[][..], &["--release"]] {
		check(
			&[
				&["--"],
				release,
				&["--locked", "-p", "empty", "--lib", "--features", "guard"],
			]
			.concat(),
			true,
			&[],
		);
		// The proof must also compile a workspace dependency's body to fold its trap.
		check(
			&[
				&["--annotated-only", "--"],
				release,
				&["--locked", "-p", "mixed", "--features", "guard"],
			]
			.concat(),
			true,
			&[],
		);
	}
	run(
		&["--annotated-only", "--no-llvm-proof"],
		"item",
		false,
		&["prefix", "bounds"],
	);
	run(&["--allow-panic"], "guard", true, &[]);
	let panic_paths = if cfg!(windows) {
		["decode", "lib.rs:38:?", "first", "lib.rs:43:?"]
	} else {
		["decode", "lib.rs:38:2", "first", "lib.rs:43:2"]
	};
	run(&["--annotated-only"], "panics", false, &panic_paths);
	check(
		&[
			"--",
			"--release",
			"--locked",
			"-p",
			"empty",
			"--lib",
			"--features",
			"panics",
		],
		false,
		&["divide` reaches 1 surviving trap: 1 div-by-zero"],
	);
	for flags in [&[][..], &["--no-llvm-proof"]] {
		let overflow_location = if flags.is_empty() && cfg!(windows) {
			"lib.rs:48:?"
		} else {
			"lib.rs:48:2"
		};
		let report = run(
			flags,
			"panics",
			false,
			&[
				"decode",
				"overflow",
				"unwrap",
				overflow_location,
				"lib.rs:53:",
				"divide",
				"explicit",
				"callback",
				"unverified indirect",
				"deferred",
				"capacity",
				"expect",
				"via_helper",
				"returned_pointer` reaches",
				"returned_item` reaches",
				"mapped_item` reaches",
				"callback_table` reaches",
				"vtable_table` reaches",
				"unwrap/expect",
				"alloc-capacity",
				"slice",
				"div-by-zero",
				"explicit-panic",
			],
		);
		let label = if flags.is_empty() { "surviving" } else { "MIR" };
		assert!(
			report.contains(&format!(
				"several` reaches 5 {label} traps: 2 bounds, 1 overflow, 1 div-by-zero, 1 explicit-panic"
			)),
			"{report}"
		);
		assert!(
			report.contains(&format!("alternatives` reaches 2 {label} traps: 2 explicit-panic")),
			"{report}"
		);
		assert!(
			report.contains(&format!("overflow` reaches 1 {label} trap: 1 overflow")),
			"{report}"
		);
		assert!(
			report.contains(&format!("divide` reaches 1 {label} trap: 1 div-by-zero")),
			"{report}"
		);
		for (root, expected) in [
			("pair", format!("2 {label} traps: 2 unwrap/expect")),
			("strict", format!("1 {label} trap: 1 overflow")),
			// is_char_boundary also indexes a byte until LLVM folds its guard.
			(
				"string",
				if flags.is_empty() {
					"1 surviving trap: 1 slice"
				} else {
					"2 MIR traps: 1 bounds, 1 slice"
				}
				.into(),
			),
			("generated", format!("1 {label} trap: 1 overflow")),
			("comparisons", format!("2 {label} traps: 2 explicit-panic")),
		] {
			assert!(report.contains(&format!("{root}` reaches {expected}")), "{report}");
		}
		if !flags.is_empty() {
			let boundary = report
				.lines()
				.find(|line| line.contains("is_char_boundary ->") && line.contains("MIR bounds"))
				.unwrap();
			assert!(
				boundary.split_once("is_char_boundary ->").unwrap().1.contains(".rs:"),
				"{boundary}"
			);
		}
		let partial = if flags.is_empty() {
			"1 surviving trap"
		} else {
			"2 MIR traps"
		};
		assert!(report.contains(&format!("partial` reaches {partial}")), "{report}");
	}
}

#[test]
fn linear_values_are_consumed() {
	let run = |pkg, feature, pass, expected: &[&str]| {
		check(
			&[
				"--annotated-only",
				"--verbose",
				"--",
				"--locked",
				"-p",
				pkg,
				"--lib",
				"--features",
				feature,
			],
			pass,
			expected,
		)
	};
	run(
		"empty",
		"linear",
		true,
		&["retire acknowledged token", "drain and release frames"],
	);
	run(
		"empty",
		"leaks",
		false,
		&[
			"branch",
			"overwrite",
			"_a",
			"_b",
			"_c",
			"ManuallyDrop<linear::AckToken>",
			"_d",
			"_e",
			"_f",
			"into_iter",
			"drop",
			"forget",
			"ManuallyDrop",
			"discard",
			"clear",
			"pointer",
			"still live `swapped` in linear::regressions::swap_leak",
			"still live `replaced` in linear::regressions::replace_leak",
			"still live `taken` in linear::regressions::local_take",
			"still live `t` in linear::regressions::fake_take",
			"still live `a` in linear::regressions::ambiguous",
			"still live `b` in linear::regressions::ambiguous",
			"still live `s` in linear::regressions::two_phase",
			"still live `s` in linear::regressions::conditional_drain",
			"still live `tokens` in linear::regressions::array_untouched",
			"still live `[linear::AckToken; 2]` in linear::regressions::array_partial",
			"unverified linear call to linear::regressions::Sink::consume in linear::regressions::dispatch",
			"discard in linear::regressions::nested_option",
			"discard in linear::regressions::nested_tuple",
			"discard in linear::regressions::nested_mut",
			"discard in linear::regressions::nested_struct",
			"discard in linear::regressions::nested_cell",
			"discard in linear::regressions::ref_mut",
			"discard in linear::regressions::iter_mut",
			"discard in linear::regressions::guard_mut",
			"as_mut in linear::regressions::option_mut",
			"as_mut in linear::regressions::result_mut",
			"mem::take in linear::regressions::default_take",
			"dropping linear value `_tail` in linear::regressions::recursive",
			"still live `token` in linear::regressions::destructure",
			"indivisible linear value in linear::regressions::partial",
			"erasing linear ownership with a cast in linear::regressions::erase",
			"unverified linear consumer linear::regressions::factory::{closure",
			"unverified linear consumer linear::regressions::capture::{closure",
			"mem::forget in linear::regressions::constant",
			"still live `linear::AckToken` in linear::regressions::promoted",
			"linear::regressions::zero_repeat",
			"overwriting linear value `pair` in linear::regressions::overwrite_some",
		],
	);
	check(
		&[
			"--annotated-only",
			"--",
			"--locked",
			"-p",
			"empty",
			"--bin",
			"linear_mir",
		],
		true,
		&[],
	);
	run("empty", "copy", false, &["cannot mark a Copy type"]);
	run("mixed", "linear", true, &[]);
	run("mixed", "linear,good/copy", false, &["cannot mark a Copy type"]);
	run("mixed", "broken", false, &["unverified linear consumer good::forward"]);
}

#[test]
fn contradictory_flags() {
	for flag in ["--allow-impure", "--allow-panic", "--deny-alloc", "--deny-lock"] {
		check(&["--annotated-only", flag], false, &["usage:"]);
	}
	check(&["--allow-impure", "--allow-panic"], false, &["usage:"]);
	for flag in ["--deny-impure", "--deny-panic", "--llvm-proof"] {
		check(&[flag], false, &["unexpected argument"]);
	}
}

#[test]
fn resource_paths() {
	let run = |flags: &[&str], feature, pass, expected: &[&str]| {
		check(
			&[
				flags,
				&["--", "--locked", "-p", "empty", "--lib", "--features", feature],
			]
			.concat(),
			pass,
			expected,
		)
	};
	run(
		&[
			"--allow-impure",
			"--allow-panic",
			"--deny-alloc",
			"--deny-lock",
			"--verbose",
		],
		"resources",
		true,
		&["startup storage", "setup synchronization"],
	);
	run(
		&["--annotated-only"],
		"violations",
		false,
		&["tick` reaches", "mutex` reaches"],
	);
	let alloc = run(
		&["--allow-impure", "--allow-panic", "--deny-alloc"],
		"violations",
		false,
		&[
			"tick` reaches",
			"violations.rs:5:2",
			"violations.rs:9:2",
			"render` reaches",
			"argument` reaches foreign import `__rust_",
			"release` reaches foreign import `__rust_dealloc`",
			"system` reaches foreign import",
			"audited_lock` reaches",
			"callback` reaches",
			"opaque` reaches",
			"dynamic` reaches",
		],
	);
	let locks = run(
		&["--allow-impure", "--allow-panic", "--deny-lock"],
		"violations",
		false,
		&[
			"mutex` reaches",
			"read` reaches",
			"park` reaches",
			"audited_alloc` reaches",
			"callback` reaches",
			"opaque` reaches",
			"dynamic` reaches",
		],
	);

	#[cfg(target_os = "linux")]
	for report in [&alloc, &locks] {
		for reason in [
			"pid` reaches foreign import `syscall`",
			"unknown` reaches unresolved syscall number",
			"invalid_number` reaches unknown syscall number -1",
		] {
			assert!(report.contains(reason), "{report}");
		}
	}
	#[cfg(target_os = "linux")]
	assert!(
		locks.contains("give_way` reaches locking syscall SYS_sched_yield"),
		"{locks}"
	);
	#[cfg(target_os = "linux")]
	for root in ["mutex", "read", "park"] {
		assert!(
			locks.contains(&format!("{root}` reaches locking syscall SYS_futex")),
			"{locks}"
		);
	}
	#[cfg(target_os = "macos")]
	assert!(locks.contains("dispatch_semaphore_wait"), "{locks}");
	#[cfg(windows)]
	assert!(
		alloc.contains("HeapAlloc") && locks.contains("WaitOnAddress"),
		"{alloc}\n{locks}"
	);
}

#[test]
fn trust_follows_definitions() {
	for flags in [
		&["--allow-panic"][..],
		&["--allow-impure"],
		&["--allow-impure", "--allow-panic", "--deny-lock"],
	] {
		let report = check(
			&[flags, &["--verbose", "--", "--locked", "-p", "foreign"]].concat(),
			false,
			&[
				"foreign import `log`",
				"foreign import `free`",
				"foreign import `__errno_location`",
				"unaudited intrinsic `breakpoint`",
				"trusting own::round",
			],
		);
		assert!(!report.contains("round` reaches"), "{report}");
		assert!(!report.contains("std_math` reaches"), "{report}");
		#[cfg(target_os = "linux")]
		assert!(report.contains("foreign import `syscall`"), "{report}");
	}
}

#[test]
fn allocator_paths() {
	let run = |flags: &[&str], features: &str, pass, expected: &[&str]| {
		check(
			&[
				flags,
				&["--", "--locked", "-p", "empty", "--lib", "--features", features],
			]
			.concat(),
			pass,
			expected,
		)
	};
	run(&[], "heap", true, &[]);
	run(&["--no-llvm-proof"], "heap", false, &["guarded` reaches", "slice"]);
	let growth = run(
		&[],
		"growth",
		false,
		&[
			"reserve` reaches 1 MIR trap: 1 alloc-capacity",
			"push` reaches 1 MIR trap: 1 alloc-capacity",
		],
	);
	for root in ["release", "boxed", "try_reserve", "guarded"] {
		assert!(!growth.contains(&format!("heap::{root}` reaches")), "{growth}");
	}
	run(&[], "allocator", true, &[]);
	for (feature, flag, reason) in [
		("allocator/panics", "--allow-impure", "explicit-panic"),
		("allocator/clock", "--allow-panic", "foreign import"),
	] {
		let report = run(
			&[flag],
			&format!("allocator,{feature}"),
			false,
			&["heap::boxed` reaches", "heap::try_reserve` reaches", reason],
		);
		assert!(!report.contains("heap::release` reaches"), "{report}");
	}
}
