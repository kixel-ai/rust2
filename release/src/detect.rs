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
	/// A dependency, by the key it is declared under.
	Dep(String),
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
			Field::Dep(key) => self.deps.contains(key),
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
		// Where the crate lived when it shipped, as Cargo recorded it, so commits from before a
		// move still count.
		let shipped_from = path_in_vcs(&baseline.dir)?.filter(|old| *old != dir);
		let within = |dir: &str, path: &str| -> Option<String> {
			let inner = if dir.is_empty() {
				path
			} else {
				path.strip_prefix(dir)?.strip_prefix('/')?
			};
			Some(inner.to_string())
		};
		// A path of the crate while it lived in `at`, relative to the crate.
		let ours_in = |at: &str, path: &str| -> Option<String> {
			let inner = within(at, path)?;
			let nested = nested.iter().any(|n| krate.dir.join(&inner).starts_with(n));
			(!inner.is_empty() && !nested).then_some(inner)
		};
		let ours = |path: &str| ours_in(&dir, path);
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
				// Gone, or replaced by a directory, or under a directory a file replaced.
				Err(e)
					if matches!(
						e.kind(),
						std::io::ErrorKind::NotFound
							| std::io::ErrorKind::IsADirectory
							| std::io::ErrorKind::NotADirectory
					) =>
				{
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
		let manifest = manifest_path(&dir);
		let root = manifest_path(&relative(self.root, self.workspace)?);
		let current = inherited(&std::fs::read_to_string(krate.dir.join("Cargo.toml"))?)?;
		// A root edit to an `include` or `exclude` the crate inherits moves its listing too.
		let packaging = ["include", "exclude"].map(|key| Field::Package(key.into()));
		let inherited_packaging = root != manifest && packaging.iter().any(|f| current.covers(f)) && {
			let now = workspace_fields(&std::fs::read_to_string(self.root.join(&root))?)?;
			let then = workspace_fields(&self.show(&base, &root)?.unwrap_or_default())?;
			packaging.iter().any(|f| current.covers(f) && now.get(f) != then.get(f))
		};
		let relist = inherited_packaging
			|| touched.iter().any(|path| {
				let inner = ours(path);
				inner.as_deref().is_some_and(|inner| {
					(code(inner) && !generated(inner) && !baseline.files.contains(inner)) || inner == "Cargo.toml"
				}) || path.ends_with(".gitignore")
			});
		// Whether what ships differs from the archive's listing, which a manifest or `.gitignore`
		// edit can move.
		let mut listing_moved = false;
		if relist {
			let listed: BTreeSet<String> = self.packaged(krate)?.into_iter().filter(|f| shipped_code(f)).collect();
			let was: BTreeSet<String> = baseline.files.iter().filter(|f| shipped_code(f)).cloned().collect();
			for inner in listed.symmetric_difference(&was) {
				listing_moved = true;
				files.insert(inner.clone());
			}
		}
		changes.files = files.into_iter().collect();

		let (descriptions, mut differ) = compare(krate, &baseline.krate);
		changes.manifest = descriptions;
		if listing_moved {
			differ.extend(["include", "exclude"].map(|key| Field::Package(key.into())));
		}

		// Commits touching the crate, and root manifest commits that moved a field it inherits
		// that still differs from what shipped. Attribution is conservative, by key rather than
		// by value: an unchanged crate never takes a breaking floor, and a clean revert leaves
		// nothing differing, but a breaking edit, its revert, and a different surviving edit to
		// the same file, listing, manifest, or inherited key in one window still count the
		// breaking commit, opening one human-reviewed Release PR rather than missing one.
		let follow_root = root != manifest && !differ.is_empty();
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
		let old_spec = shipped_from
			.as_deref()
			.map(|old| if old.is_empty() { "." } else { old });
		if let Some(old) = old_spec {
			args.push(old);
		}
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
				&& self.inherits_moved(sha, &root, &manifest, &differ, &current)?;
			// Each commit's paths count from the directory the crate held at that commit, so a
			// move into a parent or child, or another crate taking over the old directory, maps
			// nothing onto the wrong file.
			let at = match &shipped_from {
				Some(old) if self.holds(sha, old, &krate.name)? => old.as_str(),
				_ => dir.as_str(),
			};
			let files: Vec<String> = files.lines().filter_map(|path| ours_in(at, path)).collect();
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

	/// Whether the manifest in `dir` at `commit` is the package `name`.
	fn holds(&self, commit: &str, dir: &str, name: &str) -> Result<bool> {
		let Some(text) = self.show(commit, &manifest_path(dir))? else {
			return Ok(false);
		};
		let table: toml::Table = text
			.parse()
			.with_context(|| format!("parsing {dir}/Cargo.toml at {commit}"))?;
		Ok(table
			.get("package")
			.and_then(|p| p.get("name"))
			.and_then(toml::Value::as_str)
			== Some(name))
	}

	/// Whether `commit` changed a `[workspace.package]` key or `[workspace.dependencies]` entry
	/// of the root manifest at `root` that still differs from what shipped (`differ`), and that
	/// the member at `manifest` inherited at that commit or inherits now (`current`).
	fn inherits_moved(
		&self,
		commit: &str,
		root: &str,
		manifest: &str,
		differ: &BTreeSet<Field>,
		current: &Inherits,
	) -> Result<bool> {
		let then = match self.show(commit, manifest)? {
			Some(member) => inherited(&member)?,
			None => Inherits::default(),
		};
		let after = self.show(commit, root)?.unwrap_or_default();
		let before = self.show(&format!("{commit}^"), root)?.unwrap_or_default();
		let (after, before) = (workspace_fields(&after)?, workspace_fields(&before)?);
		Ok(after
			.keys()
			.chain(before.keys())
			.filter(|f| after.get(*f) != before.get(*f))
			.any(|f| differ.contains(f) && (then.covers(f) || current.covers(f))))
	}
}

/// Where an unpacked archive's crate lived in its repository, from `.cargo_vcs_info.json`.
fn path_in_vcs(archive: &Path) -> Result<Option<String>> {
	let info = match std::fs::read(archive.join(".cargo_vcs_info.json")) {
		Ok(info) => info,
		Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(None),
		Err(e) => return Err(e).context("reading .cargo_vcs_info.json"),
	};
	let info: serde_json::Value = serde_json::from_slice(&info).context("parsing .cargo_vcs_info.json")?;
	Ok(info
		.get("path_in_vcs")
		.and_then(serde_json::Value::as_str)
		.map(str::to_string))
}

/// The versions a requirement accepts, spelled one way: `0.1`, `^0.1.0`, and
/// `>=0.0.0, <0.2` alike. A version with a prerelease matches only where a comparator names
/// its `MAJOR.MINOR.PATCH` with a prerelease, as Cargo matches it, so those triples join the
/// interval.
fn range(req: &VersionReq) -> String {
	use semver::{Op, Prerelease};
	// Each bound is a version and whether it is inclusive; none is unbounded.
	type Bound = Option<(Version, bool)>;
	let mut lower: Bound = None;
	let mut upper: Bound = None;
	let mut prereleases = BTreeSet::new();
	let v = |major, minor, patch| Version::new(major, minor, patch);
	for c in &req.comparators {
		let (major, minor, patch) = (c.major, c.minor, c.patch);
		if !c.pre.is_empty() {
			prereleases.insert((major, minor.unwrap_or(0), patch.unwrap_or(0)));
		}
		let floor = Version {
			pre: c.pre.clone(),
			..v(major, minor.unwrap_or(0), patch.unwrap_or(0))
		};
		// The first version past the comparator's precision: `1` to 2.0.0, `1.2` to 1.3.0,
		// `1.2.3` to 1.2.4. None past the largest version.
		let next = match (minor, patch) {
			(None, _) => major.checked_add(1).map(|m| v(m, 0, 0)),
			(Some(minor), None) => minor.checked_add(1).map(|n| v(major, n, 0)),
			(Some(minor), Some(patch)) if c.pre.is_empty() => patch.checked_add(1).map(|p| v(major, minor, p)),
			// A prerelease bound is its own version, inclusive or not.
			(Some(_), Some(_)) => None,
		};
		let pre = !c.pre.is_empty();
		// Up to the comparator's version inclusive: just past it when stable, itself when a
		// prerelease.
		let through = if pre {
			Some((floor.clone(), true))
		} else {
			next.clone().map(|n| (n, false))
		};
		let (lo, hi): (Bound, Bound) = match c.op {
			Op::Exact | Op::Wildcard if pre => (Some((floor.clone(), true)), Some((floor.clone(), true))),
			Op::Exact | Op::Wildcard => (Some((floor.clone(), true)), through),
			Op::Greater if pre => (Some((floor.clone(), false)), None),
			// Past the largest version nothing matches; keep the spelling.
			Op::Greater => match &next {
				Some(next) => (Some((next.clone(), true)), None),
				None => return req.to_string(),
			},
			Op::GreaterEq => (Some((floor.clone(), true)), None),
			Op::Less => (None, Some((floor.clone(), false))),
			Op::LessEq => (None, through),
			Op::Tilde | Op::Caret => {
				let hi = if c.op == Op::Tilde {
					match minor {
						None => major.checked_add(1).map(|m| v(m, 0, 0)),
						Some(minor) => minor.checked_add(1).map(|n| v(major, n, 0)),
					}
				} else {
					match (major, minor, patch) {
						(0, None, _) => Some(v(1, 0, 0)),
						(0, Some(0), None) => Some(v(0, 1, 0)),
						(0, Some(0), Some(patch)) => patch.checked_add(1).map(|p| v(0, 0, p)),
						(0, Some(minor), _) => minor.checked_add(1).map(|n| v(0, n, 0)),
						(major, ..) => major.checked_add(1).map(|m| v(m, 0, 0)),
					}
				};
				(Some((floor.clone(), true)), hi.map(|hi| (hi, false)))
			}
			_ => return req.to_string(),
		};
		if let Some(lo) = lo
			&& lower.as_ref().is_none_or(|l| lo.0 > l.0 || (lo.0 == l.0 && !lo.1))
		{
			lower = Some(lo);
		}
		if let Some(hi) = hi
			&& upper.as_ref().is_none_or(|u| hi.0 < u.0 || (hi.0 == u.0 && !hi.1))
		{
			upper = Some(hi);
		}
	}
	// Every version is at least 0.0.0, so that bound says nothing. A stable inclusive upper
	// bound is the exclusive bound just past it, since no unlisted prerelease matches between.
	if lower
		.as_ref()
		.is_some_and(|(l, inclusive)| *inclusive && *l == Version::new(0, 0, 0))
	{
		lower = None;
	}
	if let Some((u, true)) = &upper
		&& u.pre.is_empty()
		&& let Some(p) = u.patch.checked_add(1)
	{
		upper = Some((
			Version {
				pre: Prerelease::EMPTY,
				..Version::new(u.major, u.minor, p)
			},
			false,
		));
	}
	let lower = lower.map_or_else(
		|| "*".to_string(),
		|(l, inclusive)| format!("{}{l}", if inclusive { ">=" } else { ">" }),
	);
	let upper = upper.map_or_else(String::new, |(u, inclusive)| {
		format!(", {}{u}", if inclusive { "<=" } else { "<" })
	});
	let prereleases: Vec<String> = prereleases.iter().map(|(a, b, c)| format!("{a}.{b}.{c}")).collect();
	if prereleases.is_empty() {
		format!("{lower}{upper}")
	} else {
		format!("{lower}{upper} (prereleases of {})", prereleases.join(", "))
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
			*version = range(&req);
		}
		dep.entry("default-features").or_insert(true.into());
		if let toml::Value::Array(features) = dep.entry("features").or_insert(toml::Value::Array(Vec::new())) {
			features.sort_by_key(|f| f.to_string());
		}
		// A path never ships; the archive holds only the requirement.
		dep.remove("path");
		fields.insert(Field::Dep(name.clone()), dep.into());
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
		req: VersionReq::parse(&dep.req).map_or_else(|_| dep.req.clone(), |r| range(&r)),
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
		let (what, side) = if current.contains(dep) {
			("now", now)
		} else {
			("was", was)
		};
		let target = dep.target.as_deref().map(|t| format!(" for {t}")).unwrap_or_default();
		// The requirement as the manifest spells it, not the range it compares as.
		let req = side
			.deps
			.iter()
			.find(|d| shipped(d) == *dep)
			.map_or(dep.req.as_str(), |d| d.req.as_str());
		changes.push(format!("dependency {} {what} {req} ({}{target})", dep.key, dep.kind));
		fields.insert(Field::Dep(dep.key.clone()));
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
		let dep = |root: &str| fields(root)[&Field::Dep("axum".into())].clone();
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
	fn requirements_compare_as_ranges() {
		let r = |req: &str| range(&VersionReq::parse(req).unwrap());
		assert_eq!(r("0.1"), r("^0.1.0"));
		assert_eq!(r("0.1"), r("~0.1"));
		assert_eq!(r("0.1"), r(">=0.1.0, <0.2.0"));
		assert_eq!(r("0.1"), r("0.1.*"));
		assert_eq!(r("=1.2"), r("~1.2.0"));
		assert_eq!(r("1"), r(">=1.0.0, <2"));
		assert_eq!(r("0.0.3"), r("=0.0.3"));
		assert_eq!(r("<=1.2"), r("<1.3.0"));
		assert_eq!(r(">1.2"), r(">=1.3.0"));
		assert_ne!(r("0.1"), r("0.1.1"));
		assert_ne!(r("0.0"), r("0.0.0"));
		assert_ne!(r("1.0.0-rc.1"), r("1.0.0"));
		assert_eq!(r("<2"), r(">=0.0.0, <2"));
		assert_eq!(r("<=1.2.3"), r("<1.2.4"));
		assert_eq!(r(">=1.0.0-rc.1, <2"), r("<2, >=1.0.0-rc.1"));
		assert_ne!(r(">=1.0.0-rc.1, <2"), r(">=1.0.0, <2"));
		assert_eq!(r("<=18446744073709551615"), r("*"));
		assert_eq!(r(">18446744073709551615"), ">18446744073709551615");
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
