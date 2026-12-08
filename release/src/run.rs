//! `rust2-release run` and `verify`: release a branch through pull requests. `run` publishes each
//! merged release pull request's batch, then opens or refreshes one pull request per ready release
//! unit, and `verify`, in the branch's merge queue, holds a release pull request to a fresh plan.

use std::cell::OnceCell;
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use anyhow::{Context, Result, bail, ensure};
use semver::Version;
use serde::{Deserialize, Serialize};
use serde_json::json;

use crate::api::Finding;
use crate::detect::Commit;
use crate::git::{self, git};
use crate::github::{GitHub, MergeMethod, Pull};
use crate::index::Index;
use crate::plan::{self, Plan, ReleaseUnit};
use crate::publish;
use crate::units::Flow;
use crate::workspace::Workspace;

/// The directory of release records at the workspace root, one `<slug>.json` per release unit,
/// so release pull requests for different units never edit one file.
pub const RECORDS: &str = ".rust2-release";

pub struct Options<'a> {
	pub manifest: Option<&'a Path>,
	pub index: &'a Index,
	/// The index as given, for the `bump` this runs.
	pub index_location: &'a str,
	/// The release GitHub App's bot account, such as `kixel-release[bot]`.
	pub bot: &'a str,
	/// Plan and build each release, but push, publish, and change nothing on GitHub.
	pub dry_run: bool,
}

/// What one release commit releases for one unit, written into the commit itself as
/// `<RECORDS>/<slug>.json`.
#[derive(Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Record {
	flow: Flow,
	crates: Vec<Member>,
}

#[derive(Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Member {
	name: String,
	version: Version,
	/// Its GitHub Release's notes: one line per pull request, then its additions and breaks.
	notes: String,
}

impl Record {
	fn of(unit: &ReleaseUnit) -> Result<Self> {
		let mut crates = Vec::new();
		for krate in unit.crates.iter().filter(|c| c.published.as_ref() != Some(&c.next)) {
			crates.push(Member {
				name: krate.name.clone(),
				version: Version::parse(&krate.next)?,
				notes: notes(&krate.commits, &krate.additions, &krate.breaks),
			});
		}
		ensure!(!crates.is_empty(), "release unit {} releases nothing", unit.slug);
		Ok(Record {
			flow: unit.flow,
			crates,
		})
	}

	fn batch(&self) -> Vec<String> {
		self.crates
			.iter()
			.map(|m| format!("{}@{}", m.name, m.version))
			.collect()
	}

	fn title(&self) -> String {
		let versions: Vec<String> = self
			.crates
			.iter()
			.map(|m| format!("{} {}", m.name, m.version))
			.collect();
		format!("chore(release): {}", versions.join(", "))
	}

	/// Why `slug` cannot be its flow's unit, if it cannot: `fix`, or the flow then a crate or
	/// group name, so it names one branch under the workspace's prefix and no other workspace's.
	fn misnamed(&self, slug: &str) -> Option<String> {
		let ok = match self.flow {
			Flow::Fix => slug == "fix",
			flow => slug
				.strip_prefix(flow.label())
				.and_then(|name| name.strip_prefix('-'))
				.is_some_and(|name| {
					!name.is_empty()
						&& name
							.bytes()
							.all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
				}),
		};
		(!ok).then(|| format!("is named {slug:?}, which no {} unit is", self.flow.label()))
	}
}

/// One line per pull request, or per commit naming none, newest first.
fn lines(commits: &[Commit]) -> String {
	let mut seen = BTreeSet::new();
	let mut text = String::new();
	for commit in commits {
		if commit.pr.is_some_and(|pr| !seen.insert(pr)) {
			continue;
		}
		text.push_str("- ");
		text.push_str(&commit.subject);
		if commit.pr.is_none() {
			text.push_str(&format!(" ({})", &commit.sha[..commit.sha.len().min(12)]));
		}
		text.push('\n');
	}
	text
}

fn findings(heading: &str, findings: &[Finding]) -> String {
	if findings.is_empty() {
		return String::new();
	}
	let mut text = format!("\n### {heading}\n\n");
	for finding in findings {
		text.push_str(&format!("- {}\n", finding.message));
		for item in &finding.items {
			text.push_str(&format!("  - {item}\n"));
		}
	}
	text
}

fn notes(commits: &[Commit], additions: &[Finding], breaks: &[Finding]) -> String {
	lines(commits) + &findings("Additions", additions) + &findings("Breaks", breaks)
}

/// A release pull request's description.
fn body(unit: &ReleaseUnit) -> String {
	let merge = if unit.auto_merge {
		"merges itself once its checks pass"
	} else {
		"waits for a maintainer to merge it"
	};
	format!(
		"{}\nRelease unit `{slug}` ({}), which {merge}. `rust2-release run` maintains this pull request and replaces any edit to it; its branch's merge queue runs `rust2-release verify`. Merging it publishes each crate with its notes in `{RECORDS}/{slug}.json`.\n",
		notes(&unit.commits, &unit.additions, &unit.breaks),
		unit.flow.label(),
		slug = unit.slug,
	)
}

/// A workspace within its repository.
struct Repo {
	workspace: Workspace,
	root: PathBuf,
	/// The workspace root, relative to the repository's.
	relative: PathBuf,
}

/// A release unit bumped and recorded in a scratch worktree, uncommitted.
struct Built {
	checkout: git::Checkout,
	unit: ReleaseUnit,
	record: Record,
	/// The tree of the bump and its record.
	tree: String,
}

impl Repo {
	fn load(manifest: Option<&Path>) -> Result<Self> {
		let workspace = Workspace::load(manifest)?;
		let root = git::toplevel(&workspace.root)?;
		let relative = crate::workspace::strip_prefix(&workspace.root, &root)
			.context("the workspace is outside its repository")?
			.to_path_buf();
		Ok(Repo {
			workspace,
			root,
			relative,
		})
	}

	/// The workspace's path in git, `/`-separated, empty at the repository's root.
	fn slashed(&self) -> String {
		self.relative.to_string_lossy().replace('\\', "/")
	}

	/// The records' directory in git.
	fn records(&self) -> String {
		let path = self.slashed();
		if path.is_empty() {
			RECORDS.into()
		} else {
			format!("{path}/{RECORDS}")
		}
	}

	/// The text of unit `slug`'s record at `rev`, if it has one.
	fn record_text(&self, rev: &str, slug: &str) -> Option<String> {
		git(&self.root, &["show", &format!("{rev}:{}/{slug}.json", self.records())]).ok()
	}

	/// The slug of each record that `rev` adds or changes against its first parent, if it has one.
	fn changed(&self, rev: &str) -> Result<Vec<String>> {
		let dir = self.records();
		let changed = match git::commit(&self.root, &format!("{rev}^1")) {
			Ok(parent) => git(
				&self.root,
				&["diff", "--name-only", "--diff-filter=AM", &parent, rev, "--", &dir],
			)?,
			Err(_) => git(&self.root, &["ls-tree", "-r", "--name-only", rev, "--", &dir])?,
		};
		Ok(changed
			.lines()
			.filter_map(|path| path.strip_prefix(&dir)?.strip_prefix('/')?.strip_suffix(".json"))
			.filter(|slug| !slug.contains('/'))
			.map(str::to_string)
			.collect())
	}

	/// The workspace at `rev`, in a scratch worktree building into the workspace's own target
	/// directory, warm.
	fn worktree(&self, rev: &str) -> Result<(git::Checkout, PathBuf)> {
		let checkout = git::Checkout::worktree(&self.root, rev)?;
		let dir = checkout.dir().join(&self.relative);
		Ok((checkout, dir))
	}

	/// The plan at `rev`.
	fn plan_at(&self, rev: &str, index: &Index) -> Result<Plan> {
		let (_checkout, dir) = self.worktree(rev)?;
		let mut workspace = Workspace::load(Some(&dir.join("Cargo.toml")))?;
		workspace.target_dir = self.workspace.target_dir.clone();
		plan::plan_workspace(&workspace, index, None)
	}

	/// `bump --unit slug` at `rev`, with its record, as the release commit holds them.
	fn build(&self, rev: &str, slug: &str, index: &str) -> Result<Built> {
		let (checkout, dir) = self.worktree(rev)?;
		let mut bump = Command::new(std::env::current_exe().context("finding rust2-release itself")?);
		bump.args(["bump", "--unit", slug, "--json", "--index", index, "--manifest-path"])
			.arg(dir.join("Cargo.toml"))
			.stderr(Stdio::inherit());
		if std::env::var_os("CARGO_TARGET_DIR").is_none() {
			bump.env("CARGO_TARGET_DIR", &self.workspace.target_dir);
		}
		let output = bump.output().context("running rust2-release bump")?;
		ensure!(output.status.success(), "bumping release unit {slug} at {rev} failed");
		let text = String::from_utf8(output.stdout).context("bump printed non-UTF-8")?;
		let plan: Plan = serde_json::from_str(&text).context("parsing bump's plan")?;
		let unit = plan.units.into_iter().next().context("bump --unit printed no unit")?;
		let record = Record::of(&unit)?;
		let mut json = serde_json::to_string_pretty(&record)?;
		json.push('\n');
		std::fs::create_dir_all(dir.join(RECORDS)).with_context(|| format!("creating {RECORDS}"))?;
		std::fs::write(dir.join(RECORDS).join(format!("{slug}.json")), json)
			.with_context(|| format!("writing {RECORDS}/{slug}.json"))?;
		git(checkout.dir(), &["add", "--all"])?;
		let tree = git(checkout.dir(), &["write-tree"])?.trim().to_string();
		Ok(Built {
			checkout,
			unit,
			record,
			tree,
		})
	}
}

/// Hold the release that `HEAD`, a merge queue's or pull request's merge commit, makes on its
/// first parent to a fresh release of the same unit there. A merge that adds or changes no record,
/// or only records published versions (such as a back-merge of another branch's release),
/// releases nothing and passes.
pub fn verify(manifest: Option<&Path>, index: &Index, index_location: &str) -> Result<()> {
	let repo = Repo::load(manifest)?;
	let base = git::commit(&repo.root, "HEAD^1").context(
		"verify checks a merge queue's or pull request's merge commit against its first parent, but HEAD has no parent",
	)?;
	let mut releasing = Vec::new();
	for slug in repo.changed("HEAD")? {
		let text = repo.record_text("HEAD", &slug).context("reading a changed record")?;
		let record: Record =
			serde_json::from_str(&text).with_context(|| format!("{RECORDS}/{slug}.json at HEAD does not parse"))?;
		if let Some(why) = record.misnamed(&slug) {
			bail!("{RECORDS}/{slug}.json at HEAD {why}");
		}
		let mut published = true;
		for member in &record.crates {
			published &= index.versions(&member.name)?.iter().any(|e| e.vers == member.version);
		}
		if published {
			eprintln!(
				"{RECORDS}/{slug}.json at HEAD records only published versions ({}), so it releases nothing",
				record.batch().join(", ")
			);
		} else {
			releasing.push((slug, record));
		}
	}
	let (slug, record) = match releasing.len() {
		0 => {
			eprintln!("HEAD releases nothing against {base}");
			return Ok(());
		}
		1 => releasing.pop().expect("one"),
		_ => {
			let slugs: Vec<&str> = releasing.iter().map(|(slug, _)| slug.as_str()).collect();
			bail!(
				"HEAD releases units {}, but a release pull request releases one",
				slugs.join(", ")
			);
		}
	};
	let built = repo.build(&base, &slug, index_location)?;
	let tree = git(&repo.root, &["rev-parse", "HEAD^{tree}"])?.trim().to_string();
	if built.tree == tree {
		eprintln!("verified the release of {} at {base}", record.batch().join(", "));
		return Ok(());
	}
	let differs = git(&repo.root, &["diff", "--name-only", &built.tree, &tree])?;
	let differs: Vec<&str> = differs.lines().collect();
	bail!(
		"HEAD's release of unit {slug} ({}) is not a fresh release of it at {base}, which releases {} and differs in {}: if {base} moved past it, the next `rust2-release run` refreshes the pull request",
		record.batch().join(", "),
		built.record.batch().join(", "),
		differs.join(", ")
	)
}

struct Run<'a> {
	options: &'a Options<'a>,
	repo: Repo,
	branch: String,
	/// Each of the workspace's release branches is this followed by a unit's slug.
	prefix: String,
	github: GitHub,
	tags: OnceCell<BTreeMap<String, String>>,
}

/// Release the branch checked out around `manifest`, returning the plan from `HEAD` as JSON.
pub fn run(options: &Options) -> Result<String> {
	let repo = Repo::load(options.manifest)?;
	let branch = git(&repo.root, &["symbolic-ref", "--short", "HEAD"])
		.context("run releases a branch, such as release, but HEAD is detached")?
		.trim()
		.to_string();
	let mut prefix = format!("release-pr/{branch}/");
	let path = repo.slashed();
	if !path.is_empty() {
		prefix.push_str(&path);
		prefix.push('/');
	}
	let run = Run {
		options,
		repo,
		branch,
		prefix,
		github: GitHub::from_env()?,
		tags: OnceCell::new(),
	};
	run.finish_batches()?;
	run.release()
}

impl Run<'_> {
	/// The tags on `origin`, read once a run needs them.
	fn tags(&self) -> Result<&BTreeMap<String, String>> {
		if let Some(tags) = self.tags.get() {
			return Ok(tags);
		}
		let tags = git::remote_tags(&self.repo.root)?;
		Ok(self.tags.get_or_init(|| tags))
	}

	/// The open release pull requests of this workspace into the branch, by their branch.
	fn release_pulls(&self) -> Result<BTreeMap<String, Pull>> {
		let mut pulls = BTreeMap::new();
		for pull in self.github.open_pulls(&self.branch)? {
			let head = pull.head.name.clone();
			let ours = head.strip_prefix(&self.prefix).is_some_and(|slug| !slug.contains('/'));
			if ours && pull.opened_by(self.options.bot, self.github.repo(), &head) {
				pulls.insert(head, pull);
			}
		}
		Ok(pulls)
	}

	/// Publish every unfinished batch whose record is trusted, oldest first, each at its own
	/// commit. The walk back stops at the newest trusted batch that is finished.
	fn finish_batches(&self) -> Result<()> {
		let log = git(
			&self.repo.root,
			&[
				"log",
				"--first-parent",
				"--format=%H",
				"HEAD",
				"--",
				&self.repo.records(),
			],
		)?;
		let mut pending = Vec::new();
		'walk: for sha in log.lines() {
			for slug in self.repo.changed(sha)? {
				let Some(text) = self.repo.record_text(sha, &slug) else {
					continue;
				};
				let record: Record = match serde_json::from_str(&text) {
					Ok(record) => record,
					// The bot writes only records that parse, so this one came from elsewhere.
					Err(e) => {
						eprintln!(
							"warning: not trusting {RECORDS}/{slug}.json at {sha}, which does not parse ({e}); planning from HEAD covers it"
						);
						continue;
					}
				};
				if let Err(why) = self.landed(sha, &slug, &record)? {
					eprintln!(
						"warning: not trusting {RECORDS}/{slug}.json at {sha}, which {why}; planning from HEAD covers it"
					);
					continue;
				}
				if self.finished(sha, &record)? {
					break 'walk;
				}
				if let Err(why) = self.planned(sha, &record)? {
					eprintln!(
						"warning: not trusting {RECORDS}/{slug}.json at {sha}, which {why}; planning from HEAD covers it"
					);
					continue;
				}
				pending.push((sha.to_string(), record));
			}
		}
		for (sha, record) in pending.into_iter().rev() {
			let batch = record.batch();
			if self.options.dry_run {
				eprintln!("dry run: would publish {} at {sha}", batch.join(", "));
				continue;
			}
			eprintln!("publishing {} at {sha}", batch.join(", "));
			let notes: BTreeMap<String, String> = record.crates.into_iter().map(|m| (m.name, m.notes)).collect();
			publish::publish(publish::Options {
				manifest: self.options.manifest,
				index: self.options.index,
				commit: Some(&sha),
				notes: publish::Notes::Recorded(&notes),
				batch: &batch,
			})?;
		}
		Ok(())
	}

	/// Whether `sha` landed from the bot's release pull request for the record's unit into this
	/// branch, by merge, squash, or rebase. `Err` says why not: a direct push, a promotion, or a
	/// back-merge carrying another branch's record never qualifies.
	fn landed(&self, sha: &str, slug: &str, record: &Record) -> Result<std::result::Result<(), String>> {
		if let Some(why) = record.misnamed(slug) {
			return Ok(Err(why));
		}
		let head = format!("{}{slug}", self.prefix);
		let Some(pull) = self.github.merged_pull(&self.branch, &head, sha)? else {
			return Ok(Err(format!("no pull request from {head} into {} landed", self.branch)));
		};
		if !pull.opened_by(self.options.bot, self.github.repo(), &head) {
			return Ok(Err(format!(
				"landed from pull request #{} by {}, not {}",
				pull.number, pull.user.login, self.options.bot
			)));
		}
		Ok(Ok(()))
	}

	/// Whether a fresh plan at `sha` releases each member at its recorded version, so the API
	/// checks hold however the commit's tree came to be, or the batch already began publishing.
	/// `Err` says why not.
	fn planned(&self, sha: &str, record: &Record) -> Result<std::result::Result<(), String>> {
		// A batch already partly on the index passed this check before its first upload, and the
		// tags it still lacks would stop planning there.
		for member in &record.crates {
			if self
				.options
				.index
				.versions(&member.name)?
				.iter()
				.any(|e| e.vers == member.version)
			{
				return Ok(Ok(()));
			}
		}
		let plan = self.repo.plan_at(sha, self.options.index)?;
		for member in &record.crates {
			let Some(krate) = plan.crates.iter().find(|c| c.name == member.name) else {
				return Ok(Err(format!(
					"records {}, which is no publishable crate there",
					member.name
				)));
			};
			if Version::parse(&krate.next)? != member.version {
				return Ok(Err(format!(
					"records {} {}, but a fresh plan there releases {}",
					member.name, member.version, krate.next
				)));
			}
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
				|| !self.github.release_exists(&tag)?
			{
				return Ok(false);
			}
		}
		Ok(true)
	}

	/// Whether `pull`'s branch, merged into `head`, already makes `tree`: then refreshing it would
	/// change nothing, and leaving it keeps its approvals.
	fn current(&self, pull: &Pull, head: &str, tree: &str) -> Result<bool> {
		let root = &self.repo.root;
		git(
			root,
			&[
				"fetch",
				"--quiet",
				"--no-tags",
				"origin",
				&format!("refs/heads/{}", pull.head.name),
			],
		)?;
		let fetched = git::commit(root, "FETCH_HEAD")?;
		// Someone pushed since GitHub listed it, so it is not the bot's alone.
		if fetched != pull.head.sha {
			return Ok(false);
		}
		Ok(git::merge_tree(root, head, &fetched)?.is_ok_and(|merged| merged == tree))
	}

	/// Commit a built release on its base as the bot, returning the commit.
	fn commit(&self, built: &Built) -> Result<String> {
		let bot = self.options.bot;
		let email = format!("{}+{bot}@users.noreply.github.com", self.github.user_id(bot)?);
		let work = built.checkout.dir();
		let status = Command::new("git")
			.arg("-C")
			.arg(work)
			.args([
				"-c",
				"commit.gpgsign=false",
				"commit",
				"--quiet",
				"-m",
				&built.record.title(),
			])
			.env("GIT_AUTHOR_NAME", bot)
			.env("GIT_AUTHOR_EMAIL", &email)
			.env("GIT_COMMITTER_NAME", bot)
			.env("GIT_COMMITTER_EMAIL", &email)
			.status()
			.context("running git commit")?;
		ensure!(status.success(), "committing the release failed");
		git::commit(work, "HEAD")
	}

	/// Open or refresh one pull request per ready unit planned from `HEAD`, and close each
	/// release pull request whose unit is gone.
	fn release(&self) -> Result<String> {
		let head = git::commit(&self.repo.root, "HEAD")?;
		let plan = self.repo.plan_at(&head, self.options.index)?;
		let mut open = self.release_pulls()?;
		let mut method = None;
		for unit in &plan.units {
			let branch = format!("{}{}", self.prefix, unit.slug);
			let built = self.repo.build(&head, &unit.slug, self.options.index_location)?;
			let pull = open.remove(&branch);
			if let Some(pull) = &pull
				&& self.current(pull, &head, &built.tree)?
			{
				eprintln!(
					"pull request #{} releasing {} is current",
					pull.number,
					built.record.batch().join(", ")
				);
				if unit.auto_merge && pull.auto_merge.is_none() {
					self.auto_merge(pull.number, &pull.node_id, &mut method)?;
				}
				continue;
			}
			let sha = self.commit(&built)?;
			let (title, body) = (built.record.title(), body(&built.unit));
			if self.options.dry_run {
				match &pull {
					Some(pull) => eprintln!(
						"dry run: would refresh pull request #{} with {sha}: {title}",
						pull.number
					),
					None => eprintln!("dry run: would open a pull request from {branch} with {sha}: {title}"),
				}
				continue;
			}
			// Only the bot writes the branch; a lease keeps a concurrent run's push.
			let lease = match &pull {
				Some(pull) => format!("--force-with-lease=refs/heads/{branch}:{}", pull.head.sha),
				None => "--force".into(),
			};
			git(
				&self.repo.root,
				&[
					"push",
					"--quiet",
					&lease,
					"origin",
					&format!("{sha}:refs/heads/{branch}"),
				],
			)
			.with_context(|| format!("pushing the release commit {sha} to {branch}"))?;
			match pull {
				Some(pull) => {
					self.github
						.update_pull(pull.number, json!({"title": title, "body": body}))?;
					eprintln!("refreshed pull request #{}: {title}", pull.number);
					if unit.auto_merge && pull.auto_merge.is_none() {
						self.auto_merge(pull.number, &pull.node_id, &mut method)?;
					}
				}
				None => {
					let pull = self.github.create_pull(&self.branch, &branch, &title, &body)?;
					eprintln!("opened pull request #{}: {title}", pull.number);
					if unit.auto_merge {
						self.auto_merge(pull.number, &pull.node_id, &mut method)?;
					}
				}
			}
		}
		for (branch, pull) in open {
			if self.options.dry_run {
				eprintln!(
					"dry run: would close pull request #{} from {branch}, whose unit is gone",
					pull.number
				);
				continue;
			}
			self.github.update_pull(pull.number, json!({"state": "closed"}))?;
			git(
				&self.repo.root,
				&["push", "--quiet", "origin", &format!(":refs/heads/{branch}")],
			)
			.with_context(|| format!("deleting {branch}"))?;
			eprintln!("closed pull request #{} from {branch}, whose unit is gone", pull.number);
		}
		Ok(serde_json::to_string_pretty(&plan)?)
	}

	/// Enable auto-merge, with the branch's merge method, read once.
	fn auto_merge(&self, number: u64, node_id: &str, method: &mut Option<MergeMethod>) -> Result<()> {
		if self.options.dry_run {
			eprintln!("dry run: would enable auto-merge on pull request #{number}");
			return Ok(());
		}
		let method = match *method {
			Some(method) => method,
			None => *method.insert(self.github.merge_method(&self.branch)?),
		};
		self.github.enable_auto_merge(number, node_id, method)?;
		eprintln!("enabled auto-merge on pull request #{number}");
		Ok(())
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn a_slug_names_its_flows_unit_and_one_branch() {
		let record = |flow| Record {
			flow,
			crates: Vec::new(),
		};
		assert_eq!(record(Flow::Fix).misnamed("fix"), None);
		assert_eq!(record(Flow::Breaking).misnamed("breaking-moq_relay-2"), None);
		for (flow, slug) in [
			(Flow::Fix, "fix-alpha"),
			(Flow::Additive, "fix"),
			(Flow::Additive, "breaking-alpha"),
			(Flow::New, "new-"),
			(Flow::New, "new-sub/fix"),
			(Flow::Breaking, "breakingalpha"),
		] {
			assert!(record(flow).misnamed(slug).is_some(), "{slug}");
		}
	}

	#[test]
	fn notes_list_each_pull_request_once() {
		let commit = |sha: &str, subject: &str, pr| Commit {
			sha: sha.into(),
			subject: subject.into(),
			pr,
			breaking: false,
		};
		let commits = [
			commit("a1", "fix: two (#2)", Some(2)),
			commit("b2", "fix: two again (#2)", Some(2)),
			commit("c3c3c3c3c3c3c3c3", "fix: direct", None),
		];
		assert_eq!(lines(&commits), "- fix: two (#2)\n- fix: direct (c3c3c3c3c3c3)\n");
	}
}
