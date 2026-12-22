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
			"rust_pure::pure requires",
			"unknown rust_pure lint",
			"requires a function body",
			"allow(rust_pure::linear) requires a function body",
			"lib.rs:",
		],
	);
}

/// Every report as its lint, or `unfulfilled`, and the function it names or its source line.
fn reports(stderr: &str) -> Vec<(String, String)> {
	let mut reports = Vec::new();
	let mut lines = stderr.lines();
	while let Some(line) = lines.next() {
		let Some((_, message)) = line.split_once("error: ").or(line.split_once("warning: ")) else {
			continue;
		};
		if let Some(lint) = message.strip_prefix("rust_pure::") {
			let (lint, rest) = lint.split_once(": `").unwrap();
			let (name, _) = rest.split_once("` may panic: ").unwrap();
			reports.push((lint.to_string(), name.to_string()));
		} else if message == "rust2-pure: this expectation is unfulfilled" {
			let place = lines.next().unwrap().rsplit(['/', '\\']).next().unwrap();
			let (place, _column) = place.rsplit_once(':').unwrap();
			reports.push(("unfulfilled".into(), place.to_string()));
		}
	}
	reports.sort();
	reports
}

/// Check that the run reports exactly `expected`, once each.
fn sites(args: &[&str], expected: &[(&str, &str)]) -> String {
	let stderr = check(args, expected.is_empty(), &[]);
	let mut expected: Vec<_> = expected.iter().map(|&(lint, at)| (lint.into(), at.into())).collect();
	expected.sort();
	assert_eq!(reports(&stderr), expected, "{args:?}\n{stderr}");
	stderr
}

const LINTS: [&str; 8] = [
	"bounds", "slice", "overflow", "division", "unwrap", "explicit", "capacity", "unproven",
];

/// `flags`, then the library of the fixture `package` with `features`.
fn library<'a>(flags: &[&'a str], package: &'a str, features: &'a str) -> Vec<&'a str> {
	let cargo = ["--", "--locked", "-p", package, "--lib", "--features", features];
	flags.iter().copied().chain(cargo).collect()
}

#[test]
fn panic_levels() {
	// Each lint on a module, function, statement and expression reports only what it covers.
	let mut denied = Vec::new();
	for lint in LINTS {
		for level in ["module::site", "function", "statement", "expression"] {
			denied.push((lint, format!("levels::{lint}::{level}")));
		}
	}
	let denied: Vec<_> = denied.iter().map(|(lint, name)| (*lint, name.as_str())).collect();
	sites(&library(&["--annotated-only"], "empty", "levels"), &denied);
	// A flag gives no reason, so it can set no level, in a local dependency either.
	let flag = [
		"--",
		"--locked",
		"-p",
		"mixed",
		"--config",
		"build.rustflags='-Arust_pure::panic'",
	];
	let refused = "set the level of rust_pure::panic in the source";
	check(&flag, false, &[refused, "could not compile `clock`"]);
	// By default the public API is covered too, once for each site.
	let all = reports(&check(&library(&["--allow-impure"], "empty", "levels"), false, &[]));
	assert_eq!(all.len(), LINTS.len() * 7, "{all:?}");

	// A denied crate covers private code, and a deny nested in an allow holds.
	let mut denied = Vec::new();
	for lint in LINTS {
		for site in ["public", "private", "nested::again"] {
			denied.push((lint, format!("{lint}::{site}")));
		}
	}
	let denied: Vec<_> = denied.iter().map(|(lint, name)| (*lint, name.as_str())).collect();
	sites(&library(&["--annotated-only"], "strict", "fails"), &denied);

	// A re-export has no other line here to report at.
	for flag in ["--allow-impure", "--annotated-only"] {
		let exported = library(&[flag], "strict", "exports");
		let exported = reports(&check(&exported, false, &["pub use std::time::Instant;"]));
		let sub = ("unwrap".into(), "strict::Instant::sub".into());
		assert!(exported.contains(&sub), "{flag}: {exported:?}");
	}

	// The same sites, each accepted at one level.
	let accepted = sites(&library(&["--allow-impure", "--verbose"], "strict", ""), &[]);
	for lint in LINTS {
		for (level, reason) in [
			("module::site", "accepted module"),
			("function", "accepted function"),
			("statement", "accepted statement"),
			("expression", "accepted expression"),
			("group", "accepted group"),
		] {
			let note = format!("accepting {lint} in {lint}::{level}: {reason}");
			assert!(accepted.contains(&note), "missing {note}\n{accepted}");
		}
	}
}

#[test]
fn panic_promises() {
	let report = sites(
		&library(&["--annotated-only"], "empty", "promises"),
		&[
			("bounds", "promises::calls_unpromising"),
			("bounds", "promises::closes"),
			("bounds", "promises::hands_on"),
			("bounds", "promises::hands_on_pointer"),
			("bounds", "promises::promising"),
			("bounds", "promises::held::CLOSURE"),
			("bounds", "promises::held::CONSTANT"),
			("bounds", "promises::held::POINTER"),
			("division", "promises::calls_halfway"),
			("division", "promises::mixes"),
			("explicit", "promises::drops"),
			("slice", "promises::calls_back"),
			("unproven", "promises::calls_back"),
		],
	);
	assert!(report.contains("through `promises::unpromising`"), "{report}");
	// The public API covers each function it reaches, so each site answers for itself.
	sites(
		&library(&["--allow-impure"], "empty", "promises"),
		&[
			("bounds", "promises::closes"),
			("bounds", "promises::held::CLOSURE"),
			("bounds", "promises::promising"),
			("bounds", "promises::shared"),
			("bounds", "promises::table::Table::decode"),
			("bounds", "promises::unpromising"),
			("division", "promises::halfway"),
			("division", "promises::mix"),
			("explicit", "<promises::Fussy as std::ops::Drop>::drop"),
			("slice", "promises::calls_back"),
			("unproven", "promises::calls_back"),
		],
	);
}

#[test]
fn panic_expectations() {
	let unfulfilled = [
		("unfulfilled", "unfulfilled.rs:3"),
		("unfulfilled", "unfulfilled.rs:9"),
		("unfulfilled", "unfulfilled.rs:15"),
	];
	sites(&library(&["--annotated-only"], "empty", "unfulfilled"), &unfulfilled);
	// Without LLVM, the slice it proves is there to expect.
	let mir = library(&["--annotated-only", "--no-llvm-proof"], "empty", "unfulfilled");
	sites(&mir, &[unfulfilled[0], unfulfilled[2]]);
}

#[test]
fn accepted_dependency() {
	let args = ["--annotated-only", "--verbose", "--", "--locked", "-p", "mixed"];
	let accepted = sites(&args, &[]);
	for note in [
		"accepting bounds in good::audited: audited dependency",
		"accepting bounds in good::stated: audited statement",
	] {
		assert!(accepted.contains(note), "missing {note}\n{accepted}");
	}
	sites(
		&library(&["--annotated-only"], "mixed", "partial"),
		&[("bounds", "partial")],
	);
}

#[test]
fn panic_proofs() {
	let run =
		|flags: &[&'static str], feature, expected: &[(&str, &str)]| sites(&library(flags, "empty", feature), expected);
	let accepted = run(&["--verbose"], "parsers", &[]);
	assert!(accepted.contains("caller validates length"), "{accepted}");
	assert!(accepted.contains("MIR proves that checked cannot panic"), "{accepted}");
	run(&["--annotated-only"], "parsers", &[]);

	// LLVM proves a guarded slice, and one beside an index it keeps. Inline hints and the
	// optimization level both shape the symbol the proof looks up.
	for release in [&[][..], &["--release"]] {
		let args = |flag, package| {
			let cargo = ["--locked", "-p", package, "--lib", "--features", "guard"];
			[&[flag, "--"], release, &cargo].concat()
		};
		let proven = sites(&args("--verbose", "empty"), &[]);
		for name in ["guarded", "beside", "hinted", "forced", "leaf"] {
			let note = format!("LLVM proves that {name} cannot panic");
			assert!(proven.contains(&note), "missing {note}\n{proven}");
		}
		// The proof must also compile a workspace dependency's body to fold its panic.
		sites(&args("--annotated-only", "mixed"), &[]);
	}
	let guards = [
		("slice", "guarded"),
		("slice", "beside"),
		("bounds", "hinted"),
		("bounds", "forced"),
		("bounds", "leaf"),
	];
	run(&["--no-llvm-proof"], "guard", &guards);
	run(&["--allow-panic"], "guard", &[]);
	run(&["--annotated-only"], "item", &[]);
	run(
		&["--annotated-only", "--no-llvm-proof"],
		"item",
		&[("bounds", "prefix")],
	);

	let mut panics = vec![
		("bounds", "first"),
		("bounds", "helper"),
		("bounds", "partial"),
		("bounds", "partial"),
		("bounds", "several"),
		("bounds", "several"),
		("capacity", "capacity"),
		("division", "divide"),
		("division", "several"),
		("explicit", "alternatives"),
		("explicit", "alternatives"),
		("explicit", "comparisons"),
		("explicit", "comparisons"),
		("explicit", "deferred"),
		("explicit", "explicit"),
		("explicit", "several"),
		("overflow", "generated"),
		("overflow", "overflow"),
		("overflow", "several"),
		("overflow", "strict"),
		("slice", "sliced"),
		("slice", "string"),
		("unproven", "callback"),
		("unwrap", "expect"),
		("unwrap", "pair"),
		("unwrap", "pair"),
		("unwrap", "unwrap"),
	];
	let report = run(&["--allow-impure"], "panics", &panics);
	for text in [
		"lib.rs:",
		"use `checked_add`",
		"through `std::option::Option::<T>::unwrap`",
	] {
		assert!(report.contains(text), "missing {text}\n{report}");
	}
	// LLVM folds is_char_boundary's index and chunks' assertion on a constant.
	panics.extend([("bounds", "string"), ("explicit", "mapped_item")]);
	run(&["--allow-impure", "--no-llvm-proof"], "panics", &panics);
	// The release profile checks no overflow.
	let release = [
		"--allow-impure",
		"--",
		"--release",
		"--locked",
		"-p",
		"empty",
		"--lib",
		"--features",
		"panics",
	];
	let release = reports(&check(&release, false, &[]));
	assert!(
		release
			.iter()
			.any(|(lint, name)| lint == "division" && name == "divide")
	);
	assert!(!release.iter().any(|(_, name)| name == "overflow"), "{release:?}");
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
		assert!(!report.contains("round` "), "{report}");
		assert!(!report.contains("std_math` "), "{report}");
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
	sites(
		&library(&["--no-llvm-proof"], "empty", "heap"),
		&[("bounds", "heap::guarded"), ("slice", "heap::guarded")],
	);
	let growth = [("capacity", "heap::reserve"), ("capacity", "heap::push")];
	sites(&library(&[], "empty", "growth"), &growth);
	run(&[], "allocator", true, &[]);
	for (feature, flag, verb) in [
		("allocator/panics", "--allow-impure", "may panic: an explicit"),
		("allocator/clock", "--allow-panic", "reaches foreign import"),
	] {
		let report = run(
			&[flag],
			&format!("allocator,{feature}"),
			false,
			&[&format!("heap::boxed` {verb}"), &format!("heap::try_reserve` {verb}")],
		);
		assert!(!report.contains("heap::release` "), "{report}");
	}
}
