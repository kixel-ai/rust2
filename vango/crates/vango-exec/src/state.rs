//! The shim's per-user directory: memoized file digests and the trampolines it runs as.

use std::{
	env, fs, io,
	path::{Path, PathBuf},
	time::{Duration, SystemTime},
};

use vango_cache::{Digest, Hasher};

/// A file changed this recently could change again within the filesystem's timestamp granularity, a
/// kernel clock tick of at most 10 ms, so its digest is not memoized. Cargo's dependents read a crate's
/// outputs moments after rustc writes them, so a longer window rehashes every fresh rlib per dependent.
const RACY: Duration = Duration::from_millis(100);

/// The memo is a fixed table of slots, chosen by path, so it never grows: a rewritten file or another
/// worktree's file overwrites its slot, and a collision only costs a rehash. 2^17 slots of 64 bytes is
/// an 8 MiB sparse file.
const SLOTS: u64 = 1 << 17;
/// A slot is the digest, then a tag binding it to the file's path and identity, so a slot another file
/// wrote, or two processes' interleaved writes, never read back as this file's digest.
const SLOT: usize = 64;

/// A source scan and a plain hash give different guarantees for the same bytes.
#[derive(Clone, Copy)]
pub enum Content {
	File,
	CSource,
}

pub struct State {
	dir: PathBuf,
	memo: fs::File,
	now: fn() -> SystemTime,
}

impl State {
	/// The per-user cache directory, or a private one under the temporary directory where the home is not
	/// writable, as in a Nix build sandbox.
	pub fn open() -> io::Result<Self> {
		match per_user().map(Self::at) {
			Some(Ok(state)) => Ok(state),
			_ => Self::at(private_temp(&env::temp_dir())?),
		}
	}

	pub fn at(dir: PathBuf) -> io::Result<Self> {
		fs::create_dir_all(&dir)?;
		let memo = fs::OpenOptions::new()
			.read(true)
			.write(true)
			.create(true)
			.truncate(false)
			.open(dir.join("memo"))?;
		if memo.metadata()?.len() != SLOTS * SLOT as u64 {
			memo.set_len(SLOTS * SLOT as u64)?;
		}
		Ok(Self {
			dir,
			memo,
			now: SystemTime::now,
		})
	}

	pub fn dir(&self) -> &Path {
		&self.dir
	}

	#[cfg(test)]
	pub fn settle(&mut self) {
		self.now = || SystemTime::now() + Duration::from_secs(60);
	}

	/// Bind a memo to the paths and stamps of every input, including directory entries. A
	/// checksum covers the payload too, so a torn write can only cost another computation.
	pub fn tool_memo(&self, kind: &str, paths: &[PathBuf], context: &[u8]) -> io::Result<Option<Memo>> {
		let cutoff = (self.now)() - RACY;
		let mut stamp = Hasher::new();
		stamp
			.update(kind.as_bytes())
			.update(&(context.len() as u64).to_le_bytes())
			.update(context);
		for path in paths {
			let metadata = fs::metadata(path)?;
			if changed(&metadata).is_none_or(|time| time > cutoff) {
				return Ok(None);
			}
			let bytes = path.as_os_str().as_encoded_bytes();
			stamp.update(&(bytes.len() as u64).to_le_bytes()).update(bytes);
			identity(&mut stamp, &metadata);
		}
		let key = stamp.finalize();
		// Bound the number of memo files across toolchain upgrades and target changes.
		let path = self.dir.join(format!("{kind}-{:02x}", key.as_bytes()[0]));
		Ok(Some(Memo { path, key }))
	}

	/// A successful probe only selects the traced key. Every miss still installs its
	/// own listener and must finish tracing before it can publish.
	pub(crate) fn probe_trace(&self) -> io::Result<()> {
		self.probe(None)
	}

	/// Only skip the disposable child. The compiler still enters the actual plan
	/// before exec, and a failed entry cannot publish under the mounted key.
	pub(crate) fn probe_mounts(&self, mounts: &vango_cache::Mounts) -> io::Result<()> {
		self.probe(Some(mounts))
	}

	fn probe(&self, mounts: Option<&vango_cache::Mounts>) -> io::Result<()> {
		let check = || mounts.map_or_else(vango_cache::Trace::probe, vango_cache::Mounts::probe);
		#[cfg(target_os = "linux")]
		if let Some(memo) = self.probe_memo(mounts) {
			if memo.read().as_deref() == Some(&[]) {
				return Ok(());
			}
			check()?;
			let _ = memo.write(&[]);
			return Ok(());
		}
		check()
	}

	#[cfg(target_os = "linux")]
	fn probe_memo(&self, mounts: Option<&vango_cache::Mounts>) -> Option<Memo> {
		// An inherited filter can already have a listener. Its policy is per thread
		// and cannot be inferred from the namespace identities or filter count.
		let status = fs::read_to_string("/proc/thread-self/status").ok()?;
		if !status.lines().any(|line| line == "Seccomp:\t0") {
			return None;
		}
		let mut key = fs::read("/proc/sys/kernel/random/boot_id").ok()?;
		key.extend_from_slice(status.lines().find(|line| line.starts_with("Uid:"))?.as_bytes());
		// nsfs can recreate the inode with fresh timestamps at each stat. Only
		// its device and inode number identify the namespace for this boot.
		for name in ["user", "mnt", "pid"] {
			use std::os::unix::fs::MetadataExt;
			let ns = fs::metadata(Path::new("/proc/thread-self/ns").join(name)).ok()?;
			key.extend_from_slice(&ns.dev().to_le_bytes());
			key.extend_from_slice(&ns.ino().to_le_bytes());
		}
		let Some(mounts) = mounts else {
			return self.tool_memo("trace", &[], &key).ok().flatten();
		};
		key.extend_from_slice(status.lines().find(|line| line.starts_with("Gid:"))?.as_bytes());
		// The same namespace can acquire new submounts. Bind the guest layout
		// to the resolved directories, including the parent of the pivot root.
		key.extend_from_slice(&fs::read("/proc/thread-self/mountinfo").ok()?);
		let mut path = |p: &Path| {
			key.push(0);
			key.extend_from_slice(p.as_os_str().as_encoded_bytes());
		};
		path(mounts.cwd());
		path(&env::temp_dir().canonicalize().ok()?);
		for (guest, host) in mounts.paths() {
			if !host.is_dir() {
				return None;
			}
			path(Path::new(guest));
			path(host);
			path(&host.canonicalize().ok()?);
		}
		self.tool_memo("mount", &[], &key).ok().flatten()
	}

	/// The content digest of a regular file, memoized by its path, identity, and change times.
	pub fn digest(&self, path: &Path) -> io::Result<Digest> {
		match fs::metadata(path) {
			Ok(meta) if meta.is_file() => self.digest_file(path, &meta),
			Err(error) if error.kind() != io::ErrorKind::NotADirectory => Err(error),
			_ => Err(io::ErrorKind::NotFound.into()),
		}
	}

	/// Hash a file using the same metadata that checked its modification time.
	pub fn digest_file(&self, path: &Path, metadata: &fs::Metadata) -> io::Result<Digest> {
		self.digest_input(path, metadata, Content::File)
	}

	/// Memoize only files that passed the requested check, binding the check to the digest.
	pub fn digest_input(&self, path: &Path, metadata: &fs::Metadata, content: Content) -> io::Result<Digest> {
		if !metadata.is_file() {
			return Err(io::Error::new(
				io::ErrorKind::InvalidInput,
				format!("{} is not a file", path.display()),
			));
		}
		let settled = changed(metadata).is_some_and(|time| time <= (self.now)() - RACY);
		let offset = slot(path);
		if settled {
			let mut bytes = [0; SLOT];
			if read_at(&self.memo, &mut bytes, offset).is_ok() {
				let digest = Digest::from_bytes(bytes[..32].try_into().expect("32 bytes"));
				// A checked source also certifies the plain digest of the same bytes.
				if tag(path, metadata, &digest, content) == bytes[32..]
					|| (matches!(content, Content::File)
						&& tag(path, metadata, &digest, Content::CSource) == bytes[32..])
				{
					return Ok(digest);
				}
			}
		}
		let mut hasher = Hasher::new();
		match content {
			Content::File => {
				hasher.update_reader(fs::File::open(path)?)?;
			}
			Content::CSource => {
				// GCC and Clang omit inline assembler file directives from depfiles.
				let text = fs::read_to_string(path)?;
				if memchr::memmem::find(text.as_bytes(), b".incbin").is_some()
					|| memchr::memmem::find(text.as_bytes(), b".include").is_some()
				{
					return Err(io::Error::new(
						io::ErrorKind::InvalidData,
						"possible assembler file input",
					));
				}
				hasher.update(text.as_bytes());
			}
		}
		let digest = hasher.finalize();
		if settled {
			let mut bytes = [0; SLOT];
			bytes[..32].copy_from_slice(digest.as_bytes());
			bytes[32..].copy_from_slice(&tag(path, metadata, &digest, content));
			// A memo that cannot be written only costs the next caller a rehash.
			let _ = write_at(&self.memo, &bytes, offset);
		}
		Ok(digest)
	}

	/// A file named `name` that runs this executable: a linker's name, so rustc infers the same linker
	/// flavor while running the shim, or `vango-shim`, so Cargo runs the shim as a wrapper even when this
	/// executable is a hard link named `cargo`.
	pub fn trampoline(&self, name: &str) -> io::Result<PathBuf> {
		self.trampoline_to(&env::current_exe()?, name)
	}

	fn trampoline_to(&self, exe: &Path, name: &str) -> io::Result<PathBuf> {
		let mut name = Path::new(name)
			.file_name()
			.ok_or_else(|| io::Error::other(format!("{name} has no file name")))?
			.to_os_string();
		// Windows only starts a file with an executable extension.
		if cfg!(windows) && Path::new(&name).extension().is_none() {
			name.push(".exe");
		}
		let dir = self.dir.join("link").join(&self.source(exe)?.to_hex()[..16]);
		let path = dir.join(name);
		if fs::symlink_metadata(&path).is_ok() {
			return Ok(path);
		}
		fs::create_dir_all(&dir)?;
		let staged = tempfile::Builder::new()
			.prefix(".link")
			.make_in(&dir, |staged| place(exe, staged))?;
		publish_trampoline(staged, &path)?;
		Ok(path)
	}

	/// What a trampoline runs, which names its directory. A symlink runs the path it names, so an upgrade in
	/// place, which changes the file's identity, needs new ones.
	#[cfg(unix)]
	fn source(&self, exe: &Path) -> io::Result<Digest> {
		let mut hasher = Hasher::new();
		hasher.update(exe.as_os_str().as_encoded_bytes());
		identity(&mut hasher, &fs::metadata(exe)?);
		Ok(hasher.finalize())
	}

	/// A copy holds the executable's content, so every copy of one shim shares a directory:
	/// a build script's run is a copy in its target directory, and keying on that path would leave another
	/// copy here for every clean build.
	#[cfg(windows)]
	fn source(&self, exe: &Path) -> io::Result<Digest> {
		self.digest(exe)
	}
}

fn publish_trampoline(staged: tempfile::NamedTempFile<()>, path: &Path) -> io::Result<()> {
	// The directory identifies the shim. A concurrent winner installed the same trampoline
	// and may already be running it, which prevents replacement on Windows.
	match staged.persist_noclobber(path) {
		Ok(()) => Ok(()),
		Err(error) if error.error.kind() == io::ErrorKind::AlreadyExists => Ok(()),
		Err(error) => Err(error.error),
	}
}

pub struct Memo {
	path: PathBuf,
	key: Digest,
}

impl Memo {
	fn tag(&self, bytes: &[u8]) -> Digest {
		Hasher::new().update(self.key.as_bytes()).update(bytes).finalize()
	}

	pub fn read(&self) -> Option<Vec<u8>> {
		let mut bytes = fs::read(&self.path).ok()?;
		let len = bytes.len().checked_sub(32)?;
		if self.tag(&bytes[..len]).as_bytes() != &bytes[len..] {
			return None;
		}
		bytes.truncate(len);
		Some(bytes)
	}

	pub fn write(&self, bytes: &[u8]) -> io::Result<()> {
		use io::Write;
		let mut file = fs::File::create(&self.path)?;
		file.write_all(bytes)?;
		file.write_all(self.tag(bytes).as_bytes())
	}

	/// Recheck under a lock so a cold wave hashes the compiler driver only once.
	pub fn get(&self, compute: impl FnOnce() -> io::Result<Vec<u8>>) -> io::Result<Vec<u8>> {
		if let Some(bytes) = self.read() {
			return Ok(bytes);
		}
		let lock = fs::OpenOptions::new()
			.create(true)
			.truncate(false)
			.write(true)
			.open(self.path.with_extension("lock"))?;
		lock.lock()?;
		if let Some(bytes) = self.read() {
			return Ok(bytes);
		}
		let bytes = compute()?;
		self.write(&bytes)?;
		Ok(bytes)
	}
}

#[cfg(target_os = "windows")]
fn per_user() -> Option<PathBuf> {
	Some(PathBuf::from(env::var_os("LOCALAPPDATA")?).join("vango-shim"))
}

#[cfg(target_os = "macos")]
fn per_user() -> Option<PathBuf> {
	Some(PathBuf::from(env::var_os("HOME")?).join("Library/Caches/vango-shim"))
}

#[cfg(not(any(target_os = "windows", target_os = "macos")))]
fn per_user() -> Option<PathBuf> {
	let base = env::var_os("XDG_CACHE_HOME")
		.map(PathBuf::from)
		.or_else(|| Some(PathBuf::from(env::var_os("HOME")?).join(".cache")))?;
	Some(base.join("vango-shim"))
}

/// A directory under the shared temporary directory that only this user can write, refused when someone
/// else made it, since its memo and trampolines decide what the shim trusts and runs.
#[cfg(unix)]
fn private_temp(temp: &Path) -> io::Result<PathBuf> {
	use std::os::unix::fs::{DirBuilderExt, MetadataExt};
	let uid = rustix::process::geteuid().as_raw();
	let dir = temp.join(format!("vango-shim-{uid}"));
	match fs::DirBuilder::new().mode(0o700).create(&dir) {
		Err(error) if error.kind() != io::ErrorKind::AlreadyExists => return Err(error),
		_ => {}
	}
	let metadata = fs::symlink_metadata(&dir)?;
	if !metadata.is_dir() || metadata.uid() != uid || metadata.mode() & 0o077 != 0 {
		return Err(io::Error::other(format!(
			"{} is not a directory only this user can write",
			dir.display()
		)));
	}
	Ok(dir)
}

/// Windows gives each user a temporary directory of their own.
#[cfg(windows)]
fn private_temp(temp: &Path) -> io::Result<PathBuf> {
	Ok(temp.join("vango-shim"))
}

fn slot(path: &Path) -> u64 {
	let mut hasher = Hasher::new();
	hasher.update(path.as_os_str().as_encoded_bytes());
	let index = u64::from_le_bytes(hasher.finalize().as_bytes()[..8].try_into().expect("8 bytes"));
	(index % SLOTS) * SLOT as u64
}

fn tag(path: &Path, metadata: &fs::Metadata, digest: &Digest, content: Content) -> [u8; 32] {
	let mut hasher = Hasher::new();
	hasher
		.update(&(path.as_os_str().len() as u64).to_le_bytes())
		.update(path.as_os_str().as_encoded_bytes());
	identity(&mut hasher, metadata);
	hasher.update(digest.as_bytes());
	if matches!(content, Content::CSource) {
		hasher.update(b"c-source/1");
	}
	*hasher.finalize().as_bytes()
}

#[cfg(unix)]
fn read_at(file: &fs::File, bytes: &mut [u8], offset: u64) -> io::Result<()> {
	std::os::unix::fs::FileExt::read_exact_at(file, bytes, offset)
}

#[cfg(unix)]
fn write_at(file: &fs::File, bytes: &[u8], offset: u64) -> io::Result<()> {
	std::os::unix::fs::FileExt::write_all_at(file, bytes, offset)
}

#[cfg(windows)]
fn read_at(file: &fs::File, mut bytes: &mut [u8], mut offset: u64) -> io::Result<()> {
	while !bytes.is_empty() {
		match std::os::windows::fs::FileExt::seek_read(file, bytes, offset)? {
			0 => return Err(io::ErrorKind::UnexpectedEof.into()),
			read => {
				bytes = &mut bytes[read..];
				offset += read as u64;
			}
		}
	}
	Ok(())
}

#[cfg(windows)]
fn write_at(file: &fs::File, mut bytes: &[u8], mut offset: u64) -> io::Result<()> {
	while !bytes.is_empty() {
		let written = std::os::windows::fs::FileExt::seek_write(file, bytes, offset)?;
		bytes = &bytes[written..];
		offset += written as u64;
	}
	Ok(())
}

#[cfg(unix)]
fn place(exe: &Path, staged: &Path) -> io::Result<()> {
	std::os::unix::fs::symlink(exe, staged)
}

/// A copy, never a hard link: the executable may be a build script's run in a target directory, which
/// Cargo relinks or deletes while other builds run the trampoline.
#[cfg(windows)]
fn place(exe: &Path, staged: &Path) -> io::Result<()> {
	fs::copy(exe, staged).map(drop)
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

#[cfg(test)]
mod test;
