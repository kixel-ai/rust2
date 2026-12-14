use std::ffi::OsString;

use super::*;

pub(crate) fn args(words: &[&str]) -> Vec<OsString> {
	words.iter().map(OsString::from).collect()
}

fn project(name: &str) -> &'static Project {
	PROJECTS.iter().find(|project| project.name == name).unwrap()
}

#[test]
fn recipes_parse_with_their_arguments() {
	assert_eq!(parse(args(&["--help"])).unwrap(), Task::Help);
	assert_eq!(parse(args(&["fix"])).unwrap(), Task::Fix);
	assert_eq!(parse(args(&["manifests"])).unwrap(), Task::Manifests);
	assert_eq!(
		parse(args(&["release", "check"])).unwrap(),
		Task::Check(project("release"))
	);
	assert_eq!(parse(args(&["vango", "lint"])).unwrap(), Task::Lint(project("vango")));
	assert_eq!(
		parse(args(&["driver", "fix"])).unwrap(),
		Task::ProjectFix(project("driver"))
	);
	assert_eq!(
		parse(args(&["vango", "test", "-E", "test(=a b)", ""])).unwrap(),
		Task::Test(project("vango"), args(&["-E", "test(=a b)", ""]))
	);
	assert_eq!(
		parse(args(&["driver", "lite", "--", "-p", "moq-relay"])).unwrap(),
		Task::Driver("rust2-lite", "rust2-lite", args(&["--", "-p", "moq-relay"]))
	);
	assert_eq!(
		parse(args(&["driver", "pure", "--annotated-only"])).unwrap(),
		Task::Driver("rust2-pure", "rust2-pure", args(&["--annotated-only"]))
	);
	assert_eq!(
		parse(args(&["driver", "cancel", "--", "--lib"])).unwrap(),
		Task::Driver("rust2-cancel-driver", "rust2-cancel", args(&["--", "--lib"]))
	);
}

#[test]
fn unknown_or_extra_words_fail() {
	for words in [
		&[][..],
		&["nope"],
		&["release"],
		&["release", "nope"],
		&["release", "lite"],
		&["release", "check", "extra"],
		&["fix", "extra"],
		&["manifests", "extra"],
	] {
		assert!(parse(args(words)).is_err(), "{words:?}");
	}
}

#[test]
fn show_quotes_what_a_shell_would_split() {
	let mut command = Command::new("cargo");
	command
		.env("RUSTUP_TOOLCHAIN", "nightly-2026-11-12")
		.env("PATH", "/bin")
		.env_remove("CARGO")
		.args(["test", "a b", ""]);
	assert_eq!(
		show(&command),
		r#"RUSTUP_TOOLCHAIN=nightly-2026-11-12 cargo test "a b" """#
	);
}

#[test]
fn gate_and_benchmark_commands_keep_their_arguments() {
	assert_eq!(
		parse(args(&["ffi", "moq-c", "--check-surface"])).unwrap(),
		Task::Ffi(ffi::Task::CheckBoth)
	);
	assert_eq!(
		parse(args(&["ffi", "standin", "", "web"])).unwrap(),
		Task::Ffi(ffi::Task::Standin(moq::Facade::Web, None))
	);
	assert_eq!(
		parse(args(&["ts", "bench", "--route", "one=a b", "my checkout"])).unwrap(),
		Task::Ts(ts::Task::Bench(bench::ts::Options {
			checkout: Some("my checkout".into()),
			route: Some("one=a b".into()),
			..Default::default()
		}))
	);
	assert_eq!(parse(args(&["ts", "flate"])).unwrap(), Task::Ts(ts::Task::Flate));
	for invalid in [
		&["ffi", "moq-c", "", "surface", "--check"][..],
		&["ffi", "standin", "", "other"],
		&["ts", "bench", "--route"],
		&["ts", "flate", "extra"],
	] {
		assert!(parse(args(invalid)).is_err());
	}
}
