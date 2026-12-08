//! Running git for every command.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::process::Command;

use anyhow::{Context, Result, bail, ensure};

/// Run git in `dir`, returning its stdout.
pub fn git(dir: &Path, args: &[&str]) -> Result<String> {
	let output = Command::new("git")
		.arg("-C")
		.arg(dir)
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

/// The root of the repository holding `dir`.
pub fn toplevel(dir: &Path) -> Result<PathBuf> {
	let top = git(dir, &["rev-parse", "--show-toplevel"])
		.with_context(|| format!("{} is not in a git repository", dir.display()))?;
	Ok(crate::workspace::canonicalize(top.trim())?)
}

/// The commit `rev` names.
pub fn commit(dir: &Path, rev: &str) -> Result<String> {
	let sha = git(dir, &["rev-parse", "--verify", "--quiet", &format!("{rev}^{{commit}}")])
		.with_context(|| format!("{rev} names no commit"))?;
	Ok(sha.trim().to_string())
}

/// Whether the repository has commit `ancestor` and it is in `commit`'s history.
pub fn is_ancestor(dir: &Path, ancestor: &str, commit: &str) -> Result<bool> {
	let run = |args: &[&str]| {
		Command::new("git")
			.arg("-C")
			.arg(dir)
			.args(args)
			.output()
			.context("running git")
	};
	if !run(&["cat-file", "-e", &format!("{ancestor}^{{commit}}")])?
		.status
		.success()
	{
		return Ok(false);
	}
	let output = run(&["merge-base", "--is-ancestor", ancestor, commit])?;
	match output.status.code() {
		Some(0) => Ok(true),
		Some(1) => Ok(false),
		_ => bail!(
			"git merge-base --is-ancestor {ancestor} {commit} failed:\n{}",
			String::from_utf8_lossy(&output.stderr)
		),
	}
}

/// The tree merging `theirs` into `ours` makes, or `Err` naming the conflicted paths.
pub fn merge_tree(dir: &Path, ours: &str, theirs: &str) -> Result<std::result::Result<String, String>> {
	let output = Command::new("git")
		.arg("-C")
		.arg(dir)
		.args(["merge-tree", "--write-tree", "--name-only", ours, theirs])
		.output()
		.context("running git merge-tree")?;
	let stdout = String::from_utf8(output.stdout).context("git printed non-UTF-8")?;
	match output.status.code() {
		Some(0) => Ok(Ok(stdout.trim().to_string())),
		// The tree, then each conflicted path and git's messages.
		Some(1) => Ok(Err(stdout
			.split_once('\n')
			.map_or("", |(_, rest)| rest.trim_end())
			.to_string())),
		_ => bail!(
			"git merge-tree {ours} {theirs} failed:\n{}",
			String::from_utf8_lossy(&output.stderr)
		),
	}
}

/// A merge commit of `theirs` into `ours` that no ref names, failing on a conflict.
pub fn trial_merge(dir: &Path, ours: &str, theirs: &str) -> Result<String> {
	let (ours, theirs) = (commit(dir, ours)?, commit(dir, theirs)?);
	let tree = match merge_tree(dir, &ours, &theirs)? {
		Ok(tree) => tree,
		Err(conflicts) => bail!("merging {theirs} into {ours} conflicts:\n{conflicts}"),
	};
	let message = format!("Trial merge of {theirs} into {ours}");
	let output = Command::new("git")
		.arg("-C")
		.arg(dir)
		.args([
			"commit-tree",
			"--no-gpg-sign",
			&tree,
			"-p",
			&ours,
			"-p",
			&theirs,
			"-m",
			&message,
		])
		// No identity need be configured for a commit nothing keeps.
		.envs([
			("GIT_AUTHOR_NAME", "rust2-release"),
			("GIT_AUTHOR_EMAIL", "rust2-release@localhost"),
			("GIT_COMMITTER_NAME", "rust2-release"),
			("GIT_COMMITTER_EMAIL", "rust2-release@localhost"),
		])
		.output()
		.context("running git commit-tree")?;
	ensure!(
		output.status.success(),
		"git commit-tree failed:\n{}",
		String::from_utf8_lossy(&output.stderr)
	);
	Ok(String::from_utf8(output.stdout)
		.context("git printed non-UTF-8")?
		.trim()
		.to_string())
}

/// Where the release commit is checked out.
pub enum Checkout {
	Here(PathBuf),
	/// A detached worktree, removed on drop.
	Worktree {
		root: PathBuf,
		dir: PathBuf,
		_scratch: tempfile::TempDir,
	},
}

impl Checkout {
	pub fn worktree(root: &Path, commit: &str) -> Result<Self> {
		let scratch = tempfile::tempdir()?;
		let dir = scratch.path().join("checkout");
		let path = dir.to_str().context("a non-UTF-8 temporary directory")?;
		git(root, &["worktree", "add", "--quiet", "--detach", path, commit])?;
		Ok(Checkout::Worktree {
			root: root.to_path_buf(),
			dir,
			_scratch: scratch,
		})
	}

	pub fn dir(&self) -> &Path {
		match self {
			Checkout::Here(dir) | Checkout::Worktree { dir, .. } => dir,
		}
	}
}

impl Drop for Checkout {
	fn drop(&mut self) {
		if let Checkout::Worktree { root, dir, .. } = self
			&& let Some(path) = dir.to_str()
			&& let Err(e) = git(root, &["worktree", "remove", "--force", path])
		{
			eprintln!("warning: {e:#}");
		}
	}
}

/// Each tag on `origin`, and the commit it points at.
pub fn remote_tags(root: &Path) -> Result<BTreeMap<String, String>> {
	let mut tags = BTreeMap::new();
	for line in git(root, &["ls-remote", "--tags", "origin"])?.lines() {
		let Some((sha, name)) = line.split_once('\t') else {
			continue;
		};
		let Some(name) = name.strip_prefix("refs/tags/") else {
			continue;
		};
		// An annotated tag's `^{}` line names the commit it points at, and wins.
		match name.strip_suffix("^{}") {
			Some(name) => {
				tags.insert(name.to_string(), sha.to_string());
			}
			None => {
				tags.entry(name.to_string()).or_insert_with(|| sha.to_string());
			}
		}
	}
	Ok(tags)
}
