//! Actions keyed in `vango-cache`: a pre-discovery invocation digest, then the inputs the action read.

use std::{
	collections::BTreeMap,
	fs, io,
	path::{Path, PathBuf},
	sync::Arc,
	time::Duration,
};

use anyhow::{Context, Result, bail};
use tokio::runtime::Runtime;
use vango_cache::{
	Artifact, CacheHit, Client, Digest, Endpoint, Error, Hasher, InputSet, Namespace, Observation, Output, Submission,
};

use crate::rustc::Invocation;

/// The daemon connection, or none when the user opted out.
pub struct Cache {
	client: Option<Client>,
	runtime: Runtime,
}

/// A restored hit's outputs, by artifact.
pub struct Restored {
	pub files: Vec<(String, PathBuf)>,
	pub stdout: Vec<u8>,
	pub stderr: Vec<u8>,
	pub diagnostics: Vec<u8>,
	/// The recorded inputs that matched this worktree.
	pub inputs: InputSet,
}

/// Where a cached file output goes back to.
pub type Destination<'a> = &'a dyn Fn(&str) -> Result<PathBuf>;

impl Cache {
	/// Connect to the daemon, failing unless it answers or the user passed `--no-cache`.
	pub fn connect(disabled: bool, socket: Option<&Path>) -> Result<Self> {
		let runtime = tokio::runtime::Builder::new_multi_thread().enable_all().build()?;
		if disabled {
			return Ok(Self { client: None, runtime });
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
		})
	}

	pub fn enabled(&self) -> bool {
		self.client.is_some()
	}

	/// Find a result whose recorded inputs still match this worktree, and restore it.
	pub fn fetch(
		&self,
		invocation: Digest,
		env: &Arc<BTreeMap<String, String>>,
		to: Destination,
	) -> Result<Option<Restored>> {
		let Some(client) = &self.client else {
			return Ok(None);
		};
		let sets = match self.runtime.block_on(client.input_sets(invocation)) {
			Ok(sets) => sets,
			Err(Error::Busy) => return Ok(None),
			Err(error) => return Err(error.into()),
		};
		for set in sets {
			let env = env.clone();
			if !set.matches(|name| rehash(name, &env))? {
				continue;
			}
			let key = action_key(invocation, &set);
			let hit = match self.runtime.block_on(client.lookup(key)) {
				Ok(Some(hit)) => hit,
				Ok(None) | Err(Error::Busy) => continue,
				Err(error) => return Err(error.into()),
			};
			match self.runtime.block_on(restore(hit, set, to)) {
				Ok(restored) => return Ok(Some(restored)),
				// The daemon invalidated the damaged result, so building locally repairs it.
				Err(error) if matches!(error.downcast_ref(), Some(Error::Corrupt(_))) => {
					eprintln!("warning: discarding a damaged cache result: {error:#}");
				}
				Err(error) => return Err(error),
			}
		}
		Ok(None)
	}

	/// Publish a finished action under the inputs it read.
	pub fn commit(&self, invocation: Digest, inputs: InputSet, cpu_time: Duration, outputs: Vec<Output>) -> Result<()> {
		let Some(client) = &self.client else {
			return Ok(());
		};
		let submission = Submission {
			key: action_key(invocation, &inputs),
			observation: Some(Observation { invocation, inputs }),
			cpu_time,
			outputs,
		};
		match self.runtime.block_on(client.commit(submission)) {
			Ok(_) | Err(Error::Busy) => Ok(()),
			Err(error) => Err(error.into()),
		}
	}
}

async fn restore(mut hit: CacheHit, inputs: InputSet, to: Destination<'_>) -> Result<Restored> {
	let mut restored = Restored {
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
				let path = to(name)?;
				if let Some(parent) = path.parent() {
					fs::create_dir_all(parent)?;
				}
				hit.restore(index, path.clone()).await?;
				restored.files.push((name.clone(), path));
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

/// The digest of everything an invocation decides before it reads any file.
pub fn invocation(kind: &str, invocation: &Invocation, ambient: &[(String, String)], extra: &[Digest]) -> Digest {
	let mut hasher = Hasher::new();
	hasher.update(b"vango-invocation-v1\0");
	field(&mut hasher, kind.as_bytes());
	field(&mut hasher, invocation.program.as_os_str().as_encoded_bytes());
	field(&mut hasher, invocation.cwd.as_os_str().as_encoded_bytes());
	hasher.update(&(invocation.args.len() as u64).to_le_bytes());
	for arg in &invocation.args {
		field(&mut hasher, arg.as_bytes());
	}
	hasher.update(&(invocation.env.len() as u64).to_le_bytes());
	for (name, value) in &invocation.env {
		field(&mut hasher, name.as_bytes());
		field(&mut hasher, value.as_bytes());
	}
	hasher.update(&(ambient.len() as u64).to_le_bytes());
	for (name, value) in ambient {
		field(&mut hasher, name.as_bytes());
		field(&mut hasher, value.as_bytes());
	}
	for digest in extra {
		hasher.update(digest.as_bytes());
	}
	hasher.finalize()
}

/// Recompute an observed input's digest in this worktree. Names are `file:`, `tree:`, `package:`, or `env:`.
pub fn rehash(name: &str, env: &BTreeMap<String, String>) -> io::Result<Digest> {
	if let Some(path) = name.strip_prefix("file:") {
		file_digest(Path::new(path))
	} else if let Some(path) = name.strip_prefix("tree:") {
		tree_digest(Path::new(path))
	} else if let Some(path) = name.strip_prefix("package:") {
		package_digest(Path::new(path))
	} else if let Some(var) = name.strip_prefix("env:") {
		let value = env.get(var).cloned().or_else(|| std::env::var(var).ok());
		Ok(env_digest(value.as_deref()))
	} else {
		Err(io::Error::new(
			io::ErrorKind::InvalidData,
			format!("unknown input {name}"),
		))
	}
}

pub fn env_digest(value: Option<&str>) -> Digest {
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

/// A digest of a directory's names, kinds, and file contents, or of a file.
pub fn tree_digest(path: &Path) -> io::Result<Digest> {
	let mut hasher = Hasher::new();
	tree(&mut hasher, path, &[])?;
	Ok(hasher.finalize())
}

/// A package directory's digest, skipping `target` and VCS directories at its root as Cargo does.
pub fn package_digest(path: &Path) -> io::Result<Digest> {
	let mut hasher = Hasher::new();
	tree(&mut hasher, path, &["target", ".git"])?;
	Ok(hasher.finalize())
}

fn tree(hasher: &mut Hasher, path: &Path, skip: &[&str]) -> io::Result<()> {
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
			tree(hasher, &entry.path(), &[])?;
		}
		hasher.update(b"e");
	} else {
		hasher.update(b"f");
		hasher.update(file_digest(path)?.as_bytes());
	}
	Ok(())
}

/// Parse a rustc dep-info file into `file:` and `env:` inputs, resolving paths against `cwd`.
pub fn dep_info(text: &str, cwd: &Path, env: &BTreeMap<String, String>) -> Result<InputSet> {
	let mut inputs = BTreeMap::new();
	for line in text.lines() {
		if let Some(rest) = line.strip_prefix("# env-dep:") {
			let name = rest.split_once('=').map_or(rest, |(name, _)| name);
			let name = format!("env:{name}");
			let digest = rehash(&name, env)?;
			inputs.insert(name, digest);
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
			let name = format!("file:{}", path.to_str().context("dep-info path is not UTF-8")?);
			if inputs.contains_key(&name) {
				continue;
			}
			let digest = file_digest(&path).with_context(|| format!("hashing {}", path.display()))?;
			inputs.insert(name, digest);
		}
	}
	Ok(InputSet(inputs))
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
