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

/// Lint `dir` with its `home` directory as `CARGO_HOME`.
fn run_lint(dir: &Path, fix: bool) -> Result<Report> {
	lint(&[dir.to_owned()], fix, Some(&dir.join("home")))
}

/// Each remaining finding as `<path relative to the workspace>:<line>: <kind>`.
fn findings(dir: &Path, fix: bool) -> Vec<String> {
	let report = run_lint(dir, fix).unwrap();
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

/// A `Cargo.lock` of workspace members, each `0.1.0` with its dependencies, and crates.io
/// packages, each `1.0.0`.
fn lock(members: &[(&str, &[&str])], packages: &[&str]) -> String {
	let mut out = String::from("version = 4\n");
	for (name, deps) in members {
		out += &format!("\n[[package]]\nname = \"{name}\"\nversion = \"0.1.0\"\ndependencies = [\n");
		for dep in *deps {
			out += &format!(" \"{dep}\",\n");
		}
		out += "]\n";
	}
	for name in packages {
		out += &format!(
			"\n[[package]]\nname = \"{name}\"\nversion = \"1.0.0\"\nsource = \"registry+https://github.com/rust-lang/crates.io-index\"\n"
		);
	}
	out
}

/// The manifest of crates.io package `name` 1.0.0 as Cargo unpacks it under `home`, naming its
/// library `lib` when set.
fn unpacked(name: &str, lib: Option<&str>) -> (String, String) {
	let lib = lib
		.map(|lib| format!("\n[lib]\nname = \"{lib}\"\n"))
		.unwrap_or_default();
	(
		format!("home/registry/src/index.crates.io-1949cf8c6b5b557f/{name}-1.0.0/Cargo.toml"),
		format!("[package]\nname = \"{name}\"\nversion = \"1.0.0\"\n{lib}"),
	)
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
		(
			"Cargo.lock",
			&lock(
				&[("app", &["builder", "dev", "real-name", "unix-only", "used"])],
				&["builder", "dev", "real-name", "unix-only", "used"],
			),
		),
		(&unpacked("unix-only", None).0, &unpacked("unix-only", None).1),
		(&unpacked("builder", None).0, &unpacked("builder", None).1),
		(&unpacked("dev", None).0, &unpacked("dev", None).1),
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
		(
			"Cargo.lock",
			&lock(&[("a", &["shared"]), ("b", &["shared"])], &["shared"]),
		),
		(&unpacked("shared", None).0, &unpacked("shared", None).1),
	]);
	assert_eq!(
		findings(dir.path(), false),
		["b/Cargo.toml:7: Unused { key: \"shared\" }"]
	);
}

#[test]
fn a_missing_module_file_fails_loud() {
	let dir = workspace(&[("Cargo.toml", PACKAGE), ("src/lib.rs", "mod gone;\n")]);
	let error = run_lint(dir.path(), false).unwrap_err();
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

/// `pinned` 2.8.1, unpacked.
fn unpacked_pinned() -> (String, String) {
	let (path, text) = unpacked("pinned", None);
	(path.replace("1.0.0", "2.8.1"), text.replace("1.0.0", "2.8.1"))
}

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
			(&unpacked_pinned().0, &unpacked_pinned().1),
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
		(&unpacked_pinned().0, &unpacked_pinned().1),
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
		(
			"Cargo.lock",
			&lock(
				&[("a", &["inherited", "inherited-unused"])],
				&["inherited", "inherited-unused"],
			),
		),
		(
			&unpacked("inherited-unused", None).0,
			&unpacked("inherited-unused", None).1,
		),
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

#[test]
fn an_inherited_dependency_only_tests_use_moves_and_keeps_its_workspace_entry() {
	let root = "[workspace]\nmembers = [\"a\"]\nresolver = \"3\"\n\n[workspace.dependencies]\ntok = \"1\"\n";
	let dir = workspace(&[
		("Cargo.toml", root),
		(
			"a/Cargo.toml",
			"[package]\nname = \"a\"\nversion = \"0.1.0\"\nedition = \"2024\"\n\n[dependencies]\ntok = { workspace = true }\n",
		),
		("a/src/lib.rs", ""),
		("a/tests/it.rs", "use tok::X;\n"),
	]);
	assert_eq!(
		findings(dir.path(), false),
		["a/Cargo.toml:7: Misplaced { key: \"tok\" }"]
	);
	assert_eq!(findings(dir.path(), true), Vec::<String>::new());
	assert_eq!(read(dir.path(), "Cargo.toml"), root);
	assert_eq!(
		read(dir.path(), "a/Cargo.toml"),
		"[package]\nname = \"a\"\nversion = \"0.1.0\"\nedition = \"2024\"\n\n[dev-dependencies]\ntok = { workspace = true }\n"
	);
}

#[test]
fn a_misplaced_dependency_the_dev_table_also_declares_is_left_to_its_author() {
	let text = manifest(
		"\n[dependencies]\ntok = \"1\"\n\n[dev-dependencies]\ntok = { version = \"1\", features = [\"full\"] }\n",
	);
	let dir = workspace(&[
		("Cargo.toml", &text),
		("src/lib.rs", ""),
		("tests/it.rs", "use tok::X;\n"),
	]);
	let expected = ["Cargo.toml:7: Misplaced { key: \"tok\" }"];
	assert_eq!(findings(dir.path(), false), expected);
	let report = run_lint(dir.path(), true).unwrap();
	assert_eq!(report.fixed, []);
	assert_eq!(report.diagnostics.len(), 1);
	assert_eq!(read(dir.path(), "Cargo.toml"), text);
}

#[test]
fn a_features_list_on_a_transitive_package_pins_it() {
	let dir = workspace(&[
		(
			"Cargo.toml",
			&manifest("\n[dependencies]\ndirect = \"1\"\npinned = { version = \"2.8\", features = [\"js\"] }\n"),
		),
		("Cargo.lock", LOCK),
		("src/lib.rs", "use direct::X;\n"),
	]);
	assert_eq!(findings(dir.path(), false), Vec::<String>::new());
}

#[test]
fn a_pin_the_lock_does_not_resolve_fails_loud() {
	let dir = workspace(&[
		(
			"Cargo.toml",
			&manifest("\n[dependencies]\ndirect = \"1\"\npinned = \"=2.9.0\"\n"),
		),
		("Cargo.lock", LOCK),
		("src/lib.rs", "use direct::X;\n"),
	]);
	let error = run_lint(dir.path(), true).unwrap_err();
	assert!(
		format!("{error:#}").contains("`Cargo.lock` does not resolve `pinned`"),
		"{error:#}"
	);
}

#[test]
fn a_registry_library_name_comes_from_its_unpacked_manifest() {
	let files = |unpacked_md5: bool| {
		let mut files = vec![
			("Cargo.toml".to_owned(), manifest("\n[dependencies]\nmd-5 = \"1\"\n")),
			("src/lib.rs".to_owned(), "use md5::Md5;\n".to_owned()),
			("Cargo.lock".to_owned(), lock(&[("app", &["md-5"])], &["md-5"])),
		];
		if unpacked_md5 {
			files.push(unpacked("md-5", Some("md5")));
		}
		files
	};
	let borrow = |files: &[(String, String)]| {
		workspace(&files.iter().map(|(p, c)| (p.as_str(), c.as_str())).collect::<Vec<_>>())
	};
	let dir = borrow(&files(true));
	assert_eq!(findings(dir.path(), false), Vec::<String>::new());
	// Without the unpacked manifest, nothing tells `md5` is `md-5`'s library.
	let dir = borrow(&files(false));
	let error = run_lint(dir.path(), true).unwrap_err();
	assert!(
		format!("{error:#}").contains("run `cargo fetch` to unpack md-5-1.0.0"),
		"{error:#}"
	);
	assert_eq!(
		read(dir.path(), "Cargo.toml"),
		manifest("\n[dependencies]\nmd-5 = \"1\"\n")
	);
}

#[test]
fn a_package_its_workspace_does_not_list_fails_loud() {
	let dir = workspace(&[
		("Cargo.toml", "[workspace]\nmembers = [\"a\"]\nresolver = \"3\"\n"),
		(
			"a/Cargo.toml",
			"[package]\nname = \"a\"\nversion = \"0.1.0\"\nedition = \"2024\"\n",
		),
		("a/src/lib.rs", ""),
		(
			"b/Cargo.toml",
			"[package]\nname = \"b\"\nversion = \"0.1.0\"\nedition = \"2024\"\n",
		),
		("b/src/lib.rs", ""),
	]);
	let error = lint(&[dir.path().join("b")], false, None).unwrap_err();
	assert!(
		format!("{error:#}").contains("does not list it as a member"),
		"{error:#}"
	);
}

#[test]
fn git_dependencies_on_different_references_do_not_conflict() {
	let dir = workspace(&[
		(
			"Cargo.toml",
			"[workspace]\nmembers = [\"a\"]\nresolver = \"3\"\n\n[workspace.dependencies]\n\
			 foo = { git = \"https://example.com/foo\", branch = \"a\" }\n\
			 foo-next = { package = \"foo\", git = \"https://example.com/foo\", rev = \"abc\" }\n",
		),
		(
			"a/Cargo.toml",
			"[package]\nname = \"a\"\nversion = \"0.1.0\"\nedition = \"2024\"\n\n[dependencies]\n\
			 foo.workspace = true\nfoo-next.workspace = true\n",
		),
		("a/src/lib.rs", "use foo::A;\nuse foo_next::B;\n"),
	]);
	assert_eq!(findings(dir.path(), false), Vec::<String>::new());
}

#[test]
fn each_workspace_reads_its_own_registries_without_build_checks() {
	let dir = workspace(&[
		(
			"home/config.toml",
			"[registries.crates-io]\nprotocol = 'git'\n[build]\nrustc-wrapper = 'vango-shim'\n",
		),
		(
			"a/.cargo/config.toml",
			"[registries.first]\nindex = 'https://first.invalid/index'\n",
		),
		(
			"b/.cargo/config.toml",
			"[registries.second]\nindex = 'https://second.invalid/index'\n",
		),
		(
			"a/Cargo.toml",
			&manifest("\n[dependencies]\nwidget = { version = '1', registry = 'first' }\n"),
		),
		(
			"b/Cargo.toml",
			&manifest("\n[dependencies]\nwidget = { version = '1', registry = 'second' }\n"),
		),
		("a/src/lib.rs", "use widget::Widget;\n"),
		("b/src/lib.rs", "use widget::Widget;\n"),
	]);
	let root = dir.path();
	let dirs = [root.join("a"), root.join("a/../b")];
	let report = lint(&dirs, false, Some(&root.join("home"))).unwrap();
	assert!(report.diagnostics.is_empty(), "{:?}", report.diagnostics);
}
