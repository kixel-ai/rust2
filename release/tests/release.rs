//! `rust2-release bump` and `publish` end to end, on scratch git workspaces with a bare `origin`,
//! publishing through real `cargo publish` to a mock registry that also fakes GitHub Actions OIDC,
//! crates.io Trusted Publishing, and GitHub Releases.

mod seed;

use std::cell::Cell;
use std::collections::{BTreeMap, BTreeSet};
use std::io::{BufRead, BufReader, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::{Arc, Mutex};

use serde_json::{Value, json};
use sha2::{Digest, Sha256};

struct Fixture {
	_dir: tempfile::TempDir,
	root: PathBuf,
	index: PathBuf,
	dl: PathBuf,
	home: PathBuf,
	/// Events in order: the mock registry's uploads and releases, and the origin's accepted tags.
	log: PathBuf,
	/// Crate names whose tags the origin rejects, one per line.
	reject: PathBuf,
	origin: PathBuf,
	/// Whether `rust2-release` runs its real API checks or the `test-stub` build's stand-in.
	api: Cell<Api>,
	/// The directory of the workspace `rust2-release` and `publish_by_hand` act on, relative to
	/// the repository's root: empty for the root's.
	workspace: std::cell::RefCell<String>,
}

/// How `rust2-release` checks each changed library's API in a test.
#[derive(Clone, Copy)]
enum Api {
	/// The stand-in skipping rustdoc and `cargo-semver-checks`, for tests of everything else.
	Stub,
	/// rustdoc and `cargo-semver-checks`, for the tests of the API checks themselves.
	Checked,
}

/// A library `alpha`, a library `beta` on it through `[workspace.dependencies]`, a binary `gamma`
/// pinning it, and an unpublished `internal` with a dev requirement on it and a git dependency on
/// another package named `alpha`.
const ROOT: &str =
	"\n[workspace.dependencies]\n# Shared requirement.\nalpha = { path = \"alpha\", version = \"0.1.0\" } # trailing\n";
const BETA: &str = "\n[dependencies]\nalpha.workspace = true\n";
const GAMMA: &str = "\n# The pin stays a pin.\n[dependencies]\nalpha = { path = \"../alpha\", version = \"=0.1.0\" }\n\n[lib]\ncrate-type = [\"staticlib\", \"rlib\"]\n";

impl Fixture {
	/// A workspace of `crates`, each `(name, version line, manifest tail)`, under a root manifest
	/// with `root` appended, committed and pushed to `origin`.
	fn new(root: &str, crates: &[(&str, &str, &str)]) -> Self {
		// A root naming `{base}` commits this fixture's own path, which no copy may share.
		if root.contains("{base}") {
			return Fixture::build(root, crates);
		}
		let dir = seed::copy(&format!("new {root:?} {crates:?}"), || {
			Fixture::build(root, crates)._dir
		});
		let fixture = Fixture::at(dir);
		// Point the copy's checkout and origin at its own directory. Git escapes the path itself.
		fixture.git(&["remote", "set-url", "origin", fixture.origin.to_str().unwrap()]);
		fixture.hook();
		fixture
	}

	/// The fixture laid out in `dir`, with its index's download template pointing there.
	fn at(dir: tempfile::TempDir) -> Self {
		let base = dir.path();
		let fixture = Fixture {
			root: base.join("repo"),
			index: base.join("index"),
			dl: base.join("dl"),
			home: base.join("cargo-home"),
			log: base.join("log"),
			reject: base.join("reject"),
			origin: base.join("origin.git"),
			api: Cell::new(Api::Stub),
			workspace: Default::default(),
			_dir: dir,
		};
		write(
			&fixture.index.join("config.json"),
			&json!({"dl": format!("{}/{{crate}}-{{version}}.crate", file_url(&fixture.dl))}).to_string(),
		);
		fixture
	}

	fn build(root: &str, crates: &[(&str, &str, &str)]) -> Self {
		let fixture = Fixture::at(tempfile::tempdir().unwrap());
		let base = fixture.root.parent().unwrap();
		let repo = &fixture.root;
		std::fs::create_dir_all(&fixture.dl).unwrap();
		write(&fixture.log, "");
		write(&fixture.reject, "");

		// Another package named `alpha` at the member's version, from git, so `Cargo.lock` holds
		// an external entry sharing a bumped member's name and version, as moq's does, for the
		// crates naming `{ext}`. No test writes to it, so every fixture shares one.
		let ext = crates.iter().any(|(.., tail)| tail.contains("{ext}")).then(|| {
			seed::path("ext", || {
				let ext = tempfile::tempdir().unwrap();
				write(
					&ext.path().join("Cargo.toml"),
					"[package]\nname = \"alpha\"\nversion = \"0.1.0\"\nedition = \"2024\"\n",
				);
				write(&ext.path().join("src/lib.rs"), "pub fn old() {}\n");
				git_in(ext.path(), &["init", "-q", "-b", "main"]);
				git_in(ext.path(), &["add", "-A"]);
				git_in(ext.path(), &["commit", "-q", "-m", "ext"]);
				ext
			})
		});

		let members: Vec<String> = crates.iter().map(|(name, ..)| format!("\"{name}\"")).collect();
		write(
			&repo.join("Cargo.toml"),
			&format!(
				"[workspace]\nmembers = [{}]\nresolver = \"3\"\n{}",
				members.join(", "),
				root.replace("{base}", &slashed(base))
			),
		);
		for (name, version, tail) in crates {
			let tail = match &ext {
				Some(ext) => tail.replace("{ext}", &file_url(ext)),
				None => tail.to_string(),
			};
			write(
				&repo.join(name).join("Cargo.toml"),
				&format!(
					"[package]\nname = \"{name}\"\n{version}\nedition = \"2024\"\nlicense = \"MIT\"\ndescription = \"fixture\"\n{tail}"
				),
			);
			write(&repo.join(name).join("src/lib.rs"), "pub fn f() {}\n");
		}
		write(&repo.join(".gitignore"), "/target\n");
		write(&repo.join("docs.txt"), "docs\n");

		git_in(base, &["init", "-q", "--bare", fixture.origin.to_str().unwrap()]);
		fixture.hook();
		fixture.git(&["init", "-q", "-b", "main"]);
		fixture.git(&["remote", "add", "origin", fixture.origin.to_str().unwrap()]);
		let status = fixture
			.cargo()
			.args(["generate-lockfile", "--quiet", "--manifest-path"])
			.arg(repo.join("Cargo.toml"))
			.status()
			.unwrap();
		assert!(status.success());
		fixture.commit("chore: init");
		fixture
	}

	/// The origin's hook, which accepts a release tag only once the index lists its version, and
	/// logs it.
	fn hook(&self) {
		let hook = self.origin.join("hooks/pre-receive");
		write(
			&hook,
			&format!(
				r#"#!/usr/bin/env bash
while read -r old new ref; do
	case "$ref" in refs/tags/*) ;; *) continue ;; esac
	tag=${{ref#refs/tags/}}; name=${{tag%-v*}}; vers=${{tag##*-v}}
	if grep -qx "$name" {reject}; then echo "rejecting $tag" >&2; exit 1; fi
	grep -qF "\"vers\":\"$vers\"" "{index}/${{name:0:2}}/${{name:2:2}}/$name" 2>/dev/null \
		|| {{ echo "$tag before $vers is on the index" >&2; exit 1; }}
	echo "tag $tag" >> {log}
done
"#,
				reject = slashed(&self.reject),
				index = slashed(&self.index),
				log = slashed(&self.log),
			),
		);
		#[cfg(unix)]
		{
			use std::os::unix::fs::PermissionsExt;
			std::fs::set_permissions(&hook, std::fs::Permissions::from_mode(0o755)).unwrap();
		}
	}

	/// The `alpha`, `beta`, `gamma`, `internal` workspace.
	fn chain() -> Self {
		Fixture::chain_with(ROOT)
	}

	fn chain_with(root: &str) -> Self {
		Fixture::new(
			root,
			&[
				("alpha", "version = \"0.1.0\"", ""),
				("beta", "version = \"0.1.0\"", BETA),
				("gamma", "version = \"0.1.0\"", GAMMA),
				(
					"internal",
					"version = \"0.1.0\"",
					"publish = false\n\n[dependencies]\nold-alpha = { package = \"alpha\", git = \"{ext}\" }\n\n[dev-dependencies]\nalpha = { path = \"../alpha\", version = \"0.1\" }\n",
				),
			],
		)
	}

	fn cargo(&self) -> Command {
		let mut cargo = Command::new(env!("CARGO"));
		isolate(&mut cargo, &self.home);
		cargo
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
		git_in(&self.root, args)
	}

	/// The workspace's directory that `rust2-release` acts on.
	fn workspace_dir(&self) -> PathBuf {
		self.root.join(&*self.workspace.borrow())
	}

	fn edit(&self, path: &str, text: &str) {
		write(&self.root.join(path), text);
	}

	fn read(&self, path: &str) -> String {
		std::fs::read_to_string(self.root.join(path)).unwrap()
	}

	fn commit(&self, subject: &str) -> String {
		self.git(&["add", "-A"]);
		self.git(&["commit", "-q", "--allow-empty", "-m", subject]);
		self.git(&["push", "-q", "origin", "main"]);
		self.git(&["rev-parse", "HEAD"]).trim().to_string()
	}

	/// Publish each publishable crate not yet in the index by hand, as crates.io would, and tag it.
	fn publish_by_hand(&self) {
		let workspace = self.workspace_dir();
		let pending: Vec<(String, String)> = members(&workspace)
			.into_iter()
			.filter(|(name, version, publish)| *publish && !self.listed(name).contains(version))
			.map(|(name, version, _)| (name, version))
			.collect();
		if !pending.is_empty() {
			let packed = self.root.parent().unwrap().join("packed");
			let mut cargo = self.cargo();
			cargo
				.current_dir(&workspace)
				.args(["package", "--no-verify", "--offline", "--quiet", "--target-dir"])
				.arg(&packed)
				.arg("--manifest-path")
				.arg(workspace.join("Cargo.toml"));
			for (name, _) in &pending {
				cargo.args(["-p", name]);
			}
			assert!(cargo.status().unwrap().success());
			for (name, version) in &pending {
				let bytes = std::fs::read(packed.join(format!("package/{name}-{version}.crate"))).unwrap();
				add_to_index(
					&self.index,
					&self.dl,
					json!({"name": name, "vers": version, "deps": [], "features": self.features(name)}),
					&bytes,
				);
				self.git(&["tag", &format!("{name}-v{version}")]);
			}
		}
		self.git(&["push", "-q", "origin", "--tags"]);
		write(&self.log, "");
	}

	/// The `[features]` table of `name`'s manifest, as the index records it.
	fn features(&self, name: &str) -> Value {
		let manifest: toml::Table = std::fs::read_to_string(self.workspace_dir().join(name).join("Cargo.toml"))
			.unwrap()
			.parse()
			.unwrap();
		manifest
			.get("features")
			.map_or_else(|| json!({}), |features| serde_json::to_value(features).unwrap())
	}

	/// The versions the index lists for `name`.
	fn listed(&self, name: &str) -> BTreeSet<String> {
		std::fs::read_to_string(self.index.join(index_path(name)))
			.unwrap_or_default()
			.lines()
			.map(|l| {
				serde_json::from_str::<Value>(l).unwrap()["vers"]
					.as_str()
					.unwrap()
					.to_string()
			})
			.collect()
	}

	/// Run `rust2-release` with `args` against `index`, offline but for that index.
	fn run(&self, args: &[&str], index: &str, env: &[(&str, &str)]) -> Result<String, String> {
		let (stdout, stderr) = self.output(args, index, env);
		stdout.map_err(|()| stderr)
	}

	/// `rust2-release`'s stdout if it succeeds, and its stderr.
	fn output(&self, args: &[&str], index: &str, env: &[(&str, &str)]) -> (Result<String, ()>, String) {
		let mut command = Command::new(env!("CARGO_BIN_EXE_rust2-release"));
		isolate(&mut command, &self.home);
		self.api(&mut command);
		let output = command
			.args(args)
			.args(["--index", index, "--manifest-path"])
			.arg(self.workspace_dir().join("Cargo.toml"))
			.envs(env.iter().copied())
			.output()
			.unwrap();
		let stdout = String::from_utf8(output.stdout).unwrap();
		let stderr = String::from_utf8(output.stderr).unwrap();
		(if output.status.success() { Ok(stdout) } else { Err(()) }, stderr)
	}

	fn bump(&self) -> Result<Value, String> {
		self.bump_args(&[])
	}

	fn bump_args(&self, extra: &[&str]) -> Result<Value, String> {
		let index = self.index.to_str().unwrap().to_string();
		let args = [["bump", "--json"].as_slice(), extra].concat();
		self.run(&args, &index, &[("CARGO_NET_OFFLINE", "true")])
			.map(|out| serde_json::from_str(&out).unwrap())
	}

	fn plan(&self) -> Value {
		let index = self.index.to_str().unwrap().to_string();
		serde_json::from_str(&self.run(&["plan", "--json"], &index, &[]).unwrap()).unwrap()
	}

	fn events(&self) -> Vec<String> {
		std::fs::read_to_string(&self.log)
			.unwrap()
			.lines()
			.map(str::to_string)
			.collect()
	}

	fn remote_tags(&self) -> BTreeMap<String, String> {
		self.git(&["ls-remote", "--tags", "origin"])
			.lines()
			.map(|l| {
				let (sha, name) = l.split_once('\t').unwrap();
				(name.trim_start_matches("refs/tags/").to_string(), sha.to_string())
			})
			.collect()
	}

	/// The changed, added, and deleted paths since `HEAD`, untracked files included.
	fn status(&self) -> String {
		self.git(&["status", "--porcelain", "--untracked-files=all"])
	}
}

/// Keep the user's configuration, credentials, and caches, and the harness's clippy wrapper,
/// away from the scratch repositories.
fn isolate(command: &mut Command, home: &Path) {
	// Nix's Cargo wrapper exports a curl override that nextest passes through.
	// Unlike SIP-protected system tools, Nix git, cargo, rustc and cargo-semver-checks
	// all pay for dyld's extra library searches when they inherit it.
	#[cfg(target_os = "macos")]
	command.env_remove("DYLD_LIBRARY_PATH");
	command
		.env("CARGO_HOME", home)
		.env("GIT_CONFIG_GLOBAL", "/dev/null")
		.env("GIT_CONFIG_NOSYSTEM", "1")
		.env("GIT_AUTHOR_NAME", "t")
		.env("GIT_AUTHOR_EMAIL", "t@t")
		.env("GIT_COMMITTER_NAME", "t")
		.env("GIT_COMMITTER_EMAIL", "t@t");
	for var in [
		"CARGO_TARGET_DIR",
		"CARGO_BUILD_WARNINGS",
		"RUSTC_WORKSPACE_WRAPPER",
		"CARGO_REGISTRY_TOKEN",
		"ACTIONS_ID_TOKEN_REQUEST_URL",
		"ACTIONS_ID_TOKEN_REQUEST_TOKEN",
		"GITHUB_API_URL",
		"GITHUB_REPOSITORY",
		"GITHUB_TOKEN",
		"GITHUB_GRAPHQL_URL",
		"GITHUB_WORKFLOW_REF",
	] {
		command.env_remove(var);
	}
}

fn git_in(dir: &Path, args: &[&str]) -> String {
	let mut command = Command::new("git");
	isolate(&mut command, Path::new("/nonexistent"));
	let output = command
		.arg("-C")
		.arg(dir)
		.args(["-c", "commit.gpgsign=false", "-c", "tag.gpgsign=false"])
		.args(args)
		.output()
		.unwrap();
	assert!(
		output.status.success(),
		"git {args:?}: {}",
		String::from_utf8_lossy(&output.stderr)
	);
	String::from_utf8(output.stdout).unwrap()
}

/// `path` with `/` separators, as file URLs and the origin's shell hook need on Windows too.
fn slashed(path: &Path) -> String {
	path.display().to_string().replace('\\', "/")
}

/// The `file:` URL of the absolute `path`, such as `file:///C:/dir` on Windows.
fn file_url(path: &Path) -> String {
	format!("file:///{}", slashed(path).trim_start_matches('/'))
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

/// Record `.crate` `bytes` in the index at `entry` with its checksum, and serve it from `dl`.
fn add_to_index(index: &Path, dl: &Path, mut entry: Value, bytes: &[u8]) {
	let (name, vers) = (
		entry["name"].as_str().unwrap().to_string(),
		entry["vers"].as_str().unwrap().to_string(),
	);
	let cksum: String = Sha256::digest(bytes).iter().map(|b| format!("{b:02x}")).collect();
	entry["cksum"] = cksum.into();
	entry["yanked"] = false.into();
	std::fs::write(dl.join(format!("{name}-{vers}.crate")), bytes).unwrap();
	let path = index.join(index_path(&name));
	let mut text = std::fs::read_to_string(&path).unwrap_or_default();
	text.push_str(&format!("{entry}\n"));
	write(&path, &text);
}

fn krate<'a>(plan: &'a Value, name: &str) -> &'a Value {
	plan["crates"]
		.as_array()
		.unwrap()
		.iter()
		.find(|c| c["name"] == name)
		.unwrap()
}

/// Each crate's `(name, current, next)`.
fn versions(plan: &Value) -> Vec<(String, String, String)> {
	plan["crates"]
		.as_array()
		.unwrap()
		.iter()
		.map(|c| {
			let s = |k: &str| c[k].as_str().unwrap().to_string();
			(s("name"), s("current"), s("next"))
		})
		.collect()
}

/// Planning the bumped tree again keeps every next version, now each manifest's own.
fn assert_fixed_point(fixture: &Fixture, plan: &Value) {
	let want: Vec<_> = versions(plan)
		.into_iter()
		.map(|(name, _, next)| (name, next.clone(), next))
		.collect();
	assert_eq!(versions(&fixture.plan()), want);
}

/// `Cargo.lock`'s `[[package]]` entries, by `(name, version, source)`.
fn lock_entries(text: &str) -> BTreeMap<(String, String, String), toml::Value> {
	let lock: toml::Table = text.parse().unwrap();
	lock["package"]
		.as_array()
		.unwrap()
		.iter()
		.map(|p| {
			let s = |k: &str| p.get(k).and_then(|v| v.as_str()).unwrap_or_default().to_string();
			((s("name"), s("version"), s("source")), p.clone())
		})
		.collect()
}

#[test]
fn patch_bump_edits_only_versions_and_keeps_compatible_requirements() {
	let fixture = Fixture::chain();
	fixture.publish_by_hand();
	fixture.edit("alpha/src/lib.rs", "pub fn f() { let _ = 1; }\n");
	fixture.commit("fix(alpha): handle the edge");
	let before = |p: &str| fixture.read(p);
	let (alpha, gamma, root, lock) = (
		before("alpha/Cargo.toml"),
		before("gamma/Cargo.toml"),
		before("Cargo.toml"),
		before("Cargo.lock"),
	);

	let plan = fixture.bump().unwrap();
	assert_eq!(
		versions(&plan),
		[
			("alpha".into(), "0.1.0".into(), "0.1.1".into()),
			("beta".into(), "0.1.0".into(), "0.1.0".into()),
			("gamma".into(), "0.1.0".into(), "0.1.1".into()),
		]
	);
	assert_eq!(
		fixture.read("alpha/Cargo.toml"),
		alpha.replace("version = \"0.1.0\"", "version = \"0.1.1\"")
	);
	// The pin rejects 0.1.1, so it moves with its operator and comment; the compatible
	// workspace requirement and internal's dev requirement stay.
	assert_eq!(
		fixture.read("gamma/Cargo.toml"),
		gamma
			.replace("version = \"0.1.0\"", "version = \"0.1.1\"")
			.replace("\"=0.1.0\"", "\"=0.1.1\"")
	);
	assert_eq!(fixture.read("Cargo.toml"), root);
	assert_eq!(
		fixture.status(),
		" M Cargo.lock\n M alpha/Cargo.toml\n M gamma/Cargo.toml\n"
	);

	// Only the members' own entries moved; every other entry, the git `alpha` at the members'
	// old version included, keeps its version, source, and checksum.
	let (old, new) = (lock_entries(&lock), lock_entries(&fixture.read("Cargo.lock")));
	let key = |name: &str, version: &str| (name.to_string(), version.to_string(), String::new());
	let mut expected: BTreeSet<_> = old.keys().cloned().collect();
	for name in ["alpha", "gamma"] {
		assert!(expected.remove(&key(name, "0.1.0")));
		expected.insert(key(name, "0.1.1"));
	}
	assert_eq!(new.keys().cloned().collect::<BTreeSet<_>>(), expected);
	let checksums = |entries: &BTreeMap<(String, String, String), toml::Value>| -> Vec<_> {
		entries
			.iter()
			.filter(|((_, _, source), _)| !source.is_empty())
			.map(|(k, v)| (k.clone(), v.get("checksum").cloned()))
			.collect()
	};
	assert_eq!(checksums(&new), checksums(&old));
	assert!(
		new.keys()
			.any(|(name, version, source)| name == "alpha" && version == "0.1.0" && source.starts_with("git+"))
	);

	assert_fixed_point(&fixture, &plan);
}

#[test]
fn bump_one_unit_packages_its_crates_and_keeps_disjoint_manifests() {
	let fixture = Fixture::new(
		"\n[workspace.metadata.release]\npost-bump = [\"sh\", \"-c\", \"echo bumped >> {base}/log\"]\n",
		&[
			("alpha", "version = \"0.1.0\"", ""),
			("bravo", "version = \"0.1.0\"", ""),
			("charlie", "version = \"0.1.0\"", ""),
			("private", "version = \"0.1.0\"", "publish = false\n"),
		],
	);
	fixture.publish_by_hand();
	fixture.edit("alpha/src/lib.rs", "pub fn f() { let _ = 1; }\n");
	fixture.commit("fix(alpha): preserve API (#12)");
	fixture.edit("bravo/src/lib.rs", "pub fn g() {}\n");
	fixture.edit("charlie/src/lib.rs", "pub fn h() {}\n");
	fixture.commit("feat!: rename both APIs (#13)");

	let bravo = fixture.read("bravo/Cargo.toml");
	let charlie = fixture.read("charlie/Cargo.toml");
	let error = fixture.bump_args(&["--unit", "new-private"]).unwrap_err();
	assert!(
		error.contains("no unblocked release unit named \"new-private\""),
		"{error}"
	);
	assert!(fixture.status().is_empty());

	let plan = fixture.bump_args(&["--unit", "fix"]).unwrap();
	assert_eq!(plan["units"][0]["slug"], "fix");
	assert_eq!(plan["units"][0]["commits"][0]["pr"], 12);
	assert_eq!(plan["crates"].as_array().unwrap().len(), 1);
	assert_eq!(krate(&plan, "alpha")["next"], "0.1.1");
	assert_eq!(fixture.read("bravo/Cargo.toml"), bravo);
	assert_eq!(fixture.read("charlie/Cargo.toml"), charlie);
	let packaged = fixture.root.join("target/package");
	assert!(packaged.join("alpha-0.1.1.crate").is_file());
	assert!(!packaged.join("bravo-0.2.0.crate").exists());
	assert!(!packaged.join("charlie-0.2.0.crate").exists());
	assert_eq!(fixture.events(), ["bumped"]);
	fixture.commit("chore(release): alpha 0.1.1");

	let plan = fixture.bump_args(&["--unit", "breaking-bravo"]).unwrap();
	assert_eq!(plan["units"][0]["slug"], "breaking-bravo");
	assert_eq!(plan["crates"].as_array().unwrap().len(), 1);
	assert_eq!(krate(&plan, "bravo")["next"], "0.2.0");
	assert_eq!(fixture.read("charlie/Cargo.toml"), charlie);
	assert!(packaged.join("bravo-0.2.0.crate").is_file());
	assert!(!packaged.join("charlie-0.2.0.crate").exists());
	assert!(!packaged.join("rust2-release-staged/alpha-0.1.1").exists());
	assert_eq!(fixture.events(), ["bumped", "bumped"]);
}

#[test]
fn bump_one_unit_repairs_a_private_dev_pin_when_workspace_version_moves() {
	let fixture = Fixture::new(
		"\n[workspace.package]\nversion = \"0.1.0\"\n",
		&[
			("alpha", "version.workspace = true", ""),
			("bravo", "version.workspace = true", ""),
			(
				"private",
				"version.workspace = true",
				"publish = false\n\n[dev-dependencies]\nalpha = { path = \"../alpha\", version = \"=0.1.0\" }\n",
			),
		],
	);
	fixture.publish_by_hand();
	fixture.edit("alpha/src/lib.rs", "pub fn f() { let _ = 1; }\n");
	fixture.commit("fix(alpha): preserve API");

	let plan = fixture.bump_args(&["--unit", "fix"]).unwrap();
	assert_eq!(plan["crates"].as_array().unwrap().len(), 2);
	assert_eq!(krate(&plan, "bravo")["next"], "0.1.1");
	assert!(fixture.read("Cargo.toml").contains("version = \"0.1.1\""));
	assert!(fixture.read("private/Cargo.toml").contains("version = \"=0.1.1\""));
	assert!(lock_entries(&fixture.read("Cargo.lock")).contains_key(&("private".into(), "0.1.1".into(), "".into())));
	assert!(!fixture.root.join("target/package/private-0.1.1.crate").exists());
}

#[test]
fn partial_bump_resolves_external_dependencies_of_a_published_fallback() {
	let fixture = Fixture::new(
		"",
		&[
			("alpha", "version = \"0.1.0\"", ""),
			("beta", "version = \"0.1.0\"", ""),
		],
	);
	fixture.check_api();
	let base = fixture.root.parent().unwrap();
	let legacy = base.join("legacy");
	write(
		&legacy.join("Cargo.toml"),
		"[package]\nname = \"legacy\"\nversion = \"1.0.0\"\nedition = \"2024\"\nlicense = \"MIT\"\ndescription = \"fixture\"\n",
	);
	write(&legacy.join("src/lib.rs"), "pub fn old() {}\n");
	assert!(
		fixture
			.cargo()
			.current_dir(&legacy)
			.args(["package", "--allow-dirty", "--no-verify", "--offline", "--quiet"])
			.status()
			.unwrap()
			.success()
	);
	let packed = std::fs::read(legacy.join("target/package/legacy-1.0.0.crate")).unwrap();
	let cache = fixture.home.join("registry/cache/fixture");
	std::fs::create_dir_all(&cache).unwrap();
	std::fs::write(cache.join("legacy-1.0.0.crate"), &packed).unwrap();
	let vendor = base.join("vendor");
	let mut archive = tar::Archive::new(flate2::read::GzDecoder::new(packed.as_slice()));
	archive.unpack(&vendor).unwrap();
	let checksum: String = Sha256::digest(&packed).iter().map(|b| format!("{b:02x}")).collect();
	write(
		&vendor.join("legacy-1.0.0/.cargo-checksum.json"),
		&json!({"files": {}, "package": checksum}).to_string(),
	);
	fixture.edit(
		".cargo/config.toml",
		&format!(
			"[source.crates-io]\nreplace-with = \"fixture-vendor\"\n[source.fixture-vendor]\ndirectory = {:?}\n",
			slashed(&vendor),
		),
	);
	let beta = fixture.read("beta/Cargo.toml");
	fixture.edit("beta/Cargo.toml", &format!("{beta}\n[dependencies]\nlegacy = \"1\"\n"));
	let lock = || {
		assert!(
			fixture
				.cargo()
				.current_dir(&fixture.root)
				.args(["update", "--workspace", "--offline", "--quiet"])
				.status()
				.unwrap()
				.success()
		);
	};
	lock();
	fixture.commit("feat(beta): use legacy");
	fixture.publish_by_hand();

	let beta_index = fixture.index.join(index_path("beta"));
	let mut line: Value = serde_json::from_str(&std::fs::read_to_string(&beta_index).unwrap()).unwrap();
	line["deps"] = json!([{"name": "legacy", "req": "^1", "kind": "normal"}]);
	write(&beta_index, &format!("{line}\n"));
	fixture.edit("beta/Cargo.toml", &beta);
	fixture.edit("beta/src/lib.rs", "pub fn f() {}\npub fn g() {}\n");
	fixture.commit("feat(beta): replace legacy");
	let alpha = fixture.read("alpha/Cargo.toml");
	fixture.edit(
		"alpha/Cargo.toml",
		&format!("{alpha}\n[dev-dependencies]\nbeta = {{ path = \"../beta\", version = \"0.1\" }}\n",),
	);
	fixture.edit("alpha/src/lib.rs", "pub fn f() { let _ = 1; }\n");
	lock();
	fixture.commit("fix(alpha): keep compatibility");
	assert!(!fixture.read("Cargo.lock").contains("legacy"));

	let plan = fixture.bump_args(&["--unit", "fix"]).unwrap();
	assert_eq!(plan["crates"].as_array().unwrap().len(), 1);
	let stage = fixture.root.join("target/package/rust2-release-staged");
	assert!(stage.join("legacy-1.0.0/Cargo.toml").is_file());
	assert!(stage.join("alpha-0.1.1/Cargo.toml").is_file());
	assert!(!stage.join("beta-0.1.1").exists());
	assert!(!fixture.read("Cargo.lock").contains("legacy"));
}

#[test]
fn breaking_bump_raises_every_rejecting_requirement() {
	let fixture = Fixture::chain();
	fixture.publish_by_hand();
	fixture.edit("alpha/src/lib.rs", "pub fn g() {}\n");
	fixture.commit("feat(alpha)!: rename f");
	let root = fixture.read("Cargo.toml");
	let internal = fixture.read("internal/Cargo.toml");

	let plan = fixture.bump().unwrap();
	assert_eq!(
		versions(&plan),
		[
			("alpha".into(), "0.1.0".into(), "0.2.0".into()),
			("beta".into(), "0.1.0".into(), "0.1.1".into()),
			("gamma".into(), "0.1.0".into(), "0.1.1".into()),
		]
	);
	assert_eq!(krate(&plan, "beta")["recheck"], true);
	assert_eq!(
		fixture.read("Cargo.toml"),
		root.replace("version = \"0.1.0\" } # trailing", "version = \"0.2.0\" } # trailing")
	);
	assert!(fixture.read("gamma/Cargo.toml").contains("version = \"=0.2.0\" }"));
	assert_eq!(
		fixture.read("internal/Cargo.toml"),
		internal.replace("version = \"0.1\" }", "version = \"0.2.0\" }")
	);
	let lock = fixture.read("Cargo.lock");
	assert!(lock.contains("\"alpha 0.2.0\""), "{lock}");
	assert_fixed_point(&fixture, &plan);
}

#[test]
fn bump_keeps_inherited_versions_in_lockstep() {
	let fixture = Fixture::new(
		"\n[workspace.package]\nversion = \"0.3.0\"\n",
		&[
			("first", "version.workspace = true", "publish = false\n"),
			("left", "version.workspace = true", ""),
			("right", "version = { workspace = true }", ""),
			("solo", "version = \"0.3.0\"", ""),
			("tool", "version.workspace = true", "publish = false\n"),
			(
				"bare",
				"",
				"publish = false\n\n[dev-dependencies]\ntool = { path = \"../tool\", version = \"=0.3.0\" }\n",
			),
		],
	);
	fixture.publish_by_hand();
	fixture.edit(
		"first/Cargo.toml",
		&fixture.read("first/Cargo.toml").replace("publish = false\n", ""),
	);
	fixture.edit("left/src/lib.rs", "pub fn f() { let _ = 1; }\n");
	fixture.commit("fix(left): one side");

	let plan = fixture.bump().unwrap_or_else(|err| panic!("{err}"));
	assert_eq!(
		versions(&plan),
		[
			("first".into(), "0.3.0".into(), "0.3.1".into()),
			("left".into(), "0.3.0".into(), "0.3.1".into()),
			("right".into(), "0.3.0".into(), "0.3.1".into()),
			("solo".into(), "0.3.0".into(), "0.3.0".into()),
		]
	);
	assert_eq!(krate(&plan, "first")["kind"], "new");
	assert_eq!(krate(&plan, "right")["reasons"], json!(["inherits workspace version"]));
	assert!(fixture.read("Cargo.toml").contains("version = \"0.3.1\""));
	assert!(fixture.read("bare/Cargo.toml").contains("version = \"=0.3.1\""));
	assert!(
		fixture
			.read("Cargo.lock")
			.contains("name = \"tool\"\nversion = \"0.3.1\"")
	);
	assert_eq!(fixture.status(), " M Cargo.lock\n M Cargo.toml\n M bare/Cargo.toml\n");
	assert_fixed_point(&fixture, &plan);
}

/// A build script resolving its own packaged manifest with a nested `cargo metadata`, as
/// cbindgen's `with_crate` does, which fails unless that Cargo resolves every dependency.
const NESTED_METADATA: &str = r#"fn main() {
	let manifest = std::path::Path::new(&std::env::var("CARGO_MANIFEST_DIR").unwrap()).join("Cargo.toml");
	let out = std::process::Command::new(std::env::var("CARGO").unwrap())
		.args(["metadata", "--format-version", "1", "--manifest-path"])
		.arg(&manifest)
		.output()
		.unwrap();
	assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
}
"#;

#[test]
fn a_build_script_resolves_unpublished_and_published_siblings() {
	let fixture = Fixture::new(
		"",
		&[
			("alpha", "version = \"0.1.0\"", ""),
			("beta", "version = \"0.1.0\"", ""),
			(
				"bindings",
				"version = \"0.1.0\"",
				"\n[dependencies]\nalpha = { path = \"../alpha\", version = \"0.1.0\" }\nbeta = { path = \"../beta\", version = \"0.1.0\" }\n\n[lib]\ncrate-type = [\"staticlib\", \"rlib\"]\n",
			),
			// Verified against `bindings` from the stage, whose build script then runs there.
			(
				"wrapper",
				"version = \"0.1.0\"",
				"\n[dependencies]\nbindings = { path = \"../bindings\", version = \"0.1.0\" }\n",
			),
		],
	);
	fixture.edit("bindings/build.rs", NESTED_METADATA);
	fixture.commit("feat(bindings): generate bindings");
	fixture.publish_by_hand();
	fixture.edit("alpha/src/lib.rs", "pub fn f() { let _ = 1; }\n");
	fixture.edit("wrapper/src/lib.rs", "pub fn f() { let _ = 2; }\n");
	// A dev-dependency back on its dependent, which packaging one crate at a time must survive.
	let manifest = fixture.read("alpha/Cargo.toml");
	fixture.edit(
		"alpha/Cargo.toml",
		&format!("{manifest}\n[dev-dependencies]\nbindings = {{ path = \"../bindings\", version = \"0.1.0\" }}\n"),
	);
	update_lock(&fixture);
	fixture.commit("fix(alpha): edge");

	// The nested Cargo, offline, finds `alpha` 0.1.1 only in the packaged batch and `beta` 0.1.0
	// only as published.
	let plan = fixture.bump().unwrap();
	assert_eq!(
		versions(&plan),
		[
			("alpha".into(), "0.1.0".into(), "0.1.1".into()),
			("beta".into(), "0.1.0".into(), "0.1.0".into()),
			("bindings".into(), "0.1.0".into(), "0.1.1".into()),
			("wrapper".into(), "0.1.0".into(), "0.1.1".into()),
		]
	);
	assert_eq!(
		fixture.status(),
		" M Cargo.lock\n M alpha/Cargo.toml\n M bindings/Cargo.toml\n M wrapper/Cargo.toml\n"
	);
}

#[test]
fn a_versioned_dev_dependency_packages_after_its_sibling() {
	// `alpha` sorts first and depends on `beta` only for its tests, by version, so `cargo package`
	// keeps the requirement and needs `beta`'s next version staged before `alpha`.
	let fixture = Fixture::new(
		"\n[workspace.dependencies]\nbeta = { path = \"beta\", version = \"0.1.0\" }\n",
		&[
			(
				"alpha",
				"version = \"0.1.0\"",
				"\n[dev-dependencies]\nbeta.workspace = true\n",
			),
			("beta", "version = \"0.1.0\"", ""),
		],
	);
	fixture.publish_by_hand();
	fixture.edit("alpha/src/lib.rs", "pub fn f() { let _ = 1; }\n");
	fixture.commit("fix(alpha): edge");
	fixture.edit("beta/src/lib.rs", "pub fn g() {}\n");
	fixture.commit("feat(beta)!: rename f");

	let plan = fixture.bump().unwrap();
	assert_eq!(
		versions(&plan),
		[
			("alpha".into(), "0.1.0".into(), "0.1.1".into()),
			("beta".into(), "0.1.0".into(), "0.2.0".into()),
		]
	);
	assert!(fixture.read("Cargo.toml").contains("version = \"0.2.0\" }"));
	assert_fixed_point(&fixture, &plan);
}

/// Bring `Cargo.lock` up to date with the manifests, offline.
fn update_lock(fixture: &Fixture) {
	let status = fixture
		.cargo()
		.args(["update", "--workspace", "--offline", "--quiet", "--manifest-path"])
		.arg(fixture.root.join("Cargo.toml"))
		.status()
		.unwrap();
	assert!(status.success());
}

/// `crates`, published at 0.1.0 with the workspace requiring each, then given `dev` as
/// `(crate, dev-dependencies table body)`.
fn dev_linked(crates: &[(&str, &str)], dev: &[(&str, &str)]) -> Fixture {
	let root: String = crates
		.iter()
		.map(|(name, _)| format!("{name} = {{ path = \"{name}\", version = \"0.1.0\" }}\n"))
		.collect();
	let members: Vec<(&str, &str, &str)> = crates
		.iter()
		.map(|(name, extra)| (*name, "version = \"0.1.0\"", *extra))
		.collect();
	let fixture = Fixture::new(&format!("\n[workspace.dependencies]\n{root}"), &members);
	fixture.publish_by_hand();
	for (name, table) in dev {
		let path = format!("{name}/Cargo.toml");
		let manifest = fixture.read(&path);
		fixture.edit(&path, &format!("{manifest}\n[dev-dependencies]\n{table}"));
	}
	update_lock(&fixture);
	fixture.commit("test: dev-dependencies");
	fixture
}

#[test]
fn a_forwarded_feature_stages_the_older_version_that_has_it() {
	// `beta` 0.1.0 has `new`; the published 0.1.1 dropped it, and the workspace has it back. `alpha`
	// tests with `beta/new` and, the first of two mutual dev-dependents, packages before `beta`
	// from the published 0.1.0, which must be staged beside the latest 0.1.1.
	let fixture = dev_linked(&[("alpha", ""), ("beta", "\n[features]\nnew = []\n")], &[]);
	let with_new = fixture.read("beta/Cargo.toml");
	fixture.edit(
		"beta/Cargo.toml",
		&with_new.replace("new = []\n", "").replace("0.1.0\"\n", "0.1.1\"\n"),
	);
	update_lock(&fixture);
	fixture.commit("fix(beta): drop new");
	fixture.publish_by_hand();
	fixture.edit(
		"beta/Cargo.toml",
		&format!(
			"{}\n[dev-dependencies]\nalpha.workspace = true\n",
			with_new.replace("0.1.0\"\n", "0.1.1\"\n")
		),
	);
	fixture.edit("beta/src/lib.rs", "pub fn f() { let _ = 1; }\n");
	fixture.edit(
		"alpha/Cargo.toml",
		&format!(
			"{}\n[features]\nf = [\"beta/new\"]\n\n[dev-dependencies]\nbeta.workspace = true\n",
			fixture.read("alpha/Cargo.toml")
		),
	);
	fixture.edit("alpha/src/lib.rs", "pub fn f() { let _ = 1; }\n");
	update_lock(&fixture);
	fixture.commit("fix: edges");

	let plan = fixture.bump().unwrap();
	assert_eq!(
		versions(&plan),
		[
			("alpha".into(), "0.1.0".into(), "0.1.1".into()),
			("beta".into(), "0.1.1".into(), "0.1.2".into()),
		]
	);
}

#[test]
fn a_forwarded_feature_no_published_version_has_is_refused_up_front() {
	// `beta` has `new` but its index entry lists none, and it does not release, so nothing could
	// ever give `alpha`'s package the feature.
	let fixture = dev_linked(&[("alpha", ""), ("beta", "\n[features]\nnew = []\n")], &[]);
	let path = fixture.index.join(index_path("beta"));
	write(
		&path,
		&std::fs::read_to_string(&path)
			.unwrap()
			.replace("\"features\":{\"new\":[]}", "\"features\":{}"),
	);
	fixture.edit(
		"alpha/Cargo.toml",
		&format!(
			"{}\n[features]\nf = [\"b/new\"]\n\n[dev-dependencies]\nb = {{ package = \"beta\", path = \"../beta\", version = \"0.1.0\" }}\n",
			fixture.read("alpha/Cargo.toml")
		),
	);
	fixture.edit("alpha/src/lib.rs", "pub fn f() { let _ = 1; }\n");
	update_lock(&fixture);
	fixture.commit("fix(alpha): test with new");

	let error = fixture.bump().unwrap_err();
	assert!(
		error.contains("alpha depends on b (beta) ^0.1.0 with features new, which no published version provides"),
		"{error}"
	);
}

/// `alpha` and `beta`, each a versioned dev-dependency of the other.
fn mutual() -> Fixture {
	dev_linked(
		&[("alpha", ""), ("beta", "")],
		&[
			("alpha", "beta.workspace = true\n"),
			("beta", "alpha.workspace = true\n"),
		],
	)
}

#[test]
fn a_crate_outside_the_batch_never_waits_in_the_order() {
	// `alpha` tests with `beta`, which depends on `alpha`; only `beta` releases, so `alpha`'s
	// raised requirement on the unreleased `beta` 0.2.0 orders nothing.
	let fixture = dev_linked(
		&[("alpha", ""), ("beta", "\n[dependencies]\nalpha.workspace = true\n")],
		&[("alpha", "beta.workspace = true\n")],
	);
	fixture.edit("beta/src/lib.rs", "pub fn g() {}\n");
	fixture.commit("feat(beta)!: rename f");

	let plan = fixture.bump().unwrap();
	assert_eq!(
		versions(&plan),
		[
			("alpha".into(), "0.1.0".into(), "0.1.0".into()),
			("beta".into(), "0.1.0".into(), "0.2.0".into()),
		]
	);
	assert_fixed_point(&fixture, &plan);
}

#[test]
fn a_dev_dependency_off_the_cycle_still_waits_for_its_sibling() {
	off_the_cycle_alpha("[dev-dependencies]\nbeta = { workspace = true, features = [\"new\"] }\n");
}

#[test]
fn a_feature_forwarded_to_a_dev_dependency_waits_for_its_sibling() {
	off_the_cycle_alpha("[features]\nf = [\"beta/new\"]\n\n[dev-dependencies]\nbeta.workspace = true\n");
}

#[test]
fn a_feature_forwarded_to_a_renamed_dev_dependency_waits_for_its_sibling() {
	off_the_cycle_alpha(
		"[features]\nf = [\"b/new\"]\n\n[dev-dependencies]\nb = { package = \"beta\", path = \"../beta\", version = \"0.1.0\" }\n",
	);
}

/// `beta` and `gamma` test with each other, which only relaxing one of them can order; `alpha`
/// tests with a feature only `beta`'s next version has, requested as `alpha_tail` says, so it
/// must still wait for `beta`.
fn off_the_cycle_alpha(alpha_tail: &str) {
	let fixture = dev_linked(
		&[("alpha", ""), ("beta", ""), ("gamma", "")],
		&[
			("beta", "gamma.workspace = true\n"),
			("gamma", "beta.workspace = true\n"),
		],
	);
	let beta = fixture.read("beta/Cargo.toml");
	fixture.edit("beta/Cargo.toml", &format!("{beta}\n[features]\nnew = []\n"));
	fixture.edit("beta/src/lib.rs", "pub fn f() { let _ = 1; }\n");
	fixture.edit("gamma/src/lib.rs", "pub fn f() { let _ = 1; }\n");
	let alpha = fixture.read("alpha/Cargo.toml");
	fixture.edit("alpha/Cargo.toml", &format!("{alpha}\n{alpha_tail}"));
	fixture.edit("alpha/src/lib.rs", "pub fn f() { let _ = 1; }\n");
	update_lock(&fixture);
	fixture.commit("fix: edges");

	let partial = fixture.plan();
	assert!(
		partial["blocked"]
			.as_array()
			.unwrap()
			.iter()
			.any(|c| { c["name"] == "alpha" && c["blocked_by"] == json!(["additive-beta"]) })
	);
	let plan = fixture.bump().unwrap();
	assert_eq!(
		versions(&plan),
		[
			("alpha".into(), "0.1.0".into(), "0.1.1".into()),
			("beta".into(), "0.1.0".into(), "0.1.1".into()),
			("gamma".into(), "0.1.0".into(), "0.1.1".into()),
		]
	);
	assert_fixed_point(&fixture, &plan);
}

#[test]
fn mutual_dev_dependencies_publish_the_one_a_published_version_meets_first() {
	// `beta`'s requirement on `alpha` still accepts the published 0.1.0, so `beta` goes first,
	// though `alpha` sorts first and its requirement on `beta` rises to 0.2.0.
	let fixture = mutual();
	fixture.edit("alpha/src/lib.rs", "pub fn f() { let _ = 1; }\n");
	fixture.commit("fix(alpha): edge");
	fixture.edit("beta/src/lib.rs", "pub fn g() {}\n");
	fixture.commit("feat(beta)!: rename f");

	let plan = fixture.bump().unwrap();
	assert_eq!(
		versions(&plan),
		[
			("alpha".into(), "0.1.0".into(), "0.1.1".into()),
			("beta".into(), "0.1.0".into(), "0.2.0".into()),
		]
	);
	assert_fixed_point(&fixture, &plan);
}

#[test]
fn mutual_dev_dependencies_no_published_version_meets_are_refused() {
	let fixture = mutual();
	fixture.edit("alpha/src/lib.rs", "pub fn g() {}\n");
	fixture.edit("beta/src/lib.rs", "pub fn g() {}\n");
	fixture.commit("feat!: rename f");

	let error = fixture.bump().unwrap_err();
	assert!(
		error.contains("no publish order among [\"alpha\", \"beta\"]")
			&& error.contains("alpha on beta ^0.2.0, beta on alpha ^0.2.0"),
		"{error}"
	);
}

/// The fixture with `alpha` published and a fix committed, with `post-bump` running `script`.
fn hooked(script: &str) -> Fixture {
	let root = format!("{ROOT}\n[workspace.metadata.release]\npost-bump = [\"sh\", \"-c\", {script:?}]\n");
	let fixture = Fixture::new(&root, &[("alpha", "version = \"0.1.0\"", "")]);
	fixture.publish_by_hand();
	fixture.edit("alpha/src/lib.rs", "pub fn f() { let _ = 1; }\n");
	fixture.commit("fix(alpha): edge");
	fixture
}

#[test]
fn post_bump_runs_after_the_edits_and_a_failure_leaves_the_tree() {
	let fixture = hooked("grep ^version alpha/Cargo.toml > generated.txt");
	fixture.bump().unwrap();
	assert_eq!(fixture.read("generated.txt"), "version = \"0.1.1\"\n");

	let fixture = hooked("echo junk > generated.txt; exit 3");
	let err = fixture.bump().unwrap_err();
	assert!(err.contains("post-bump failed"), "{err}");
	assert!(err.contains("git reset --hard && git clean -fd"), "{err}");
	assert!(fixture.read("alpha/Cargo.toml").contains("version = \"0.1.1\""));
	assert_eq!(fixture.read("generated.txt"), "junk\n");
}

#[test]
fn a_bump_waits_for_another_sharing_its_target_dir() {
	let fixture = hooked("true");
	let target = fixture.root.join("target");
	let path = target.join("rust2-release/bump.lock");
	std::fs::create_dir_all(path.parent().unwrap()).unwrap();
	let held = std::fs::File::create(&path).unwrap();
	held.lock().unwrap();

	let mut command = Command::new(env!("CARGO_BIN_EXE_rust2-release"));
	isolate(&mut command, &fixture.home);
	fixture.api(&mut command);
	let mut bump = command
		.args(["bump", "--index", fixture.index.to_str().unwrap(), "--manifest-path"])
		.arg(fixture.root.join("Cargo.toml"))
		.env("CARGO_NET_OFFLINE", "true")
		.stdout(std::process::Stdio::null())
		.stderr(std::process::Stdio::piped())
		.spawn()
		.unwrap();
	let mut stderr = BufReader::new(bump.stderr.take().unwrap());
	let mut seen = String::new();
	loop {
		let mut line = String::new();
		assert_ne!(stderr.read_line(&mut line).unwrap(), 0, "bump never waited: {seen}");
		seen.push_str(&line);
		if line.starts_with("waiting for another bump to release") {
			break;
		}
	}
	// Waiting, it has touched neither the stage nor its config.
	assert!(!target.join("package/rust2-release-staged").exists());
	assert!(!target.join("package/.cargo/config.toml").exists());

	drop(held);
	stderr.read_to_string(&mut seen).unwrap();
	assert!(bump.wait().unwrap().success(), "{seen}");
	assert!(fixture.read("alpha/Cargo.toml").contains("version = \"0.1.1\""));
}

#[test]
fn a_dirty_tree_or_pending_operation_is_refused() {
	let fixture = hooked("true");
	fixture.edit("docs.txt", "scratch\n");
	fixture.edit("untracked.txt", "scratch\n");
	let status = fixture.status();
	let err = fixture.bump().unwrap_err();
	assert!(err.contains("nothing to commit"), "{err}");
	assert!(err.contains("docs.txt") && err.contains("untracked.txt"), "{err}");
	assert_eq!(fixture.status(), status);
	assert!(!fixture.read("alpha/Cargo.toml").contains("0.1.1"));

	// A merge that changes nothing leaves the tree clean but `MERGE_HEAD` pending.
	let fixture = hooked("true");
	fixture.git(&["checkout", "-q", "-b", "side", "HEAD~1"]);
	fixture.git(&["commit", "-q", "--allow-empty", "-m", "side"]);
	fixture.git(&["checkout", "-q", "main"]);
	fixture.git(&["merge", "-q", "--no-ff", "--no-commit", "side"]);
	assert_eq!(fixture.status(), "");
	let err = fixture.bump().unwrap_err();
	assert!(err.contains("a merge is in progress"), "{err}");
	assert!(!fixture.read("alpha/Cargo.toml").contains("0.1.1"));

	// A cherry-pick sequence whose conflict was committed by hand: no `CHERRY_PICK_HEAD`, a
	// clean tree, and picks still queued.
	let fixture = hooked("true");
	fixture.git(&["checkout", "-q", "-b", "side", "HEAD~1"]);
	fixture.edit("docs.txt", "side\n");
	fixture.commit("docs: side");
	fixture.edit("notes.txt", "queued\n");
	fixture.commit("docs: queued");
	fixture.git(&["checkout", "-q", "main"]);
	fixture.edit("docs.txt", "main\n");
	fixture.commit("docs: main");
	let mut pick = Command::new("git");
	isolate(&mut pick, &fixture.home);
	let picked = pick
		.current_dir(&fixture.root)
		.args(["cherry-pick", "side~1", "side"])
		.output()
		.unwrap();
	assert!(!picked.status.success());
	fixture.edit("docs.txt", "resolved\n");
	fixture.git(&["add", "docs.txt"]);
	fixture.git(&["commit", "-q", "--no-edit"]);
	assert_eq!(fixture.status(), "");
	let err = fixture.bump().unwrap_err();
	assert!(err.contains("a cherry-pick or revert sequence is in progress"), "{err}");

	// `--locked` needs a committed lockfile.
	let fixture = hooked("true");
	fixture.edit(".gitignore", "/target\nCargo.lock\n");
	fixture.git(&["rm", "-q", "--cached", "Cargo.lock"]);
	fixture.commit("chore: ignore the lockfile");
	let err = fixture.bump().unwrap_err();
	assert!(err.contains("no committed Cargo.lock"), "{err}");
	assert!(!fixture.read("alpha/Cargo.toml").contains("0.1.1"));
}

/// A registry serving the fixture's index and archives over HTTP, accepting `cargo publish`,
/// and faking GitHub Actions OIDC, Trusted Publishing, and GitHub Releases.
struct Mock {
	url: String,
	/// Publishing's own Cargo home, where the mock replaces crates.io.
	home: PathBuf,
	state: Arc<Mutex<State>>,
}

#[derive(Default)]
struct State {
	index: PathBuf,
	dl: PathBuf,
	log: PathBuf,
	/// Tokens the registry accepts for uploads.
	tokens: BTreeSet<String>,
	issued: usize,
	refuse_exchange: bool,
	/// Each release's request, by tag.
	releases: BTreeMap<String, Value>,
	/// Every request, as `METHOD path`.
	requests: Vec<String>,
	/// The bare origin, whose branches the mock GitHub's pull requests name.
	origin: PathBuf,
	/// Every pull request, as the REST API shows it.
	pulls: Vec<Value>,
	/// The rules on every branch, as `rules/branches/{branch}` lists them.
	rules: Value,
	/// Each crate's trusted publishers.
	trust: BTreeMap<String, Vec<Value>>,
	/// The GitHub environment the job's OIDC token names.
	environment: Option<String>,
}

impl State {
	/// The job's OIDC token, a JWT whose payload carries its environment claim.
	fn jwt(&self) -> String {
		let mut claims = json!({"repository": "o/r"});
		if let Some(environment) = &self.environment {
			claims["environment"] = environment.as_str().into();
		}
		format!("e30.{}.sig", base64url(claims.to_string().as_bytes()))
	}
}

/// Unpadded base64url, written independently of the decoder under test.
fn base64url(bytes: &[u8]) -> String {
	const ALPHABET: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_";
	let mut text = String::new();
	for chunk in bytes.chunks(3) {
		let n = chunk
			.iter()
			.enumerate()
			.fold(0u32, |n, (i, b)| n | u32::from(*b) << (16 - 8 * i));
		for i in 0..=chunk.len() {
			text.push(ALPHABET[(n >> (18 - 6 * i) & 63) as usize] as char);
		}
	}
	text
}

/// Percent-decode a query value.
fn decode(value: &str) -> String {
	let bytes = value.as_bytes();
	let mut out = Vec::new();
	let mut i = 0;
	while i < bytes.len() {
		if bytes[i] == b'%' {
			out.push(u8::from_str_radix(&value[i + 1..i + 3], 16).unwrap());
			i += 3;
		} else {
			out.push(bytes[i]);
			i += 1;
		}
	}
	String::from_utf8(out).unwrap()
}

/// The commit `branch` names on the bare origin.
fn branch_sha(origin: &Path, branch: &str) -> String {
	git_in(origin, &["rev-parse", &format!("refs/heads/{branch}")])
		.trim()
		.to_string()
}

const FIRST_TOKEN: &str = "first-publish";

impl Mock {
	fn start(fixture: &Fixture) -> Self {
		let listener = TcpListener::bind("127.0.0.1:0").unwrap();
		let url = format!("http://{}", listener.local_addr().unwrap());
		let state = Arc::new(Mutex::new(State {
			index: fixture.index.clone(),
			dl: fixture.dl.clone(),
			log: fixture.log.clone(),
			tokens: [FIRST_TOKEN.to_string()].into(),
			origin: fixture.origin.clone(),
			rules: json!([{"type": "merge_queue", "parameters": {"merge_method": "MERGE"}}]),
			..State::default()
		}));
		// The mock stands in for crates.io, which a published path dependency resolves from;
		// Cargo reads `[source]` only from files.
		let home = fixture.root.parent().unwrap().join("cargo-home-publish");
		write(
			&home.join("config.toml"),
			&format!(
				"[registries.rust2-release]\nindex = \"sparse+{url}/index/\"\n\n[source.crates-io]\nreplace-with = \"rust2-release\"\n"
			),
		);
		let (shared, base) = (state.clone(), url.clone());
		std::thread::spawn(move || {
			for stream in listener.incoming() {
				let (state, base) = (shared.clone(), base.clone());
				std::thread::spawn(move || serve(stream.unwrap(), &state, &base));
			}
		});
		Mock { url, home, state }
	}

	fn env(&self) -> Vec<(String, String)> {
		[
			(
				"ACTIONS_ID_TOKEN_REQUEST_URL",
				format!("{}/oidc?api-version=2.0", self.url),
			),
			("ACTIONS_ID_TOKEN_REQUEST_TOKEN", "bearer".to_string()),
			("GITHUB_API_URL", self.url.clone()),
			("GITHUB_REPOSITORY", "o/r".to_string()),
			("GITHUB_TOKEN", "gh".to_string()),
			(
				"GITHUB_WORKFLOW_REF",
				"o/r/.github/workflows/release.yml@refs/heads/main".to_string(),
			),
			("CARGO_HOME", self.home.to_str().unwrap().to_string()),
		]
		.into_iter()
		.map(|(k, v)| (k.to_string(), v))
		.collect()
	}

	fn publish(&self, fixture: &Fixture, args: &[&str], extra: &[(&str, &str)]) -> Result<String, String> {
		let env = self.env();
		let mut env: Vec<(&str, &str)> = env.iter().map(|(k, v)| (k.as_str(), v.as_str())).collect();
		env.extend_from_slice(extra);
		let mut all = vec!["publish"];
		all.extend_from_slice(args);
		fixture.run(&all, &format!("{}/index/", self.url), &env)
	}

	/// `run` as the bot `release[bot]` on the fixture's `main`.
	fn run(&self, fixture: &Fixture, extra: &[(&str, &str)]) -> Result<String, String> {
		let env = self.env();
		let mut env: Vec<(&str, &str)> = env.iter().map(|(k, v)| (k.as_str(), v.as_str())).collect();
		env.extend_from_slice(extra);
		fixture.run(&["run", "--bot", "release[bot]"], &format!("{}/index/", self.url), &env)
	}

	/// `run`'s warnings, from a run that succeeds.
	fn run_stderr(&self, fixture: &Fixture) -> String {
		let env = self.env();
		let env: Vec<(&str, &str)> = env.iter().map(|(k, v)| (k.as_str(), v.as_str())).collect();
		let (stdout, stderr) = fixture.output(&["run", "--bot", "release[bot]"], &format!("{}/index/", self.url), &env);
		stdout.unwrap_or_else(|()| panic!("{stderr}"));
		stderr
	}

	fn uploads(&self) -> usize {
		let state = self.state.lock().unwrap();
		state.requests.iter().filter(|r| *r == "PUT /api/v1/crates/new").count()
	}
}

fn serve(stream: TcpStream, state: &Mutex<State>, base: &str) {
	let mut reader = BufReader::new(stream.try_clone().unwrap());
	let mut line = String::new();
	reader.read_line(&mut line).unwrap();
	let mut parts = line.split_whitespace();
	let (method, target) = (parts.next().unwrap().to_string(), parts.next().unwrap().to_string());
	let mut headers = BTreeMap::new();
	loop {
		let mut header = String::new();
		reader.read_line(&mut header).unwrap();
		let header = header.trim_end();
		if header.is_empty() {
			break;
		}
		let (k, v) = header.split_once(':').unwrap();
		headers.insert(k.trim().to_ascii_lowercase(), v.trim().to_string());
	}
	let mut stream = stream;
	if headers
		.get("expect")
		.is_some_and(|e| e.eq_ignore_ascii_case("100-continue"))
	{
		stream.write_all(b"HTTP/1.1 100 Continue\r\n\r\n").unwrap();
	}
	let length: usize = headers.get("content-length").map_or(0, |l| l.parse().unwrap());
	let mut body = vec![0; length];
	reader.read_exact(&mut body).unwrap();
	let (path, query) = target.split_once('?').unwrap_or((&target, ""));
	let (status, response) = route(state, base, &method, path, query, &headers, &body);
	let head = format!(
		"HTTP/1.1 {status} X\r\nContent-Length: {}\r\nContent-Type: application/json\r\nConnection: close\r\n\r\n",
		response.len()
	);
	stream.write_all(head.as_bytes()).unwrap();
	stream.write_all(&response).unwrap();
}

fn route(
	state: &Mutex<State>,
	base: &str,
	method: &str,
	path: &str,
	query: &str,
	headers: &BTreeMap<String, String>,
	body: &[u8],
) -> (u16, Vec<u8>) {
	let mut state = state.lock().unwrap();
	state.requests.push(format!("{method} {path}"));
	let auth = headers.get("authorization").cloned().unwrap_or_default();
	let log = |state: &State, event: String| {
		let mut file = std::fs::OpenOptions::new().append(true).open(&state.log).unwrap();
		writeln!(file, "{event}").unwrap();
	};
	let ok = |v: Value| (200, v.to_string().into_bytes());
	match (method, path) {
		("GET", "/index/config.json") => ok(json!({"dl": format!("{base}/dl/{{crate}}/{{version}}"), "api": base})),
		("GET", p) if p.starts_with("/index/") => match std::fs::read(state.index.join(&p["/index/".len()..])) {
			Ok(bytes) => (200, bytes),
			Err(_) => (404, Vec::new()),
		},
		("GET", p) if p.starts_with("/dl/") => {
			let (name, version) = p["/dl/".len()..].split_once('/').unwrap();
			(
				200,
				std::fs::read(state.dl.join(format!("{name}-{version}.crate"))).unwrap(),
			)
		}
		("PUT", "/api/v1/crates/new") => {
			if !state.tokens.contains(&auth) {
				return (
					403,
					json!({"errors": [{"detail": "bad token"}]}).to_string().into_bytes(),
				);
			}
			let len = |at: usize| u32::from_le_bytes(body[at..at + 4].try_into().unwrap()) as usize;
			let meta_len = len(0);
			let meta: Value = serde_json::from_slice(&body[4..4 + meta_len]).unwrap();
			let crate_len = len(4 + meta_len);
			let bytes = &body[8 + meta_len..8 + meta_len + crate_len];
			let deps: Vec<Value> = meta["deps"]
				.as_array()
				.unwrap()
				.iter()
				.map(|d| {
					let mut dep = json!({
						"name": d["name"], "req": d["version_req"], "features": d["features"],
						"optional": d["optional"], "default_features": d["default_features"],
						"target": d["target"], "kind": d["kind"],
					});
					if let Some(explicit) = d["explicit_name_in_toml"].as_str() {
						dep["package"] = d["name"].clone();
						dep["name"] = explicit.into();
					}
					dep
				})
				.collect();
			let (name, vers) = (meta["name"].as_str().unwrap(), meta["vers"].as_str().unwrap());
			add_to_index(
				&state.index,
				&state.dl,
				json!({"name": name, "vers": vers, "deps": deps, "features": meta["features"]}),
				bytes,
			);
			let token = if auth == FIRST_TOKEN { "first" } else { "trusted" };
			log(&state, format!("publish {name} {vers} {token}"));
			ok(json!({"warnings": {"invalid_categories": [], "invalid_badges": [], "other": []}}))
		}
		("GET", "/oidc") => {
			assert_eq!(auth, "Bearer bearer");
			assert!(query.contains("api-version=2.0&audience=127.0.0.1"), "{query}");
			ok(json!({"value": state.jwt()}))
		}
		("POST", "/api/v1/trusted_publishing/tokens") => {
			if state.refuse_exchange {
				return (
					400,
					json!({"errors": [{"detail": "no trusted publisher"}]})
						.to_string()
						.into_bytes(),
				);
			}
			let request: Value = serde_json::from_slice(body).unwrap();
			assert_eq!(request, json!({"jwt": state.jwt()}));
			state.issued += 1;
			let token = format!("trusted-{}", state.issued);
			state.tokens.insert(token.clone());
			ok(json!({"token": token}))
		}
		("DELETE", "/api/v1/trusted_publishing/tokens") => {
			let token = auth.strip_prefix("Bearer ").unwrap().to_string();
			assert!(state.tokens.remove(&token), "revoking unknown token {token}");
			(204, Vec::new())
		}
		("GET", p) if p.starts_with("/repos/o/r/releases/tags/") => {
			assert_eq!(auth, "Bearer gh");
			match state.releases.get(&p["/repos/o/r/releases/tags/".len()..]) {
				Some(release) => ok(release.clone()),
				None => (404, Vec::new()),
			}
		}
		("POST", "/repos/o/r/releases/generate-notes") => {
			let request: Value = serde_json::from_slice(body).unwrap();
			ok(
				json!({"name": request["tag_name"], "body": format!("changes since {}", request["previous_tag_name"].as_str().unwrap())}),
			)
		}
		("GET", "/users/release[bot]") => ok(json!({"login": "release[bot]", "id": 7})),
		("GET", "/repos/o/r/pulls") => {
			let query: BTreeMap<String, String> = query
				.split('&')
				.filter_map(|pair| pair.split_once('='))
				.map(|(k, v)| (k.to_string(), decode(v)))
				.collect();
			if query["page"] != "1" {
				return ok(json!([]));
			}
			// Snapshot the bare origin once per response, only for matching open pulls.
			let origin = state.origin.clone();
			let heads = std::cell::LazyCell::new(|| {
				let format = "--format=%(refname:strip=2) %(objectname)";
				git_in(&origin, &["for-each-ref", format, "refs/heads/"])
					.lines()
					.map(|line| {
						let (name, sha) = line.split_once(' ').unwrap();
						(name.to_owned(), sha.to_owned())
					})
					.collect::<BTreeMap<_, _>>()
			});
			let pulls: Vec<Value> = state
				.pulls
				.iter_mut()
				.filter(|p| p["state"] == query["state"].as_str() && p["base"]["ref"] == query["base"].as_str())
				.filter(|p| {
					query.get("head").is_none_or(|head| {
						let (owner, name) = head.split_once(':').unwrap();
						p["head"]["repo"]["full_name"] == format!("{owner}/r") && p["head"]["ref"] == name
					})
				})
				.map(|p| {
					// An open pull request's head follows its branch.
					if p["state"] == "open" && p["head"]["repo"]["full_name"] == "o/r" {
						p["head"]["sha"] = heads[p["head"]["ref"].as_str().unwrap()].clone().into();
					}
					p.clone()
				})
				.collect();
			ok(json!(pulls))
		}
		("POST", "/repos/o/r/pulls") => {
			assert_eq!(auth, "Bearer gh");
			let request: Value = serde_json::from_slice(body).unwrap();
			let number = state.pulls.len() + 1;
			let head = request["head"].as_str().unwrap();
			let pull = json!({
				"number": number, "node_id": format!("PR_{number}"), "state": "open",
				"title": request["title"], "body": request["body"],
				"user": {"login": "release[bot]"},
				"head": {"ref": head, "sha": branch_sha(&state.origin, head), "repo": {"full_name": "o/r"}},
				"base": {"ref": request["base"]},
				"merged_at": null, "merge_commit_sha": null, "auto_merge": null,
			});
			log(&state, format!("open #{number} {head}"));
			state.pulls.push(pull.clone());
			(201, pull.to_string().into_bytes())
		}
		("PATCH", p) if p.starts_with("/repos/o/r/pulls/") => {
			let number: usize = p["/repos/o/r/pulls/".len()..].parse().unwrap();
			let request: Value = serde_json::from_slice(body).unwrap();
			let event = if request["state"] == "closed" {
				"close"
			} else {
				"refresh"
			};
			log(&state, format!("{event} #{number}"));
			let pull = &mut state.pulls[number - 1];
			assert_eq!(pull["state"], "open");
			for (key, value) in request.as_object().unwrap() {
				pull[key] = value.clone();
			}
			ok(pull.clone())
		}
		("GET", "/repos/o/r/rules/branches/main") => ok(state.rules.clone()),
		("GET", "/repos/o/r") => {
			ok(json!({"allow_merge_commit": true, "allow_squash_merge": true, "allow_rebase_merge": false}))
		}
		("POST", "/graphql") => {
			let request: Value = serde_json::from_slice(body).unwrap();
			let query = request["query"].as_str().unwrap();
			let id = &request["variables"]["id"];
			let number = state.pulls.iter().position(|p| p["node_id"] == *id).unwrap() + 1;
			let pull = &mut state.pulls[number - 1];
			if query.contains("mergeStateStatus") {
				let node = json!({
					"isInMergeQueue": pull["in_queue"] == true,
					"autoMergeRequest": pull["auto_merge"],
					"mergeStateStatus": pull["merge_state"].as_str().unwrap_or("BLOCKED"),
				});
				return ok(json!({"data": {"node": node}}));
			}
			let event = if query.contains("enablePullRequestAutoMerge") {
				// GitHub refuses auto-merge on a pull request that can merge now.
				if pull["merge_state"] == "CLEAN" {
					return ok(json!({"errors": [{"message": "Pull request is in clean status"}]}));
				}
				let method = request["variables"]["method"].clone();
				pull["auto_merge"] = json!({"merge_method": method});
				format!("auto-merge #{number} {}", method.as_str().unwrap())
			} else {
				assert!(query.contains("enqueuePullRequest"), "{query}");
				pull["in_queue"] = true.into();
				format!("enqueue #{number}")
			};
			log(&state, event);
			ok(json!({"data": {}}))
		}
		("GET", "/api/v1/trusted_publishing/github_configs") => {
			assert_eq!(auth, FIRST_TOKEN);
			let name = query.strip_prefix("crate=").unwrap();
			ok(json!({"github_configs": state.trust.get(name).cloned().unwrap_or_default()}))
		}
		("POST", "/api/v1/trusted_publishing/github_configs") => {
			assert_eq!(auth, FIRST_TOKEN);
			let request: Value = serde_json::from_slice(body).unwrap();
			let config = request["github_config"].clone();
			let name = config["crate"].as_str().unwrap().to_string();
			let mut event = format!("trust {name} {}", config["workflow_filename"].as_str().unwrap());
			if let Some(environment) = config["environment"].as_str() {
				event = format!("{event} in {environment}");
			}
			log(&state, event);
			state.trust.entry(name).or_default().push(config.clone());
			ok(json!({"github_config": config}))
		}
		("POST", "/repos/o/r/releases") => {
			let request: Value = serde_json::from_slice(body).unwrap();
			let tag = request["tag_name"].as_str().unwrap().to_string();
			log(&state, format!("release {tag}"));
			state.releases.insert(tag, request.clone());
			(201, request.to_string().into_bytes())
		}
		_ => (404, Vec::new()),
	}
}

#[test]
fn publishes_in_dependency_order_tagging_only_after_the_index_shows_each() {
	let fixture = Fixture::chain();
	let mock = Mock::start(&fixture);
	let head = fixture.git(&["rev-parse", "HEAD"]).trim().to_string();

	// First releases need CARGO_REGISTRY_TOKEN, since Trusted Publishing needs the crate to exist.
	mock.publish(&fixture, &[], &[("CARGO_REGISTRY_TOKEN", FIRST_TOKEN)])
		.unwrap();
	assert_eq!(
		fixture.events(),
		[
			"publish alpha 0.1.0 first",
			"tag alpha-v0.1.0",
			"trust alpha release.yml",
			"release alpha-v0.1.0",
			"publish beta 0.1.0 first",
			"tag beta-v0.1.0",
			"trust beta release.yml",
			"release beta-v0.1.0",
			"publish gamma 0.1.0 first",
			"tag gamma-v0.1.0",
			"trust gamma release.yml",
			"release gamma-v0.1.0",
		]
	);
	let tags = fixture.remote_tags();
	assert!(
		["alpha-v0.1.0", "beta-v0.1.0", "gamma-v0.1.0"]
			.iter()
			.all(|t| tags[*t] == head)
	);
	assert_eq!(
		mock.state.lock().unwrap().releases["alpha-v0.1.0"],
		json!({
			"tag_name": "alpha-v0.1.0",
			"name": "alpha-v0.1.0",
			"prerelease": false,
			"make_latest": "false",
			"generate_release_notes": true,
		})
	);

	// A patch release goes through Trusted Publishing alone, each token revoked after its upload.
	fixture.edit("alpha/src/lib.rs", "pub fn f() { let _ = 1; }\n");
	fixture.commit("fix(alpha): edge");
	fixture.bump().unwrap();
	let release = fixture.commit("chore: release");
	write(&fixture.log, "");
	let notes = fixture.root.parent().unwrap().join("notes.md");
	write(&notes, "Upgrade notes.\n");
	mock.publish(&fixture, &["--notes", notes.to_str().unwrap()], &[])
		.unwrap();
	assert_eq!(
		fixture.events(),
		[
			"publish alpha 0.1.1 trusted",
			"tag alpha-v0.1.1",
			"release alpha-v0.1.1",
			"publish gamma 0.1.1 trusted",
			"tag gamma-v0.1.1",
			"release gamma-v0.1.1",
		]
	);
	{
		let state = mock.state.lock().unwrap();
		assert_eq!(state.issued, 2);
		assert_eq!(
			state.tokens,
			[FIRST_TOKEN.to_string()].into(),
			"every trusted token was revoked"
		);
		assert_eq!(
			state.releases["alpha-v0.1.1"]["body"],
			"Upgrade notes.\n\nchanges since alpha-v0.1.0"
		);
	}
	assert_eq!(fixture.remote_tags()["gamma-v0.1.1"], release);

	// Everything at the commit is released, so a rerun does nothing.
	let uploads = mock.uploads();
	write(&fixture.log, "");
	mock.publish(&fixture, &[], &[]).unwrap();
	assert_eq!(fixture.events(), Vec::<String>::new());
	assert_eq!(mock.uploads(), uploads);
}

#[test]
fn resumes_a_batch_at_its_own_commit() {
	let fixture = Fixture::chain();
	let mock = Mock::start(&fixture);
	let release = fixture.git(&["rev-parse", "HEAD"]).trim().to_string();

	// The run dies once gamma is on the index but before its tag.
	write(&fixture.reject, "gamma\n");
	let err = mock
		.publish(&fixture, &[], &[("CARGO_REGISTRY_TOKEN", FIRST_TOKEN)])
		.unwrap_err();
	assert!(err.contains("pushing tag gamma-v0.1.0"), "{err}");
	assert!(fixture.listed("gamma").contains("0.1.0"));
	assert!(!fixture.remote_tags().contains_key("gamma-v0.1.0"));
	assert!(!mock.state.lock().unwrap().releases.contains_key("gamma-v0.1.0"));
	write(&fixture.reject, "");

	// `stable` moves on; resuming there would tag the wrong commit, so it refuses.
	fixture.edit("internal/src/lib.rs", "pub fn later() {}\n");
	let later = fixture.commit("chore: later");
	let uploads = mock.uploads();
	let err = mock.publish(&fixture, &[], &[]).unwrap_err();
	assert!(err.contains(&format!("published from {release}, not {later}")), "{err}");

	// A recorded batch naming gamma refuses the commit it was not published from.
	let err = mock.publish(&fixture, &["gamma@0.1.0"], &[]).unwrap_err();
	assert!(
		err.contains(&format!(
			"gamma-v0.1.0 is in the batch, but was published from {release}"
		)),
		"{err}"
	);

	// Resuming at the release commit, from a worktree, tags and releases gamma without uploading,
	// and accepts a local annotated tag already on that commit.
	fixture.git(&["tag", "-a", "-m", "by hand", "gamma-v0.1.0", &release]);
	write(&fixture.log, "");
	let token = [("CARGO_REGISTRY_TOKEN", FIRST_TOKEN)];
	mock.publish(&fixture, &["--commit", &release], &token).unwrap();
	assert_eq!(
		fixture.events(),
		["tag gamma-v0.1.0", "trust gamma release.yml", "release gamma-v0.1.0"]
	);
	assert_eq!(fixture.remote_tags()["gamma-v0.1.0"], release);
	assert_eq!(mock.uploads(), uploads);
	assert_eq!(fixture.git(&["worktree", "list"]).lines().count(), 1);

	// A lost GitHub Release is all a later rerun redoes.
	mock.state.lock().unwrap().releases.remove("beta-v0.1.0");
	write(&fixture.log, "");
	mock.publish(&fixture, &["--commit", &release, "beta@0.1.0"], &token)
		.unwrap();
	assert_eq!(fixture.events(), ["release beta-v0.1.0"]);
	assert_eq!(mock.uploads(), uploads);
}

#[test]
fn a_refused_token_uploads_and_tags_nothing() {
	let fixture = Fixture::chain();
	let mock = Mock::start(&fixture);
	// OIDC alone cannot publish a crate's first version.
	let err = mock.publish(&fixture, &[], &[]).unwrap_err();
	assert!(
		err.contains("alpha-v0.1.0, a crate's first version, needs CARGO_REGISTRY_TOKEN"),
		"{err}"
	);
	assert_eq!(mock.uploads(), 0);
	mock.publish(&fixture, &[], &[("CARGO_REGISTRY_TOKEN", FIRST_TOKEN)])
		.unwrap();
	fixture.edit("alpha/src/lib.rs", "pub fn f() { let _ = 1; }\n");
	fixture.commit("fix(alpha): edge");
	fixture.bump().unwrap();
	fixture.commit("chore: release");
	let (uploads, tags) = (mock.uploads(), fixture.remote_tags());
	write(&fixture.log, "");

	// A long-lived token never publishes a crate that already exists.
	let mut env = mock.env();
	env.retain(|(k, _)| !k.starts_with("ACTIONS_"));
	let env: Vec<(&str, &str)> = env.iter().map(|(k, v)| (k.as_str(), v.as_str())).collect();
	let mut all = env.clone();
	all.push(("CARGO_REGISTRY_TOKEN", FIRST_TOKEN));
	let err = fixture
		.run(&["publish"], &format!("{}/index/", mock.url), &all)
		.unwrap_err();
	assert!(
		err.contains("publishing alpha-v0.1.1 needs GitHub Actions OIDC"),
		"{err}"
	);

	mock.state.lock().unwrap().refuse_exchange = true;
	let err = mock.publish(&fixture, &[], &[]).unwrap_err();
	assert!(err.contains("no trusted publisher"), "{err}");
	assert_eq!(mock.uploads(), uploads);
	assert_eq!(fixture.remote_tags(), tags);
	assert_eq!(fixture.events(), Vec::<String>::new());
}

#[test]
fn a_first_release_registers_its_trusted_publisher_in_the_jobs_environment() {
	let fixture = Fixture::chain();
	let mock = Mock::start(&fixture);
	let release = fixture.git(&["rev-parse", "HEAD"]).trim().to_string();
	let trusted = |environment: Value| json!({"repository_owner": "o", "repository_name": "r", "workflow_filename": "release.yml", "environment": environment});
	{
		let mut state = mock.state.lock().unwrap();
		state.environment = Some("publish".into());
		// alpha trusts the workflow in any environment, which is not this job's exactly.
		state.trust.insert("alpha".into(), vec![trusted(Value::Null)]);
		state.trust.insert("beta".into(), vec![trusted("publish".into())]);
	}
	let token = ("CARGO_REGISTRY_TOKEN", FIRST_TOKEN);

	// Without the workflow to trust, nothing uploads.
	let mut env = mock.env();
	env.retain(|(k, _)| k != "GITHUB_WORKFLOW_REF");
	let mut env: Vec<(&str, &str)> = env.iter().map(|(k, v)| (k.as_str(), v.as_str())).collect();
	env.push(token);
	let err = fixture
		.run(&["publish"], &format!("{}/index/", mock.url), &env)
		.unwrap_err();
	assert!(
		err.contains(
			"registering alpha-v0.1.0's trusted publisher, as a crate's first release, needs GITHUB_WORKFLOW_REF"
		),
		"{err}"
	);
	assert_eq!(mock.uploads(), 0);

	// A hand run that dies before gamma's tag registers each crate it released.
	write(&fixture.reject, "gamma\n");
	mock.publish(&fixture, &[], &[token]).unwrap_err();
	write(&fixture.reject, "");
	assert_eq!(
		fixture.events(),
		[
			"publish alpha 0.1.0 first",
			"tag alpha-v0.1.0",
			"trust alpha release.yml in publish",
			"release alpha-v0.1.0",
			"publish beta 0.1.0 first",
			"tag beta-v0.1.0",
			"release beta-v0.1.0",
			"publish gamma 0.1.0 first",
		]
	);

	// Resuming by hand registers gamma, already uploaded, before its GitHub Release.
	write(&fixture.log, "");
	mock.publish(&fixture, &["--commit", &release], &[token]).unwrap();
	assert_eq!(
		fixture.events(),
		[
			"tag gamma-v0.1.0",
			"trust gamma release.yml in publish",
			"release gamma-v0.1.0"
		]
	);
	let state = mock.state.lock().unwrap();
	assert_eq!(state.trust["alpha"].len(), 2);
	assert_eq!(state.trust["beta"].len(), 1);
	assert_eq!(state.trust["gamma"][0]["environment"], "publish");
}

#[test]
fn refuses_a_release_tag_on_another_commit() {
	let fixture = Fixture::chain();
	let mock = Mock::start(&fixture);
	let first = fixture.git(&["rev-parse", "HEAD"]).trim().to_string();
	// A stray tag, pushed past the origin's index check.
	let hook = fixture.origin.join("hooks/pre-receive");
	std::fs::rename(&hook, hook.with_extension("off")).unwrap();
	fixture.git(&["push", "-q", "origin", &format!("{first}:refs/tags/beta-v0.1.0")]);
	std::fs::rename(hook.with_extension("off"), &hook).unwrap();
	fixture.edit("beta/src/lib.rs", "pub fn f() { let _ = 3; }\n");
	let head = fixture.commit("fix(beta): after the stray tag");
	let err = mock
		.publish(&fixture, &[], &[("CARGO_REGISTRY_TOKEN", FIRST_TOKEN)])
		.unwrap_err();
	assert!(
		err.contains(&format!(
			"tag beta-v0.1.0 points at {first}, not the release commit {head}"
		)),
		"{err}"
	);
	assert_eq!(mock.uploads(), 0);
	assert_eq!(fixture.events(), Vec::<String>::new());
}

#[test]
fn a_stale_local_tag_refuses_before_any_upload() {
	let fixture = Fixture::chain();
	let mock = Mock::start(&fixture);
	let first = fixture.git(&["rev-parse", "HEAD"]).trim().to_string();
	fixture.edit("gamma/src/lib.rs", "pub fn f() { let _ = 3; }\n");
	let head = fixture.commit("fix(gamma): later");
	// gamma publishes last, so a check at its turn would follow alpha's and beta's uploads.
	fixture.git(&["tag", "gamma-v0.1.0", &first]);
	let err = mock
		.publish(&fixture, &[], &[("CARGO_REGISTRY_TOKEN", FIRST_TOKEN)])
		.unwrap_err();
	assert!(
		err.contains(&format!(
			"local tag gamma-v0.1.0 points at {first}, not the release commit {head}"
		)),
		"{err}"
	);
	assert_eq!(mock.uploads(), 0);
	assert_eq!(fixture.events(), Vec::<String>::new());
}

#[test]
fn skips_an_untagged_version_from_outside_the_release_history() {
	let fixture = Fixture::chain();
	let mock = Mock::start(&fixture);
	let main = fixture.git(&["rev-parse", "HEAD"]).trim().to_string();
	// A side branch publishes everything; gamma's tag never lands.
	fixture.git(&["checkout", "-q", "-b", "side"]);
	fixture.edit("internal/src/lib.rs", "pub fn side() {}\n");
	let side = fixture.commit("chore: side");
	write(&fixture.reject, "gamma\n");
	mock.publish(&fixture, &[], &[("CARGO_REGISTRY_TOKEN", FIRST_TOKEN)])
		.unwrap_err();
	write(&fixture.reject, "");
	assert!(fixture.listed("gamma").contains("0.1.0"));
	fixture.git(&["checkout", "-q", "main"]);
	assert_eq!(fixture.git(&["rev-parse", "HEAD"]).trim(), main);

	// From main, side is no ancestor, so gamma is skipped rather than blocking the run.
	let uploads = mock.uploads();
	write(&fixture.log, "");
	mock.publish(&fixture, &[], &[]).unwrap();
	assert_eq!(fixture.events(), Vec::<String>::new());
	assert_eq!(mock.uploads(), uploads);

	// From a later commit on side, it is still this history's unfinished batch.
	fixture.git(&["checkout", "-q", "side"]);
	fixture.edit("internal/src/lib.rs", "pub fn later() {}\n");
	fixture.commit("chore: later");
	let err = mock.publish(&fixture, &[], &[]).unwrap_err();
	assert!(err.contains(&format!("publish --commit {side}")), "{err}");
}

/// Read the pushed record directly from the bare origin, without a fetch per unit.
fn record(fixture: &Fixture, slug: &str) -> Value {
	let path = format!("refs/heads/release-pr/main/{slug}:.rust2-release/{slug}.json");
	serde_json::from_str(&git_in(&fixture.origin, &["show", &path])).unwrap()
}

/// How the merge queue lands a pull request.
#[derive(Clone, Copy)]
enum Landing {
	Squash,
	Merge,
}

impl Mock {
	fn pull(&self, number: usize) -> Value {
		self.state.lock().unwrap().pulls[number - 1].clone()
	}

	/// Each pull request's number, branch, and state.
	fn pulls(&self) -> Vec<(u64, String, String)> {
		let state = self.state.lock().unwrap();
		state
			.pulls
			.iter()
			.map(|p| {
				(
					p["number"].as_u64().unwrap(),
					p["head"]["ref"].as_str().unwrap().to_string(),
					p["state"].as_str().unwrap().to_string(),
				)
			})
			.collect()
	}

	/// Record a pull request from `head`, by `user`, that landed `sha` on `main`.
	fn merged(&self, head: &str, user: &str, sha: &str) {
		let mut state = self.state.lock().unwrap();
		let number = state.pulls.len() + 1;
		state.pulls.push(json!({
			"number": number, "node_id": format!("PR_{number}"), "state": "closed",
			"user": {"login": user},
			"head": {"ref": head, "sha": sha, "repo": {"full_name": "o/r"}},
			"base": {"ref": "main"},
			"merged_at": "2026-12-07T00:00:00Z", "merge_commit_sha": sha, "auto_merge": null,
		}));
	}

	/// Land pull request `number` on the origin's `main` as the merge queue would, and return the
	/// commit it landed.
	fn land(&self, fixture: &Fixture, number: usize, landing: Landing) -> String {
		// The fixture lands every update to main from this checkout.
		let pr = self.pull(number);
		let head = pr["head"]["ref"].as_str().unwrap();
		let tip = branch_sha(&fixture.origin, head);
		let title = pr["title"].as_str().unwrap();
		let sha = match landing {
			Landing::Squash => {
				fixture.git(&["merge", "-q", "--squash", &tip]);
				fixture.commit(&format!("{title} (#{number})"))
			}
			Landing::Merge => {
				let message = format!("Merge pull request #{number} from o/{head}\n\n{title}");
				fixture.git(&["merge", "-q", "--no-ff", "-m", &message, &tip]);
				fixture.git(&["push", "-q", "origin", "main"]);
				fixture.git(&["rev-parse", "HEAD"]).trim().to_string()
			}
		};
		let mut state = self.state.lock().unwrap();
		let pr = &mut state.pulls[number - 1];
		pr["state"] = "closed".into();
		pr["merged_at"] = "2026-12-07T00:00:00Z".into();
		pr["merge_commit_sha"] = sha.clone().into();
		sha
	}

	/// `verify` at the checkout's `HEAD`.
	fn verify(&self, fixture: &Fixture) -> Result<String, String> {
		let env = [("CARGO_NET_OFFLINE", "true")];
		fixture.run(&["verify"], fixture.index.to_str().unwrap(), &env)
	}

	/// The body of `tag`'s GitHub Release.
	fn notes(&self, tag: &str) -> String {
		self.state.lock().unwrap().releases[tag]["body"]
			.as_str()
			.unwrap()
			.to_string()
	}
}

/// Independent `alpha`, `bravo`, and `charlie`, `echo` depending on `charlie`, all published,
/// and `delta`, not yet publishable.
fn mixed() -> Fixture {
	let fixture = Fixture::new(
		"",
		&[
			("alpha", "version = \"0.1.0\"", ""),
			("bravo", "version = \"0.1.0\"", ""),
			("charlie", "version = \"0.1.0\"", ""),
			("delta", "version = \"0.1.0\"", "publish = false\n"),
			(
				"echo",
				"version = \"0.1.0\"",
				"\n[dependencies]\ncharlie = { path = \"../charlie\", version = \"0.1\" }\n",
			),
		],
	);
	fixture.publish_by_hand();
	fixture
}

#[test]
fn run_checks_once_for_all_ready_units_even_when_current() {
	let fixture = Fixture::new(
		r#"
[workspace.metadata.release]
check = ["sh", "-eu", "-c", '''
test "$CARGO_TARGET_DIR" -ef "$RELEASE_TARGET"
echo check >> "$CHECK_LOG"
printf '%s\n' '[{"package":"charlie","bump":"minor","additions":["Added a binding"]},{"package":"delta","bump":"major","breaks":["Removed a binding"]}]'
''']
post-bump = ["sh", "-eu", "-c", 'test "$CARGO_TARGET_DIR" -ef "$RELEASE_TARGET"']
"#,
		&[
			(
				"alpha",
				"version = \"0.1.0\"",
				"\n[dependencies]\nbeta = { path = \"../beta\", version = \"=0.1.0\" }\n",
			),
			("beta", "version = \"0.1.0\"", ""),
			("charlie", "version = \"0.1.0\"", ""),
			("delta", "version = \"0.1.0\"", ""),
		],
	);
	fixture.publish_by_hand();
	// alpha's bumped pin can be satisfied only by beta from the same unit's staged registry.
	fixture.edit("alpha/src/lib.rs", "pub fn f() { beta::f(); }\n");
	fixture.edit("beta/src/lib.rs", "pub fn f() { let _ = 1; }\n");
	fixture.commit("fix: release alpha and beta together (#12)");

	let mock = Mock::start(&fixture);
	let checks = fixture.root.with_file_name("checks");
	let target = fixture.root.join("target");
	std::fs::create_dir_all(&target).unwrap();
	let env = [
		("CHECK_LOG", checks.to_str().unwrap()),
		("RELEASE_TARGET", target.to_str().unwrap()),
	];
	let opened = [
		"open #1 release-pr/main/additive-charlie",
		"open #2 release-pr/main/breaking-delta",
		"open #3 release-pr/main/fix",
		"auto-merge #3 MERGE",
	];
	for events in [opened.as_slice(), &[]] {
		write(&checks, "");
		write(&fixture.log, "");
		mock.run(&fixture, &env).unwrap();
		assert_eq!(std::fs::read_to_string(&checks).unwrap(), "check\n");
		assert_eq!(fixture.events(), events);
	}
	assert!(target.join("package/rust2-release-staged/beta-0.1.1").is_dir());
	assert_eq!(
		record(&fixture, "fix"),
		json!({"flow": "fix", "crates": [
			{"name": "alpha", "version": "0.1.1", "notes": "- fix: release alpha and beta together (#12)\n"},
			{"name": "beta", "version": "0.1.1", "notes": "- fix: release alpha and beta together (#12)\n"},
		]})
	);
}

#[test]
fn run_opens_one_auto_merged_fix_pr_and_a_gated_pr_per_unit_then_publishes_each_merge() {
	let fixture = mixed();
	// This throwaway history never needs automatic Git maintenance.
	fixture.git(&["config", "maintenance.auto", "false"]);
	fixture.check_api();
	let mock = Mock::start(&fixture);
	// A `release` branch beside the bot's never collides with its `release-pr/` refs.
	fixture.git(&["push", "-q", "origin", "HEAD:refs/heads/release"]);
	// Only the final main tip needs pushing before the first run.
	fixture.edit("alpha/src/lib.rs", "pub fn f() { let _ = 1; }\n");
	fixture.git(&["commit", "-qam", "fix(alpha): edge (#12)"]);
	fixture.edit("bravo/src/lib.rs", "pub fn g() {}\n");
	fixture.git(&["commit", "-qam", "feat(bravo)!: rename (#13)"]);
	fixture.edit("charlie/src/lib.rs", "pub fn f() {}\npub fn h() {}\n");
	fixture.git(&["commit", "-qam", "feat(charlie): add h (#14)"]);
	// echo's fix lands through a merge-commit queue, as two commits and their merge.
	fixture.git(&["checkout", "-q", "-b", "topic"]);
	fixture.edit("echo/src/lib.rs", "pub fn f() { let _ = 2; }\n");
	fixture.git(&["commit", "-qam", "wip"]);
	fixture.edit("echo/src/lib.rs", "pub fn f() { let _ = 3; }\n");
	fixture.git(&["commit", "-qam", "more"]);
	fixture.git(&["checkout", "-q", "main"]);
	fixture.git(&[
		"merge",
		"-q",
		"--no-ff",
		"-m",
		"Merge pull request #15 from o/topic\n\nfix(echo): tweak",
		"topic",
	]);
	fixture.edit(
		"delta/Cargo.toml",
		&fixture.read("delta/Cargo.toml").replace("publish = false\n", ""),
	);
	fixture.commit("feat(delta): publish (#16)");

	mock.run(&fixture, &[]).unwrap();
	// echo waits for charlie's additive release, so no pull request carries it yet.
	assert_eq!(
		fixture.events(),
		[
			"open #1 release-pr/main/additive-charlie",
			"open #2 release-pr/main/breaking-bravo",
			"open #3 release-pr/main/fix",
			"auto-merge #3 MERGE",
			"open #4 release-pr/main/new-delta",
		]
	);
	assert_eq!(mock.uploads(), 0);
	let fix = branch_sha(&fixture.origin, "release-pr/main/fix");
	assert_eq!(
		fixture.git(&["rev-parse", &format!("{fix}^")]).trim(),
		branch_sha(&fixture.origin, "main")
	);
	assert_eq!(
		record(&fixture, "fix"),
		json!({"flow": "fix", "crates": [
			{"name": "alpha", "version": "0.1.1", "notes": "- fix(alpha): edge (#12)\n"},
		]})
	);
	assert_eq!(
		fixture.git(&["log", "-1", "--format=%an <%ae>%n%s", &fix]).trim(),
		"release[bot] <7+release[bot]@users.noreply.github.com>\nchore(release): alpha 0.1.1"
	);
	let pr = mock.pull(3);
	assert_eq!(pr["title"], "chore(release): alpha 0.1.1");
	assert!(
		pr["body"]
			.as_str()
			.unwrap()
			.starts_with("- fix(alpha): edge (#12)\n\nRelease unit `fix`")
	);
	let additive = record(&fixture, "additive-charlie");
	assert_eq!(additive["flow"], "additive");
	assert_eq!(additive["crates"][0]["version"], "0.1.1");
	let notes = additive["crates"][0]["notes"].as_str().unwrap();
	assert!(
		notes.starts_with("- feat(charlie): add h (#14)\n\n### Additions\n\n- "),
		"{notes}"
	);
	let breaking = record(&fixture, "breaking-bravo");
	assert_eq!(breaking["crates"][0]["version"], "0.2.0");
	let notes = breaking["crates"][0]["notes"].as_str().unwrap();
	assert!(
		notes.starts_with("- feat(bravo)!: rename (#13)\n\n### Additions\n\n"),
		"{notes}"
	);
	assert!(
		notes.contains("\n### Breaks\n\n- pub fn removed or renamed\n  - function bravo::f"),
		"{notes}"
	);
	assert_eq!(record(&fixture, "new-delta")["crates"][0]["version"], "0.1.0");
	assert!(mock.pull(1)["auto_merge"].is_null());

	// Nothing moved, so a rerun leaves every pull request as it is.
	let heads: Vec<String> = (1..=4).map(|n| mock.pull(n)["head"]["sha"].to_string()).collect();
	write(&fixture.log, "");
	mock.run(&fixture, &[]).unwrap();
	assert_eq!(fixture.events(), Vec::<String>::new());

	// With auto-merge turned off once its checks passed, the fix joins the merge queue directly.
	{
		let mut state = mock.state.lock().unwrap();
		state.pulls[2]["auto_merge"] = Value::Null;
		state.pulls[2]["merge_state"] = "CLEAN".into();
	}
	mock.run(&fixture, &[]).unwrap();
	assert_eq!(fixture.events(), ["enqueue #3"]);

	// Landing the fix publishes only alpha, with its own notes, and leaves the gated pull
	// requests, still current, untouched.
	let landed = mock.land(&fixture, 3, Landing::Squash);
	write(&fixture.log, "");
	mock.run(&fixture, &[]).unwrap();
	assert_eq!(
		fixture.events(),
		[
			"publish alpha 0.1.1 trusted",
			"tag alpha-v0.1.1",
			"release alpha-v0.1.1"
		]
	);
	assert_eq!(fixture.remote_tags()["alpha-v0.1.1"], landed);
	assert_eq!(mock.notes("alpha-v0.1.1"), "- fix(alpha): edge (#12)");
	for n in [1, 2, 4] {
		assert_eq!(mock.pull(n)["head"]["sha"].to_string(), heads[n - 1]);
	}

	// A change to bravo refreshes only its unit's pull request.
	fixture.edit("bravo/src/lib.rs", "pub fn g() {}\npub fn i() {}\n");
	fixture.commit("feat(bravo): add i (#17)");
	write(&fixture.log, "");
	mock.run(&fixture, &[]).unwrap();
	assert_eq!(fixture.events(), ["refresh #2"]);
	let breaking = record(&fixture, "breaking-bravo");
	assert!(
		breaking["crates"][0]["notes"]
			.as_str()
			.unwrap()
			.starts_with("- feat(bravo): add i (#17)\n- feat(bravo)!: rename (#13)\n")
	);
	assert_eq!(mock.pull(1)["head"]["sha"].to_string(), heads[0]);

	// Landing charlie's addition by merge commit publishes it at the merge, unblocking echo's fix.
	let landed = mock.land(&fixture, 1, Landing::Merge);
	write(&fixture.log, "");
	mock.run(&fixture, &[]).unwrap();
	assert_eq!(
		fixture.events(),
		[
			"publish charlie 0.1.1 trusted",
			"tag charlie-v0.1.1",
			"release charlie-v0.1.1",
			"open #5 release-pr/main/fix",
			"auto-merge #5 MERGE",
		]
	);
	assert_eq!(fixture.remote_tags()["charlie-v0.1.1"], landed);
	assert!(
		mock.notes("charlie-v0.1.1")
			.starts_with("- feat(charlie): add h (#14)\n\n### Additions")
	);
	// One line for the merged pull request, not one per commit it merged.
	let fix = record(&fixture, "fix");
	assert_eq!(
		fix["crates"],
		json!([{"name": "echo", "version": "0.1.1", "notes": "- fix(echo): tweak (#15)\n"}])
	);

	// A unit that disappears closes its pull request and deletes its branch.
	fixture.edit(
		"delta/Cargo.toml",
		&format!("{}publish = false\n", fixture.read("delta/Cargo.toml")),
	);
	fixture.commit("chore(delta): hold back");
	write(&fixture.log, "");
	mock.run(&fixture, &[]).unwrap();
	assert_eq!(fixture.events(), ["close #4"]);
	assert_eq!(
		fixture.git(&["ls-remote", "origin", "refs/heads/release-pr/main/new-delta"]),
		""
	);
	assert_eq!(
		mock.pulls(),
		[
			(1, "release-pr/main/additive-charlie".into(), "closed".into()),
			(2, "release-pr/main/breaking-bravo".into(), "open".into()),
			(3, "release-pr/main/fix".into(), "closed".into()),
			(4, "release-pr/main/new-delta".into(), "closed".into()),
			(5, "release-pr/main/fix".into(), "open".into()),
		]
	);
}

#[test]
fn verify_passes_a_fresh_release_and_refuses_a_stale_or_forged_one() {
	let fixture = Fixture::chain();
	fixture.check_api();
	let mock = Mock::start(&fixture);
	fixture.publish_by_hand();
	fixture.edit("alpha/src/lib.rs", "pub fn f() { let _ = 1; }\n");
	fixture.commit("fix(alpha): edge (#12)");
	mock.run(&fixture, &[]).unwrap();
	let release = branch_sha(&fixture.origin, "release-pr/main/fix");
	let main = branch_sha(&fixture.origin, "main");

	// The merge queue's merge of the pull request into main.
	let queue = |base: &str, head: &str| {
		fixture.git(&["checkout", "-q", "--detach", base]);
		fixture.git(&["merge", "-q", "--no-ff", "-m", "queue", head]);
	};
	queue(&main, &release);
	mock.verify(&fixture).unwrap();
	// A merge that changes no record releases nothing.
	fixture.git(&["checkout", "-q", "--detach", &main]);
	fixture.edit("docs.txt", "more\n");
	fixture.git(&["commit", "-qam", "docs"]);
	let docs = fixture.git(&["rev-parse", "HEAD"]).trim().to_string();
	queue(&main, &docs);
	mock.verify(&fixture).unwrap();
	// Nor does one carrying another branch's record of published versions, as a back-merge does.
	fixture.git(&["checkout", "-q", "--detach", &main]);
	fixture.edit(
		".rust2-release/breaking-beta.json",
		&json!({"flow": "breaking", "crates": [{"name": "beta", "version": "0.1.0", "notes": ""}]}).to_string(),
	);
	fixture.git(&["add", "-A"]);
	fixture.git(&["commit", "-qm", "Merge release into main"]);
	let back = fixture.git(&["rev-parse", "HEAD"]).trim().to_string();
	queue(&main, &back);
	mock.verify(&fixture).unwrap();

	// Another change to alpha on main makes the release stale.
	fixture.git(&["checkout", "-q", "main"]);
	fixture.edit("alpha/src/lib.rs", "pub fn f() { let _ = 2; }\n");
	let moved = fixture.commit("fix(alpha): again (#13)");
	queue(&moved, &release);
	let err = mock.verify(&fixture).unwrap_err();
	assert!(err.contains("is not a fresh release of it"), "{err}");
	assert!(err.contains(".rust2-release/fix.json"), "{err}");

	// A hand-made release that patches a breaking change is refused.
	fixture.git(&["checkout", "-q", "--detach", &moved]);
	fixture.edit("alpha/src/lib.rs", "pub fn g() {}\n");
	fixture.git(&["commit", "-qam", "refactor(alpha): rename"]);
	let base = fixture.git(&["rev-parse", "HEAD"]).trim().to_string();
	fixture.edit(
		"alpha/Cargo.toml",
		&fixture.read("alpha/Cargo.toml").replace("0.1.0", "0.1.1"),
	);
	fixture.edit(
		".rust2-release/fix.json",
		&json!({"flow": "fix", "crates": [{"name": "alpha", "version": "0.1.1", "notes": ""}]}).to_string(),
	);
	fixture.git(&["add", "-A"]);
	fixture.git(&["commit", "-qm", "chore(release): alpha 0.1.1"]);
	let forged = fixture.git(&["rev-parse", "HEAD"]).trim().to_string();
	queue(&base, &forged);
	let err = mock.verify(&fixture).unwrap_err();
	assert!(err.contains("no unblocked release unit named \"fix\""), "{err}");
	fixture.git(&["checkout", "-q", "main"]);
}

#[test]
fn run_publishes_a_first_release_once_its_pull_request_lands() {
	let fixture = Fixture::chain();
	let mock = Mock::start(&fixture);
	mock.state.lock().unwrap().environment = Some("publish".into());
	mock.run(&fixture, &[]).unwrap();
	assert_eq!(fixture.events(), ["open #1 release-pr/main/new-alpha"]);
	let landed = mock.land(&fixture, 1, Landing::Squash);
	write(&fixture.log, "");

	// Never published, so alpha uploads with the token, then registers its trusted publisher in
	// the job's environment; beta and gamma, which waited on it, get their own pull requests.
	mock.run(&fixture, &[("CARGO_REGISTRY_TOKEN", FIRST_TOKEN)]).unwrap();
	assert_eq!(
		fixture.events(),
		[
			"publish alpha 0.1.0 first",
			"tag alpha-v0.1.0",
			"trust alpha release.yml in publish",
			"release alpha-v0.1.0",
			"open #2 release-pr/main/new-beta",
			"open #3 release-pr/main/new-gamma",
		]
	);
	assert_eq!(fixture.remote_tags()["alpha-v0.1.0"], landed);
	let landed = mock.land(&fixture, 2, Landing::Squash);
	write(&fixture.log, "");
	mock.run(&fixture, &[("CARGO_REGISTRY_TOKEN", FIRST_TOKEN)]).unwrap();
	assert_eq!(
		fixture.events(),
		[
			"publish beta 0.1.0 first",
			"tag beta-v0.1.0",
			"trust beta release.yml in publish",
			"release beta-v0.1.0",
		]
	);
	assert_eq!(fixture.remote_tags()["beta-v0.1.0"], landed);

	// Finished, so a rerun does nothing, even once the first-publish token is revoked.
	write(&fixture.log, "");
	mock.run(&fixture, &[]).unwrap();
	assert_eq!(fixture.events(), Vec::<String>::new());
}

#[test]
fn run_trusts_only_the_bots_merged_release_pull_requests() {
	let fixture = Fixture::chain();
	let mock = Mock::start(&fixture);
	fixture.publish_by_hand();
	let record = json!({"flow": "fix", "crates": [{"name": "alpha", "version": "0.1.1", "notes": "forged"}]});
	fixture.edit("alpha/src/lib.rs", "pub fn f() { let _ = 1; }\n");
	fixture.commit("fix(alpha): edge");
	fixture.bump().unwrap();
	fixture.edit(".rust2-release/fix.json", &record.to_string());
	// Pushed directly as the bot, through no pull request.
	fixture.git(&["add", "-A"]);
	fixture.git(&[
		"-c",
		"user.name=release[bot]",
		"-c",
		"user.email=7+release[bot]@users.noreply.github.com",
		"commit",
		"-q",
		"-m",
		"chore(release): alpha 0.1.1",
	]);
	fixture.git(&["push", "-q", "origin", "main"]);
	// Landed through a promotion from another branch, and a release branch's pull request opened
	// by someone else.
	fixture.edit(".rust2-release/fix.json", &format!("{record}\n"));
	let promoted = fixture.commit("chore: promote main (#20)");
	mock.merged("main", "release[bot]", &promoted);
	fixture.edit(".rust2-release/fix.json", &format!("{record}\n\n"));
	let human = fixture.commit("chore(release): alpha 0.1.1 (#21)");
	mock.merged("release-pr/main/fix", "someone", &human);

	write(&fixture.log, "");
	let err = mock.run_stderr(&fixture);
	assert!(err.contains("by someone, not release[bot]"), "{err}");
	assert!(
		err.contains("no pull request from release-pr/main/fix into main landed"),
		"{err}"
	);
	// Nothing was published from a record; the plan from HEAD opened a release pull request.
	assert_eq!(fixture.events(), ["open #3 release-pr/main/fix", "auto-merge #3 MERGE"]);
	assert_eq!(mock.uploads(), 0);
}

#[test]
fn run_refuses_a_merged_release_that_a_fresh_plan_does_not_make() {
	let fixture = Fixture::chain();
	fixture.check_api();
	let mock = Mock::start(&fixture);
	fixture.publish_by_hand();
	fixture.edit("alpha/src/lib.rs", "pub fn f() { let _ = 1; }\n");
	fixture.commit("fix(alpha): edge");
	fixture.bump().unwrap();
	// The bot's own release pull request, but its patch release hides a break.
	fixture.edit("alpha/src/lib.rs", "pub fn g() {}\n");
	fixture.edit(
		".rust2-release/fix.json",
		&json!({"flow": "fix", "crates": [{"name": "alpha", "version": "0.1.1", "notes": ""}]}).to_string(),
	);
	let landed = fixture.commit("chore(release): alpha 0.1.1 (#1)");
	mock.merged("release-pr/main/fix", "release[bot]", &landed);

	let err = mock.run_stderr(&fixture);
	assert!(
		err.contains("records alpha 0.1.1, but a fresh plan there releases 0.2.0"),
		"{err}"
	);
	assert_eq!(mock.uploads(), 0);
}

#[test]
fn run_resumes_a_landed_release_at_its_own_commit_after_the_branch_moves() {
	let fixture = Fixture::chain();
	let mock = Mock::start(&fixture);
	fixture.publish_by_hand();
	fixture.edit("alpha/src/lib.rs", "pub fn f() { let _ = 1; }\n");
	fixture.commit("fix(alpha): edge (#12)");
	mock.run(&fixture, &[]).unwrap();
	let landed = mock.land(&fixture, 1, Landing::Merge);
	// gamma uploads, but its tag never lands.
	write(&fixture.reject, "gamma\n");
	let err = mock.run(&fixture, &[]).unwrap_err();
	assert!(err.contains("pushing tag gamma-v0.1.1"), "{err}");
	write(&fixture.reject, "");
	fixture.edit("internal/src/lib.rs", "pub fn later() {}\n");
	fixture.commit("chore: later");

	write(&fixture.log, "");
	let uploads = mock.uploads();
	mock.run(&fixture, &[]).unwrap();
	assert_eq!(fixture.events(), ["tag gamma-v0.1.1", "release gamma-v0.1.1"]);
	assert_eq!(fixture.remote_tags()["gamma-v0.1.1"], landed);
	assert_eq!(mock.uploads(), uploads);
}

#[test]
fn run_dry_run_changes_nothing() {
	let fixture = Fixture::chain();
	let mock = Mock::start(&fixture);
	fixture.publish_by_hand();
	fixture.edit("alpha/src/lib.rs", "pub fn f() { let _ = 1; }\n");
	let head = fixture.commit("fix(alpha): edge (#12)");
	let env = mock.env();
	let env: Vec<(&str, &str)> = env.iter().map(|(k, v)| (k.as_str(), v.as_str())).collect();
	fixture
		.run(
			&["run", "--bot", "release[bot]", "--dry-run"],
			&format!("{}/index/", mock.url),
			&env,
		)
		.unwrap();
	assert_eq!(fixture.events(), Vec::<String>::new());
	assert!(mock.pulls().is_empty());
	assert_eq!(fixture.git(&["ls-remote", "origin", "refs/heads/release-pr/*"]), "");
	assert_eq!(branch_sha(&fixture.origin, "main"), head);
}

#[test]
fn a_failing_unit_stops_no_other_and_a_stale_checkout_reconciles_nothing() {
	// Bumping bravo to 0.2.0 fails its post-bump hook; alpha's fix bumps cleanly.
	let fixture = Fixture::new(
		"\n[workspace.metadata.release]\npost-bump = [\"sh\", \"-c\", \"! grep -q 0.2.0 bravo/Cargo.toml\"]\n",
		&[
			("alpha", "version = \"0.1.0\"", ""),
			("bravo", "version = \"0.1.0\"", ""),
		],
	);
	let mock = Mock::start(&fixture);
	fixture.publish_by_hand();
	fixture.edit("alpha/src/lib.rs", "pub fn f() { let _ = 1; }\n");
	fixture.commit("fix(alpha): edge (#12)");
	fixture.edit("bravo/src/lib.rs", "pub fn g() {}\n");
	fixture.commit("feat(bravo)!: rename (#13)");

	// breaking-bravo sorts first, and fails, but the fix still gets its pull request.
	let err = mock.run(&fixture, &[]).unwrap_err();
	assert!(err.contains("release unit breaking-bravo"), "{err}");
	assert_eq!(fixture.events(), ["open #1 release-pr/main/fix", "auto-merge #1 MERGE"]);

	// A rerun of an older push's job, behind the branch, leaves the pull requests to the newer one.
	let behind = fixture.git(&["rev-parse", "HEAD^"]).trim().to_string();
	fixture.git(&["reset", "-q", "--hard", &behind]);
	write(&fixture.log, "");
	mock.run(&fixture, &[]).unwrap();
	assert_eq!(fixture.events(), Vec::<String>::new());
	assert_eq!(mock.pulls().len(), 1);
}

#[test]
fn two_workspaces_in_one_repository_release_apart() {
	// The root workspace holds `alpha`; `inner/`, a workspace of its own as a nightly one is,
	// holds a shared-minor group of the library `driver` and the artifact `tooling` built on it.
	let fixture = Fixture::new("", &[("alpha", "version = \"0.1.0\"", "")]);
	fixture.edit(
		"inner/Cargo.toml",
		"[workspace]\nmembers = [\"driver\", \"tooling\"]\nresolver = \"3\"\n\n[workspace.metadata.release]\ngroups = { drivers = [\"driver\", \"tooling\"] }\n",
	);
	let package = |name: &str, tail: &str| {
		format!(
			"[package]\nname = \"{name}\"\nversion = \"0.1.0\"\nedition = \"2024\"\nlicense = \"MIT\"\ndescription = \"fixture\"\n{tail}"
		)
	};
	fixture.edit("inner/driver/Cargo.toml", &package("driver", ""));
	fixture.edit("inner/driver/src/lib.rs", "pub fn f() {}\n");
	fixture.edit(
		"inner/tooling/Cargo.toml",
		&package(
			"tooling",
			"\n[dependencies]\ndriver = { path = \"../driver\", version = \"0.1.0\" }\n\n[lib]\ncrate-type = [\"staticlib\", \"rlib\"]\n",
		),
	);
	fixture.edit("inner/tooling/src/lib.rs", "pub fn f() {}\n");
	let status = fixture
		.cargo()
		.args(["generate-lockfile", "--offline", "--quiet", "--manifest-path"])
		.arg(fixture.root.join("inner/Cargo.toml"))
		.status()
		.unwrap();
	assert!(status.success());
	fixture.commit("chore: add the inner workspace");
	let mock = Mock::start(&fixture);
	let inner = |on: bool| *fixture.workspace.borrow_mut() = if on { "inner".into() } else { String::new() };
	fixture.publish_by_hand();
	inner(true);
	fixture.publish_by_hand();
	inner(false);

	fixture.edit("alpha/src/lib.rs", "pub fn f() { let _ = 1; }\n");
	fixture.commit("fix(alpha): edge (#12)");
	fixture.edit("inner/driver/src/lib.rs", "pub fn g() {}\n");
	fixture.commit("feat(driver)!: rename (#13)");

	// Each workspace plans its own crates alone.
	let names = |plan: &Value| -> Vec<(String, String)> {
		plan["crates"]
			.as_array()
			.unwrap()
			.iter()
			.map(|c| (c["name"].as_str().unwrap().into(), c["next"].as_str().unwrap().into()))
			.collect()
	};
	assert_eq!(names(&fixture.plan()), [("alpha".into(), "0.1.1".into())]);
	inner(true);
	assert_eq!(
		names(&fixture.plan()),
		[("driver".into(), "0.2.0".into()), ("tooling".into(), "0.2.0".into())]
	);

	// A dry run of either changes nothing.
	let env = mock.env();
	let env: Vec<(&str, &str)> = env.iter().map(|(k, v)| (k.as_str(), v.as_str())).collect();
	for on in [false, true] {
		inner(on);
		fixture
			.run(
				&["run", "--bot", "release[bot]", "--dry-run"],
				&format!("{}/index/", mock.url),
				&env,
			)
			.unwrap();
	}
	assert_eq!(fixture.events(), Vec::<String>::new());
	assert!(mock.pulls().is_empty());

	// Each opens its release pull request on its own branch, and closes none of the other's.
	inner(false);
	mock.run(&fixture, &[]).unwrap();
	inner(true);
	mock.run(&fixture, &[]).unwrap();
	assert_eq!(
		fixture.events(),
		[
			"open #1 release-pr/main/fix",
			"auto-merge #1 MERGE",
			"open #2 release-pr/main/inner/breaking-drivers",
		]
	);
	let drivers = branch_sha(&fixture.origin, "release-pr/main/inner/breaking-drivers");
	let record: Value =
		serde_json::from_str(&fixture.git(&["show", &format!("{drivers}:inner/.rust2-release/breaking-drivers.json")]))
			.unwrap();
	assert_eq!(record["crates"][0]["name"], "driver");
	assert_eq!(record["crates"][1]["version"], "0.2.0");

	// The inner release verifies against its own workspace, and releases nothing in the root's.
	let main = branch_sha(&fixture.origin, "main");
	fixture.git(&["checkout", "-q", "--detach", &main]);
	fixture.git(&["merge", "-q", "--no-ff", "-m", "queue", &drivers]);
	mock.verify(&fixture).unwrap();
	inner(false);
	mock.verify(&fixture).unwrap();
	fixture.git(&["checkout", "-q", "main"]);

	// Landing each publishes it, tagged under one namespace.
	write(&fixture.log, "");
	mock.land(&fixture, 1, Landing::Squash);
	mock.land(&fixture, 2, Landing::Squash);
	mock.run(&fixture, &[]).unwrap();
	inner(true);
	mock.run(&fixture, &[]).unwrap();
	let tags = fixture.remote_tags();
	for tag in ["alpha-v0.1.1", "driver-v0.2.0", "tooling-v0.2.0"] {
		assert!(tags.contains_key(tag), "{tag}: {tags:?}");
	}
	assert_eq!(mock.uploads(), 3);
}

#[test]
fn archive_upload_and_retry_require_the_exact_package() {
	let fixture = Fixture::chain();
	let mock = Mock::start(&fixture);
	fixture.edit(".gitignore", "/target\n/alpha/src/generated\n");
	fixture.edit(
		"alpha/Cargo.toml",
		&format!(
			"{}\n",
			fixture
				.read("alpha/Cargo.toml")
				.replace("[package]", "[package]\ninclude = [\"src/**\"]")
		),
	);
	fixture.commit("include a generated file");
	let packed = fixture.root.parent().unwrap().join("packed");
	let pack = |contents| {
		fixture.edit("alpha/src/generated", contents);
		assert!(
			fixture
				.cargo()
				.current_dir(&fixture.root)
				.args([
					"package",
					"-p",
					"alpha",
					"--allow-dirty",
					"--no-verify",
					"--offline",
					"--target-dir"
				])
				.arg(&packed)
				.status()
				.unwrap()
				.success()
		);
	};
	pack("verified");
	let file = packed.join("package/alpha-0.1.0.crate");
	let archive = file.to_str().unwrap();
	let args = ["--archive", archive, "alpha@0.1.0"];
	let first = [("CARGO_REGISTRY_TOKEN", FIRST_TOKEN)];
	assert!(
		mock.publish(&fixture, &args[..2], &first)
			.unwrap_err()
			.contains("one NAME@VERSION")
	);
	assert!(
		mock.publish(&fixture, &["--archive", archive, "beta@0.1.0"], &first)
			.is_err()
	);
	assert_eq!(mock.uploads(), 0);
	write(&fixture.reject, "alpha\n");
	assert!(mock.publish(&fixture, &args, &first).is_err());
	assert!(fixture.remote_tags().is_empty());
	write(&fixture.reject, "");
	assert_eq!(
		std::fs::read(fixture.dl.join("alpha-0.1.0.crate")).unwrap(),
		std::fs::read(&file).unwrap()
	);
	mock.publish(&fixture, &args, &first).unwrap();
	assert_eq!(
		fixture.remote_tags()["alpha-v0.1.0"],
		fixture.git(&["rev-parse", "HEAD"]).trim()
	);
	pack("different");
	assert!(mock.publish(&fixture, &args, &[]).unwrap_err().contains("checksum"));
	assert_eq!(mock.uploads(), 1);
}
