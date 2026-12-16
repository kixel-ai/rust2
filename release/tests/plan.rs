//! `rust2-release plan` end to end, on scratch git workspaces against a directory index.

mod seed;

use std::cell::Cell;
use std::path::{Path, PathBuf};
use std::process::Command;

use serde_json::{Value, json};
use sha2::{Digest, Sha256};

/// Keep Nix Cargo's curl override out of scratch tools, as in the release fixture.
fn fixture_command(program: &str) -> Command {
	let mut command = Command::new(program);
	if cfg!(target_os = "macos") {
		command.env_remove("DYLD_LIBRARY_PATH");
	}
	command
}

struct Fixture {
	_dir: tempfile::TempDir,
	root: PathBuf,
	index: PathBuf,
	/// Whether `rust2-release` runs its real API checks or the `test-stub` build's stand-in.
	api: Cell<Api>,
}

/// How `rust2-release` checks each changed library's API in a test.
#[derive(Clone, Copy)]
enum Api {
	/// The stand-in skipping rustdoc and `cargo-semver-checks`, for tests of everything else.
	Stub,
	/// rustdoc and `cargo-semver-checks`, for the tests of the API checks themselves.
	Checked,
}

impl Fixture {
	/// A workspace of `crates`, each `(name, version, manifest tail)`, under a root manifest with `root` appended.
	fn new(root: &str, crates: &[(&str, &str, &str)]) -> Self {
		Fixture::seeded(&format!("new {root:?} {crates:?}"), || Fixture::build(root, crates))
	}

	/// A copy of the fixture `build` makes, which each test binary builds once per `key`.
	fn seeded(key: &str, build: impl FnOnce() -> Fixture) -> Self {
		let dir = seed::copy(key, || {
			let fixture = build();
			// Cargo's scratch output, which the next `publish` remakes.
			let _ = std::fs::remove_dir_all(fixture.packed());
			fixture._dir
		});
		Fixture::at(dir)
	}

	/// The fixture laid out in `dir`, with its index's download template pointing there.
	fn at(dir: tempfile::TempDir) -> Self {
		// Where `publish` puts each `.crate`, as the index's download template says.
		let dl = dir.path().join("dl");
		let index = dir.path().join("index");
		write(
			&index.join("config.json"),
			&json!({"dl": format!("{}/{{crate}}-{{version}}.crate", file_url(&dl))}).to_string(),
		);
		Fixture {
			root: dir.path().join("repo"),
			index,
			_dir: dir,
			api: Cell::new(Api::Stub),
		}
	}

	fn build(root: &str, crates: &[(&str, &str, &str)]) -> Self {
		let fixture = Fixture::at(tempfile::tempdir().unwrap());
		let repo = &fixture.root;
		std::fs::create_dir_all(fixture.index.parent().unwrap().join("dl")).unwrap();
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
		write(&repo.join(".gitignore"), "/target\n");
		if root.contains("[package]") {
			write(&repo.join("src/lib.rs"), "pub fn f() {}\n");
		}
		fixture.git(&["init", "-q", "-b", "main"]);
		fixture.lock();
		fixture.commit("chore: init", "");
		fixture
	}

	/// Where `publish` has Cargo pack each `.crate`.
	fn packed(&self) -> PathBuf {
		self.index.parent().unwrap().join("packed")
	}

	/// Run the real API checks, for a test whose verdict depends on them.
	fn check_api(&self) {
		self.api.set(Api::Checked);
	}

	/// Skip rustdoc and `cargo-semver-checks` unless this test checks the API.
	fn api(&self, command: &mut Command) {
		if let Api::Stub = self.api.get() {
			command.env("RUST2_RELEASE_TEST_STUB", "1");
		}
	}

	fn git(&self, args: &[&str]) -> String {
		self.git_with(&[], args)
	}

	fn git_with(&self, env: &[(&str, &str)], args: &[&str]) -> String {
		let output = fixture_command("git")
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
			.envs(env.iter().copied())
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
		let status = fixture_command(env!("CARGO"))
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

	/// Publish every crate not yet published at its manifest version, as crates.io would:
	/// pack its `.crate`, record its index line with the archive's checksum, and tag the commit.
	fn publish(&self) {
		let listed = |name: &str, version: &str| {
			std::fs::read_to_string(self.index.join(index_path(name)))
				.unwrap_or_default()
				.lines()
				.any(|line| serde_json::from_str::<Value>(line).unwrap()["vers"] == version)
		};
		let pending: Vec<(String, String)> = members(&self.root)
			.into_iter()
			.filter(|(name, version, publish)| *publish && !listed(name, version))
			.map(|(name, version, _)| (name, version))
			.collect();
		if pending.is_empty() {
			return;
		}
		let packed = self.packed();
		let mut cargo = fixture_command(env!("CARGO"));
		cargo
			.args([
				"package",
				"--no-verify",
				"--allow-dirty",
				"--offline",
				"--quiet",
				"--target-dir",
			])
			.arg(&packed)
			.arg("--manifest-path")
			.arg(self.root.join("Cargo.toml"));
		for (name, _) in &pending {
			cargo.args(["-p", name]);
		}
		assert!(cargo.status().unwrap().success());
		let dl = self.index.parent().unwrap().join("dl");
		for (name, version) in &pending {
			let file = format!("{name}-{version}.crate");
			let bytes = std::fs::read(packed.join("package").join(&file)).unwrap();
			let cksum: String = Sha256::digest(&bytes).iter().map(|b| format!("{b:02x}")).collect();
			std::fs::write(dl.join(&file), &bytes).unwrap();
			let path = self.index.join(index_path(name));
			let mut text = std::fs::read_to_string(&path).unwrap_or_default();
			text.push_str(&format!(
				"{}\n",
				json!({"name": name, "vers": version, "cksum": cksum, "yanked": false})
			));
			write(&path, &text);
			self.git(&["tag", &format!("{name}-v{version}")]);
		}
	}

	fn run(&self) -> Result<Value, String> {
		self.run_with(|_| {})
	}

	/// Plan a trial merge of `rev` into `HEAD`.
	fn candidate(&self, rev: &str) -> Result<Value, String> {
		self.run_with(|command| {
			command.args(["plan", "--candidate", rev]);
		})
	}

	/// Plan with `setup` adjusting the command, such as its environment.
	fn run_with(&self, setup: impl FnOnce(&mut Command)) -> Result<Value, String> {
		let mut command = fixture_command(env!("CARGO_BIN_EXE_rust2-release"));
		self.api(&mut command);
		setup(&mut command);
		if command.get_args().next().is_none() {
			command.arg("plan");
		}
		let output = command
			.args(["--json", "--index"])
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

/// A stub program at `path`: the `sh` script on Unix, and on Windows, which runs no script by
/// its shebang, the batch file. Returns the path that runs it, relative to the fixture root.
fn tool(fixture: &Fixture, path: &str, sh: &str, cmd: &str) -> String {
	if cfg!(windows) {
		let path = format!("{path}.cmd");
		fixture.edit(&path, &cmd.replace('\n', "\r\n"));
		return path;
	}
	fixture.edit(path, sh);
	#[cfg(unix)]
	{
		let path = fixture.root.join(path);
		let mut permissions = std::fs::metadata(&path).unwrap().permissions();
		std::os::unix::fs::PermissionsExt::set_mode(&mut permissions, 0o755);
		std::fs::set_permissions(&path, permissions).unwrap();
	}
	path.into()
}

/// An outer wrapper that probes whatever it wraps as a compiler first, as sccache does.
fn probe(fixture: &Fixture) -> PathBuf {
	fixture.root.join(tool(
		fixture,
		"tools/probe",
		"#!/bin/sh\n\"$1\" -vV > /dev/null || exit 1\nexec \"$@\"\n",
		// `call`, since control never returns from a batch file `wrap` run without it.
		"@call \"%~1\" -vV > nul || exit /b 1\n@%*\n",
	))
}

fn write(path: &Path, text: &str) {
	std::fs::create_dir_all(path.parent().unwrap()).unwrap();
	std::fs::write(path, text).unwrap();
}

/// Each workspace member's `(name, version, publishable)`, read from the manifests as Cargo would.
fn members(root: &Path) -> Vec<(String, String, bool)> {
	let read = |dir: &Path| -> toml::Table {
		std::fs::read_to_string(dir.join("Cargo.toml"))
			.unwrap()
			.parse()
			.unwrap()
	};
	let manifest = read(root);
	let workspace = &manifest["workspace"];
	let mut dirs: Vec<PathBuf> = workspace["members"]
		.as_array()
		.unwrap()
		.iter()
		.map(|member| {
			let member = member.as_str().unwrap();
			assert!(!member.contains('*'), "a fixture lists its members without globs");
			root.join(member)
		})
		.collect();
	if manifest.contains_key("package") {
		dirs.insert(0, root.to_path_buf());
	}
	dirs.iter()
		.map(|dir| {
			let manifest = read(dir);
			let package = &manifest["package"];
			let version = match package.get("version") {
				None => "0.0.0",
				Some(toml::Value::String(version)) => version,
				Some(inherited) => {
					assert_eq!(inherited.get("workspace"), Some(&toml::Value::Boolean(true)));
					workspace["package"]["version"].as_str().unwrap()
				}
			};
			let publish = match package.get("publish") {
				None => true,
				Some(toml::Value::Boolean(publish)) => *publish,
				Some(registries) => !registries.as_array().unwrap().is_empty(),
			};
			(
				package["name"].as_str().unwrap().to_string(),
				version.to_string(),
				publish,
			)
		})
		.collect()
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

/// The crates whose next version is SemVer-incompatible with their published one.
fn breaking(plan: &Value) -> Vec<&str> {
	plan["crates"]
		.as_array()
		.unwrap()
		.iter()
		.filter(|c| c["breaking"] == true)
		.map(|c| c["name"].as_str().unwrap())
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
	Fixture::seeded("chain", || {
		let fixture = Fixture::build(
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
	})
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
	fixture.edit(".rust2-release/fix.json", "{}\n");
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
	assert_eq!(breaking(&plan), Vec::<&str>::new());
	assert_eq!(
		krate(&plan, "alpha")["commits"][0]["subject"],
		"docs(alpha): explain more"
	);
}

#[test]
fn breaking_commit_touching_only_unshipped_manifest_parts_plans_nothing() {
	// A crate whose published source is unchanged takes no bump, however its commits are marked:
	// `cargo publish` strips a path-only dev-dependency, and `repository` is metadata, not code.
	let fixture = chain();
	let manifest = std::fs::read_to_string(fixture.root.join("alpha/Cargo.toml")).unwrap();
	fixture.edit(
		"alpha/Cargo.toml",
		&format!(
			"{}\n[dev-dependencies]\ninternal = {{ path = \"../internal\" }}\n",
			manifest.replace("[package]\n", "[package]\nrepository = \"https://example.com/moved\"\n")
		),
	);
	fixture.edit("alpha/tests/ui.rs", "#[test]\nfn ui() {}\n");
	fixture.edit("alpha/MIGRATE.md", "# Migrating\n");
	fixture.lock();
	fixture.commit("feat(alpha)!: move the repository and test against internal", "");
	let plan = fixture.plan();
	expect(
		&plan,
		&[
			("alpha", "0.1.0", "none"),
			("beta", "0.1.0", "none"),
			("gamma", "0.1.0", "none"),
		],
	);
	assert_eq!(breaking(&plan), Vec::<&str>::new());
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
fn breaking_commit_lifts_group() {
	let fixture = Fixture::new(
		"[workspace.metadata.release]\ngroups = { kuic = [\"kuic\", \"kongest\"] }\npost-bump = [\"just\", \"rs\", \"cargo-nix\"]\n",
		&[("kuic", "0.1.0", ""), ("kongest", "0.1.0", ""), ("solo", "0.1.0", "")],
	);
	fixture.check_api();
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
	assert_eq!(breaking(&plan), ["kongest", "kuic"]);
	let kuic = krate(&plan, "kuic");
	assert_eq!(kuic["commits"][0]["breaking"], true);
	assert_eq!(
		krate(&plan, "kongest")["reasons"],
		json!(["API added", "code change", "group kuic breaks"])
	);
}

#[test]
fn each_crate_counts_commits_since_its_own_release() {
	// Crates released from different commits share one read of git history per release commit,
	// yet each counts only the commits since its own.
	let fixture = Fixture::new("", &[("alpha", "0.1.0", ""), ("beta", "0.1.0", "")]);
	fixture.publish();
	fixture.edit("alpha/src/lib.rs", "pub fn f() { let _ = 1; }\n");
	fixture.commit("fix(alpha): before beta's release", "");
	let manifest = std::fs::read_to_string(fixture.root.join("beta/Cargo.toml")).unwrap();
	fixture.edit("beta/Cargo.toml", &manifest.replace("0.1.0", "0.1.1"));
	fixture.edit("beta/src/lib.rs", "pub fn f() { let _ = 1; }\n");
	fixture.lock();
	fixture.commit("fix(beta): released", "");
	fixture.publish();
	fixture.edit("alpha/src/lib.rs", "pub fn f() { let _ = 2; }\n");
	fixture.commit("fix(alpha): after beta's release", "");
	let plan = fixture.plan();
	expect(&plan, &[("alpha", "0.1.1", "patch"), ("beta", "0.1.1", "none")]);
	let subjects = |name: &str| -> Vec<String> {
		krate(&plan, name)["commits"]
			.as_array()
			.unwrap()
			.iter()
			.map(|c| c["subject"].as_str().unwrap().to_string())
			.collect()
	};
	assert_eq!(
		subjects("alpha"),
		["fix(alpha): after beta's release", "fix(alpha): before beta's release"]
	);
	assert_eq!(subjects("beta"), Vec::<String>::new());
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
	assert_eq!(breaking(&plan), ["crypto"]);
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
fn hand_bumped_minor_is_kept() {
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
	assert_eq!(breaking(&plan), ["alpha"]);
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
	// A first release breaks no one.
	assert_eq!(breaking(&plan), Vec::<&str>::new());
	let output = fixture_command(env!("CARGO_BIN_EXE_rust2-release"))
		.args(["plan", "--index"])
		.arg(&fixture.index)
		.arg("--manifest-path")
		.arg(fixture.root.join("Cargo.toml"))
		.output()
		.unwrap();
	assert!(output.status.success());
	let summary = String::from_utf8(output.stdout).unwrap();
	assert!(
		summary.contains("Trusted Publishing registration: delta\n"),
		"{summary}"
	);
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
	// The edition moves the library target's edition too.
	assert_eq!(
		krate(&plan, "alpha")["manifest_changes"],
		json!(["edition now 2024", "targets alpha"])
	);
}

#[test]
fn compatible_minor_is_not_breaking() {
	let fixture = Fixture::new("", &[("stable", "1.2.0", "")]);
	fixture.publish();
	let manifest = std::fs::read_to_string(fixture.root.join("stable/Cargo.toml")).unwrap();
	fixture.edit("stable/Cargo.toml", &manifest.replace("1.2.0", "1.3.0"));
	fixture.lock();
	fixture.commit("feat(stable): add a method", "");
	let plan = fixture.plan();
	expect(&plan, &[("stable", "1.3.0", "minor")]);
	assert_eq!(krate(&plan, "stable")["breaking"], false);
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
	assert_eq!(krate(&plan, "alpha")["changed_files"], json!(["assets/table.bin"]));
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
	assert_eq!(breaking(&plan), ["alpha"]);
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

#[test]
fn explicit_default_features_is_no_change() {
	let fixture = Fixture::new(
		"[workspace.dependencies]\none = { path = \"one\", version = \"0.1.0\" }\n",
		&[
			("one", "0.1.0", "[features]\nx = []\n"),
			("alpha", "0.1.0", "[dependencies]\none.workspace = true\n"),
		],
	);
	fixture.publish();
	let root = std::fs::read_to_string(fixture.root.join("Cargo.toml")).unwrap();
	let root = root.replace("version = \"0.1.0\" }", "version = \"0.1.0\", features = [\"x\"] }");
	fixture.edit("Cargo.toml", &root);
	fixture.commit("feat: enable one's x", "");
	// Spelling out Cargo's defaults changes nothing alpha ships, though alpha's `one` still
	// differs from what shipped, so this commit is not alpha's.
	let root = root.replace("version = \"0.1.0\",", "version = \"^0.1.0\", default-features = true,");
	fixture.edit("Cargo.toml", &root);
	fixture.commit("feat!: spell out one's defaults", "");
	let plan = fixture.plan();
	expect(&plan, &[("alpha", "0.1.1", "patch"), ("one", "0.1.0", "none")]);
	let commits = &krate(&plan, "alpha")["commits"];
	assert_eq!(commits.as_array().unwrap().len(), 1, "{plan:#}");
	assert_eq!(commits[0]["subject"], "feat: enable one's x");
}

/// Move `alpha` under `crates/`, pointing back at the root with `package.workspace` when `explicit`.
fn move_alpha(fixture: &Fixture, explicit: bool) {
	std::fs::create_dir_all(fixture.root.join("crates")).unwrap();
	fixture.git(&["mv", "alpha", "crates/alpha"]);
	let root = std::fs::read_to_string(fixture.root.join("Cargo.toml")).unwrap();
	fixture.edit("Cargo.toml", &root.replace("\"alpha\"", "\"crates/alpha\""));
	for path in ["beta/Cargo.toml", "gamma/Cargo.toml"] {
		let text = std::fs::read_to_string(fixture.root.join(path)).unwrap();
		fixture.edit(path, &text.replace("../alpha", "../crates/alpha"));
	}
	if explicit {
		let text = std::fs::read_to_string(fixture.root.join("crates/alpha/Cargo.toml")).unwrap();
		fixture.edit(
			"crates/alpha/Cargo.toml",
			&text.replace("[package]\n", "[package]\nworkspace = \"../..\"\n"),
		);
	}
	fixture.lock();
	fixture.commit("refactor: move alpha under crates", "");
}

#[test]
fn moved_crate_is_no_change() {
	let fixture = chain();
	move_alpha(&fixture, false);
	expect(
		&fixture.plan(),
		&[
			("alpha", "0.1.0", "none"),
			("beta", "0.1.0", "none"),
			("gamma", "0.1.0", "none"),
		],
	);
}

#[test]
fn explicit_package_workspace_plans_like_any_crate() {
	let fixture = chain();
	move_alpha(&fixture, true);
	expect(
		&fixture.plan(),
		&[
			("alpha", "0.1.0", "none"),
			("beta", "0.1.0", "none"),
			("gamma", "0.1.0", "none"),
		],
	);
	fixture.edit("crates/alpha/src/lib.rs", "pub fn f() { let _ = 4; }\n");
	fixture.commit("fix(alpha): edge", "");
	let plan = fixture.plan();
	expect(
		&plan,
		&[
			("alpha", "0.1.1", "patch"),
			("beta", "0.1.0", "none"),
			("gamma", "0.1.1", "patch"),
		],
	);
	assert_eq!(krate(&plan, "alpha")["changed_files"], json!(["src/lib.rs"]));
}

#[test]
fn uninitialized_submodule_is_skipped_and_config_untouched() {
	let fixture = chain();
	let head = fixture.git(&["rev-parse", "HEAD"]);
	fixture.edit(
		".gitmodules",
		"[submodule \"vendor\"]\n\tpath = alpha/vendor\n\turl = https://example.invalid/vendor.git\n",
	);
	fixture.git(&[
		"update-index",
		"--add",
		"--cacheinfo",
		&format!("160000,{},alpha/vendor", head.trim()),
	]);
	fixture.commit("chore(alpha): vendor a submodule", "");
	// A new file widens what may ship, so the plan lists the package too.
	fixture.edit("alpha/src/new.rs", "pub fn g() {}\n");
	let config = std::fs::read(fixture.root.join(".git/config")).unwrap();
	let plan = fixture.plan();
	expect(
		&plan,
		&[
			("alpha", "0.1.1", "patch"),
			("beta", "0.1.0", "none"),
			("gamma", "0.1.1", "patch"),
		],
	);
	assert_eq!(krate(&plan, "alpha")["changed_files"], json!(["src/new.rs"]));
	assert_eq!(std::fs::read(fixture.root.join(".git/config")).unwrap(), config);
}

#[test]
fn excluding_a_shipped_file_is_a_change() {
	let fixture = Fixture::new("", &[("alpha", "0.1.0", "")]);
	fixture.edit("alpha/src/extra.rs", "pub fn extra() {}\n");
	fixture.commit("feat(alpha): extra", "");
	fixture.publish();
	let manifest = std::fs::read_to_string(fixture.root.join("alpha/Cargo.toml")).unwrap();
	fixture.edit(
		"alpha/Cargo.toml",
		&format!("{manifest}exclude = [\"/src/extra.rs\"]\n"),
	);
	fixture.commit("feat(alpha)!: stop shipping extra", "");
	let plan = fixture.plan();
	// The file is unchanged on disk, but the package no longer holds it.
	expect(&plan, &[("alpha", "0.2.0", "minor")]);
	assert_eq!(krate(&plan, "alpha")["changed_files"], json!(["src/extra.rs"]));
}

#[test]
fn root_commit_counts_while_the_member_inherited_it() {
	let fixture = Fixture::new(
		"[workspace.package]\nrust-version = \"1.85\"\n",
		&[("alpha", "0.1.0", "rust-version.workspace = true\n")],
	);
	fixture.publish();
	let root = std::fs::read_to_string(fixture.root.join("Cargo.toml")).unwrap();
	fixture.edit("Cargo.toml", &root.replace("1.85", "1.90"));
	fixture.commit("chore(msrv)!: require Rust 1.90", "");
	// The member later pins the same value itself; the raise it inherited still ships.
	let manifest = std::fs::read_to_string(fixture.root.join("alpha/Cargo.toml")).unwrap();
	fixture.edit(
		"alpha/Cargo.toml",
		&manifest.replace("rust-version.workspace = true", "rust-version = \"1.90\""),
	);
	fixture.commit("chore(alpha): pin its msrv", "");
	let plan = fixture.plan();
	expect(&plan, &[("alpha", "0.2.0", "minor")]);
	let subjects: Vec<&str> = krate(&plan, "alpha")["commits"]
		.as_array()
		.unwrap()
		.iter()
		.map(|c| c["subject"].as_str().unwrap())
		.collect();
	assert_eq!(
		subjects,
		["chore(alpha): pin its msrv", "chore(msrv)!: require Rust 1.90"]
	);
}

#[test]
fn dependency_properties_compare_per_target() {
	let fixture = Fixture::new(
		"[workspace.dependencies]\none = { path = \"one\", version = \"0.1.0\", features = [\"extra\"] }\n",
		&[
			("one", "0.1.0", "[features]\nextra = []\n"),
			(
				"alpha",
				"0.1.0",
				"[target.'cfg(target_os = \"linux\")'.dependencies]\none.workspace = true\n\
				 [target.'cfg(windows)'.dependencies]\none = { path = \"../one\", version = \"0.1.0\", features = [\"extra\"] }\n\
				 [target.'cfg(target_os = \"macos\")'.dependencies]\none = { path = \"../one\", version = \"0.1.0\" }\n",
			),
		],
	);
	fixture.publish();
	let root = std::fs::read_to_string(fixture.root.join("Cargo.toml")).unwrap();
	fixture.edit("Cargo.toml", &root.replace(", features = [\"extra\"]", ""));
	fixture.commit("feat!: drop one's extra by default", "");
	// Linux lost `extra`; the feature sets across targets are the same as before.
	expect(
		&fixture.plan(),
		&[("alpha", "0.2.0", "minor"), ("one", "0.1.0", "none")],
	);
}

// Attribution is conservative by key: a breaking edit, its revert, and a different surviving
// edit to the same listing, inherited field, or dependency still plan the breaking bump.

#[test]
fn reverted_exclude_still_marks_a_surviving_listing_change() {
	let fixture = Fixture::new("", &[("alpha", "0.1.0", "")]);
	fixture.edit("alpha/src/extra.rs", "pub fn extra() {}\n");
	fixture.edit("alpha/src/other.rs", "pub fn other() {}\n");
	fixture.commit("feat(alpha): extra and other", "");
	fixture.publish();
	let manifest = std::fs::read_to_string(fixture.root.join("alpha/Cargo.toml")).unwrap();
	fixture.edit(
		"alpha/Cargo.toml",
		&format!("{manifest}exclude = [\"/src/extra.rs\"]\n"),
	);
	fixture.commit("feat(alpha)!: stop shipping extra", "");
	fixture.edit("alpha/Cargo.toml", &manifest);
	fixture.commit("revert(alpha): ship extra again", "");
	fixture.edit(
		"alpha/Cargo.toml",
		&format!("{manifest}exclude = [\"/src/other.rs\"]\n"),
	);
	fixture.commit("chore(alpha): stop shipping other", "");
	let plan = fixture.plan();
	expect(&plan, &[("alpha", "0.2.0", "minor")]);
	assert_eq!(krate(&plan, "alpha")["changed_files"], json!(["src/other.rs"]));
}

#[test]
fn reverted_root_raise_still_marks_a_differing_field() {
	let fixture = Fixture::new(
		"[workspace.package]\nrust-version = \"1.88\"\n",
		&[("alpha", "0.1.0", "rust-version.workspace = true\n")],
	);
	fixture.publish();
	let root = std::fs::read_to_string(fixture.root.join("Cargo.toml")).unwrap();
	fixture.edit("Cargo.toml", &root.replace("1.88", "1.90"));
	fixture.commit("chore(msrv)!: require Rust 1.90", "");
	fixture.edit("Cargo.toml", &root);
	fixture.commit("revert: back to Rust 1.88", "");
	let manifest = std::fs::read_to_string(fixture.root.join("alpha/Cargo.toml")).unwrap();
	fixture.edit(
		"alpha/Cargo.toml",
		&manifest.replace("rust-version.workspace = true", "rust-version = \"1.86\""),
	);
	fixture.commit("chore(alpha): widen its msrv", "");
	expect(&fixture.plan(), &[("alpha", "0.2.0", "minor")]);
}

#[test]
fn reverted_dependency_edit_still_marks_a_differing_dependency() {
	let fixture = Fixture::new(
		"[workspace.dependencies]\none = { path = \"one\", version = \"0.1.0\", default-features = false }\n",
		&[
			("one", "0.1.0", ""),
			("alpha", "0.1.0", "[dependencies]\none.workspace = true\n"),
		],
	);
	fixture.publish();
	let root = std::fs::read_to_string(fixture.root.join("Cargo.toml")).unwrap();
	fixture.edit("Cargo.toml", &root.replace(", default-features = false", ""));
	fixture.commit("feat!: enable one's defaults", "");
	fixture.edit("Cargo.toml", &root);
	fixture.commit("revert: keep one's defaults off", "");
	fixture.edit(
		"Cargo.toml",
		&root.replace("version = \"0.1.0\"", "version = \">=0.1.0, <0.2.5\""),
	);
	fixture.commit("chore: loosen one's requirement", "");
	let plan = fixture.plan();
	expect(&plan, &[("alpha", "0.2.0", "minor"), ("one", "0.1.0", "none")]);
	assert_eq!(
		krate(&plan, "alpha")["commits"].as_array().unwrap().len(),
		3,
		"{plan:#}"
	);
}

#[test]
fn clean_root_revert_plans_nothing() {
	let fixture = Fixture::new(
		"[workspace.package]\nrust-version = \"1.88\"\n",
		&[("alpha", "0.1.0", "rust-version.workspace = true\n")],
	);
	fixture.publish();
	let root = std::fs::read_to_string(fixture.root.join("Cargo.toml")).unwrap();
	fixture.edit("Cargo.toml", &root.replace("1.88", "1.90"));
	fixture.commit("chore(msrv)!: require Rust 1.90", "");
	fixture.edit("Cargo.toml", &root);
	fixture.commit("revert: back to Rust 1.88", "");
	let plan = fixture.plan();
	expect(&plan, &[("alpha", "0.1.0", "none")]);
	assert_eq!(krate(&plan, "alpha")["commits"], json!([]));
}

/// `alpha` shipping only `/src`, with `assets/logo.png` (not UTF-8) committed before its
/// release when `before`, or after it otherwise.
fn shipping_an_asset(before: bool) -> Fixture {
	let fixture = Fixture::new("", &[("alpha", "0.1.0", "include = [\"/src\"]\n")]);
	let add = || {
		std::fs::create_dir_all(fixture.root.join("alpha/assets")).unwrap();
		std::fs::write(
			fixture.root.join("alpha/assets/logo.png"),
			[0x89, b'P', b'N', b'G', 0xff, 0xfe, 0],
		)
		.unwrap();
		fixture.commit("chore(alpha): add the logo", "");
	};
	if before {
		add();
	}
	fixture.publish();
	if !before {
		add();
	}
	let manifest = std::fs::read_to_string(fixture.root.join("alpha/Cargo.toml")).unwrap();
	fixture.edit(
		"alpha/Cargo.toml",
		&manifest.replace("[\"/src\"]", "[\"/src\", \"/assets\"]"),
	);
	fixture.commit("feat(alpha)!: ship the logo", "");
	fixture
}

#[test]
fn breaking_include_ships_a_binary_asset() {
	let plan = shipping_an_asset(true).plan();
	expect(&plan, &[("alpha", "0.2.0", "minor")]);
	assert_eq!(krate(&plan, "alpha")["changed_files"], json!(["assets/logo.png"]));
}

#[test]
fn breaking_include_ships_an_asset_added_after_the_release() {
	let plan = shipping_an_asset(false).plan();
	expect(&plan, &[("alpha", "0.2.0", "minor")]);
	assert_eq!(krate(&plan, "alpha")["changed_files"], json!(["assets/logo.png"]));
}

#[test]
fn root_raise_pinned_by_the_member_before_the_root_reverts() {
	let fixture = Fixture::new(
		"[workspace.package]\nrust-version = \"1.88\"\n",
		&[("alpha", "0.1.0", "rust-version.workspace = true\n")],
	);
	fixture.publish();
	let root = std::fs::read_to_string(fixture.root.join("Cargo.toml")).unwrap();
	fixture.edit("Cargo.toml", &root.replace("1.88", "1.90"));
	fixture.commit("chore(msrv)!: require Rust 1.90", "");
	let manifest = std::fs::read_to_string(fixture.root.join("alpha/Cargo.toml")).unwrap();
	fixture.edit(
		"alpha/Cargo.toml",
		&manifest.replace("rust-version.workspace = true", "rust-version = \"1.90\""),
	);
	fixture.commit("chore(alpha): pin its msrv", "");
	fixture.edit("Cargo.toml", &root);
	fixture.commit("revert: back to Rust 1.88 for the rest", "");
	expect(&fixture.plan(), &[("alpha", "0.2.0", "minor")]);
}

#[test]
fn root_raise_adopted_later_through_inheritance() {
	let fixture = Fixture::new(
		"[workspace.package]\nrust-version = \"1.88\"\n",
		&[("alpha", "0.1.0", "rust-version = \"1.88\"\n")],
	);
	fixture.publish();
	let root = std::fs::read_to_string(fixture.root.join("Cargo.toml")).unwrap();
	fixture.edit("Cargo.toml", &root.replace("1.88", "1.90"));
	fixture.commit("chore(msrv)!: require Rust 1.90", "");
	let manifest = std::fs::read_to_string(fixture.root.join("alpha/Cargo.toml")).unwrap();
	fixture.edit(
		"alpha/Cargo.toml",
		&manifest.replace("rust-version = \"1.88\"", "rust-version.workspace = true"),
	);
	fixture.commit("chore(alpha): inherit the msrv", "");
	let plan = fixture.plan();
	expect(&plan, &[("alpha", "0.2.0", "minor")]);
	let subjects: Vec<&str> = krate(&plan, "alpha")["commits"]
		.as_array()
		.unwrap()
		.iter()
		.map(|c| c["subject"].as_str().unwrap())
		.collect();
	assert_eq!(
		subjects,
		["chore(alpha): inherit the msrv", "chore(msrv)!: require Rust 1.90"]
	);
}

#[test]
fn respelled_requirement_is_no_change() {
	let fixture = Fixture::new(
		"[workspace.dependencies]\none = { path = \"one\", version = \"0.1.0\" }\n",
		&[
			("one", "0.1.0", ""),
			("alpha", "0.1.0", "[dependencies]\none.workspace = true\n"),
		],
	);
	fixture.publish();
	let root = std::fs::read_to_string(fixture.root.join("Cargo.toml")).unwrap();
	fixture.edit("Cargo.toml", &root.replace("version = \"0.1.0\"", "version = \"0.1\""));
	fixture.commit("feat!: respell one's requirement", "");
	expect(&fixture.plan(), &[("alpha", "0.1.0", "none"), ("one", "0.1.0", "none")]);
}

#[test]
fn root_include_edit_relists_an_inheriting_crate() {
	let fixture = Fixture::new(
		"[workspace.package]\ninclude = [\"/src\", \"/assets\"]\n",
		&[("alpha", "0.1.0", "include.workspace = true\n")],
	);
	fixture.edit("alpha/assets/table.bin", "data\n");
	fixture.commit("chore(alpha): add the table", "");
	fixture.publish();
	let root = std::fs::read_to_string(fixture.root.join("Cargo.toml")).unwrap();
	fixture.edit("Cargo.toml", &root.replace(", \"/assets\"", ""));
	fixture.commit("feat!: stop shipping assets", "");
	let plan = fixture.plan();
	expect(&plan, &[("alpha", "0.2.0", "minor")]);
	assert_eq!(krate(&plan, "alpha")["changed_files"], json!(["assets/table.bin"]));
}

#[test]
fn breaking_commit_before_a_move_still_counts() {
	let fixture = chain();
	fixture.check_api();
	fixture.edit("alpha/src/lib.rs", "pub fn renamed() {}\n");
	fixture.commit("refactor(alpha)!: rename f", "");
	move_alpha(&fixture, false);
	let plan = fixture.plan();
	expect(
		&plan,
		&[
			("alpha", "0.2.0", "minor"),
			("beta", "0.1.1", "patch"),
			("gamma", "0.1.1", "patch"),
		],
	);
	assert_eq!(
		krate(&plan, "alpha")["commits"][1]["subject"],
		"refactor(alpha)!: rename f"
	);
}

#[test]
fn file_replaced_by_a_directory_is_a_change() {
	let fixture = Fixture::new("", &[("alpha", "0.1.0", "")]);
	fixture.edit("alpha/data/table", "one\n");
	fixture.edit("alpha/data/list/a", "a\n");
	fixture.commit("chore(alpha): add data", "");
	fixture.publish();
	std::fs::remove_file(fixture.root.join("alpha/data/table")).unwrap();
	fixture.edit("alpha/data/table/part", "one\n");
	std::fs::remove_dir_all(fixture.root.join("alpha/data/list")).unwrap();
	fixture.edit("alpha/data/list", "a\n");
	fixture.commit("fix(alpha): reshape data", "");
	let plan = fixture.plan();
	expect(&plan, &[("alpha", "0.1.1", "patch")]);
	assert_eq!(
		krate(&plan, "alpha")["changed_files"],
		json!(["data/list", "data/list/a", "data/table", "data/table/part"])
	);
}

/// Move a single-crate workspace's `alpha` from `from` to `to` and commit.
fn relocate(fixture: &Fixture, from: &str, to: &str, subject: &str) {
	let staging = "moving";
	fixture.git(&["mv", from, staging]);
	// An emptied parent left behind would take the move as a subdirectory.
	let _ = std::fs::remove_dir(fixture.root.join(to));
	if let Some(parent) = Path::new(to).parent() {
		std::fs::create_dir_all(fixture.root.join(parent)).unwrap();
	}
	fixture.git(&["mv", staging, to]);
	let root = std::fs::read_to_string(fixture.root.join("Cargo.toml")).unwrap();
	fixture.edit(
		"Cargo.toml",
		&root.replace(&format!("\"{from}\""), &format!("\"{to}\"")),
	);
	fixture.lock();
	fixture.commit(subject, "");
}

#[test]
fn breaking_commit_before_a_move_into_a_parent_still_counts() {
	let fixture = Fixture::new("", &[("alpha", "0.1.0", "")]);
	relocate(&fixture, "alpha", "crates/alpha", "refactor: nest alpha");
	fixture.publish();
	fixture.edit("crates/alpha/src/lib.rs", "pub fn renamed() {}\n");
	fixture.commit("refactor(alpha)!: rename f", "");
	// `crates/alpha` becomes `crates`, so the old paths sit under the new directory.
	relocate(&fixture, "crates/alpha", "crates", "refactor: flatten alpha");
	expect(&fixture.plan(), &[("alpha", "0.2.0", "minor")]);
}

#[test]
fn root_crate_moved_into_a_directory() {
	let fixture = Fixture::new(
		"\n[package]\nname = \"kio\"\nversion = \"0.1.0\"\nedition = \"2024\"\nlicense = \"MIT\"\ndescription = \"root\"\ninclude = [\"/src\"]\n",
		&[("macros", "0.1.0", "")],
	);
	fixture.publish();
	let root = std::fs::read_to_string(fixture.root.join("Cargo.toml")).unwrap();
	let (workspace, package) = root.split_once("\n[package]").unwrap();
	fixture.edit("Cargo.toml", &workspace.replace("\"macros\"]", "\"macros\", \"kio\"]"));
	fixture.edit("kio/Cargo.toml", &format!("[package]{package}"));
	std::fs::create_dir_all(fixture.root.join("kio")).unwrap();
	fixture.git(&["mv", "src", "kio/src"]);
	fixture.lock();
	fixture.commit("refactor: move kio under kio/", "");
	expect(
		&fixture.plan(),
		&[("kio", "0.1.0", "none"), ("macros", "0.1.0", "none")],
	);
}

#[test]
fn a_new_occupant_of_the_old_directory_is_not_the_moved_crate() {
	let fixture = chain();
	move_alpha(&fixture, false);
	fixture.edit(
		"alpha/Cargo.toml",
		"[package]\nname = \"delta\"\nversion = \"0.1.0\"\nedition = \"2024\"\npublish = false\n",
	);
	fixture.edit("alpha/src/lib.rs", "pub fn d() {}\n");
	let root = std::fs::read_to_string(fixture.root.join("Cargo.toml")).unwrap();
	fixture.edit("Cargo.toml", &root.replace("\"internal\"]", "\"internal\", \"alpha\"]"));
	fixture.lock();
	fixture.commit("feat(delta)!: a new crate where alpha was", "");
	fixture.edit("crates/alpha/src/lib.rs", "pub fn f() { let _ = 5; }\n");
	fixture.commit("fix(alpha): edge", "");
	let plan = fixture.plan();
	expect(
		&plan,
		&[
			("alpha", "0.1.1", "patch"),
			("beta", "0.1.0", "none"),
			("gamma", "0.1.1", "patch"),
		],
	);
	assert_eq!(krate(&plan, "alpha")["breaking"], false);
}

#[test]
fn prerelease_requirement_edit_is_a_change() {
	let fixture = Fixture::new(
		"[workspace.dependencies]\none = { path = \"one\", version = \"^0.1.0, <0.2.0-rc.2\" }\n",
		&[
			("one", "0.1.0", ""),
			("alpha", "0.1.0", "[dependencies]\none.workspace = true\n"),
		],
	);
	fixture.publish();
	let root = std::fs::read_to_string(fixture.root.join("Cargo.toml")).unwrap();
	// Without the caret, 0.2.0-rc.1 now matches.
	fixture.edit(
		"Cargo.toml",
		&root.replace("^0.1.0, <0.2.0-rc.2", ">=0.1.0, <0.2.0-rc.2"),
	);
	fixture.commit("chore: admit one's 0.2 release candidate", "");
	expect(
		&fixture.plan(),
		&[("alpha", "0.1.1", "patch"), ("one", "0.1.0", "none")],
	);
}

#[test]
fn whatever_stays_at_a_moved_crates_old_path_is_not_the_crate() {
	let fixture = chain();
	move_alpha(&fixture, false);
	let manifest = std::fs::read_to_string(fixture.root.join("crates/alpha/Cargo.toml")).unwrap();
	// A same-named copy left behind, outside the workspace.
	fixture.edit("alpha/Cargo.toml", &manifest);
	fixture.edit("alpha/src/lib.rs", "pub fn f() {}\n");
	fixture.commit("test: keep a copy of alpha as a fixture", "");
	fixture.edit("crates/alpha/src/lib.rs", "pub fn renamed() {}\n");
	fixture.commit("refactor(alpha)!: rename f", "");
	fixture.edit("alpha/Cargo.toml", "not [[ a manifest\n");
	fixture.commit("test: break the fixture's manifest", "");
	let plan = fixture.plan();
	expect(
		&plan,
		&[
			("alpha", "0.2.0", "minor"),
			("beta", "0.1.1", "patch"),
			("gamma", "0.1.1", "patch"),
		],
	);
}

#[test]
fn a_branch_from_before_a_move_does_not_hide_a_later_breaking_commit() {
	let fixture = chain();
	fixture.git(&["branch", "before-move"]);
	move_alpha(&fixture, false);
	fixture.edit("crates/alpha/src/lib.rs", "pub fn renamed() {}\n");
	fixture.commit("refactor(alpha)!: rename f", "");
	fixture.git(&["checkout", "-q", "before-move"]);
	let manifest = std::fs::read_to_string(fixture.root.join("alpha/Cargo.toml")).unwrap();
	fixture.edit("alpha/Cargo.toml", &format!("{manifest}keywords = [\"x\"]\n"));
	fixture.git(&["add", "-A"]);
	// Committed later than the breaking commit, so the log lists it first.
	fixture.git_with(
		&[("GIT_COMMITTER_DATE", "2090-01-01 00:00:00 +0000")],
		&["commit", "-q", "-m", "chore(alpha): add a keyword"],
	);
	fixture.git(&["checkout", "-q", "main"]);
	fixture.git(&["merge", "-q", "--no-edit", "before-move"]);
	let plan = fixture.plan();
	expect(
		&plan,
		&[
			("alpha", "0.2.0", "minor"),
			("beta", "0.1.1", "patch"),
			("gamma", "0.1.1", "patch"),
		],
	);
}

/// Each `cargo-semver-checks` lint id in a crate's breaks.
fn lints(plan: &Value, name: &str) -> Vec<String> {
	krate(plan, name)["breaks"]
		.as_array()
		.unwrap()
		.iter()
		.filter(|b| b["source"] == "cargo-semver-checks")
		.map(|b| b["id"].as_str().unwrap().to_string())
		.collect()
}

#[test]
fn api_checks_tell_additions_from_breaks() {
	let fixture = chain();
	fixture.check_api();
	fixture.edit("alpha/src/lib.rs", "pub fn f() {}\npub fn g() {}\n");
	fixture.commit("feat(alpha): add g", "");
	let plan = fixture.plan();
	expect(
		&plan,
		&[
			("alpha", "0.1.1", "patch"),
			("beta", "0.1.0", "none"),
			("gamma", "0.1.1", "patch"),
		],
	);
	assert_eq!(krate(&plan, "alpha")["api_checked"], true);
	assert_eq!(krate(&plan, "alpha")["breaks"], json!([]));
	// An addition on 0.x stays a patch but is still additive.
	assert_eq!(krate(&plan, "alpha")["level"], "additive");
	assert_eq!(
		krate(&plan, "alpha")["additions"],
		json!([{"source": "rustdoc", "id": "function", "message": "function added or changed", "items": ["function alpha::g"]}])
	);
	assert_eq!(krate(&plan, "gamma")["level"], "fix");
	// A dependent of a compatible change is not checked.
	assert_eq!(krate(&plan, "beta")["api_checked"], false);

	// A removal the commits never called breaking still breaks callers.
	fixture.edit("alpha/src/lib.rs", "pub fn g() {}\n");
	fixture.commit("fix(alpha): drop f", "");
	let plan = fixture.plan();
	expect(
		&plan,
		&[
			("alpha", "0.2.0", "minor"),
			("beta", "0.1.1", "patch"),
			("gamma", "0.1.1", "patch"),
		],
	);
	assert_eq!(breaking(&plan), ["alpha"]);
	let alpha = krate(&plan, "alpha");
	assert_eq!(alpha["level"], "breaking");
	assert_eq!(lints(&plan, "alpha"), ["function_missing"]);
	assert_eq!(
		alpha["breaks"][0]["items"],
		json!(["function alpha::f, previously in file src/lib.rs:1"])
	);
	assert!(
		alpha["reasons"]
			.as_array()
			.unwrap()
			.contains(&json!("API: function_missing"))
	);
	// beta depends on the breaking alpha, so it is checked too, and exposes none of it.
	let beta = krate(&plan, "beta");
	assert_eq!(beta["api_checked"], true);
	assert_eq!(beta["breaks"], json!([]));
	assert_eq!(beta["recheck"], true);
}

#[test]
fn feature_removed_from_default_breaks() {
	let features = "[features]\ndefault = [\"client\"]\nclient = []\nserver = []\n";
	let fixture = Fixture::new("", &[("auth", "0.3.1", features)]);
	fixture.edit("auth/src/lib.rs", "#[cfg(feature = \"client\")]\npub fn client() {}\n");
	fixture.commit("feat(auth): client", "");
	fixture.publish();
	// An all-features rustdoc build sees the same API; only the manifest shows the break.
	let manifest = std::fs::read_to_string(fixture.root.join("auth/Cargo.toml")).unwrap();
	fixture.edit(
		"auth/Cargo.toml",
		&manifest.replace("default = [\"client\"]", "default = []"),
	);
	fixture.commit("fix(auth): lighter defaults", "");
	let plan = fixture.plan();
	expect(&plan, &[("auth", "0.4.0", "minor")]);
	assert_eq!(
		krate(&plan, "auth")["breaks"],
		json!([{"source": "feature", "id": null, "message": "feature `default` no longer enables `client`", "items": []}])
	);

	// Dropping a public feature breaks too; dropping a private one does not.
	fixture.edit("auth/Cargo.toml", &manifest.replace("server = []\n", ""));
	fixture.commit("fix(auth): drop server", "");
	let plan = fixture.plan();
	expect(&plan, &[("auth", "0.4.0", "minor")]);
	assert_eq!(krate(&plan, "auth")["breaks"][0]["message"], "feature `server` removed");
}

#[test]
fn exposed_dependency_break_breaks_only_its_exposers() {
	let on_core = "[dependencies]\ncore-types = { path = \"../core-types\", version = \"0.1.0\" }\n";
	let fixture = Fixture::new(
		"",
		&[
			("core-types", "0.1.0", ""),
			("exposing", "1.2.0", on_core),
			("internal-use", "1.2.0", on_core),
		],
	);
	fixture.check_api();
	fixture.edit("core-types/src/lib.rs", "pub struct Patterns;\npub fn f() {}\n");
	fixture.edit(
		"exposing/src/lib.rs",
		"pub struct Grant {\n    pub patterns: core_types::Patterns,\n}\n",
	);
	fixture.edit(
		"internal-use/src/lib.rs",
		"pub fn grant() {\n    let _ = core_types::Patterns;\n}\n",
	);
	fixture.commit("feat: grants", "");
	fixture.publish();

	// A breaking release of core-types leaves Patterns' shape and path untouched.
	fixture.edit(
		"core-types/src/lib.rs",
		"pub struct Patterns;\npub fn f() {}\npub fn g() {}\n",
	);
	fixture.commit("feat(core-types)!: new matching semantics", "");
	let plan = fixture.plan();
	expect(
		&plan,
		&[
			("core-types", "0.2.0", "minor"),
			("exposing", "2.0.0", "major"),
			("internal-use", "1.2.1", "patch"),
		],
	);
	let exposing = krate(&plan, "exposing");
	assert_eq!(exposing["api_checked"], true);
	assert_eq!(exposing["breaks"][0]["source"], "public-dependency");
	assert!(
		exposing["reasons"]
			.as_array()
			.unwrap()
			.contains(&json!("exposes core-types 0.2.0"))
	);
	let internal = krate(&plan, "internal-use");
	assert_eq!(internal["api_checked"], true);
	assert_eq!(internal["breaks"], json!([]));
}

#[test]
fn private_features_stay_out_of_the_api() {
	let features = "[features]\n_test-hooks = []\npublic = []\n";
	let fixture = Fixture::new("", &[("alpha", "0.1.0", features)]);
	fixture.check_api();
	fixture.edit(
		"alpha/src/lib.rs",
		"pub fn f() {}\n#[cfg(feature = \"_test-hooks\")]\npub fn hook() {}\n#[cfg(feature = \"public\")]\npub fn public() {}\n",
	);
	fixture.commit("feat: hooks", "");
	fixture.publish();
	fixture.edit(
		"alpha/src/lib.rs",
		"pub fn f() {}\n#[cfg(feature = \"public\")]\npub fn public() {}\n",
	);
	fixture.commit("fix: drop the test hook", "");
	let plan = fixture.plan();
	expect(&plan, &[("alpha", "0.1.1", "patch")]);
	assert_eq!(krate(&plan, "alpha")["api_checked"], true);

	// The public feature's items still count.
	fixture.edit("alpha/src/lib.rs", "pub fn f() {}\n");
	fixture.commit("fix: drop public", "");
	let plan = fixture.plan();
	expect(&plan, &[("alpha", "0.2.0", "minor")]);
	assert_eq!(lints(&plan, "alpha"), ["function_missing"]);
}

#[test]
fn baseline_rustdoc_is_built_once() {
	let fixture = chain();
	fixture.check_api();
	fixture.edit("alpha/src/lib.rs", "pub fn g() {}\n");
	fixture.commit("fix(alpha): rename f", "");
	expect(
		&fixture.plan(),
		&[
			("alpha", "0.2.0", "minor"),
			("beta", "0.1.1", "patch"),
			("gamma", "0.1.1", "patch"),
		],
	);
	let cache = fixture.root.join("target/rust2-release/rustdoc");
	let cached: Vec<PathBuf> = std::fs::read_dir(&cache)
		.unwrap()
		.map(|e| e.unwrap().path())
		.filter(|p| {
			let name = p.file_name().unwrap().to_str().unwrap();
			name.starts_with("alpha-0.1.0-") && !name.ends_with(".artifacts.json")
		})
		.collect();
	assert_eq!(cached.len(), 1, "{cached:?}");
	// The next plan reads the cached baseline rather than rebuilding it: one that already
	// lacks `f` hides the break.
	std::fs::copy(fixture.root.join("target/doc/alpha.json"), &cached[0]).unwrap();
	expect(
		&fixture.plan(),
		&[
			("alpha", "0.1.1", "patch"),
			("beta", "0.1.0", "none"),
			("gamma", "0.1.1", "patch"),
		],
	);
}

#[test]
fn check_command_reports_breaks_as_json() {
	let fixture = Fixture::new(
		"[workspace.metadata.release]\ncheck = [\"sh\", \"check.sh\"]\n",
		&[("alpha", "0.1.0", ""), ("beta", "0.1.0", "")],
	);
	let report = |json: &str| {
		fixture.edit("check.sh", &format!("echo checking >&2\ncat <<'END'\n{json}\nEND\n"));
	};
	report(r#"[]"#);
	fixture.commit("chore: checker", "");
	fixture.publish();
	expect(
		&fixture.plan(),
		&[("alpha", "0.1.0", "none"), ("beta", "0.1.0", "none")],
	);

	// A break the checker finds gates the release rather than failing it.
	report(
		r#"[{"package": "alpha", "bump": "major", "breaks": ["removed moq_session_close from the C API"]}, {"package": "beta", "bump": "minor", "additions": ["added moq_session_open"]}]"#,
	);
	let plan = fixture.plan();
	expect(&plan, &[("alpha", "0.2.0", "minor"), ("beta", "0.1.1", "patch")]);
	assert_eq!(krate(&plan, "alpha")["level"], "breaking");
	// A minor on 0.x is an addition that takes a patch.
	assert_eq!(krate(&plan, "beta")["level"], "additive");
	assert_eq!(
		krate(&plan, "beta")["additions"],
		json!([{"source": "external", "id": null, "message": "added moq_session_open", "items": []}])
	);
	assert_eq!(breaking(&plan), ["alpha"]);
	assert_eq!(
		krate(&plan, "alpha")["breaks"],
		json!([{"source": "external", "id": null, "message": "removed moq_session_close from the C API", "items": []}])
	);
	assert_eq!(krate(&plan, "beta")["reasons"], json!(["check: minor"]));

	report("## API diff\n- removed moq_session_close");
	assert!(fixture.run().unwrap_err().contains("reading the check command"));
	fixture.edit("check.sh", "echo '[]'\nexit 1\n");
	assert!(fixture.run().unwrap_err().contains("it must exit 0"));
	report(r#"[{"package": "nope", "bump": "none"}]"#);
	assert!(
		fixture
			.run()
			.unwrap_err()
			.contains("names nope, which is not a published workspace crate")
	);
}

#[test]
fn exposure_follows_renames_and_reexports() {
	let fixture = Fixture::new(
		"",
		&[
			("core-types", "0.1.0", ""),
			(
				"renamed",
				"0.3.0",
				"[dependencies]\nct = { package = \"core-types\", path = \"../core-types\", version = \"0.1.0\" }\n",
			),
			(
				"middle",
				"0.5.0",
				"[dependencies]\ncore-types = { path = \"../core-types\", version = \"0.1.0\" }\n",
			),
			(
				"outer",
				"0.7.0",
				"[dependencies]\nmiddle = { path = \"../middle\", version = \"0.5.0\" }\n",
			),
		],
	);
	fixture.check_api();
	fixture.edit("core-types/src/lib.rs", "pub struct Patterns;\n");
	fixture.edit("renamed/src/lib.rs", "pub fn grant(_: ct::Patterns) {}\n");
	fixture.edit("middle/src/lib.rs", "pub use core_types::Patterns;\n");
	// outer names core-types' type only through middle's re-export.
	fixture.edit("outer/src/lib.rs", "pub fn grant(_: middle::Patterns) {}\n");
	fixture.commit("feat: grants", "");
	fixture.publish();

	fixture.edit("core-types/src/lib.rs", "pub struct Patterns;\npub fn g() {}\n");
	fixture.commit("feat(core-types)!: new matching semantics", "");
	let plan = fixture.plan();
	expect(
		&plan,
		&[
			("core-types", "0.2.0", "minor"),
			("middle", "0.6.0", "minor"),
			("outer", "0.8.0", "minor"),
			("renamed", "0.4.0", "minor"),
		],
	);
	for name in ["middle", "outer", "renamed"] {
		assert!(
			krate(&plan, name)["reasons"]
				.as_array()
				.unwrap()
				.contains(&json!("exposes core-types 0.2.0")),
			"{name}: {plan:#}"
		);
	}
}

#[test]
fn library_targets_added_and_removed() {
	let fixture = Fixture::new("", &[("tool", "0.4.0", ""), ("both", "1.0.0", "")]);
	std::fs::remove_file(fixture.root.join("tool/src/lib.rs")).unwrap();
	fixture.edit("tool/src/main.rs", "fn main() {}\n");
	fixture.edit("both/src/main.rs", "fn main() {}\n");
	fixture.commit("feat: binaries", "");
	fixture.publish();

	// A binary gaining a library adds API; a crate losing its library breaks its callers.
	fixture.edit("tool/src/lib.rs", "pub fn f() {}\n");
	std::fs::remove_file(fixture.root.join("both/src/lib.rs")).unwrap();
	fixture.commit("feat: move the library", "");
	let plan = fixture.plan();
	expect(&plan, &[("both", "2.0.0", "major"), ("tool", "0.4.1", "patch")]);
	assert_eq!(krate(&plan, "tool")["api_checked"], false);
	assert_eq!(krate(&plan, "both")["breaks"][0]["source"], "library");
}

#[test]
fn baseline_builds_under_target_rustflags_and_chatty_macros() {
	let fixture = Fixture::new(
		"",
		&[
			("noisy", "0.1.0", "[lib]\nproc-macro = true\n"),
			(
				"alpha",
				"0.1.0",
				"[dependencies]\nnoisy = { path = \"../noisy\", version = \"0.1.0\" }\n",
			),
			(
				"beta",
				"0.1.0",
				"[dependencies]\nalpha = { path = \"../alpha\", version = \"0.1.0\" }\n",
			),
		],
	);
	fixture.check_api();
	// Target flags win over `build.rustflags`, and a proc macro prints among Cargo's messages.
	fixture.edit(
		".cargo/config.toml",
		"[target.'cfg(all())']\nrustflags = [\"-D\", \"warnings\"]\n",
	);
	fixture.edit(
		"noisy/src/lib.rs",
		"#[proc_macro]\npub fn noisy(_: proc_macro::TokenStream) -> proc_macro::TokenStream {\n    println!(\"not a Cargo message\");\n    proc_macro::TokenStream::new()\n}\n",
	);
	// The published alpha warns, which the denied lints would fail as beta's dependency.
	fixture.edit(
		"alpha/src/lib.rs",
		"noisy::noisy!();\npub fn f() {\n    let unused = 1;\n}\n",
	);
	fixture.edit("beta/src/lib.rs", "pub fn g() {\n    alpha::f()\n}\n");
	fixture.commit("feat: init", "");
	fixture.publish();
	fixture.edit("alpha/src/lib.rs", "noisy::noisy!();\npub fn f() {}\n");
	fixture.edit("beta/src/lib.rs", "pub fn g() {\n    alpha::f()\n}\npub fn h() {}\n");
	fixture.commit("fix: quiet", "");
	// Lints are capped through no other workspace wrapper, under an outer one that probes it.
	let probe = probe(&fixture);
	let plan = fixture
		.run_with(|command| {
			command
				.env_remove("RUSTC_WORKSPACE_WRAPPER")
				.env("RUSTC_WRAPPER", &probe);
		})
		.unwrap_or_else(|e| panic!("plan failed: {e}"));
	expect(
		&plan,
		&[
			("alpha", "0.1.1", "patch"),
			("beta", "0.1.1", "patch"),
			("noisy", "0.1.0", "none"),
		],
	);
	assert_eq!(krate(&plan, "beta")["api_checked"], true);
}

#[test]
fn baseline_keeps_the_configured_workspace_wrapper() {
	let cfg = "\n[lints.rust]\nunexpected_cfgs = { level = \"warn\", check-cfg = [\"cfg(fixture_wrapped)\"] }\n";
	let fixture = Fixture::new(
		"",
		&[
			("alpha", "0.1.0", cfg),
			(
				"beta",
				"0.1.0",
				"[dependencies]\nalpha = { path = \"../alpha\", version = \"0.1.0\" }\n",
			),
		],
	);
	fixture.check_api();
	// A configured workspace wrapper supplies a cfg the published alpha needs to compile, and an
	// outer wrapper probes whatever it wraps as a compiler first, as sccache does.
	let wrap = tool(
		&fixture,
		"tools/wrap",
		"#!/bin/sh\ncase \"$1\" in -*) exec rustc \"$@\" ;; esac\nexec \"$@\" --cfg fixture_wrapped\n",
		"@echo off\nset \"first=%~1\"\nif \"%first:~0,1%\" == \"-\" goto rustc\n%* --cfg fixture_wrapped\nexit /b %errorlevel%\n:rustc\nrustc %*\n",
	);
	let probe = probe(&fixture);
	fixture.edit(
		".cargo/config.toml",
		&format!("[build]\nrustc-workspace-wrapper = \"{wrap}\"\n"),
	);
	fixture.edit(
		"alpha/src/lib.rs",
		"#[cfg(not(any(doc, fixture_wrapped)))]\ncompile_error!(\"built without the workspace wrapper\");\npub fn f() {}\n",
	);
	fixture.edit("beta/src/lib.rs", "pub fn g() {\n    alpha::f()\n}\n");
	fixture.commit("feat: init", "");
	fixture.publish();
	fixture.edit(
		"alpha/src/lib.rs",
		"#[cfg(not(any(doc, fixture_wrapped)))]\ncompile_error!(\"built without the workspace wrapper\");\npub fn f() {}\npub fn g() {}\n",
	);
	fixture.edit("beta/src/lib.rs", "pub fn g() {\n    alpha::f()\n}\npub fn h() {}\n");
	fixture.commit("fix: more", "");
	let plan = fixture
		.run_with(|command| {
			// The configuration's wrapper, not one from the environment, as the test runner sets.
			command
				.env_remove("RUSTC_WORKSPACE_WRAPPER")
				.env("RUSTC_WRAPPER", &probe);
		})
		.unwrap_or_else(|e| panic!("plan failed: {e}"));
	expect(&plan, &[("alpha", "0.1.1", "patch"), ("beta", "0.1.1", "patch")]);
	assert_eq!(krate(&plan, "beta")["api_checked"], true);
}

/// Two independent crates, published.
fn pair() -> Fixture {
	let fixture = Fixture::new("", &[("alpha", "0.1.0", ""), ("beta", "0.1.0", "")]);
	fixture.publish();
	fixture
}

/// Merge `branch` into the current branch with a merge commit carrying `subject` and `body`.
fn merge(fixture: &Fixture, branch: &str, subject: &str, body: &str) {
	fixture.git(&["merge", "-q", "--no-ff", branch, "-m", subject, "-m", body]);
}

#[test]
fn breaking_topic_commit_behind_a_merge_counts() {
	let fixture = pair();
	fixture.git(&["checkout", "-q", "-b", "topic"]);
	fixture.edit("alpha/src/lib.rs", "pub fn renamed() {}\n");
	fixture.commit("refactor(alpha)!: rename f", "");
	fixture.git(&["checkout", "-q", "main"]);
	merge(&fixture, "topic", "Merge topic", "");
	let plan = fixture.plan();
	expect(&plan, &[("alpha", "0.2.0", "minor"), ("beta", "0.1.0", "none")]);
	let subjects: Vec<&str> = krate(&plan, "alpha")["commits"]
		.as_array()
		.unwrap()
		.iter()
		.map(|c| c["subject"].as_str().unwrap())
		.collect();
	assert_eq!(subjects, ["Merge topic", "refactor(alpha)!: rename f"]);
}

#[test]
fn breaking_merge_taking_files_unchanged_from_its_topic_counts() {
	let fixture = pair();
	fixture.git(&["checkout", "-q", "-b", "topic"]);
	fixture.edit("alpha/src/lib.rs", "pub fn renamed() {}\n");
	fixture.commit("fix(alpha): rename f", "");
	fixture.git(&["checkout", "-q", "main"]);
	// The merge's tree is the topic's, so a pathspec log would simplify it away.
	merge(&fixture, "topic", "Promote main", "BREAKING CHANGE: f is now renamed");
	let plan = fixture.plan();
	expect(&plan, &[("alpha", "0.2.0", "minor"), ("beta", "0.1.0", "none")]);
	assert_eq!(krate(&plan, "alpha")["commits"][0]["subject"], "Promote main");
	assert_eq!(krate(&plan, "alpha")["commits"][0]["breaking"], true);
}

#[test]
fn breaking_merge_counts_only_against_its_first_parent() {
	let fixture = pair();
	fixture.git(&["branch", "stable"]);
	fixture.edit("alpha/src/lib.rs", "pub fn renamed() {}\n");
	fixture.commit("fix(alpha): rename f", "");
	fixture.git(&["checkout", "-q", "stable"]);
	fixture.edit("beta/src/lib.rs", "pub fn f() { let _ = 1; }\n");
	fixture.commit("fix(beta): hotfix", "");
	// beta differs only from the merge's second parent, so the merge's marker is not beta's.
	merge(&fixture, "main", "Promote main", "BREAKING CHANGE: alpha renamed f");
	let plan = fixture.plan();
	expect(&plan, &[("alpha", "0.2.0", "minor"), ("beta", "0.1.1", "patch")]);
	let beta: Vec<&str> = krate(&plan, "beta")["commits"]
		.as_array()
		.unwrap()
		.iter()
		.map(|c| c["subject"].as_str().unwrap())
		.collect();
	assert_eq!(beta, ["fix(beta): hotfix"]);
}

#[test]
fn non_utf8_path_outside_the_workspace_is_ignored() {
	let fixture = pair();
	// Staged through Git's plumbing, since Windows has no file name that isn't Unicode.
	let blob = fixture.git(&["hash-object", "-w", "alpha/src/lib.rs"]);
	let mut index = fixture_command("git")
		.arg("-C")
		.arg(&fixture.root)
		.args(["update-index", "--index-info"])
		.stdin(std::process::Stdio::piped())
		.spawn()
		.unwrap();
	let entry = [b"100644 ", blob.trim().as_bytes(), b"\tassets/\xffname\n"].concat();
	std::io::Write::write_all(&mut index.stdin.take().unwrap(), &entry).unwrap();
	assert!(index.wait().unwrap().success());
	fixture.git(&["commit", "-q", "-m", "chore: add an asset"]);
	// Staged by name, since the asset has no file to keep `git add -A` from deleting it.
	fixture.edit("alpha/src/lib.rs", "pub fn f() { let _ = 1; }\n");
	fixture.git(&["add", "alpha/src/lib.rs"]);
	fixture.git(&["commit", "-q", "-m", "fix(alpha): edge"]);
	expect(
		&fixture.plan(),
		&[("alpha", "0.1.1", "patch"), ("beta", "0.1.0", "none")],
	);
}

#[test]
fn root_gitignore_edit_relists_the_crate() {
	let fixture = Fixture::new("", &[("alpha", "0.1.0", "")]);
	// Untracked and unignored, so it ships.
	fixture.edit("alpha/src/extra.rs", "pub fn extra() {}\n");
	fixture.publish();
	fixture.edit(".gitignore", "/target\nextra.rs\n");
	fixture.commit("feat!: stop shipping extra.rs", "");
	let plan = fixture.plan();
	expect(&plan, &[("alpha", "0.2.0", "minor")]);
	assert_eq!(krate(&plan, "alpha")["changed_files"], json!(["src/extra.rs"]));
}

#[test]
fn root_commit_counts_while_the_member_inherited_it_before_a_move() {
	let fixture = Fixture::new(
		"[workspace.package]\nrust-version = \"1.85\"\n",
		&[("alpha", "0.1.0", "rust-version.workspace = true\n")],
	);
	fixture.publish();
	let root = std::fs::read_to_string(fixture.root.join("Cargo.toml")).unwrap();
	fixture.edit("Cargo.toml", &root.replace("1.85", "1.90"));
	fixture.commit("chore(msrv)!: require Rust 1.90", "");
	relocate(&fixture, "alpha", "crates/alpha", "refactor: nest alpha");
	// Pinned after the move, so only the old manifest inherited the raise.
	let manifest = std::fs::read_to_string(fixture.root.join("crates/alpha/Cargo.toml")).unwrap();
	fixture.edit(
		"crates/alpha/Cargo.toml",
		&manifest.replace("rust-version.workspace = true", "rust-version = \"1.90\""),
	);
	fixture.commit("chore(alpha): pin its msrv", "");
	expect(&fixture.plan(), &[("alpha", "0.2.0", "minor")]);
}

#[test]
fn moved_root_crate_ignores_what_was_nested_in_it() {
	let fixture = Fixture::new(
		"\n[package]\nname = \"kio\"\nversion = \"0.1.0\"\nedition = \"2024\"\nlicense = \"MIT\"\ndescription = \"root\"\ninclude = [\"/src\"]\n",
		&[("macros", "0.1.0", "")],
	);
	fixture.publish();
	fixture.edit("macros/src/lib.rs", "pub fn renamed() {}\n");
	fixture.commit("feat(macros)!: rename f", "");
	let root = std::fs::read_to_string(fixture.root.join("Cargo.toml")).unwrap();
	let (workspace, package) = root.split_once("\n[package]").unwrap();
	fixture.edit("Cargo.toml", &workspace.replace("\"macros\"]", "\"macros\", \"kio\"]"));
	fixture.edit("kio/Cargo.toml", &format!("[package]{package}"));
	std::fs::create_dir_all(fixture.root.join("kio")).unwrap();
	fixture.git(&["mv", "src", "kio/src"]);
	fixture.lock();
	fixture.commit("refactor: move kio under kio/", "");
	let plan = fixture.plan();
	expect(&plan, &[("kio", "0.1.0", "none"), ("macros", "0.2.0", "minor")]);
	let kio: Vec<&str> = krate(&plan, "kio")["commits"]
		.as_array()
		.unwrap()
		.iter()
		.map(|c| c["subject"].as_str().unwrap())
		.collect();
	assert_eq!(kio, ["refactor: move kio under kio/"]);
}

#[test]
fn markdown_compiled_in_as_data_ships_as_code() {
	let fixture = Fixture::new("", &[("alpha", "0.1.0", "")]);
	fixture.edit(
		"alpha/src/lib.rs",
		"#![doc = include_str!(\"../README.md\")]\npub const TABLE: &str = include_str!(\"table.md\");\npub const ROOT: &[u8] = include_bytes!(concat!(env!(\"CARGO_MANIFEST_DIR\"), \"/data/list.md\"));\n",
	);
	fixture.edit("alpha/src/table.md", "| a |\n");
	fixture.edit("alpha/data/list.md", "- a\n");
	fixture.edit("alpha/docs/guide.md", "guide\n");
	fixture.commit("feat(alpha): tables", "");
	fixture.publish();
	// rustdoc's README and an unincluded guide stay documentation.
	fixture.edit("alpha/README.md", "new docs\n");
	fixture.edit("alpha/docs/guide.md", "new guide\n");
	fixture.commit("docs(alpha)!: rewrite the docs", "");
	expect(&fixture.plan(), &[("alpha", "0.1.0", "none")]);
	fixture.edit("alpha/src/table.md", "| b |\n");
	fixture.commit("fix(alpha): fix the table", "");
	let plan = fixture.plan();
	expect(&plan, &[("alpha", "0.1.1", "patch")]);
	assert_eq!(krate(&plan, "alpha")["changed_files"], json!(["src/table.md"]));
	fixture.edit("alpha/data/list.md", "- b\n");
	fixture.commit("feat(alpha)!: reshape the list", "");
	let plan = fixture.plan();
	expect(&plan, &[("alpha", "0.2.0", "minor")]);
	assert_eq!(
		krate(&plan, "alpha")["changed_files"],
		json!(["data/list.md", "src/table.md"])
	);
}

#[test]
fn readme_compiled_in_as_help_text_ships_as_code() {
	let fixture = Fixture::new("", &[("alpha", "0.1.0", "readme = \"README.md\"\n")]);
	fixture.edit(
		"alpha/src/lib.rs",
		"#[doc = concat!(\"# Guide\\n\", include_str!(\"guide.md\"))]\npub const HELP: &str = include_str!(\"../README.md\");\n",
	);
	fixture.edit("alpha/src/guide.md", "guide\n");
	fixture.commit("feat(alpha): help", "");
	fixture.publish();
	// Nested in a doc attribute's macro call, the guide is still documentation.
	fixture.edit("alpha/src/guide.md", "new guide\n");
	fixture.commit("docs(alpha): rewrite the guide", "");
	expect(&fixture.plan(), &[("alpha", "0.1.0", "none")]);
	fixture.edit("alpha/README.md", "new help\n");
	fixture.commit("fix(alpha): reword the help", "");
	let plan = fixture.plan();
	expect(&plan, &[("alpha", "0.1.1", "patch")]);
	assert_eq!(krate(&plan, "alpha")["changed_files"], json!(["README.md"]));
}

#[test]
fn splitting_a_package_out_before_a_move_counts_for_the_crate() {
	let fixture = Fixture::new("", &[("alpha", "0.1.0", "")]);
	fixture.edit("alpha/src/lib.rs", "pub fn f() {}\n");
	fixture.edit("alpha/tools/tool.rs", "pub fn tool() {}\n");
	fixture.commit("feat(alpha): tools", "");
	fixture.publish();
	// tools/ becomes its own package: its files leave alpha.
	fixture.edit(
		"alpha/tools/Cargo.toml",
		"[package]\nname = \"tools\"\nversion = \"0.1.0\"\nedition = \"2024\"\npublish = false\n[lib]\npath = \"tool.rs\"\n",
	);
	fixture.edit("alpha/tools/tool.rs", "pub fn renamed() {}\n");
	fixture.commit("refactor(alpha)!: split tools out", "");
	relocate(&fixture, "alpha", "crates/alpha", "refactor: nest alpha");
	let plan = fixture.plan();
	expect(&plan, &[("alpha", "0.2.0", "minor")]);
}

#[test]
fn a_crate_with_only_prereleases_published_needs_no_bootstrap() {
	let fixture = Fixture::new("", &[("alpha", "1.0.0-rc.1", "")]);
	fixture.publish();
	let manifest = std::fs::read_to_string(fixture.root.join("alpha/Cargo.toml")).unwrap();
	fixture.edit("alpha/Cargo.toml", &manifest.replace("1.0.0-rc.1", "1.0.0"));
	fixture.lock();
	fixture.commit("chore(alpha): release 1.0.0", "");
	let plan = fixture.plan();
	expect(&plan, &[("alpha", "1.0.0", "new")]);
	assert_eq!(breaking(&plan), Vec::<&str>::new());
	let output = fixture_command(env!("CARGO_BIN_EXE_rust2-release"))
		.args(["plan", "--index"])
		.arg(&fixture.index)
		.arg("--manifest-path")
		.arg(fixture.root.join("Cargo.toml"))
		.output()
		.unwrap();
	assert!(output.status.success());
	let summary = String::from_utf8(output.stdout).unwrap();
	assert!(!summary.contains("first publish"), "{summary}");
}

/// The `file:` URL of the absolute `path`, such as `file:///C:/dir` on Windows.
fn file_url(path: &Path) -> String {
	let path = path.to_str().unwrap().replace('\\', "/");
	format!("file:///{}", path.trim_start_matches('/'))
}

#[test]
fn candidate_plans_the_promotion_before_it_merges() {
	let fixture = pair();
	fixture.check_api();
	fixture.git(&["branch", "release"]);
	// A removal no commit calls breaking, which only the API check of the merged tree sees, and
	// a marked break the history scan finds on main.
	fixture.edit("alpha/src/lib.rs", "pub fn g() {}\n");
	fixture.commit("fix(alpha): drop f (#7)", "");
	fixture.edit("beta/src/lib.rs", "pub fn f() { let _ = 1; }\n");
	fixture.commit("refactor(beta)!: rework f", "");
	fixture.git(&["checkout", "-q", "release"]);
	// The release branch has a commit of its own, so the merge is no fast-forward.
	fixture.edit("notes.txt", "backport\n");
	fixture.commit("docs: release notes", "");
	let head = fixture.git(&["rev-parse", "HEAD"]);

	let plan = fixture.candidate("main").unwrap();
	expect(&plan, &[("alpha", "0.2.0", "minor"), ("beta", "0.2.0", "minor")]);
	assert_eq!(breaking(&plan), ["alpha", "beta"]);
	assert_eq!(lints(&plan, "alpha"), ["function_missing"]);
	// Each crate lists main's commits, never the trial merge, which no release could cite.
	let alpha = &krate(&plan, "alpha")["commits"];
	assert_eq!(alpha.as_array().unwrap().len(), 1, "{plan:#}");
	assert_eq!(alpha[0]["subject"], "fix(alpha): drop f (#7)");
	assert_eq!(alpha[0]["pr"], 7);
	assert_eq!(plan["units"][0]["slug"], "breaking-alpha");
	assert_eq!(plan["units"][0]["commits"], *alpha);
	assert_eq!(krate(&plan, "beta")["commits"][0]["breaking"], true);

	// Planning writes nothing: the branch, the tree, and the worktrees stay as they were.
	assert_eq!(fixture.git(&["rev-parse", "HEAD"]), head);
	assert_eq!(fixture.git(&["status", "--porcelain"]), "");
	assert_eq!(fixture.git(&["worktree", "list"]).lines().count(), 1);
	expect(
		&fixture.plan(),
		&[("alpha", "0.1.0", "none"), ("beta", "0.1.0", "none")],
	);
}

#[test]
fn candidate_refuses_a_conflicting_promotion() {
	let fixture = pair();
	fixture.git(&["branch", "release"]);
	fixture.edit("alpha/src/lib.rs", "pub fn main_side() {}\n");
	fixture.commit("feat(alpha): main side", "");
	fixture.git(&["checkout", "-q", "release"]);
	fixture.edit("alpha/src/lib.rs", "pub fn release_side() {}\n");
	fixture.commit("fix(alpha): release side", "");
	let err = fixture.candidate("main").unwrap_err();
	assert!(err.contains("conflicts") && err.contains("alpha/src/lib.rs"), "{err}");
	assert_eq!(fixture.git(&["worktree", "list"]).lines().count(), 1);
}

/// Each addition's items, or its message when it names none, as `source: item`.
fn additions(plan: &Value, name: &str) -> Vec<String> {
	let mut out = Vec::new();
	for found in krate(plan, name)["additions"].as_array().unwrap() {
		let source = found["source"].as_str().unwrap();
		let items = found["items"].as_array().unwrap();
		if items.is_empty() {
			out.push(format!("{source}: {}", found["message"].as_str().unwrap()));
		}
		for item in items {
			let item = item.as_str().unwrap();
			// Keep a lint's item to its kind and path, without its file and line.
			let item = item.split(" in ").next().unwrap();
			match found["id"].as_str() {
				Some(id) if source == "cargo-semver-checks" => out.push(format!("{source}: {id} {item}")),
				_ => out.push(format!("{source}: {item}")),
			}
		}
	}
	out.sort();
	out
}

const STABLE_API: &str = "use std::fmt;

pub struct S {
    pub a: u8,
}

impl S {
    pub fn get(&self) -> u8 {
        self.a
    }
}

#[non_exhaustive]
pub enum E {
    A,
}

#[non_exhaustive]
pub struct Open {
    pub a: u8,
}

pub trait Named {
    fn name(&self) -> String;
}

impl Named for S {
    fn name(&self) -> String {
        format!(\"{}\", self.a)
    }
}

pub fn f() -> u32 {
    1
}

pub fn show(s: &S) -> impl fmt::Debug {
    s.a
}
";

#[test]
fn additions_are_api_driven_and_take_a_minor_from_1() {
	let fixture = Fixture::new("", &[("stable", "1.2.0", "[features]\nfast = []\n")]);
	fixture.check_api();
	fixture.edit("stable/src/lib.rs", STABLE_API);
	fixture.commit("chore: api", "");
	fixture.publish();
	let api = |edit: &dyn Fn(&str) -> String, subject: &str| {
		fixture.edit("stable/src/lib.rs", &edit(STABLE_API));
		fixture.commit(subject, "");
		fixture.plan()
	};

	// An internal edit under a `feat:` subject is a fix: only the API decides.
	let plan = api(&|s| s.replace("self.a\n", "self.a + 0\n"), "feat(stable): faster get");
	expect(&plan, &[("stable", "1.2.1", "patch")]);
	assert_eq!(krate(&plan, "stable")["level"], "fix");
	assert_eq!(krate(&plan, "stable")["additions"], json!([]));

	// The minor lints cargo-semver-checks fires on rustdoc JSON, and what the surface diff adds:
	// a `const fn` and an inherent method.
	let plan = api(
		&|s| {
			s.replace("pub fn f()", "#[deprecated]\npub const fn f()").replace(
				"impl S {\n",
				"impl S {\n    pub fn set(&mut self, a: u8) {\n        self.a = a;\n    }\n\n",
			)
		},
		"fix(stable): deprecate f",
	);
	expect(&plan, &[("stable", "1.3.0", "minor")]);
	let stable = krate(&plan, "stable");
	assert_eq!(
		(stable["level"].as_str(), stable["breaking"].as_bool()),
		(Some("additive"), Some(false))
	);
	assert_eq!(
		additions(&plan, "stable"),
		[
			"cargo-semver-checks: function_marked_deprecated function stable::f",
			"rustdoc: function stable::S::set",
			"rustdoc: function stable::f",
		]
	);
	assert!(stable["reasons"].as_array().unwrap().contains(&json!("API added")));

	// What cargo-semver-checks' default lints miss: free functions, traits, aliases, modules,
	// macros, trait impls, and new variants and fields on non-exhaustive types.
	let plan = api(
		&|s| {
			format!(
				"{}\npub fn g() {{}}\npub trait Extra {{}}\npub type Alias = S;\npub mod sub {{}}\n#[macro_export]\nmacro_rules! m {{ () => {{}} }}\nimpl Clone for S {{\n    fn clone(&self) -> Self {{\n        S {{ a: self.a }}\n    }}\n}}\n",
				s.replace("    A,\n", "    A,\n    B,\n").replace(
					"pub struct Open {\n    pub a: u8,\n",
					"pub struct Open {\n    pub a: u8,\n    pub b: u8,\n"
				)
			)
		},
		"fix(stable): more",
	);
	expect(&plan, &[("stable", "1.3.0", "minor")]);
	let found = additions(&plan, "stable");
	for item in [
		"rustdoc: function stable::g",
		"rustdoc: trait stable::Extra",
		"rustdoc: type_alias stable::Alias",
		"rustdoc: module stable::sub",
		"rustdoc: macro stable::m",
		"rustdoc: impl Clone for stable::S",
		"rustdoc: variant stable::E::B",
		"rustdoc: struct_field stable::Open.b",
	] {
		assert!(found.contains(&item.to_string()), "{item} not in {found:#?}");
	}
	assert_eq!(krate(&plan, "stable")["breaks"], json!([]));

	// A public feature is API too; a private one is not.
	fixture.edit("stable/src/lib.rs", STABLE_API);
	let manifest = std::fs::read_to_string(fixture.root.join("stable/Cargo.toml")).unwrap();
	fixture.edit(
		"stable/Cargo.toml",
		&manifest.replace("fast = []\n", "fast = []\n_scratch = []\n"),
	);
	fixture.commit("chore(stable): scratch feature", "");
	let plan = fixture.plan();
	expect(&plan, &[("stable", "1.2.1", "patch")]);
	assert_eq!(krate(&plan, "stable")["additions"], json!([]));
	fixture.edit(
		"stable/Cargo.toml",
		&manifest.replace("fast = []\n", "fast = []\nslow = []\n"),
	);
	fixture.commit("chore(stable): slow feature", "");
	let plan = fixture.plan();
	expect(&plan, &[("stable", "1.3.0", "minor")]);
	assert_eq!(additions(&plan, "stable"), ["feature: feature `slow` added"]);
}

#[test]
fn binary_features_are_api_too() {
	let bin = "[features]\nfast = []\n[lib]\npath = \"src/lib.rs\"\ncrate-type = [\"staticlib\"]\n";
	let fixture = Fixture::new("", &[("tool", "1.0.0", bin)]);
	fixture.publish();
	let manifest = std::fs::read_to_string(fixture.root.join("tool/Cargo.toml")).unwrap();
	fixture.edit(
		"tool/Cargo.toml",
		&manifest.replace("fast = []\n", "fast = []\nslow = []\n"),
	);
	fixture.commit("chore(tool): slow", "");
	let plan = fixture.plan();
	expect(&plan, &[("tool", "1.1.0", "minor")]);
	assert_eq!(additions(&plan, "tool"), ["feature: feature `slow` added"]);
	fixture.edit("tool/Cargo.toml", &manifest.replace("fast = []\n", ""));
	fixture.commit("chore(tool): no fast", "");
	let plan = fixture.plan();
	expect(&plan, &[("tool", "2.0.0", "major")]);
	assert_eq!(krate(&plan, "tool")["breaks"][0]["message"], "feature `fast` removed");
}

/// Plan with `args` after `plan`.
fn plan_with(fixture: &Fixture, args: &[&str]) -> Result<Value, String> {
	fixture.run_with(|command| {
		command.arg("plan").args(args);
	})
}

#[test]
fn policy_and_max_enforce_ceilings() {
	let fixture = Fixture::new(
		"[workspace.metadata.release]\ngroups = { pair = [\"left\", \"right\"] }\npolicy = { default = \"breaking\", pair = \"fix\", solo = \"additive\" }\n",
		&[("left", "1.0.0", ""), ("right", "1.0.0", ""), ("solo", "0.4.0", "")],
	);
	fixture.check_api();
	fixture.publish();
	// A fix everywhere passes every ceiling.
	for name in ["left", "solo"] {
		fixture.edit(&format!("{name}/src/lib.rs"), "pub fn f() {\n    let _ = 1;\n}\n");
	}
	fixture.commit("fix: internals", "");
	plan_with(&fixture, &["--max", "fix"]).unwrap();

	// An addition to the fix-only pair fails by default, naming the crate and what it added.
	fixture.edit("left/src/lib.rs", "pub fn f() {}\npub fn g() {}\n");
	fixture.commit("fix(left): g", "");
	let err = fixture.run().unwrap_err();
	assert!(
		err.contains(
			"left 1.0.0 -> 1.1.0 is additive, above its fix ceiling: additions: function added or changed (function left::g)"
		),
		"{err}"
	);
	// Its group sibling moves its minor compatibly, so it exceeds the fix ceiling too.
	assert!(
		err.contains("right 1.0.0 -> 1.1.0 is additive, above its fix ceiling"),
		"{err}"
	);
	assert!(!err.contains("solo"), "{err}");
	// Opting out leaves --max in force.
	plan_with(&fixture, &["--no-check"]).unwrap();
	let err = plan_with(&fixture, &["--no-check", "--max", "fix"]).unwrap_err();
	assert!(
		err.contains("left 1.0.0 -> 1.1.0 is additive, above its fix ceiling"),
		"{err}"
	);
	assert!(
		plan_with(&fixture, &["--max", "minor"])
			.unwrap_err()
			.contains("minor is not fix, additive, or breaking")
	);

	// An addition to solo passes its additive ceiling, and a break fails it with what broke.
	fixture.edit("left/src/lib.rs", "pub fn f() {}\n");
	fixture.edit("solo/src/lib.rs", "pub fn g() {}\n");
	fixture.commit("fix(solo): rename f", "");
	let err = fixture.run().unwrap_err();
	assert!(
		err.contains(
			"solo 0.4.0 -> 0.5.0 is breaking, above its additive ceiling: breaks: pub fn removed or renamed (function solo::f"
		),
		"{err}"
	);
	// A breaking commit with no API break names its reasons.
	fixture.edit("solo/src/lib.rs", "pub fn f() {\n    panic!();\n}\n");
	fixture.commit("fix(solo)!: f panics now", "");
	let err = plan_with(&fixture, &["--max", "fix"]).unwrap_err();
	assert!(err.contains("above its fix ceiling: reasons: breaking commit"), "{err}");

	// A promotion uses the target branch's policy even if the candidate loosens it.
	fixture.edit("solo/src/lib.rs", "pub fn f() {\n    let _ = 2;\n}\n");
	let root = std::fs::read_to_string(fixture.root.join("Cargo.toml")).unwrap();
	fixture.edit(
		"Cargo.toml",
		&root.replace("solo = \"additive\"", "solo = \"breaking\""),
	);
	fixture.commit("fix(solo): f", "");
	fixture.run().unwrap();
	fixture.git(&["checkout", "-q", "-b", "release", "HEAD~1"]);
	let err = plan_with(&fixture, &["--candidate", "main"]).unwrap_err();
	assert!(
		err.contains("solo 0.4.0 -> 0.5.0 is breaking, above its additive ceiling"),
		"{err}"
	);
	let err = plan_with(&fixture, &["--max", "fix", "--candidate", "main"]).unwrap_err();
	assert!(
		err.contains("solo 0.4.0 -> 0.5.0 is breaking, above its fix ceiling"),
		"{err}"
	);
	plan_with(&fixture, &["--no-check", "--max", "breaking", "--candidate", "main"]).unwrap();
}

#[test]
fn first_release_is_additive_and_fails_a_fix_ceiling() {
	let fixture = Fixture::new(
		"[workspace.metadata.release]\npolicy = { fresh = \"fix\" }\n",
		&[("fresh", "0.1.0", "")],
	);
	let err = plan_with(&fixture, &["--max", "additive"]).unwrap_err();
	assert!(
		err.contains("fresh - -> 0.1.0 is additive, above its fix ceiling: first release"),
		"{err}"
	);

	let plan = plan_with(&fixture, &["--no-check"]).unwrap();
	assert_eq!(krate(&plan, "fresh")["level"], "additive");
	let mut command = fixture_command(env!("CARGO_BIN_EXE_rust2-release"));
	fixture.api(&mut command);
	command
		.current_dir(&fixture.root)
		.args(["plan", "--index"])
		.arg(&fixture.index);
	let output = command.output().unwrap();
	assert!(!output.status.success());
	assert!(String::from_utf8(output.stdout).unwrap().contains("fresh"));
	assert_eq!(String::from_utf8(output.stderr).unwrap(), err);

	let output = command.arg("--json").output().unwrap();
	assert!(!output.status.success());
	assert_eq!(serde_json::from_slice::<Value>(&output.stdout).unwrap(), plan);
}

#[test]
fn no_policy_leaves_only_an_explicit_max() {
	let fixture = Fixture::new("", &[("fresh", "0.1.0", "")]);
	assert_eq!(krate(&fixture.plan(), "fresh")["level"], "additive");
	let err = plan_with(&fixture, &["--max", "fix"]).unwrap_err();
	assert!(err.contains("above its fix ceiling"), "{err}");
	let err = plan_with(&fixture, &["--check"]).unwrap_err();
	assert!(err.contains("unknown argument --check"), "{err}");
}

#[test]
fn refuses_bad_policies() {
	let refused = |policy: &str| {
		Fixture::new(
			&format!("[workspace.metadata.release]\ngroups = {{ g = [\"alpha\"] }}\npolicy = {policy}\n"),
			&[("alpha", "0.1.0", ""), ("beta", "0.1.0", "")],
		)
		.run()
		.unwrap_err()
	};
	assert!(
		refused("{ nope = \"fix\" }").contains("policy names nope, which is neither a group nor a workspace member")
	);
	assert!(
		refused("{ beta = \"minor\" }")
			.contains("unknown variant `minor`, expected one of `fix`, `additive`, `breaking`")
	);
	assert!(
		refused("{ g = \"fix\", alpha = \"additive\" }").contains("policy gives alpha additive but its group g fix")
	);
}

const QUIET_API: &str = "pub struct S(pub u8, u8);

pub trait Handler {}

mod private {
    pub trait Sealed {}
}

#[doc(hidden)]
pub mod __private {
    pub fn helper() {}
}

#[deprecated(note = \"use g\")]
pub fn f() {}

pub mod tools {
    pub fn t() {}
}

pub enum Mode {
    On,
}

pub struct Checker<T>(pub T);

impl<T: Send + Sync> Checker<T> {
    pub fn threads(&self) {}
}

impl<T> Checker<Option<T>> {
    pub fn byte(&self) {}
}

pub mod conn {
    pub struct Handle(pub u32, u8);
}
";

#[test]
fn internal_changes_add_no_api_and_globs_do() {
	let fixture = Fixture::new("", &[("quiet", "1.4.0", "")]);
	fixture.check_api();
	fixture.edit("quiet/src/lib.rs", QUIET_API);
	fixture.commit("chore: api", "");
	fixture.publish();

	// Hidden helpers, codegen attributes, a deprecation's wording, private fields (in the root
	// and in a module), and impls of
	// or for what callers cannot name are no API.
	let internal = QUIET_API
		.replace("pub fn helper() {}", "pub fn helper(_: u8) {}")
		.replace(
			"pub struct S(pub u8, u8);",
			"pub struct S(pub u8, u16, u8);\n\nimpl private::Sealed for S {}\n\nstruct Retry;\n\nimpl Handler for Retry {}",
		)
		.replace(
			"pub struct Handle(pub u32, u8);",
			"pub struct Handle(pub u32, u8, u16);",
		)
		.replace("use g", "use g instead")
		.replace("pub fn f() {}", "#[inline]\npub fn f() {}");
	fixture.edit("quiet/src/lib.rs", &internal);
	fixture.commit("feat(quiet): internals", "");
	let plan = fixture.plan();
	assert_eq!(krate(&plan, "quiet")["additions"], json!([]));
	expect(&plan, &[("quiet", "1.4.1", "patch")]);

	// A glob re-export of a module already public elsewhere, and of an enum, adds paths; dropping
	// an inherent impl's bound or generalizing its self type (with the same generics) widens its methods.
	fixture.edit(
		"quiet/src/lib.rs",
		&format!(
			"{}\npub use tools::*;\npub use Mode::*;\n",
			internal
				.replace("T: Send + Sync", "T: Send")
				.replace("impl<T> Checker<Option<T>>", "impl<T> Checker<T>")
		),
	);
	fixture.commit("chore(quiet): globs", "");
	let plan = fixture.plan();
	expect(&plan, &[("quiet", "1.5.0", "minor")]);
	let found = additions(&plan, "quiet");
	for item in [
		"rustdoc: function quiet::t",
		"rustdoc: variant quiet::On",
		"rustdoc: function quiet::Checker::threads",
		"rustdoc: function quiet::Checker::byte",
	] {
		assert!(found.contains(&item.to_string()), "{item} not in {found:#?}");
	}
}

// The fixture pins are synthetic. Keep the test toolchain ahead of rustup so it never
// tries to install those pins when the releaser clears RUSTUP_TOOLCHAIN.
fn fixture_path() -> impl Iterator<Item = PathBuf> {
	let bin = Path::new(env!("CARGO")).parent().unwrap().to_owned();
	let path: Vec<_> = std::env::split_paths(&std::env::var_os("PATH").unwrap()).collect();
	std::iter::once(bin).chain(path)
}

#[test]
fn nightly_bump_skips_api_checks_of_breaking_crates() {
	// `drv` stands in for a `rustc_private` crate: its published archive builds only on the
	// toolchain it was released with, as rustc's internal APIs change with each nightly.
	let fixture = Fixture::new(
		"[workspace.metadata.release]\ngroups = { drivers = [\"drv\", \"ts\"] }\n",
		&[
			("drv", "0.1.0", ""),
			(
				"ts",
				"0.1.0",
				"\n[dependencies]\ndrv = { path = \"../drv\", version = \"0.1.0\" }\n",
			),
			("solo", "0.1.0", ""),
		],
	);
	fixture.edit("rust-toolchain.toml", "[toolchain]\nchannel = \"nightly-2026-01-01\"\n");
	fixture.edit(
		"drv/src/lib.rs",
		"compile_error!(\"builds only on nightly-2026-01-01\");\n",
	);
	fixture.commit("chore: pin the nightly", "");
	fixture.publish();
	fixture.check_api();
	let run = || {
		fixture.run_with(|cmd| {
			// The recipe's absolute clippy-driver proxy bypasses PATH. Keep rustup empty
			// and offline so an installed fixture pin can't hide a proxy lookup.
			cmd.env("PATH", std::env::join_paths(fixture_path()).unwrap())
				.env_remove("RUSTC_WORKSPACE_WRAPPER")
				.env("RUSTUP_HOME", fixture.index.parent().unwrap().join("rustup"))
				.env("RUSTUP_AUTO_INSTALL", "0");
		})
	};

	// On the same toolchain, a breaking change is still checked, so the baseline must build.
	fixture.edit("drv/src/lib.rs", "pub fn f() {}\n");
	fixture.commit("feat(drv)!: port to the new rustc API", "");
	let error = run().unwrap_err();
	assert!(error.contains("builds only on nightly-2026-01-01"), "{error}");

	// A stable toolchain keeps building what an older one did, so moving to one skips nothing.
	fixture.edit("rust-toolchain.toml", "[toolchain]\nchannel = \"1.98.1\"\n");
	fixture.commit("chore: try stable", "");
	let error = run().unwrap_err();
	assert!(error.contains("builds only on nightly-2026-01-01"), "{error}");

	// The nightly bump moves the toolchain, so the breaking group skips the baseline build.
	fixture.edit(
		"rust-toolchain.toml",
		"# Bumped.\n[toolchain]\nchannel = \"nightly-2026-02-01\"\n",
	);
	fixture.commit("feat!: bump the nightly", "");
	fixture.edit("solo/src/lib.rs", "pub fn f() { let _ = 1; }\n");
	fixture.commit("fix(solo): a patch on the new nightly", "");
	let plan = run().unwrap();
	expect(
		&plan,
		&[
			("drv", "0.2.0", "minor"),
			("solo", "0.1.1", "patch"),
			("ts", "0.2.0", "minor"),
		],
	);
	for name in ["drv", "ts"] {
		let krate = krate(&plan, name);
		assert_eq!(krate["api_checked"], false, "{name}");
		assert!(
			krate["reasons"]
				.as_array()
				.unwrap()
				.contains(&json!("API checks skipped: nightly changed since release")),
			"{name}: {}",
			krate["reasons"]
		);
	}
	// A crate the toolchain move leaves below `breaking` is still checked.
	assert_eq!(krate(&plan, "solo")["api_checked"], true);
}

#[cfg(unix)]
#[test]
fn cargo_follows_the_workspace_channel() {
	let stable = Fixture::new("", &[("alpha", "0.1.0", "")]);
	let nightly = Fixture::new("", &[("driver", "0.1.0", "")]);
	stable.edit("rust-toolchain.toml", "[toolchain]\nchannel = \"stable\"\n");
	nightly.edit("rust-toolchain.toml", "[toolchain]\nchannel = \"nightly\"\n");

	// Stand in for cargo run's absolute Cargo and the rustup proxy without downloading toolchains.
	let caller = stable.root.join(tool(
		&stable,
		"bin/stable-cargo",
		r#"#!/bin/sh
set -eu
test "$PWD" = "$STABLE_ROOT"
test "$RUSTUP_TOOLCHAIN" = stable-x86_64-unknown-linux-gnu
exec "$REAL_CARGO" "$@"
"#,
		"",
	));
	tool(
		&stable,
		"bin/cargo",
		r#"#!/bin/sh
set -eu
test "$PWD" = "$NIGHTLY_ROOT"
test -z "${CARGO+x}${RUSTUP_TOOLCHAIN+x}"
exec "$REAL_CARGO" "$@"
"#,
		"",
	);
	let path = std::env::join_paths(std::iter::once(stable.root.join("bin")).chain(fixture_path())).unwrap();
	for (workspace, active) in [
		(&stable, Some("stable-x86_64-unknown-linux-gnu")),
		(&nightly, Some("stable")),
		(&nightly, Some("nightly-local")),
		(&nightly, None),
	] {
		workspace
			.run_with(|cmd| {
				cmd.current_dir(&stable.root)
					.env("PATH", &path)
					.env("STABLE_ROOT", stable.root.canonicalize().unwrap())
					.env("NIGHTLY_ROOT", nightly.root.canonicalize().unwrap())
					.env("REAL_CARGO", env!("CARGO"))
					.env("CARGO", &caller);
				if let Some(active) = active {
					cmd.env("RUSTUP_TOOLCHAIN", active);
				} else {
					cmd.env_remove("RUSTUP_TOOLCHAIN");
				}
			})
			.unwrap();
	}
}

#[cfg(unix)]
#[test]
fn compiler_probe_follows_cargos_override_across_channels() {
	let fixture = Fixture::new("", &[("alpha", "0.1.0", "")]);
	fixture.check_api();
	fixture.publish();
	fixture.edit("alpha/src/lib.rs", "pub fn g() {}\n");
	fixture.edit("rust-toolchain.toml", "[toolchain]\nchannel = \"nightly\"\n");
	fixture.commit("fix: change API", "");
	// Cargo uses the explicit compiler. A bare rustc probe would cache under the wrong identity.
	tool(&fixture, "bin/rustc", "#!/bin/sh\nexit 1\n", "");
	let rustc = fixture_path()
		.map(|dir| dir.join("rustc"))
		.find(|path| path.is_file())
		.unwrap();
	let path = std::env::join_paths(std::iter::once(fixture.root.join("bin")).chain(fixture_path())).unwrap();
	let plan = fixture
		.run_with(|cmd| {
			cmd.env("PATH", path)
				.env("RUSTUP_TOOLCHAIN", "stable")
				.env("RUSTC", rustc);
		})
		.unwrap();
	assert_eq!(krate(&plan, "alpha")["api_checked"], true);
}
