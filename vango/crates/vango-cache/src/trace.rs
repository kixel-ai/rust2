//! The paths a process tree reads, lists, and writes, so a build tool can key an action on files its
//! declared inputs leave out, such as a proc macro's. Linux traces through seccomp user notification;
//! other platforms trace nothing, and `Trace::probe` says so.

use std::{
	collections::{HashMap, HashSet},
	fs, io,
	path::{Path, PathBuf},
};

#[cfg(all(target_os = "linux", any(target_arch = "x86_64", target_arch = "aarch64")))]
mod seccomp;
#[cfg(all(target_os = "linux", any(target_arch = "x86_64", target_arch = "aarch64")))]
pub use seccomp::Trace;

/// A process tree being traced, which cannot exist on this platform.
#[cfg(not(all(target_os = "linux", any(target_arch = "x86_64", target_arch = "aarch64"))))]
pub enum Trace {}

#[cfg(not(all(target_os = "linux", any(target_arch = "x86_64", target_arch = "aarch64"))))]
impl Trace {
	/// Tracing is unsupported on this platform.
	pub fn probe() -> io::Result<()> {
		Err(io::ErrorKind::Unsupported.into())
	}

	/// Tracing is unsupported on this platform.
	pub fn spawn(_command: std::process::Command) -> io::Result<(crate::Child, Self)> {
		Err(io::ErrorKind::Unsupported.into())
	}

	/// Tracing is unsupported on this platform.
	pub fn compiler(_: std::process::Command, _: Option<crate::Mounts>) -> io::Result<(crate::Child, Self)> {
		Err(io::ErrorKind::Unsupported.into())
	}

	#[cfg(target_os = "linux")]
	pub(crate) fn spawn_in(
		_command: std::process::Command,
		_: Option<crate::Mounts>,
	) -> io::Result<(crate::Child, Self)> {
		Err(io::ErrorKind::Unsupported.into())
	}

	pub fn finish(self) -> io::Result<Reads> {
		match self {}
	}
}

/// What a traced process tree touched, as absolute paths spelled as the processes named them. A
/// supervisor inserts a path for every syscall the tree stops in, so these hash rather than compare
/// paths component by component.
#[derive(Debug, Default)]
pub struct Reads {
	subprocess: bool,
	read: HashMap<PathBuf, Read>,
	pub(crate) listed: HashSet<PathBuf>,
	written: HashMap<PathBuf, Mutation>,
	/// In-place changes and read-write opens prohibit replay without claiming a compiler output.
	in_place: HashSet<PathBuf>,
	/// Directories the tree made, whose contents are its own.
	pub(crate) created: HashSet<PathBuf>,
}

#[derive(Debug, PartialEq)]
enum Mutation {
	#[cfg(all(target_os = "linux", any(target_arch = "x86_64", target_arch = "aarch64")))]
	External,
	#[cfg(all(target_os = "linux", any(target_arch = "x86_64", target_arch = "aarch64")))]
	Temporary,
	Removed,
}

#[derive(Debug)]
struct Read {
	observed: Observed,
	// A failed readlink or no-follow stat must still see a plain entry or an absent path.
	probe: bool,
}

/// What the supervisor saw before letting the path syscall proceed.
#[derive(Debug, PartialEq)]
enum Observed {
	File,
	Directory,
	Absent,
	Unsupported(&'static str),
	MetadataError(io::ErrorKind),
}

impl Observed {
	fn at(path: &Path) -> Self {
		Self::classify(path, false)
	}

	fn classify(path: &Path, probe: bool) -> Self {
		if ["/proc", "/sys", "/dev"].iter().any(|root| path.starts_with(root)) {
			return Self::Unsupported("virtual filesystem read");
		}
		// A single lstat identifies a plain entry and rejects symlinks, including dangling ones.
		let metadata = if probe {
			fs::symlink_metadata(path)
		} else {
			fs::metadata(path)
		};
		match metadata {
			Ok(meta) if meta.is_file() => Self::File,
			Ok(meta) if meta.is_dir() => Self::Directory,
			Err(error) if error.kind() == io::ErrorKind::NotFound => Self::Absent,
			Err(error) if !probe && error.kind() == io::ErrorKind::NotADirectory => Self::Absent,
			Ok(meta) if meta.is_symlink() => Self::Unsupported("unsupported link probe"),
			Ok(_) => Self::Unsupported("special file read"),
			Err(error) => Self::MetadataError(error.kind()),
		}
	}
}

/// A path an action depended on, as it stands now.
#[derive(Clone, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub enum Input {
	/// A regular file, which keys by content.
	File(PathBuf),
	/// A path the action looked at that is a directory, which keys only by being one.
	Directory(PathBuf),
	/// A directory the action listed, which keys by its entry names.
	Listing(PathBuf),
	/// A path the action probed that does not exist.
	Absent(PathBuf),
}

impl Input {
	pub fn path(&self) -> &Path {
		match self {
			Self::File(path) | Self::Directory(path) | Self::Listing(path) | Self::Absent(path) => path,
		}
	}
}

impl Reads {
	/// Whether a coverage test tried to spawn a process or replace its own executable.
	pub fn subprocess(&self) -> bool {
		self.subprocess
	}

	/// Whether a syscall inspected the entry itself, even if other reads followed it.
	pub fn probed(&self, path: &Path) -> bool {
		self.read.get(path).is_some_and(|read| read.probe)
	}

	/// Every path the tree read or listed but neither wrote nor created inside a directory it made,
	/// classified by its state now, after the tree exited. Paths under `/proc`, `/sys`, `/dev`, and
	/// `untracked`, and paths that are neither files nor directories, are left out. A path
	/// with `..` can escape an untracked root, so observe it with its original spelling.
	pub fn inputs(&self, untracked: &[PathBuf]) -> io::Result<Vec<Input>> {
		let own = |path: &Path| {
			self.written.contains_key(path)
				|| path.ancestors().any(|dir| self.created.contains(dir))
				|| ["/proc", "/sys", "/dev"].iter().any(|root| path.starts_with(root))
				|| (!path.components().any(|part| part == std::path::Component::ParentDir)
					&& untracked.iter().any(|dir| path.starts_with(dir)))
		};
		// A lexical prefix does not establish ownership through '..'. Resolving
		// it after exit is unsafe too, since scratch directories may be gone.
		for path in self.read.keys().chain(&self.listed) {
			if path.components().any(|c| c == std::path::Component::ParentDir) && own(path) {
				return Err(io::Error::other(format!("ambiguous excluded input {}", path.display())));
			}
		}
		let mut inputs = Vec::new();
		for path in self.read.keys().filter(|path| !own(path)) {
			match fs::metadata(path) {
				Ok(metadata) if metadata.is_file() => inputs.push(Input::File(path.clone())),
				Ok(metadata) if metadata.is_dir() => inputs.push(Input::Directory(path.clone())),
				Ok(_) => {}
				Err(error) if absent(&error) => inputs.push(Input::Absent(path.clone())),
				Err(error) => return Err(io::Error::new(error.kind(), format!("{}: {error}", path.display()))),
			}
		}
		for path in self.listed.iter().filter(|path| !own(path)) {
			match fs::metadata(path) {
				Ok(metadata) if metadata.is_dir() => inputs.push(Input::Listing(path.clone())),
				Ok(_) => {}
				// A directory listed and then removed by another process.
				Err(error) if absent(&error) => inputs.push(Input::Absent(path.clone())),
				Err(error) => return Err(io::Error::new(error.kind(), format!("{}: {error}", path.display()))),
			}
		}
		inputs.sort();
		Ok(inputs)
	}

	/// Compiler reads for a command whose result is its streams alone.
	/// As with file-producing compilers, runtime hardware probes must not
	/// affect the result. A read-only compiler may not leave side effects.
	pub fn compiler_inputs(&self) -> io::Result<Vec<Input>> {
		if let Some(path) = self
			.written
			.keys()
			.chain(&self.created)
			.chain(&self.in_place)
			.find(|p| *p != Path::new("/dev/null"))
		{
			return Err(io::Error::other(format!("compiler write at {}", path.display())));
		}
		self.inputs(&[])
	}

	/// Reject effects outside restored paths and return scratch paths that must stay absent.
	pub fn check_mutations(&self, private: impl Fn(&Path) -> bool) -> Result<Vec<Input>, String> {
		let mut inputs = Vec::new();
		for path in &self.in_place {
			if !private(path) {
				return Err(format!("possible in-place write at {}", path.display()));
			}
		}
		for (path, mutation) in &self.written {
			if private(path) {
				continue;
			}
			// A compiler scratch file must start and finish absent, including a dangling link.
			if *mutation != Mutation::Removed || !missing_entry(path) {
				return Err(format!("external write ({mutation:?}) at {}", path.display()));
			}
			inputs.push(Input::Absent(path.clone()));
		}
		Ok(inputs)
	}

	/// Inputs for a hit that restores only the given private paths. Refuse external mutations,
	/// observations the key cannot express and paths that changed kind before submission.
	pub fn replayable_inputs(&self, private: impl Fn(&Path) -> bool) -> Result<Vec<Input>, String> {
		self.checked_inputs(private, |_| false)
	}

	/// Allow callers to account for additional read-only probes separately.
	/// This predicate never exempts writes from mutation checks.
	pub fn checked_inputs(
		&self,
		private: impl Fn(&Path) -> bool,
		mut local: impl FnMut(&Path) -> bool,
	) -> Result<Vec<Input>, String> {
		let mut inputs = self.check_mutations(&private)?;
		for (path, Read { observed, probe }) in &self.read {
			if private(path) || process_local(path) || local(path) {
				continue;
			}
			let input = match observed {
				Observed::File => Input::File(path.clone()),
				Observed::Directory => Input::Directory(path.clone()),
				Observed::Absent => Input::Absent(path.clone()),
				Observed::Unsupported(reason) => return Err(format!("{reason} at {}", path.display())),
				Observed::MetadataError(kind) => return Err(format!("reading metadata at {}: {kind}", path.display())),
			};
			let current = Observed::classify(path, *probe);
			if *observed != current {
				return Err(format!("{} changed from {observed:?} to {current:?}", path.display()));
			}
			inputs.push(input);
		}
		for path in &self.listed {
			if !private(path) {
				if Observed::at(path) != Observed::Directory {
					return Err(format!("listed directory no longer accessible at {}", path.display()));
				}
				inputs.push(Input::Listing(path.clone()));
			}
		}
		Ok(inputs)
	}
}

// Rust startup reads /proc/self/maps before main. Never exempt a path that can escape via '..'.
fn process_local(path: &Path) -> bool {
	path.strip_prefix("/proc/self").is_ok_and(|rest| {
		!rest.as_os_str().is_empty()
			&& rest
				.components()
				.all(|part| matches!(part, std::path::Component::Normal(_)))
	})
}

fn missing_entry(path: &Path) -> bool {
	fs::symlink_metadata(path).is_err_and(|error| error.kind() == io::ErrorKind::NotFound)
}

/// Whether a lookup failed because the path does not exist, including through a component that is a file.
pub(crate) fn absent(error: &io::Error) -> bool {
	matches!(error.kind(), io::ErrorKind::NotFound | io::ErrorKind::NotADirectory)
}

#[cfg(all(test, target_os = "linux", any(target_arch = "x86_64", target_arch = "aarch64")))]
mod test;
