//! The shim's per-user directory: memoized file digests and the linker trampolines.

use std::{
	fs, io,
	path::{Path, PathBuf},
	time::{Duration, SystemTime},
};

use vango_cache::{Digest, Hasher};

/// A file changed this recently could change again within the filesystem's timestamp granularity, a
/// kernel clock tick of at most 10 ms, so its digest is not memoized. Cargo's dependents read a crate's
/// outputs moments after rustc writes them, so a longer window rehashes every fresh rlib per dependent.
const RACY: Duration = Duration::from_millis(100);

pub struct State {
	dir: PathBuf,
}

impl State {
	pub fn open() -> io::Result<Self> {
		#[cfg(target_os = "windows")]
		let base = std::env::var_os("LOCALAPPDATA").map(PathBuf::from);
		#[cfg(target_os = "macos")]
		let base = std::env::var_os("HOME").map(|home| PathBuf::from(home).join("Library/Caches"));
		#[cfg(not(any(target_os = "windows", target_os = "macos")))]
		let base = std::env::var_os("XDG_CACHE_HOME")
			.map(PathBuf::from)
			.or_else(|| std::env::var_os("HOME").map(|home| PathBuf::from(home).join(".cache")));
		let dir = base
			.ok_or_else(|| io::Error::other("no per-user cache directory"))?
			.join("vango-shim");
		fs::create_dir_all(dir.join("digests"))?;
		Ok(Self { dir })
	}

	/// The content digest of a regular file, memoized by its identity and change times.
	pub fn digest(&self, path: &Path) -> io::Result<Digest> {
		let metadata = fs::metadata(path)?;
		if !metadata.is_file() {
			return Err(io::Error::new(
				io::ErrorKind::InvalidInput,
				format!("{} is not a file", path.display()),
			));
		}
		let memo = self.memo(path, &metadata);
		if let Some(memo) = &memo
			&& let Ok(bytes) = fs::read(memo)
			&& let Ok(bytes) = <[u8; 32]>::try_from(bytes)
		{
			return Ok(Digest::from_bytes(bytes));
		}
		let mut hasher = Hasher::new();
		hasher.update_reader(fs::File::open(path)?)?;
		let digest = hasher.finalize();
		if let Some(memo) = memo {
			let parent = memo.parent().expect("memo has a shard directory");
			fs::create_dir_all(parent)?;
			let mut staged = tempfile::NamedTempFile::new_in(parent)?;
			io::Write::write_all(&mut staged, digest.as_bytes())?;
			staged.persist(memo).map_err(|error| error.error)?;
		}
		Ok(digest)
	}

	fn memo(&self, path: &Path, metadata: &fs::Metadata) -> Option<PathBuf> {
		let changed = changed(metadata)?;
		if SystemTime::now().duration_since(changed).is_ok_and(|age| age < RACY) {
			return None;
		}
		let mut hasher = Hasher::new();
		hasher.update(path.as_os_str().as_encoded_bytes());
		identity(&mut hasher, metadata);
		let name = hasher.finalize().to_hex();
		Some(self.dir.join("digests").join(&name[..2]).join(&name[2..]))
	}

	/// A directory of trampolines named as rustc's chosen linker, so rustc infers the same linker flavor
	/// from the name while running this executable.
	pub fn trampoline(&self, linker: &str) -> io::Result<PathBuf> {
		let name = Path::new(linker)
			.file_name()
			.ok_or_else(|| io::Error::other(format!("linker {linker} has no file name")))?;
		let exe = std::env::current_exe()?;
		let mut hasher = Hasher::new();
		hasher.update(exe.as_os_str().as_encoded_bytes());
		let dir = self.dir.join("link").join(&hasher.finalize().to_hex()[..16]);
		let path = dir.join(name);
		if fs::symlink_metadata(&path).is_ok() {
			return Ok(path);
		}
		fs::create_dir_all(&dir)?;
		let staged = tempfile::Builder::new()
			.prefix(".link")
			.make_in(&dir, |staged| place(&exe, staged))?;
		staged.persist(&path).map_err(|error| error.error)?;
		Ok(path)
	}
}

#[cfg(unix)]
fn place(exe: &Path, staged: &Path) -> io::Result<()> {
	std::os::unix::fs::symlink(exe, staged)
}

#[cfg(windows)]
fn place(exe: &Path, staged: &Path) -> io::Result<()> {
	fs::hard_link(exe, staged).or_else(|_| fs::copy(exe, staged).map(drop))
}

#[cfg(unix)]
fn changed(metadata: &fs::Metadata) -> Option<SystemTime> {
	use std::os::unix::fs::MetadataExt;
	let ctime = SystemTime::UNIX_EPOCH
		+ Duration::new(
			u64::try_from(metadata.ctime()).ok()?,
			u32::try_from(metadata.ctime_nsec()).ok()?,
		);
	Some(ctime.max(metadata.modified().ok()?))
}

#[cfg(windows)]
fn changed(metadata: &fs::Metadata) -> Option<SystemTime> {
	metadata.modified().ok()
}

#[cfg(unix)]
fn identity(hasher: &mut Hasher, metadata: &fs::Metadata) {
	use std::os::unix::fs::MetadataExt;
	for value in [
		metadata.dev(),
		metadata.ino(),
		metadata.size(),
		metadata.mtime() as u64,
		metadata.mtime_nsec() as u64,
		metadata.ctime() as u64,
		metadata.ctime_nsec() as u64,
	] {
		hasher.update(&value.to_le_bytes());
	}
}

#[cfg(windows)]
fn identity(hasher: &mut Hasher, metadata: &fs::Metadata) {
	use std::os::windows::fs::MetadataExt;
	for value in [
		metadata.file_size(),
		metadata.last_write_time(),
		metadata.creation_time(),
	] {
		hasher.update(&value.to_le_bytes());
	}
}
