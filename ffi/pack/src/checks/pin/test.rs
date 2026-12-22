use super::*;
use crate::scratch::Scratch;

#[test]
fn only_cuts_on_release_pass() {
	let scratch = Scratch::new();
	let commit = |message: &str| {
		scratch.commit(message);
		head(&scratch)
	};
	let before = commit("before release");
	let root = commit("release created here");
	scratch.git(&["branch", "release"]);
	let merged = commit("main, promoted");
	let unreleased = commit("main, never promoted");
	scratch.git(&["switch", "-q", "release"]);
	scratch.git(&["merge", "-q", "--no-ff", "-m", "cut", &merged]);
	let promotion = head(&scratch);
	let backport = commit("backport");
	let repo = scratch.path().to_str().unwrap();
	for sha in [&root, &promotion, &backport] {
		cut(repo, sha, &root).unwrap();
	}
	for sha in [&before, &merged, &unreleased] {
		let error = cut(repo, sha, &root).unwrap_err().to_string();
		assert!(error.contains(&format!("rust2 {sha} is no cut")), "{error}");
	}
	// A root release's history lacks, rather than one no commit is a cut after.
	let error = cut(repo, &root, &unreleased).unwrap_err().to_string();
	assert!(error.contains("lacks its root cut"), "{error}");
}

#[test]
fn refuses_what_is_no_full_sha() {
	for sha in ["", "250bf78b9bf9", "release", &ROOT.to_uppercase(), &format!("{ROOT}0")] {
		let error = check("unread", sha).unwrap_err().to_string();
		assert!(error.contains("no full commit SHA"), "{error}");
	}
}

/// `package.py` writes the same root into each caller's own check.
#[test]
fn the_root_is_the_one_callers_check() {
	let python = include_str!("../../../../release/package.py");
	assert!(python.contains(&format!("\nRELEASE_ROOT = \"{ROOT}\"\n")));
}

fn head(scratch: &Scratch) -> String {
	let head = output(
		Command::new("git")
			.arg("-C")
			.arg(scratch.path())
			.args(["rev-parse", "HEAD"]),
	)
	.unwrap();
	String::from_utf8(head).unwrap().trim().to_owned()
}
