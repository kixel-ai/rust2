//! `rust2-release publish`: upload, tag, and release each crate of a release commit, resuming
//! wherever an earlier run stopped.

use std::collections::{BTreeMap, BTreeSet};
use std::io::Read;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

use anyhow::{Context, Result, bail, ensure};
use semver::Version;
use serde::Deserialize;
use serde_json::json;

use crate::archive;
use crate::git::{self, git};
use crate::index::{self, Entry, Index};
use crate::workspace::{Crate, Workspace};

/// How long a published version may take to appear in the index.
const VISIBLE_TIMEOUT: Duration = Duration::from_secs(600);
/// The longest pause between index polls.
const POLL_MAX: Duration = Duration::from_secs(30);

pub struct Options<'a> {
	pub manifest: Option<&'a Path>,
	pub index: &'a Index,
	/// The release commit (default: `HEAD`).
	pub commit: Option<&'a str>,
	/// Text each new GitHub Release opens with, before GitHub's generated notes.
	pub notes: Option<&'a Path>,
	/// The batch as `name@version`, as a release record lists it; empty derives it from the commit.
	pub batch: &'a [String],
}

/// One crate of the batch and what it still needs.
struct Step<'a> {
	krate: &'a Crate,
	tag: String,
	/// Every version of it the index lists.
	entries: Vec<Entry>,
	upload: bool,
	push_tag: bool,
}

/// Publish every crate at the release commit whose version is not yet uploaded, tagged on that
/// commit, and released, in dependency order. Each crate is uploaded, then tagged only once the
/// index shows it, then released, so a rerun after any failure picks up where it stopped.
pub fn publish(options: Options) -> Result<()> {
	let here = Workspace::load(options.manifest)?;
	let root = git::toplevel(&here.root)?;
	let commit = git::commit(&root, options.commit.unwrap_or("HEAD"))?;
	let relative = here
		.root
		.strip_prefix(&root)
		.context("the workspace is outside its repository")?
		.to_path_buf();

	let clean = git(&root, &["status", "--porcelain"])?.is_empty();
	let checkout = if clean && git::commit(&root, "HEAD")? == commit {
		Checkout::Here(root.clone())
	} else {
		Checkout::worktree(&root, &commit)?
	};
	let manifest = checkout.dir().join(&relative).join("Cargo.toml");
	let workspace = Workspace::load(Some(&manifest))?;
	let tags = remote_tags(&root)?;

	let mut listed = BTreeMap::new();
	for member in options.batch {
		let (name, version) = member
			.split_once('@')
			.with_context(|| format!("{member} is not name@version"))?;
		let version = Version::parse(version).with_context(|| format!("{member}'s version"))?;
		let krate = workspace
			.get(name)
			.filter(|k| k.publish)
			.with_context(|| format!("{name} is not a published crate at {commit}"))?;
		ensure!(
			krate.version == version,
			"{name} is at {} at {commit}, not {version}",
			krate.version
		);
		listed.insert(name.to_string(), version);
	}

	// Without a listed batch, a version on the index belongs to this one only if its archive was
	// packaged from the release commit, or names none but is tagged there; any other is another
	// batch's. A listed member must be either.
	let cache = here.target_dir.join("rust2-release/crates");
	std::fs::create_dir_all(&cache).with_context(|| format!("creating {}", cache.display()))?;
	let mut steps = Vec::new();
	for krate in order(&workspace)? {
		if !listed.is_empty() && !listed.contains_key(&krate.name) {
			continue;
		}
		let tag = format!("{}-v{}", krate.name, krate.version);
		let entries = options
			.index
			.versions(&krate.name)
			.with_context(|| format!("looking up {} in the index", krate.name))?;
		let uploaded = entries.iter().find(|e| e.vers == krate.version);
		let tagged = tags.get(&tag);
		if let Some(entry) = uploaded {
			let archive = archive::fetch(options.index, &cache, &krate.name, entry)?;
			let from = shipped_from(&archive).with_context(|| format!("reading {tag}'s archive"))?;
			let member = match from {
				Some(from) if from == commit => true,
				None if tagged == Some(&commit) => true,
				_ if !listed.is_empty() => bail!(
					"{tag} is in the batch, but was published from {}, not the release commit {commit}",
					from.as_deref().unwrap_or("a tree no commit identifies")
				),
				Some(from) => match tagged {
					// Another batch's, still to finish, when it came before this one.
					None if git::is_ancestor(&root, &from, &commit)? => bail!(
						"{} {} is on the index but untagged, and was published from {from}, not {commit}: publish --commit {from}",
						krate.name,
						krate.version
					),
					None => {
						eprintln!(
							"warning: {} {} is on the index but untagged, and was published from {from}, which is not in {commit}'s history; tag it by hand",
							krate.name, krate.version
						);
						false
					}
					Some(sha) if *sha == commit => {
						bail!("tag {tag} points at the release commit {commit}, but {tag} was published from {from}")
					}
					Some(_) => false,
				},
				None => {
					if tagged.is_none() {
						eprintln!(
							"warning: {} {} is on the index but untagged, and its archive names no clean commit; tag its commit by hand",
							krate.name, krate.version
						);
					}
					false
				}
			};
			if !member {
				continue;
			}
		}
		if let Some(sha) = tagged
			&& *sha != commit
		{
			bail!("tag {tag} points at {sha}, not the release commit {commit} that {tag} is published from");
		}
		// A stale local tag refuses here, before any upload, which can't be undone.
		local_tag(&root, &tag, &commit)?;
		steps.push(Step {
			upload: uploaded.is_none(),
			push_tag: !tags.contains_key(&tag),
			krate,
			tag,
			entries,
		});
	}
	if steps.is_empty() {
		eprintln!("nothing to publish at {commit}");
		return Ok(());
	}

	// Every credential is checked before the first upload, so a missing one stops nothing halfway.
	let github = GitHub::from_env()?;
	let notes = options
		.notes
		.map(|p| std::fs::read_to_string(p).with_context(|| format!("reading {}", p.display())))
		.transpose()?;
	let mut registry = None;
	if steps.iter().any(|s| s.upload) {
		let url = options
			.index
			.url()
			.context("publishing needs an http(s) index, not a directory")?;
		let api = options
			.index
			.api
			.clone()
			.context("the index's config.json names no api to publish to")?;
		let oidc = Oidc::from_env();
		for step in steps.iter().filter(|s| s.upload) {
			if step.entries.is_empty() {
				ensure!(
					std::env::var_os("CARGO_REGISTRY_TOKEN").is_some(),
					"publishing {}, a crate's first version, needs CARGO_REGISTRY_TOKEN: Trusted Publishing is configured only for a crate that exists",
					step.tag
				);
			} else {
				ensure!(
					oidc.is_some(),
					"publishing {} needs GitHub Actions OIDC (`permissions: id-token: write`); CARGO_REGISTRY_TOKEN publishes only a crate's first version",
					step.tag
				);
			}
		}
		registry = Some(Registry {
			url: url.to_string(),
			api,
			oidc,
		});
	}

	let target_dir = here.target_dir;
	for step in &steps {
		let name = &step.krate.name;
		if step.upload {
			let registry = registry.as_ref().expect("checked above");
			registry.upload(step, &manifest, &target_dir)?;
			wait_visible(options.index, step)?;
			eprintln!("published {name} {}", step.krate.version);
		}
		if step.push_tag {
			push_tag(&root, &step.tag, &commit)?;
			eprintln!("tagged {} at {commit}", step.tag);
		}
		// The checkout gets the tag too, so planning there finds this release. Checked again
		// after the push, since something may have pruned it since the check above.
		if !local_tag(&root, &step.tag, &commit)? {
			git(
				&root,
				&[
					"fetch",
					"--quiet",
					"--no-tags",
					"origin",
					&format!("refs/tags/{0}:refs/tags/{0}", step.tag),
				],
			)
			.with_context(|| format!("fetching tag {}", step.tag))?;
		}
		if !github.release_exists(&step.tag)? {
			// Notes span the crate's own previous release, not whichever crate released last.
			let previous = step
				.entries
				.iter()
				.filter(|e| !e.yanked && e.vers.pre.is_empty() && e.vers < step.krate.version)
				.map(|e| (e.vers.clone(), format!("{name}-v{}", e.vers)))
				.filter(|(_, t)| tags.contains_key(t))
				.max()
				.map(|(_, t)| t);
			github.create_release(&step.tag, &step.krate.version, previous.as_deref(), notes.as_deref())?;
			eprintln!("released {}", step.tag);
		}
	}
	Ok(())
}

/// Whether the checkout has `tag` locally, refusing one at a commit other than `commit`.
fn local_tag(root: &Path, tag: &str, commit: &str) -> Result<bool> {
	match git(
		root,
		&["rev-parse", "-q", "--verify", &format!("refs/tags/{tag}^{{commit}}")],
	) {
		Ok(local) if local.trim() == commit => Ok(true),
		Ok(local) => bail!(
			"local tag {tag} points at {}, not the release commit {commit}",
			local.trim()
		),
		Err(_) => Ok(false),
	}
}

/// The publishable crates, each after every crate it depends on (normal and build).
fn order(workspace: &Workspace) -> Result<Vec<&Crate>> {
	let mut pending: BTreeMap<&str, BTreeSet<String>> = BTreeMap::new();
	for krate in workspace.crates.iter().filter(|c| c.publish) {
		let deps = workspace.edges(krate)?.into_iter().map(|(dep, _)| dep).collect();
		pending.insert(&krate.name, deps);
	}
	let mut order = Vec::new();
	while !pending.is_empty() {
		let ready = pending
			.iter()
			.find(|(_, deps)| deps.is_empty())
			.map(|(name, _)| *name)
			.with_context(|| format!("a dependency cycle among {:?}", pending.keys()))?;
		pending.remove(ready);
		for deps in pending.values_mut() {
			deps.remove(ready);
		}
		order.push(workspace.get(ready).expect("a workspace crate"));
	}
	Ok(order)
}

/// The commit an archive's `.cargo_vcs_info.json` says it was packaged from, if clean.
fn shipped_from(archive: &[u8]) -> Result<Option<String>> {
	let mut tar = tar::Archive::new(flate2::read::GzDecoder::new(archive));
	for entry in tar.entries()? {
		let entry = entry?;
		let path = entry.path()?;
		if path.components().count() != 2 || !path.ends_with(".cargo_vcs_info.json") {
			continue;
		}
		let mut text = String::new();
		entry.take(1 << 20).read_to_string(&mut text)?;
		let info: serde_json::Value = serde_json::from_str(&text)?;
		if info["git"]["dirty"] == true {
			return Ok(None);
		}
		return Ok(info["git"]["sha1"].as_str().map(str::to_string));
	}
	Ok(None)
}

/// Where the release commit is checked out.
enum Checkout {
	Here(PathBuf),
	/// A detached worktree, removed on drop.
	Worktree {
		root: PathBuf,
		dir: PathBuf,
		_scratch: tempfile::TempDir,
	},
}

impl Checkout {
	fn worktree(root: &Path, commit: &str) -> Result<Self> {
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

	fn dir(&self) -> &Path {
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
fn remote_tags(root: &Path) -> Result<BTreeMap<String, String>> {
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

/// Push `tag` at `commit` to `origin`, accepting a concurrent push of the same tag and commit.
fn push_tag(root: &Path, tag: &str, commit: &str) -> Result<()> {
	let pushed = git(
		root,
		&["push", "--quiet", "origin", &format!("{commit}:refs/tags/{tag}")],
	);
	if let Err(e) = pushed {
		let now = remote_tags(root)?;
		match now.get(tag) {
			Some(sha) if sha == commit => {}
			Some(sha) => bail!("tag {tag} appeared at {sha}, not the release commit {commit}"),
			None => return Err(e.context(format!("pushing tag {tag}"))),
		}
	}
	Ok(())
}

/// Poll the index, backing off, until it lists the step's version.
fn wait_visible(index: &Index, step: &Step) -> Result<()> {
	let start = Instant::now();
	let mut pause = Duration::from_secs(1);
	loop {
		if index
			.versions(&step.krate.name)?
			.iter()
			.any(|e| e.vers == step.krate.version)
		{
			return Ok(());
		}
		ensure!(
			start.elapsed() < VISIBLE_TIMEOUT,
			"{} {} was uploaded but the index still lacks it after {VISIBLE_TIMEOUT:?}; rerun publish to resume",
			step.krate.name,
			step.krate.version
		);
		std::thread::sleep(pause);
		pause = (pause * 2).min(POLL_MAX);
	}
}

fn agent() -> ureq::Agent {
	ureq::Agent::config_builder()
		.http_status_as_error(false)
		.user_agent("rust2-release")
		.build()
		.into()
}

/// A response's status and body.
fn response(result: Result<ureq::http::Response<ureq::Body>, ureq::Error>, what: &str) -> Result<(u16, String)> {
	let mut response = result.with_context(|| what.to_string())?;
	let body = response
		.body_mut()
		.read_to_string()
		.with_context(|| format!("reading the response to {what}"))?;
	Ok((response.status().as_u16(), body))
}

/// Where crates upload: the index and the web API it names.
struct Registry {
	url: String,
	api: String,
	oidc: Option<Oidc>,
}

/// GitHub Actions' OIDC token endpoint, which `permissions: id-token: write` exposes.
struct Oidc {
	url: String,
	bearer: String,
}

impl Oidc {
	fn from_env() -> Option<Self> {
		Some(Oidc {
			url: std::env::var("ACTIONS_ID_TOKEN_REQUEST_URL")
				.ok()
				.filter(|u| !u.is_empty())?,
			bearer: std::env::var("ACTIONS_ID_TOKEN_REQUEST_TOKEN").ok()?,
		})
	}
}

impl Registry {
	fn tokens(&self) -> String {
		format!("{}/api/v1/trusted_publishing/tokens", self.api)
	}

	/// A short-lived token from Trusted Publishing: GitHub's OIDC token for the registry's host,
	/// exchanged at the registry.
	fn exchange(&self, oidc: &Oidc) -> Result<String> {
		let agent = agent();
		let audience = self
			.api
			.split_once("://")
			.map_or(self.api.as_str(), |(_, rest)| rest)
			.split(['/', ':'])
			.next()
			.unwrap_or_default();
		let separator = if oidc.url.contains('?') { '&' } else { '?' };
		let (status, body) = response(
			agent
				.get(&format!("{}{separator}audience={audience}", oidc.url))
				.header("Authorization", &format!("Bearer {}", oidc.bearer))
				.call(),
			"requesting a GitHub Actions OIDC token",
		)?;
		ensure!(
			status == 200,
			"GitHub Actions refused an OIDC token: HTTP {status}: {body}"
		);
		#[derive(Deserialize)]
		struct Jwt {
			value: String,
		}
		let jwt: Jwt = serde_json::from_str(&body).context("parsing the OIDC token")?;
		let (status, body) = response(
			agent
				.post(&self.tokens())
				.header("Content-Type", "application/json")
				.send(json!({"jwt": jwt.value}).to_string()),
			"exchanging the OIDC token",
		)?;
		ensure!(
			status == 200,
			"the registry refused a Trusted Publishing token: HTTP {status}: {body}"
		);
		#[derive(Deserialize)]
		struct Token {
			token: String,
		}
		let token: Token = serde_json::from_str(&body).context("parsing the Trusted Publishing token")?;
		Ok(token.token)
	}

	fn revoke(&self, token: &str) -> Result<()> {
		let (status, body) = response(
			agent()
				.delete(&self.tokens())
				.header("Authorization", &format!("Bearer {token}"))
				.call(),
			"revoking the Trusted Publishing token",
		)?;
		ensure!(
			(200..300).contains(&status),
			"revoking the Trusted Publishing token: HTTP {status}: {body}"
		);
		Ok(())
	}

	/// `cargo publish` the step's crate from the release checkout with a fresh token.
	fn upload(&self, step: &Step, manifest: &Path, target_dir: &Path) -> Result<()> {
		let (token, revoke) = match &self.oidc {
			// Trusted Publishing is configured only for a crate that exists.
			_ if step.entries.is_empty() => (std::env::var("CARGO_REGISTRY_TOKEN")?, false),
			Some(oidc) => (self.exchange(oidc)?, true),
			None => bail!("publishing {} needs GitHub Actions OIDC", step.tag),
		};
		let mut cargo = Command::new(std::env::var_os("CARGO").unwrap_or_else(|| "cargo".into()));
		cargo
			.args(["publish", "--locked", "-p", &step.krate.name, "--manifest-path"])
			.arg(manifest)
			// From the release checkout, so its own `.cargo/config.toml` and toolchain apply.
			.current_dir(manifest.parent().expect("a manifest has a directory"))
			.stdout(Stdio::from(std::io::stderr()));
		if std::env::var_os("CARGO_TARGET_DIR").is_none() {
			// A worktree checkout builds into the workspace's own target directory, warm.
			cargo.env("CARGO_TARGET_DIR", target_dir);
		}
		if self.url == index::CRATES_IO {
			cargo.env("CARGO_REGISTRY_TOKEN", &token);
		} else {
			cargo
				.args(["--registry", "rust2-release"])
				.env("CARGO_REGISTRIES_RUST2_RELEASE_INDEX", format!("sparse+{}", self.url))
				.env("CARGO_REGISTRIES_RUST2_RELEASE_TOKEN", &token)
				.env_remove("CARGO_REGISTRY_TOKEN");
		}
		let status = cargo.status().context("running cargo publish");
		let revoked = if revoke { self.revoke(&token) } else { Ok(()) };
		let status = status?;
		ensure!(status.success(), "cargo publish {} failed", step.tag);
		revoked
	}
}

/// The repository's GitHub Releases, through the REST API.
struct GitHub {
	api: String,
	repo: String,
	token: String,
	agent: ureq::Agent,
}

impl GitHub {
	fn from_env() -> Result<Self> {
		Ok(GitHub {
			api: std::env::var("GITHUB_API_URL")
				.unwrap_or_else(|_| "https://api.github.com".into())
				.trim_end_matches('/')
				.to_string(),
			repo: std::env::var("GITHUB_REPOSITORY").context("GITHUB_REPOSITORY (owner/name) is unset")?,
			token: std::env::var("GITHUB_TOKEN").context("GITHUB_TOKEN is unset, so no GitHub Release can be made")?,
			agent: agent(),
		})
	}

	fn get(&self, path: &str) -> ureq::RequestBuilder<ureq::typestate::WithoutBody> {
		self.agent
			.get(&format!("{}/repos/{}/{path}", self.api, self.repo))
			.header("Authorization", &format!("Bearer {}", self.token))
			.header("Accept", "application/vnd.github+json")
	}

	fn post(&self, path: &str, body: serde_json::Value, what: &str) -> Result<(u16, String)> {
		response(
			self.agent
				.post(&format!("{}/repos/{}/{path}", self.api, self.repo))
				.header("Authorization", &format!("Bearer {}", self.token))
				.header("Accept", "application/vnd.github+json")
				.header("Content-Type", "application/json")
				.send(body.to_string()),
			what,
		)
	}

	fn release_exists(&self, tag: &str) -> Result<bool> {
		let what = format!("looking up the GitHub Release {tag}");
		match response(self.get(&format!("releases/tags/{tag}")).call(), &what)? {
			(200, _) => Ok(true),
			(404, _) => Ok(false),
			(status, body) => bail!("{what}: HTTP {status}: {body}"),
		}
	}

	/// A release of `tag`, its notes `notes` then GitHub's generated ones since `previous`.
	fn create_release(&self, tag: &str, version: &Version, previous: Option<&str>, notes: Option<&str>) -> Result<()> {
		let mut body = notes.unwrap_or_default().trim_end().to_string();
		// One crate's release never takes the repository's Latest badge, which a batch would
		// otherwise hand to whichever crate released last.
		let mut request = json!({
			"tag_name": tag,
			"name": tag,
			"prerelease": !version.pre.is_empty(),
			"make_latest": "false",
		});
		if let Some(previous) = previous {
			let what = format!("generating notes for {tag}");
			let (status, generated) = self.post(
				"releases/generate-notes",
				json!({"tag_name": tag, "previous_tag_name": previous}),
				&what,
			)?;
			ensure!(status == 200, "{what}: HTTP {status}: {generated}");
			#[derive(Deserialize)]
			struct Notes {
				body: String,
			}
			let generated: Notes = serde_json::from_str(&generated).with_context(|| format!("parsing {what}"))?;
			if !body.is_empty() {
				body.push_str("\n\n");
			}
			body.push_str(&generated.body);
		} else {
			// GitHub prepends a given body to the notes it generates.
			request["generate_release_notes"] = true.into();
		}
		if !body.is_empty() {
			request["body"] = body.into();
		}
		let what = format!("creating the GitHub Release {tag}");
		let (status, response) = self.post("releases", request, &what)?;
		match status {
			201 => Ok(()),
			// Made concurrently by another run.
			422 if self.release_exists(tag)? => Ok(()),
			_ => bail!("{what}: HTTP {status}: {response}"),
		}
	}
}
