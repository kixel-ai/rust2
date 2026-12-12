//! Lint the fixture workspace and compare what rust2-lite reports with the `//~` comments in
//! its source, and check that stock rustc reads the fixture's `allow`s without a warning.

use std::path::{Path, PathBuf};
use std::process::{Command, Output};

/// The lints only `--deny-async` reports.
const ASYNC: [&str; 2] = ["async_code", "impl_future"];

fn fixture() -> PathBuf {
	Path::new(&std::env::var_os("CARGO_MANIFEST_DIR").expect("cargo sets it")).join("tests/fixture")
}

/// A target directory and cargo home of the test's own: the fixture has only path
/// dependencies, so a fresh home keeps its cargo off the shared package cache's lock.
/// No rustc wrapper either: the one mbx's Cargo shim sets for the cargo that runs these tests
/// queues each of the fixture's small crates on a host-wide scheduler, behind other builds on
/// a loaded host for minutes past the test's bound. An empty value also overrides
/// `build.rustc-wrapper`.
fn cargo_env(cmd: &mut Command, name: &str) {
	let tmp = PathBuf::from(env!("CARGO_TARGET_TMPDIR"));
	cmd.env("CARGO_TARGET_DIR", tmp.join(format!("lite-{name}")))
		.env("CARGO_HOME", tmp.join(format!("lite-cargo-home-{name}")))
		.env("RUSTC_WRAPPER", "");
}

/// Empty the test's target directory, since cargo replays what an earlier build of
/// rust2-lite reported.
fn fresh(name: &str) {
	let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("lite-{name}"));
	match std::fs::remove_dir_all(&dir) {
		Err(err) if err.kind() != std::io::ErrorKind::NotFound => panic!("removing {}: {err}", dir.display()),
		_ => {}
	}
}

fn lite(name: &str, args: &[&str]) -> Output {
	let mut cmd = Command::new(env!("CARGO_BIN_EXE_rust2-lite"));
	cmd.arg("--manifest-path").arg(fixture().join("Cargo.toml")).args(args);
	cargo_env(&mut cmd, name);
	cmd.output().unwrap()
}

/// What a run reported, as `file:line: lint` with `/` separators, each once per report.
fn reported(output: &Output) -> Vec<String> {
	let stdout = String::from_utf8(output.stdout.clone()).unwrap();
	let mut found: Vec<String> = stdout
		.lines()
		.map(|line| {
			// `file:line:column: rust_lite::lint`
			let (place, lint) = line.split_once(": rust_lite::").expect(line);
			let (place, _column) = place.rsplit_once(':').expect(line);
			format!("{}: {lint}", place.replace('\\', "/"))
		})
		.collect();
	found.sort();
	found
}

/// What the `//~` comments expect, under `--deny-async` or not.
fn expected(deny_async: bool) -> Vec<String> {
	let root = fixture();
	let mut expected = Vec::new();
	let mut dirs = vec![root.clone()];
	while let Some(dir) = dirs.pop() {
		for entry in std::fs::read_dir(&dir).unwrap() {
			let path = entry.unwrap().path();
			let name = path.file_name().unwrap().to_str().unwrap();
			if path.is_dir() && name != "stubs" && name != "target" {
				dirs.push(path);
			} else if name.ends_with(".rs") {
				let relative = path.strip_prefix(&root).unwrap().to_str().unwrap().replace('\\', "/");
				for (i, line) in std::fs::read_to_string(&path).unwrap().lines().enumerate() {
					let Some((_, lints)) = line.split_once("//~ ") else {
						continue;
					};
					for lint in lints.split_whitespace() {
						if deny_async || !ASYNC.contains(&lint) {
							expected.push(format!("{relative}:{}: {lint}", i + 1));
						}
					}
				}
			}
		}
	}
	expected.sort();
	expected
}

fn check(name: &str, deny_async: bool) {
	// Every target, so the test targets the rules skip are compiled.
	let args: &[&str] = match deny_async {
		true => &["--deny-async", "--", "--all-targets"],
		false => &["--", "--all-targets"],
	};
	fresh(name);
	let output = lite(name, args);
	let stderr = String::from_utf8_lossy(&output.stderr);
	assert!(!output.status.success(), "{stderr}");
	assert_eq!(reported(&output), expected(deny_async), "{stderr}");
	// Nothing else: no compile error, and no other lint, each of which names itself once.
	assert!(
		!stderr.contains("cargo failed") && !stderr.contains("error"),
		"{stderr}"
	);
	let others = stderr
		.lines()
		.filter(|l| l.contains("= note: `#[") && !l.contains("rust_lite::"));
	assert_eq!(others.count(), 0, "{stderr}");
}

#[test]
fn boundary() {
	check("boundary", false);
}

#[test]
fn deny_async() {
	check("deny-async", true);
}

/// A crate the boundary rules pass checks again, and fails, once `--deny-async` asks for more,
/// though cargo finds it fresh: the mode is part of what it compiled with.
#[test]
fn mode_reruns_a_fresh_crate() {
	fresh("mode");
	let pass = lite("mode", &["--", "-p", "clean"]);
	assert!(pass.status.success(), "{}", String::from_utf8_lossy(&pass.stderr));
	let fail = lite("mode", &["--deny-async", "--", "-p", "clean"]);
	assert_eq!(reported(&fail), ["clean/src/lib.rs:8: async_code"]);
	// And reports it again from cargo's replay, without recompiling.
	let again = lite("mode", &["--deny-async", "--", "-p", "clean"]);
	assert_eq!(reported(&again), ["clean/src/lib.rs:8: async_code"]);
}

/// A member checked as an unselected dependency is linted once a run selects it, and a
/// selected one's reports are not replayed once a run no longer selects it. A repeated run
/// recompiles nothing.
#[test]
fn selection_relints() {
	fresh("selection");
	let from = |output: &Output, file: &str| reported(output).iter().filter(|r| r.starts_with(file)).count();
	let app = lite("selection", &["--", "-p", "app"]);
	assert_eq!((from(&app, "app/"), from(&app, "src/")), (1, 0));
	let fixture = lite("selection", &["--", "-p", "fixture"]);
	assert_eq!(from(&fixture, "app/"), 0);
	assert!(
		from(&fixture, "src/") > 0,
		"{}",
		String::from_utf8_lossy(&fixture.stderr)
	);
	let again = lite("selection", &["--", "-p", "app"]);
	assert_eq!((from(&again, "app/"), from(&again, "src/")), (1, 0));
	let repeat = lite("selection", &["--", "-p", "app"]);
	assert_eq!(reported(&repeat), reported(&again));
	let stderr = String::from_utf8_lossy(&repeat.stderr);
	assert!(!stderr.contains("Checking"), "{stderr}");
	// `--exclude` alone selects the rest of the workspace, as cargo takes it only with `--workspace`.
	let rest = lite("selection", &["--", "--exclude", "app"]);
	let stderr = String::from_utf8_lossy(&rest.stderr);
	assert!(!stderr.contains("cargo failed"), "{stderr}");
	assert_eq!((from(&rest, "app/"), from(&rest, "clean/")), (0, 0));
	assert!(from(&rest, "src/") > 0, "{stderr}");
}

/// A crate whose metadata rustc would reuse after an edit, which the driver stops after
/// analysis and compiles again, reports each violation once, as does cargo's replay of it.
#[test]
fn recompile_reports_once() {
	let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("lite-recompile-src");
	match std::fs::remove_dir_all(&dir) {
		Err(err) if err.kind() != std::io::ErrorKind::NotFound => panic!("removing {}: {err}", dir.display()),
		_ => {}
	}
	std::fs::create_dir_all(dir.join("src")).unwrap();
	std::fs::write(
		dir.join("Cargo.toml"),
		"[package]\nname = \"recompile\"\nversion = \"0.0.0\"\nedition = \"2024\"\n\n[workspace]\n",
	)
	.unwrap();
	std::fs::write(dir.join("src/lib.rs"), "// a\npub async fn fetch() {}\n").unwrap();
	fresh("recompile");
	let run = || {
		let mut cmd = Command::new(env!("CARGO_BIN_EXE_rust2-lite"));
		cmd.arg("--manifest-path")
			.arg(dir.join("Cargo.toml"))
			// The driver checks for stale metadata only in an incremental session.
			.env("CARGO_INCREMENTAL", "1");
		cargo_env(&mut cmd, "recompile");
		cmd.output().unwrap()
	};
	let once = |output: &Output| {
		let stderr = String::from_utf8_lossy(&output.stderr);
		assert_eq!(reported(output), ["src/lib.rs:2: unboxed_async_boundary"], "{stderr}");
		assert_eq!(stderr.matches("exported `fetch` returns").count(), 1, "{stderr}");
	};
	once(&run());
	// A longer comment keeps the item's line and column, which rustc's metadata alone records.
	std::fs::write(dir.join("src/lib.rs"), "// a longer comment\npub async fn fetch() {}\n").unwrap();
	let edited = run();
	assert!(
		String::from_utf8_lossy(&edited.stderr).contains("Checking"),
		"{}",
		String::from_utf8_lossy(&edited.stderr)
	);
	once(&edited);
	once(&run());
}

/// Stock rustc, without the `rust_lite` tool, skips every `allow` and warns of nothing.
#[test]
fn stock_rustc_reads_the_allows() {
	let mut cmd = Command::new(std::env::var_os("CARGO").unwrap_or_else(|| "cargo".into()));
	cmd.args(["check", "--workspace", "--all-targets", "--manifest-path"])
		.arg(fixture().join("Cargo.toml"))
		.env("RUSTFLAGS", "-Dwarnings")
		.env_remove("RUSTC_WORKSPACE_WRAPPER")
		.env_remove("CARGO_BUILD_WARNINGS");
	fresh("stock");
	cargo_env(&mut cmd, "stock");
	let output = cmd.output().unwrap();
	assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
}
