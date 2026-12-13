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
	Artifact, CacheHit, Client, Digest, Endpoint, Error, Hasher, InputSet, Namespace, Observation, Output, Submission,
};

use crate::rustc::{Invocation, utf8};

/// The daemon connection, or none when the user opted out.
pub struct Cache {
	client: Option<Client>,
	runtime: Runtime,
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
				client: None,
				runtime,
				connections: tokio::sync::Semaphore::new(CONNECTIONS),
			});
		}
		let endpoint = match socket {
			Some(socket) => Endpoint::at(socket)?,
			None => Endpoint::local()?,
		};
		let client = Client::new(endpoint.clone(), Namespace::Local);
		runtime
			.block_on(client.input_sets(digest_of(b"vango-probe")))
			.with_context(|| {
				format!(
					"no Vango cache daemon answers at {}; start one with `vangod serve` or pass --no-cache",
					endpoint.path().display()
				)
			})?;
		Ok(Self {
			client: Some(client),
			runtime,
			connections: tokio::sync::Semaphore::new(CONNECTIONS),
		})
	}

	pub fn enabled(&self) -> bool {
		self.client.is_some()
	}

	/// Find a result whose recorded inputs still match this worktree, and restore it.
	pub fn fetch(&self, invocation: Digest, inputs: &Inputs, root: &Path) -> Result<Lookup<Restored>> {
		let Some(client) = &self.client else {
			return Ok(Lookup::Miss(Miss::Disabled));
		};
		let _connection = self.runtime.block_on(self.connections.acquire())?;
		let sets = match self.runtime.block_on(client.input_sets(invocation)) {
			Ok(sets) => sets,
			Err(Error::Busy) => return Ok(Lookup::Miss(Miss::Busy)),
			Err(error) => return Err(error.into()),
		};
		let mut reason = if sets.is_empty() {
			Miss::NoObservation
		} else {
			Miss::InputMismatch
		};
		for set in sets {
			if !inputs.matches(&set)? {
				continue;
			}
			let key = action_key(invocation, &set);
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
			match self.runtime.block_on(restore(hit, set, root)) {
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
		Ok(Lookup::Miss(reason))
	}

	/// Publish a finished action under the inputs it read.
	pub fn commit(&self, invocation: Digest, inputs: InputSet, cpu_time: Duration, outputs: Vec<Output>) -> Result<()> {
		let Some(client) = &self.client else {
			return Ok(());
		};
		let submission = Submission {
			local_only: false,
			key: action_key(invocation, &inputs),
			observation: Some(Observation { invocation, inputs }),
			cpu_time,
			outputs,
		};
		match self.runtime.block_on(client.commit(submission)) {
			Ok(_) | Err(Error::Busy) => Ok(()),
			Err(error @ (Error::Refused(_) | Error::Invalid(_))) => {
				eprintln!("warning: cannot cache this result: {error}");
				Ok(())
			}
			Err(error) => Err(error.into()),
		}
	}
}

async fn restore(mut hit: CacheHit, inputs: InputSet, root: &Path) -> Result<Restored> {
	let mut restored = Restored {
		source: hit.source,
		files: Vec::new(),
		stdout: Vec::new(),
		stderr: Vec::new(),
		diagnostics: Vec::new(),
		inputs,
	};
	let outputs = hit.result().outputs.clone();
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
				if let Some(parent) = path.parent() {
					fs::create_dir_all(parent)?;
				}
				hit.restore(index, path.clone()).await?;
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
	hit.finish(true).await?;
	Ok(restored)
}

/// The final key: the invocation plus each observed input's digest.
fn action_key(invocation: Digest, inputs: &InputSet) -> Digest {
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
	fn path(&self, path: &Path) -> Result<String> {
		for (name, base) in [("target", self.target), ("workspace", self.workspace)] {
			if let Ok(relative) = path.strip_prefix(base) {
				return Ok(format!("{name}:{}", utf8(relative)?));
			}
		}
		Ok(format!("external:{}", utf8(path)?))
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
		hasher.update(&(self.env.len() as u64).to_le_bytes());
		for (name, value) in self.env {
			field(&mut hasher, name.as_bytes());
			if matches!(
				name.as_str(),
				"CARGO_MANIFEST_DIR" | "CARGO_MANIFEST_PATH" | "OUT_DIR" | "CARGO_TARGET_TMPDIR" | "VANGO_LINKER"
			) || name.starts_with("CARGO_BIN_EXE_")
			{
				field(&mut hasher, self.path(Path::new(value))?.as_bytes());
			} else {
				field(&mut hasher, value.as_bytes());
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
		let (kind, path) = name.split_once(':').ok_or_else(invalid)?;
		let (base, relative) = path.split_once(':').ok_or_else(invalid)?;
		let path = match base {
			"workspace" => self.workspace.join(relative),
			"target" => self.target.join(relative),
			"external" => PathBuf::from(relative),
			_ => return Err(invalid()),
		};
		match kind {
			"file" => {
				let digest = file_digest(&path)?;
				*latest = (*latest)
					.max(fs::metadata(&path)?.modified()?)
					.max(fs::symlink_metadata(&path)?.modified()?);
				Ok(digest)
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
	pub fn dep_info(&self, text: &str, cwd: &Path) -> Result<BTreeSet<String>> {
		let mut inputs = BTreeSet::new();
		for line in text.lines() {
			if let Some(rest) = line.strip_prefix("# env-dep:") {
				let name = rest.split_once('=').map_or(rest, |(name, _)| name);
				let name = format!("env:{name}");
				inputs.insert(name);
				continue;
			}
			if line.starts_with('#') || line.trim().is_empty() {
				continue;
			}
			let Some((_, prerequisites)) = split_rule(line) else {
				bail!("malformed dep-info line `{line}`");
			};
			for path in split_paths(prerequisites) {
				let path = cwd.join(path);
				inputs.insert(format!("file:{}", self.path(&path)?));
			}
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

/// Split `target: prerequisites` at the first unescaped `: `.
fn split_rule(line: &str) -> Option<(&str, &str)> {
	let bytes = line.as_bytes();
	let mut index = 0;
	while index < bytes.len() {
		match bytes[index] {
			b'\\' if bytes.get(index + 1) == Some(&b' ') => index += 2,
			b':' if bytes.get(index + 1).is_none_or(|b| *b == b' ') => {
				return Some((&line[..index], line.get(index + 1..).unwrap_or("")));
			}
			_ => index += 1,
		}
	}
	None
}

/// Split Make prerequisites on unescaped spaces.
fn split_paths(text: &str) -> Vec<String> {
	let mut paths = Vec::new();
	let mut current = String::new();
	let mut chars = text.chars().peekable();
	while let Some(c) = chars.next() {
		match c {
			// rustc escapes only spaces, so Windows separators stay literal.
			'\\' if chars.peek() == Some(&' ') => {
				current.push(' ');
				chars.next();
			}
			' ' => {
				if !current.is_empty() {
					paths.push(std::mem::take(&mut current));
				}
			}
			c => current.push(c),
		}
	}
	if !current.is_empty() {
		paths.push(current);
	}
	paths
}

#[cfg(test)]
mod test;
