use std::{fs, path::Path, process::Command};

use super::*;

/// A workspace in a temporary directory, from `(path, contents)` pairs.
fn workspace(files: &[(&str, &str)]) -> tempfile::TempDir {
	let dir = tempfile::tempdir().unwrap();
	for (path, contents) in files {
		let unpacked = path.starts_with("home/registry/src/");
		let path = dir.path().join(path);
		fs::create_dir_all(path.parent().unwrap()).unwrap();
		if unpacked {
			fs::create_dir_all(path.with_file_name("src")).unwrap();
			fs::write(path.with_file_name("src/lib.rs"), "").unwrap();
			fs::write(path.with_file_name(".cargo-ok"), "").unwrap();
		}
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
				d.path
					.strip_prefix(dir)
					.unwrap()
					.to_str()
					.unwrap()
					.replace(std::path::MAIN_SEPARATOR, "/"),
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
			"Cargo.lock",
			&lock(&[("app", &["both", "test-only"])], &["both", "test-only"]),
		),
		(&unpacked("test-only", None).0, &unpacked("test-only", None).1),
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

fn unpacked_pinned(version: &str) -> (String, String) {
	let (path, text) = unpacked("pinned", None);
	(path.replace("1.0.0", version), text.replace("1.0.0", version))
}

#[test]
fn version_caps_on_a_transitive_package_pin_it() {
	for (req, unused) in [
		("=2.8.1", false),
		("~2.8", false),
		("2.8.*", false),
		("0.0.3", false),
		(">=2, <2.9", false),
		("2.8.1", true),
	] {
		let version = if req == "0.0.3" { req } else { "2.8.1" };
		let (path, text) = unpacked_pinned(version);
		let dir = workspace(&[
			(
				"Cargo.toml",
				&manifest(&format!("\n[dependencies]\ndirect = \"1\"\npinned = \"{req}\"\n")),
			),
			("Cargo.lock", &LOCK.replace("2.8.1", version)),
			("src/lib.rs", "use direct::X;\n"),
			(&path, &text),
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
		(&unpacked_pinned("2.8.1").0, &unpacked_pinned("2.8.1").1),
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
			"app/Cargo.toml:8: MissingPath { key: \"gone\", path: PATH }",
			"app/Cargo.toml:9: Unpublished { key: \"private\" }",
			"app/Cargo.toml:11: WrongName { key: \"renamed\", found: \"private\" }",
			"app/Cargo.toml:12: VersionOnly { key: \"sibling\" }",
		]
		.map(|line| line.replace("PATH", &format!("{:?}", dir.path().join("gone"))))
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
		("Cargo.lock", &lock(&[("a", &["tok"])], &["tok"])),
		(&unpacked("tok", None).0, &unpacked("tok", None).1),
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
		("Cargo.lock", &lock(&[("app", &["tok"])], &["tok"])),
		(&unpacked("tok", None).0, &unpacked("tok", None).1),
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
	assert!(format!("{error:#}").contains("run `cargo fetch --locked`"), "{error:#}");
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

#[test]
fn test_imports_do_not_move_production_pins() {
	for declaration in [r#""=2.8.1""#, r#"{ version = "2", features = ["js"] }"#, r#""2""#] {
		let forwarding = if declaration == r#""2""# {
			"\n[features]\nextra = [\"pinned/js\"]\n"
		} else {
			""
		};
		let text = manifest(&format!(
			"{forwarding}\n[dependencies]\ndirect = \"1\"\npinned = {declaration}\n"
		));
		let dir = workspace(&[
			("Cargo.toml", &text),
			("Cargo.lock", LOCK),
			("src/lib.rs", "use direct::X;"),
			("tests/it.rs", "use pinned::X;"),
		]);
		assert_eq!(findings(dir.path(), false), Vec::<String>::new());
		assert!(run_lint(dir.path(), true).unwrap().fixed.is_empty());
	}
}

#[test]
fn a_git_library_can_have_a_different_name_even_when_vendored() {
	let url = "https://example.invalid/repo";
	let ident = crate::source::git_ident(&url.parse().unwrap()).unwrap();
	let checkout = format!("home/git/checkouts/{ident}/1234567");
	let text = manifest(&format!("\n[dependencies]\nwidget = {{ git = \"{url}\" }}\n"));
	let lock = lock(&[("app", &["widget"])], &["widget"]).replace(
		"registry+https://github.com/rust-lang/crates.io-index",
		&format!("git+{url}#1234567890123456789012345678901234567890"),
	);
	for vendored in [false, true] {
		let dir = workspace(&[
			("Cargo.toml", &text),
			("Cargo.lock", &lock),
			("src/lib.rs", "use widgets::X;"),
		]);
		let root = dir.path();
		let package = if vendored {
			fs::create_dir(root.join(".cargo")).unwrap();
			fs::write(
				root.join(".cargo/config.toml"),
				format!(
					"[source.mine]\ngit = \"{url}\"\nreplace-with = \"vendor\"\n[source.vendor]\ndirectory = \"vendor\"\n"
				),
			)
			.unwrap();
			root.join("vendor/widget")
		} else {
			root.join(&checkout).join("widget")
		};
		fs::create_dir_all(&package).unwrap();
		if vendored {
			fs::write(package.join(".cargo-checksum.json"), "{}").unwrap();
		} else {
			fs::write(root.join(&checkout).join(".cargo-ok"), "").unwrap();
		}
		fs::write(package.join("Cargo.toml"), unpacked("widget", Some("widgets")).1).unwrap();
		assert!(findings(root, false).is_empty());
		assert!(run_lint(root, true).unwrap().fixed.is_empty());
		fs::write(root.join("src/lib.rs"), "").unwrap();
		assert_eq!(run_lint(root, true).unwrap().fixed.len(), 1);
	}
}

#[test]
fn missing_evidence_in_a_later_workspace_prevents_all_writes() {
	let text = manifest("\n[dependencies]\ndirect = \"1\"\npinned = \"2\"\n");
	let first = workspace(&[
		("Cargo.toml", &manifest("\n[dependencies]\nz = \"1\"\na = \"1\"\n")),
		("src/lib.rs", "use a::X;use z::Y;"),
	]);
	let second = workspace(&[
		("Cargo.toml", &text),
		("src/lib.rs", "use direct::X;"),
		("tests/it.rs", "use pinned::X;"),
		(
			&unpacked_pinned("2.8.1").0,
			&format!("{}\n[features]\ndefault = []\n", unpacked_pinned("2.8.1").1),
		),
	]);
	let before = read(first.path(), "Cargo.toml");
	assert_eq!(findings(first.path(), false).len(), 1);
	for missing in ["Cargo.lock", "direct"] {
		let error = lint(
			&[first.path().to_owned(), second.path().to_owned()],
			true,
			Some(&second.path().join("home")),
		)
		.unwrap_err();
		assert!(format!("{error:#}").contains(missing), "{error:#}");
		assert_eq!(before, read(first.path(), "Cargo.toml"));
		assert_eq!(text, read(second.path(), "Cargo.toml"));
		fs::write(second.path().join("Cargo.lock"), LOCK).unwrap();
	}
}

fn cargo_tree(root: &Path, selection: &[&str]) -> String {
	let output = Command::new(std::env::var_os("CARGO").unwrap_or("cargo".into()))
		.current_dir(root)
		.env("CARGO_HOME", root.join("home"))
		.args([
			"tree",
			"--offline",
			"--edges",
			"normal",
			"--prefix",
			"none",
			"--format",
			"{p} {f}",
		])
		.args(selection)
		.output()
		.unwrap();
	assert!(output.status.success(), "{output:?}");
	String::from_utf8(output.stdout).unwrap()
}

#[test]
fn default_activation_matches_cargo_before_and_after_fix() {
	let cases = [
		("", "", true),
		(", default-features = false", "", false),
		(", default-features = false, features = [\"default\"]", "", true),
		(", default-features = false", "default = [\"pinned/default\"]", true),
		(
			", default-features = false, optional = true",
			"default = [\"pinned?/default\", \"dep:pinned\"]",
			true,
		),
		(
			", default-features = false, optional = true",
			"default = [\"dep:pinned\"]",
			false,
		),
	];
	let dir = tempfile::tempdir().unwrap();
	let root = dir.path();
	let mut app = manifest("\n[dependencies]\n");
	let mut lib = String::new();
	for (i, (request, features, _)) in cases.iter().enumerate() {
		let key = format!("direct{i}");
		app += &format!("{key} = {{ path = \"{key}\" }}\n");
		lib += &format!("use {key}::X;\n");
		for (name, extra, src) in [
			(
				key,
				format!(
					"[features]\n{features}\n[dependencies]\npinned = {{ package = \"pinned{i}\", path = \"../pinned{i}\"{request} }}\n"
				),
				"pub use pinned::X;",
			),
			(
				format!("pinned{i}"),
				"[features]\ndefault = []\n".to_owned(),
				"#[cfg(feature = \"default\")] pub struct X;",
			),
		] {
			let path = root.join(&name);
			fs::create_dir_all(path.join("src")).unwrap();
			fs::write(
				path.join("Cargo.toml"),
				format!("[package]\nname = \"{name}\"\nversion = \"0.1.0\"\nedition = \"2024\"\n{extra}"),
			)
			.unwrap();
			fs::write(path.join("src/lib.rs"), src).unwrap();
		}
	}
	fs::create_dir(root.join("src")).unwrap();
	fs::write(root.join("src/lib.rs"), lib).unwrap();
	let active = || {
		let tree = cargo_tree(root, &[]);
		(0..cases.len())
			.map(|i| {
				tree.lines()
					.find(|line| line.starts_with(&format!("pinned{i} ")))
					.unwrap()
					.contains(" default")
			})
			.collect::<Vec<_>>()
	};
	fs::write(root.join("Cargo.toml"), &app).unwrap();
	let without = active();
	assert_eq!(without, cases.map(|(_, _, enabled)| enabled));
	for i in 0..cases.len() {
		app += &format!("pinned{i} = {{ path = \"pinned{i}\" }}\n");
	}
	fs::write(root.join("Cargo.toml"), &app).unwrap();
	let before = active();
	assert!(before.iter().all(|v| *v));
	let expected = without
		.iter()
		.enumerate()
		.filter(|(_, enabled)| **enabled)
		.map(|(i, _)| Kind::Unused {
			key: format!("pinned{i}"),
		})
		.collect::<Vec<_>>();
	let check = run_lint(root, false).unwrap();
	assert_eq!(
		check.diagnostics.iter().map(|d| d.kind.clone()).collect::<Vec<_>>(),
		expected
	);
	let report = run_lint(root, true).unwrap();
	assert_eq!(report.fixed, check.diagnostics);
	assert_eq!(active(), before);
}

#[test]
fn default_coverage_is_scoped_to_the_build_and_platform() {
	for (other, used, kept) in [
		("[dev-dependencies]", true, true),
		("[build-dependencies]", true, true),
		("[target.'cfg(windows)'.dependencies]", true, true),
		// The candidate is unconditional, so a Unix-only path cannot guarantee coverage.
		("[target.'cfg(unix)'.dependencies]", true, true),
		("[dependencies]", true, false),
		// The same fix removes this other source of defaults.
		("[dependencies]", false, true),
	] {
		let other_dep = "other = { path = \"other\" }";
		let deps = if other == "[dependencies]" {
			format!("[dependencies]\n{other_dep}")
		} else {
			format!("{other}\n{other_dep}\n\n[dependencies]")
		};
		let app = manifest(&format!(
			"\n{deps}\ndirect = {{ path = \"direct\" }}\npinned = {{ path = \"pinned\" }}\n"
		));
		let dir = workspace(&[
			("Cargo.toml", &app),
			(
				"src/lib.rs",
				if used {
					"use direct::X; use other::Y;"
				} else {
					"use direct::X;"
				},
			),
			("build.rs", "fn main() {}"),
			("tests/it.rs", "use pinned::X;"),
			(
				"Cargo.lock",
				&lock(
					&[
						("app", &["direct", "other", "pinned"]),
						("direct", &["pinned"]),
						("other", &["pinned"]),
						("pinned", &[]),
					],
					&[],
				),
			),
			("direct/src/lib.rs", ""),
			("other/src/lib.rs", ""),
			("pinned/src/lib.rs", ""),
			(
				"direct/Cargo.toml",
				"[package]\nname = \"direct\"\nversion = \"0.1.0\"\n[target.'cfg(unix)'.dependencies]\npinned = { path = \"../pinned\", default-features = false }\n",
			),
			(
				"other/Cargo.toml",
				"[package]\nname = \"other\"\nversion = \"0.1.0\"\n[dependencies]\npinned = { path = \"../pinned\" }\n",
			),
			(
				"pinned/Cargo.toml",
				"[package]\nname = \"pinned\"\nversion = \"0.1.0\"\n[features]\ndefault = []\n",
			),
		]);
		let check = run_lint(dir.path(), false).unwrap();
		assert_eq!(
			check
				.diagnostics
				.iter()
				.any(|d| matches!(d.kind, Kind::Misplaced { .. })),
			!kept,
			"{other}"
		);
		run_lint(dir.path(), true).unwrap();
		if !used {
			assert!(!read(dir.path(), "Cargo.toml").contains("other ="));
		}
		assert_eq!(
			read(dir.path(), "Cargo.toml")
				.split("[dev-dependencies]")
				.next()
				.unwrap()
				.contains("pinned ="),
			kept,
			"{other}"
		);
	}
}

#[test]
fn doctests_in_included_docs_keep_dev_dependencies() {
	let dir = workspace(&[
		(
			"Cargo.toml",
			&manifest("\n[dev-dependencies]\ninner = \"1\"\nouter = \"1\"\n"),
		),
		(
			"src/lib.rs",
			"#![doc = include_str!(\"../README.md\")]\n#[doc = include_str!(\"example.md\")] pub struct Example;",
		),
		(
			"Cargo.lock",
			&lock(&[("app", &["inner", "outer"])], &["inner", "outer"]),
		),
		(&unpacked("inner", None).0, &unpacked("inner", None).1),
		(&unpacked("outer", None).0, &unpacked("outer", None).1),
		("README.md", "~~~rust\nuse inner::X;\n~~~"),
		("src/example.md", "~~~\nouter::example();\n~~~"),
	]);
	assert!(run_lint(dir.path(), true).unwrap().fixed.is_empty());
	fs::remove_file(dir.path().join("README.md")).unwrap();
	let error = run_lint(dir.path(), true).unwrap_err();
	assert!(format!("{error:#}").contains("README.md"), "{error:#}");
}

#[test]
fn a_root_path_patch_can_resolve_a_registry_dependency_to_a_member() {
	let dir = workspace(&[
		(
			"Cargo.toml",
			"[workspace]\nmembers = [\"app\", \"local\"]\nresolver = \"3\"\n\n[patch.crates-io]\nlocal = { path = \"local\" }\n",
		),
		("app/Cargo.toml", &manifest("\n[dependencies]\nlocal = \"0.1\"\n")),
		("app/src/lib.rs", "use local::X;"),
		("local/Cargo.toml", &PACKAGE.replace("app", "local")),
		("local/src/lib.rs", "pub struct X;"),
	]);
	assert!(cargo_tree(dir.path(), &["-p", "app"]).contains("local v0.1.0 ("));
	assert!(findings(dir.path(), false).is_empty());
}

#[test]
fn independently_selected_members_can_activate_optional_paths() {
	let app = manifest("\n[dependencies]\nhelper = { path = \"../helper\", default-features = false }\n");
	let dir = workspace(&[
		(
			"Cargo.toml",
			"[workspace]\nmembers = [\"app\", \"helper\"]\nexclude = [\"pinned\", \"redundant\"]\nresolver = \"3\"\n",
		),
		("app/Cargo.toml", &app),
		("app/src/lib.rs", "pub use helper::X;"),
		("app/tests/it.rs", "use pinned::X;"),
		(
			"helper/Cargo.toml",
			&manifest(
				"\n[features]\ndefault = [\"dep:pinned\", \"dep:redundant\"]\n\n[dependencies]\n\
			pinned = { path = \"../pinned\", optional = true, default-features = false }\n\
			redundant = { path = \"../redundant\", optional = true }\n",
			)
			.replace("app", "helper"),
		),
		("helper/src/lib.rs", "pub struct X;"),
		(
			"pinned/Cargo.toml",
			&manifest("\n[features]\ndefault = []\n").replace("app", "pinned"),
		),
		("pinned/src/lib.rs", "#[cfg(feature = \"default\")] pub struct X;"),
		(
			"redundant/Cargo.toml",
			&manifest("\n[features]\ndefault = []\n").replace("app", "redundant"),
		),
		("redundant/src/lib.rs", ""),
	]);
	let root = dir.path();
	let defaults = |selection: &[&str]| {
		let tree = cargo_tree(root, selection);
		["pinned", "redundant"].map(|name| {
			tree.lines()
				.find(|line| line.starts_with(&format!("{name} ")))
				.map(|line| line.contains(" default"))
		})
	};
	let app_only = &["-p", "app"];
	let workspace = &["--workspace"];
	assert_eq!(defaults(app_only), [None, None]);
	assert_eq!(defaults(workspace), [Some(false), Some(true)]);
	fs::write(
		root.join("app/Cargo.toml"),
		format!("{app}pinned = {{ path = \"../pinned\" }}\nredundant = {{ path = \"../redundant\" }}\n"),
	)
	.unwrap();
	assert_eq!(defaults(app_only), [Some(true); 2]);
	assert_eq!(defaults(workspace), [Some(true); 2]);
	let check = run_lint(root, false).unwrap();
	let report = run_lint(root, true).unwrap();
	assert_eq!(report.fixed, check.diagnostics);
	assert_eq!(defaults(app_only), [Some(true), None]);
	assert_eq!(defaults(workspace), [Some(true); 2]);
	assert!(matches!(&report.fixed[..], [Diagnostic { kind: Kind::Unused { key }, .. }] if key == "redundant"));
}
