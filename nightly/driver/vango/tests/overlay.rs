//! Each fixture's unit tests compiled as an overlay over its library, against the same crate
//! compiled with stock `--test`: the overlay lists the same tests with the same outcomes, or the
//! driver refuses it, which vango answers with the stock compile.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

/// The driver's exit status when it refuses an overlay.
const REFUSED: i32 = 3;

fn fixture(name: &str) -> PathBuf {
	Path::new(&std::env::var_os("CARGO_MANIFEST_DIR").expect("cargo sets it"))
		.join("tests/fixture")
		.join(name)
}

/// An empty output directory of the test's own.
fn out_dir(name: &str) -> PathBuf {
	let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("overlay").join(name);
	match std::fs::remove_dir_all(&dir) {
		Err(err) if err.kind() != std::io::ErrorKind::NotFound => panic!("removing {}: {err}", dir.display()),
		_ => {}
	}
	std::fs::create_dir_all(&dir).unwrap();
	dir
}

/// The driver in `mode` (plain rustc when empty) over the fixture's crate root.
fn driver(mode: &[&str], name: &str, edition: &str, out: &Path, args: &[&str]) -> Output {
	Command::new(env!("CARGO_BIN_EXE_vango-driver"))
		.args(mode)
		.args([
			"--crate-name",
			name,
			&format!("--edition={edition}"),
			"src/lib.rs",
			"--out-dir",
		])
		.arg(out)
		.args(args)
		.current_dir(fixture(name))
		.output()
		.unwrap()
}

fn success(output: Output) -> Output {
	assert!(
		output.status.success(),
		"{}\n{}",
		output.status,
		String::from_utf8_lossy(&output.stderr)
	);
	output
}

/// Each test's outcome as libtest reports it, as `name ... result`.
fn outcomes(exe: &Path) -> BTreeSet<String> {
	let output = Command::new(exe).arg("--test-threads=1").output().unwrap();
	String::from_utf8(output.stdout)
		.unwrap()
		.lines()
		.filter_map(|line| line.strip_prefix("test "))
		.filter(|line| line.contains(" ... "))
		.map(str::to_owned)
		.collect()
}

fn listing(exe: &Path) -> String {
	String::from_utf8(success(Command::new(exe).arg("--list").output().unwrap()).stdout).unwrap()
}

/// The stock `--test` binary.
fn stock(name: &str, edition: &str) -> PathBuf {
	stock_with(name, edition, &[])
}

fn stock_with(name: &str, edition: &str, args: &[&str]) -> PathBuf {
	let out = out_dir(&format!("{name}-stock"));
	success(driver(
		&[],
		name,
		edition,
		&out,
		&[&["--test", "-C", "extra-filename=-stock"], args].concat(),
	));
	out.join(format!("{name}-stock"))
}

/// The `double_macro` fixture's proc-macro crate, built for `test`, as the arguments that name
/// it: an `--extern`, and the `-L` the library's dependents find it by.
fn double_macro(test: &str) -> [String; 4] {
	let out = out_dir(&format!("double_macro-{test}"));
	success(driver(
		&[],
		"double_macro",
		"2024",
		&out,
		&["--crate-type=proc-macro", "--extern", "proc_macro"],
	));
	let lib = out.join(format!(
		"{}double_macro{}",
		std::env::consts::DLL_PREFIX,
		std::env::consts::DLL_SUFFIX
	));
	[
		"--extern".to_owned(),
		format!("double_macro={}", lib.display()),
		"-L".to_owned(),
		out.display().to_string(),
	]
}

/// The library and its overlay, as vango compiles them: the overlay's binary, or how the
/// driver ended it.
fn overlay(name: &str, edition: &str) -> Result<PathBuf, Output> {
	overlay_with(name, edition, &[])
}

fn overlay_dir(name: &str, edition: &str) -> PathBuf {
	out_dir(&format!("{name}-{edition}-overlay"))
}

#[test]
fn preparing_an_overlay_preserves_other_editions() {
	let artifact = overlay_dir("edition_isolation", "2015").join("lib.rlib");
	std::fs::write(&artifact, b"2015").unwrap();
	overlay_dir("edition_isolation", "2024");
	assert_eq!(std::fs::read(artifact).unwrap(), b"2015");
}

fn overlay_with(name: &str, edition: &str, args: &[&str]) -> Result<PathBuf, Output> {
	let out = overlay_dir(name, edition);
	success(driver(
		&["lib"],
		name,
		edition,
		&out,
		&[
			&[
				"--crate-type=lib",
				"--emit=dep-info,metadata,link",
				"-C",
				"metadata=lib",
				"-C",
				"extra-filename=-lib",
			],
			args,
		]
		.concat(),
	));
	let lib = out.join(format!("lib{name}-lib.rlib"));
	let mut harness = vec!["--test"];
	let adapter_arg;
	if name == "shared" {
		let adapter = out.join("libvango_adapter-fixture.rlib");
		let source = PathBuf::from(std::env::var_os("CARGO_MANIFEST_DIR").unwrap())
			.join("../../../vango/crates/vango/src/harness/adapter.rs");
		success(
			Command::new(env!("CARGO_BIN_EXE_vango-driver"))
				.args([
					"--crate-name",
					"vango_adapter",
					"--crate-type=rlib",
					"--edition=2024",
					"--cfg",
					"borrowed",
				])
				.arg(source)
				.arg("-o")
				.arg(&adapter)
				.output()
				.unwrap(),
		);
		adapter_arg = format!("test={}", adapter.display());
		harness.extend(["--extern", &adapter_arg]);
	}
	let output = driver(
		&["test"],
		name,
		edition,
		&out,
		&[
			&harness[..],
			&[
				"-C",
				"metadata=overlay",
				"-C",
				"extra-filename=-overlay",
				"--extern",
				&format!("__vango_lib={}", lib.display()),
			],
			args,
		]
		.concat(),
	);
	if output.status.success() {
		Ok(out.join(format!("{name}-overlay")))
	} else {
		Err(output)
	}
}

fn refused(name: &str, edition: &str, reason: &str) {
	refused_with(name, edition, &[], reason);
}

fn refused_with(name: &str, edition: &str, args: &[&str], reason: &str) {
	let output = overlay_with(name, edition, args).expect_err("the driver refuses the overlay");
	let stderr = String::from_utf8_lossy(&output.stderr);
	assert_eq!(output.status.code(), Some(REFUSED), "{stderr}");
	assert!(stderr.contains(reason), "expected `{reason}` in:\n{stderr}");
}

#[test]
fn overlay_runs_the_crates_own_tests() {
	let stock = stock("shared", "2024");
	let overlay =
		overlay("shared", "2024").unwrap_or_else(|output| panic!("{}", String::from_utf8_lossy(&output.stderr)));
	assert_eq!(listing(&overlay), listing(&stock));
	let expected = outcomes(&stock);
	assert!(expected.contains("tests::fails_in_both ... FAILED"), "{expected:?}");
	assert!(
		expected.contains("tests::ignored ... ignored, fixture: ignored in both"),
		"{expected:?}"
	);
	assert_eq!(outcomes(&overlay), expected);
}

#[test]
fn a_macro_defining_tests_outside_test_code_is_refused() {
	// Its tests are in stock's listing but no overlay keeps their expansion.
	assert!(listing(&stock("macro_tests", "2024")).contains("two: test"));
	refused("macro_tests", "2024", "the overlay lacks tests the crate defines");
}

#[test]
fn library_code_that_test_builds_change_is_refused() {
	refused("cfg_not_test", "2024", "exists only outside `cfg(test)`");
	refused(
		"cfg_attr_test",
		"2024",
		"`#[cfg_attr(test, derive(Debug))]` in library code",
	);
	refused("cfg_macro", "2024", "`cfg!` reads `cfg(test)` in library code");
	refused(
		"cfg_attr_nested",
		"2024",
		"`#[cfg_attr(all(), cfg(not(test)))]` in library code",
	);
}

#[test]
fn test_items_that_could_shadow_library_names_are_refused() {
	// Stock's library code calls the test's `Some`; the overlay's calls the prelude's.
	for name in ["test_shadow", "test_glob"] {
		assert!(outcomes(&stock(name, "2024")).contains("sees_the_shadow ... ok"));
	}
	refused(
		"test_shadow",
		"2024",
		r#"test items ["crate::Some"] could shadow what library code names through a prelude"#,
	);
	refused("test_glob", "2024", "`crate` has a test-only glob import or macro call");
}

#[test]
fn library_code_that_expands_differently_under_test_is_refused() {
	// Stock's library code reads the included file's test answer and imports the mock; the
	// overlay's rlib would read the library answer and call the real clock.
	assert!(outcomes(&stock("include_cfg", "2024")).contains("tests::sees_the_test_answer ... ok"));
	refused(
		"include_cfg",
		"2024",
		"`crate::answer` expands differently under `cfg(test)`",
	);
	let double_macro = double_macro("refused");
	let args = double_macro.each_ref().map(String::as_str);
	assert!(outcomes(&stock_with("double", "2024", &args)).contains("tests::sees_the_mock ... ok"));
	refused_with(
		"double",
		"2024",
		&args,
		"`use clock::Clock;` in `crate` expands differently under `cfg(test)`",
	);
}

#[test]
fn a_foreign_macro_that_expands_the_same_keeps_the_overlay() {
	let double_macro = double_macro("kept");
	let args = double_macro.each_ref().map(String::as_str);
	let stock = stock_with("foreign_same", "2024", &args);
	let overlay = overlay_with("foreign_same", "2024", &args)
		.unwrap_or_else(|output| panic!("{}", String::from_utf8_lossy(&output.stderr)));
	// The library recorded its expansion, which the overlay's check then matched.
	let file = std::fs::read_to_string(overlay.with_file_name("foreign_same-lib.vango")).unwrap();
	assert!(file.contains(r#""expansion":["#), "{file}");
	let expected = outcomes(&stock);
	assert_eq!(expected.len(), 2, "{expected:?}");
	assert_eq!(outcomes(&overlay), expected);
}

#[test]
fn edition_2015_is_refused() {
	refused("cfg_macro", "2015", "edition 2015");
}

#[test]
fn an_overlay_that_does_not_compile_fails() {
	// A test-only impl of the library's type would be a foreign impl in the overlay.
	stock("inherent", "2024");
	let output = overlay("inherent", "2024").expect_err("the overlay cannot compile");
	assert_ne!(output.status.code(), Some(0));
}
