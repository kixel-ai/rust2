//! `rust2-release bump`: apply the plan to the manifests and `Cargo.lock`, run the `post-bump`
//! hook, and package every crate to publish, leaving the tree for inspection if any step fails.

use std::collections::{BTreeMap, BTreeSet};
use std::ffi::OsStr;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use anyhow::{Context, Result, bail, ensure};
use semver::{Op, Version, VersionReq};
use sha2::Digest;
use toml_edit::{DocumentMut, Item, TableLike, Value};

use crate::git;
use crate::index::{self, Entry, Index};
use crate::plan::{self, CratePlan, Plan, ReleaseUnit};
use crate::workspace::{PathDependency, Workspace};

/// Each bumped crate's `(current, next)` version.
type Bumps = BTreeMap<String, (Version, Version)>;

/// Bump the workspace at `manifest`, or just the ready unit named by `unit`.
pub fn bump(manifest: Option<&Path>, index: &Index, unit: Option<&str>) -> Result<Plan> {
	let workspace = Workspace::load(manifest)?;
	let root = validate(&workspace)?;
	let mut plan = plan::plan_workspace(&workspace, index, None)?;
	if let Some(slug) = unit {
		let selected = unit_index(&plan, slug)?;
		let selected = plan.units.swap_remove(selected);
		plan.crates.clone_from(&selected.crates);
		plan.bootstrap
			.retain(|name| selected.crates.iter().any(|c| &c.name == name));
		plan.units = vec![selected];
		plan.blocked.clear();
	}
	let released = apply_plan(&workspace, index, &plan.crates, &plan.entries).with_context(|| {
		format!(
			"bump failed and left the tree as it is in {}: inspect it and keep any local data the hook moved, then restore it with `git reset --hard && git clean -fd`",
			root.display()
		)
	})?;
	if released && unit.is_some() {
		let batch: Vec<_> = plan.crates.iter().map(|c| format!("{}@{}", c.name, c.next)).collect();
		eprintln!(
			"After committing, pass these explicit members to `rust2-release publish` for the same workspace and registry: {}",
			batch.join(" ")
		);
	}
	Ok(plan)
}

/// Apply and package one ready unit in a clean checkout of the tree that `plan` planned.
pub fn apply_unit<'a>(workspace: &Workspace, index: &Index, plan: &'a Plan, slug: &str) -> Result<&'a ReleaseUnit> {
	validate(workspace)?;
	let unit = &plan.units[unit_index(plan, slug)?];
	apply_plan(workspace, index, &unit.crates, &plan.entries)?;
	Ok(unit)
}

fn unit_index(plan: &Plan, slug: &str) -> Result<usize> {
	let Some(selected) = plan.units.iter().position(|unit| unit.slug == slug) else {
		let ready: Vec<_> = plan.units.iter().map(|u| u.slug.as_str()).collect();
		bail!("no unblocked release unit named {slug:?}; available units: {ready:?}");
	};
	Ok(selected)
}

/// Why no published version satisfies a dependency: its requirement, or the features it asks for.
fn missing(entries: &[Entry], dep: &PathDependency) -> String {
	let Some(newest) = entries
		.iter()
		.filter(|e| !e.yanked && dep.req.matches(&e.vers))
		.max_by(|a, b| a.vers.cmp(&b.vers))
	else {
		return "none meets the requirement".to_string();
	};
	let lacking: Vec<&str> = dep
		.features
		.iter()
		.filter(|f| !newest.supports(std::slice::from_ref(f)))
		.map(String::as_str)
		.collect();
	format!("{} lacks feature(s) {}", newest.vers, lacking.join(", "))
}

fn apply_plan(
	workspace: &Workspace,
	index: &Index,
	crates: &[CratePlan],
	published: &BTreeMap<String, Vec<Entry>>,
) -> Result<bool> {
	let mut bumps = Bumps::new();
	let mut release = Vec::new();
	for krate in crates {
		let (current, next) = (Version::parse(&krate.current)?, Version::parse(&krate.next)?);
		if current != next {
			bumps.insert(krate.name.clone(), (current, next));
		}
		if krate.published.as_deref() != Some(krate.next.as_str()) {
			release.push(krate.name.clone());
		}
	}
	if release.is_empty() {
		return Ok(false);
	}
	let edited = edit_manifests(workspace, &mut bumps)?;
	update_lock(workspace, &bumps)?;
	if edited && let Some(hook) = &workspace.config.post_bump {
		run(command(workspace, &hook[0]).args(&hook[1..])).context("[workspace.metadata.release] post-bump failed")?;
	}
	package(workspace, index, &bumps, &release, published)?;
	Ok(true)
}

/// Package the batch and verify each crate against a staged registry, so a build script's own
/// Cargo, such as cbindgen's `cargo metadata`, resolves the batch's unpublished versions too.
///
/// Every registry package resolves from a directory source standing in for the registry: the
/// lockfile's packages vendored, the published workspace crates the batch can resolve, and the
/// batch, each crate staged once packaged and verified. Cargo's own overlay of a batch reaches
/// neither a build script's Cargo nor a replaced registry. A directory source keeps each
/// package's registry identity and checksum, so the outer and nested Cargo read one lockfile.
fn package(
	workspace: &Workspace,
	index: &Index,
	bumps: &Bumps,
	release: &[String],
	published: &BTreeMap<String, Vec<Entry>>,
) -> Result<()> {
	// Concurrent runs sharing a target directory would wipe each other's stage and config.
	let path = workspace.target_dir.join("rust2-release/bump.lock");
	std::fs::create_dir_all(path.parent().expect("the lock has a directory"))
		.with_context(|| format!("creating {}", path.display()))?;
	let lock = std::fs::File::create(&path).with_context(|| format!("creating {}", path.display()))?;
	match lock.try_lock() {
		Ok(()) => {}
		Err(std::fs::TryLockError::WouldBlock) => {
			eprintln!("waiting for another bump to release {}", path.display());
			lock.lock().with_context(|| format!("locking {}", path.display()))?;
		}
		Err(std::fs::TryLockError::Error(e)) => {
			return Err(e).with_context(|| format!("locking {}", path.display()));
		}
	}

	// Under the directory every unpacked crate verifies in, beside the staged crates, so a build
	// script's Cargo, run from either crate, reads it too; the outer Cargo reads it through
	// `--config`.
	let packaged = workspace.target_dir.join("package");
	let staged = packaged.join("rust2-release-staged");
	match std::fs::remove_dir_all(&staged) {
		Ok(()) => {}
		Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
		Err(e) => return Err(e).with_context(|| format!("removing {}", staged.display())),
	}
	run(cargo(workspace).args(["fetch", "--locked", "--quiet"])).context("cargo fetch failed")?;
	let installed = vendor(workspace, &workspace.root.join("Cargo.lock"), &staged)?;
	let cache = workspace.target_dir.join("rust2-release/crates");
	std::fs::create_dir_all(&cache).with_context(|| format!("creating {}", cache.display()))?;
	let edited = Workspace::load(Some(&workspace.root.join("Cargo.toml")))?;
	let ships = |name: &str| release.iter().any(|r| r == name);
	let best = |dep: &PathDependency| index::matching(&published[&dep.package], &dep.req, &dep.features);
	let order = crate::publish::order(&edited, ships, |dep| best(dep).is_some())?;
	let mut packaged_first = BTreeSet::new();
	let mut roots = BTreeMap::<_, BTreeSet<_>>::new();
	for krate in order.iter().filter(|c| ships(&c.name)) {
		for dep in edited.edges(krate)?.into_iter().chain(edited.dev_edges(krate)?) {
			// A sibling outside the batch has nothing left to publish, so nothing could resolve it.
			ensure!(
				ships(&dep.package) || best(&dep).is_some(),
				"{} depends on {} {}, which no published version provides: {}",
				krate.name,
				dep.rename
					.as_ref()
					.map_or(dep.package.clone(), |key| format!("{key} ({})", dep.package)),
				dep.req,
				missing(&published[&dep.package], &dep),
			);
			if !packaged_first.contains(dep.package.as_str())
				&& let Some(entry) = best(&dep)
			{
				let name = published
					.get_key_value(&dep.package)
					.expect("a workspace index entry")
					.0;
				roots
					.entry((name.as_str(), &entry.vers))
					.or_default()
					.extend(dep.features);
			}
		}
		packaged_first.insert(krate.name.as_str());
	}
	let mut pending: Vec<_> = roots.keys().copied().collect();
	let mut stage_more = false;
	let mut versions = BTreeSet::new();
	while let Some((name, version)) = pending.pop() {
		if !versions.insert((name, version)) {
			continue;
		}
		let entry = published[name]
			.iter()
			.find(|e| &e.vers == version)
			.expect("a published version");
		for dep in entry.deps.iter().filter(|d| d.kind.as_deref() != Some("dev")) {
			let name = dep.package.as_deref().unwrap_or(&dep.name);
			let req = VersionReq::parse(&dep.req).with_context(|| format!("published requirement on {name}"))?;
			if let Some((name, entries)) = published.get_key_value(name).filter(|_| dep.registry.is_none())
				&& let Some(entry) = index::matching(entries, &req, &dep.features)
			{
				pending.push((name, &entry.vers));
			} else {
				stage_more |= !installed
					.get(name)
					.is_some_and(|versions| versions.iter().any(|v| req.matches(v)));
			}
		}
	}
	versions.extend(
		published
			.iter()
			.filter_map(|(name, entries)| Some((name.as_str(), &index::latest(entries)?.vers))),
	);
	for &(name, version) in &versions {
		let entry = published[name]
			.iter()
			.find(|e| &e.vers == version)
			.expect("a published version");
		stage(
			&staged,
			name,
			version,
			&crate::archive::fetch(index, &cache, name, entry)?,
		)?;
	}
	if stage_more {
		resolve_fallbacks(workspace, index, &staged, &roots, &versions)?;
	}

	let config = Config::write(&packaged.join(".cargo/config.toml"), &staged, publish_url(index))?;
	let cargo_package = |name: &str| -> Result<()> {
		// The bump itself is uncommitted, hence `--allow-dirty`.
		let mut cargo = cargo(workspace);
		cargo
			.args(["package", "--locked", "--allow-dirty", "--config"])
			.arg(&config.path);
		// Packaged for the registry it publishes to, as `publish` names it, which Cargo needs
		// named even for crates.io once the stage replaces it.
		match publish_url(index) {
			Some(url) => cargo
				.args(["--registry", "rust2-release"])
				.env("CARGO_REGISTRIES_RUST2_RELEASE_INDEX", format!("sparse+{url}")),
			None => cargo.args(["--registry", "crates-io"]),
		};
		run(cargo.args(["-p", name])).with_context(|| format!("cargo package -p {name} failed"))
	};

	// Each crate packages and verifies after its dependencies are staged. The edited manifests
	// hold the requirements a versioned dev-dependency must meet, from the batch or the latest
	// published version that the staged registry holds.
	for krate in order {
		let name = krate.name.as_str();
		if !release.iter().any(|r| r == name) {
			continue;
		}
		cargo_package(name)?;
		let version = bumps.get(name).map_or(&krate.version, |(_, next)| next);
		let path = packaged.join(format!("{name}-{version}.crate"));
		let bytes = std::fs::read(&path).with_context(|| format!("reading {}", path.display()))?;
		stage(&staged, name, version, &bytes)?;
	}
	Ok(())
}

/// Let Cargo resolve archived manifests when a published fallback needs dependencies the
/// workspace no longer locks. Resolve in a scratch workspace so its lock cannot change ours.
fn resolve_fallbacks(
	workspace: &Workspace,
	index: &Index,
	staged: &Path,
	roots: &BTreeMap<(&str, &Version), BTreeSet<String>>,
	versions: &BTreeSet<(&str, &Version)>,
) -> Result<()> {
	use std::fmt::Write as _;

	let scratch = tempfile::tempdir_in(&workspace.target_dir)?;
	let mut manifest = String::from(
		"[workspace]\nresolver = \"3\"\n\n[package]\nname = \"rust2-release-fallbacks\"\nversion = \"0.0.0\"\nedition = \"2024\"\n\n[lib]\npath = \"lib.rs\"\n\n[dependencies]\n",
	);
	let path = |name, version| Value::from(staged.join(format!("{name}-{version}")).to_string_lossy().as_ref());
	for (i, (&(name, version), features)) in roots.iter().enumerate() {
		let package = Value::from(name);
		let path = path(name, version);
		let features: toml_edit::Array = features.iter().map(|f| Value::from(f.as_str())).collect();
		writeln!(
			manifest,
			"fallback{i} = {{ package = {package}, path = {path}, features = {features} }}"
		)
		.unwrap();
	}
	let registry = publish_url(index).map(|url| Value::from(format!("sparse+{url}")).to_string());
	for registry in std::iter::once("crates-io").chain(registry.as_deref()) {
		writeln!(manifest, "\n[patch.{registry}]").unwrap();
		for (i, &(name, version)) in versions.iter().enumerate() {
			let package = Value::from(name);
			let path = path(name, version);
			writeln!(manifest, "staged{i} = {{ package = {package}, path = {path} }}").unwrap();
		}
	}
	let manifest_path = scratch.path().join("Cargo.toml");
	std::fs::write(&manifest_path, manifest)?;
	std::fs::write(scratch.path().join("lib.rs"), "")?;
	run(cargo(workspace)
		.args(["fetch", "--quiet", "--manifest-path"])
		.arg(&manifest_path))
	.context("resolving registry dependencies of published workspace crates")?;
	vendor(workspace, &scratch.path().join("Cargo.lock"), staged)?;
	Ok(())
}

/// The registry `bump` packages for, unless it is crates.io.
fn publish_url(index: &Index) -> Option<&str> {
	index.url().filter(|url| *url != crate::index::CRATES_IO)
}

/// Stage every registry package in `Cargo.lock` into `staged`, a directory source, from the
/// `.crate` files `cargo fetch` caches, each checked against the lockfile's checksum. Git packages
/// stay out: nothing published depends on one, and one may share a registry package's name and
/// version, as moq's patched `uniffi` does, which `cargo vendor` refuses.
fn vendor(workspace: &Workspace, path: &Path, staged: &Path) -> Result<BTreeMap<String, Vec<Version>>> {
	std::fs::create_dir_all(staged).with_context(|| format!("creating {}", staged.display()))?;
	// One directory per registry Cargo fetched from, named after its URL's hash.
	let home = match std::env::var_os("CARGO_HOME") {
		// Relative to where `cargo fetch` ran.
		Some(home) => workspace.root.join(home),
		None => std::env::home_dir()
			.context("no home directory to find Cargo's in")?
			.join(".cargo"),
	};
	let cache = home.join("registry/cache");
	let registries: Vec<PathBuf> = match std::fs::read_dir(&cache) {
		Ok(dirs) => dirs.map(|d| d.map(|d| d.path())).collect::<Result<_, _>>()?,
		Err(e) if e.kind() == std::io::ErrorKind::NotFound => Vec::new(),
		Err(e) => return Err(e).with_context(|| format!("reading {}", cache.display())),
	};

	let text = std::fs::read_to_string(path).with_context(|| format!("reading {}", path.display()))?;
	let lock: LockFile = toml::from_str(&text).with_context(|| format!("parsing {}", path.display()))?;
	let mut versions = BTreeMap::<_, Vec<_>>::new();
	for package in lock.package {
		let (Some(source), Some(checksum)) = (&package.source, &package.checksum) else {
			continue;
		};
		if !source.starts_with("registry+") && !source.starts_with("sparse+") {
			continue;
		}
		let file = format!("{}-{}.crate", package.name, package.version);
		let bytes = registries
			.iter()
			.filter_map(|dir| std::fs::read(dir.join(&file)).ok())
			.find(|bytes| sha256(bytes) == *checksum)
			.with_context(|| format!("{} holds no {file} with Cargo.lock's checksum", cache.display()))?;
		stage(staged, &package.name, &package.version, &bytes)?;
		versions
			.entry(package.name)
			.or_default()
			.push(Version::parse(&package.version)?);
	}
	Ok(versions)
}

fn sha256(bytes: &[u8]) -> String {
	sha2::Sha256::digest(bytes).iter().map(|b| format!("{b:02x}")).collect()
}

/// The `.crate` checksum a directory source's package records, none for a git package.
fn checksum(dir: &Path) -> Result<Option<String>> {
	#[derive(serde::Deserialize)]
	struct Checksums {
		package: Option<String>,
	}
	let path = dir.join(".cargo-checksum.json");
	let text = std::fs::read_to_string(&path).with_context(|| format!("reading {}", path.display()))?;
	let sums: Checksums = serde_json::from_str(&text).with_context(|| format!("parsing {}", path.display()))?;
	Ok(sums.package)
}

/// Unpack `bytes`, the `.crate` of `name` at `version`, into the directory source `staged`.
/// A package already there, vendored from the registry, must be the same archive.
fn stage(staged: &Path, name: &str, version: impl std::fmt::Display, bytes: &[u8]) -> Result<()> {
	let prefix = format!("{name}-{version}");
	let cksum = sha256(bytes);
	let dir = staged.join(&prefix);
	if dir.exists() {
		let vendored = checksum(&dir)?;
		ensure!(
			vendored.as_deref() == Some(cksum.as_str()),
			"{prefix} is vendored as {vendored:?} but staged as {cksum}"
		);
		return Ok(());
	}
	crate::archive::unpack(bytes, &prefix, &dir).with_context(|| format!("unpacking {prefix}"))?;
	// No file checksums: Cargo checks only the package's, against the lockfile.
	let sums = serde_json::json!({ "files": {}, "package": cksum });
	let path = dir.join(".cargo-checksum.json");
	std::fs::write(&path, sums.to_string()).with_context(|| format!("writing {}", path.display()))
}

/// A Cargo configuration replacing the registries with the staged directory source, removed
/// when dropped so no later Cargo run under it reads a stale stage.
struct Config {
	path: PathBuf,
}

impl Config {
	/// Marks the file as `bump`'s, so one a killed run left is replaced and any other refused.
	const MARKER: &str = "# Written by rust2-release bump, and removed when it finishes.\n";

	/// Write it to `path`, also replacing the registry at `publish`, if any, that `bump` packages for.
	fn write(path: &Path, staged: &Path, publish: Option<&str>) -> Result<Self> {
		match std::fs::read_to_string(path) {
			Ok(old) => ensure!(
				old.starts_with(Self::MARKER),
				"{} exists, and bump needs it for the staged registry: move it elsewhere",
				path.display()
			),
			Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
			Err(e) => return Err(e).with_context(|| format!("reading {}", path.display())),
		}
		let mut text = format!(
			"{}[source.crates-io]\nreplace-with = \"rust2-release-staged\"\n\n[source.rust2-release-staged]\ndirectory = {}\n",
			Self::MARKER,
			toml_edit::Value::from(staged.to_string_lossy().as_ref())
		);
		if let Some(url) = publish {
			text.push_str(&format!(
				"\n[source.rust2-release-registry]\nregistry = {}\nreplace-with = \"rust2-release-staged\"\n",
				toml_edit::Value::from(format!("sparse+{url}"))
			));
		}
		let dir = path.parent().expect("a config file has a directory");
		std::fs::create_dir_all(dir).with_context(|| format!("creating {}", dir.display()))?;
		std::fs::write(path, text).with_context(|| format!("writing {}", path.display()))?;
		Ok(Config {
			path: path.to_path_buf(),
		})
	}
}

impl Drop for Config {
	fn drop(&mut self) {
		let _ = std::fs::remove_file(&self.path);
	}
}

/// Cargo on the workspace, run from its root so its own `.cargo/config.toml` and toolchain apply.
fn cargo(workspace: &Workspace) -> Command {
	command(workspace, std::env::var_os("CARGO").unwrap_or_else(|| "cargo".into()))
}

fn command(workspace: &Workspace, program: impl AsRef<OsStr>) -> Command {
	let mut command = Command::new(program);
	command.current_dir(&workspace.root);
	if std::env::var_os("CARGO_TARGET_DIR").is_none() {
		command.env("CARGO_TARGET_DIR", &workspace.target_dir);
	}
	command
}

/// Run `command`, its stdout on stderr so `--json` output stays clean.
fn run(command: &mut Command) -> Result<()> {
	let status = command
		.stdout(Stdio::from(std::io::stderr()))
		.status()
		.with_context(|| format!("running {:?}", command.get_program()))?;
	ensure!(status.success(), "{:?} exited with {status}", command.get_program());
	Ok(())
}

/// Set each bumped crate's version and raise every path requirement on it that rejects its next
/// version, returning whether any manifest changed. A moved `[workspace.package] version` moves
/// every crate inheriting it, published or not, so each joins `bumps`.
fn edit_manifests(workspace: &Workspace, bumps: &mut Bumps) -> Result<bool> {
	let root = workspace.root.join("Cargo.toml");
	let mut docs: BTreeMap<PathBuf, (String, DocumentMut)> = BTreeMap::new();
	for path in std::iter::once(root.clone()).chain(workspace.crates.iter().map(|c| c.dir.join("Cargo.toml"))) {
		if let std::collections::btree_map::Entry::Vacant(slot) = docs.entry(path) {
			let path = slot.key();
			let text = std::fs::read_to_string(path).with_context(|| format!("reading {}", path.display()))?;
			let doc = text.parse().with_context(|| format!("parsing {}", path.display()))?;
			slot.insert((text, doc));
		}
	}

	// Publishable crates inheriting `[workspace.package] version` must all land on one version.
	let mut inheritors = Vec::new();
	for krate in &workspace.crates {
		let path = krate.dir.join("Cargo.toml");
		let (_, doc) = docs.get_mut(&path).expect("every manifest is loaded");
		let version = &mut doc["package"]["version"];
		let next = bumps.get(&krate.name).map(|(_, next)| next.clone());
		if version.is_none() {
			// Cargo reads a missing version as 0.0.0, which never publishes.
			ensure!(next.is_none(), "{} has no package.version to bump", krate.name);
		} else if version.is_str() {
			if let Some(next) = next {
				set_str(version, &next.to_string());
			}
		} else if version.get("workspace").and_then(Item::as_bool) == Some(true) {
			inheritors.push((krate, next.unwrap_or_else(|| krate.version.clone())));
		} else {
			bail!("{}'s package.version is neither a string nor inherited", krate.name);
		}
	}
	let publishable: Vec<_> = inheritors.iter().filter(|(k, _)| k.publish).collect();
	if let Some((krate, next)) = publishable.first() {
		if publishable.iter().any(|(_, v)| v != next) {
			let list: Vec<String> = publishable.iter().map(|(k, v)| format!("{} {v}", k.name)).collect();
			bail!(
				"release plan disagrees on [workspace.package] version ({})",
				list.join(", ")
			);
		}
		if *next != krate.version {
			let (_, doc) = docs.get_mut(&root).expect("the root manifest is loaded");
			let version = &mut doc["workspace"]["package"]["version"];
			ensure!(version.is_str(), "[workspace.package] version is not a string");
			set_str(version, &next.to_string());
			for (krate, _) in &inheritors {
				bumps.insert(krate.name.clone(), (krate.version.clone(), next.clone()));
			}
		}
	}

	for (path, (_, doc)) in &mut docs {
		let dir = path.parent().expect("a manifest has a directory");
		let context = || format!("editing {}", path.display());
		if let Some(deps) = doc
			.get_mut("workspace")
			.and_then(|w| w.get_mut("dependencies"))
			.and_then(Item::as_table_like_mut)
		{
			requirements(deps, dir, workspace, bumps).with_context(context)?;
		}
		for kind in ["dependencies", "dev-dependencies", "build-dependencies"] {
			if let Some(deps) = doc.get_mut(kind).and_then(Item::as_table_like_mut) {
				requirements(deps, dir, workspace, bumps).with_context(context)?;
			}
		}
		if let Some(targets) = doc.get_mut("target").and_then(Item::as_table_like_mut) {
			for (_, target) in targets.iter_mut() {
				for kind in ["dependencies", "dev-dependencies", "build-dependencies"] {
					if let Some(deps) = target.get_mut(kind).and_then(Item::as_table_like_mut) {
						requirements(deps, dir, workspace, bumps).with_context(context)?;
					}
				}
			}
		}
	}

	let mut edited = false;
	for (path, (text, doc)) in docs {
		let new = doc.to_string();
		if new != text {
			std::fs::write(&path, new).with_context(|| format!("writing {}", path.display()))?;
			edited = true;
		}
	}
	Ok(edited)
}

/// Raise each requirement in `deps` (a manifest in `dir`) on a bumped crate by path that rejects
/// its next version, keeping the requirement's operator. A requirement still accepting it stays.
fn requirements(deps: &mut dyn TableLike, dir: &Path, workspace: &Workspace, bumps: &Bumps) -> Result<()> {
	for (key, item) in deps.iter_mut() {
		let Some(dep) = item.as_table_like_mut() else {
			continue;
		};
		let name = dep
			.get("package")
			.and_then(Item::as_str)
			.unwrap_or(key.get())
			.to_string();
		let (Some((_, next)), Some(krate)) = (bumps.get(&name), workspace.get(&name)) else {
			continue;
		};
		let Some(path) = dep.get("path").and_then(Item::as_str) else {
			continue;
		};
		if crate::workspace::canonicalize(dir.join(path)).ok().as_deref() != Some(krate.dir.as_path()) {
			continue;
		}
		let Some(version) = dep.get_mut("version") else {
			continue;
		};
		let text = version
			.as_str()
			.with_context(|| format!("the version requirement on {name} is not a string"))?;
		let req = VersionReq::parse(text).with_context(|| format!("the requirement {text:?} on {name}"))?;
		if !req.matches(next) {
			set_str(version, &raise(&req, text, next));
		}
	}
	Ok(())
}

/// A requirement on exactly `next`, with `req`'s operator when it has a single one.
pub fn raise(req: &VersionReq, text: &str, next: &Version) -> String {
	let op = match req.comparators.as_slice() {
		[c] if c.op == Op::Exact => "=",
		[c] if c.op == Op::Tilde => "~",
		[c] if c.op == Op::Caret && text.trim_start().starts_with('^') => "^",
		_ => "",
	};
	format!("{op}{next}")
}

/// Replace a string value, keeping its surrounding whitespace and comments.
fn set_str(item: &mut Item, text: &str) {
	let value = item.as_value_mut().expect("a string item is a value");
	let decor = value.decor().clone();
	*value = Value::from(text);
	*value.decor_mut() = decor;
}

/// Refresh `Cargo.lock` for the bumped members with `cargo update --workspace`, which writes it in
/// the exact form `--locked` expects, and refuse any change to a package outside the workspace.
fn update_lock(workspace: &Workspace, bumps: &Bumps) -> Result<()> {
	let path = workspace.root.join("Cargo.lock");
	let before = match std::fs::read_to_string(&path) {
		Ok(text) => text,
		Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(()),
		Err(e) => return Err(e).with_context(|| format!("reading {}", path.display())),
	};
	if bumps.is_empty() {
		return Ok(());
	}
	run(cargo(workspace).args(["update", "--workspace", "--quiet"])).context("cargo update --workspace failed")?;
	let after = std::fs::read_to_string(&path).with_context(|| format!("reading {}", path.display()))?;
	let members: BTreeSet<&str> = workspace.crates.iter().map(|c| c.name.as_str()).collect();
	let (before, after) = (lock_entries(&before)?, lock_entries(&after)?);
	let external = |entries: &BTreeSet<LockEntry>| -> BTreeSet<LockEntry> {
		entries
			.iter()
			.filter(|e| e.source.is_some() || !members.contains(e.name.as_str()))
			.cloned()
			.collect()
	};
	let (was, now) = (external(&before), external(&after));
	ensure!(
		was == now,
		"cargo update --workspace changed packages outside the workspace: removed {:?}, added {:?}",
		was.difference(&now).collect::<Vec<_>>(),
		now.difference(&was).collect::<Vec<_>>()
	);
	for (name, (_, next)) in bumps {
		ensure!(
			after
				.iter()
				.any(|e| e.name == *name && e.version == next.to_string() && e.source.is_none()),
			"Cargo.lock does not list {name} {next} after cargo update --workspace"
		);
	}
	Ok(())
}

#[derive(serde::Deserialize)]
struct LockFile {
	#[serde(default)]
	package: Vec<LockEntry>,
}

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, serde::Deserialize)]
struct LockEntry {
	name: String,
	version: String,
	source: Option<String>,
	checksum: Option<String>,
}

fn lock_entries(text: &str) -> Result<BTreeSet<LockEntry>> {
	let lock: LockFile = toml::from_str(text).context("parsing Cargo.lock")?;
	ensure!(!lock.package.is_empty(), "Cargo.lock lists no [[package]]");
	Ok(lock.package.into_iter().collect())
}

fn validate(workspace: &Workspace) -> Result<PathBuf> {
	let root = git::toplevel(&workspace.root)?;
	ensure_clean(&root)?;
	// `bump` and `publish` run Cargo with `--locked`, which a lockfile git doesn't hold can't
	// satisfy in a fresh checkout.
	git::git(&workspace.root, &["ls-files", "--error-unmatch", "Cargo.lock"]).with_context(|| {
		format!(
			"{} has no committed Cargo.lock, which bump and publish need",
			workspace.root.display()
		)
	})?;
	Ok(root)
}

/// Refuse a repository with anything to commit or a git operation in progress, so a failed
/// bump's changes are the bump's and its hook's alone.
fn ensure_clean(root: &Path) -> Result<()> {
	for (state, operation) in [
		("MERGE_HEAD", "merge"),
		("CHERRY_PICK_HEAD", "cherry-pick"),
		("REVERT_HEAD", "revert"),
		("rebase-merge", "rebase"),
		("rebase-apply", "rebase"),
		// A multi-commit cherry-pick or revert, even once a conflict is committed by hand.
		("sequencer", "cherry-pick or revert sequence"),
	] {
		let path = root.join(git::git(root, &["rev-parse", "--git-path", state])?.trim());
		ensure!(
			!path.exists(),
			"a {operation} is in progress; finish or abort it before bumping"
		);
	}
	let dirty = status(root)?;
	ensure!(
		dirty.is_empty(),
		"bump needs a working tree with nothing to commit; commit or stash: {}",
		dirty.join(", ")
	);
	Ok(())
}

/// Every path git would commit or reports untracked, relative to `root`.
fn status(root: &Path) -> Result<Vec<String>> {
	let out = git::git(
		root,
		&[
			"status",
			"--porcelain=v1",
			"-z",
			"--untracked-files=all",
			"--no-renames",
		],
	)?;
	Ok(out
		.split('\0')
		.filter(|entry| entry.len() > 3)
		.map(|entry| entry[3..].to_string())
		.collect())
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn raise_keeps_the_operator() {
		let next = Version::new(0, 2, 0);
		for (text, want) in [
			("0.1.0", "0.2.0"),
			("0.1", "0.2.0"),
			("^0.1.3", "^0.2.0"),
			("=0.1.0", "=0.2.0"),
			("~0.1.0", "~0.2.0"),
			(">=0.1, <0.2", "0.2.0"),
		] {
			assert_eq!(raise(&VersionReq::parse(text).unwrap(), text, &next), want, "{text}");
		}
	}
}
