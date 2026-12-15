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
		("stale_entry", "StaleSlice", "E0499"),
		("retain_vec", "StaleSlice", "E0499"),
		("retain_map", "StaleSlice", "E0499"),
	] {
		let text = fixture(name, &["test", "--yolo"], false);
		assert!(text.contains(trap) && text.contains(&format!("{name}.rs:")), "{text}");
		assert!(fixture(name, &["test"], false).contains(code));
	}
	assert!(fixture("alias", &["test", "--yolo"], true).contains("tier=yolo pass tests=1"));
	assert!(fixture("alias", &["test", "--yolo", "--prove"], false).contains("E0499"));
}

#[test]
fn selection() {
	for (args, count) in [
		(&["test", "arith", "arithmetic", "arith"][..], 1),
		(&["test", "arith", "flow"], 2),
		(&["test", "arith", "--skip", "metic", "flow", "--skip", "missing"], 1),
		(&["test", "absent"], 0),
		(&["test", "--skip", "arith", "--skip", "flow"], 0),
	] {
		let text = fixture("sound", args, true);
		assert!(text.contains(&format!("pass tests={count}")), "{args:?} {text}");
	}
	assert!(fixture("sound", &["test", "--filter", "arith"], false).contains("rust2-vm test"));
}

#[test]
fn proof() {
	let invalid = fixture("sound", &["test", "--prove"], false);
	assert!(invalid.contains("--yolo"), "{invalid}");
	let failed = fixture("prove", &["test", "--yolo", "--prove", "fail"], false);
	assert!(
		failed.contains("tier=yolo fail") && failed.contains("Panic") && !failed.contains("E0382"),
		"{failed}"
	);
	let passed = fixture("prove", &["test", "--yolo", "--prove", "pass"], false);
	assert!(passed.contains("E0382"), "{passed}");
}

#[test]
fn refuses_before_first_test() {
	for options in [&["check"][..], &["test"], &["test", "--yolo"]] {
		let text = fixture("foreign", options, false);
		assert!(text.lines().next().unwrap().contains("foreign.rs:7:"), "{text}");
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
	differential("format", 4);
}

#[test]
fn functions() {
	differential("functions", 5);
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
	assert!(!expected.is_empty(), "{native}");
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

#[test]
fn owned() {
	differential("owned", 4);
}

#[test]
fn constants() {
	differential("constants", 5);
}

#[test]
fn refuses_before_execution() {
	for (name, kind) in [
		("opaque_field", "opaque field"),
		("bad_constant", "foreign ABI call"),
		("bad_clone", "foreign ABI call"),
	] {
		for options in [
			&["check", "--json"][..],
			&["test", "--json"],
			&["test", "--yolo", "--json"],
			&["test", "--yolo", "--prove", "--json"],
		] {
			let output = fixture(name, options, false);
			let report: serde_json::Value = serde_json::from_str(output.lines().next().unwrap()).unwrap();
			assert_eq!(report["outcomes"], serde_json::json!([]), "{output}");
			assert_eq!(report["error"]["kind"], "Refusal", "{output}");
			assert!(
				report["error"]["span"]
					.as_str()
					.unwrap()
					.contains(&format!("{name}.rs:")),
				"{output}"
			);
			assert!(output.contains(kind), "{output}");
		}
	}
}

#[test]
fn individual_results() {
	let dir = PathBuf::from(std::env::var_os("CARGO_MANIFEST_DIR").unwrap()).join("tests/fixture");
	let exe = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("outcomes{}", std::env::consts::EXE_SUFFIX));
	assert!(
		Command::new("rustc")
			.current_dir(dir)
			.args(["--edition=2024", "--test", "outcomes.rs", "-o"])
			.arg(&exe)
			.status()
			.unwrap()
			.success()
	);
	let output = Command::new(exe).arg("--test-threads=1").output().unwrap();
	assert_eq!(output.status.code(), Some(101));
	let native = String::from_utf8(output.stdout).unwrap();
	let mut cases = Vec::new();
	for line in native.lines() {
		let Some((case, status)) = line.strip_prefix("test ").and_then(|s| s.split_once(" ... ")) else {
			continue;
		};
		let name = case.split_whitespace().next().unwrap();

		let success = status == "ok";
		let result = if success { "pass" } else { "fail" };
		let outcome = serde_json::json!({"name":name,"result":result,"should_panic":case.contains("should panic")});
		cases.push(outcome.clone());
		for mode in [&["test"][..], &["test", "--yolo"], &["test", "--yolo", "--prove"]] {
			let args = [mode, &[name, "--json"]].concat();
			let text = fixture("outcomes", &args, success);
			let report: serde_json::Value = serde_json::from_str(text.lines().next().unwrap()).unwrap();
			assert_eq!(report["outcomes"], serde_json::json!([outcome]), "{text}");
			if !success {
				let kind = match name {
					"returns_err" => "ReturnedErr",
					"missing_panic" => "MissingPanic",
					_ => "Panic",
				};
				assert_eq!(report["error"]["kind"], kind, "{text}");
				assert!(
					report["error"]["span"].as_str().unwrap().contains("outcomes.rs:"),
					"{text}"
				);
			}
		}
	}
	assert_eq!(cases.len(), 7, "{native}");
	for mode in [
		&["test", "--json"][..],
		&["test", "--json", "--yolo"],
		&["test", "--json", "--yolo", "--prove"],
	] {
		let text = fixture("outcomes", mode, false);
		let report: serde_json::Value = serde_json::from_str(text.lines().next().unwrap()).unwrap();
		let expected = if mode.contains(&"--prove") {
			&cases[..1]
		} else {
			&cases[..]
		};
		assert_eq!(report["outcomes"], serde_json::json!(expected), "{text}");
		assert_eq!(report["tests"], expected.len(), "{text}");
		assert_eq!(report["error"]["message"], "deliberate_failure", "{text}");
	}
}

#[test]
fn dependency_drop() {
	let dir = PathBuf::from(std::env::var_os("CARGO_MANIFEST_DIR").unwrap()).join("tests/fixture");
	let tmp = PathBuf::from(env!("CARGO_TARGET_TMPDIR"));
	let lib = tmp.join("libdep.rlib");
	let exe = tmp.join(format!("dependency{}", std::env::consts::EXE_SUFFIX));
	let rustc = || {
		let mut cmd = Command::new("rustc");
		cmd.current_dir(&dir).args(["--edition=2024", "-Zmir-opt-level=0"]);
		cmd
	};
	assert!(
		rustc()
			.args(["dep.rs", "--crate-type=rlib", "-Zalways-encode-mir", "-o"])
			.arg(&lib)
			.status()
			.unwrap()
			.success()
	);
	let external = format!("dep={}", lib.display());
	let args = ["--test", "dependency.rs", "--extern", &external];
	assert!(rustc().args(args).arg("-o").arg(&exe).status().unwrap().success());
	assert!(Command::new(&exe).status().unwrap().success());
	for options in [&["test"][..], &["test", "--yolo"], &["test", "--yolo", "--prove"]] {
		for refuse in [false, true] {
			let mut cmd = Command::new(env!("CARGO_BIN_EXE_rust2-vm"));
			cmd.current_dir(&dir)
				.args(options)
				.args(["--json", "--", "--edition=2024", "-Zmir-opt-level=0", "--out-dir"])
				.arg(&tmp)
				.args(args);
			if refuse {
				cmd.args(["--cfg", "refusal"]);
			}
			let output = cmd.output().unwrap();
			let err = String::from_utf8_lossy(&output.stderr);
			assert_eq!(output.status.success(), !refuse, "{err}");
			let report: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
			if refuse {
				assert_eq!(report["outcomes"], serde_json::json!([]), "{err}");
				assert!(err.contains("foreign ABI call") && err.contains("dep.rs:"), "{err}");
			} else {
				assert_eq!(report["tests"], 1);
			}
		}
	}
}

#[test]
fn panic_message() {
	assert!(native_fixture("expected", &["matches"]).contains("38 passed"));
	for options in [&["test"][..], &["test", "--yolo"], &["test", "--yolo", "--prove"]] {
		let matching = [options, &["matches"]].concat();
		assert!(fixture("expected", &matching, true).contains("pass tests=38"));
		let wrong = [options, &["b_expected"]].concat();
		assert!(fixture("expected", &wrong, false).contains("Panic"));
	}
}

#[test]
fn collections() {
	differential("collections", 7);
}

#[test]
fn borrowed() {
	differential("borrowed", 9);
}
