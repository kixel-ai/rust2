//! Whether a crate's shipped code or manifest changed since its published `.crate`, and
//! which commits since then carry breaking markers or name their pull request.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Component, Path};
use std::process::Command;

use anyhow::{Context, Result, ensure};
use semver::{Version, VersionReq};
use serde::Serialize;

use crate::archive::{Baseline, generated};
use crate::workspace::{Crate, Dep, Target};

/// A commit touching the crate since its baseline.
#[derive(Clone, Debug, Serialize, PartialEq, Eq)]
pub struct Commit {
	pub sha: String,
	pub subject: String,
	/// The pull request a squash merge names at the subject's end, as `(#123)`. Its
	/// description's `## Impact` is the downstream step's to fetch, so planning stays offline.
	pub pr: Option<u64>,
	/// Carries `!:` or `BREAKING CHANGE:` and touches what the crate ships.
	pub breaking: bool,
}

/// What changed in one crate since its published version.
#[derive(Debug, Default)]
pub struct Changes {
	/// Shipped code files changed since the baseline, relative to the crate.
	pub files: Vec<String>,
	/// What changed in the published manifest: dependencies, features, or build settings.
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

/// A manifest field a crate can inherit from the workspace root.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Field {
	/// A `[package]` key, such as `edition` or `rust-version`.
	Package(String),
	/// One property of a dependency, by the key it is declared under: `version`,
	/// `default-features`, `features`, `package`, and so on.
	Dep(String, String),
}

/// What a member manifest inherits with `workspace = true`: `[package]` keys and dependency keys.
#[derive(Debug, Default, PartialEq, Eq)]
struct Inherits {
	package: BTreeSet<String>,
	deps: BTreeSet<String>,
}

impl Inherits {
	fn covers(&self, field: &Field) -> bool {
		match field {
			Field::Package(key) => self.package.contains(key),
			Field::Dep(key, _) => self.deps.contains(key),
		}
	}
}

/// The repository the workspace lives in.
pub struct Repo<'a> {
	/// The git toplevel.
	pub root: &'a Path,
	/// The workspace root.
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
			// A missing path is an answer here, not an error to print.
			.stderr(std::process::Stdio::null())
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

	/// The files `cargo package` would ship of `krate`, relative to it.
	fn packaged(&self, krate: &Crate) -> Result<BTreeSet<String>> {
		let output = Command::new(std::env::var_os("CARGO").unwrap_or_else(|| "cargo".into()))
			// A plan reads the working tree, which may be dirty, and must not rewrite the lockfile.
			.args([
				"package",
				"--list",
				"--quiet",
				"--allow-dirty",
				"--locked",
				"-p",
				&krate.name,
				"--manifest-path",
			])
			.arg(krate.dir.join("Cargo.toml"))
			.output()
			.context("running cargo package --list")?;
		ensure!(
			output.status.success(),
			"cargo package --list -p {} failed:\n{}",
			krate.name,
			String::from_utf8_lossy(&output.stderr)
		);
		Ok(String::from_utf8(output.stdout)?.lines().map(str::to_string).collect())
	}

	/// Detect what changed in `krate` since `baseline`, published at `version`.
	pub fn changes(&self, krate: &Crate, nested: &[&Path], version: &Version, baseline: &Baseline) -> Result<Changes> {
		let base = self.tag(&krate.name, version)?;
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
		let mut changes = Changes::default();

		// Each shipped file against the archive's copy. Cargo copies a `readme` or
		// `license-file` from outside the crate into its root; the crate never holds those.
		let copied = copied_in(&baseline.dir.join("Cargo.toml"))?;
		let mut files = BTreeSet::new();
		let shipped_code = |f: &String| !generated(f) && code(f) && !copied.contains(f);
		for inner in baseline.files.iter().filter(|f| shipped_code(f)) {
			match std::fs::read(krate.dir.join(inner)) {
				Ok(now) => {
					if now != std::fs::read(baseline.dir.join(inner))? {
						files.insert(inner.clone());
					}
				}
				Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
					files.insert(inner.clone());
				}
				Err(e) => return Err(e).with_context(|| format!("reading {}", krate.dir.join(inner).display())),
			}
		}
		// The set of shipped files moves only with a new file, or an edit to the manifest or a
		// `.gitignore` that widens or narrows it: only then does listing the package pay off.
		let mut touched: Vec<String> = self
			.git(&["diff", "--name-only", "--no-renames", &base, "--", &spec])?
			.lines()
			.map(str::to_string)
			.collect();
		touched.extend(
			self.git(&["ls-files", "--others", "--exclude-standard", "--", &spec])?
				.lines()
				.map(str::to_string),
		);
		let relist = touched.iter().any(|path| {
			let inner = ours(path);
			inner.as_deref().is_some_and(|inner| {
				(code(inner) && !generated(inner) && !baseline.files.contains(inner)) || inner == "Cargo.toml"
			}) || path.ends_with(".gitignore")
		});
		// Whether the manifest or a `.gitignore` added or dropped a file that is still on disk
		// and was already there when the crate shipped, so that a commit editing them changed
		// what ships. A file created since shipped through its own commit, not the listing.
		let mut listing_moved = false;
		if relist {
			let listed: BTreeSet<String> = self.packaged(krate)?.into_iter().filter(|f| shipped_code(f)).collect();
			let was: BTreeSet<String> = baseline.files.iter().filter(|f| shipped_code(f)).cloned().collect();
			for inner in listed.symmetric_difference(&was) {
				let existed = was.contains(inner)
					|| self
						.show(
							&base,
							&format!(
								"{}{inner}",
								if dir.is_empty() {
									String::new()
								} else {
									format!("{dir}/")
								}
							),
						)?
						.is_some();
				listing_moved |= existed && krate.dir.join(inner).exists();
				files.insert(inner.clone());
			}
		}
		changes.files = files.into_iter().collect();

		let (descriptions, differ) = compare(krate, &baseline.krate);
		changes.manifest = descriptions;

		// Commits touching the crate, and root manifest commits that moved a field it inherits
		// that still differs from what shipped.
		let manifest = manifest_path(&dir);
		let root = manifest_path(&relative(self.root, self.workspace)?);
		// A field counts only while the root still holds a value other than the one it had when
		// the crate shipped, so a raise the root reverted loses its marker even if the member
		// moved the field on its own since.
		let differ: BTreeSet<Field> = if root != manifest && !differ.is_empty() {
			let now = workspace_fields(&std::fs::read_to_string(self.root.join(&root))?)?;
			let then = workspace_fields(&self.show(&base, &root)?.unwrap_or_default())?;
			differ.into_iter().filter(|f| now.get(f) != then.get(f)).collect()
		} else {
			BTreeSet::new()
		};
		let follow_root = !differ.is_empty();
		let shipped: BTreeSet<&str> = changes.files.iter().map(String::as_str).collect();
		let range = format!("{base}..HEAD");
		let mut args = vec![
			"log",
			"--no-renames",
			"--format=%x1e%H%x1f%s%x1f%b%x1f",
			"--name-only",
			&range,
			"--",
			&spec,
		];
		if follow_root {
			args.push(&root);
		}
		let log = self.git(&args)?;
		for record in log.split('\x1e').skip(1) {
			let mut fields = record.splitn(4, '\x1f');
			let (sha, subject, body, files) = (fields.next(), fields.next(), fields.next(), fields.next());
			let (Some(sha), Some(subject), Some(body), Some(files)) = (sha, subject, body, files) else {
				anyhow::bail!("unexpected git log record: {record:?}");
			};
			let from_root = follow_root
				&& files.lines().any(|path| path == root)
				&& self.inherits_moved(sha, &root, &manifest, &differ)?;
			let files: Vec<String> = files.lines().filter_map(&ours).collect();
			// A commit touching only a nested member belongs to that member.
			if files.is_empty() && !from_root {
				continue;
			}
			// A breaking marker counts only where the commit's change still ships.
			let touches_code = from_root
				|| files.iter().any(|inner| {
					shipped.contains(inner.as_str())
						|| (inner == "Cargo.toml" && !changes.manifest.is_empty())
						|| ((inner == "Cargo.toml" || inner.ends_with(".gitignore")) && listing_moved)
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

	/// Whether `commit` changed a `[workspace.package]` or `[workspace.dependencies]` field of
	/// the root manifest at `root` that the member at `manifest` inherited at that commit and
	/// that still differs from what shipped (`differ`).
	fn inherits_moved(&self, commit: &str, root: &str, manifest: &str, differ: &BTreeSet<Field>) -> Result<bool> {
		let Some(member) = self.show(commit, manifest)? else {
			return Ok(false);
		};
		let inherits = inherited(&member)?;
		let after = self.show(commit, root)?.unwrap_or_default();
		let before = self.show(&format!("{commit}^"), root)?.unwrap_or_default();
		let (after, before) = (workspace_fields(&after)?, workspace_fields(&before)?);
		Ok(after
			.keys()
			.chain(before.keys())
			.filter(|f| after.get(*f) != before.get(*f))
			.any(|f| differ.contains(f) && inherits.covers(f)))
	}
}

/// The manifest in `dir`, both relative to the repository.
fn manifest_path(dir: &str) -> String {
	if dir.is_empty() {
		"Cargo.toml".to_string()
	} else {
		format!("{dir}/Cargo.toml")
	}
}

/// The `readme` and `license-file` a normalized manifest names, which Cargo copies into the
/// package's root from wherever they live.
fn copied_in(manifest: &Path) -> Result<BTreeSet<String>> {
	let text = std::fs::read_to_string(manifest).with_context(|| format!("reading {}", manifest.display()))?;
	let table: toml::Table = text
		.parse()
		.with_context(|| format!("parsing {}", manifest.display()))?;
	let package = table.get("package").and_then(toml::Value::as_table);
	Ok(["readme", "license-file"]
		.iter()
		.filter_map(|k| package?.get(*k)?.as_str())
		.map(str::to_string)
		.collect())
}

/// `[workspace.package]` and `[workspace.dependencies]` in Cargo's terms: a key's `_` and
/// `-` spellings alike, a bare requirement as `{ version }`, each requirement as Cargo reads
/// it, and omitted `default-features` and `features` as `true` and `[]`.
fn workspace_fields(root: &str) -> Result<BTreeMap<Field, toml::Value>> {
	let table: toml::Table = root.parse().context("parsing the root manifest")?;
	let workspace = table.get("workspace").and_then(toml::Value::as_table);
	let section = |name: &str| workspace.and_then(|w| w.get(name)).and_then(toml::Value::as_table);
	let mut fields = BTreeMap::new();
	for (key, value) in section("package").into_iter().flatten() {
		fields.insert(Field::Package(key.replace('_', "-")), value.clone());
	}
	for (name, value) in section("dependencies").into_iter().flatten() {
		let mut dep = match value {
			toml::Value::String(version) => toml::Table::from_iter([("version".to_string(), version.clone().into())]),
			toml::Value::Table(t) => t.iter().map(|(k, v)| (k.replace('_', "-"), v.clone())).collect(),
			other => toml::Table::from_iter([("invalid".to_string(), other.clone())]),
		};
		if let Some(toml::Value::String(version)) = dep.get_mut("version")
			&& let Ok(req) = VersionReq::parse(version)
		{
			*version = req.to_string();
		}
		dep.entry("default-features").or_insert(true.into());
		if let toml::Value::Array(features) = dep.entry("features").or_insert(toml::Value::Array(Vec::new())) {
			features.sort_by_key(|f| f.to_string());
		}
		for (property, value) in dep {
			fields.insert(Field::Dep(name.clone(), property), value);
		}
	}
	Ok(fields)
}

/// The fields a member manifest inherits with `workspace = true`.
fn inherited(manifest: &str) -> Result<Inherits> {
	let table: toml::Table = manifest.parse().context("parsing the crate manifest")?;
	let inherits = |v: &toml::Value| v.get("workspace").and_then(toml::Value::as_bool) == Some(true);
	let mut found = Inherits::default();
	if let Some(package) = table.get("package").and_then(toml::Value::as_table) {
		found.package.extend(
			package
				.iter()
				.filter(|(_, v)| inherits(v))
				.map(|(k, _)| k.replace('_', "-")),
		);
	}
	fn deps(t: &toml::Table) -> Vec<&toml::Table> {
		["dependencies", "build-dependencies", "build_dependencies"]
			.iter()
			.filter_map(|k| t.get(*k).and_then(toml::Value::as_table))
			.collect()
	}
	let mut tables = deps(&table);
	for platform in table
		.get("target")
		.and_then(toml::Value::as_table)
		.into_iter()
		.flat_map(|t| t.values())
	{
		if let Some(platform) = platform.as_table() {
			tables.extend(deps(platform));
		}
	}
	for t in tables {
		found
			.deps
			.extend(t.iter().filter(|(_, v)| inherits(v)).map(|(k, _)| k.clone()));
	}
	Ok(found)
}

/// A dependency spelled one way on both sides of the comparison.
#[derive(Debug, PartialEq, Eq, PartialOrd, Ord)]
struct Shipped {
	key: String,
	package: String,
	req: String,
	kind: String,
	optional: bool,
	default_features: bool,
	features: Vec<String>,
	target: Option<String>,
}

fn shipped(dep: &Dep) -> Shipped {
	let mut features = dep.features.clone();
	features.sort();
	Shipped {
		key: dep.rename.clone().unwrap_or_else(|| dep.package.clone()),
		package: dep.package.clone(),
		req: VersionReq::parse(&dep.req).map_or_else(|_| dep.req.clone(), |r| r.to_string()),
		kind: dep.kind.clone(),
		optional: dep.optional,
		default_features: dep.default_features,
		features,
		target: dep.target.as_deref().map(cfg),
	}
}

/// How the current crate's published manifest differs from what shipped, as Cargo reads both:
/// a description of each change, and the inheritable fields among them.
pub fn compare(now: &Crate, was: &Crate) -> (Vec<String>, BTreeSet<Field>) {
	let mut changes = Vec::new();
	let mut fields = BTreeSet::new();
	for (field, a, b) in [
		("edition", Some(&now.edition), Some(&was.edition)),
		("rust-version", now.rust_version.as_ref(), was.rust_version.as_ref()),
		("links", now.links.as_ref(), was.links.as_ref()),
	] {
		if a != b {
			changes.push(format!("{field} now {}", a.map_or("unset", |v| v.as_str())));
			fields.insert(Field::Package(field.into()));
		}
	}
	let deps = |c: &Crate| -> BTreeSet<Shipped> { c.deps.iter().filter(|d| d.kind != "dev").map(shipped).collect() };
	let (current, before) = (deps(now), deps(was));
	for dep in current.symmetric_difference(&before) {
		let what = if current.contains(dep) { "now" } else { "was" };
		let target = dep.target.as_deref().map(|t| format!(" for {t}")).unwrap_or_default();
		changes.push(format!(
			"dependency {} {what} {} ({}{target})",
			dep.key, dep.req, dep.kind
		));
	}
	// Each property that differs within one declaration (key, kind, and target), so a root
	// commit that moved only another property of the same dependency, since reverted, is not
	// taken for this change.
	let keys: BTreeSet<&str> = current.symmetric_difference(&before).map(|d| d.key.as_str()).collect();
	let property = |d: &Shipped, name: &str| match name {
		"version" => d.req.clone(),
		"default-features" => d.default_features.to_string(),
		"features" => d.features.join(","),
		"package" => d.package.clone(),
		_ => d.optional.to_string(),
	};
	for key in keys {
		for name in ["version", "default-features", "features", "package", "optional"] {
			let values = |side: &BTreeSet<Shipped>| -> BTreeMap<(String, Option<String>), String> {
				side.iter()
					.filter(|d| d.key == key)
					.map(|d| ((d.kind.clone(), d.target.clone()), property(d, name)))
					.collect()
			};
			if values(&current) != values(&before) {
				fields.insert(Field::Dep(key.to_string(), name.to_string()));
			}
		}
	}
	let features = |c: &Crate| -> BTreeMap<String, Vec<String>> {
		c.features
			.iter()
			.map(|(k, v)| {
				let mut v = v.clone();
				v.sort();
				(k.clone(), v)
			})
			.collect()
	};
	let (current, before) = (features(now), features(was));
	for name in current.keys().chain(before.keys()).collect::<BTreeSet<_>>() {
		if current.get(name) != before.get(name) {
			changes.push(format!("feature {name}"));
		}
	}
	if now.targets != was.targets {
		let names = |t: &BTreeSet<Target>| t.iter().map(|t| t.name.clone()).collect::<BTreeSet<_>>();
		let mut moved: Vec<String> = names(&now.targets)
			.symmetric_difference(&names(&was.targets))
			.cloned()
			.collect();
		if moved.is_empty() {
			moved = now
				.targets
				.symmetric_difference(&was.targets)
				.map(|t| t.name.clone())
				.collect::<BTreeSet<_>>()
				.into_iter()
				.collect();
		}
		changes.push(format!("targets {}", moved.join(", ")));
	}
	changes.sort();
	changes.dedup();
	(changes, fields)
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
	fn workspace_fields_read_as_cargo_does() {
		let fields = |root: &str| workspace_fields(root).unwrap();
		let dep = |root: &str| -> Vec<toml::Value> {
			fields(root)
				.into_iter()
				.filter(|(f, _)| matches!(f, Field::Dep(k, _) if k == "axum"))
				.map(|(_, v)| v)
				.collect()
		};
		// Omitted and explicit `default-features = true` are one value, as are `_` and `-`
		// keys, and equivalent requirements.
		assert_eq!(
			dep("[workspace.dependencies]\naxum = \"0.8\"\n"),
			dep("[workspace.dependencies]\naxum = { version = \"^0.8\", default-features = true }\n")
		);
		assert_eq!(
			dep("[workspace.dependencies]\naxum = { version = \"0.8\", default_features = false }\n"),
			dep("[workspace.dependencies]\naxum = { version = \"0.8\", default-features = false }\n")
		);
		assert_ne!(
			dep("[workspace.dependencies]\naxum = \"0.8\"\n"),
			dep("[workspace.dependencies]\naxum = { version = \"0.8\", default-features = false }\n")
		);
		assert_eq!(
			fields("[workspace.package]\nrust_version = \"1.85\"\n")
				.keys()
				.collect::<Vec<_>>(),
			[&Field::Package("rust-version".into())]
		);
	}

	#[test]
	fn inherited_fields() {
		let manifest = "[package]\nname = \"a\"\nedition.workspace = true\n[dependencies]\naxum = { workspace = true }\nlocal = \"1\"\n[target.'cfg(unix)'.build-dependencies]\ncc.workspace = true\n";
		assert_eq!(
			inherited(manifest).unwrap(),
			Inherits {
				package: BTreeSet::from(["edition".into()]),
				deps: BTreeSet::from(["axum".into(), "cc".into()]),
			}
		);
	}
}
