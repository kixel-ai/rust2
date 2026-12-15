//! What a build script's run and each C compile it starts share: the roots they rewrite, how they name
//! and rehash inputs, and their trip through the cache.

use std::{
	collections::BTreeMap,
	ffi::OsString,
	fs, io,
	path::{Path, PathBuf},
	sync::Arc,
};

use serde::{Deserialize, Serialize};
use vango_cache::telemetry::Lookup;
use vango_cache::{CacheHit, Claim, Digest, Error, Hasher, Input, InputSet, Producer, Submission};

use crate::{cache::Cache, compile, roots::Roots, state::State};

/// The environment an action sees, by name.
pub type Env = BTreeMap<OsString, OsString>;

/// The Visual Studio developer shell architecture for a Rust target.
pub fn msvc_arch(triple: &str) -> Option<&'static str> {
	Some(match triple.split('-').next()? {
		"x86_64" => "x64",
		"i586" | "i686" => "x86",
		"aarch64" => "arm64",
		_ => return None,
	})
}

/// Discover these before tracing so the trampoline's own probes never become script inputs.
#[derive(Serialize, Deserialize)]
pub struct ScriptRoots {
	target: Option<PathBuf>,
	cwd: PathBuf,
	workspace: Option<PathBuf>,
	worktree: Option<PathBuf>,
	gitdir: Option<PathBuf>,
	cargo: Option<PathBuf>,
}

impl ScriptRoots {
	fn discover(env: &Env, cwd: &Path) -> Result<Self, String> {
		let out_dir = cwd.join(env.get(&OsString::from("OUT_DIR")).ok_or("OUT_DIR is not set")?);
		let target = env.get(&OsString::from("TARGET")).and_then(|target| target.to_str());
		let target_dir = compile::target_dir(&out_dir, target).map(Path::to_path_buf);
		let cargo_home = env
			.get(&OsString::from("CARGO_HOME"))
			.map(PathBuf::from)
			.or_else(|| std::env::home_dir().map(|home| home.join(".cargo")));
		// A script may read its workspace or repository through a path outside its package, which names this
		// worktree as much as the package does. A crate under Cargo's home has neither.
		let cold = cargo_home.as_ref().is_some_and(|home| cwd.starts_with(home));
		let above = |marker: &str| {
			(!cold)
				.then(|| cwd.ancestors().find(|dir| dir.join(marker).exists()))
				.flatten()
				.map(Path::to_path_buf)
		};
		let workspace = above("Cargo.lock");
		let worktree = above(".git");
		let gitdir = worktree.as_deref().and_then(gitdir);
		Ok(Self {
			target: target_dir,
			cwd: cwd.to_owned(),
			workspace,
			worktree,
			gitdir,
			cargo: cargo_home,
		})
	}

	fn owned(&self) -> impl Iterator<Item = (&'static str, &Path)> {
		[
			("target", self.target.as_deref()),
			("cwd", Some(self.cwd.as_path())),
			("workspace", self.workspace.as_deref()),
			("worktree", self.worktree.as_deref()),
			("gitdir", self.gitdir.as_deref()),
		]
		.into_iter()
		.filter_map(|(name, path)| Some((name, path?)))
	}
}

/// One action's view of the machine: its roots, its environment, and the digests of its inputs.
pub struct Action {
	pub state: Arc<State>,
	pub roots: Arc<Roots>,
	pub cwd: PathBuf,
	pub env: Env,
	pub script: Arc<ScriptRoots>,
}

impl Action {
	pub fn new(env: Env) -> Result<Self, String> {
		let cwd = std::env::current_dir().map_err(|error| format!("reading the working directory: {error}"))?;
		// A compiler may run in a subdirectory. Resolve relative paths there but report inputs
		// under the script's root names. Standalone compilers have no enclosing trace.
		let script = match env.get(std::ffi::OsStr::new(crate::cc::ROOTS)) {
			Some(json) => serde_json::from_str(json.to_str().ok_or("script roots are not UTF-8")?)
				.map_err(|error| format!("reading script roots: {error}"))?,
			None => ScriptRoots::discover(&env, &cwd)?,
		};
		let state = State::open().map_err(|error| format!("opening the shim's directory: {error}"))?;
		let roots = Roots::new(
			script
				.owned()
				.map(|(name, path)| (name, Some(path)))
				.chain([("cargo", script.cargo.as_deref())]),
		);
		Ok(Self {
			state: Arc::new(state),
			roots: Arc::new(roots),
			cwd,
			env,
			script: Arc::new(script),
		})
	}

	pub fn var(&self, name: &str) -> Option<&OsString> {
		self.env.get(&OsString::from(name))
	}

	/// Whether the package lives under Cargo's home, which every worktree builds identically.
	pub fn cold(&self) -> bool {
		self.script
			.cargo
			.as_ref()
			.is_some_and(|home| self.cwd.starts_with(home))
	}

	/// The current digest of an input name, `NotFound` when it no longer exists or names a root this
	/// action lacks.
	pub fn digest(&self, name: &str) -> io::Result<Digest> {
		let (kind, value) = name.split_once(':').ok_or(io::ErrorKind::InvalidData)?;
		match kind {
			"env" => Ok(self.env_digest(value)),
			"root" => {
				let (_, path) = self
					.script
					.owned()
					.find(|(root, _)| *root == value)
					.ok_or(io::ErrorKind::NotFound)?;
				Ok(Hasher::new().update(path.as_os_str().as_encoded_bytes()).finalize())
			}
			"tree" => tree(&self.state, &self.path(value)?),
			"file" => self.state.digest(&self.path(value)?),
			"trace" => {
				let (kind, path) = value.split_once(':').ok_or(io::ErrorKind::InvalidData)?;
				let path = self.path(path)?;
				// A failed readlink must still fail on lookup, even if a replacement link
				// points at the same bytes or dangles where there used to be no entry.
				let entry = match fs::symlink_metadata(&path) {
					Ok(meta) if meta.is_symlink() => b"link".as_slice(),
					Ok(_) => b"plain",
					Err(error) if error.kind() == io::ErrorKind::NotFound => b"missing",
					Err(error) if error.kind() == io::ErrorKind::NotADirectory => b"notdir",
					Err(error) => return Err(error),
				};
				let digest = compile::traced_digest(&self.state, kind, &path)?;
				Ok(Hasher::new().update(entry).update(digest.as_bytes()).finalize())
			}
			_ => Err(io::ErrorKind::InvalidData.into()),
		}
	}

	fn path(&self, name: &str) -> io::Result<PathBuf> {
		if !self.roots.resolves(name.as_bytes()) {
			return Err(io::ErrorKind::NotFound.into());
		}
		Ok(PathBuf::from(
			String::from_utf8(self.roots.expand(name.as_bytes())).expect("tokens expand to UTF-8"),
		))
	}

	/// An input path's name: `tree:` for a directory, whose every file is an input, else `file:`.
	pub fn file_name(&self, path: &Path) -> Option<String> {
		let path = self.cwd.join(path);
		let kind = if path.is_dir() { "tree" } else { "file" };
		Some(format!("{kind}:{}", self.roots.normalize_str(path.to_str()?).ok()?))
	}

	/// A traced input's name, by the kind `compile::traced_kind` gives it.
	pub fn traced_name(&self, input: &Input) -> Option<String> {
		let (kind, path) = compile::traced_kind(input);
		Some(format!(
			"trace:{kind}:{}",
			self.roots.normalize_str(path.to_str()?).ok()?
		))
	}

	pub fn env_digest(&self, name: &str) -> Digest {
		compile::env_digest(self.var(name).map(OsString::as_os_str))
	}

	/// The worktree-owned roots, longest first.
	pub fn owned(&self) -> Vec<(&'static str, &Path)> {
		let mut owned: Vec<_> = self.script.owned().collect();
		owned.sort_by_key(|(_, path)| std::cmp::Reverse(path.as_os_str().len()));
		owned
	}

	/// The worktree-owned roots whose raw path the bytes hold.
	pub fn named(&self, bytes: &[u8]) -> Vec<&'static str> {
		self.script
			.owned()
			.filter(|(_, path)| {
				let raw = path.as_os_str().as_encoded_bytes();
				!raw.is_empty() && bytes.windows(raw.len()).any(|window| window == raw)
			})
			.map(|(name, _)| name)
			.collect()
	}

	/// Add a `root:` input for each named root, so the result only serves an action with the same root.
	pub fn tie<'a>(
		&self,
		roots: impl IntoIterator<Item = &'a str>,
		inputs: &mut BTreeMap<String, Digest>,
	) -> io::Result<()> {
		for root in roots {
			let name = format!("root:{root}");
			let digest = self.digest(&name)?;
			inputs.insert(name, digest);
		}
		Ok(())
	}

	/// Tie the result to each worktree-owned root an output names raw, as text a script generates may.
	pub fn embedded(&self, bytes: &[u8], inputs: &mut BTreeMap<String, Digest>) -> io::Result<()> {
		self.tie(self.named(bytes), inputs)
	}
}

/// A linked worktree's own git directory, which its `.git` file names and no other worktree shares.
fn gitdir(worktree: &Path) -> Option<PathBuf> {
	let link = fs::read_to_string(worktree.join(".git")).ok()?;
	Some(worktree.join(link.strip_prefix("gitdir:")?.trim()))
}

/// The key of an invocation's result given the inputs it read.
pub fn key(invocation: Digest, inputs: &InputSet) -> Digest {
	let mut hasher = Hasher::new();
	hasher.update(invocation.as_bytes());
	for (name, digest) in &inputs.0 {
		hasher
			.update(&(name.len() as u64).to_le_bytes())
			.update(name.as_bytes())
			.update(digest.as_bytes());
	}
	hasher.finalize()
}

/// Where a lookup left an action.
pub enum Found {
	Hit(CacheHit),
	/// Run it, publishing to the processes waiting on this one when it holds the claim.
	Miss(Option<Producer>),
}

/// Look an invocation up, and for a cold one, wait on another process already running it.
pub async fn find(action: &Arc<Action>, cache: &Cache, invocation: Digest, cold: bool) -> Found {
	let found = cache
		.find(invocation, async |set| {
			// An input another worktree read that this one cannot rules out only that observation.
			Ok(set
				.matches(|name| action.digest(name))
				.unwrap_or(false)
				.then(|| key(invocation, set)))
		})
		.await;
	match found {
		Ok(Lookup::Hit(hit)) => return Found::Hit(hit),
		Ok(Lookup::Miss(reason)) => crate::telemetry::miss(reason),
		Err(error) => compile::lookup_error(&error),
	}
	if !cold {
		return Found::Miss(None);
	}
	match cache.claim(invocation).await {
		Ok(Some(Claim::Produce(producer))) => Found::Miss(Some(producer)),
		Ok(Some(Claim::Wait(waiter))) => {
			let action = action.clone();
			match waiter.wait(move |name| action.digest(name)).await {
				Ok(Some(hit)) => Found::Hit(hit),
				Ok(None) => Found::Miss(None),
				Err(error) => {
					compile::warn(&error);
					Found::Miss(None)
				}
			}
		}
		Ok(None) => Found::Miss(None),
		Err(error) => {
			compile::warn(&error);
			Found::Miss(None)
		}
	}
}

/// Store a result, warning when the daemon refuses it. The action already succeeded either way.
pub async fn store(cache: &Cache, producer: Option<Producer>, submission: Submission, what: &str) {
	let stored = match producer {
		Some(producer) => producer.publish(submission).await.map(drop),
		None => match cache.begin(submission).await {
			Ok(Some(commit)) => commit.finish().await.map(drop),
			Ok(None) => Ok(()),
			Err(error) => Err(error),
		},
	};
	match stored {
		Ok(()) | Err(Error::Busy) => {}
		Err(error) => eprintln!("vango-shim: not caching {what}: {error}"),
	}
}

/// Every regular file under a directory, by its path relative to it, or why the tree cannot be stored
/// whole: a symlink, special file, or empty directory, none of which the cache restores.
pub fn files(dir: &Path) -> Result<Vec<String>, String> {
	let mut files = Vec::new();
	walk(dir, "", &mut files)?;
	files.sort();
	Ok(files)
}

fn walk(dir: &Path, prefix: &str, files: &mut Vec<String>) -> Result<(), String> {
	let mut empty = true;
	for entry in fs::read_dir(dir).map_err(|error| format!("listing {}: {error}", dir.display()))? {
		empty = false;
		let entry = entry.map_err(|error| format!("listing {}: {error}", dir.display()))?;
		let name = entry
			.file_name()
			.into_string()
			.map_err(|name| format!("{} is not UTF-8", Path::new(&name).display()))?;
		let relative = format!("{prefix}{name}");
		let kind = entry.file_type().map_err(|error| error.to_string())?;
		if kind.is_dir() {
			walk(&entry.path(), &format!("{relative}/"), files)?;
		} else if kind.is_file() {
			files.push(relative);
		} else {
			return Err(format!("{} is not a regular file", entry.path().display()));
		}
	}
	if empty && !prefix.is_empty() {
		return Err(format!("{} is an empty directory", dir.display()));
	}
	Ok(())
}

/// A directory's digest: every file's relative name and content digest, as Cargo checks a
/// `rerun-if-changed` directory by every file in it, following links into other directories as Cargo
/// does. A link back into its own tree fails it.
fn tree(state: &State, dir: &Path) -> io::Result<Digest> {
	if !dir.is_dir() {
		return Err(io::ErrorKind::NotFound.into());
	}
	let mut names = Vec::new();
	listed(dir, "", &mut vec![fs::canonicalize(dir)?], &mut names)?;
	names.sort();
	let mut hasher = Hasher::new();
	for (name, path) in names {
		hasher
			.update(&(name.len() as u64).to_le_bytes())
			.update(name.as_bytes());
		match state.digest(&path) {
			Ok(digest) => hasher.update(digest.as_bytes()),
			// A symlink to nowhere or a special file counts by its name alone.
			Err(_) => hasher.update(b"other"),
		};
	}
	Ok(hasher.finalize())
}

/// Every file under a directory, by its name in the tree, with the directories it is in.
fn listed(dir: &Path, name: &str, within: &mut Vec<PathBuf>, names: &mut Vec<(String, PathBuf)>) -> io::Result<()> {
	for entry in fs::read_dir(dir)? {
		let entry = entry?;
		let path = entry.path();
		let child = format!("{name}/{}", entry.file_name().to_string_lossy());
		if !path.is_dir() {
			names.push((child, path));
			continue;
		}
		let real = fs::canonicalize(&path)?;
		if within.contains(&real) {
			return Err(io::Error::other(format!("{} links back into its tree", path.display())));
		}
		within.push(real);
		listed(&path, &child, within, names)?;
		within.pop();
	}
	Ok(())
}

#[cfg(test)]
mod test;
