//! The paths a process tree reads, lists, and writes, so a build tool can key an action on files its
//! declared inputs leave out, such as a proc macro's. Linux traces through seccomp user notification;
//! other platforms trace nothing, and `Trace::probe` says so.

use std::{
	collections::BTreeSet,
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
	pub fn spawn(_command: std::process::Command) -> io::Result<(std::process::Child, Self)> {
		Err(io::ErrorKind::Unsupported.into())
	}

	#[cfg(target_os = "linux")]
	pub(crate) fn spawn_in(
		_command: std::process::Command,
		_: Option<crate::Mounts>,
	) -> io::Result<(std::process::Child, Self)> {
		Err(io::ErrorKind::Unsupported.into())
	}

	pub fn finish(self) -> io::Result<Reads> {
		match self {}
	}
}

/// What a traced process tree touched, as absolute paths spelled as the processes named them.
#[derive(Debug, Default)]
pub struct Reads {
	pub(crate) read: BTreeSet<PathBuf>,
	pub(crate) listed: BTreeSet<PathBuf>,
	pub(crate) written: BTreeSet<PathBuf>,
	/// Directories the tree made, whose contents are its own.
	pub(crate) created: BTreeSet<PathBuf>,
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
	/// Every path the tree read or listed but neither wrote nor created inside a directory it made,
	/// classified by its state now, after the tree exited. Paths under `/proc`, `/sys`, and `/dev`, and
	/// paths that are neither files nor directories, are left out.
	pub fn inputs(&self) -> io::Result<Vec<Input>> {
		let own = |path: &Path| {
			self.written.contains(path)
				|| path.ancestors().any(|dir| self.created.contains(dir))
				|| ["/proc", "/sys", "/dev"].iter().any(|root| path.starts_with(root))
		};
		let mut inputs = Vec::new();
		for path in self.read.iter().filter(|path| !own(path)) {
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
		Ok(inputs)
	}

	/// Every path the tree wrote or made that still exists, outside `/proc`, `/sys`, and `/dev`.
	pub fn outputs(&self) -> impl Iterator<Item = &Path> {
		self.written
			.iter()
			.chain(&self.created)
			.map(PathBuf::as_path)
			.filter(|path| !["/proc", "/sys", "/dev"].iter().any(|root| path.starts_with(root)))
			.filter(|path| fs::symlink_metadata(path).is_ok())
	}
}

/// Whether a lookup failed because the path does not exist, including through a component that is a file.
pub(crate) fn absent(error: &io::Error) -> bool {
	matches!(error.kind(), io::ErrorKind::NotFound | io::ErrorKind::NotADirectory)
}

#[cfg(all(test, target_os = "linux", any(target_arch = "x86_64", target_arch = "aarch64")))]
mod test;
