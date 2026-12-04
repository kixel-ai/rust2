//! `rust2-release bump`: apply the plan to the manifests and `Cargo.lock`, run the `post-bump`
//! hook, and package every crate to publish, restoring the tree if any step fails.

use std::collections::{BTreeMap, BTreeSet};
use std::io::Write;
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
	if let Err(e) = apply(&workspace, &mut bumps, &release) {
		return Err(match snapshot.restore() {
			Ok(()) => e.context("bump failed and restored every file"),
			Err(restore) => e.context(format!("bump failed, and restoring the tree failed too: {restore:#}")),
		});
	}
	Ok(plan)
}

fn apply(workspace: &Workspace, bumps: &mut Bumps, release: &[String]) -> Result<()> {
	let edited = edit_manifests(workspace, bumps)?;
	update_lock(workspace, bumps)?;
	if edited && let Some(hook) = &workspace.config.post_bump {
		run(Command::new(&hook[0]).args(&hook[1..]).current_dir(&workspace.root))
			.context("[workspace.metadata.release] post-bump failed")?;
	}
	// Packaging the batch together resolves each crate's unpublished siblings from Cargo's
	// local overlay rather than crates.io. The bump itself is uncommitted, hence `--allow-dirty`.
	let mut cargo = cargo(workspace);
	cargo.args(["package", "--locked", "--allow-dirty"]);
	for name in release {
		cargo.args(["-p", name]);
	}
	run(&mut cargo).context("cargo package failed")
}

/// Cargo on the workspace, run from its root so its own `.cargo/config.toml` and toolchain apply.
fn cargo(workspace: &Workspace) -> Command {
	let mut cargo = Command::new(std::env::var_os("CARGO").unwrap_or_else(|| "cargo".into()));
	cargo.current_dir(&workspace.root);
	cargo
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

	// Published crates inheriting `[workspace.package] version` must all land on one version.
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
	let published: Vec<_> = inheritors.iter().filter(|(k, _)| k.publish).collect();
	if let Some((krate, next)) = published.first() {
		if published.iter().any(|(_, v)| v != next) {
			let list: Vec<String> = published.iter().map(|(k, v)| format!("{} {v}", k.name)).collect();
			bail!(
				"crates inheriting [workspace.package] version plan different versions ({}); give each its own version",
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

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
struct LockEntry {
	name: String,
	version: String,
	source: Option<String>,
	checksum: Option<String>,
}

fn lock_entries(text: &str) -> Result<BTreeSet<LockEntry>> {
	let lock: toml::Table = text.parse().context("parsing Cargo.lock")?;
	let field = |p: &toml::Value, k: &str| p.get(k).and_then(toml::Value::as_str).map(str::to_string);
	lock.get("package")
		.and_then(toml::Value::as_array)
		.context("Cargo.lock lists no [[package]]")?
		.iter()
		.map(|p| {
			Ok(LockEntry {
				name: field(p, "name").context("a Cargo.lock package has no name")?,
				version: field(p, "version").context("a Cargo.lock package has no version")?,
				source: field(p, "source"),
				checksum: field(p, "checksum"),
			})
		})
		.collect()
}

/// The files git would commit that differ from its index, as they were, so a failed bump puts
/// the tree back exactly: those are restored, and any other file it changed returns to the index.
struct Snapshot {
	root: PathBuf,
	/// Paths `git status` reported, relative to `root`, with their contents where they exist.
	dirty: BTreeMap<String, Option<File>>,
	/// Ignored paths (a directory ending in `/`), which a hook unignoring them must not lose.
	ignored: Vec<String>,
	/// Git's index file, its bytes, and its modification time, which a hook may stage into.
	index: (PathBuf, Vec<u8>, std::time::SystemTime),
}

enum File {
	Data(Vec<u8>, std::fs::Permissions),
	Link(PathBuf),
	/// A submodule or other directory git lists as one path, left alone.
	Other,
}

impl Snapshot {
	fn take(root: &Path) -> Result<Self> {
		let mut dirty = BTreeMap::new();
		for path in status(root)? {
			let full = root.join(&path);
			let file = match std::fs::symlink_metadata(&full) {
				Ok(meta) if meta.is_symlink() => Some(File::Link(std::fs::read_link(&full)?)),
				Ok(meta) if meta.is_file() => Some(File::Data(
					std::fs::read(&full).with_context(|| format!("reading {}", full.display()))?,
					meta.permissions(),
				)),
				Ok(_) => Some(File::Other),
				Err(e) if e.kind() == std::io::ErrorKind::NotFound => None,
				Err(e) => return Err(e).with_context(|| format!("reading {}", full.display())),
			};
			dirty.insert(path, file);
		}
		let ignored = git::git(
			root,
			&[
				"ls-files",
				"-z",
				"--others",
				"--ignored",
				"--exclude-standard",
				"--directory",
			],
		)?
		.split('\0')
		.filter(|p| !p.is_empty())
		.map(str::to_string)
		.collect();
		let index = root.join(git::git(root, &["rev-parse", "--git-path", "index"])?.trim());
		let bytes = std::fs::read(&index).with_context(|| format!("reading {}", index.display()))?;
		let modified = std::fs::metadata(&index)?.modified()?;
		Ok(Snapshot {
			root: root.to_path_buf(),
			dirty,
			ignored,
			index: (index, bytes, modified),
		})
	}

	fn restore(&self) -> Result<()> {
		// The index keeps its old modification time too: git trusts a file's stat only when it
		// predates the index, so a fresh time would hide a same-size edit made in the same tick.
		// Written through git's lockfile and renamed into place, so an interruption never leaves a
		// truncated index, and a git command holding the lock fails the restore loudly.
		let (index, bytes, modified) = &self.index;
		let mut lock = index.as_os_str().to_owned();
		lock.push(".lock");
		let lock = PathBuf::from(lock);
		let mut file = std::fs::File::options()
			.write(true)
			.create_new(true)
			.open(&lock)
			.with_context(|| format!("creating {}", lock.display()))?;
		let written = file
			.write_all(bytes)
			.and_then(|()| file.set_modified(*modified))
			.and_then(|()| file.sync_all());
		drop(file);
		if let Err(e) = written.and_then(|()| std::fs::rename(&lock, index)) {
			let _ = std::fs::remove_file(&lock);
			return Err(e).with_context(|| format!("restoring {}", index.display()));
		}
		// Each tracked path's mode and blob in the restored index.
		let mut tracked = BTreeMap::new();
		for entry in git::git(&self.root, &["ls-files", "-z", "--stage"])?.split('\0') {
			if let Some((meta, path)) = entry.split_once('\t')
				&& let [mode, blob, _] = meta.split(' ').collect::<Vec<_>>()[..]
			{
				tracked.insert(path.to_string(), (mode.to_string(), blob.to_string()));
			}
		}
		let changed: Vec<String> = status(&self.root)?
			.into_iter()
			.filter(|path| !self.dirty.contains_key(path))
			.collect();
		// New files go first, so a file the hook put where a tracked directory was is gone
		// before that directory's files come back.
		for path in changed.iter().filter(|path| !tracked.contains_key(*path)) {
			if !self
				.ignored
				.iter()
				.any(|i| path == i || (i.ends_with('/') && path.starts_with(i.as_str())))
			{
				let full = self.root.join(path);
				std::fs::remove_file(&full).with_context(|| format!("removing {}", full.display()))?;
			}
		}
		for path in &changed {
			if let Some((mode, blob)) = tracked.get(path) {
				// Written from the blob, since `git checkout-index` skips a file whose stat the
				// index still matches even when its content changed.
				self.checkout(path, mode, blob)?;
			}
		}
		for (path, file) in &self.dirty {
			let full = self.root.join(path);
			if !matches!(file, Some(File::Other)) {
				clear_dir(&full)?;
			}
			let current = std::fs::symlink_metadata(&full);
			match file {
				None => {
					if current.is_ok() {
						std::fs::remove_file(&full).with_context(|| format!("removing {}", full.display()))?;
					}
				}
				Some(File::Data(bytes, permissions)) => {
					let same =
						current.as_ref().is_ok_and(|m| m.is_file()) && std::fs::read(&full).is_ok_and(|b| b == *bytes);
					if !same {
						if current.is_ok_and(|m| m.is_symlink()) {
							std::fs::remove_file(&full)?;
						}
						if let Some(parent) = full.parent() {
							std::fs::create_dir_all(parent)?;
						}
						std::fs::write(&full, bytes).with_context(|| format!("restoring {}", full.display()))?;
					}
					std::fs::set_permissions(&full, permissions.clone())?;
				}
				Some(File::Link(target)) => {
					if std::fs::read_link(&full).ok().as_ref() != Some(target) {
						if current.is_ok() {
							std::fs::remove_file(&full)?;
						}
						if let Some(parent) = full.parent() {
							std::fs::create_dir_all(parent)?;
						}
						symlink(target, &full).with_context(|| format!("restoring {}", full.display()))?;
					}
				}
				Some(File::Other) => {}
			}
		}
		Ok(())
	}
}

impl Snapshot {
	/// Write `path` as the index holds it: blob `blob` with git mode `mode`.
	fn checkout(&self, path: &str, mode: &str, blob: &str) -> Result<()> {
		let full = self.root.join(path);
		if mode == "160000" {
			// A submodule, which a bump never touches.
			return Ok(());
		}
		// A file goes through the checkout filters (LFS, `eol`, `ident`) as `git checkout` would;
		// a symlink's blob is its target as is.
		let mut git = Command::new("git");
		git.arg("-C").arg(&self.root).arg("cat-file");
		if mode == "120000" {
			git.args(["blob", blob]);
		} else {
			git.arg("--filters").arg(format!("--path={path}")).arg(blob);
		}
		let output = git.output().context("running git cat-file")?;
		ensure!(
			output.status.success(),
			"git cat-file {blob} for {path} failed:\n{}",
			String::from_utf8_lossy(&output.stderr)
		);
		clear_dir(&full)?;
		if std::fs::symlink_metadata(&full).is_ok() {
			std::fs::remove_file(&full).with_context(|| format!("removing {}", full.display()))?;
		}
		if let Some(parent) = full.parent() {
			std::fs::create_dir_all(parent)?;
		}
		if mode == "120000" {
			let target = String::from_utf8(output.stdout).context("a symlink target is not UTF-8")?;
			return symlink(Path::new(&target), &full).with_context(|| format!("restoring {}", full.display()));
		}
		std::fs::write(&full, &output.stdout).with_context(|| format!("restoring {}", full.display()))?;
		#[cfg(unix)]
		if mode == "100755" {
			use std::os::unix::fs::PermissionsExt;
			std::fs::set_permissions(&full, std::fs::Permissions::from_mode(0o755))?;
		}
		Ok(())
	}
}

/// Remove a directory a hook put at `path`, where the snapshot held a file or nothing. Everything
/// in it is the hook's, since nothing stood there before.
fn clear_dir(path: &Path) -> Result<()> {
	if std::fs::symlink_metadata(path).is_ok_and(|m| m.is_dir()) {
		std::fs::remove_dir_all(path).with_context(|| format!("removing {}", path.display()))?;
	}
	Ok(())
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

/// Paths under `root` that differ from git's index, untracked files included, relative to `root`.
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
