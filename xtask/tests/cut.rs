//! Exercise the release preview against a local origin, without publishing anything.

use std::fs;
use std::process::{Command, Output};

struct Origin(tempfile::TempDir);

impl Origin {
	fn new() -> Self {
		let origin = Self(tempfile::tempdir().unwrap());
		origin.git(&["init", "-q", "-b", "main"]);
		origin.git(&["remote", "add", "origin", "."]);
		origin.write("xtask/Cargo.toml", "");
		origin.write("ffi/release/std.json", r#"{"c":"0.1.0","go":"1.0.0","old":"0.0.1"}"#);
		origin.std("ffi/std", "0.1.5", "\n");
		origin.commit();
		origin.git(&["branch", "release"]);
		origin
	}

	fn command(&self, program: &str) -> Command {
		let mut command = Command::new(program);
		command
			.current_dir(self.0.path())
			.env("GIT_CONFIG_NOSYSTEM", "1")
			.env("GIT_CONFIG_GLOBAL", if cfg!(windows) { "NUL" } else { "/dev/null" })
			.env("GIT_AUTHOR_NAME", "test")
			.env("GIT_AUTHOR_EMAIL", "test@example.com")
			.env("GIT_COMMITTER_NAME", "test")
			.env("GIT_COMMITTER_EMAIL", "test@example.com");
		command
	}

	fn git(&self, args: &[&str]) -> String {
		let out = self.command("git").args(args).output().unwrap();
		assert!(out.status.success(), "git {args:?}: {out:?}");
		String::from_utf8(out.stdout).unwrap().trim().to_owned()
	}

	fn write(&self, path: &str, body: &str) {
		let path = self.0.path().join(path);
		fs::create_dir_all(path.parent().unwrap()).unwrap();
		fs::write(path, body).unwrap();
	}

	fn std(&self, dir: &str, version: &str, newline: &str) {
		self.write(
			&format!("{dir}/Cargo.toml"),
			&format!("[package]\nname = \"rust2-std\"\nversion = \"{version}\"\n").replace('\n', newline),
		);
	}

	fn commit(&self) -> String {
		self.git(&["add", "-A"]);
		self.git(&["commit", "-q", "--allow-empty", "-m", "change"]);
		self.git(&["rev-parse", "HEAD"])
	}

	fn cut(&self) -> Command {
		let mut cmd = self.command(env!("CARGO_BIN_EXE_xtask"));
		cmd.args(["cut", "--dry-run"]);
		cmd
	}

	fn refuses(&self, args: &[&str], reason: &str) {
		let out = self.cut().args(args).output().unwrap();
		assert!(
			!out.status.success() && String::from_utf8_lossy(&out.stderr).contains(reason),
			"{out:?}"
		);
		assert!(out.stdout.is_empty(), "{out:?}");
	}
}

fn preview(out: &Output) -> String {
	assert!(out.status.success(), "{out:?}");
	String::from_utf8(out.stdout.clone()).unwrap()
}

#[test]
fn previews_versions_in_order_and_accepts_a_pinned_commit() {
	let origin = Origin::new();
	let pinned = origin.commit();
	origin.write("ffi/release/std.json", r#"{"c":"0.1.1","go":"2.0.0","web":"0.2.0"}"#);
	origin.std("ffi/std", "0.2.0", "\n");
	origin.write("web/zlib/Cargo.toml", "[package]\nname='rust2-zlib'\nversion='0.1.0'");
	origin.write(
		"web/zlib/wasm/Cargo.toml",
		"[package]\nname='rust2-zlib-core'\nversion='0.0.0'\npublish=false",
	);
	let sha = origin.commit();
	let text = preview(&origin.cut().output().unwrap());
	assert!(text.starts_with(&format!("chore(release): promote main at {}\n", &sha[..12])));
	assert!(
		text.ends_with(
			"| rust2-std | 0.1.5 | 0.2.0 | new ABI line |
| rust2-zlib | none | 0.1.0 | new |
| rust2-zlib-core | none | 0.0.0 | new |
| std package c | 0.1.0 | 0.1.1 |  |
| std package go | 1.0.0 | 2.0.0 | new ABI line |
| std package old | 0.0.1 | none | removed |
| std package web | none | 0.2.0 | new |
"
		),
		"{text}"
	);
	let text = preview(&origin.cut().arg(&pinned[..10]).output().unwrap());
	assert!(text.contains(&format!("main at {pinned} into")));
	assert!(text.ends_with("No package version changes.\n"));
}

#[test]
fn moved_manifests_preserve_versions_and_reject_rollbacks() {
	for newline in ["\n", "\r\n"] {
		let origin = Origin::new();
		origin.git(&["mv", "ffi/std", "old"]);
		origin.std("old", "0.2.5", newline);
		origin.commit();
		origin.git(&["branch", "-f", "release"]);
		origin.git(&["mv", "old", "ffi/std"]);
		origin.std("ffi/std", "0.2.6", newline);
		origin.commit();
		let text = preview(&origin.cut().output().unwrap());
		assert!(text.contains("| rust2-std | 0.2.5 | 0.2.6 |  |"), "{text}");
		origin.std("ffi/std", "0.1.9", newline);
		origin.commit();
		origin.refuses(&[], "rust2-std 0.1.9 is older than the 0.2.5 release holds");
	}
}

#[test]
fn a_conflicting_backport_keeps_mains_exact_tree_and_a_repeatable_commit() {
	let origin = Origin::new();
	origin.git(&["checkout", "-q", "release"]);
	origin.std("ffi/std", "0.1.6", "\n");
	let release = origin.commit();
	origin.git(&["checkout", "-q", "main"]);
	origin.commit();
	origin.refuses(&[], "rust2-std 0.1.5 is older than the 0.1.6 release holds");
	origin.std("ffi/std", "0.1.7", "\n");
	let main = origin.commit();
	let out = origin.cut().output().unwrap();
	assert!(preview(&out).contains("| rust2-std | 0.1.6 | 0.1.7 |  |"));
	let stderr = String::from_utf8(out.stderr).unwrap();
	let promotion = stderr.split_whitespace().rev().nth(2).unwrap();
	assert_eq!(
		origin.git(&["rev-parse", &format!("{promotion}^{{tree}}")]),
		origin.git(&["rev-parse", "main^{tree}"])
	);
	assert_eq!(
		origin.git(&["show", "-s", "--format=%P", promotion]),
		format!("{release} {main}")
	);
	assert_eq!(
		origin.git(&["show", "-s", "--format=%s", promotion]),
		format!("chore(release): promote main at {}", &main[..12])
	);
	let later = "2030-01-01T00:00:00Z";
	let retry = origin
		.cut()
		.env("GIT_AUTHOR_DATE", later)
		.env("GIT_COMMITTER_DATE", later)
		.output()
		.unwrap();
	assert!(retry.status.success(), "{retry:?}");
	assert_eq!(retry.stderr, stderr.as_bytes());
	assert!(origin.git(&["branch", "--list", "promote/*"]).is_empty());
}

#[test]
fn refuses_unknown_off_main_already_released_and_missing_release() {
	let origin = Origin::new();
	origin.refuses(&["nonesuch"], "names no commit");
	origin.refuses(&[], "release already holds");
	origin.git(&["checkout", "-qb", "topic"]);
	let topic = origin.commit();
	origin.refuses(&[&topic], "is not on main");
	origin.git(&["branch", "-d", "release"]);
	origin.refuses(&[], "git fetch");
}

#[test]
fn refuses_bad_versions_records_and_duplicate_crates() {
	let origin = Origin::new();
	origin.std("ffi/std", "0.2.0-rc.1", "\n");
	origin.commit();
	origin.refuses(&[], "rust2-std 0.2.0-rc.1 is not MAJOR.MINOR.PATCH");
	origin.std("ffi/std", "0.2.0", "\n");
	origin.std("duplicate", "0.2.0", "\r\n");
	origin.commit();
	origin.refuses(&[], "holds rust2-std more than once");
	origin.git(&["rm", "-r", "duplicate"]);
	for (record, reason) in [
		(r#"{"go":null}"#, "std.json"),
		(r#"{"go":"01.0.0"}"#, "is not MAJOR.MINOR.PATCH"),
		(r#"{"go":"0.9.9"}"#, "is older than the 1.0.0 release holds"),
	] {
		origin.write("ffi/release/std.json", record);
		origin.commit();
		origin.refuses(&[], reason);
	}
}
