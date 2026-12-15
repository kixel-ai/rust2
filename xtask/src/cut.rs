//! Preview a promotion from main and build the merge commit the release queue verifies.

use std::collections::{BTreeMap, BTreeSet};
use std::ffi::OsString;
use std::fmt::Write as _;
use std::io::Write as _;
use std::process::Stdio;

use crate::project::output;
use crate::{Error, Repo, Result, Toolchain, run, status};

const STD: &str = "ffi/release/std.json";
const STD_CRATE: &str = "rust2-std";
const ZLIB: &str = "rust2-zlib";

#[derive(Debug, PartialEq, Eq)]
pub struct Cut {
	dry_run: bool,
	commit: Option<String>,
}

pub fn parse(args: Vec<OsString>) -> Result<Cut> {
	let mut cut = Cut {
		dry_run: false,
		commit: None,
	};
	for arg in args {
		match arg.to_str() {
			Some("--dry-run") => cut.dry_run = true,
			Some(s) if !s.is_empty() && !s.starts_with('-') && cut.commit.is_none() => cut.commit = Some(s.to_owned()),
			_ => {
				return Err(Error::msg(format!(
					"usage: just cut [--dry-run] [SHA], unexpected {arg:?}"
				)));
			}
		}
	}
	Ok(cut)
}

impl Cut {
	pub fn run(self, repo: &Repo) -> Result<()> {
		git(
			repo,
			&[
				"fetch",
				"--quiet",
				"origin",
				"+refs/heads/main:refs/remotes/origin/main",
				"+refs/heads/release:refs/remotes/origin/release",
			],
		)?;
		let rev = self.commit.as_deref().unwrap_or("refs/remotes/origin/main");
		let sha = git(
			repo,
			&[
				"rev-parse",
				"--verify",
				"--quiet",
				"--end-of-options",
				&format!("{rev}^{{commit}}"),
			],
		)
		.map_err(|_| Error::msg(format!("{rev} names no commit")))?;
		let sha = sha.trim();
		// Pin both parents before previewing, even if another fetch advances the release ref.
		let release = git(repo, &["rev-parse", "--verify", "refs/remotes/origin/release^{commit}"])?;
		let release = release.trim();
		let ancestor = |rev| probe(repo, &["merge-base", "--is-ancestor", sha, rev]);
		if ancestor("refs/remotes/origin/main")?.is_none() {
			return Err(Error::msg(format!(
				"{sha} is not on main; a cut promotes a main commit"
			)));
		}
		if ancestor(release)?.is_some() {
			return Err(Error::msg(format!("release already holds {sha}")));
		}

		let title = format!("chore(release): promote main at {}", &sha[..12]);
		let body = preview(repo, release, sha)?;
		println!("{title}\n\n{}", body.trim_end());
		std::io::stdout().flush()?;

		// Resolve any backport conflict toward main. Dating the merge as main's commit makes
		// a retry after a failed PR creation push the very same object.
		let date = git(repo, &["show", "-s", "--format=%cI", sha])?;
		let promotion = output(
			repo.command(Toolchain::Stable, "git")?
				.args([
					"commit-tree",
					&format!("{sha}^{{tree}}"),
					"-p",
					release,
					"-p",
					sha,
					"-m",
					&title,
				])
				.env("GIT_AUTHOR_DATE", date.trim())
				.env("GIT_COMMITTER_DATE", date.trim()),
		)?;
		let promotion = text(promotion)?;
		let promotion = promotion.trim();
		let branch = format!("promote/{sha}");
		if self.dry_run {
			eprintln!("dry run: would push {promotion} as {branch}");
			return Ok(());
		}
		git(repo, &["push", "origin", &format!("{promotion}:refs/heads/{branch}")])?;
		run(repo.command(Toolchain::Stable, "gh")?.args([
			"pr", "create", "--base", "release", "--head", &branch, "--title", &title, "--body", &body,
		]))
	}
}

fn text(bytes: Vec<u8>) -> Result<String> {
	String::from_utf8(bytes).map_err(|err| Error::msg(format!("git output is not UTF-8: {err}")))
}

fn git(repo: &Repo, args: &[&str]) -> Result<String> {
	text(output(repo.command(Toolchain::Stable, "git")?.args(args))?)
}

/// Only grep and merge-base use exit 1 for a negative answer. Propagate all other failures.
fn probe(repo: &Repo, args: &[&str]) -> Result<Option<String>> {
	let mut command = repo.command(Toolchain::Stable, "git")?;
	let out = command.args(args).stderr(Stdio::inherit()).output()?;
	if out.status.code() == Some(1) {
		return Ok(None);
	}
	status(&command, out.status)?;
	text(out.stdout).map(Some)
}

fn versions(repo: &Repo, rev: &str) -> Result<BTreeMap<String, String>> {
	let mut versions = BTreeMap::new();
	if !git(repo, &["ls-tree", rev, "--", STD])?.is_empty() {
		let file = format!("{rev}:{STD}");
		let packages: BTreeMap<String, String> =
			serde_json::from_str(&git(repo, &["show", &file])?).map_err(|err| Error::msg(format!("{file}: {err}")))?;
		for (name, version) in packages {
			versions.insert(format!("std package {name}"), version);
		}
	}
	// Search by package name across moves. TOML decides whether a match really declares
	// the crate, independently of the blob's line endings and the checkout's attributes.
	let matches = probe(
		repo,
		&[
			&format!("--attr-source={rev}"),
			"grep",
			"-lzF",
			"-e",
			STD_CRATE,
			"-e",
			ZLIB,
			rev,
			"--",
			"*Cargo.toml",
		],
	)?;
	for file in matches.as_deref().unwrap_or_default().split_terminator('\0') {
		let manifest: toml::Table =
			toml::from_str(&git(repo, &["show", file])?).map_err(|err| Error::msg(format!("{file}: {err}")))?;
		let Some(package) = manifest.get("package") else {
			continue;
		};
		let Some(name @ (STD_CRATE | ZLIB | "rust2-zlib-core")) = package.get("name").and_then(toml::Value::as_str)
		else {
			continue;
		};
		let version = package
			.get("version")
			.and_then(toml::Value::as_str)
			.ok_or_else(|| Error::msg(format!("{file} names no {name} version")))?;
		if versions.insert(name.to_owned(), version.to_owned()).is_some() {
			return Err(Error::msg(format!("{rev} holds {name} more than once")));
		}
	}
	Ok(versions)
}

fn numbers(name: &str, version: &str) -> Result<[u64; 3]> {
	let invalid = || Error::msg(format!("{name} {version} is not MAJOR.MINOR.PATCH"));
	let mut parts = version.split('.');
	let mut numbers = [0; 3];
	for n in &mut numbers {
		let part = parts.next().ok_or_else(invalid)?;
		*n = part.parse().map_err(|_| invalid())?;
		if part != n.to_string() {
			return Err(invalid());
		}
	}
	if parts.next().is_some() {
		return Err(invalid());
	}
	Ok(numbers)
}

/// A Cargo caret requirement fixes through the first nonzero component.
fn line([major, minor, patch]: [u64; 3]) -> [u64; 3] {
	match (major, minor) {
		(0, 0) => [0, 0, patch],
		(0, _) => [0, minor, 0],
		_ => [major, 0, 0],
	}
}

fn preview(repo: &Repo, release: &str, sha: &str) -> Result<String> {
	let old = versions(repo, release)?;
	let new = versions(repo, sha)?;
	let mut body = format!(
		"Promotes main at {sha} into `release`. Land it through `release`'s merge queue, which merges it as a merge commit. See CONTRIBUTING.md's Releases.\n\n## Versions\n\n"
	);
	let mut rows = String::new();
	for name in old.keys().chain(new.keys()).collect::<BTreeSet<_>>() {
		let before = old.get(name).map(String::as_str);
		let after = new.get(name).map(String::as_str);
		if before == after {
			continue;
		}
		let note = match (before, after) {
			(_, None) => "removed",
			(None, Some(a)) => {
				numbers(name, a)?;
				"new"
			}
			(Some(b), Some(a)) => {
				let (from, to) = (numbers(name, b)?, numbers(name, a)?);
				if to < from {
					return Err(Error::msg(format!(
						"{name} {a} is older than the {b} release holds; bump it on main past {b} first"
					)));
				}
				if line(from) != line(to) { "new ABI line" } else { "" }
			}
		};
		writeln!(
			rows,
			"| {name} | {} | {} | {note} |",
			before.unwrap_or("none"),
			after.unwrap_or("none")
		)
		.unwrap();
	}
	if rows.is_empty() {
		body.push_str("No package version changes.\n");
	} else {
		body.push_str("| Package | `release` | This cut | |\n| --- | --- | --- | --- |\n");
		body.push_str(&rows);
	}
	Ok(body)
}
