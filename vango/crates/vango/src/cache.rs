//! Actions keyed in `vango-cache`: a pre-discovery invocation digest, then the inputs the action read.

use std::{
	collections::{BTreeMap, BTreeSet},
	fs, io,
	path::{Path, PathBuf},
	time::{Duration, SystemTime},
};

use anyhow::{Context, Result, bail};
use tokio::runtime::Runtime;
use vango_cache::telemetry::{Lookup, Miss};
use vango_cache::{
	Artifact, CacheHit, Depfile, Digest, Error, Escaping, Hasher, InputSearch, InputSet, Observation, Output,
	Submission, cache::Cache as Clients,
};

use crate::rustc::{Invocation, utf8};

/// The daemon connection, or none when the user opted out.
pub struct Cache {
	pub clients: Option<std::sync::Arc<Clients>>,
	pub(crate) runtime: Runtime,
	uploads: std::sync::Mutex<Vec<tokio::task::JoinHandle<Result<()>>>>,
	/// Daemon connections that lookups hold until their restores end. A wave of restored units can start
	/// hundreds of lookups, and a lookup queued for a remote restore slot waits as long as they stay busy,
	/// so this leaves most of the socket's connections to commits and to other builds.
	connections: tokio::sync::Semaphore,
}

/// A quarter of the daemon's per-socket connection cap.
const CONNECTIONS: usize = vango_cache::CONNECTIONS_PER_SOCKET / 4;

/// A restored hit's outputs, by artifact.
pub struct Restored {
	pub source: Option<vango_cache::Source>,
	pub files: Vec<PathBuf>,
	pub stdout: Vec<u8>,
	pub stderr: Vec<u8>,
	pub diagnostics: Vec<u8>,
	/// The recorded inputs that matched this worktree.
	pub inputs: InputSet,
}

impl Cache {
	/// Connect to the daemon, failing unless it answers or the user passed `--no-cache`.
	pub fn connect(disabled: bool, socket: Option<&Path>) -> Result<Self> {
		let runtime = tokio::runtime::Builder::new_multi_thread().enable_all().build()?;
		if disabled {
			return Ok(Self {
				clients: None,
				runtime,
				connections: tokio::sync::Semaphore::new(CONNECTIONS),
				uploads: Default::default(),
			});
		}
		let clients = match socket {
			Some(path) => Clients::at(path)?,
			None => Clients::discover()
				.context("no Vango cache daemon found; start one with `vangod serve` or pass --no-cache")?,
		};
		runtime
			.block_on(InputSearch::new(clients.readers(), digest_of(b"vango-probe")))
			.with_context(|| {
				format!(
					"no Vango cache daemon answers at {}; start one with `vangod serve` or pass --no-cache",
					clients.endpoint.path().display()
				)
			})?;
		Ok(Self {
			clients: Some(std::sync::Arc::new(clients)),
			runtime,
			connections: tokio::sync::Semaphore::new(CONNECTIONS),
			uploads: Default::default(),
		})
	}

	pub fn enabled(&self) -> bool {
		self.clients.is_some()
	}

	/// Instrumented compiles and their observations live in the daemon's local namespace.
	pub fn instrumented(&self, invocation: Digest, inputs: &Inputs, root: &Path) -> Result<Lookup<Restored>> {
		let client = self
			.clients
			.as_deref()
			.and_then(Clients::local_tests)
			.context("local test cache unavailable")?;
		self.runtime.block_on(async {
			let _connection = self.connections.acquire().await?;
			let sets = match client.input_sets_local(invocation).await {
				Ok(sets) => sets,
				Err(Error::Busy) => return Ok(Lookup::Miss(Miss::Busy)),
				Err(Error::Corrupt(reason)) => {
					eprintln!("warning: discarding a damaged instrumented cache index: {reason}");
					return Ok(Lookup::Miss(Miss::Corrupt));
				}
				Err(error) => return Err(error.into()),
			};
			for set in sets {
				if inputs.matches(&set)?
					&& let Some(hit) = match client.lookup_local(action_key(invocation, &set)).await {
						Ok(hit) => hit,
						Err(Error::Busy) => return Ok(Lookup::Miss(Miss::Busy)),
						Err(Error::Corrupt(reason)) => {
							eprintln!("warning: discarding a damaged instrumented cache result: {reason}");
							return Ok(Lookup::Miss(Miss::Corrupt));
						}
						Err(error) => return Err(error.into()),
					} {
					match restore(hit, set, root).await {
						Ok(restored) => return Ok(Lookup::Hit(restored)),
						Err(error) => {
							let reason = error.downcast_ref::<Error>().and_then(|error| match error {
								Error::Busy => Some(Miss::Busy),
								Error::Corrupt(reason) => {
									eprintln!("warning: discarding a damaged instrumented cache result: {reason}");
									Some(Miss::Corrupt)
								}
								_ => None,
							});
							if let Some(reason) = reason {
								return Ok(Lookup::Miss(reason));
							}
							return Err(error);
						}
					}
				}
			}
			Ok(Lookup::Miss(Miss::NoObservation))
		})
	}

	/// Local-only observations keep the index and its pristine identity under one lease.
	pub fn local_artifact(&self, invocation: Digest, commit: Digest, pristine: Option<Digest>) -> Result<Vec<u8>> {
		let client = self
			.clients
			.as_deref()
			.and_then(Clients::local_tests)
			.context("local test cache unavailable")?;
		self.runtime.block_on(async {
			let _connection = self.connections.acquire().await?;
			for set in client.input_sets_local(invocation).await? {
				if set.0.get("base") != Some(&commit) || pristine.is_some_and(|d| set.0.get("executable") != Some(&d)) {
					continue;
				}
				let Some(mut hit) = client.lookup_local(action_key(invocation, &set)).await? else {
					continue;
				};
				anyhow::ensure!(
					hit.result().outputs.len() == 1 && hit.result().outputs[0].artifact == Artifact::Stdout,
					"invalid coverage artifact"
				);
				let bytes = hit
					.read(0, |r| {
						let mut bytes = Vec::new();
						r.read_to_end(&mut bytes)?;
						Ok(bytes)
					})
					.await?;
				hit.finish(true).await?;
				anyhow::ensure!(
					set.0.get("coverage") == Some(&digest_of(&bytes)) && set.0.contains_key("executable"),
					"damaged coverage index"
				);
				return Ok(bytes);
			}
			bail!("missing matching baseline")
		})
	}

	pub fn publish_local(&self, submission: Submission) -> Result<()> {
		let client = self
			.clients
			.as_deref()
			.and_then(Clients::local_tests)
			.context("coverage requires a writable cache")?;
		self.runtime.block_on(client.commit(submission))?;
		Ok(())
	}

	/// Find a result whose recorded inputs still match this worktree, and restore it.
	pub fn fetch(
		&self,
		invocation: Digest,
		inputs: &Inputs,
		root: &Path,
		action: &mut crate::explain::Action,
	) -> Result<Lookup<Restored>> {
		let Some(clients) = &self.clients else {
			return Ok(Lookup::Miss(Miss::Disabled));
		};
		let connection = self.runtime.block_on(self.connections.acquire())?;
		let mut search = match self.runtime.block_on(InputSearch::new(clients.readers(), invocation)) {
			Ok(search) => search,
			Err(Error::Busy) => return Ok(Lookup::Miss(Miss::Busy)),
			Err(error) => return Err(error.into()),
		};
		let mut reason = Miss::NoObservation;
		// Observations of the same invocation usually share most of their inputs.
		let mut digests = BTreeMap::new();
		let mut latest = SystemTime::UNIX_EPOCH;
		let mut rehash = |name: &str| {
			if let Some(digest) = digests.get(name) {
				return Ok(*digest);
			}
			let digest = inputs.rehash(name, &mut latest)?;
			digests.insert(name.to_owned(), digest);
			Ok(digest)
		};
		let mut mismatches = Vec::new();
		loop {
			let set = match self.runtime.block_on(search.next()) {
				Ok(Some(set)) => set,
				Ok(None) => break,
				Err(Error::Busy) => return Ok(Lookup::Miss(Miss::Busy)),
				Err(error) => return Err(error.into()),
			};
			if !set.matches(&mut rehash)? {
				mismatches.push(set);
				reason = reason.max(Miss::InputMismatch);
				continue;
			}
			search.matched();
			let key = action_key(invocation, &set);
			for client in clients.readers() {
				let hit = match self.runtime.block_on(client.lookup(key)) {
					Ok(Some(hit)) => hit,
					Ok(None) => {
						reason = reason.max(Miss::ResultUnavailable);
						continue;
					}
					Err(Error::Busy) => {
						reason = reason.max(Miss::Busy);
						continue;
					}
					Err(error) => return Err(error.into()),
				};
				match self.runtime.block_on(restore(hit, set.clone(), root)) {
					Ok(restored) => return Ok(Lookup::Hit(restored)),
					// The daemon invalidated the damaged result, so building locally repairs it.
					Err(error) if matches!(error.downcast_ref(), Some(Error::Corrupt(_))) => {
						reason = Miss::Corrupt;
						eprintln!("warning: discarding a damaged cache result: {error:#}");
					}
					// A daemon too busy to serve the outputs is a miss, as a busy lookup is.
					Err(error) if matches!(error.downcast_ref(), Some(Error::Busy)) => {
						reason = reason.max(Miss::Busy);
					}
					Err(error) => return Err(error),
				}
			}
		}
		drop(connection);
		if reason == Miss::InputMismatch {
			for set in mismatches {
				let mut changes = Vec::new();
				for (name, expected) in &set.0 {
					let change = match rehash(name) {
						Ok(actual) if actual == *expected => continue,
						Ok(actual) if name.starts_with("env:") && actual == env_digest(None) => "missing",
						Ok(_) if name.starts_with("env:") && *expected == env_digest(None) => "added",
						Ok(_) => "changed",
						Err(error) if error.kind() == io::ErrorKind::NotFound => "missing",
						Err(error) => {
							action.diagnostic(format!("cannot rehash {name}: {error}"));
							"unreadable"
						}
					};
					changes.push(format!("{change} {name}"));
				}
				if action.closest.is_none() || changes.len() < action.changes.len() {
					action.closest = Some(set);
					action.changes = changes;
				}
			}
		}
		Ok(Lookup::Miss(reason))
	}

	/// Cold dependencies can share one producer across simultaneous builds. Wait before
	/// taking a job token, and validate the producer's inputs in the consuming layout.
	pub fn acquire(
		&self,
		invocation: Digest,
		inputs: &Inputs,
		root: &Path,
		action: &mut crate::explain::Action,
		cold: bool,
	) -> Result<(Lookup<Restored>, Option<vango_cache::Producer>)> {
		let lookup = self.fetch(invocation, inputs, root, action)?;
		if !cold || matches!(lookup, Lookup::Hit(_)) {
			return Ok((lookup, None));
		}
		let Some(clients) = &self.clients else {
			return Ok((lookup, None));
		};
		let found = self.runtime.block_on(vango_exec::claim(clients, invocation, || {
			let workspace = inputs.workspace.to_owned();
			let target = inputs.target.to_owned();
			let env = inputs.env.clone();
			let sysroot = inputs.sysroot.map(Path::to_owned);
			let script = inputs.script.cloned();
			let removed = inputs.removed;
			move |name: &str| {
				let mut latest = SystemTime::UNIX_EPOCH;
				Inputs {
					workspace: &workspace,
					target: &target,
					env: &env,
					removed,
					sysroot: sysroot.as_deref(),
					script: script.as_ref(),
				}
				.rehash(name, &mut latest)
			}
		}));
		match found {
			vango_exec::Found::Miss(producer) => return Ok((lookup, producer)),
			vango_exec::Found::Hit(hit) => {
				let set = hit
					.result()
					.observation
					.as_ref()
					.expect("validated observation")
					.inputs
					.clone();
				match self.runtime.block_on(restore(hit, set, root)) {
					Ok(result) => return Ok((Lookup::Hit(result), None)),
					Err(error) if matches!(error.downcast_ref(), Some(Error::Busy | Error::Corrupt(_))) => {}
					Err(error) => return Err(error),
				}
			}
		}
		Ok((lookup, None))
	}

	/// Restore only on a fresh worktree miss. A busy daemon costs reuse, never a build.
	pub fn start_seed(
		&self,
		seed: &vango_cache::Seed,
		invocation: Digest,
		inputs: &Inputs,
		deps: &InputSet,
	) -> Result<bool> {
		let Some(clients) = &self.clients else {
			return Ok(false);
		};
		let _connection = self.runtime.block_on(self.connections.acquire())?;
		let mut latest = SystemTime::UNIX_EPOCH;
		let resolve = |name: &str| match deps.0.get(name) {
			Some(digest) => Ok(*digest),
			None => inputs.rehash(name, &mut latest),
		};
		match self
			.runtime
			.block_on(seed.start(clients.readers(), invocation, resolve, action_key))
		{
			Ok(publish) => Ok(publish),
			Err(Error::Busy) => Ok(false),
			Err(Error::Corrupt(reason)) => {
				eprintln!("warning: discarding a damaged seed: {reason}");
				Ok(false)
			}
			Err(error) => Err(error.into()),
		}
	}

	/// The layout lock protects these paths until drain, so even opening the outputs
	/// can wait for a transfer slot without stalling dependent units.
	pub fn upload(&self, submission: Submission) {
		self.publish(submission, None)
	}

	pub fn publish(&self, submission: Submission, producer: Option<vango_cache::Producer>) {
		let Some(client) = self.clients.as_deref().and_then(Clients::writer) else {
			return;
		};
		let client = client.clone();
		let task = self.runtime.spawn(async move {
			committed(match producer {
				Some(producer) => producer.publish(submission).await,
				None => client.commit(submission).await,
			})
		});
		self.uploads.lock().expect("upload list").push(task);
	}

	/// Wait for every transfer, including after a compiler failure, before dropping the layout lock.
	pub fn drain(&self) -> Result<()> {
		let tasks = std::mem::take(&mut *self.uploads.lock().expect("upload list"));
		let mut result = Ok(());
		for task in tasks {
			let outcome = self.runtime.block_on(task).map_err(anyhow::Error::from).and_then(|r| r);
			result = result.and(outcome);
		}
		result
	}

	/// Publish a finished action under the inputs it read.
	pub fn commit(&self, invocation: Digest, inputs: InputSet, cpu_time: Duration, outputs: Vec<Output>) {
		self.upload(submission(invocation, inputs, cpu_time, outputs));
	}
}

pub fn submission(invocation: Digest, inputs: InputSet, cpu_time: Duration, outputs: Vec<Output>) -> Submission {
	Submission {
		local_only: false,
		key: action_key(invocation, &inputs),
		observation: Some(Observation { invocation, inputs }),
		cpu_time,
		outputs,
	}
}

fn committed(result: vango_cache::Result<vango_cache::CommitOutcome>) -> Result<()> {
	match result {
		Ok(_) | Err(Error::Busy) => Ok(()),
		Err(error @ (Error::Refused(_) | Error::Invalid(_))) => {
			eprintln!("warning: cannot cache this result: {error}");
			Ok(())
		}
		Err(error) => Err(error.into()),
	}
}

pub(crate) async fn restore(mut hit: CacheHit, inputs: InputSet, root: &Path) -> Result<Restored> {
	let mut restored = Restored {
		source: hit.source,
		files: Vec::new(),
		stdout: Vec::new(),
		stderr: Vec::new(),
		diagnostics: Vec::new(),
		inputs,
	};
	let outputs = hit.result().outputs.clone();
	let mut directives = None;
	// A busy or corrupt reader can lose its lease mid-transfer. Keep its files
	// out of the next reader's result until the whole transfer succeeds.
	let stage = tempfile::tempdir_in(root)?;
	for (index, output) in outputs.iter().enumerate() {
		match &output.artifact {
			Artifact::File(name) => {
				if name.is_empty()
					|| Path::new(name)
						.components()
						.any(|c| !matches!(c, std::path::Component::Normal(_)))
				{
					bail!("invalid cache artifact name {name:?}");
				}
				let path = root.join(name);
				let destination = stage.path().join(name);
				if let Some(parent) = destination.parent() {
					fs::create_dir_all(parent)?;
				}
				hit.restore(index, destination).await?;
				restored.files.push(path);
			}
			artifact => {
				let bytes = hit
					.read(index, |reader| {
						let mut bytes = Vec::new();
						reader.read_to_end(&mut bytes)?;
						Ok(bytes)
					})
					.await?;
				match artifact {
					Artifact::Stdout => restored.stdout = bytes,
					Artifact::BuildDirectives => directives = Some(bytes),
					Artifact::Stderr => restored.stderr = bytes,
					Artifact::Diagnostics => restored.diagnostics = bytes,
					_ => bail!("unexpected cached artifact {artifact:?}"),
				}
			}
		}
	}
	// Do not leave the daemon lease idle while waiting for another linker.
	hit.finish(true).await?;
	if let Some(bytes) = directives {
		restored.stdout = vango_exec::directives(root, &bytes)?;
	}
	let mut prelinks = BTreeMap::new();
	for path in &restored.files {
		let staged = stage.path().join(path.strip_prefix(root)?);
		if let Some(parent) = path.parent() {
			fs::create_dir_all(parent)?;
		}
		if let Some(decision) = crate::link::prelink::decision_path(path) {
			prelinks.insert(decision, staged);
		} else {
			fs::rename(staged, path)?;
		}
	}
	for (decision, staged) in prelinks {
		crate::link::prelink::publish(&decision, staged.parent().context("missing prelink directory")?)?;
	}
	Ok(restored)
}

pub use vango_exec::action_key;

/// Hash one length-prefixed field so concatenations cannot collide.
pub fn field(hasher: &mut Hasher, bytes: &[u8]) {
	hasher.update(&(bytes.len() as u64).to_le_bytes());
	hasher.update(bytes);
}

pub fn digest_of(bytes: &[u8]) -> Digest {
	let mut hasher = Hasher::new();
	hasher.update(bytes);
	hasher.finalize()
}

/// Resolve observations against the consuming checkout, even if the producer has disappeared.
pub struct Inputs<'a> {
	pub workspace: &'a Path,
	pub target: &'a Path,
	pub env: &'a BTreeMap<String, String>,
	/// Inherited variables the action runs without.
	pub removed: &'static [&'static str],
	pub sysroot: Option<&'a Path>,
	pub script: Option<&'a vango_exec::Script>,
}

pub fn cargo_home() -> Option<&'static Path> {
	static HOME: std::sync::LazyLock<Option<PathBuf>> =
		std::sync::LazyLock::new(|| vango_graph::config::cargo_home().and_then(|p| std::path::absolute(p).ok()));
	HOME.as_deref()
}

impl Inputs<'_> {
	pub fn roots(&self) -> vango_exec::Roots {
		vango_exec::Roots::new([
			("workspace", Some(self.workspace)),
			("target", Some(self.target)),
			("cargo", cargo_home()),
			("sysroot", self.sysroot),
		])
	}

	fn bases(&self) -> impl Iterator<Item = (&'static str, &Path)> {
		[
			("target", Some(self.target)),
			("cargo", cargo_home().filter(|_| self.sysroot.is_some())),
			("sysroot", self.sysroot),
			("workspace", Some(self.workspace)),
		]
		.into_iter()
		.filter_map(|(name, path)| Some((name, path?)))
	}

	pub(crate) fn path(&self, path: &Path) -> Result<String> {
		for (name, base) in self.bases() {
			if let Ok(relative) = path.strip_prefix(base) {
				return Ok(format!("{name}:{}", utf8(relative)?));
			}
		}
		// Canonicalization probes the parents of the supplied roots too. Preserve
		// their kind and link observations without referring to the old checkout.
		if self.sysroot.is_some() {
			// A nested scratch target changes depth between paired builds.
			for (name, base) in std::iter::once(("workspace", self.workspace))
				.chain(self.bases().filter(|(name, _)| *name != "workspace"))
			{
				for (depth, parent) in base.ancestors().enumerate().skip(1) {
					if path == parent || (name == "workspace" && path == parent.join(".git")) {
						return Ok(format!("parent:{name}:{depth}:{}", utf8(path.strip_prefix(parent)?)?));
					}
				}
			}
		}
		Ok(format!("external:{}", utf8(path)?))
	}

	pub fn env_value<'a>(&self, name: &str, value: &'a str) -> Result<std::borrow::Cow<'a, str>> {
		if matches!(
			name,
			"CARGO_MANIFEST_DIR"
				| "CARGO_MANIFEST_PATH"
				| "OUT_DIR"
				| "CARGO_TARGET_TMPDIR"
				| "VANGO_LINKER"
				| crate::link::CAPTURE_SYSROOT
				| "RUSTC"
				| "RUSTDOC"
				| "RUSTC_LINKER"
				| "CARGO"
		) || name.starts_with("CARGO_BIN_EXE_")
		{
			Ok(self.path(Path::new(value))?.into())
		} else {
			Ok(value.into())
		}
	}

	/// Only rewrite path operands generated by vango. User flags and arbitrary strings are literal.
	pub fn invocation(
		&self,
		kind: &str,
		invocation: &Invocation,
		ambient: &[(String, String)],
		extra: &[Digest],
	) -> Result<Digest> {
		let mut hasher = Hasher::new();
		hasher.update(b"vango-invocation-v6\0");
		field(&mut hasher, kind.as_bytes());
		// Compiler and wrapper contents are already part of the toolchain identity.
		if kind == "build-script" {
			// Older stamps and daemon discoveries omit driver configuration.
			field(&mut hasher, b"driver-reads-v1");
			field(&mut hasher, self.path(&invocation.program)?.as_bytes());
		}
		field(&mut hasher, self.path(&invocation.cwd)?.as_bytes());
		hasher.update(&(invocation.args.len() as u64).to_le_bytes());
		let mut previous = "";
		for arg in &invocation.args {
			let path = match previous {
				edition if edition.starts_with("--edition=") => Some(("source", arg.as_str())),
				"--out-dir" => Some(("", arg.as_str())),
				"--remap-path-prefix" => arg.rsplit_once('=').map(|(from, to)| (to, from)),
				"--extern" => arg.split_once('='),
				"-L" => arg.split_once('=').or(Some(("", arg.as_str()))),
				"-C" => arg
					.strip_prefix("incremental=")
					.map(|p| ("incremental", p))
					.or_else(|| arg.strip_prefix("linker=").map(|p| ("linker", p))),
				_ => None,
			};
			if let Some((prefix, path)) = path {
				field(&mut hasher, prefix.as_bytes());
				field(&mut hasher, self.path(Path::new(path))?.as_bytes());
			} else {
				field(&mut hasher, arg.as_bytes());
			}
			previous = arg;
		}
		// Like Cargo, give scripts their parallelism without making it a freshness input.
		let env = self
			.env
			.iter()
			.filter(|(name, _)| kind != "build-script" || *name != "NUM_JOBS");
		hasher.update(&(env.clone().count() as u64).to_le_bytes());
		for (name, value) in env {
			field(&mut hasher, name.as_bytes());
			// The final link keys its archive closure separately, after the incremental seed.
			if name != crate::link::PRELINK {
				if matches!(name.as_str(), "RUSTC" | "RUSTC_WORKSPACE_WRAPPER") && kind == "build-script" {
					field(
						&mut hasher,
						Path::new(value).file_name().unwrap_or_default().as_encoded_bytes(),
					);
				} else if name.starts_with("DEP_") {
					field(
						&mut hasher,
						&self
							.roots()
							.normalize(value.as_bytes())
							.map_err(|_| anyhow::anyhow!("invalid root token in {name}"))?,
					);
				} else {
					field(&mut hasher, self.env_value(name, value)?.as_bytes());
				}
			}
		}
		hasher.update(&(ambient.len() as u64).to_le_bytes());
		for (name, value) in ambient {
			field(&mut hasher, name.as_bytes());
			if let Some(script) = self.script
				&& matches!(name.as_str(), "PATH" | "LD_LIBRARY_PATH" | "DYLD_LIBRARY_PATH")
			{
				field(
					&mut hasher,
					&script
						.roots()
						.normalize(value.as_bytes())
						.map_err(|_| anyhow::anyhow!("invalid root token in {name}"))?,
				);
			} else {
				field(&mut hasher, value.as_bytes());
			}
		}
		for digest in extra {
			hasher.update(digest.as_bytes());
		}
		Ok(hasher.finalize())
	}

	/// The recorded inputs whose content differs now, or that are gone.
	pub fn changed(&self, inputs: &InputSet) -> io::Result<Vec<String>> {
		let mut latest = SystemTime::UNIX_EPOCH;
		let mut changed = Vec::new();
		for (name, expected) in &inputs.0 {
			match self.rehash(name, &mut latest) {
				Ok(actual) if actual == *expected => continue,
				Err(error) if !matches!(error.kind(), io::ErrorKind::NotFound | io::ErrorKind::PermissionDenied) => {
					return Err(error);
				}
				_ => changed.push(name.clone()),
			}
		}
		Ok(changed)
	}

	/// The file a `file:` input names.
	pub fn file(&self, name: &str) -> Option<PathBuf> {
		let (base, relative) = name.strip_prefix("file:")?.split_once(':')?;
		self.resolve(base, relative)
	}

	fn resolve(&self, base: &str, relative: &str) -> Option<PathBuf> {
		if base == "parent" {
			let (name, rest) = relative.split_once(':')?;
			let (depth, leaf) = rest.split_once(':')?;
			let (_, root) = self.bases().find(|(key, _)| *key == name)?;
			return Some(root.ancestors().nth(depth.parse().ok()?)?.join(leaf));
		}
		if base == "external" {
			return Some(PathBuf::from(relative));
		}
		self.bases()
			.find(|(key, _)| *key == base)
			.map(|(_, root)| root.join(relative))
	}

	pub fn matches(&self, inputs: &InputSet) -> io::Result<bool> {
		let mut latest = SystemTime::UNIX_EPOCH;
		inputs.matches(|name| self.rehash(name, &mut latest))
	}

	/// Scripts and macro expansions can embed absolute paths without declaring a dependency.
	/// Search bounded chunks with overlap so even a path crossing a buffer boundary is seen.
	pub fn embedded_roots(&self, stdout: &[u8], files: &[PathBuf]) -> io::Result<Vec<&'static str>> {
		use std::io::Read;
		let mut roots: Vec<_> = self
			.bases()
			.map(|(name, root)| (name, root.as_os_str().as_encoded_bytes()))
			.collect();
		let overlap = roots.iter().map(|(_, root)| root.len()).max().unwrap_or_default();
		let mut found = Vec::new();
		let mut scan = |bytes: &[u8]| {
			roots.retain(|(name, root)| {
				if memchr::memmem::find(bytes, root).is_some() {
					found.push(*name);
					false
				} else {
					true
				}
			});
			roots.is_empty()
		};
		if scan(stdout) {
			return Ok(found);
		}
		let mut buffer = vec![0u8; 65536 + overlap];
		for path in files {
			let mut file = fs::File::open(path)?;
			let mut kept = 0;
			loop {
				let n = file.read(&mut buffer[kept..])?;
				if n == 0 {
					break;
				}
				let end = kept + n;
				if scan(&buffer[..end]) {
					return Ok(found);
				}
				kept = end.min(overlap);
				buffer.copy_within(end - kept..end, 0);
			}
		}
		Ok(found)
	}

	/// Key where a path really leads, relative to a root when it stays inside one. Equal bytes
	/// behind a repointed link are another input, as a sandbox grants access by real path.
	fn real(&self, path: &Path, hash: &mut Hasher, latest: &mut SystemTime) -> io::Result<()> {
		let real = fs::canonicalize(path)?;
		if real != path {
			// Linux follows at most 40 links, so more means one changed since the call above.
			let mut path = path.to_owned();
			for _ in 0..40 {
				// The outermost link resolves first, so a later `..` applies to its target.
				let Some(link) = path.ancestors().filter(|p| p.is_symlink()).last() else {
					break;
				};
				*latest = (*latest).max(fs::symlink_metadata(link)?.modified()?);
				let target = link.parent().unwrap_or(link).join(fs::read_link(link)?);
				let rest = path.strip_prefix(link).map_err(io::Error::other)?;
				path = target.components().chain(rest.components()).collect();
			}
		}
		for (name, base) in self.bases() {
			// A prefix of a real path is itself real. Only a root spelled through a link needs resolving.
			let relative = real.strip_prefix(base).ok().or_else(|| {
				let base = fs::canonicalize(base).ok()?;
				real.strip_prefix(base).ok()
			});
			if let Some(relative) = relative {
				field(hash, name.as_bytes());
				field(hash, relative.as_os_str().as_encoded_bytes());
				return Ok(());
			}
		}
		field(hash, b"external");
		field(hash, real.as_os_str().as_encoded_bytes());
		Ok(())
	}

	fn rehash(&self, name: &str, latest: &mut SystemTime) -> io::Result<Digest> {
		if let Some(script) = self.script {
			return script.digest(name);
		}
		if name == "local-link" {
			let mut hash = Hasher::new();
			for (name, value) in crate::exec::ambient(crate::exec::Ambient::Script) {
				field(&mut hash, name.as_bytes());
				field(&mut hash, value.as_bytes());
			}
			return Ok(hash.finalize());
		}
		if let Some(root) = name.strip_prefix("location:") {
			let (_, path) = self
				.bases()
				.find(|(key, _)| *key == root)
				.ok_or(io::ErrorKind::NotFound)?;
			return Ok(digest_of(path.as_os_str().as_encoded_bytes()));
		}
		if name == "location" {
			let mut hash = Hasher::new();
			for (_, root) in self.bases() {
				field(&mut hash, root.as_os_str().as_encoded_bytes());
			}
			return Ok(hash.finalize());
		}
		if let Some(var) = name.strip_prefix("env:") {
			// A path actually read by env! can be embedded in the result. Keep its real value.
			let inherited = || std::env::var(var).ok().filter(|_| !self.removed.contains(&var));
			let value = self.env.get(var).cloned().or_else(inherited);
			return Ok(env_digest(value.as_deref()));
		}
		let invalid = || io::Error::new(io::ErrorKind::InvalidData, format!("unknown input {name}"));
		if let Some(group) = name.strip_prefix("probes:") {
			let mut hash = Hasher::new();
			for probe in group.split('\0') {
				if !matches!(
					probe.split_once(':'),
					Some(("absent" | "link" | "dir" | "list" | "file", _))
				) {
					return Err(invalid());
				}
				hash.update(self.rehash(probe, latest)?.as_bytes());
			}
			return Ok(hash.finalize());
		}
		if let Some(group) = name.strip_prefix("siblings:") {
			let (parent, leaves): (String, Vec<String>) = serde_json::from_str(group)?;
			if !matches!(
				parent.split_once(':'),
				Some(("fixture" | "listing" | "directory" | "absent", _))
			) {
				return Err(invalid());
			}
			let mut hash = Hasher::new();
			for leaf in leaves {
				hash.update(self.rehash(&format!("{parent}/{leaf}"), latest)?.as_bytes());
			}
			return Ok(hash.finalize());
		}
		let (kind, path) = name.split_once(':').ok_or_else(invalid)?;
		let (base, relative) = path.split_once(':').ok_or_else(invalid)?;
		let path = self.resolve(base, relative).ok_or(io::ErrorKind::NotFound)?;
		match kind {
			"absent" => match fs::metadata(&path) {
				Err(e) if matches!(e.kind(), io::ErrorKind::NotFound | io::ErrorKind::NotADirectory) => {
					Ok(digest_of(b"absent"))
				}
				Ok(_) => Err(io::ErrorKind::NotFound.into()),
				Err(e) => Err(e),
			},
			"directory" | "listing" => {
				if !path.is_dir() {
					return Err(io::ErrorKind::NotFound.into());
				}
				let mut hash = Hasher::new();
				self.real(&path, &mut hash, latest)?;
				if kind == "listing" {
					*latest = (*latest).max(fs::metadata(&path)?.modified()?);
					// A test can observe both iteration order and d_type without opening entries.
					for entry in fs::read_dir(&path)? {
						let entry = entry?;
						field(&mut hash, entry.file_name().as_encoded_bytes());
						#[cfg(unix)]
						{
							use std::os::unix::fs::MetadataExt;
							hash.update(&(entry.metadata()?.mode() & 0o170000).to_le_bytes());
						}
					}
				}
				Ok(hash.finalize())
			}
			"link" | "list" | "dir" => {
				if kind == "list" {
					*latest = (*latest).max(fs::metadata(&path)?.modified()?);
				}
				vango_exec::traced_digest(state()?, kind, &path)
			}
			"file" => {
				let digest = file_digest(&path)?;
				*latest = (*latest)
					.max(fs::metadata(&path)?.modified()?)
					.max(fs::symlink_metadata(&path)?.modified()?);
				Ok(digest)
			}
			#[cfg(unix)]
			"fixture" => {
				use std::os::unix::fs::MetadataExt;
				let metadata = match fs::metadata(&path) {
					Ok(meta) if meta.is_file() => meta,
					Err(e) if e.kind() != io::ErrorKind::NotADirectory => return Err(e),
					_ => return Err(io::ErrorKind::NotFound.into()),
				};
				*latest = (*latest)
					.max(metadata.modified()?)
					.max(fs::symlink_metadata(&path)?.modified()?);
				let mut hash = Hasher::new();
				self.real(&path, &mut hash, latest)?;
				hash.update(&metadata.mode().to_le_bytes());
				hash.update_reader(fs::File::open(&path)?)?;
				Ok(hash.finalize())
			}
			"archives" | "libraries" => {
				let mut hash = Hasher::new();
				if path.is_dir() {
					*latest = (*latest).max(fs::metadata(&path)?.modified()?);
				}
				for file in vango_exec::libraries(&path, kind == "libraries")? {
					field(
						&mut hash,
						file.file_name().ok_or(io::ErrorKind::InvalidData)?.as_encoded_bytes(),
					);
					hash.update(file_digest(&file)?.as_bytes());
					*latest = (*latest)
						.max(fs::metadata(&file)?.modified()?)
						.max(fs::symlink_metadata(&file)?.modified()?);
				}
				Ok(hash.finalize())
			}
			"tree" | "package" => {
				let mut hasher = Hasher::new();
				let skip: &[&str] = if kind == "package" { &["target", ".git"] } else { &[] };
				tree(&mut hasher, &path, skip, latest)?;
				Ok(hasher.finalize())
			}
			_ => Err(invalid()),
		}
	}

	/// A link without a complete report may only bypass execution in this layout.
	pub fn local_link(&self, names: &mut BTreeSet<String>, dirs: impl Iterator<Item = PathBuf>) -> Result<()> {
		names.insert("local-link".into());
		let search = ["LIBRARY_PATH", "LIB", "LIBPATH"]
			.into_iter()
			.filter_map(std::env::var_os)
			.flat_map(|value| std::env::split_paths(&value).collect::<Vec<_>>());
		for path in dirs.chain(search) {
			if !path.as_os_str().is_empty() {
				names.insert(format!("libraries:{}", self.path(&self.workspace.join(path))?));
			}
		}
		Ok(())
	}

	/// Link consumers still need the current inputs when the script itself cannot be cached.
	pub fn link_inputs(&self, mut hash: Hasher, names: BTreeSet<String>) -> Result<Digest> {
		let mut latest = SystemTime::UNIX_EPOCH;
		for name in names {
			field(&mut hash, name.as_bytes());
			match self.rehash(&name, &mut latest) {
				Ok(digest) => field(&mut hash, digest.as_bytes()),
				Err(e) if e.kind() == io::ErrorKind::NotFound => field(&mut hash, &[]),
				Err(e) => return Err(e).with_context(|| format!("hashing link input {name}")),
			}
		}
		Ok(hash.finalize())
	}

	/// Discovery happens after execution. A concurrent save could pair old outputs with new inputs.
	pub fn observe(&self, names: BTreeSet<String>, started: SystemTime) -> Result<Option<InputSet>> {
		let mut latest = SystemTime::UNIX_EPOCH;
		let mut inputs = InputSet::default();
		for name in names {
			match self.rehash(&name, &mut latest) {
				Ok(digest) if latest < started => {
					inputs.0.insert(name, digest);
				}
				Ok(_) => return Ok(None),
				Err(e) if matches!(e.kind(), io::ErrorKind::NotFound | io::ErrorKind::PermissionDenied) => {
					return Ok(None);
				}
				Err(e) => return Err(e).with_context(|| format!("observing {name}")),
			}
		}
		Ok(Some(inputs))
	}

	pub fn script(&self, cwd: &Path, directives: &crate::script::Directives) -> Result<BTreeSet<String>> {
		let mut names = BTreeSet::new();
		if directives.rerun_if_changed.is_empty() {
			names.insert(format!("package:{}", self.path(cwd)?));
		}
		for path in &directives.rerun_if_changed {
			let path = cwd.join(path);
			let kind = if path.is_dir() { "tree" } else { "file" };
			names.insert(format!("{kind}:{}", self.path(&path)?));
		}
		for var in &directives.rerun_if_env_changed {
			names.insert(format!("env:{var}"));
		}
		Ok(names)
	}

	/// Dep-info misses proc macro reads. Dependency directories can still be
	/// changing during metadata pipelining and are keyed by the scheduler.
	pub fn compiler_reads(
		&self,
		reads: Option<io::Result<vango_cache::Reads>>,
		names: &mut BTreeSet<String>,
		layouts: &crate::layout::Layouts,
		incremental: Option<&Path>,
	) -> Result<bool> {
		let Some(reads) = reads else { return Ok(true) };
		let mut private = vec![state()?.dir().to_owned()];
		private.extend(self.sysroot.into_iter().chain(incremental).map(Path::to_owned));
		for layout in layouts.all() {
			private.push(layout.deps.clone());
			private.push(layout.dylib.clone());
		}
		private.extend(
			private
				.iter()
				.filter_map(|dir| dir.canonicalize().ok())
				.collect::<Vec<_>>(),
		);
		let reads = match reads {
			Ok(reads) => reads,
			Err(error) => {
				eprintln!("vango: not caching compile: {error}");
				return Ok(false);
			}
		};
		let observed = match reads.inputs(&private) {
			Ok(inputs) => inputs,
			Err(error) => {
				eprintln!("vango: not caching compile: {error}");
				return Ok(false);
			}
		};
		// Hundreds of loader probes share one digest in stamps and explain reports.
		// Keep ordinary source inputs individual for splice and change attribution.
		// A path cannot contain NUL, so the group can be checked without parsing JSON.
		let mut probes = BTreeSet::new();
		// A splice may already carry probes from the pristine compile. Keep one
		// canonical group so a partial retrace matches a full one.
		for group in names.extract_if(.., |name| name.starts_with("probes:")) {
			probes.extend(group["probes:".len()..].split('\0').map(str::to_owned));
		}
		for input in observed {
			let (kind, path) = vango_exec::traced_kind(&input);
			let Ok(name) = self.path(path) else { return Ok(false) };
			if reads.probed(path) {
				probes.insert(format!("link:{name}"));
			}
			if kind == "file" && !(name.starts_with("external:") || name.starts_with("sysroot:")) {
				names.insert(format!("file:{name}"));
			} else {
				probes.insert(format!("{kind}:{name}"));
			}
		}
		if !probes.is_empty() {
			names.insert(format!("probes:{}", probes.into_iter().collect::<Vec<_>>().join("\0")));
		}
		Ok(true)
	}

	/// Parse a rustc dep-info file into `file:` and `env:` inputs, resolving paths against `cwd`.
	pub fn dep_info(&self, text: &str, cwd: &Path, mounts: Option<&vango_cache::Mounts>) -> Result<BTreeSet<String>> {
		let depfile = Depfile::parse(text, Escaping::Rustc)?;
		let mut inputs: BTreeSet<String> = depfile.env.iter().map(|name| format!("env:{name}")).collect();
		for path in depfile.inputs {
			let host = match mounts {
				Some(mounts) => mounts.host(mounts.cwd().join(path)),
				None => cwd.join(path),
			};
			inputs.insert(format!("file:{}", self.path(&host)?));
		}
		Ok(inputs)
	}
}

fn env_digest(value: Option<&str>) -> Digest {
	let mut hasher = Hasher::new();
	match value {
		Some(value) => {
			hasher.update(b"set\0");
			hasher.update(value.as_bytes());
		}
		None => {
			hasher.update(b"unset\0");
		}
	}
	hasher.finalize()
}

pub fn state() -> io::Result<&'static vango_exec::State> {
	static STATE: std::sync::LazyLock<io::Result<vango_exec::State>> =
		std::sync::LazyLock::new(vango_exec::State::open);
	STATE
		.as_ref()
		.map_err(|error| io::Error::new(error.kind(), error.to_string()))
}

pub fn file_digest(path: &Path) -> io::Result<Digest> {
	state()?.digest(path)
}

fn tree(hasher: &mut Hasher, path: &Path, skip: &[&str], latest: &mut SystemTime) -> io::Result<()> {
	let metadata = fs::symlink_metadata(path)?;
	if metadata.is_symlink() {
		hasher.update(b"l");
		field(hasher, fs::read_link(path)?.as_os_str().as_encoded_bytes());
	} else if metadata.is_dir() {
		hasher.update(b"d");
		let mut entries: Vec<_> = fs::read_dir(path)?.collect::<io::Result<_>>()?;
		entries.sort_by_key(|entry| entry.file_name());
		for entry in entries {
			let name = entry.file_name();
			if skip.iter().any(|s| name == *s) {
				continue;
			}
			field(hasher, name.as_encoded_bytes());
			tree(hasher, &entry.path(), &[], latest)?;
		}
		hasher.update(b"e");
	} else {
		hasher.update(b"f");
		hasher.update(file_digest(path)?.as_bytes());
	}
	*latest = (*latest).max(fs::symlink_metadata(path)?.modified()?);
	Ok(())
}

#[cfg(test)]
mod test;
