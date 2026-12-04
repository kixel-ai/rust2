//! Running git for `bump` and `publish`.

use std::path::{Path, PathBuf};
use std::process::Command;

use anyhow::{Context, Result, ensure};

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
	Ok(std::fs::canonicalize(top.trim())?)
}

/// The commit `rev` names.
pub fn commit(dir: &Path, rev: &str) -> Result<String> {
	let sha = git(dir, &["rev-parse", "--verify", "--quiet", &format!("{rev}^{{commit}}")])
		.with_context(|| format!("{rev} names no commit"))?;
	Ok(sha.trim().to_string())
}
