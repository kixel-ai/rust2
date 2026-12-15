use super::{Tests, built, key};

/// A step running a driver's launcher keys on the driver beside it too, so an edit to the
/// translator alone, which leaves the launcher's bytes as they were, replays no stale stamp.
#[test]
fn a_launcher_keys_on_its_driver() {
	let root = std::env::temp_dir().join(format!("rust2-step-launcher-{}", std::process::id()));
	let _ = std::fs::remove_dir_all(&root);
	let bin = root.join("target/debug");
	std::fs::create_dir_all(root.join("target/tmp")).unwrap();
	std::fs::create_dir_all(&bin).unwrap();
	let tmp: &'static str = root.join("target/tmp").to_str().unwrap().to_string().leak();
	let tests = Tests::new("tool", "/unused", tmp);
	let exe = std::env::consts::EXE_SUFFIX;
	let launcher = bin.join(format!("tool{exe}"));
	let driver = bin.join(format!("tool-driver{exe}"));
	std::fs::write(&launcher, "launcher").unwrap();
	std::fs::write(&driver, "driver").unwrap();
	let launcher = std::fs::canonicalize(&launcher).unwrap();
	let before = built(&tests, &launcher).unwrap();
	// Another length, so the digest of this process's last build of it is not reused.
	std::fs::write(&driver, "the edited driver").unwrap();
	let after = built(&tests, &launcher).unwrap();
	assert_ne!(before, after, "an edit to the driver alone kept the launcher's key");
	// A check that runs the launcher itself, as the fixture tests' `unless_passed` do, names it
	// among its reads rather than as the program.
	let runner = bin.join(format!("fixtures{exe}"));
	std::fs::write(&runner, "tests").unwrap();
	let check = std::process::Command::new(std::fs::canonicalize(&runner).unwrap());
	let read = key(&tests, &check, &[&launcher]);
	std::fs::write(&driver, "the driver edited again").unwrap();
	assert_ne!(
		read,
		key(&tests, &check, &[&launcher]),
		"an edit to the driver alone kept the key of a check reading its launcher"
	);
	// The stable exporter and nightly extractor need not share a target directory.
	let helper = root.join(format!("rust2-extract{exe}"));
	std::fs::write(&helper, "extract").unwrap();
	let mut export = std::process::Command::new(&launcher);
	export.env("RUST2_EXTRACT", &helper);
	let before = key(&tests, &export, &[]);
	std::fs::write(&helper, "edited extractor").unwrap();
	assert_ne!(before, key(&tests, &export, &[]));
	std::fs::remove_dir_all(root).unwrap();
}

#[cfg(unix)]
#[test]
fn warm_stamp_tracks_tool_environment_and_optional_inputs() {
	use std::{fs, os::unix::fs::PermissionsExt, process::Command};
	const CHILD: &str = "RUST2_STEP_TEST_DIR";
	let name = "test::warm_stamp_tracks_tool_environment_and_optional_inputs";
	if let Some(dir) = std::env::var_os(CHILD) {
		let root = std::path::PathBuf::from(dir);
		let tests = Tests::new("tool", "/unused/tests", "/unused/target/tmp");
		let step = super::Step {
			tests: &tests,
			stamp: &root.join("stamp"),
			reads: &[&root.join("@types")],
			writes: &[],
		};
		let output = step.compile(&mut Command::new(root.join("tool")));
		assert_eq!(output.stdout, std::env::var("EXPECTED").unwrap().as_bytes());
		return;
	}
	let root = std::env::temp_dir().join(format!("rust2-step-warm-{}", std::process::id()));
	fs::create_dir(&root).unwrap();
	let tool = root.join("tool");
	let install = |value| {
		let script = format!(
			r#"#!/bin/sh
if [ "$1" = --version ]; then
	echo 1
else
	printf '{value}%s' "$SOURCE_DATE_EPOCH"
	if [ -d "${{0%/*}}/@types" ]; then printf types; fi
fi
"#
		);
		fs::write(&tool, script).unwrap();
		fs::set_permissions(&tool, fs::Permissions::from_mode(0o755)).unwrap();
	};
	let run = |epoch, expected| {
		Command::new(std::env::current_exe().unwrap())
			.args(["--exact", name])
			.env(CHILD, &root)
			.env("SOURCE_DATE_EPOCH", epoch)
			.env("EXPECTED", expected)
			.status()
			.unwrap()
			.success()
	};
	install("a");
	assert!(run("1", "a1"));
	install("b");
	let changed = run("1", "b1");
	let epoch = run("2", "b2");
	fs::create_dir(root.join("@types")).unwrap();
	assert!(run("2", "b2types"));
	fs::remove_dir_all(root).unwrap();
	assert!(changed && epoch);
}
