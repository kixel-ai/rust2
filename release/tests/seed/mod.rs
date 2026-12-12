//! Fixture seeds shared across nextest's per-test processes. Each seed is built once per test
//! binary and key, behind a file lock, then copied into every test's own directory, so the
//! common setup's `git` and `cargo` runs happen once rather than in every test.

use std::fs::{File, OpenOptions};
use std::path::{Path, PathBuf};
use std::sync::OnceLock;
use std::time::{Duration, SystemTime};

use sha2::{Digest, Sha256};

/// How long another build's seeds stay after a run last used them.
const STALE: Duration = Duration::from_secs(24 * 60 * 60);

/// A fresh copy of the seed `key`, which `build` makes in a directory of its own the first time
/// any process running this test binary asks for it.
pub fn copy(key: &str, build: impl FnOnce() -> tempfile::TempDir) -> tempfile::TempDir {
	let seed = path(key, build);
	let dir = tempfile::tempdir().unwrap();
	copy_dir(&seed, dir.path());
	dir
}

/// The seed `key`, built by `build` the first time any process running this test binary asks
/// for it. The directory is shared, so callers only read it.
pub fn path(key: &str, build: impl FnOnce() -> tempfile::TempDir) -> PathBuf {
	let root = root();
	let hash: String = Sha256::digest(key.as_bytes())[..8]
		.iter()
		.map(|b| format!("{b:02x}"))
		.collect();
	let seed = root.join(&hash);
	let lock = open_lock(&root.join(format!("{hash}.lock")));
	lock.lock().unwrap();
	if !seed.exists() {
		// Built beside the seeds, so moving it in is a rename on one filesystem.
		std::fs::rename(build().keep(), &seed).unwrap();
	}
	seed
}

/// This test binary's seeds, keyed by the binary itself so a rebuild never reads a seed an
/// older fixture made. The process holds the root's lock shared until it exits, so no other run
/// prunes the seeds it reads; it prunes other builds' seeds no run has used for a day.
fn root() -> &'static Path {
	static ROOT: OnceLock<(PathBuf, File)> = OnceLock::new();
	&ROOT
		.get_or_init(|| {
			let exe = std::env::current_exe().unwrap();
			let meta = std::fs::metadata(&exe).unwrap();
			let built = meta.modified().unwrap().duration_since(SystemTime::UNIX_EPOCH).unwrap();
			let seeds = std::env::temp_dir().join("rust2-release-seeds");
			std::fs::create_dir_all(&seeds).unwrap();
			let stem = exe.file_stem().unwrap().to_str().unwrap();
			let name = format!("{stem}-{}-{}", meta.len(), built.as_nanos());
			// The lock sits beside its root and outlives it, so every process locks one file.
			let lock = open_lock(&seeds.join(format!("{name}.lock")));
			lock.lock_shared().unwrap();
			let root = seeds.join(&name);
			std::fs::create_dir_all(&root).unwrap();
			std::fs::write(root.join("used"), "").unwrap();
			for other in std::fs::read_dir(&seeds).unwrap().flatten() {
				let path = other.path();
				if path == root || !other.file_type().unwrap().is_dir() {
					continue;
				}
				let Some(other_name) = path.file_name().and_then(|n| n.to_str()) else {
					continue;
				};
				// A run still using that root holds its lock shared.
				let other_lock = open_lock(&seeds.join(format!("{other_name}.lock")));
				if other_lock.try_lock().is_err() {
					continue;
				}
				let used = std::fs::metadata(path.join("used")).and_then(|m| m.modified());
				if used.is_ok_and(|t| t.elapsed().is_ok_and(|age| age > STALE)) {
					std::fs::remove_dir_all(&path).unwrap();
				}
			}
			(root, lock)
		})
		.0
}

/// Opens the lock file `path` without truncating it, which another process may hold.
fn open_lock(path: &Path) -> File {
	OpenOptions::new()
		.create(true)
		.truncate(false)
		.write(true)
		.open(path)
		.unwrap()
}

/// Copy the tree `from` into the existing directory `to`, keeping each file's permissions.
fn copy_dir(from: &Path, to: &Path) {
	for entry in std::fs::read_dir(from).unwrap() {
		let entry = entry.unwrap();
		let target = to.join(entry.file_name());
		if entry.file_type().unwrap().is_dir() {
			std::fs::create_dir(&target).unwrap();
			copy_dir(&entry.path(), &target);
		} else {
			std::fs::copy(entry.path(), &target).unwrap();
		}
	}
}
