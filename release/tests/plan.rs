//! `rust2-release plan` end to end, on scratch git workspaces against a directory index.

use std::path::{Path, PathBuf};
use std::process::Command;

use serde_json::{Value, json};

struct Fixture {
	_dir: tempfile::TempDir,
	root: PathBuf,
	index: PathBuf,
}

impl Fixture {
	/// A workspace of `crates`, each `(name, version, manifest tail)`, under a root manifest with `root` appended.
	fn new(root: &str, crates: &[(&str, &str, &str)]) -> Self {
		let dir = tempfile::tempdir().unwrap();
		let (repo, index) = (dir.path().join("repo"), dir.path().join("index"));
		std::fs::create_dir_all(&index).unwrap();
		let members: Vec<String> = crates.iter().map(|(name, ..)| format!("\"{name}\"")).collect();
		write(
			&repo.join("Cargo.toml"),
			&format!(
				"[workspace]\nmembers = [{}]\nresolver = \"3\"\n{root}",
				members.join(", ")
			),
		);
		for (name, version, tail) in crates {
			let manifest = format!(
				"[package]\nname = \"{name}\"\nversion = \"{version}\"\nedition = \"2024\"\nlicense = \"MIT\"\ndescription = \"fixture\"\n{tail}"
			);
			write(&repo.join(name).join("Cargo.toml"), &manifest);
			write(&repo.join(name).join("src/lib.rs"), "pub fn f() {}\n");
			write(&repo.join(name).join("README.md"), "docs\n");
		}
		if root.contains("[package]") {
			write(&repo.join("src/lib.rs"), "pub fn f() {}\n");
		}
		let fixture = Fixture {
			_dir: dir,
			root: repo,
			index,
		};
		fixture.git(&["init", "-q", "-b", "main"]);
		fixture.lock();
		fixture.commit("chore: init", "");
		fixture
	}

	fn git(&self, args: &[&str]) -> String {
		let output = Command::new("git")
			.arg("-C")
			.arg(&self.root)
			.args([
				"-c",
				"user.name=t",
				"-c",
				"user.email=t@t",
				"-c",
				"commit.gpgsign=false",
				"-c",
				"tag.gpgsign=false",
			])
			.args(args)
			.env("GIT_CONFIG_GLOBAL", "/dev/null")
			.env("GIT_CONFIG_NOSYSTEM", "1")
			.output()
			.unwrap();
		assert!(
			output.status.success(),
			"git {args:?}: {}",
			String::from_utf8_lossy(&output.stderr)
		);
		String::from_utf8(output.stdout).unwrap()
	}

	fn lock(&self) {
		let status = Command::new(env!("CARGO"))
			.args(["generate-lockfile", "--offline", "--quiet", "--manifest-path"])
			.arg(self.root.join("Cargo.toml"))
			.status()
			.unwrap();
		assert!(status.success());
	}

	fn edit(&self, path: &str, text: &str) {
		write(&self.root.join(path), text);
	}

	fn commit(&self, subject: &str, body: &str) {
		self.git(&["add", "-A"]);
		self.git(&["commit", "-q", "--allow-empty", "-m", subject, "-m", body]);
	}

	/// Publish every crate at its manifest version: record its index line, as crates.io
	/// would from its manifest, and tag the commit.
	fn publish(&self) {
		for package in self.metadata()["packages"].as_array().unwrap() {
			let (name, version) = (package["name"].as_str().unwrap(), package["version"].as_str().unwrap());
			let deps: Vec<Value> = package["dependencies"]
				.as_array()
				.unwrap()
				.iter()
				.map(|d| {
					json!({
						"name": d["rename"].as_str().unwrap_or(d["name"].as_str().unwrap()),
						"package": d["rename"].as_str().map(|_| d["name"].clone()),
						"req": d["req"], "features": d["features"], "optional": d["optional"],
						"default_features": d["uses_default_features"], "target": d["target"],
						"kind": d["kind"].as_str().unwrap_or("normal"),
					})
				})
				.collect();
			let line = json!({"name": name, "vers": version, "deps": deps, "features": package["features"], "yanked": false, "cksum": ""});
			let path = self.index.join(index_path(name));
			std::fs::create_dir_all(path.parent().unwrap()).unwrap();
			let mut text = std::fs::read_to_string(&path).unwrap_or_default();
			text.push_str(&format!("{line}\n"));
			std::fs::write(&path, text).unwrap();
			self.git(&["tag", &format!("{name}-v{version}")]);
		}
	}

	fn metadata(&self) -> Value {
		let output = Command::new(env!("CARGO"))
			.args([
				"metadata",
				"--no-deps",
				"--offline",
				"--format-version",
				"1",
				"--manifest-path",
			])
			.arg(self.root.join("Cargo.toml"))
			.output()
			.unwrap();
		assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
		serde_json::from_slice(&output.stdout).unwrap()
	}

	fn run(&self) -> Result<Value, String> {
		let output = Command::new(env!("CARGO_BIN_EXE_rust2-release"))
			.args(["plan", "--json", "--index"])
			.arg(&self.index)
			.arg("--manifest-path")
			.arg(self.root.join("Cargo.toml"))
			.output()
			.unwrap();
		if output.status.success() {
			Ok(serde_json::from_slice(&output.stdout).unwrap())
		} else {
			Err(String::from_utf8(output.stderr).unwrap())
		}
	}

	fn plan(&self) -> Value {
		self.run().unwrap_or_else(|e| panic!("plan failed: {e}"))
	}
}

fn write(path: &Path, text: &str) {
	std::fs::create_dir_all(path.parent().unwrap()).unwrap();
	std::fs::write(path, text).unwrap();
}

fn index_path(name: &str) -> String {
	match name.len() {
		1 => format!("1/{name}"),
		2 => format!("2/{name}"),
		3 => format!("3/{}/{name}", &name[..1]),
		_ => format!("{}/{}/{name}", &name[..2], &name[2..4]),
	}
}

fn krate<'a>(plan: &'a Value, name: &str) -> &'a Value {
	plan["crates"]
		.as_array()
		.unwrap()
		.iter()
		.find(|c| c["name"] == name)
		.unwrap()
}

/// Each crate's `(next, kind)`.
fn versions(plan: &Value) -> Vec<(String, String, String)> {
	plan["crates"]
		.as_array()
		.unwrap()
		.iter()
		.map(|c| {
			(
				c["name"].as_str().unwrap().into(),
				c["next"].as_str().unwrap().into(),
				c["kind"].as_str().unwrap().into(),
			)
		})
		.collect()
}

fn expect(plan: &Value, want: &[(&str, &str, &str)]) {
	let want: Vec<(String, String, String)> = want
		.iter()
		.map(|(a, b, c)| (a.to_string(), b.to_string(), c.to_string()))
		.collect();
	assert_eq!(versions(plan), want, "{plan:#}");
}

const ON_ALPHA: &str = "[dependencies]\nalpha = { path = \"../alpha\", version = \"0.1.0\" }\n";

/// A library `alpha`, a library `beta` and a binary `gamma` on it, and an unpublished `internal`.
fn chain() -> Fixture {
	let fixture = Fixture::new(
		"",
		&[
			("alpha", "0.1.0", ""),
			("beta", "0.1.0", ON_ALPHA),
			(
				"gamma",
				"0.1.0",
				&format!("{ON_ALPHA}[lib]\ncrate-type = [\"staticlib\", \"rlib\"]\n"),
			),
			("internal", "0.1.0", "publish = false\n"),
		],
	);
	fixture.publish();
	fixture
}

#[test]
fn docs_tests_and_lockfile_edits_plan_nothing() {
	let fixture = chain();
	expect(
		&fixture.plan(),
		&[
			("alpha", "0.1.0", "none"),
			("beta", "0.1.0", "none"),
			("gamma", "0.1.0", "none"),
		],
	);
	fixture.edit("alpha/README.md", "more docs\n");
	fixture.edit("alpha/CHANGELOG.md", "# Changelog\n");
	fixture.edit("alpha/docs/guide.md", "guide\n");
	fixture.edit("alpha/tests/it.rs", "#[test]\nfn t() {}\n");
	fixture.edit("alpha/benches/b.rs", "fn main() {}\n");
	fixture.edit("alpha/examples/e.rs", "fn main() {}\n");
	fixture.edit(".rust2-release.json", "{}\n");
	let lock = std::fs::read_to_string(fixture.root.join("Cargo.lock")).unwrap();
	fixture.edit("Cargo.lock", &format!("{lock}\n"));
	fixture.edit("internal/src/lib.rs", "pub fn g() {}\n");
	fixture.commit("docs(alpha): explain more", "");
	let plan = fixture.plan();
	expect(
		&plan,
		&[
			("alpha", "0.1.0", "none"),
			("beta", "0.1.0", "none"),
			("gamma", "0.1.0", "none"),
		],
	);
	assert_eq!(plan["requires_gate"], false);
	assert_eq!(
		krate(&plan, "alpha")["commits"][0]["subject"],
		"docs(alpha): explain more"
	);
}

#[test]
fn library_fix_cascades_only_to_artifacts() {
	let fixture = chain();
	fixture.edit("alpha/src/lib.rs", "pub fn f() { let _ = 1; }\n");
	fixture.commit(
		"fix(alpha): handle the edge (#41)",
		"## Problem\n\nx\n\n## Impact\n\n- No API change.\n\n## Validation\n\ny",
	);
	let plan = fixture.plan();
	expect(
		&plan,
		&[
			("alpha", "0.1.1", "patch"),
			("beta", "0.1.0", "none"),
			("gamma", "0.1.1", "patch"),
		],
	);
	let alpha = krate(&plan, "alpha");
	assert_eq!(alpha["changed_files"], json!(["src/lib.rs"]));
	assert_eq!(alpha["commits"][0]["pr"], 41);
	assert_eq!(krate(&plan, "gamma")["reasons"], json!(["artifact of alpha"]));
}

#[test]
fn breaking_commit_lifts_group_and_gates() {
	let fixture = Fixture::new(
		"[workspace.metadata.release]\ngroups = { kuic = [\"kuic\", \"kongest\"] }\npost-bump = [\"just\", \"rs\", \"cargo-nix\"]\n",
		&[("kuic", "0.1.0", ""), ("kongest", "0.1.0", ""), ("solo", "0.1.0", "")],
	);
	fixture.publish();
	fixture.edit("kongest/src/lib.rs", "pub fn f() {}\npub fn g() {}\n");
	fixture.commit("feat(kongest): add g", "");
	fixture.edit("kuic/src/lib.rs", "pub fn renamed() {}\n");
	fixture.commit("refactor(kuic)!: rename f", "## Impact\n\n- `f` is now `renamed`.");
	let plan = fixture.plan();
	expect(
		&plan,
		&[
			("kongest", "0.2.0", "minor"),
			("kuic", "0.2.0", "minor"),
			("solo", "0.1.0", "none"),
		],
	);
	assert_eq!(plan["requires_gate"], true);
	let kuic = krate(&plan, "kuic");
	assert_eq!(kuic["commits"][0]["breaking"], true);
	assert_eq!(
		krate(&plan, "kongest")["reasons"],
		json!(["code change", "group kuic breaks"])
	);
}

#[test]
fn rejected_requirements_bump_dependents() {
	let fixture = Fixture::new(
		"[workspace.dependencies]\ncrypto = { path = \"crypto\", version = \"0.0.11\" }\n",
		&[
			("crypto", "0.0.11", ""),
			("kuic", "0.1.0", "[dependencies]\ncrypto.workspace = true\n"),
			(
				"pinned",
				"0.1.0",
				"[dependencies]\nkuic = { path = \"../kuic\", version = \"=0.1.0\" }\n",
			),
		],
	);
	fixture.publish();
	fixture.edit("crypto/src/lib.rs", "pub fn f() { let _ = 2; }\n");
	fixture.commit("fix(crypto): constant time", "");
	let plan = fixture.plan();
	// crypto's 0.0.12 leaves kuic's `^0.0.11`, and kuic's patch leaves pinned's `=0.1.0`.
	expect(
		&plan,
		&[
			("crypto", "0.0.12", "patch"),
			("kuic", "0.1.1", "patch"),
			("pinned", "0.1.1", "patch"),
		],
	);
	assert_eq!(plan["requires_gate"], true);
	let kuic = krate(&plan, "kuic");
	assert_eq!(kuic["recheck"], true);
	assert_eq!(
		kuic["requirement_updates"],
		json!([{"dependency": "crypto", "req": "^0.0.11", "version": "0.0.12"}])
	);
	assert_eq!(
		krate(&plan, "pinned")["requirement_updates"],
		json!([{"dependency": "kuic", "req": "=0.1.0", "version": "0.1.1"}])
	);
}

#[test]
fn hand_bumped_minor_is_kept_and_gates() {
	let fixture = chain();
	for path in ["alpha/Cargo.toml", "beta/Cargo.toml", "gamma/Cargo.toml"] {
		let text = std::fs::read_to_string(fixture.root.join(path)).unwrap();
		let text = if path == "alpha/Cargo.toml" {
			text.replace("0.1.0", "0.2.0")
		} else {
			text.replace("version = \"0.1.0\" }", "version = \"0.2.0\" }")
		};
		fixture.edit(path, &text);
	}
	fixture.lock();
	fixture.commit("chore(alpha): start 0.2", "");
	let plan = fixture.plan();
	// beta's requirement moved with alpha's manifest, so it publishes too.
	expect(
		&plan,
		&[
			("alpha", "0.2.0", "minor"),
			("beta", "0.1.1", "patch"),
			("gamma", "0.1.1", "patch"),
		],
	);
	assert_eq!(plan["requires_gate"], true);
	assert_eq!(krate(&plan, "alpha")["current"], "0.2.0");
	assert_eq!(
		krate(&plan, "beta")["manifest_changes"],
		json!([
			"dependency alpha now ^0.2.0 (normal)",
			"dependency alpha was ^0.1.0 (normal)"
		])
	);
}

#[test]
fn first_release_publishes_the_manifest_version() {
	let fixture = chain();
	fixture.edit(
		"delta/Cargo.toml",
		"[package]\nname = \"delta\"\nversion = \"0.3.0\"\nedition = \"2024\"\nlicense = \"MIT\"\ndescription = \"new\"\n",
	);
	fixture.edit("delta/src/lib.rs", "");
	let root = std::fs::read_to_string(fixture.root.join("Cargo.toml"))
		.unwrap()
		.replace("\"internal\"]", "\"internal\", \"delta\"]");
	fixture.edit("Cargo.toml", &root);
	fixture.lock();
	fixture.commit("feat(delta): new crate", "");
	let plan = fixture.plan();
	assert_eq!(krate(&plan, "delta")["kind"], "new");
	assert_eq!(krate(&plan, "delta")["next"], "0.3.0");
	assert_eq!(plan["requires_gate"], false);
}

#[test]
fn refuses_bad_config_and_missing_tags() {
	let fixture = Fixture::new(
		"[workspace.metadata.release]\ngroups = { g = [\"alpha\", \"nope\"] }\n",
		&[("alpha", "0.1.0", "")],
	);
	assert!(
		fixture
			.run()
			.unwrap_err()
			.contains("group g names nope, which is not a workspace member")
	);
	let fixture = Fixture::new(
		"[workspace.metadata.release]\npre-relase = [\"quest\"]\n",
		&[("alpha", "0.1.0", "")],
	);
	assert!(fixture.run().unwrap_err().contains("unknown field `pre-relase`"));

	let fixture = chain();
	fixture.git(&["tag", "-d", "beta-v0.1.0"]);
	assert!(
		fixture
			.run()
			.unwrap_err()
			.contains("beta 0.1.0 is on crates.io but tag beta-v0.1.0 is missing")
	);
}

#[test]
fn plans_a_dirty_working_tree() {
	let fixture = chain();
	fixture.edit("alpha/src/lib.rs", "pub fn f() { let _ = 3; }\n");
	fixture.edit("alpha/src/new.rs", "pub fn g() {}\n");
	let plan = fixture.plan();
	assert_eq!(krate(&plan, "alpha")["next"], "0.1.1");
	assert_eq!(
		krate(&plan, "alpha")["changed_files"],
		json!(["src/lib.rs", "src/new.rs"])
	);
}

#[test]
fn root_crate_ignores_its_nested_members() {
	let fixture = Fixture::new(
		"\n[package]\nname = \"kio\"\nversion = \"0.1.0\"\nedition = \"2024\"\nlicense = \"MIT\"\ndescription = \"root\"\ninclude = [\"/src\"]\n",
		&[("macros", "0.1.0", "")],
	);
	fixture.publish();
	fixture.edit("macros/src/lib.rs", "pub fn renamed() {}\n");
	fixture.commit("feat(macros)!: rename f", "");
	fixture.edit("ci.yml", "on: push\n");
	fixture.commit("ci!: drop the old runner", "");
	let plan = fixture.plan();
	expect(&plan, &[("kio", "0.1.0", "none"), ("macros", "0.2.0", "minor")]);
	// The macros-only commit belongs to macros alone; ci.yml is not packaged code.
	let commits = &krate(&plan, "kio")["commits"];
	assert_eq!(commits.as_array().unwrap().len(), 1, "{plan:#}");
	assert_eq!(commits[0]["breaking"], false);
}

#[test]
fn inherited_edition_change_is_a_change() {
	let fixture = Fixture::new("[workspace.package]\nedition = \"2021\"\n", &[("alpha", "0.1.0", "")]);
	let manifest = std::fs::read_to_string(fixture.root.join("alpha/Cargo.toml")).unwrap();
	fixture.edit(
		"alpha/Cargo.toml",
		&manifest.replace("edition = \"2024\"", "edition.workspace = true"),
	);
	fixture.lock();
	fixture.commit("chore: inherit the edition", "");
	fixture.publish();
	let root = std::fs::read_to_string(fixture.root.join("Cargo.toml")).unwrap();
	fixture.edit("Cargo.toml", &root.replace("2021", "2024"));
	fixture.commit("chore: edition 2024", "");
	let plan = fixture.plan();
	expect(&plan, &[("alpha", "0.1.1", "patch")]);
	assert_eq!(
		krate(&plan, "alpha")["manifest_changes"],
		json!(["targets or package settings"])
	);
}

#[test]
fn compatible_minor_still_gates() {
	let fixture = Fixture::new("", &[("stable", "1.2.0", "")]);
	fixture.publish();
	let manifest = std::fs::read_to_string(fixture.root.join("stable/Cargo.toml")).unwrap();
	fixture.edit("stable/Cargo.toml", &manifest.replace("1.2.0", "1.3.0"));
	fixture.lock();
	fixture.commit("feat(stable): add a method", "");
	let plan = fixture.plan();
	expect(&plan, &[("stable", "1.3.0", "minor")]);
	assert_eq!(krate(&plan, "stable")["breaking"], false);
	assert_eq!(plan["requires_gate"], true);
}

#[test]
fn include_change_ships_a_file() {
	let fixture = Fixture::new("", &[("alpha", "0.1.0", "include = [\"/src\"]\n")]);
	fixture.edit("alpha/assets/table.bin", "data\n");
	fixture.commit("chore: add an unshipped asset", "");
	fixture.publish();
	let manifest = std::fs::read_to_string(fixture.root.join("alpha/Cargo.toml")).unwrap();
	fixture.edit(
		"alpha/Cargo.toml",
		&manifest.replace("[\"/src\"]", "[\"/src\", \"/assets\"]"),
	);
	fixture.commit("feat(alpha): ship the table", "");
	let plan = fixture.plan();
	expect(&plan, &[("alpha", "0.1.1", "patch")]);
	assert_eq!(
		krate(&plan, "alpha")["manifest_changes"],
		json!(["targets or package settings"])
	);
}

#[test]
fn breaking_root_manifest_commit_floors_inheriting_crates() {
	let fixture = Fixture::new(
		"[workspace.package]\nrust-version = \"1.85\"\n",
		&[
			("alpha", "0.1.0", "rust-version.workspace = true\n"),
			("beta", "0.1.0", ""),
		],
	);
	fixture.publish();
	let root = std::fs::read_to_string(fixture.root.join("Cargo.toml")).unwrap();
	fixture.edit("Cargo.toml", &root.replace("1.85", "1.90"));
	fixture.commit("chore(msrv)!: require Rust 1.90", "");
	let plan = fixture.plan();
	expect(&plan, &[("alpha", "0.2.0", "minor"), ("beta", "0.1.0", "none")]);
	assert_eq!(plan["requires_gate"], true);
	assert_eq!(
		krate(&plan, "alpha")["commits"][0]["subject"],
		"chore(msrv)!: require Rust 1.90"
	);
	assert_eq!(krate(&plan, "beta")["commits"], json!([]));
}

#[test]
fn deleting_an_unshipped_file_changes_nothing() {
	let fixture = Fixture::new("", &[("alpha", "0.1.0", "include = [\"/src\"]\n")]);
	fixture.edit("alpha/scripts/gen.rs", "fn main() {}\n");
	fixture.edit("alpha/src/old.rs", "pub fn old() {}\n");
	fixture.commit("chore: add a script and a module", "");
	fixture.publish();
	std::fs::remove_file(fixture.root.join("alpha/scripts/gen.rs")).unwrap();
	fixture.commit("chore: drop the script", "");
	expect(&fixture.plan(), &[("alpha", "0.1.0", "none")]);
	std::fs::remove_file(fixture.root.join("alpha/src/old.rs")).unwrap();
	fixture.commit("refactor(alpha): drop old", "");
	let plan = fixture.plan();
	expect(&plan, &[("alpha", "0.1.1", "patch")]);
	assert_eq!(krate(&plan, "alpha")["changed_files"], json!(["src/old.rs"]));
}

#[test]
fn root_commits_floor_only_the_crates_they_change() {
	let fixture = Fixture::new(
		"[workspace.dependencies]\none = { path = \"one\", version = \"0.1.0\" }\ntwo = { path = \"two\", version = \"0.1.0\" }\n",
		&[
			("one", "0.1.0", ""),
			("two", "0.1.0", ""),
			("alpha", "0.1.0", "[dependencies]\none.workspace = true\n"),
			("beta", "0.1.0", "[dependencies]\ntwo.workspace = true\n"),
		],
	);
	fixture.publish();
	let root = std::fs::read_to_string(fixture.root.join("Cargo.toml")).unwrap();
	let root = root.replace(
		"one = { path = \"one\", version = \"0.1.0\" }",
		"one = { path = \"one\", version = \"0.1.0\", default-features = false }",
	);
	fixture.edit("Cargo.toml", &root);
	fixture.commit("chore: trim one's defaults", "");
	let root = root.replace(
		"two = { path = \"two\", version = \"0.1.0\" }",
		"two = { path = \"two\", version = \"0.1.0\", default-features = false }",
	);
	fixture.edit("Cargo.toml", &root);
	fixture.commit("feat!: trim two's defaults", "");
	let plan = fixture.plan();
	// The breaking commit changed only what beta inherits.
	expect(
		&plan,
		&[
			("alpha", "0.1.1", "patch"),
			("beta", "0.2.0", "minor"),
			("one", "0.1.0", "none"),
			("two", "0.1.0", "none"),
		],
	);
	let subjects = |name| -> Vec<String> {
		krate(&plan, name)["commits"]
			.as_array()
			.unwrap()
			.iter()
			.map(|c| c["subject"].as_str().unwrap().to_string())
			.collect()
	};
	assert_eq!(subjects("alpha"), ["chore: trim one's defaults"]);
	assert_eq!(subjects("beta"), ["feat!: trim two's defaults"]);
}
