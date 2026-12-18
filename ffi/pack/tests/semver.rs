//! `freeze::api` with the real cargo-semver-checks, on a copy of the checkout's rust2-std against
//! itself: a lane of its own, since rustdoc's builds for every target outlast the other tests.

use std::path::{Path, PathBuf};

use rust2_pack::Repo;
use rust2_pack::freeze::{self, Baseline, Break, CRATE, Files, TARGETS, Target};

#[path = "../src/freeze/workspace.rs"]
mod workspace;

/// The files the checkout's crate packages as written, by path.
fn local(dir: &Path, prefix: &str, files: &mut Files) {
	for entry in std::fs::read_dir(dir).unwrap() {
		let entry = entry.unwrap();
		let name = entry.file_name().into_string().unwrap();
		let path = if prefix.is_empty() {
			name
		} else {
			format!("{prefix}/{name}")
		};
		if entry.file_type().unwrap().is_dir() {
			local(&entry.path(), &path, files);
		} else if freeze::packaged(&path) {
			files.insert(path, std::fs::read(entry.path()).unwrap());
		}
	}
}

/// The checkout's crate, and a copy of it in a repository of its own, a member of its workspace.
fn copy(case: &str) -> (Baseline, tempfile::TempDir) {
	let checkout = Repo::discover().unwrap();
	let mut files = Files::new();
	local(&checkout.root().join(CRATE), "", &mut files);
	let baseline = Baseline {
		dir: CRATE.into(),
		files,
	};
	let dir = workspace::create(checkout.root(), case).unwrap();
	freeze::materialize(&baseline, checkout.root(), dir.path()).unwrap();
	(baseline, dir)
}

fn edit(path: PathBuf, old: &str, new: &str) {
	let source = std::fs::read_to_string(&path).unwrap();
	assert!(source.contains(old), "{} lacks {old}", path.display());
	std::fs::write(path, source.replace(old, new)).unwrap();
}

#[test]
fn same_api_passes_on_every_target() {
	// Every target and feature set builds, so a newer patch never fails for want of one.
	let (baseline, dir) = copy("same");
	assert_eq!(freeze::api(dir.path(), &baseline, &TARGETS).unwrap(), None);
}

#[test]
fn dropped_feature_needs_an_abi() {
	let (baseline, dir) = copy("features");
	edit(dir.path().join(CRATE).join("Cargo.toml"), "\nweb = []\n", "\n");
	assert_eq!(
		freeze::api(dir.path(), &baseline, &TARGETS).unwrap(),
		Some(Break::Features(vec!["web".into()]))
	);
}

#[test]
fn rust_only_break_needs_an_abi() {
	let (baseline, dir) = copy("lints");
	// The host's target alone, without features: the others differ only in cfg.
	let rustc = std::process::Command::new("rustc")
		.arg("-vV")
		.current_dir(dir.path())
		.output()
		.unwrap();
	let host = String::from_utf8(rustc.stdout).unwrap();
	let host = host
		.lines()
		.find_map(|line| line.strip_prefix("host: "))
		.unwrap()
		.to_string();
	let target = Target::new(host.leak(), "");
	// `Status::message` crosses no C ABI, so abi.txt keeps, but Rust callers of it break. The
	// crate's own calls still compile, so rustdoc builds and the lint is what fails.
	edit(
		dir.path().join(CRATE).join("lib.rs"),
		"pub fn message(self) -> &'static str {",
		"pub(crate) fn message(self) -> &'static str {",
	);
	let Some(Break::Lints { target: failed, output }) = freeze::api(dir.path(), &baseline, &[target]).unwrap() else {
		panic!("a failed lint");
	};
	assert_eq!(failed, target);
	assert!(
		output.contains("inherent_method_missing") && output.contains("Status::message"),
		"{output}"
	);
	// A failed build on a later target must not become a successful major-bump report.
	let missing = Target::new("missing-target", "");
	let error = freeze::api(dir.path(), &baseline, &[target, missing]).unwrap_err();
	assert!(error.to_string().contains(missing.triple), "{error}");
}
