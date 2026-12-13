use std::{fs, path::Path};

use super::*;

/// A workspace in a temporary directory, from `(path, contents)` pairs.
fn workspace(files: &[(&str, &str)]) -> tempfile::TempDir {
	let dir = tempfile::tempdir().unwrap();
	for (path, contents) in files {
		let path = dir.path().join(path);
		fs::create_dir_all(path.parent().unwrap()).unwrap();
		fs::write(path, contents).unwrap();
	}
	dir
}

/// Each remaining finding as `<path relative to the workspace>:<line>: <kind>`.
fn findings(dir: &Path, fix: bool) -> Vec<String> {
	let report = lint(&[dir.to_owned()], fix).unwrap();
	report
		.diagnostics
		.iter()
		.map(|d| {
			format!(
				"{}:{}: {:?}",
				d.path.strip_prefix(dir).unwrap().display(),
				d.line,
				d.kind
			)
		})
		.collect()
}

fn read(dir: &Path, path: &str) -> String {
	fs::read_to_string(dir.join(path)).unwrap()
}

const PACKAGE: &str = "[package]\nname = \"app\"\nversion = \"0.1.0\"\nedition = \"2024\"\n";

fn manifest(rest: &str) -> String {
	format!("{PACKAGE}{rest}")
}

#[test]
fn every_kind_of_declaration_counts_where_its_target_uses_it() {
	let dir = workspace(&[
		(
			"Cargo.toml",
			&manifest(
				"\n[dependencies]\nalias = { package = \"real-name\", version = \"1\" }\nnormal = \"1\"\nserde = \"1\"\n\n\
				 [target.'cfg(unix)'.dependencies]\nunix-only = \"1\"\n\n\
				 [build-dependencies]\nbuilder = \"1\"\n\n[dev-dependencies]\ndev = \"1\"\ndoc = \"1\"\n",
			),
		),
		(
			"src/lib.rs",
			"//! ```\n//! # use doc::Thing;\n//! ```\n\nmod inner;\n\n#[derive(serde::Serialize)]\npub struct A;\n\
			 pub fn f() { alias::go(); }\n",
		),
		("src/inner.rs", "#[cfg(unix)]\nuse ::unix_only::x;\nmod deeper;\n"),
		("src/inner/deeper.rs", "use normal;\n"),
		("build.rs", "fn main() { builder::run(); }\n"),
		("tests/it.rs", "use dev::{a, b};\n"),
	]);
	assert_eq!(findings(dir.path(), false), Vec::<String>::new());
}

#[test]
fn an_unused_declaration_of_each_kind_is_reported_and_removed() {
	let dir = workspace(&[
		(
			"Cargo.toml",
			&manifest(
				"\n[dependencies]\nalias = { package = \"real-name\", version = \"1\" }\nused = \"1\"\n\n\
				 [target.'cfg(unix)'.dependencies]\nunix-only = \"1\"\n\n\
				 [build-dependencies]\nbuilder = \"1\"\n\n[dev-dependencies]\ndev = \"1\"\n",
			),
		),
		// The package's name, not the alias, is not how the alias is imported.
		("src/lib.rs", "pub fn f() { real_name::go(); used::go(); }\n"),
	]);
	assert_eq!(
		findings(dir.path(), false),
		[
			"Cargo.toml:7: Unused { key: \"alias\" }",
			"Cargo.toml:11: Unused { key: \"unix-only\" }",
			"Cargo.toml:14: Unused { key: \"builder\" }",
			"Cargo.toml:17: Unused { key: \"dev\" }",
		]
	);
	assert_eq!(findings(dir.path(), true), Vec::<String>::new());
	assert_eq!(
		read(dir.path(), "Cargo.toml"),
		manifest("\n[dependencies]\nused = \"1\"\n")
	);
	assert_eq!(findings(dir.path(), false), Vec::<String>::new());
}

#[test]
fn a_file_only_another_package_mounts_counts_for_that_package_alone() {
	let dir = workspace(&[
		(
			"Cargo.toml",
			"[workspace]\nmembers = [\"a\", \"b\"]\nresolver = \"3\"\n",
		),
		(
			"a/Cargo.toml",
			"[package]\nname = \"a\"\nversion = \"0.1.0\"\nedition = \"2024\"\n\n[dependencies]\nshared = \"1\"\n",
		),
		("a/src/lib.rs", "#[path = \"../../b/src/mounted.rs\"]\nmod mounted;\n"),
		(
			"b/Cargo.toml",
			"[package]\nname = \"b\"\nversion = \"0.1.0\"\nedition = \"2024\"\n\n[dependencies]\nshared = \"1\"\n",
		),
		// In b's directory but in no module of b's: Cargo never compiles it as b's.
		("b/src/lib.rs", ""),
		(
			"b/src/mounted.rs",
			"#[cfg_attr(unix, path = \"nested_unix.rs\")]\nmod nested;\n",
		),
		("b/src/nested_unix.rs", "pub use shared::Thing;\n"),
	]);
	assert_eq!(
		findings(dir.path(), false),
		["b/Cargo.toml:7: Unused { key: \"shared\" }"]
	);
}

#[test]
fn a_missing_module_file_fails_loud() {
	let dir = workspace(&[("Cargo.toml", PACKAGE), ("src/lib.rs", "mod gone;\n")]);
	let error = lint(&[dir.path().to_owned()], false).unwrap_err();
	assert!(format!("{error:#}").contains("module `gone` is neither"), "{error:#}");
}

#[test]
fn a_dependency_only_tests_use_is_misplaced_and_moves() {
	let dir = workspace(&[
		(
			"Cargo.toml",
			&manifest("\n[dependencies]\nboth = \"1\"\ntest-only = { version = \"1\", features = [\"x\"] }\n"),
		),
		("src/lib.rs", "pub use both::X;\n"),
		("tests/it.rs", "use test_only::Y;\nuse both::Z;\n"),
	]);
	assert_eq!(
		findings(dir.path(), false),
		["Cargo.toml:8: Misplaced { key: \"test-only\" }"]
	);
	assert_eq!(findings(dir.path(), true), Vec::<String>::new());
	assert_eq!(
		read(dir.path(), "Cargo.toml"),
		manifest(
			"\n[dependencies]\nboth = \"1\"\n\n[dev-dependencies]\ntest-only = { version = \"1\", features = [\"x\"] }\n"
		)
	);
}

#[test]
fn optional_feature_named_and_ignored_dependencies_stay() {
	let dir = workspace(&[
		(
			"Cargo.toml",
			&manifest(
				"\n[package.metadata.cargo-shear]\nignored = [\"kept-anyway\"]\n\n[features]\nextra = [\"named/x\"]\n\n\
				 [dependencies]\nkept-anyway = \"1\"\nnamed = \"1\"\noptional = { version = \"1\", optional = true }\n",
			),
		),
		("src/lib.rs", ""),
	]);
	assert_eq!(findings(dir.path(), false), Vec::<String>::new());
}

/// A lockfile where `app` depends on `direct` and `pinned`, and `direct` on `pinned`.
const LOCK: &str = "version = 4\n\n[[package]]\nname = \"app\"\nversion = \"0.1.0\"\ndependencies = [\n \"direct\",\n \"pinned\",\n]\n\n\
	[[package]]\nname = \"direct\"\nversion = \"1.0.0\"\nsource = \"registry+https://github.com/rust-lang/crates.io-index\"\ndependencies = [\n \"pinned\",\n]\n\n\
	[[package]]\nname = \"pinned\"\nversion = \"2.8.1\"\nsource = \"registry+https://github.com/rust-lang/crates.io-index\"\n";

#[test]
fn an_exact_requirement_on_a_transitive_package_pins_it() {
	for (req, unused) in [
		("=2.8.1", false),
		("~2.8", false),
		(">=2, <2.9", false),
		("2.8.1", true),
	] {
		let dir = workspace(&[
			(
				"Cargo.toml",
				&manifest(&format!("\n[dependencies]\ndirect = \"1\"\npinned = \"{req}\"\n")),
			),
			("Cargo.lock", LOCK),
			("src/lib.rs", "use direct::X;\n"),
		]);
		let expected: &[&str] = if unused {
			&["Cargo.toml:8: Unused { key: \"pinned\" }"]
		} else {
			&[]
		};
		assert_eq!(findings(dir.path(), false), expected, "{req}");
	}
	// Nothing else reaches it, so the pin pins nothing.
	let lock = LOCK.replace("dependencies = [\n \"pinned\",\n]\n", "");
	let dir = workspace(&[
		(
			"Cargo.toml",
			&manifest("\n[dependencies]\ndirect = \"1\"\npinned = \"=2.8.1\"\n"),
		),
		("Cargo.lock", &lock),
		("src/lib.rs", "use direct::X;\n"),
	]);
	assert_eq!(
		findings(dir.path(), false),
		["Cargo.toml:8: Unused { key: \"pinned\" }"]
	);
}

#[test]
fn unsorted_manifests_sort_as_cargo_sort_does() {
	let dir = workspace(&[
		(
			"Cargo.toml",
			&manifest("\n[dependencies]\nzeta = \"1\" # last\nalpha = \"1\"\n\n[build-dependencies]\nb = \"1\"\n"),
		),
		("src/lib.rs", "use zeta::A;\nuse alpha::B;\n"),
		("build.rs", "use b::C;\nfn main() {}\n"),
	]);
	assert_eq!(findings(dir.path(), false), ["Cargo.toml:7: Unsorted"]);
	assert_eq!(findings(dir.path(), true), Vec::<String>::new());
	assert_eq!(
		read(dir.path(), "Cargo.toml"),
		manifest("\n[dependencies]\nalpha = \"1\"\nzeta = \"1\" # last\n\n[build-dependencies]\nb = \"1\"\n")
	);
}

#[test]
fn workspace_dependencies_no_member_uses_are_removed() {
	let dir = workspace(&[
		(
			"Cargo.toml",
			"[workspace]\nmembers = [\"a\"]\nresolver = \"3\"\n\n[workspace.dependencies]\n\
			 inherited = \"1\"\ninherited-unused = \"1\"\nnever = \"1\"\nold = { package = \"never\", version = \"1.2\" }\n",
		),
		(
			"a/Cargo.toml",
			"[package]\nname = \"a\"\nversion = \"0.1.0\"\nedition = \"2024\"\n\n[dependencies]\n\
			 inherited = { workspace = true }\ninherited-unused.workspace = true\n",
		),
		("a/src/lib.rs", "use inherited::X;\n"),
	]);
	assert_eq!(
		findings(dir.path(), false),
		[
			"Cargo.toml:7: UnusedWorkspace { key: \"inherited-unused\" }",
			"Cargo.toml:8: UnusedWorkspace { key: \"never\" }",
			"Cargo.toml:9: UnusedWorkspace { key: \"old\" }",
			"Cargo.toml:9: Conflicting { key: \"old\", other: \"never\" }",
			"a/Cargo.toml:8: Unused { key: \"inherited-unused\" }",
		]
	);
	assert_eq!(findings(dir.path(), true), Vec::<String>::new());
	assert_eq!(
		read(dir.path(), "Cargo.toml"),
		"[workspace]\nmembers = [\"a\"]\nresolver = \"3\"\n\n[workspace.dependencies]\ninherited = \"1\"\n"
	);
}

#[test]
fn path_and_publish_boundaries_hold() {
	let dir = workspace(&[
		(
			"Cargo.toml",
			"[workspace]\nmembers = [\"app\", \"private\"]\nresolver = \"3\"\n",
		),
		(
			"app/Cargo.toml",
			"[package]\nname = \"app\"\nversion = \"0.1.0\"\nedition = \"2024\"\npublish = true\n\n[dependencies]\n\
			 gone = { path = \"../gone\" }\nprivate = { path = \"../private\" }\nreleased = { package = \"private\", version = \"0.1\" }\n\
			 renamed = { path = \"../private\" }\nsibling = { package = \"private\", version = \"0.2\" }\n\n\
			 [dev-dependencies]\nprivate-dev = { package = \"private\", path = \"../private\" }\n",
		),
		(
			"app/src/lib.rs",
			"use gone::A;\nuse private::B;\nuse renamed::C;\nuse sibling::D;\nuse released::E;\n",
		),
		("app/tests/it.rs", "use private_dev::F;\n"),
		(
			"private/Cargo.toml",
			"[package]\nname = \"private\"\nversion = \"0.2.0\"\nedition = \"2024\"\npublish = false\n",
		),
		("private/src/lib.rs", ""),
	]);
	assert_eq!(
		findings(dir.path(), false),
		[
			"app/Cargo.toml:8: MissingPath { key: \"gone\", path: \"PATH/gone\" }",
			"app/Cargo.toml:9: Unpublished { key: \"private\" }",
			"app/Cargo.toml:11: WrongName { key: \"renamed\", found: \"private\" }",
			"app/Cargo.toml:12: VersionOnly { key: \"sibling\" }",
		]
		.map(|line| line.replace("PATH", &dir.path().display().to_string()))
	);
}

#[test]
fn a_hakari_workspace_hack_is_left_to_cargo_hakari() {
	let dir = workspace(&[
		(
			"Cargo.toml",
			"[workspace]\nmembers = [\"app\", \"workspace-hack\"]\nresolver = \"3\"\n",
		),
		(
			"app/Cargo.toml",
			"[package]\nname = \"app\"\nversion = \"0.1.0\"\nedition = \"2024\"\n\n[dependencies]\n\
			 workspace-hack = { path = \"../workspace-hack\" }\n",
		),
		("app/src/lib.rs", ""),
		(
			"workspace-hack/Cargo.toml",
			"[package]\nname = \"workspace-hack\"\nversion = \"0.1.0\"\nedition = \"2024\"\n\n\
			 ### BEGIN HAKARI SECTION\n[dependencies]\nzeta = \"1\"\nalpha = \"1\"\n### END HAKARI SECTION\n",
		),
		("workspace-hack/src/lib.rs", ""),
	]);
	assert_eq!(findings(dir.path(), false), Vec::<String>::new());
}
