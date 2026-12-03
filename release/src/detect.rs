//! Whether a crate's packaged code or manifest changed since its published baseline, and
//! which commits since then carry breaking markers or name their pull request.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Component, Path};
use std::process::Command;

use anyhow::{Context, Result, ensure};
use semver::{Version, VersionReq};
use serde::Serialize;

use crate::index::Entry;
use crate::workspace::{Crate, Dep};

/// A commit touching the crate since its baseline.
#[derive(Clone, Debug, Serialize, PartialEq, Eq)]
pub struct Commit {
	pub sha: String,
	pub subject: String,
	/// The pull request a squash merge names at the subject's end, as `(#123)`. Its
	/// description's `## Impact` is the downstream step's to fetch, so planning stays offline.
	pub pr: Option<u64>,
	/// Carries `!:` or `BREAKING CHANGE:` and touches the crate's code.
	pub breaking: bool,
}

/// What changed in one crate since its published version.
#[derive(Debug, Default)]
pub struct Changes {
	/// Packaged code files changed since the baseline, relative to the crate.
	pub files: Vec<String>,
	/// What changed in the published manifest: dependencies, features, or targets.
	pub manifest: Vec<String>,
	pub commits: Vec<Commit>,
}

impl Changes {
	pub fn changed(&self) -> bool {
		!self.files.is_empty() || !self.manifest.is_empty()
	}

	pub fn breaking(&self) -> bool {
		self.commits.iter().any(|c| c.breaking)
	}
}

/// The repository the workspace lives in.
pub struct Repo<'a> {
	/// The git toplevel.
	pub root: &'a Path,
	/// The workspace root, where `cargo package` runs.
	pub workspace: &'a Path,
}

impl Repo<'_> {
	fn git(&self, args: &[&str]) -> Result<String> {
		let output = Command::new("git")
			.arg("-C")
			.arg(self.root)
			// Paths print raw, not quoted and escaped, so a non-ASCII one still matches its crate.
			.args(["-c", "core.quotePath=false"])
			.args(args)
			.output()
			.context("running git")?;
		ensure!(
			output.status.success(),
			"git {} failed:\n{}",
			args.join(" "),
			String::from_utf8_lossy(&output.stderr)
		);
		String::from_utf8(output.stdout).context("git printed non-UTF-8")
	}

	/// A file at `rev`, or none if it did not exist there.
	fn show(&self, rev: &str, path: &str) -> Result<Option<String>> {
		let spec = format!("{rev}:{path}");
		let exists = Command::new("git")
			.arg("-C")
			.arg(self.root)
			.args(["cat-file", "-e", &spec])
			.status()
			.context("running git")?;
		if !exists.success() {
			return Ok(None);
		}
		self.git(&["show", &spec]).map(Some)
	}

	/// The commit `<crate>-v<version>` tags.
	fn tag(&self, name: &str, version: &Version) -> Result<String> {
		let tag = format!("{name}-v{version}");
		let output = Command::new("git")
			.arg("-C")
			.arg(self.root)
			.args(["rev-parse", "-q", "--verify", &format!("refs/tags/{tag}^{{commit}}")])
			.output()
			.context("running git")?;
		ensure!(
			output.status.success(),
			"{name} {version} is on crates.io but tag {tag} is missing: fetch tags, or tag the commit it was published from"
		);
		Ok(String::from_utf8(output.stdout)?.trim().to_string())
	}

	/// The files `cargo package` would ship, relative to the crate.
	fn packaged(&self, name: &str) -> Result<BTreeSet<String>> {
		let output = Command::new(std::env::var_os("CARGO").unwrap_or_else(|| "cargo".into()))
			// A plan reads the working tree, which may be dirty, and must not rewrite the lockfile.
			.args([
				"package",
				"--list",
				"--quiet",
				"--allow-dirty",
				"--locked",
				"-p",
				name,
				"--manifest-path",
			])
			.arg(self.workspace.join("Cargo.toml"))
			.output()
			.context("running cargo package --list")?;
		ensure!(
			output.status.success(),
			"cargo package --list -p {name} failed:\n{}",
			String::from_utf8_lossy(&output.stderr)
		);
		Ok(String::from_utf8(output.stdout)?.lines().map(str::to_string).collect())
	}

	/// Detect what changed in `krate` since the version `entry` records.
	pub fn changes(&self, krate: &Crate, nested: &[&Path], entry: &Entry) -> Result<Changes> {
		let base = self.tag(&krate.name, &entry.vers)?;
		let dir = relative(self.root, &krate.dir)?;
		let spec = if dir.is_empty() { ".".to_string() } else { dir.clone() };
		let ours = |path: &str| -> Option<String> {
			let inner = if dir.is_empty() {
				path
			} else {
				path.strip_prefix(&dir)?.strip_prefix('/')?
			};
			let nested = nested.iter().any(|n| krate.dir.join(inner).starts_with(n));
			(!inner.is_empty() && !nested).then(|| inner.to_string())
		};

		let mut touched: BTreeSet<String> = BTreeSet::new();
		for line in self
			.git(&["diff", "--name-only", "--no-renames", &base, "--", &spec])?
			.lines()
		{
			touched.insert(line.to_string());
		}
		for line in self
			.git(&["ls-files", "--others", "--exclude-standard", "--", &spec])?
			.lines()
		{
			touched.insert(line.to_string());
		}
		let touched: Vec<String> = touched.iter().filter_map(|path| ours(path)).collect();
		let mut changes = Changes::default();
		// Listing the package costs a cargo run, so only a crate with a touched file pays it.
		if touched.iter().any(|inner| inner != "Cargo.toml" && code(inner)) {
			let packaged = self.packaged(&krate.name)?;
			for inner in &touched {
				// A deleted file was packaged at the baseline unless it was never code.
				let shipped = packaged.contains(inner) || !krate.dir.join(inner).exists();
				if inner != "Cargo.toml" && code(inner) && shipped {
					changes.files.push(inner.clone());
				}
			}
		}

		changes.manifest = manifest_changes(krate, entry);
		// The manifest's other build settings, with what it inherits from the workspace resolved,
		// so an edition change in `[workspace.package]` counts too.
		let manifest = if dir.is_empty() {
			"Cargo.toml".to_string()
		} else {
			format!("{dir}/Cargo.toml")
		};
		let root_dir = relative(self.root, self.workspace)?;
		let root = if root_dir.is_empty() {
			"Cargo.toml".to_string()
		} else {
			format!("{root_dir}/Cargo.toml")
		};
		match (self.show(&base, &manifest)?, self.show(&base, &root)?) {
			(Some(before), Some(before_root)) => {
				let after = std::fs::read_to_string(krate.dir.join("Cargo.toml"))?;
				let after_root = std::fs::read_to_string(self.workspace.join("Cargo.toml"))?;
				let before = targets(&before, &before_root).with_context(|| format!("parsing {manifest} at {base}"))?;
				if before != targets(&after, &after_root).with_context(|| format!("parsing {manifest}"))? {
					changes.manifest.push("targets or package settings".into());
				}
			}
			_ => changes.manifest.push(format!("manifest moved since {}", entry.vers)),
		}

		let shipped: BTreeSet<&str> = changes.files.iter().map(String::as_str).collect();
		// The root manifest's history too, for settings and dependencies the crate inherits.
		let inherits = root != manifest && !changes.manifest.is_empty();
		let mut specs = vec![spec.as_str()];
		if inherits {
			specs.push(root.as_str());
		}
		let range = format!("{base}..HEAD");
		let mut args = vec![
			"log",
			"--no-renames",
			"--format=%x1e%H%x1f%s%x1f%b%x1f",
			"--name-only",
			&range,
			"--",
		];
		args.extend(specs);
		let log = self.git(&args)?;
		for record in log.split('\x1e').skip(1) {
			let mut fields = record.splitn(4, '\x1f');
			let (sha, subject, body, files) = (fields.next(), fields.next(), fields.next(), fields.next());
			let (Some(sha), Some(subject), Some(body), Some(files)) = (sha, subject, body, files) else {
				anyhow::bail!("unexpected git log record: {record:?}");
			};
			let inherited = inherits && files.lines().any(|path| path == root);
			let files: Vec<String> = files.lines().filter_map(&ours).collect();
			// A commit touching only a nested member, or a root manifest this crate's changes
			// do not come from, belongs elsewhere.
			if files.is_empty() && !inherited {
				continue;
			}
			// A breaking marker counts only where the commit's change still ships.
			let touches_code = inherited
				|| files.iter().any(|inner| {
					shipped.contains(inner.as_str()) || (inner == "Cargo.toml" && !changes.manifest.is_empty())
				});
			changes.commits.push(Commit {
				sha: sha.to_string(),
				subject: subject.to_string(),
				pr: pr(subject),
				breaking: touches_code && breaking(subject, body),
			});
		}
		Ok(changes)
	}
}

/// `path` relative to `root`, with `/` separators.
pub fn relative(root: &Path, path: &Path) -> Result<String> {
	let inner = path
		.strip_prefix(root)
		.with_context(|| format!("{} is outside the repository {}", path.display(), root.display()))?;
	Ok(inner
		.components()
		.filter_map(|c| match c {
			Component::Normal(part) => Some(part.to_string_lossy().into_owned()),
			_ => None,
		})
		.collect::<Vec<_>>()
		.join("/"))
}

/// Whether a packaged path, relative to its crate, is code: not docs, tests, benches,
/// examples, a lockfile, or the release batch record.
pub fn code(path: &str) -> bool {
	let first = path.split('/').next().unwrap_or_default();
	let base = path.rsplit('/').next().unwrap_or_default();
	let doc = ["README", "CHANGELOG", "MIGRATE"].iter().any(|p| base.starts_with(p)) || base.ends_with(".md");
	!doc && !matches!(first, "tests" | "benches" | "examples") && !matches!(base, "Cargo.lock" | ".rust2-release.json")
}

/// A conventional-commit breaking marker: `type!:`, `type(scope)!:`, or a `BREAKING CHANGE:` footer.
pub fn breaking(subject: &str, body: &str) -> bool {
	let head = subject.split_once(':').map(|(head, _)| head).unwrap_or_default();
	let typed = head.strip_suffix('!').is_some_and(|kind| {
		let kind = kind
			.split_once('(')
			.map_or(Some(kind), |(kind, scope)| scope.ends_with(')').then_some(kind));
		kind.is_some_and(|k| !k.is_empty() && k.chars().all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_'))
	});
	typed
		|| body
			.lines()
			.any(|line| line.starts_with("BREAKING CHANGE:") || line.starts_with("BREAKING-CHANGE:"))
}

/// The `N` of a trailing `(#N)`.
pub fn pr(subject: &str) -> Option<u64> {
	subject.trim_end().strip_suffix(')')?.rsplit_once("(#")?.1.parse().ok()
}

/// A dependency in the shape both `cargo metadata` and the index produce.
#[derive(PartialEq, Eq, PartialOrd, Ord)]
struct Published {
	package: String,
	rename: Option<String>,
	req: String,
	kind: String,
	optional: bool,
	default_features: bool,
	features: Vec<String>,
	target: Option<String>,
}

impl Published {
	/// Spell the requirement and order the features the same way on both sides.
	fn normalized(mut self) -> Self {
		if let Ok(req) = VersionReq::parse(&self.req) {
			self.req = req.to_string();
		}
		self.features.sort();
		self.target = self.target.map(|t| cfg(&t));
		self
	}
}

/// A target `cfg(...)` without the whitespace Cargo's versions spell differently.
fn cfg(target: &str) -> String {
	let mut quoted = false;
	target
		.chars()
		.filter(|&c| {
			quoted ^= c == '"';
			quoted || !c.is_whitespace()
		})
		.collect()
}

/// How the current manifest's published fields differ from the baseline's index entry.
pub fn manifest_changes(krate: &Crate, entry: &Entry) -> Vec<String> {
	let current: BTreeSet<Published> = krate
		.deps
		.iter()
		.filter(|d| d.kind != "dev")
		.map(|d: &Dep| {
			Published {
				package: d.package.clone(),
				rename: d.rename.clone(),
				req: d.req.clone(),
				kind: d.kind.clone(),
				optional: d.optional,
				default_features: d.default_features,
				features: d.features.clone(),
				target: d.target.clone(),
			}
			.normalized()
		})
		.collect();
	let before: BTreeSet<Published> = entry
		.deps
		.iter()
		.filter(|d| d.kind.as_deref() != Some("dev"))
		.map(|d| {
			let (package, rename) = match &d.package {
				Some(package) => (package.clone(), Some(d.name.clone())),
				None => (d.name.clone(), None),
			};
			Published {
				package,
				rename,
				req: d.req.clone(),
				kind: d.kind.clone().unwrap_or_else(|| "normal".into()),
				optional: d.optional,
				default_features: d.default_features,
				features: d.features.clone(),
				target: d.target.clone(),
			}
			.normalized()
		})
		.collect();
	let mut changes = Vec::new();
	for dep in current.symmetric_difference(&before) {
		let what = if current.contains(dep) { "now" } else { "was" };
		let key = dep.rename.as_deref().unwrap_or(&dep.package);
		let target = dep.target.as_deref().map(|t| format!(" for {t}")).unwrap_or_default();
		changes.push(format!("dependency {key} {what} {} ({}{target})", dep.req, dep.kind));
	}
	changes.sort();
	changes.dedup();

	let sorted = |map: &mut dyn Iterator<Item = (&String, &Vec<String>)>| -> BTreeMap<String, Vec<String>> {
		map.map(|(name, values)| {
			let mut values = values.clone();
			values.sort();
			(name.clone(), values)
		})
		.collect()
	};
	let now = sorted(&mut krate.features.iter());
	let mut was = sorted(&mut entry.features.iter().chain(&entry.features2));
	// Cargo metadata lists the implicit `name = ["dep:name"]` feature of each optional
	// dependency no feature names with `dep:`, which the index leaves out: add it back there.
	let explicit: BTreeSet<String> = was
		.values()
		.flatten()
		.filter_map(|v| v.strip_prefix("dep:"))
		.map(str::to_string)
		.collect();
	for dep in entry.deps.iter().filter(|d| d.optional) {
		if !explicit.contains(&dep.name) && !was.contains_key(&dep.name) {
			was.insert(dep.name.clone(), vec![format!("dep:{}", dep.name)]);
		}
	}
	for name in now.keys().chain(was.keys()).collect::<BTreeSet<_>>() {
		if now.get(name) != was.get(name) {
			changes.push(format!("feature {name}"));
		}
	}
	changes
}

/// The manifest fields that change what a crate builds or ships, beyond the dependencies and
/// features the index records: its edition, targets, links, build script, and file set.
fn targets(manifest: &str, root: &str) -> Result<toml::Table> {
	let mut table: toml::Table = manifest.parse()?;
	let root: toml::Table = root.parse()?;
	let inherited = root
		.get("workspace")
		.and_then(|w| w.get("package"))
		.and_then(toml::Value::as_table);
	for key in [
		"dependencies",
		"dev-dependencies",
		"build-dependencies",
		"target",
		"features",
		"lints",
		"badges",
		"workspace",
		"profile",
		"patch",
		"replace",
		"test",
		"bench",
		"example",
	] {
		table.remove(key);
	}
	if let Some(toml::Value::Table(package)) = table.get_mut("package") {
		for key in [
			"version",
			"description",
			"readme",
			"keywords",
			"categories",
			"documentation",
			"homepage",
			"repository",
			"authors",
			"license",
			"license-file",
			"publish",
			"metadata",
		] {
			package.remove(key);
		}
		for (key, value) in package.iter_mut() {
			let inherits = value.get("workspace").and_then(toml::Value::as_bool) == Some(true);
			if inherits && let Some(from) = inherited.and_then(|i| i.get(key.as_str())) {
				*value = from.clone();
			}
		}
	}
	Ok(table)
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn code_paths() {
		for path in [
			"src/lib.rs",
			"build.rs",
			"src/bin/x.rs",
			"assets/table.bin",
			"Cargo.toml",
		] {
			assert!(code(path), "{path}");
		}
		for path in [
			"README.md",
			"CHANGELOG.md",
			"MIGRATE.md",
			"docs/guide.md",
			"tests/a.rs",
			"benches/b.rs",
			"examples/e.rs",
			"Cargo.lock",
			"README",
		] {
			assert!(!code(path), "{path}");
		}
	}

	#[test]
	fn breaking_markers() {
		assert!(breaking("feat!: drop the old API (#12)", ""));
		assert!(breaking("fix(moq-lite)!: rename Track", ""));
		assert!(breaking(
			"chore: tidy",
			"Some text.\n\nBREAKING CHANGE: Track is now Stream"
		));
		assert!(!breaking("feat: add a thing!", ""));
		assert!(!breaking("fix(scope: oops)!: x", ""));
		assert!(!breaking("Revert \"feat!: x\"", ""));
		assert!(!breaking(
			"docs: mention BREAKING CHANGE: in prose",
			"see BREAKING CHANGE: below"
		));
	}

	#[test]
	fn explicit_feature_named_after_its_dependency_counts() {
		let dep = |optional| Dep {
			package: "futures".into(),
			rename: None,
			req: "^0.3".into(),
			kind: "normal".into(),
			optional,
			default_features: true,
			features: Vec::new(),
			target: None,
			path: false,
		};
		let features = |pairs: &[(&str, &[&str])]| -> BTreeMap<String, Vec<String>> {
			pairs
				.iter()
				.map(|(k, v)| (k.to_string(), v.iter().map(|s| s.to_string()).collect()))
				.collect()
		};
		let krate = |map| Crate {
			name: "moq-net".into(),
			version: Version::new(0, 3, 0),
			dir: "/w".into(),
			publish: true,
			artifact: false,
			deps: vec![dep(true)],
			features: map,
		};
		let entry: Entry = serde_json::from_value(serde_json::json!({
			"vers": "0.3.0",
			"deps": [{"name": "futures", "req": "^0.3", "optional": true, "kind": "normal", "target": null}],
			"features": {}, "features2": {"async": ["dep:futures"]},
		}))
		.unwrap();
		// Unchanged: only the explicit `async` names the dependency.
		assert!(manifest_changes(&krate(features(&[("async", &["dep:futures"])])), &entry).is_empty());
		// A new explicit `futures` feature beside it is a change.
		let added = krate(features(&[("async", &["dep:futures"]), ("futures", &["dep:futures"])]));
		assert_eq!(manifest_changes(&added, &entry), ["feature futures"]);
		// An optional dependency no feature names keeps Cargo's implicit feature on both sides.
		let bare: Entry = serde_json::from_value(serde_json::json!({
			"vers": "0.3.0",
			"deps": [{"name": "futures", "req": "^0.3", "optional": true, "kind": "normal", "target": null}],
		}))
		.unwrap();
		assert!(manifest_changes(&krate(features(&[("futures", &["dep:futures"])])), &bare).is_empty());
	}

	#[test]
	fn cfg_spellings_match() {
		assert_eq!(cfg(r#"cfg(target_os = "macos")"#), cfg(r#"cfg(target_os="macos")"#));
		assert_eq!(
			cfg(r#"cfg(all(unix, not(target_os = "a b")))"#),
			r#"cfg(all(unix,not(target_os="a b")))"#
		);
	}

	#[test]
	fn pr_numbers() {
		assert_eq!(
			pr("fix(relay): keep test relays off process signals (#6986)"),
			Some(6986)
		);
		assert_eq!(pr("fix: no number"), None);
		assert_eq!(pr("fix: (#x)"), None);
	}

	#[test]
	fn target_settings_ignore_metadata() {
		let before = "[package]\nname = \"a\"\nversion = \"0.1.0\"\ndescription = \"x\"\n[dependencies]\nb = \"1\"\n";
		let bumped = "[package]\nname = \"a\"\nversion = \"0.1.1\"\ndescription = \"y\"\nkeywords = [\"k\"]\n[dependencies]\nb = \"1.1\"\n";
		assert_eq!(targets(before, "").unwrap(), targets(bumped, "").unwrap());
		let cdylib = format!("{before}[lib]\ncrate-type = [\"cdylib\"]\n");
		assert_ne!(targets(before, "").unwrap(), targets(&cdylib, "").unwrap());
		// An inherited edition compares as the workspace's value.
		let inherits = "[package]\nname = \"a\"\nedition.workspace = true\n";
		let root = |edition: &str| format!("[workspace.package]\nedition = \"{edition}\"\n");
		assert_eq!(
			targets(inherits, &root("2024")).unwrap(),
			targets("[package]\nname = \"a\"\nedition = \"2024\"\n", "").unwrap()
		);
		assert_ne!(
			targets(inherits, &root("2021")).unwrap(),
			targets(inherits, &root("2024")).unwrap()
		);
	}
}
