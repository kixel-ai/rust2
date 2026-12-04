//! `rust2-release bump`: apply the plan to the manifests and `Cargo.lock`, run the `post-bump`
//! hook, and package every crate to publish, restoring the tree if any step fails.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use anyhow::{Context, Result, bail, ensure};
use semver::{Op, Version, VersionReq};
use toml_edit::{DocumentMut, Item, TableLike, Value};

use crate::git;
use crate::index::Index;
use crate::plan::{self, Plan};
use crate::workspace::Workspace;

/// Each bumped crate's `(current, next)` version.
type Bumps = BTreeMap<String, (Version, Version)>;

/// Bump the workspace at `manifest` to its plan against `index`, returning the plan.
pub fn bump(manifest: Option<&Path>, index: &Index) -> Result<Plan> {
	let plan = plan::plan(manifest, index)?;
	let workspace = Workspace::load(manifest)?;
	let mut bumps = Bumps::new();
	let mut release = Vec::new();
	for krate in &plan.crates {
		let (current, next) = (Version::parse(&krate.current)?, Version::parse(&krate.next)?);
		if current != next {
			bumps.insert(krate.name.clone(), (current, next));
		}
		if krate.published.as_deref() != Some(krate.next.as_str()) {
			release.push(krate.name.clone());
		}
	}
	if release.is_empty() {
		return Ok(plan);
	}
	let snapshot = Snapshot::take(&git::toplevel(&workspace.root)?)?;
	if let Err(e) = apply(&workspace, &bumps, &release) {
		return Err(match snapshot.restore() {
			Ok(()) => e.context("bump failed and restored every file"),
			Err(restore) => e.context(format!("bump failed, and restoring the tree failed too: {restore:#}")),
		});
	}
	Ok(plan)
}

fn apply(workspace: &Workspace, bumps: &Bumps, release: &[String]) -> Result<()> {
	let edited = edit_manifests(workspace, bumps)?;
	edit_lock(&workspace.root.join("Cargo.lock"), bumps)?;
	if edited && let Some(hook) = &workspace.config.post_bump {
		run(Command::new(&hook[0]).args(&hook[1..]).current_dir(&workspace.root))
			.context("[workspace.metadata.release] post-bump failed")?;
	}
	// Packaging the batch together resolves each crate's unpublished siblings from Cargo's
	// local overlay rather than crates.io. The bump itself is uncommitted, hence `--allow-dirty`.
	let mut cargo = Command::new(std::env::var_os("CARGO").unwrap_or_else(|| "cargo".into()));
	cargo
		.args(["package", "--locked", "--allow-dirty", "--manifest-path"])
		.arg(workspace.root.join("Cargo.toml"));
	for name in release {
		cargo.args(["-p", name]);
	}
	run(&mut cargo).context("cargo package failed")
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
/// version, returning whether any manifest changed.
fn edit_manifests(workspace: &Workspace, bumps: &Bumps) -> Result<bool> {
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

	// Crates inheriting `[workspace.package] version` must all land on one version.
	let mut inheritors = Vec::new();
	for krate in &workspace.crates {
		let path = krate.dir.join("Cargo.toml");
		let (_, doc) = docs.get_mut(&path).expect("every manifest is loaded");
		let version = &mut doc["package"]["version"];
		let next = bumps.get(&krate.name).map(|(_, next)| next);
		if version.is_str() {
			if let Some(next) = next {
				set_str(version, &next.to_string());
			}
		} else if version.get("workspace").and_then(Item::as_bool) == Some(true) {
			if krate.publish {
				inheritors.push((krate.name.as_str(), next.unwrap_or(&krate.version)));
			}
		} else {
			bail!("{}'s package.version is neither a string nor inherited", krate.name);
		}
	}
	if let Some((_, next)) = inheritors.first() {
		if inheritors.iter().any(|(_, v)| v != next) {
			let list: Vec<String> = inheritors.iter().map(|(name, v)| format!("{name} {v}")).collect();
			bail!(
				"crates inheriting [workspace.package] version plan different versions ({}); give each its own version",
				list.join(", ")
			);
		}
		let (_, doc) = docs.get_mut(&root).expect("the root manifest is loaded");
		let version = &mut doc["workspace"]["package"]["version"];
		if version.as_str() != Some(next.to_string().as_str()) {
			ensure!(version.is_str(), "[workspace.package] version is not a string");
			set_str(version, &next.to_string());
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
		if std::fs::canonicalize(dir.join(path)).ok().as_deref() != Some(krate.dir.as_path()) {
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
fn raise(req: &VersionReq, text: &str, next: &Version) -> String {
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

/// Move each bumped member's `Cargo.lock` entry and every reference to it to its next version,
/// leaving every other entry, external dependencies included, as it is.
fn edit_lock(path: &Path, bumps: &Bumps) -> Result<()> {
	let text = match std::fs::read_to_string(path) {
		Ok(text) => text,
		Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(()),
		Err(e) => return Err(e).with_context(|| format!("reading {}", path.display())),
	};
	let mut doc: DocumentMut = text.parse().with_context(|| format!("parsing {}", path.display()))?;
	let packages = doc
		.get_mut("package")
		.and_then(Item::as_array_of_tables_mut)
		.context("Cargo.lock lists no [[package]]")?;
	let entry = |t: &toml_edit::Table| {
		(
			t.get("name").and_then(Item::as_str).unwrap_or_default().to_string(),
			t.get("version").and_then(Item::as_str).unwrap_or_default().to_string(),
			t.contains_key("source"),
		)
	};
	for (name, (current, next)) in bumps {
		let mut found = false;
		let mut versions = Vec::new();
		for (n, v, source) in packages.iter().map(entry) {
			if n != *name {
				continue;
			}
			ensure!(
				v != next.to_string(),
				"Cargo.lock already lists {name} {next}, so it cannot move the workspace's {name} there"
			);
			found |= v == current.to_string() && !source;
			versions.push(Version::parse(&v)?);
		}
		ensure!(
			found,
			"Cargo.lock lacks workspace member {name} {current}; refresh it with cargo first"
		);
		// Cargo orders same-named entries by version, and `--locked` compares the file's text.
		let rank = |v: &Version| versions.iter().filter(|o| *o < v).count();
		let mut moved = versions.clone();
		let at = moved.iter().position(|v| v == current).expect("found above");
		moved[at] = next.clone();
		ensure!(
			rank(current) == moved.iter().filter(|o| *o < next).count(),
			"moving {name} {current} to {next} would reorder its Cargo.lock entries; refresh it with cargo"
		);
	}
	for table in packages.iter_mut() {
		let (name, version, source) = entry(table);
		if let Some((current, next)) = bumps.get(&name)
			&& !source
			&& version == current.to_string()
		{
			set_str(table.get_mut("version").expect("read above"), &next.to_string());
		}
		let Some(deps) = table.get_mut("dependencies").and_then(Item::as_array_mut) else {
			continue;
		};
		for dep in deps.iter_mut() {
			// A reference names a version only to tell same-named entries apart, and a source only
			// for an entry that has one, which a workspace member does not.
			let Some((name, version)) = dep.as_str().and_then(|d| d.split_once(' ')) else {
				continue;
			};
			if let Some((current, next)) = bumps.get(name)
				&& version == current.to_string()
			{
				let decor = dep.decor().clone();
				*dep = Value::from(format!("{name} {next}"));
				*dep.decor_mut() = decor;
			}
		}
	}
	let new = doc.to_string();
	if new != text {
		std::fs::write(path, new).with_context(|| format!("writing {}", path.display()))?;
	}
	Ok(())
}

/// Every file git would commit, as it was, so a failed bump puts the tree back exactly.
struct Snapshot {
	root: PathBuf,
	files: BTreeMap<PathBuf, File>,
}

enum File {
	Data(Vec<u8>, std::fs::Permissions),
	Link(PathBuf),
}

impl Snapshot {
	fn take(root: &Path) -> Result<Self> {
		let mut files = BTreeMap::new();
		for path in listing(root)? {
			let meta = match std::fs::symlink_metadata(&path) {
				Ok(meta) => meta,
				// A tracked file already deleted, which restoring keeps deleted.
				Err(e) if e.kind() == std::io::ErrorKind::NotFound => continue,
				Err(e) => return Err(e).with_context(|| format!("reading {}", path.display())),
			};
			let file = if meta.is_symlink() {
				File::Link(std::fs::read_link(&path)?)
			} else if meta.is_file() {
				File::Data(
					std::fs::read(&path).with_context(|| format!("reading {}", path.display()))?,
					meta.permissions(),
				)
			} else {
				// A submodule, which git lists as one path.
				continue;
			};
			files.insert(path, file);
		}
		Ok(Snapshot {
			root: root.to_path_buf(),
			files,
		})
	}

	fn restore(&self) -> Result<()> {
		for path in listing(&self.root)? {
			if !self.files.contains_key(&path)
				&& std::fs::symlink_metadata(&path).is_ok_and(|m| m.is_file() || m.is_symlink())
			{
				std::fs::remove_file(&path).with_context(|| format!("removing {}", path.display()))?;
			}
		}
		for (path, file) in &self.files {
			if let Some(parent) = path.parent() {
				std::fs::create_dir_all(parent)?;
			}
			match file {
				File::Data(bytes, permissions) => {
					let same = std::fs::symlink_metadata(path).is_ok_and(|m| m.is_file())
						&& std::fs::read(path).is_ok_and(|b| b == *bytes);
					if !same {
						if std::fs::symlink_metadata(path).is_ok_and(|m| m.is_symlink()) {
							std::fs::remove_file(path)?;
						}
						std::fs::write(path, bytes).with_context(|| format!("restoring {}", path.display()))?;
					}
					std::fs::set_permissions(path, permissions.clone())?;
				}
				File::Link(target) => {
					if std::fs::read_link(path).ok().as_ref() != Some(target) {
						let _ = std::fs::remove_file(path);
						symlink(target, path).with_context(|| format!("restoring {}", path.display()))?;
					}
				}
			}
		}
		Ok(())
	}
}

#[cfg(unix)]
fn symlink(target: &Path, path: &Path) -> std::io::Result<()> {
	std::os::unix::fs::symlink(target, path)
}

#[cfg(not(unix))]
fn symlink(_: &Path, path: &Path) -> std::io::Result<()> {
	Err(std::io::Error::other(format!(
		"cannot restore symlink {} on this platform",
		path.display()
	)))
}

/// Tracked and untracked, unignored files under `root`.
fn listing(root: &Path) -> Result<BTreeSet<PathBuf>> {
	let out = git::git(root, &["ls-files", "-z", "--cached", "--others", "--exclude-standard"])?;
	Ok(out
		.split('\0')
		.filter(|p| !p.is_empty())
		.map(|p| root.join(p))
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
