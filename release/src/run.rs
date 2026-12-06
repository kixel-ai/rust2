//! `rust2-release run`: the release branch's one entry point. It finishes every trusted batch
//! still unpublished, then plans from `HEAD`, and pushes and publishes the next batch directly,
//! breaking bumps and first releases included: merging the promotion already chose them.

use std::cell::OnceCell;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use anyhow::{Context, Result, ensure};
use semver::Version;
use serde::{Deserialize, Serialize};

use crate::git::{self, git};
use crate::github::GitHub;
use crate::index::Index;
use crate::plan::Plan;
use crate::publish;
use crate::workspace::Workspace;

/// The batch record, at the workspace root of every release commit.
pub const RECORD: &str = ".rust2-release.json";

pub struct Options<'a> {
	pub manifest: Option<&'a Path>,
	pub index: &'a Index,
	/// The index as given, for the `bump` this runs.
	pub index_location: &'a str,
	/// The release GitHub App's bot account, such as `kixel-release[bot]`.
	pub bot: &'a str,
	/// Plan, bump, and commit, but push and publish nothing.
	pub dry_run: bool,
}

/// What one release commit releases, written into the commit itself.
#[derive(Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Record {
	/// The branch commit the batch was planned from, the release commit's only parent.
	base_sha: String,
	crates: Vec<Member>,
}

#[derive(Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Member {
	name: String,
	version: Version,
}

struct Run<'a> {
	options: &'a Options<'a>,
	workspace: Workspace,
	root: PathBuf,
	/// The workspace root, relative to the repository's.
	relative: PathBuf,
	branch: String,
	github: OnceCell<GitHub>,
	tags: OnceCell<BTreeMap<String, String>>,
}

/// Release the branch checked out around `manifest`, returning the plan from `HEAD` as JSON.
pub fn run(options: &Options) -> Result<String> {
	let workspace = Workspace::load(options.manifest)?;
	let root = git::toplevel(&workspace.root)?;
	let relative = crate::workspace::strip_prefix(&workspace.root, &root)
		.context("the workspace is outside its repository")?
		.to_path_buf();
	let branch = git(&root, &["symbolic-ref", "--short", "HEAD"])
		.context("run releases a branch, such as release, but HEAD is detached")?
		.trim()
		.to_string();
	let mut run = Run {
		options,
		workspace,
		root,
		relative,
		branch,
		github: OnceCell::new(),
		tags: OnceCell::new(),
	};
	run.finish_batches()?;
	run.release()
}

impl Run<'_> {
	/// GitHub, whose credentials only a run that needs it requires.
	fn github(&self) -> Result<&GitHub> {
		if let Some(github) = self.github.get() {
			return Ok(github);
		}
		let github = GitHub::from_env()?;
		Ok(self.github.get_or_init(|| github))
	}

	/// The tags on `origin`, read once a run needs them.
	fn tags(&self) -> Result<&BTreeMap<String, String>> {
		if let Some(tags) = self.tags.get() {
			return Ok(tags);
		}
		let tags = git::remote_tags(&self.root)?;
		Ok(self.tags.get_or_init(|| tags))
	}

	/// The record's path in git, `/`-separated.
	fn record_path(&self) -> String {
		let mut path = self.relative.to_string_lossy().replace('\\', "/");
		if !path.is_empty() {
			path.push('/');
		}
		path + RECORD
	}

	/// The record at `rev`, if it has one, or why it does not parse.
	fn record_at(&self, rev: &str) -> Option<std::result::Result<Record, serde_json::Error>> {
		let text = git(&self.root, &["show", &format!("{rev}:{}", self.record_path())]).ok()?;
		Some(serde_json::from_str(&text))
	}

	/// Publish every unfinished batch whose record is trusted, oldest first, each at its own
	/// commit. The walk back stops at the newest trusted batch that is finished.
	fn finish_batches(&mut self) -> Result<()> {
		let log = git(
			&self.root,
			&[
				"log",
				"--first-parent",
				"--format=%H",
				"HEAD",
				"--",
				&self.record_path(),
			],
		)?;
		let mut pending = Vec::new();
		for sha in log.lines() {
			let record = match self.record_at(sha) {
				None => continue,
				Some(Ok(record)) => record,
				// The bot writes only records that parse, so this one came from elsewhere.
				Some(Err(e)) => {
					eprintln!(
						"warning: not trusting {RECORD} at {sha}, which does not parse ({e}); planning from HEAD covers it"
					);
					continue;
				}
			};
			if let Err(why) = self.verify(sha, &record)? {
				eprintln!("warning: not trusting {RECORD} at {sha}, which {why}; planning from HEAD covers it");
				continue;
			}
			if self.finished(sha, &record)? {
				break;
			}
			pending.push((sha.to_string(), record));
		}
		for (sha, record) in pending.into_iter().rev() {
			let batch: Vec<String> = record
				.crates
				.iter()
				.map(|m| format!("{}@{}", m.name, m.version))
				.collect();
			if self.options.dry_run {
				eprintln!("dry run: would publish {} at {sha}", batch.join(", "));
				self.gate(&self.workspace.root)?;
				continue;
			}
			eprintln!("publishing {} at {sha}", batch.join(", "));
			self.gate(&self.workspace.root)?;
			publish::publish(publish::Options {
				manifest: self.options.manifest,
				index: self.options.index,
				commit: Some(&sha),
				notes: None,
				batch: &batch,
			})?;
			self.tags.take();
		}
		Ok(())
	}

	/// Whether `sha`'s record came from the release itself: a single-parent commit on its base,
	/// authored by the bot, that no pull request into the branch landed (a rebase merge keeps a
	/// commit's author). `Err` says why not.
	fn verify(&self, sha: &str, record: &Record) -> Result<std::result::Result<(), String>> {
		let parents = git(&self.root, &["rev-list", "--parents", "-n1", sha])?;
		let parents: Vec<&str> = parents.split_whitespace().skip(1).collect();
		if parents != [record.base_sha.as_str()] {
			return Ok(Err(format!(
				"was planned from {}, which is not its only parent",
				record.base_sha
			)));
		}
		let (bot, branch) = (self.options.bot, &self.branch);
		let github = self.github()?;
		if let Some(pull) = github.pulls_of(sha)?.iter().find(|p| p.base.name == *branch) {
			return Ok(Err(format!("came through pull request #{}", pull.number)));
		}
		let author = github.author(sha)?;
		if author.as_deref() != Some(bot) {
			return Ok(Err(format!(
				"is authored by {}, not {bot}",
				author.as_deref().unwrap_or("no GitHub account")
			)));
		}
		Ok(Ok(()))
	}

	/// Whether every member of the batch at `sha` is on the index, tagged at `sha`, and released
	/// on GitHub, which a first release is only once its trusted publisher is registered.
	fn finished(&self, sha: &str, record: &Record) -> Result<bool> {
		for member in &record.crates {
			let tag = format!("{}-v{}", member.name, member.version);
			if !self
				.options
				.index
				.versions(&member.name)?
				.iter()
				.any(|e| e.vers == member.version)
				|| self.tags()?.get(&tag).map(String::as_str) != Some(sha)
				|| !self.github()?.release_exists(&tag)?
			{
				return Ok(false);
			}
		}
		Ok(true)
	}

	/// Run the `pre-release` gate, if the workspace has one, in the workspace at `dir`.
	fn gate(&self, dir: &Path) -> Result<()> {
		let Some(gate) = &self.workspace.config.pre_release else {
			return Ok(());
		};
		let mut command = Command::new(&gate[0]);
		if std::env::var_os("CARGO_TARGET_DIR").is_none() {
			// A scratch worktree builds into the workspace's own target directory, warm.
			command.env("CARGO_TARGET_DIR", &self.workspace.target_dir);
		}
		let status = command
			.args(&gate[1..])
			.current_dir(dir)
			.stdout(Stdio::from(std::io::stderr()))
			.status()
			.with_context(|| format!("running pre-release {gate:?}"))?;
		ensure!(
			status.success(),
			"[workspace.metadata.release] pre-release {gate:?} failed, so nothing is pushed or published"
		);
		Ok(())
	}

	/// Plan and bump `HEAD` in a scratch worktree, commit it with its record, push it onto the
	/// branch, and publish it.
	fn release(&mut self) -> Result<String> {
		let head = git::commit(&self.root, "HEAD")?;
		let checkout = git::Checkout::worktree(&self.root, &head)?;
		let dir = checkout.dir().join(&self.relative);
		let mut bump = Command::new(std::env::current_exe().context("finding rust2-release itself")?);
		bump.args([
			"bump",
			"--json",
			"--index",
			self.options.index_location,
			"--manifest-path",
		])
		.arg(dir.join("Cargo.toml"))
		.stderr(Stdio::inherit());
		if std::env::var_os("CARGO_TARGET_DIR").is_none() {
			// The worktree builds into the workspace's own target directory, warm.
			bump.env("CARGO_TARGET_DIR", &self.workspace.target_dir);
		}
		let output = bump.output().context("running rust2-release bump")?;
		ensure!(output.status.success(), "bumping {head} failed");
		let text = String::from_utf8(output.stdout).context("bump printed non-UTF-8")?;
		let plan: Plan = serde_json::from_str(&text).context("parsing bump's plan")?;

		let mut members = Vec::new();
		for krate in plan.crates.iter().filter(|c| c.published.as_ref() != Some(&c.next)) {
			members.push(Member {
				name: krate.name.clone(),
				version: Version::parse(&krate.next)?,
			});
		}
		if members.is_empty() {
			eprintln!("nothing to release at {head}");
			return Ok(text);
		}
		let record = Record {
			base_sha: head.clone(),
			crates: members,
		};
		let mut json = serde_json::to_string_pretty(&record)?;
		json.push('\n');
		std::fs::write(dir.join(RECORD), json).with_context(|| format!("writing {RECORD}"))?;

		let versions: Vec<String> = record
			.crates
			.iter()
			.map(|m| format!("{} {}", m.name, m.version))
			.collect();
		let title = format!("chore(release): {}", versions.join(", "));
		let (name, email) = if self.options.dry_run {
			(self.options.bot.to_string(), "rust2-release@localhost".to_string())
		} else {
			let bot = self.options.bot;
			let id = self.github()?.user_id(bot)?;
			(bot.to_string(), format!("{id}+{bot}@users.noreply.github.com"))
		};
		let work = checkout.dir();
		git(work, &["add", "--all"])?;
		let commit = Command::new("git")
			.arg("-C")
			.arg(work)
			.args(["-c", "commit.gpgsign=false", "commit", "--quiet", "-m", &title])
			.env("GIT_AUTHOR_NAME", &name)
			.env("GIT_AUTHOR_EMAIL", &email)
			.env("GIT_COMMITTER_NAME", &name)
			.env("GIT_COMMITTER_EMAIL", &email)
			.status()
			.context("running git commit")?;
		ensure!(commit.success(), "committing the release failed");
		let sha = git::commit(work, "HEAD")?;
		// The gate checks the committed tree it lets through, the post-bump hook's edits
		// included, and nothing it writes can join the release.
		self.gate(&dir)?;

		let batch: Vec<String> = record
			.crates
			.iter()
			.map(|m| format!("{}@{}", m.name, m.version))
			.collect();
		if self.options.dry_run {
			eprintln!(
				"dry run: would push {sha} to {} and publish {}",
				self.branch,
				batch.join(", ")
			);
			return Ok(text);
		}
		// Never forced: if the branch moved, the next run plans from its new head.
		git(
			&self.root,
			&[
				"push",
				"--quiet",
				"origin",
				&format!("{sha}:refs/heads/{}", self.branch),
			],
		)
		.with_context(|| {
			format!(
				"pushing the release commit {sha} to {} failed; if the branch moved, the next run releases from its new head",
				self.branch
			)
		})?;
		eprintln!("pushed {sha} to {}", self.branch);
		self.gate(&dir)?;
		drop(checkout);
		publish::publish(publish::Options {
			manifest: self.options.manifest,
			index: self.options.index,
			commit: Some(&sha),
			notes: None,
			batch: &batch,
		})?;
		Ok(text)
	}
}
