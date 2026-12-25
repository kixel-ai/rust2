//! Exercise the launcher with recording tools in place of a nightly build and SwoleSim.
#![cfg(unix)]

use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::Path;
use std::process::Command;

fn fixture() -> tempfile::TempDir {
	let root = tempfile::tempdir().unwrap();
	for dir in ["xtask", "nightly", "ffi", "bin"] {
		fs::create_dir_all(root.path().join(dir)).unwrap();
	}
	fs::write(root.path().join("xtask/Cargo.toml"), "").unwrap();
	fs::write(
		root.path().join("nightly/rust-toolchain.toml"),
		"channel = \"nightly-2026-01-01\"",
	)
	.unwrap();
	root
}

fn tool(root: &Path, name: &str, body: &str) {
	let file = root.join("bin").join(name);
	fs::write(&file, format!("#!/bin/sh\nset -eu\n{body}\n")).unwrap();
	fs::set_permissions(file, fs::Permissions::from_mode(0o755)).unwrap();
}

fn ffi(root: &Path) -> Command {
	let mut cmd = Command::new(env!("CARGO_BIN_EXE_xtask"));
	cmd.current_dir(root)
		.arg("ffi")
		.env("RUST2_INVOCATION_DIR", root.join("caller"))
		.env("RUST2_TOOLCHAIN", root)
		.env("RUST2_CARGO_SHIM", root.join("bin"))
		.env(
			"PATH",
			std::env::join_paths(
				std::iter::once(root.join("bin")).chain(std::env::split_paths(&std::env::var_os("PATH").unwrap())),
			)
			.unwrap(),
		);
	cmd
}

#[test]
fn transcripts_resolve_from_the_caller_and_corpus_alone_uses_release() {
	let dir = fixture();
	let root = dir.path();
	tool(
		root,
		"cargo",
		r#"printf '%s\n' "${RUSTUP_TOOLCHAIN-stable}" "${RUST2_TRANSCRIPTS-}" "$*""#,
	);
	let out = ffi(root).args(["transcripts", "api checks"]).output().unwrap();
	assert!(out.status.success(), "{out:?}");
	let dest = root.join("caller/api checks");
	assert!(dest.is_dir());
	let text = String::from_utf8(out.stdout).unwrap();
	assert_eq!(
		text,
		format!(
			"stable\n{}\nnextest run --locked -p rust2-ffi-tests --run-ignored only --test fixtures -- --exact transcripts\n",
			dest.display()
		)
	);
	for (recipe, test) in [
		("corpus", "corpus::nightly"),
		("corpus-update", "corpus::update"),
		("protocol", "protocol_nightly"),
		("shapes", "shapes::nightly"),
		("oracle", "oracle::nightly"),
	] {
		let out = ffi(root).arg(recipe).output().unwrap();
		assert!(out.status.success(), "{out:?}");
		let text = String::from_utf8(out.stdout).unwrap();
		assert!(text.contains("--profile nightly") && text.contains(test), "{text}");
		assert_eq!(text.contains("--release"), recipe == "corpus");
	}
}

#[test]
fn nightly_checks_both_guards_before_building() {
	let dir = fixture();
	for (shim, sysroot, success) in [("shim", "", false), ("", "sysroot", false), ("shim", "sysroot", true)] {
		let out = ffi(dir.path())
			.args(["mbx-shim", "mir-sysroot"])
			.env("RUST2_CARGO_SHIM", shim)
			.env("RUST2_SYSROOT", sysroot)
			.output()
			.unwrap();
		assert_eq!(out.status.success(), success, "{out:?}");
	}
}

#[test]
fn count_builds_and_launches_each_revisions_own_programs() {
	let dir = fixture();
	let root = dir.path();

	// An older comparison base has its own ffi/justfile. Only its root accepts "ffi".
	fs::write(root.join("ffi/justfile"), "wrong:\n    exit 1\n").unwrap();
	fs::write(
		root.join("justfile"),
		r#"[positional-arguments]
ffi +args:
    @printf '%s\n' "${RUST2_COUNT_LANGS-}" "$@"
"#,
	)
	.unwrap();
	fs::write(root.join("ffi/cases"), "a::ts::write\nb::cpp::read\nc::python::read\n").unwrap();
	// Each program launches the xtask its own revision built, never `just`.
	fs::create_dir_all(root.join("target/xtask/debug")).unwrap();
	tool(root, "xtask", r#"printf 'xtask %s\n' "$*""#);
	fs::rename(root.join("bin/xtask"), root.join("target/xtask/debug/xtask")).unwrap();
	// Only a compare hands swole the build, and only a run launches it under a fixed environment.
	tool(
		root,
		"swole",
		r#"test "$RUST2_COUNT" = 1
test "$1" = sim
case "$2" in
    base) test "$3" = --benchmarks; test "$EPHEMERAL" = 1 ;;
    --program) test -z "${EPHEMERAL-}"; test -n "$RUST2_TOOLCHAIN"; test "$KOTLINX_COROUTINES" = jar ;;
    *) exit 1 ;;
esac
while [ "$#" -gt 0 ]; do
    case "$1" in
        --build|--program) shift; sh -ec "$1" ;;
    esac
    shift
done"#,
	);
	// Node counts only when asked for.
	for (langs, first, second) in [(None, "cpp", "python"), (Some("cpp ts-node"), "cpp", "ts-node")] {
		let mut cmd = ffi(root);
		cmd.args(["count", "compare", "base", "--benchmarks", "cases"])
			.env_remove("RUST2_COUNT_LANGS")
			.env("EPHEMERAL", "1");
		if let Some(langs) = langs {
			cmd.env("RUST2_COUNT_LANGS", langs);
		}
		let out = cmd.output().unwrap();
		assert!(out.status.success(), "{out:?}");
		assert_eq!(
			String::from_utf8(out.stdout).unwrap(),
			format!(
				"{first} {second}\nbench-build\nxtask ffi bench-program {first}\nxtask ffi bench-program {second}\n"
			)
		);
	}
	for (mode, lang) in [("sim", "ts-node"), ("run", "swift"), ("run", "go"), ("run", "kotlin")] {
		let out = ffi(root)
			.args(["count", mode])
			.env("RUST2_COUNT_LANGS", lang)
			.env("EPHEMERAL", "1")
			.env("KOTLINX_COROUTINES", "jar")
			.output()
			.unwrap();
		assert!(out.status.success(), "{out:?}");
		assert_eq!(
			out.stdout,
			format!("{lang}\nbench-build\nxtask ffi bench-program {lang}\n").as_bytes()
		);
	}
}
