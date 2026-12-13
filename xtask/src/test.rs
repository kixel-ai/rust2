use std::ffi::OsString;

use super::*;

fn args(words: &[&str]) -> Vec<OsString> {
	words.iter().map(OsString::from).collect()
}

fn project(name: &str) -> &'static Project {
	PROJECTS.iter().find(|project| project.name == name).unwrap()
}

#[test]
fn recipes_parse_with_their_arguments() {
	assert_eq!(parse(args(&["--help"])).unwrap(), Task::Help);
	assert_eq!(parse(args(&["fix"])).unwrap(), Task::Fix);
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
