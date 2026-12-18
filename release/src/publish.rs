//! `rust2-release publish`: upload, tag, and release each crate of a release commit, resuming
//! wherever an earlier run stopped.

mod packed;
use packed::Packed;

use std::collections::{BTreeMap, BTreeSet};
use std::io::Read;
use std::path::Path;
use std::process::Stdio;
use std::time::{Duration, Instant};

use anyhow::{Context, Result, bail, ensure};
use semver::Version;
use serde::Deserialize;
use serde_json::{Value, json};

use crate::archive;
use crate::git::{self, git};
use crate::github::{self, agent, response};
use crate::index::{self, Entry, Index};
use crate::workspace::{Crate, PathDependency, Workspace};

/// How long a published version may take to appear in the index.
const VISIBLE_TIMEOUT: Duration = Duration::from_secs(600);
/// The longest pause between index polls.
const POLL_MAX: Duration = Duration::from_secs(30);

pub struct Options<'a> {
	pub manifest: Option<&'a Path>,
	pub index: &'a Index,
	/// The release commit (default: `HEAD`).
	pub commit: Option<&'a str>,
	pub archive: Option<&'a Path>,
	pub notes: Notes<'a>,
	/// The batch as `name@version`, as a release record lists it; empty derives it from the commit.
	pub batch: &'a [String],
}

/// What each new GitHub Release says.
pub enum Notes<'a> {
	/// The text each opens with, if any, then GitHub's generated notes since the crate's previous tag.
	Lead(Option<&'a Path>),
	/// Each crate's own notes, by name, from its release record, and nothing else: generated notes
	/// would list every pull request since the previous tag, other crates' included.
	Recorded(&'a BTreeMap<String, String>),
}

/// One crate of the batch and what it still needs.
struct Step<'a> {
	krate: &'a Crate,
	tag: String,
	/// Every version of it the index lists.
	entries: Vec<Entry>,
	upload: bool,
	push_tag: bool,
	/// Its only version on the index is this one, so it needs a trusted publisher registered.
	first: bool,
	/// Its GitHub Release is missing.
	release: bool,
}

/// Publish every crate at the release commit whose version is not yet uploaded, tagged on that
/// commit, and released, in dependency order. Each crate is uploaded, then tagged only once the
/// index shows it, then released, so a rerun after any failure picks up where it stopped.
pub fn publish(options: Options) -> Result<()> {
	let here = Workspace::load(options.manifest)?;
	let root = git::toplevel(&here.root)?;
	let commit = git::commit(&root, options.commit.unwrap_or("HEAD"))?;
	let relative = crate::workspace::strip_prefix(&here.root, &root)
		.context("the workspace is outside its repository")?
		.to_path_buf();

	let clean = git(&root, &["status", "--porcelain"])?.is_empty();
	let checkout = if clean && git::commit(&root, "HEAD")? == commit {
		git::Checkout::Here(root.clone())
	} else {
		git::Checkout::worktree(&root, &commit)?
	};
	let manifest = checkout.dir().join(&relative).join("Cargo.toml");
	let workspace = Workspace::load(Some(&manifest))?;
	let tags = git::remote_tags(&root)?;

	let mut packed = None;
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
		if let Some(path) = options.archive {
			packed = Some(Packed::read(path, krate, &commit)?);
		}
		listed.insert(name.to_string(), version);
	}

	// Without a listed batch, a version on the index belongs to this one only if its archive was
	// packaged from the release commit, or names none but is tagged there; any other is another
	// batch's. A listed member must be either.
	let cache = here.target_dir.join("rust2-release/crates");
	std::fs::create_dir_all(&cache).with_context(|| format!("creating {}", cache.display()))?;
	let mut steps = Vec::new();
	// A listed batch looks up only its members, so an unrelated crate's lookup can't fail it.
	let mut index = BTreeMap::new();
	let batch = |name: &str| listed.is_empty() || listed.contains_key(name);
	for krate in workspace.crates.iter().filter(|c| c.publish && batch(&c.name)) {
		let entries = options
			.index
			.versions(&krate.name)
			.with_context(|| format!("looking up {} in the index", krate.name))?;
		index.insert(krate.name.as_str(), entries);
	}
	// Only a crate still to upload waits on its siblings.
	let ships = |name: &str| {
		let version = &workspace.get(name).expect("a workspace crate").version;
		batch(name) && !index[name].iter().any(|e| e.vers == *version)
	};
	let published =
		|dep: &PathDependency| index::matching(&index[dep.package.as_str()], &dep.req, &dep.features).is_some();
	for krate in order(&workspace, ships, published)? {
		if !batch(&krate.name) {
			continue;
		}
		let tag = format!("{}-v{}", krate.name, krate.version);
		let entries = &index[krate.name.as_str()];
		let uploaded = entries.iter().find(|e| e.vers == krate.version);
		let tagged = tags.get(&tag);
		if let (Some(archive), Some(entry)) = (&packed, uploaded) {
			archive.verify(entry)?;
		} else if let Some(entry) = uploaded {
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
			first: entries.iter().all(|e| e.vers == krate.version),
			release: false,
			krate,
			tag,
			entries: entries.clone(),
		});
	}
	if steps.is_empty() {
		eprintln!("nothing to publish at {commit}");
		return Ok(());
	}

	// Every credential is checked before the first upload, so a missing one stops nothing halfway.
	let github = github::GitHub::from_env()?;
	for step in &mut steps {
		step.release = !github.release_exists(&step.tag)?;
	}
	let lead = match options.notes {
		Notes::Lead(Some(path)) => {
			std::fs::read_to_string(path).with_context(|| format!("reading {}", path.display()))?
		}
		Notes::Lead(None) => String::new(),
		Notes::Recorded(notes) => {
			for step in steps.iter().filter(|s| s.release) {
				ensure!(
					notes.contains_key(&step.krate.name),
					"the release record has no notes for {}",
					step.krate.name
				);
			}
			String::new()
		}
	};
	let oidc = Oidc::from_env();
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
			oidc: oidc.as_ref(),
		});
	}
	// A first release's GitHub Release waits on its trusted publisher, so a released crate never
	// lacks one, however the release was run.
	let trust = match steps.iter().find(|s| s.first && s.release) {
		Some(step) => Some(Trust::from_env(options.index, oidc.as_ref(), &step.tag)?),
		None => None,
	};

	let target_dir = here.target_dir;
	for step in &steps {
		let name = &step.krate.name;
		if step.upload {
			let registry = registry.as_ref().expect("checked above");
			registry.upload(step, &manifest, &target_dir, packed.as_ref())?;
			wait_visible(options.index, step, packed.as_ref())?;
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
		if step.release {
			if step.first {
				trust.as_ref().expect("checked above").register(name)?;
			}
			// Notes span the crate's own previous release, not whichever crate released last.
			let previous = step
				.entries
				.iter()
				.filter(|e| !e.yanked && e.vers.pre.is_empty() && e.vers < step.krate.version)
				.map(|e| (e.vers.clone(), format!("{name}-v{}", e.vers)))
				.filter(|(_, t)| tags.contains_key(t))
				.max()
				.map(|(_, t)| t);
			match options.notes {
				Notes::Lead(_) => github.create_release(
					&step.tag,
					&step.krate.version,
					&lead,
					previous
						.as_deref()
						.map_or(github::Generated::All, github::Generated::Since),
				)?,
				Notes::Recorded(notes) => {
					github.create_release(&step.tag, &step.krate.version, &notes[name], github::Generated::None)?
				}
			}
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

/// The publishable crates: first each one `ships` leaves out, then each one it keeps (still to
/// package or upload) after every kept crate it depends on (normal and build) and every kept crate
/// it names as a versioned dev-dependency, unless `published` finds a non-yanked version
/// satisfying its requirement and requested features.
///
/// `cargo publish` keeps a dev-dependency that has a version and resolves it on the registry, so
/// a crate packaged before such a sibling needs a published version of it that the requirement
/// accepts. Mutual dev-dependencies leave no other way to break their cycle, so one is relaxed
/// only when nothing else can go, preferring a crate on the cycle.
pub fn order(
	workspace: &Workspace,
	ships: impl Fn(&str) -> bool,
	published: impl Fn(&PathDependency) -> bool,
) -> Result<Vec<&Crate>> {
	let mut order: Vec<&Crate> = Vec::new();
	let mut pending: BTreeMap<&str, Edges> = BTreeMap::new();
	for krate in workspace.crates.iter().filter(|c| c.publish) {
		if !ships(&krate.name) {
			order.push(krate);
			continue;
		}
		let hard = workspace.edges(krate)?.into_iter().map(|dep| dep.package).collect();
		let soft = workspace.dev_edges(krate)?;
		pending.insert(&krate.name, (hard, soft));
	}
	let kept: BTreeSet<String> = pending.keys().map(|k| k.to_string()).collect();
	for (hard, soft) in pending.values_mut() {
		hard.retain(|dep| kept.contains(dep));
		soft.retain(|dep| kept.contains(&dep.package));
	}
	while !pending.is_empty() {
		let relaxable = |(_, (hard, soft)): &(&&str, &Edges)| hard.is_empty() && soft.iter().all(&published);
		let ready = pending
			.iter()
			.find(|(_, (hard, soft))| hard.is_empty() && soft.is_empty())
			.or_else(|| pending.iter().find(|c| relaxable(c) && on_cycle(&pending, c.0)))
			.or_else(|| pending.iter().find(relaxable))
			.map(|(name, _)| *name);
		let Some(ready) = ready else {
			let blocked: Vec<String> = pending
				.iter()
				.flat_map(|(name, (_, soft))| soft.iter().map(move |dep| format!("{name} on {dep}")))
				.collect();
			bail!(
				"no publish order among {:?}: a dependency cycle, or dev-dependencies no published version meets ({}); make such a dev-dependency path-only so `cargo publish` strips it",
				pending.keys().collect::<Vec<_>>(),
				blocked.join(", ")
			);
		};
		pending.remove(ready);
		for (hard, soft) in pending.values_mut() {
			hard.remove(ready);
			soft.retain(|dep| dep.package != ready);
		}
		order.push(workspace.get(ready).expect("a workspace crate"));
	}
	Ok(order)
}

/// A crate's pending normal and build dependencies, and its versioned dev-dependencies.
type Edges = (BTreeSet<String>, Vec<PathDependency>);

/// Whether `start` reaches itself through the pending crates' remaining edges.
fn on_cycle(pending: &BTreeMap<&str, Edges>, start: &str) -> bool {
	let mut seen = BTreeSet::new();
	let mut stack = vec![start];
	while let Some(name) = stack.pop() {
		let (hard, soft) = &pending[name];
		for next in hard.iter().chain(soft.iter().map(|dep| &dep.package)) {
			if next == start {
				return true;
			}
			if seen.insert(next.as_str()) {
				stack.push(next);
			}
		}
	}
	false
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

/// Push `tag` at `commit` to `origin`, accepting a concurrent push of the same tag and commit.
fn push_tag(root: &Path, tag: &str, commit: &str) -> Result<()> {
	let pushed = git(
		root,
		&["push", "--quiet", "origin", &format!("{commit}:refs/tags/{tag}")],
	);
	if let Err(e) = pushed {
		let now = git::remote_tags(root)?;
		match now.get(tag) {
			Some(sha) if sha == commit => {}
			Some(sha) => bail!("tag {tag} appeared at {sha}, not the release commit {commit}"),
			None => return Err(e.context(format!("pushing tag {tag}"))),
		}
	}
	Ok(())
}

/// Poll the index, backing off, until it lists the step's version.
fn wait_visible(index: &Index, step: &Step, packed: Option<&Packed>) -> Result<()> {
	let start = Instant::now();
	let mut pause = Duration::from_secs(1);
	loop {
		if let Some(entry) = index
			.versions(&step.krate.name)?
			.iter()
			.find(|e| e.vers == step.krate.version)
		{
			if let Some(archive) = packed {
				archive.verify(entry)?;
			}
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

/// Where crates upload: the index and the web API it names.
struct Registry<'a> {
	url: String,
	api: String,
	oidc: Option<&'a Oidc>,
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

	/// The job's OIDC token for the host of the registry's `api`.
	fn token(&self, api: &str) -> Result<String> {
		let audience = api
			.split_once("://")
			.map_or(api, |(_, rest)| rest)
			.split(['/', ':'])
			.next()
			.unwrap_or_default();
		let separator = if self.url.contains('?') { '&' } else { '?' };
		let (status, body) = response(
			agent()
				.get(&format!("{}{separator}audience={audience}", self.url))
				.header("Authorization", &format!("Bearer {}", self.bearer))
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
		Ok(jwt.value)
	}
}

/// A JWT's claims, unverified: GitHub issued it over TLS to the job's own bearer token.
fn claims(jwt: &str) -> Result<Value> {
	let payload = jwt.split('.').nth(1).context("the OIDC token is not a JWT")?;
	let payload = base64url(payload).context("decoding the OIDC token's claims")?;
	serde_json::from_slice(&payload).context("parsing the OIDC token's claims")
}

/// Decode unpadded base64url, as JWTs use.
fn base64url(text: &str) -> Result<Vec<u8>> {
	let (mut bytes, mut acc, mut bits) = (Vec::new(), 0u32, 0);
	for c in text.bytes() {
		let sextet = match c {
			b'A'..=b'Z' => c - b'A',
			b'a'..=b'z' => c - b'a' + 26,
			b'0'..=b'9' => c - b'0' + 52,
			b'-' => 62,
			b'_' => 63,
			_ => bail!("{:?} is not base64url", c as char),
		};
		acc = (acc << 6 | u32::from(sextet)) & 0xfff;
		bits += 6;
		if bits >= 8 {
			bits -= 8;
			bytes.push((acc >> bits) as u8);
		}
	}
	ensure!(bits < 6, "base64url text of impossible length {}", text.len());
	Ok(bytes)
}

impl Registry<'_> {
	fn tokens(&self) -> String {
		format!("{}/api/v1/trusted_publishing/tokens", self.api)
	}

	/// A short-lived token from Trusted Publishing: GitHub's OIDC token for the registry's host,
	/// exchanged at the registry.
	fn exchange(&self, oidc: &Oidc) -> Result<String> {
		let jwt = oidc.token(&self.api)?;
		let (status, body) = response(
			agent()
				.post(&self.tokens())
				.header("Content-Type", "application/json")
				.send(json!({"jwt": jwt}).to_string()),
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

	/// Upload the verified bytes or have Cargo package the checkout with a fresh token.
	fn upload(&self, step: &Step, manifest: &Path, target_dir: &Path, packed: Option<&Packed>) -> Result<()> {
		let (token, revoke) = match &self.oidc {
			// Trusted Publishing is configured only for a crate that exists.
			_ if step.entries.is_empty() => (std::env::var("CARGO_REGISTRY_TOKEN")?, false),
			Some(oidc) => (self.exchange(oidc)?, true),
			None => bail!("publishing {} needs GitHub Actions OIDC", step.tag),
		};
		let result = match packed {
			Some(archive) => archive.upload(&self.api, &token),
			None => self.cargo_publish(step, manifest, target_dir, &token),
		};
		let revoked = if revoke { self.revoke(&token) } else { Ok(()) };
		result.and(revoked)
	}

	fn cargo_publish(&self, step: &Step, manifest: &Path, target_dir: &Path, token: &str) -> Result<()> {
		let mut cargo = crate::toolchain::cargo(manifest.parent().expect("a manifest has a directory"))?;
		cargo
			.args(["publish", "--locked", "-p", &step.krate.name, "--manifest-path"])
			.arg(manifest)
			.stdout(Stdio::from(std::io::stderr()));
		if std::env::var_os("CARGO_TARGET_DIR").is_none() {
			// A worktree checkout builds into the workspace's own target directory, warm.
			cargo.env("CARGO_TARGET_DIR", target_dir);
		}
		if self.url == index::CRATES_IO {
			cargo.env("CARGO_REGISTRY_TOKEN", token);
		} else {
			cargo
				.args(["--registry", "rust2-release"])
				.env("CARGO_REGISTRIES_RUST2_RELEASE_INDEX", format!("sparse+{}", self.url))
				.env("CARGO_REGISTRIES_RUST2_RELEASE_TOKEN", token)
				.env_remove("CARGO_REGISTRY_TOKEN");
		}
		let status = cargo.status().context("running cargo publish")?;
		ensure!(status.success(), "cargo publish {} failed", step.tag);
		Ok(())
	}
}

/// crates.io Trusted Publishing configurations, managed with the first-publish token.
struct Trust {
	api: String,
	token: String,
	owner: String,
	repo: String,
	workflow: String,
	/// The job's GitHub environment, from its OIDC token, which a registration must name exactly.
	environment: Option<String>,
}

impl Trust {
	/// Everything registering needs, checked before any upload; `tag` names the first release.
	fn from_env(index: &Index, oidc: Option<&Oidc>, tag: &str) -> Result<Self> {
		let what = format!("registering {tag}'s trusted publisher, as a crate's first release,");
		let api = index.api.clone().context("the index's config.json names no api")?;
		let token =
			std::env::var("CARGO_REGISTRY_TOKEN").with_context(|| format!("{what} needs CARGO_REGISTRY_TOKEN"))?;
		let repository = std::env::var("GITHUB_REPOSITORY").context("GITHUB_REPOSITORY (owner/name) is unset")?;
		let (owner, repo) = repository
			.split_once('/')
			.with_context(|| format!("GITHUB_REPOSITORY {repository} is not owner/name"))?;
		// `owner/repo/.github/workflows/release.yml@refs/heads/release`.
		let reference = std::env::var("GITHUB_WORKFLOW_REF")
			.with_context(|| format!("{what} needs GITHUB_WORKFLOW_REF, the workflow to trust"))?;
		let workflow = reference
			.split('@')
			.next()
			.and_then(|path| path.rsplit('/').next())
			.filter(|file| !file.is_empty())
			.with_context(|| format!("GITHUB_WORKFLOW_REF {reference} names no workflow file"))?;
		let oidc = oidc.with_context(|| {
			format!("{what} needs GitHub Actions OIDC (`permissions: id-token: write`) to learn the job's environment")
		})?;
		let claims = claims(&oidc.token(&api)?)?;
		let environment = match &claims["environment"] {
			Value::Null => None,
			Value::String(name) => Some(name.clone()),
			other => bail!("the OIDC token's environment claim is {other}, not a name"),
		};
		Ok(Trust {
			api,
			token,
			owner: owner.to_string(),
			repo: repo.to_string(),
			workflow: workflow.to_string(),
			environment,
		})
	}

	fn url(&self) -> String {
		format!(
			"{}/api/v1/trusted_publishing/github_configs",
			self.api.trim_end_matches('/')
		)
	}

	/// Whether `name` trusts this repository's workflow in exactly this job's environment.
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
				&& c["environment"].as_str() == self.environment.as_deref()
		}))
	}

	/// Trust this repository's workflow, in this job's environment, to publish `name` over OIDC,
	/// unless it already does.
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
						"environment": self.environment,
					}})
					.to_string(),
				),
			&what,
		)?;
		ensure!((200..300).contains(&status), "{what}: HTTP {status}: {body}");
		eprintln!(
			"{name} now trusts {}/{}'s {} in {}",
			self.owner,
			self.repo,
			self.workflow,
			self.environment
				.as_deref()
				.map_or("any environment".to_string(), |e| format!("environment {e}"))
		);
		Ok(())
	}
}

#[cfg(test)]
mod tests {
	use super::base64url;

	#[test]
	fn base64url_decodes_every_length() {
		assert_eq!(base64url("").unwrap(), b"");
		assert_eq!(base64url("Zg").unwrap(), b"f");
		assert_eq!(base64url("Zm8").unwrap(), b"fo");
		assert_eq!(base64url("Zm9v").unwrap(), b"foo");
		assert_eq!(base64url("-_8").unwrap(), [0xfb, 0xff]);
		assert!(base64url("Zm9vY").is_err());
		assert!(base64url("Zm9v+").is_err());
	}
}
