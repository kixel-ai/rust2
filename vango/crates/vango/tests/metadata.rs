//! Differential test: the package graph vango reads from manifests and `Cargo.lock` must equal
//! `cargo metadata`'s, on the fixture and on this repository's own workspaces.

#[expect(
	dead_code,
	reason = "these tests build for the host only, so they never name its triple"
)]
mod fixture;

use std::{
	collections::{BTreeMap, BTreeSet},
	fs,
	path::{Path, PathBuf},
	process::Command,
};

use serde_json::Value;

/// A package as both tools describe it, minus what only one of them reports.
#[derive(Debug, PartialEq)]
struct Package {
	fields: BTreeMap<&'static str, Value>,
	targets: BTreeSet<String>,
	dependencies: BTreeSet<String>,
}

#[derive(Debug, PartialEq)]
struct Graph {
	root: Value,
	members: BTreeSet<String>,
	default_members: BTreeSet<String>,
	packages: BTreeMap<String, Package>,
	/// Each package's lock-resolved edges: `(package, extern crate name)`.
	edges: BTreeMap<String, BTreeSet<(String, String)>>,
}

fn ids(value: &Value) -> BTreeSet<String> {
	value
		.as_array()
		.unwrap()
		.iter()
		.map(|id| id.as_str().unwrap().to_owned())
		.collect()
}

fn project(metadata: &Value) -> Graph {
	let packages = metadata["packages"]
		.as_array()
		.unwrap()
		.iter()
		.map(|package| {
			let fields = [
				"name",
				"version",
				"source",
				"manifest_path",
				"features",
				"links",
				"rust_version",
				"readme",
				"license_file",
			]
			.into_iter()
			.map(|key| (key, package[key].clone()))
			.collect();
			let targets = package["targets"]
				.as_array()
				.unwrap()
				.iter()
				.map(|t| {
					let keys = ["name", "kind", "crate_types", "src_path", "edition", "test", "doctest"];
					// Cargo omits `required-features` when the manifest does, and empties it when it is empty.
					let required = match &t["required-features"] {
						Value::Null => "[]".into(),
						other => other.to_string(),
					};
					keys.map(|key| t[key].to_string()).join(" ") + " " + &required
				})
				.collect();
			let dependencies = package["dependencies"]
				.as_array()
				.unwrap()
				.iter()
				.map(|d| {
					let keys = [
						"name",
						"source",
						"req",
						"kind",
						"rename",
						"optional",
						"uses_default_features",
						"features",
						"target",
						"path",
					];
					keys.map(|key| d[key].to_string()).join(" ")
				})
				.collect();
			(
				package["id"].as_str().unwrap().to_owned(),
				Package {
					fields,
					targets,
					dependencies,
				},
			)
		})
		.collect();
	let edges = metadata["resolve"]["nodes"]
		.as_array()
		.unwrap()
		.iter()
		.map(|node| {
			let deps = node["deps"]
				.as_array()
				.unwrap()
				.iter()
				.map(|d| {
					(
						d["pkg"].as_str().unwrap().to_owned(),
						d["name"].as_str().unwrap().to_owned(),
					)
				})
				.collect();
			(node["id"].as_str().unwrap().to_owned(), deps)
		})
		.collect();
	Graph {
		root: metadata["workspace_root"].clone(),
		members: ids(&metadata["workspace_members"]),
		default_members: ids(&metadata["workspace_default_members"]),
		packages,
		edges,
	}
}

fn json(mut command: Command) -> Value {
	let output = command.output().unwrap();
	assert!(
		output.status.success(),
		"{command:?} failed:\n{}",
		String::from_utf8_lossy(&output.stderr)
	);
	serde_json::from_slice(&output.stdout).unwrap()
}

/// Compare both tools on the workspace `manifest` belongs to, reading from `cwd`.
fn compare(cwd: &Path, manifest: Option<&Path>, offline: bool) {
	let mut cargo = fixture::cargo();
	cargo
		.args(["metadata", "--locked", "--all-features", "--format-version", "1"])
		.current_dir(cwd);
	if offline {
		cargo.arg("--offline");
	}
	let mut vango = Command::new(env!("CARGO_BIN_EXE_vango"));
	fixture::scrub(&mut vango);
	vango.arg("metadata").current_dir(cwd);
	if let Some(manifest) = manifest {
		cargo.arg("--manifest-path").arg(manifest);
		vango.arg("--manifest-path").arg(manifest);
	}
	// Cargo first, so it fetches anything the lock names that is not yet unpacked.
	let expected = project(&json(cargo));
	let actual = project(&json(vango));
	let only = |a: &Graph, b: &Graph| {
		a.packages
			.keys()
			.filter(|id| !b.packages.contains_key(*id))
			.cloned()
			.collect::<Vec<_>>()
	};
	assert!(
		expected.packages.len() == actual.packages.len() && only(&expected, &actual).is_empty(),
		"{}: packages only Cargo reads: {:#?}\npackages only vango reads: {:#?}",
		cwd.display(),
		only(&expected, &actual),
		only(&actual, &expected)
	);
	for (id, package) in &expected.packages {
		assert_eq!(&actual.packages[id], package, "{id}");
	}
	for (id, deps) in &expected.edges {
		assert_eq!(&actual.edges[id], deps, "edges of {id}");
	}
	assert_eq!(actual.root, expected.root);
	assert_eq!(actual.members, expected.members);
	assert_eq!(actual.default_members, expected.default_members);
}

#[test]
fn fixture_matches_cargo() {
	let dir = tempfile::tempdir().unwrap();
	let root = fixture::write(dir.path());
	compare(&root, None, true);
	// From a member below the root, `default-members` gives way to the member.
	compare(&root.join("tools/gen"), None, true);
	compare(&root, Some(&root.join("app/Cargo.toml")), true);
	// The excluded workspace the fixture's path dependency belongs to.
	let status = fixture::cargo()
		.args(["generate-lockfile", "--offline"])
		.current_dir(root.join("outer"))
		.status()
		.unwrap();
	assert!(status.success());
	compare(&root.join("outer"), None, true);
}

/// This repository's root and `nightly` workspaces: crates.io packages, cross-workspace path
/// dependencies, and members outside the root directory.
#[test]
fn repository_workspaces_match_cargo() {
	let crate_dir = PathBuf::from(std::env::var_os("CARGO_MANIFEST_DIR").unwrap());
	let repo = crate_dir.ancestors().nth(3).unwrap();
	assert!(
		repo.join("nightly/Cargo.lock").is_file(),
		"{} is not the repository",
		repo.display()
	);
	compare(repo, None, false);
	compare(&repo.join("nightly"), None, false);
}

fn vango_error(root: &Path) -> String {
	let mut vango = Command::new(env!("CARGO_BIN_EXE_vango"));
	fixture::scrub(&mut vango);
	let output = vango.arg("metadata").current_dir(root).output().unwrap();
	assert!(!output.status.success(), "vango accepted {}", root.display());
	String::from_utf8(output.stderr).unwrap()
}

fn rewrite(path: &Path, from: &str, to: &str) {
	let text = fs::read_to_string(path).unwrap();
	assert!(text.contains(from), "{} lacks {from:?}", path.display());
	fs::write(path, text.replacen(from, to, 1)).unwrap();
}

#[test]
fn rejects_a_stale_or_unreadable_workspace() {
	type Break = (&'static str, &'static str, &'static str, &'static str);
	let cases: &[Break] = &[
		// A member whose version the lock no longer has.
		(
			"sys/Cargo.toml",
			"version = \"0.1.0\"",
			"version = \"0.2.0\"",
			"does not list workspace member sys v0.2.0",
		),
		// A requirement the locked version does not satisfy.
		(
			"app/Cargo.toml",
			"dep = { path = \"../dep\"",
			"dep = { version = \"2\", path = \"../dep\"",
			"`dep` is not in `Cargo.lock`",
		),
		// A dependency the lock never resolved.
		(
			"app/Cargo.toml",
			"[dependencies]\n",
			"[dependencies]\nhelper2 = { package = \"helper\", version = \"9\" }\n",
			"`helper2` is not in `Cargo.lock`",
		),
		(
			"Cargo.toml",
			"resolver = \"3\"",
			"resolver = \"1\"",
			"Cargo.toml:5:12: vango implements Cargo's version 2 feature resolver",
		),
		(
			"Cargo.lock",
			"version = 4",
			"version = 2",
			"Cargo.lock:3:11: vango reads lockfile versions 3 and 4, not 2",
		),
		(
			"app/Cargo.toml",
			"[features]",
			"[features]\nbogus-key = 1\n[unknown]",
			"app/Cargo.toml:",
		),
		(
			"dep/Cargo.toml",
			"[dependencies]\n",
			"[dependencies]\nalt = { version = \"1\", registry = \"mine\" }\n",
			"dep/Cargo.toml:11:7: vango reads only crates.io packages, not alternate registries",
		),
		(
			"helper/Cargo.toml",
			"edition.workspace = true\n",
			"edition.workspace = true\nautolib = false\n",
			"helper/Cargo.toml: no targets specified in the manifest",
		),
		(
			"Cargo.toml",
			"[workspace.dependencies]",
			"[patch.crates-io]\nhelper = { path = \"helper\" }\n[replace]\n\"helper:0.1.0\" = { path = \"helper\" }\n[workspace.dependencies]",
			"vango does not support `[replace]`",
		),
	];
	for (file, from, to, expected) in cases {
		let dir = tempfile::tempdir().unwrap();
		let root = fixture::write(dir.path());
		rewrite(&root.join(file), from, to);
		let error = vango_error(&root);
		assert!(
			error.contains(expected),
			"{file}: {to}\nexpected `{expected}` in:\n{error}"
		);
	}
}

#[test]
fn names_the_fetch_for_a_package_not_yet_unpacked() {
	let dir = tempfile::tempdir().unwrap();
	let root = fixture::write(dir.path());
	rewrite(
		&root.join("helper/Cargo.toml"),
		"[features]",
		"[dependencies]\nfar = \"1\"\n\n[features]",
	);
	let lock = root.join("Cargo.lock");
	rewrite(
		&lock,
		"name = \"helper\"\nversion = \"0.1.0\"\n",
		"name = \"helper\"\nversion = \"0.1.0\"\ndependencies = [\"far\"]\n",
	);
	let mut text = fs::read_to_string(&lock).unwrap();
	text += "\n[[package]]\nname = \"far\"\nversion = \"1.0.0\"\nsource = \"registry+https://github.com/rust-lang/crates.io-index\"\n";
	fs::write(&lock, text).unwrap();
	let home = tempfile::tempdir().unwrap();
	let mut vango = Command::new(env!("CARGO_BIN_EXE_vango"));
	fixture::scrub(&mut vango);
	let output = vango
		.arg("metadata")
		.env("CARGO_HOME", home.path())
		.current_dir(&root)
		.output()
		.unwrap();
	let error = String::from_utf8(output.stderr).unwrap();
	assert!(
		error.contains("far v1.0.0 is not unpacked") && error.contains("cargo fetch --locked"),
		"{error}"
	);

	// Unpacked where Cargo would put it, the package reads, with Cargo's package id.
	let unpacked = home
		.path()
		.join("registry/src/index.crates.io-1949cf8c6b5b557f/far-1.0.0");
	fs::create_dir_all(unpacked.join("src")).unwrap();
	fs::write(
		unpacked.join("Cargo.toml"),
		"[package]\nname = \"far\"\nversion = \"1.0.0\"\nedition = \"2021\"\n",
	)
	.unwrap();
	fs::write(unpacked.join("src/lib.rs"), "").unwrap();
	fs::write(unpacked.join(".cargo-ok"), "{\"v\":1}").unwrap();
	let mut vango = Command::new(env!("CARGO_BIN_EXE_vango"));
	fixture::scrub(&mut vango);
	vango.arg("metadata").env("CARGO_HOME", home.path()).current_dir(&root);
	let metadata = json(vango);
	let ids: Vec<&str> = metadata["packages"]
		.as_array()
		.unwrap()
		.iter()
		.map(|p| p["id"].as_str().unwrap())
		.collect();
	assert!(
		ids.contains(&"registry+https://github.com/rust-lang/crates.io-index#far@1.0.0"),
		"{ids:?}"
	);
}

#[test]
fn refuses_configuration_that_moves_package_sources() {
	for (config, expected) in [
		(
			"[source.crates-io]\nreplace-with = \"vendored\"\n[source.vendored]\ndirectory = \"vendor\"\n",
			"vango does not support source replacement",
		),
		(
			"[registries.crates-io]\nprotocol = \"git\"\n",
			"sparse protocol, not `git`",
		),
		(
			"[patch.crates-io]\nhelper = { path = \"helper\" }\n",
			"vango does not support `[patch]` in configuration",
		),
	] {
		let dir = tempfile::tempdir().unwrap();
		let root = fixture::write(dir.path());
		fs::create_dir(root.join(".cargo")).unwrap();
		fs::write(root.join(".cargo/config.toml"), config).unwrap();
		let error = vango_error(&root);
		assert!(error.contains(expected), "{config}\nexpected `{expected}` in:\n{error}");
	}
}

/// A git dependency and a git `[patch]` read from the checkout Cargo would make, named as Cargo
/// names its directories: `<repo>-<hash of the canonical URL>/<abbreviated commit>`.
#[test]
fn reads_git_packages_from_their_checkout() {
	const COMMIT: &str = "35209f3f87051b940f68138fe685ed3ecfb02038";
	let dir = tempfile::tempdir().unwrap();
	let root = fixture::write(dir.path());
	let home = tempfile::tempdir().unwrap();
	let checkout = home.path().join("git/checkouts/uniffi-rs-4fd2ab83783d2143/35209f3");
	for (path, text) in [
		(
			"Cargo.toml",
			"[workspace]\nmembers = [\"core\", \"patched\"]\n[workspace.package]\nversion = \"0.3.0\"\n",
		),
		(
			"core/Cargo.toml",
			"[package]\nname = \"core-pkg\"\nversion.workspace = true\nedition = \"2021\"\n",
		),
		("core/src/lib.rs", ""),
		(
			"patched/Cargo.toml",
			"[package]\nname = \"far\"\nversion = \"1.0.1\"\nedition = \"2021\"\n",
		),
		("patched/src/lib.rs", ""),
		(".cargo-ok", ""),
	] {
		let path = checkout.join(path);
		fs::create_dir_all(path.parent().unwrap()).unwrap();
		fs::write(path, text).unwrap();
	}
	let git = "https://github.com/Kixelated/uniffi-rs.git";
	rewrite(
		&root.join("helper/Cargo.toml"),
		"[features]",
		&format!("[dependencies]\ncore-pkg = {{ git = \"{git}\", rev = \"35209f3\" }}\nfar = \"1\"\n\n[features]"),
	);
	let mut manifest = fs::read_to_string(root.join("Cargo.toml")).unwrap();
	manifest += &format!("\n[patch.crates-io]\nfar = {{ git = \"{git}\", rev = \"35209f3\" }}\n");
	fs::write(root.join("Cargo.toml"), manifest).unwrap();
	let source = format!("git+https://github.com/kixelated/uniffi-rs?rev=35209f3#{COMMIT}");
	let lock = root.join("Cargo.lock");
	rewrite(
		&lock,
		"name = \"helper\"\nversion = \"0.1.0\"\n",
		"name = \"helper\"\nversion = \"0.1.0\"\ndependencies = [\"core-pkg\", \"far\"]\n",
	);
	let mut text = fs::read_to_string(&lock).unwrap();
	for name in ["core-pkg 0.3.0", "far 1.0.1"] {
		let (name, version) = name.split_once(' ').unwrap();
		text += &format!("\n[[package]]\nname = \"{name}\"\nversion = \"{version}\"\nsource = \"{source}\"\n");
	}
	fs::write(&lock, text).unwrap();
	let mut vango = Command::new(env!("CARGO_BIN_EXE_vango"));
	fixture::scrub(&mut vango);
	vango.arg("metadata").env("CARGO_HOME", home.path()).current_dir(&root);
	let metadata = json(vango);
	let manifests: BTreeMap<&str, &str> = metadata["packages"]
		.as_array()
		.unwrap()
		.iter()
		.map(|p| (p["id"].as_str().unwrap(), p["manifest_path"].as_str().unwrap()))
		.collect();
	let base = "git+https://github.com/kixelated/uniffi-rs?rev=35209f3";
	assert_eq!(
		manifests.get(format!("{base}#core-pkg@0.3.0").as_str()),
		Some(&checkout.join("core/Cargo.toml").to_str().unwrap()),
		"{manifests:#?}"
	);
	assert_eq!(
		manifests.get(format!("{base}#far@1.0.1").as_str()),
		Some(&checkout.join("patched/Cargo.toml").to_str().unwrap()),
		"{manifests:#?}"
	);
}

/// A same-version `[patch.crates-io]` added without `cargo update` leaves the lock on the
/// registry package. `cargo --locked` refuses that lock, so vango must too, rather than build the
/// unpatched crate. Once the lock takes the patch, the declaration resolves to the replacement.
#[test]
fn refuses_a_lock_that_predates_a_patch() {
	let dir = tempfile::tempdir().unwrap();
	let root = fixture::write(dir.path());
	let home = tempfile::tempdir().unwrap();
	let unpacked = home
		.path()
		.join("registry/src/index.crates.io-1949cf8c6b5b557f/far-1.0.0");
	let outside = tempfile::tempdir().unwrap();
	let patched = outside.path().join("far");
	for dir in [&unpacked, &patched] {
		fs::create_dir_all(dir.join("src")).unwrap();
		fs::write(
			dir.join("Cargo.toml"),
			"[package]\nname = \"far\"\nversion = \"1.0.0\"\nedition = \"2021\"\n",
		)
		.unwrap();
		fs::write(dir.join("src/lib.rs"), "").unwrap();
	}
	fs::write(unpacked.join(".cargo-ok"), "{\"v\":1}").unwrap();
	rewrite(
		&root.join("helper/Cargo.toml"),
		"[features]",
		"[dependencies]\nfar = \"1\"\n\n[features]",
	);
	let lock = root.join("Cargo.lock");
	rewrite(
		&lock,
		"name = \"helper\"\nversion = \"0.1.0\"\n",
		"name = \"helper\"\nversion = \"0.1.0\"\ndependencies = [\"far\"]\n",
	);
	let registry = "\n[[package]]\nname = \"far\"\nversion = \"1.0.0\"\nsource = \"registry+https://github.com/rust-lang/crates.io-index\"\n";
	let mut text = fs::read_to_string(&lock).unwrap();
	text += registry;
	fs::write(&lock, &text).unwrap();
	let mut manifest = fs::read_to_string(root.join("Cargo.toml")).unwrap();
	manifest += &format!(
		"\n[patch.crates-io]\nfar = {{ path = {:?} }}\n",
		patched.to_str().unwrap()
	);
	fs::write(root.join("Cargo.toml"), &manifest).unwrap();
	let line = manifest.lines().count();
	let run = || {
		let mut vango = Command::new(env!("CARGO_BIN_EXE_vango"));
		fixture::scrub(&mut vango);
		vango.arg("metadata").env("CARGO_HOME", home.path()).current_dir(&root);
		vango
	};

	let output = run().output().unwrap();
	let error = String::from_utf8(output.stderr).unwrap();
	assert!(
		!output.status.success()
			&& error.contains(&format!(
				"Cargo.toml:{line}:7: `Cargo.lock` does not lock this `[patch]` for helper's `far`"
			)),
		"{error}"
	);

	fs::write(
		&lock,
		text.replace(registry, "\n[[package]]\nname = \"far\"\nversion = \"1.0.0\"\n"),
	)
	.unwrap();
	let metadata = json(run());
	let fars: Vec<&str> = metadata["packages"]
		.as_array()
		.unwrap()
		.iter()
		.filter(|p| p["name"] == "far")
		.map(|p| p["manifest_path"].as_str().unwrap())
		.collect();
	assert_eq!(fars, [patched.join("Cargo.toml").to_str().unwrap()]);
}

/// A non-member's optional declaration is checked against a stale patch too when the lock still
/// links it from its unpatched source, as `clap` links `clap_derive`: the edge is active, so the
/// stale lock is refused. One the lock links from neither source is inactive and stays unresolved.
#[test]
fn refuses_a_stale_patch_on_an_active_optional_dependency() {
	let dir = tempfile::tempdir().unwrap();
	let root = fixture::write(dir.path());
	let home = tempfile::tempdir().unwrap();
	let registry_src = home.path().join("registry/src/index.crates.io-1949cf8c6b5b557f");
	let outside = tempfile::tempdir().unwrap();
	let patched = outside.path().join("far");
	let mid = "[package]\nname = \"mid\"\nversion = \"1.0.0\"\nedition = \"2021\"\n\n[dependencies]\nfar = { version = \"1\", optional = true }\n";
	let far = "[package]\nname = \"far\"\nversion = \"1.0.0\"\nedition = \"2021\"\n";
	for (dir, manifest) in [
		(registry_src.join("mid-1.0.0"), mid),
		(registry_src.join("far-1.0.0"), far),
		(patched.clone(), far),
	] {
		fs::create_dir_all(dir.join("src")).unwrap();
		fs::write(dir.join("Cargo.toml"), manifest).unwrap();
		fs::write(dir.join("src/lib.rs"), "").unwrap();
		fs::write(dir.join(".cargo-ok"), "{\"v\":1}").unwrap();
	}
	rewrite(
		&root.join("helper/Cargo.toml"),
		"[features]",
		"[dependencies]\nmid = { version = \"1\", features = [\"far\"] }\n\n[features]",
	);
	let lock = root.join("Cargo.lock");
	let base = fs::read_to_string(&lock).unwrap();
	let registry = "source = \"registry+https://github.com/rust-lang/crates.io-index\"\n";
	let stale = base.replacen(
		"name = \"helper\"\nversion = \"0.1.0\"\n",
		"name = \"helper\"\nversion = \"0.1.0\"\ndependencies = [\"mid\"]\n",
		1,
	) + &format!(
		"\n[[package]]\nname = \"far\"\nversion = \"1.0.0\"\n{registry}\n[[package]]\nname = \"mid\"\nversion = \"1.0.0\"\n{registry}dependencies = [\"far\"]\n"
	);
	fs::write(&lock, &stale).unwrap();
	let mut manifest = fs::read_to_string(root.join("Cargo.toml")).unwrap();
	manifest += &format!(
		"\n[patch.crates-io]\nfar = {{ path = {:?} }}\n",
		patched.to_str().unwrap()
	);
	fs::write(root.join("Cargo.toml"), &manifest).unwrap();
	let line = manifest.lines().count();
	let run = || {
		let mut vango = Command::new(env!("CARGO_BIN_EXE_vango"));
		fixture::scrub(&mut vango);
		vango.arg("metadata").env("CARGO_HOME", home.path()).current_dir(&root);
		vango
	};

	let output = run().output().unwrap();
	let error = String::from_utf8(output.stderr).unwrap();
	assert!(
		!output.status.success()
			&& error.contains(&format!(
				"Cargo.toml:{line}:7: `Cargo.lock` does not lock this `[patch]` for mid's `far`"
			)),
		"{error}"
	);

	// With `mid`'s `far` disabled and `helper` taking the patch directly, the lock links `mid`
	// to no `far`, and the patch is used, so it is not under `[[patch.unused]]`.
	rewrite(
		&root.join("helper/Cargo.toml"),
		"mid = { version = \"1\", features = [\"far\"] }",
		"mid = \"1\"\nfar = \"1\"",
	);
	let inactive = base.replacen(
		"name = \"helper\"\nversion = \"0.1.0\"\n",
		"name = \"helper\"\nversion = \"0.1.0\"\ndependencies = [\"far\", \"mid\"]\n",
		1,
	) + &format!(
		"\n[[package]]\nname = \"far\"\nversion = \"1.0.0\"\n\n[[package]]\nname = \"mid\"\nversion = \"1.0.0\"\n{registry}"
	);
	fs::write(&lock, inactive).unwrap();
	let metadata = json(run());
	let packages = metadata["packages"].as_array().unwrap();
	let fars: Vec<&str> = packages
		.iter()
		.filter(|p| p["name"] == "far")
		.map(|p| p["manifest_path"].as_str().unwrap())
		.collect();
	assert_eq!(fars, [patched.join("Cargo.toml").to_str().unwrap()]);
	let mid = packages.iter().find(|p| p["name"] == "mid").unwrap();
	let mid_id = mid["id"].as_str().unwrap();
	let node = metadata["resolve"]["nodes"]
		.as_array()
		.unwrap()
		.iter()
		.find(|n| n["id"] == mid_id)
		.unwrap();
	assert_eq!(node["deps"], serde_json::json!([]));
}

/// A path `[patch]` newer than the declaration's locked package, which Cargo recorded under
/// `[[patch.unused]]`, leaves the declaration on the registry package, as `cargo --locked` does.
#[test]
fn keeps_the_locked_package_past_an_unused_patch() {
	let dir = tempfile::tempdir().unwrap();
	let root = fixture::write(dir.path());
	let home = tempfile::tempdir().unwrap();
	let unpacked = home
		.path()
		.join("registry/src/index.crates.io-1949cf8c6b5b557f/far-1.0.0");
	let outside = tempfile::tempdir().unwrap();
	let patched = outside.path().join("far");
	for (dir, version) in [(&unpacked, "1.0.0"), (&patched, "1.0.1")] {
		fs::create_dir_all(dir.join("src")).unwrap();
		fs::write(
			dir.join("Cargo.toml"),
			format!("[package]\nname = \"far\"\nversion = \"{version}\"\nedition = \"2021\"\n"),
		)
		.unwrap();
		fs::write(dir.join("src/lib.rs"), "").unwrap();
	}
	fs::write(unpacked.join(".cargo-ok"), "{\"v\":1}").unwrap();
	rewrite(
		&root.join("helper/Cargo.toml"),
		"[features]",
		"[dependencies]\nfar = \"1\"\n\n[features]",
	);
	let lock = root.join("Cargo.lock");
	rewrite(
		&lock,
		"name = \"helper\"\nversion = \"0.1.0\"\n",
		"name = \"helper\"\nversion = \"0.1.0\"\ndependencies = [\"far\"]\n",
	);
	let mut text = fs::read_to_string(&lock).unwrap();
	text += "\n[[package]]\nname = \"far\"\nversion = \"1.0.0\"\nsource = \"registry+https://github.com/rust-lang/crates.io-index\"\n";
	text += "\n[[patch.unused]]\nname = \"far\"\nversion = \"1.0.1\"\n";
	fs::write(&lock, text).unwrap();
	let mut manifest = fs::read_to_string(root.join("Cargo.toml")).unwrap();
	manifest += &format!(
		"\n[patch.crates-io]\nfar = {{ path = {:?} }}\n",
		patched.to_str().unwrap()
	);
	fs::write(root.join("Cargo.toml"), &manifest).unwrap();
	let mut vango = Command::new(env!("CARGO_BIN_EXE_vango"));
	fixture::scrub(&mut vango);
	vango.arg("metadata").env("CARGO_HOME", home.path()).current_dir(&root);
	let metadata = json(vango);
	let fars: Vec<&str> = metadata["packages"]
		.as_array()
		.unwrap()
		.iter()
		.filter(|p| p["name"] == "far")
		.map(|p| p["manifest_path"].as_str().unwrap())
		.collect();
	assert_eq!(fars, [unpacked.join("Cargo.toml").to_str().unwrap()]);
}

/// Cargo reads `[replace]` from the workspace root only and ignores it in other manifests.
#[test]
fn ignores_replace_outside_the_root() {
	let dir = tempfile::tempdir().unwrap();
	let root = fixture::write(dir.path());
	let outer = root.join("outer/Cargo.toml");
	let mut manifest = fs::read_to_string(&outer).unwrap();
	manifest += "\n[replace]\n\"outer-lib:0.2.0\" = { path = \"lib\" }\n";
	fs::write(&outer, manifest).unwrap();
	let mut vango = Command::new(env!("CARGO_BIN_EXE_vango"));
	fixture::scrub(&mut vango);
	vango.arg("metadata").current_dir(&root);
	json(vango);
}
