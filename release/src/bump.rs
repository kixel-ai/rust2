//! `rust2-release bump`: apply the plan to the manifests and `Cargo.lock`, run the `post-bump`
//! hook, and package every crate to publish, leaving the tree for inspection if any step fails.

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
	let workspace = Workspace::load(manifest)?;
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
	let plan = plan::plan(manifest, index)?;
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
	apply(&workspace, index, &mut bumps, &release).with_context(|| {
		format!(
			"bump failed and left the tree as it is in {}: inspect it and keep any local data the hook moved, then restore it with `git reset --hard && git clean -fd`",
			root.display()
		)
	})?;
	Ok(plan)
}

fn apply(workspace: &Workspace, index: &Index, bumps: &mut Bumps, release: &[String]) -> Result<()> {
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
	if let Some(url) = index.url().filter(|url| *url != crate::index::CRATES_IO) {
		// Packaged for the registry it publishes to, as `publish` names it.
		cargo
			.args(["--registry", "rust2-release"])
			.env("CARGO_REGISTRIES_RUST2_RELEASE_INDEX", format!("sparse+{url}"));
	}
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
