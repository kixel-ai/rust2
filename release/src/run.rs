//! `rust2-release run`: the release branch's one entry point. It finishes every trusted batch
//! still unpublished, then plans from `HEAD` and either pushes and publishes a patch-only release
//! directly, or opens the gated Release PR a breaking release or a first release needs.

use std::cell::OnceCell;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use anyhow::{Context, Result, bail, ensure};
use semver::Version;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use crate::git::{self, git};
use crate::github::{GitHub, agent, response};
use crate::index::Index;
use crate::plan::{Kind, Plan};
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
	/// Plan, bump, and commit, but push, open, and publish nothing.
	pub dry_run: bool,
}

/// What one release commit releases, written into the commit itself.
#[derive(Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Record {
	/// The branch commit the batch was planned from, the release commit's first parent.
	base_sha: String,
	/// The batch went through a Release PR.
	gated: bool,
	crates: Vec<Member>,
}

#[derive(Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Member {
	name: String,
	version: Version,
	/// The registry lacks the crate, so it publishes with a token and then needs its Trusted
	/// Publishing configuration registered.
	#[serde(default, skip_serializing_if = "std::ops::Not::not")]
	bootstrap: bool,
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
	let relative = workspace
		.root
		.strip_prefix(&root)
		.context("the workspace is outside its repository")?
		.to_path_buf();
	let branch = git(&root, &["symbolic-ref", "--short", "HEAD"])
		.context("run releases a branch, such as stable, but HEAD is detached")?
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

	/// The branch a Release PR comes from.
	fn release_branch(&self) -> String {
		format!("rust2-release/{}", self.branch)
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
				self.gate()?;
				continue;
			}
			eprintln!("publishing {} at {sha}", batch.join(", "));
			self.gate()?;
			// A bootstrapped crate's trusted publisher is registered before its GitHub Release, so
			// a finished batch needs no CARGO_REGISTRY_TOKEN to recognize once it is revoked.
			let bootstrap: Vec<&str> = record
				.crates
				.iter()
				.filter(|m| m.bootstrap)
				.map(|m| m.name.as_str())
				.collect();
			let trust = (!bootstrap.is_empty())
				.then(|| Trust::from_env(self.options.index))
				.transpose()?;
			let register = |name: &str| match &trust {
				Some(trust) if bootstrap.contains(&name) => trust.register(name),
				_ => Ok(()),
			};
			publish::publish(publish::Options {
				manifest: self.options.manifest,
				index: self.options.index,
				commit: Some(&sha),
				notes: None,
				batch: &batch,
				before_release: &register,
			})?;
			self.tags.take();
		}
		Ok(())
	}

	/// Whether `sha`'s record came from the release itself: a direct release commit pushed by
	/// the bot onto its base, or the merge commit of the bot's Release PR into the branch, made
	/// while the branch still stood at the base the PR was planned from. `Err` says why not.
	fn verify(&self, sha: &str, record: &Record) -> Result<std::result::Result<(), String>> {
		let parents = git(&self.root, &["rev-list", "--parents", "-n1", sha])?;
		let parents: Vec<&str> = parents.split_whitespace().skip(1).collect();
		if parents.first() != Some(&record.base_sha.as_str()) {
			return Ok(Err(format!(
				"was planned from {}, not its first parent (the branch moved before it landed)",
				record.base_sha
			)));
		}
		let (bot, branch, release_branch) = (self.options.bot, &self.branch, self.release_branch());
		let github = self.github()?;
		let pulls = github.pulls_of(sha)?;
		let into: Vec<_> = pulls.iter().filter(|p| p.base.name == *branch).collect();
		if !record.gated {
			if parents.len() != 1 {
				return Ok(Err("records a direct release but is a merge".into()));
			}
			if let Some(pull) = into.first() {
				return Ok(Err(format!(
					"records a direct release but came through pull request #{}",
					pull.number
				)));
			}
			let author = github.author(sha)?;
			if author.as_deref() != Some(bot) {
				return Ok(Err(format!(
					"records a direct release but its author is {}, not {bot}",
					author.as_deref().unwrap_or("no GitHub account")
				)));
			}
			return Ok(Ok(()));
		}
		let Some(pull) = into
			.iter()
			.find(|p| p.merged_at.is_some() && p.merge_commit_sha.as_deref() == Some(sha))
		else {
			return Ok(Err(format!("is no merged pull request's merge commit into {branch}")));
		};
		if pull.user.login != bot || pull.head.name != release_branch {
			return Ok(Err(format!(
				"merged pull request #{} from {}, by {}, not the Release PR from {release_branch} by {bot}",
				pull.number, pull.head.name, pull.user.login
			)));
		}
		Ok(Ok(()))
	}

	/// Whether every member of the batch at `sha` is on the index, tagged at `sha`, and released
	/// on GitHub, which a bootstrapped crate is only once its trusted publisher is registered.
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

	/// Run the `pre-release` gate, if the workspace has one.
	fn gate(&self) -> Result<()> {
		let Some(gate) = &self.workspace.config.pre_release else {
			return Ok(());
		};
		let status = Command::new(&gate[0])
			.args(&gate[1..])
			.current_dir(&self.workspace.root)
			.stdout(Stdio::from(std::io::stderr()))
			.status()
			.with_context(|| format!("running pre-release {gate:?}"))?;
		ensure!(
			status.success(),
			"[workspace.metadata.release] pre-release {gate:?} failed, so nothing is pushed or published"
		);
		Ok(())
	}

	/// Plan and bump `HEAD` in a scratch worktree, commit it with its record, and push and publish
	/// a patch-only release, or open or update the Release PR for a gated one.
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
		let mut plan: Plan = serde_json::from_str(&text).context("parsing bump's plan")?;

		let mut members = Vec::new();
		for krate in plan.crates.iter().filter(|c| c.published.as_ref() != Some(&c.next)) {
			members.push(Member {
				name: krate.name.clone(),
				version: Version::parse(&krate.next)?,
				bootstrap: krate.kind == Kind::New && self.options.index.versions(&krate.name)?.is_empty(),
			});
		}
		plan.bootstrap = members.iter().filter(|m| m.bootstrap).map(|m| m.name.clone()).collect();
		if members.is_empty() {
			eprintln!("nothing to release at {head}");
			return Ok(text);
		}
		let record = Record {
			base_sha: head.clone(),
			gated: plan.requires_gate,
			crates: members,
		};
		let mut json = serde_json::to_string_pretty(&record)?;
		json.push('\n');
		std::fs::write(dir.join(RECORD), json).with_context(|| format!("writing {RECORD}"))?;
		if !record.gated {
			self.gate()?;
		}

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

		let batch: Vec<String> = record
			.crates
			.iter()
			.map(|m| format!("{}@{}", m.name, m.version))
			.collect();
		if !record.gated {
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
			drop(checkout);
			self.gate()?;
			publish::publish(publish::Options {
				manifest: self.options.manifest,
				index: self.options.index,
				commit: Some(&sha),
				notes: None,
				batch: &batch,
				before_release: &|_| Ok(()),
			})?;
			return Ok(text);
		}

		let release_branch = self.release_branch();
		let body = pull_body(&self.branch, &head, &plan);
		if self.options.dry_run {
			eprintln!(
				"dry run: would open a Release PR from {release_branch} at {sha} into {}:\n{title}\n\n{body}",
				self.branch
			);
			return Ok(text);
		}
		let open = self.github()?.open_pull(&release_branch, &self.branch)?;
		if let Some(pull) = &open {
			// A Release PR planned from the same base for the same batch is still current, so
			// commits added on top of it, such as `MIGRATE.md`, stay.
			git(
				&self.root,
				&[
					"fetch",
					"--quiet",
					"--no-tags",
					"origin",
					&format!("refs/heads/{release_branch}"),
				],
			)?;
			if self.record_at("FETCH_HEAD").and_then(Result::ok).as_ref() == Some(&record) {
				eprintln!("the Release PR {} is current", pull.html_url);
				return Ok(text);
			}
		}
		// The bot's own branch, replaced whenever the plan or its base changed.
		git(
			&self.root,
			&[
				"push",
				"--quiet",
				"--force",
				"origin",
				&format!("{sha}:refs/heads/{release_branch}"),
			],
		)?;
		let github = self.github()?;
		match open {
			Some(pull) => {
				github.update_pull(pull.number, &title, &body)?;
				eprintln!("updated the Release PR {}", pull.html_url);
			}
			None => {
				let url = github.create_pull(&release_branch, &self.branch, &title, &body)?;
				eprintln!("opened the Release PR {url}");
			}
		}
		Ok(text)
	}
}

/// The Release PR's description, for a human to read: the record in the branch, not this text,
/// is what publishes.
fn pull_body(branch: &str, head: &str, plan: &Plan) -> String {
	let mut body = format!(
		"Releases `{branch}` at {head}. Merging this publishes each crate it bumps at the merge commit; `{RECORD}` in the branch is the batch, so editing this description changes nothing.

```
{}```
",
		plan.summary()
	);
	let breaks: Vec<String> = plan
		.crates
		.iter()
		.flat_map(|c| {
			c.breaks.iter().map(move |b| {
				let source = serde_json::to_value(b.source).ok();
				let source = source.as_ref().and_then(Value::as_str).unwrap_or_default();
				format!("- `{}`: {} ({source})", c.name, b.message)
			})
		})
		.collect();
	if !breaks.is_empty() {
		body.push_str("\n## Breaks\n\n");
		body.push_str(&breaks.join("\n"));
		body.push('\n');
	}
	body
}

/// crates.io Trusted Publishing configurations, managed with the first-publish token.
struct Trust {
	api: String,
	token: String,
	owner: String,
	repo: String,
	workflow: String,
}

impl Trust {
	fn from_env(index: &Index) -> Result<Self> {
		let api = index.api.clone().context("the index's config.json names no api")?;
		let token = std::env::var("CARGO_REGISTRY_TOKEN")
			.context("registering a first-published crate's trusted publisher needs CARGO_REGISTRY_TOKEN")?;
		let repository = std::env::var("GITHUB_REPOSITORY").context("GITHUB_REPOSITORY (owner/name) is unset")?;
		let (owner, repo) = repository
			.split_once('/')
			.with_context(|| format!("GITHUB_REPOSITORY {repository} is not owner/name"))?;
		// `owner/repo/.github/workflows/release.yml@refs/heads/stable`.
		let reference = std::env::var("GITHUB_WORKFLOW_REF")
			.context("GITHUB_WORKFLOW_REF is unset, so the workflow to trust is unknown")?;
		let workflow = reference
			.split('@')
			.next()
			.and_then(|path| path.rsplit('/').next())
			.filter(|file| !file.is_empty())
			.with_context(|| format!("GITHUB_WORKFLOW_REF {reference} names no workflow file"))?;
		Ok(Trust {
			api,
			token,
			owner: owner.to_string(),
			repo: repo.to_string(),
			workflow: workflow.to_string(),
		})
	}

	fn url(&self) -> String {
		format!(
			"{}/api/v1/trusted_publishing/github_configs",
			self.api.trim_end_matches('/')
		)
	}

	/// Whether `name` trusts this repository's workflow.
	fn registered(&self, name: &str) -> Result<bool> {
		let what = format!("listing {name}'s trusted publishers");
		let (status, body) = response(
			agent()
				.get(&format!("{}?crate={name}", self.url()))
				.header("Authorization", &self.token)
				.call(),
			&what,
		)?;
		ensure!(status == 200, "{what}: HTTP {status}: {body}");
		let configs: Value = serde_json::from_str(&body).with_context(|| format!("parsing {what}"))?;
		let Some(configs) = configs["github_configs"].as_array() else {
			bail!("{what}: no github_configs in {body}");
		};
		Ok(configs.iter().any(|c| {
			c["repository_owner"]
				.as_str()
				.is_some_and(|o| o.eq_ignore_ascii_case(&self.owner))
				&& c["repository_name"]
					.as_str()
					.is_some_and(|r| r.eq_ignore_ascii_case(&self.repo))
				&& c["workflow_filename"] == self.workflow.as_str()
		}))
	}

	/// Trust this repository's workflow to publish `name` over OIDC, unless it already does.
	fn register(&self, name: &str) -> Result<()> {
		if self.registered(name)? {
			return Ok(());
		}
		let what = format!("registering {name}'s trusted publisher");
		let (status, body) = response(
			agent()
				.post(&self.url())
				.header("Authorization", &self.token)
				.header("Content-Type", "application/json")
				.send(
					json!({"github_config": {
						"crate": name,
						"repository_owner": self.owner,
						"repository_name": self.repo,
						"workflow_filename": self.workflow,
						"environment": null,
					}})
					.to_string(),
				),
			&what,
		)?;
		ensure!((200..300).contains(&status), "{what}: HTTP {status}: {body}");
		eprintln!("{name} now trusts {}/{}'s {}", self.owner, self.repo, self.workflow);
		Ok(())
	}
}
