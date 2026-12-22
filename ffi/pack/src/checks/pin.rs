//! Which rust2 commits a release may be built by.

use std::process::Command;

use anyhow::{Result, ensure};

use super::output;

#[cfg(test)]
mod test;

/// The commit rust2's `release` branch was created at, its oldest cut: the first-parent history
/// before it is `main`'s, which no release published as it stands.
const ROOT: &str = "250bf78b9bf9c4354c8f1fb9f9783c0d9ba19709";

/// Fail unless `sha` is a cut on `repo`'s `release`.
pub fn check(repo: &str, sha: &str) -> Result<()> {
	cut(repo, sha, ROOT)
}

/// Fail unless `sha` is `root` or a commit on `release`'s first-parent history after it: a
/// promotion or backport whose std versions the freeze keeps exactly as `release` publishes
/// them, not a `main` commit a promotion merged in.
fn cut(repo: &str, sha: &str, root: &str) -> Result<()> {
	ensure!(
		sha.len() == 40 && sha.bytes().all(|byte| matches!(byte, b'0'..=b'9' | b'a'..=b'f')),
		"'{sha}' is no full commit SHA: pin rust2 by one"
	);
	let dir = tempfile::tempdir()?;
	let git = || {
		let mut git = Command::new("git");
		git.arg("-C").arg(dir.path());
		git
	};
	output(git().args(["init", "-q"]))?;
	// Commits alone: the history, not its files.
	output(git().args(["fetch", "-q", "--filter=tree:0", repo, "release"]))?;
	let rooted = git()
		.args(["merge-base", "--is-ancestor", root, "FETCH_HEAD"])
		.output()?;
	ensure!(
		rooted.status.success(),
		"{repo}'s release branch lacks its root cut {root}"
	);
	let cuts = output(git().args(["rev-list", "--first-parent", "FETCH_HEAD", &format!("^{root}")]))?;
	ensure!(
		sha == root || String::from_utf8(cuts)?.lines().any(|cut| cut == sha),
		"rust2 {sha} is no cut on {repo}'s release branch, so a tagged build refuses it: pin a commit on release's \
		 first-parent history, such as its tip"
	);
	Ok(())
}
