use super::*;
use crate::scratch::Scratch;

const MANIFEST: &str = "[package]\nname = \"rust2-std\"\nversion = \"{}\"\nedition = \"2021\"\nexclude = [\"/bench\"]\n\n[lib]\npath = \"lib.rs\"\n";

fn manifest(version: &str) -> String {
	MANIFEST.replace("{}", version)
}

/// The checkout's crate at `version`, with `abi` and `lib`.
fn write(scratch: &Scratch, version: &str, abi: &str, lib: &str) {
	scratch.write("ffi/std/Cargo.toml", manifest(version));
	scratch.write("ffi/std/abi.txt", abi);
	scratch.write("ffi/std/lib.rs", lib);
}

/// A repository whose `release` branch holds rust2-std at `version` with `abi`.
fn release(version: &str, abi: &str) -> Scratch {
	let scratch = Scratch::new();
	write(&scratch, version, abi, &format!("// {version}\n"));
	scratch.commit("release");
	scratch.git(&["branch", "release"]);
	scratch
}

fn verdict(scratch: &Scratch) -> Result<Freeze> {
	freeze(&scratch.repo, "release")
}

#[test]
fn release_freezes_abi_within_its_number() {
	// main changes an ABI release holds only through a new minor version.
	let scratch = release("0.2.0", "abi 2\n");
	write(&scratch, "0.2.1", "abi 2\n", "// changed\n");
	assert!(matches!(verdict(&scratch).unwrap(), Freeze::Patch { .. }));
	write(&scratch, "0.2.1", "abi 2\nchanged\n", "// changed\n");
	let error = verdict(&scratch).unwrap_err().to_string();
	assert!(
		error.starts_with("rust2-std changes abi.txt from 0.2.0's, which release holds within ABI 2: bump ABI"),
		"{error}"
	);
	write(&scratch, "0.3.0", "abi 3\n", "// changed\n");
	assert!(matches!(verdict(&scratch).unwrap(), Freeze::Free));
}

#[test]
fn release_checks_a_newer_patchs_api_against_its_crate() {
	let scratch = release("0.2.0", "abi 2\n");
	write(&scratch, "0.2.1", "abi 2\n", "// 0.2.1\n");
	let Freeze::Patch { baseline } = verdict(&scratch).unwrap() else {
		panic!("a newer patch")
	};
	assert_eq!(baseline.dir, "ffi/std");
	assert_eq!(baseline.files["lib.rs"], b"// 0.2.0\n");
}

#[test]
fn release_checks_no_api_under_its_version_or_on_another_line() {
	let scratch = release("0.2.0", "abi 2\n");
	write(&scratch, "0.2.0", "abi 2\n", "// 0.2.0\n");
	assert!(matches!(verdict(&scratch).unwrap(), Freeze::Held));
	write(&scratch, "0.3.0", "abi 3\n", "// changed\n");
	assert!(matches!(verdict(&scratch).unwrap(), Freeze::Free));
}

#[test]
fn release_without_the_crate_freezes_nothing() {
	let scratch = Scratch::new();
	scratch.write("README.md", "no crate\n");
	scratch.commit("release");
	scratch.git(&["branch", "release"]);
	write(&scratch, "0.2.0", "abi 2\nchanged\n", "");
	assert!(matches!(verdict(&scratch).unwrap(), Freeze::Free));
}

#[test]
fn a_missing_release_fails() {
	let scratch = Scratch::new();
	write(&scratch, "0.2.0", "abi 2\n", "");
	scratch.commit("main");
	assert_eq!(verdict(&scratch).unwrap_err().to_string(), "release names no commit");
}

#[test]
fn released_files_are_the_committed_packaged_ones() {
	let scratch = Scratch::new();
	for (path, body) in [
		("Cargo.toml", "[package]\nname = \"rust2-std\"\n"),
		("abi.txt", "abi 2\n"),
		("src/lib.rs", "// lib\n"),
		(".hidden", "x\n"),
		("Cargo.lock", "# resolved\n"),
		("target/debug/out", "built\n"),
	] {
		scratch.write(&format!("ffi/std/{path}"), body);
	}
	scratch.write("other.txt", "not the crate\n");
	scratch.commit("crate");
	scratch.write("ffi/std/abi.txt", "abi 2\nregenerated\n");
	let files = released(&scratch.repo, "HEAD", "ffi/std").unwrap();
	let expected: Files = [
		("Cargo.toml", "[package]\nname = \"rust2-std\"\n"),
		("abi.txt", "abi 2\n"),
		("src/lib.rs", "// lib\n"),
	]
	.into_iter()
	.map(|(path, body)| (path.to_string(), body.as_bytes().to_vec()))
	.collect();
	assert_eq!(files, expected);
}

#[test]
fn a_moved_crate_is_frozen_where_the_ref_held_it() {
	let scratch = Scratch::new();
	scratch.write("ffi/runtime/std/Cargo.toml", manifest("0.2.0"));
	scratch.write("ffi/runtime/std/abi.txt", "abi 2\n");
	scratch.write("ffi/runtime/std/lib.rs", "// 0.2.0\n");
	scratch.write("Cargo.toml", "[package]\nname = \"other\"\n");
	scratch.commit("crate");
	scratch.git(&["branch", "release"]);
	scratch.git(&["mv", "ffi/runtime/std", "ffi/std"]);
	scratch.write("ffi/std/Cargo.toml", manifest("0.2.1"));
	let Freeze::Patch { baseline } = verdict(&scratch).unwrap() else {
		panic!("a newer patch")
	};
	assert_eq!(baseline.dir, "ffi/runtime/std");
	assert_eq!(
		baseline.files.keys().collect::<Vec<_>>(),
		["Cargo.toml", "abi.txt", "lib.rs"]
	);
	scratch.write("ffi/std/abi.txt", "abi 2\nchanged\n");
	assert!(verdict(&scratch).unwrap_err().to_string().contains("changes abi.txt"));
}

#[test]
fn version_is_canonical_with_u64_components() {
	let max = u64::MAX;
	let over = u128::from(u64::MAX) + 1;
	for version in [
		"1.0.0".to_string(),
		"0.1".into(),
		"0.1.0.0".into(),
		"0.01.0".into(),
		"0.1.00".into(),
		"0.-1.0".into(),
		"0.1.+1".into(),
		"0.1.0-pre".into(),
		"0.1.0+build".into(),
		"0.١.0".into(),
		format!("0.{over}.0"),
		format!("0.1.{over}"),
	] {
		let error = version.parse::<Version>().unwrap_err().to_string();
		assert_eq!(
			error,
			format!("{version} is not 0.<ABI>.<patch> with unsigned 64-bit components")
		);
	}
	assert_eq!(
		format!("0.{max}.{max}").parse::<Version>().unwrap(),
		Version { abi: max, patch: max }
	);
	assert!("0.1.10".parse::<Version>().unwrap() > "0.1.9".parse().unwrap());
}

#[test]
fn rustflags_keep_the_callers_as_cargo_reads_them() {
	let ours = "--cap-lints=warn\x1f-Awarnings";
	assert_eq!(rustflags(None, None), ours);
	assert_eq!(
		rustflags(None, Some(" -Ca  -Cb ".into())),
		format!("-Ca\x1f-Cb\x1f{ours}")
	);
	// A set CARGO_ENCODED_RUSTFLAGS, empty included, wins over RUSTFLAGS.
	assert_eq!(
		rustflags(Some("-Cc".into()), Some("-Ca".into())),
		format!("-Cc\x1f{ours}")
	);
	assert_eq!(rustflags(Some(String::new()), Some("-Ca".into())), ours);
}

#[test]
fn report_without_a_tag_needs_nothing() {
	let scratch = release("0.2.0", "abi 2\n");
	assert_eq!(
		report(&scratch.repo).unwrap(),
		serde_json::json!([{"package": "rust2-std", "bump": "none"}])
	);
}

#[test]
fn report_reads_the_newest_tag_whatever_the_versions() {
	let scratch = Scratch::new();
	write(&scratch, "0.1.9", "abi 1\n", "// 0.1.9\n");
	scratch.commit("0.1.9");
	scratch.git(&["tag", "rust2-std-v0.1.9"]);
	write(&scratch, "0.1.10", "abi 1 patched\n", "// 0.1.10\n");
	scratch.commit("0.1.10");
	scratch.git(&["tag", "rust2-std-v0.1.10"]);
	// Other packages' tags share the prefix only up to their own name, and a prerelease is none.
	scratch.git(&["tag", "rust2-std-c-v9.0.0"]);
	scratch.git(&["tag", "rust2-std-v0.9.0-rc.1"]);
	assert_eq!(newest_tag(&scratch.repo).unwrap().as_deref(), Some("rust2-std-v0.1.10"));

	// The tag's crate as written is none, with no rustdoc builds.
	assert_eq!(
		report(&scratch.repo).unwrap(),
		serde_json::json!([{"package": "rust2-std", "bump": "none"}])
	);

	// A changed abi.txt is major before the planner has bumped any version.
	write(&scratch, "0.1.10", "abi 2\n", "// 0.1.10\n");
	assert_eq!(
		report(&scratch.repo).unwrap(),
		serde_json::json!([{
			"package": "rust2-std",
			"bump": "major",
			"breaks": ["abi.txt changed since rust2-std-v0.1.10"],
		}])
	);
}

#[test]
fn a_moved_release_rejects_rollback_on_and_across_abi_lines() {
	for newline in ["\n", "\r\n"] {
		let scratch = Scratch::new();
		scratch.write("old/Cargo.toml", manifest("0.3.1").replace('\n', newline));
		scratch.write("old/abi.txt", "abi 3\n");
		scratch.commit("release");
		scratch.git(&["branch", "release"]);
		for older in ["0.3.0", "0.2.9"] {
			write(&scratch, older, "abi 3\n", "");
			let error = check(&scratch.repo, "release").unwrap_err().to_string();
			assert!(
				error.contains(&format!("{older} is older than the 0.3.1 release holds")),
				"{error}"
			);
		}
	}
}

#[test]
fn cargo_freezes_the_packaged_files_in_a_workspace_member_and_a_backport() {
	let scratch = Scratch::new();
	scratch.write("Cargo.toml", "[workspace]\nmembers = [\"ffi/std\"]\nresolver = \"3\"\n");
	scratch.write(
		"ffi/std/Cargo.toml",
		manifest("0.3.0").replace("[lib]", "workspace = \"../..\"\n[lib]"),
	);
	scratch.write("ffi/std/abi.txt", "abi 3\n");
	scratch.write("ffi/std/lib.rs", "pub fn f() {}\n");
	scratch.write("ffi/std/bench/run.rs", "fn main() {}\n");
	scratch.write("ffi/std/src/old.rs", "");
	scratch.commit("release");
	scratch.git(&["branch", "release"]);
	scratch.write("ffi/std/bench/run.rs", "fn main() { /* excluded */ }\n");
	check(&scratch.repo, "release").unwrap();
	scratch.write("ffi/std/src/new.rs", "");
	std::fs::remove_file(scratch.path().join("ffi/std/src/old.rs")).unwrap();
	scratch.write("ffi/std/lib.rs", "pub fn g() {}\n");
	for branch in ["main", "backport"] {
		if branch == "backport" {
			scratch.git(&["checkout", "-q", "-b", "backport", "release"]);
			scratch.commit("backport");
		}
		let error = check(&scratch.repo, "release").unwrap_err().to_string();
		assert!(
			error.contains("changes lib.rs, src/new.rs, src/old.rs under 0.3.0, the version release holds"),
			"{error}"
		);
	}
}

#[test]
fn a_moved_crates_original_manifest_counts_with_either_line_ending() {
	for newline in ["\n", "\r\n"] {
		let scratch = Scratch::new();
		let manifest = format!("{}\n[workspace]\n", manifest("0.2.0")).replace('\n', newline);
		scratch.write("old/Cargo.toml", &manifest);
		scratch.write("old/abi.txt", "abi 2\n");
		scratch.write("old/lib.rs", "");
		scratch.commit("release");
		scratch.git(&["branch", "release"]);
		std::fs::create_dir(scratch.path().join("ffi")).unwrap();
		scratch.git(&["mv", "old", CRATE]);
		check(&scratch.repo, "release").unwrap();
		scratch.write("ffi/std/Cargo.toml", format!("{manifest}# changed{newline}"));
		let error = check(&scratch.repo, "release").unwrap_err().to_string();
		assert!(error.contains("changes Cargo.toml under 0.2.0"), "{error}");
	}
}

#[test]
fn licenses_are_frozen_by_contents_and_unchanged_tags_need_no_rustdoc() {
	let scratch = Scratch::new();
	write(&scratch, "0.2.0", "abi 2\n", "");
	scratch.write("LICENSE-MIT", b"original\n");
	#[cfg(unix)]
	use std::os::unix::fs::symlink;
	#[cfg(windows)]
	use std::os::windows::fs::symlink_file as symlink;
	// Windows stores the relative link target verbatim and only follows native separators.
	let target = Path::new("..").join("..").join("LICENSE-MIT");
	symlink(target, scratch.path().join("ffi/std/LICENSE-MIT")).unwrap();
	scratch.commit("release");
	scratch.git(&["tag", "rust2-std-v0.2.0"]);
	check(&scratch.repo, "HEAD").unwrap();
	assert_eq!(
		report(&scratch.repo).unwrap(),
		serde_json::json!([{"package": NAME, "bump": "none"}])
	);
	scratch.write("LICENSE-MIT", b"modified\n");
	let error = check(&scratch.repo, "HEAD").unwrap_err().to_string();
	assert!(error.contains("changes LICENSE-MIT under 0.2.0"), "{error}");
}

#[test]
fn semver_workspaces_are_isolated_and_reuse_clean_paths() {
	let root = tempfile::tempdir().unwrap();
	let create = || workspace::create(root.path(), "baseline").unwrap();
	let first = create();
	let path = first.path().to_owned();
	assert!(path.starts_with(root.path().canonicalize().unwrap()));
	std::fs::write(path.join("edit"), "changed").unwrap();
	let second = create();
	assert!(!second.path().join("edit").exists());
	drop(first);
	let next = create();
	assert_eq!(next.path(), path);
	assert!(!next.path().join("edit").exists());
	assert!(second.path().is_dir());
}
