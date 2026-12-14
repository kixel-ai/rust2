//! Exercise rustc callbacks in a fresh process per invocation.

use std::path::PathBuf;
use std::process::Command;

fn fixture(name: &str, options: &[&str], success: bool) -> String {
	let dir = PathBuf::from(std::env::var_os("CARGO_MANIFEST_DIR").unwrap()).join("tests/fixture");
	let output = Command::new(env!("CARGO_BIN_EXE_rust2-vm"))
		.current_dir(dir)
		.args(options)
		.args([
			"--",
			"--edition=2024",
			"--test",
			"-Zmir-opt-level=0",
			"--out-dir",
			env!("CARGO_TARGET_TMPDIR"),
		])
		.arg(format!("{name}.rs"))
		.output()
		.unwrap();
	let text = format!(
		"{}{}",
		String::from_utf8_lossy(&output.stdout),
		String::from_utf8_lossy(&output.stderr)
	);
	assert_eq!(output.status.success(), success, "{text}");
	assert!(!text.contains("internal compiler error"), "{text}");
	text
}

#[test]
fn tiers() {
	for (options, tier) in [
		(&["test"][..], "mir"),
		(&["test", "--yolo"], "yolo"),
		(&["test", "--yolo", "--prove"], "mir"),
	] {
		assert!(fixture("partial", options, true).contains("pass tests=1"));
		assert!(fixture("opaque", options, true).contains("pass tests=1"));
		let result = fixture("sound", options, true);
		assert!(result.contains(&format!("tier={tier} pass tests=2")), "{result}");
	}
}

#[test]
fn traps() {
	for (name, trap, code) in [
		("dangling", "DanglingRef", "E0597"),
		("moved", "UseAfterMove", "E0382"),
		("stale", "StaleSlice", "E0502"),
	] {
		let text = fixture(name, &["test", "--yolo"], false);
		assert!(text.contains(trap) && text.contains(&format!("{name}.rs:")), "{text}");
		assert!(fixture(name, &["test"], false).contains(code));
	}
	assert!(fixture("alias", &["test", "--yolo"], true).contains("tier=yolo pass tests=1"));
	assert!(fixture("alias", &["test", "--yolo", "--prove"], false).contains("E0499"));
}

#[test]
fn proof() {
	let invalid = fixture("sound", &["test", "--prove"], false);
	assert!(invalid.contains("--yolo"), "{invalid}");
	let failed = fixture("prove", &["test", "--yolo", "--prove", "--filter", "fail"], false);
	assert!(
		failed.contains("tier=yolo fail") && failed.contains("Panic") && !failed.contains("E0382"),
		"{failed}"
	);
	let passed = fixture("prove", &["test", "--yolo", "--prove", "--filter", "pass"], false);
	assert!(passed.contains("E0382"), "{passed}");
}

#[test]
fn refuses_before_first_test() {
	for options in [&["check"][..], &["test"], &["test", "--yolo"]] {
		let text = fixture("foreign", options, false);
		assert!(
			text.contains("b_refused -> branch")
				&& text.contains("foreign ABI call")
				&& text.contains("foreign.rs:")
				&& !text.contains("a_panics: Panic"),
			"{text}"
		);
	}
}

#[test]
fn proof_covers_the_rest_of_the_crate() {
	for (name, code) in [("coherence", "E0119"), ("wf", "E0277"), ("unchecked", "E0133")] {
		let result = fixture(name, &["test", "--yolo", "--prove"], false);
		assert!(result.contains(code), "{result}");
	}
}

#[test]
fn sequences() {
	differential("sequences", 4);
}

#[test]
fn formatting() {
	differential("format", 1);
}

#[test]
fn functions() {
	differential("functions", 2);
}

#[test]
fn validates_reified_targets() {
	for options in [&["check"][..], &["test"], &["test", "--yolo"]] {
		let result = fixture("reified", options, false);
		assert!(
			result.contains("table -> bad") && result.contains("foreign ABI call"),
			"{result}"
		);
	}
}

fn native_fixture(name: &str, args: &[&str]) -> String {
	let dir = PathBuf::from(std::env::var_os("CARGO_MANIFEST_DIR").unwrap()).join("tests/fixture");
	let exe = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("{name}{}", std::env::consts::EXE_SUFFIX));
	assert!(
		Command::new("rustc")
			.current_dir(dir)
			.args(["--edition=2024", "--test", &format!("{name}.rs"), "-o"])
			.arg(&exe)
			.status()
			.unwrap()
			.success()
	);
	let native = Command::new(exe).args(args).output().unwrap();
	assert!(native.status.success());
	String::from_utf8(native.stdout).unwrap()
}

fn differential(name: &str, count: usize) {
	assert!(native_fixture(name, &[]).contains(&format!("{count} passed")));
	for options in [&["test"][..], &["test", "--yolo"], &["test", "--yolo", "--prove"]] {
		assert!(fixture(name, options, true).contains(&format!("pass tests={count}")));
	}
}

#[test]
fn literal_cleanup() {
	let native = native_fixture("literals", &["--nocapture", "--test-threads=1", "--format=terse"]);
	let events = |text: &str| {
		text.lines()
			.filter_map(|line| {
				let line = line.trim_start_matches('.');
				(line.starts_with("make ") || line.starts_with("drop ")).then(|| line.to_owned())
			})
			.collect::<Vec<_>>()
	};
	let expected = events(&native);
	assert_eq!(
		expected,
		[
			"make 1", "make 2", "make 4", "drop 4", "drop 1", "drop 2", "make 1", "make 2", "make 3", "drop 2",
			"drop 1"
		]
	);
	for options in [&["test"][..], &["test", "--yolo"], &["test", "--yolo", "--prove"]] {
		let output = fixture("literals", options, true);
		assert_eq!(events(&output), expected, "{output}");
	}
}

#[test]
fn validates_hidden_calls_and_pointers() {
	for options in [&["check"][..], &["test"], &["test", "--yolo"]] {
		for (name, reason) in [
			("pointer", "&raw const v"),
			("unrecognized", "unrecognized vector literal"),
			("bad_drop", "foreign ABI call"),
			("bad_fmt", "foreign ABI call"),
		] {
			let text = fixture(name, options, false);
			assert!(text.contains(&format!("{name}.rs:")) && text.contains(reason), "{text}");
		}
	}
}
