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
	clients: Option<Clients>,
	runtime: Runtime,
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
			clients: Some(clients),
			runtime,
			connections: tokio::sync::Semaphore::new(CONNECTIONS),
			uploads: Default::default(),
		})
	}

	pub fn enabled(&self) -> bool {
		self.clients.is_some()
	}

	/// Local-only observations keep the index and its pristine identity under one lease.
	pub fn local_artifact(&self, invocation: Digest, commit: Digest, pristine: Option<Digest>) -> Result<Vec<u8>> {
		let clients = self.clients.as_ref().context("cache disabled")?;
		self.runtime.block_on(async {
			let _connection = self.connections.acquire().await?;
			for client in clients.readers() {
				for set in client.input_sets_local(invocation).await? {
					if set.0.get("base") != Some(&commit)
						|| pristine.is_some_and(|d| set.0.get("executable") != Some(&d))
					{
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
			}
			bail!("missing matching baseline")
		})
	}

	pub fn publish_local(&self, submission: Submission) -> Result<()> {
		let client = self
			.clients
			.as_ref()
			.and_then(Clients::writer)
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
		let Some(client) = self.clients.as_ref().and_then(Clients::writer) else {
			return;
		};
		let client = client.clone();
		let task = self
			.runtime
			.spawn(async move { committed(client.commit(submission).await) });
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
		self.upload(Submission {
			local_only: false,
			key: action_key(invocation, &inputs),
			observation: Some(Observation { invocation, inputs }),
			cpu_time,
			outputs,
		});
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
					Artifact::Stderr => restored.stderr = bytes,
					Artifact::Diagnostics => restored.diagnostics = bytes,
					_ => bail!("unexpected cached artifact {artifact:?}"),
				}
			}
		}
	}
	// Do not leave the daemon lease idle while waiting for another linker.
	hit.finish(true).await?;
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

/// The final key: the invocation plus each observed input's digest.
pub fn action_key(invocation: Digest, inputs: &InputSet) -> Digest {
	let mut hasher = Hasher::new();
	hasher.update(b"vango-action-v1\0");
	hasher.update(invocation.as_bytes());
	for (name, digest) in &inputs.0 {
		field(&mut hasher, name.as_bytes());
		hasher.update(digest.as_bytes());
	}
	hasher.finalize()
}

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
	pub removed: &'a [&'a str],
}

impl Inputs<'_> {
	pub(crate) fn path(&self, path: &Path) -> Result<String> {
		for (name, base) in [("target", self.target), ("workspace", self.workspace)] {
			if let Ok(relative) = path.strip_prefix(base) {
				return Ok(format!("{name}:{}", utf8(relative)?));
			}
		}
		Ok(format!("external:{}", utf8(path)?))
	}

	pub fn env_value<'a>(&self, name: &str, value: &'a str) -> Result<std::borrow::Cow<'a, str>> {
		if matches!(
			name,
			"CARGO_MANIFEST_DIR" | "CARGO_MANIFEST_PATH" | "OUT_DIR" | "CARGO_TARGET_TMPDIR" | "VANGO_LINKER"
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
		hasher.update(b"vango-invocation-v3\0");
		field(&mut hasher, kind.as_bytes());
		field(&mut hasher, self.path(&invocation.program)?.as_bytes());
		field(&mut hasher, self.path(&invocation.cwd)?.as_bytes());
		hasher.update(&(invocation.args.len() as u64).to_le_bytes());
		let mut previous = "";
		for arg in &invocation.args {
			let path = match previous {
				"--out-dir" => Some(("", arg.as_str())),
				"--remap-path-prefix" => arg.strip_suffix("=.").map(|from| ("=.", from)),
				"--extern" => arg.split_once('='),
				"-L" => arg.strip_prefix("dependency=").map(|p| ("dependency", p)),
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
				field(&mut hasher, self.env_value(name, value)?.as_bytes());
			}
		}
		hasher.update(&(ambient.len() as u64).to_le_bytes());
		for (name, value) in ambient {
			field(&mut hasher, name.as_bytes());
			field(&mut hasher, value.as_bytes());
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
				Err(error) if error.kind() != io::ErrorKind::NotFound => return Err(error),
				_ => changed.push(name.clone()),
			}
		}
		Ok(changed)
	}

	/// The file a `file:` input names.
	pub fn file(&self, name: &str) -> Option<PathBuf> {
		let (base, relative) = name.strip_prefix("file:")?.split_once(':')?;
		match base {
			"workspace" => Some(self.workspace.join(relative)),
			"target" => Some(self.target.join(relative)),
			"external" => Some(PathBuf::from(relative)),
			_ => None,
		}
	}

	pub fn matches(&self, inputs: &InputSet) -> io::Result<bool> {
		let mut latest = SystemTime::UNIX_EPOCH;
		inputs.matches(|name| self.rehash(name, &mut latest))
	}

	/// Scripts and macro expansions can embed absolute paths without declaring a dependency.
	/// Search bounded chunks with overlap so even a path crossing a buffer boundary is seen.
	pub fn embedded(&self, stdout: &[u8], files: &[PathBuf]) -> io::Result<bool> {
		use std::io::Read;
		let roots = [
			self.workspace.as_os_str().as_encoded_bytes(),
			self.target.as_os_str().as_encoded_bytes(),
		];
		let contains = |bytes: &[u8]| roots.iter().any(|root| memchr::memmem::find(bytes, root).is_some());
		if contains(stdout) {
			return Ok(true);
		}
		let overlap = roots[0].len().max(roots[1].len());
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
				if contains(&buffer[..end]) {
					return Ok(true);
				}
				kept = end.min(overlap);
				buffer.copy_within(end - kept..end, 0);
			}
		}
		Ok(false)
	}

	fn rehash(&self, name: &str, latest: &mut SystemTime) -> io::Result<Digest> {
		if name == "location" {
			let mut hash = Hasher::new();
			field(&mut hash, self.workspace.as_os_str().as_encoded_bytes());
			field(&mut hash, self.target.as_os_str().as_encoded_bytes());
			return Ok(hash.finalize());
		}
		if let Some(var) = name.strip_prefix("env:") {
			// A path actually read by env! can be embedded in the result. Keep its real value.
			let inherited = || std::env::var(var).ok().filter(|_| !self.removed.contains(&var));
			let value = self.env.get(var).cloned().or_else(inherited);
			return Ok(env_digest(value.as_deref()));
		}
		let invalid = || io::Error::new(io::ErrorKind::InvalidData, format!("unknown input {name}"));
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
		let path = match base {
			"workspace" => self.workspace.join(relative),
			"target" => self.target.join(relative),
			"external" => PathBuf::from(relative),
			_ => return Err(invalid()),
		};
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
				hash.update(&metadata.mode().to_le_bytes());
				hash.update_reader(fs::File::open(&path)?)?;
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
				Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(None),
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

pub fn file_digest(path: &Path) -> io::Result<Digest> {
	let mut hasher = Hasher::new();
	hasher.update_reader(fs::File::open(path)?)?;
	Ok(hasher.finalize())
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
