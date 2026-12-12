//! Fixture seeds shared across nextest's per-test processes. Each seed is built once per test
//! binary and key, behind a file lock, then copied into every test's own directory, so the
//! common setup's `git` and `cargo` runs happen once rather than in every test.

use std::fs::File;
use std::path::{Path, PathBuf};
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
	let lock = File::create(root.join(format!("{hash}.lock"))).unwrap();
	lock.lock().unwrap();
	if !seed.exists() {
		// Built beside the seeds, so moving it in is a rename on one filesystem.
		std::fs::rename(build().keep(), &seed).unwrap();
	}
	seed
}

/// This test binary's seeds, keyed by the binary itself so a rebuild never reads a seed an
/// older fixture made. Prunes other builds' seeds no run has used for a day.
fn root() -> PathBuf {
	let exe = std::env::current_exe().unwrap();
	let meta = std::fs::metadata(&exe).unwrap();
	let built = meta.modified().unwrap().duration_since(SystemTime::UNIX_EPOCH).unwrap();
	let seeds = std::env::temp_dir().join("rust2-release-seeds");
	let stem = exe.file_stem().unwrap().to_str().unwrap();
	let root = seeds.join(format!("{stem}-{}-{}", meta.len(), built.as_nanos()));
	std::fs::create_dir_all(&root).unwrap();
	std::fs::write(root.join("used"), "").unwrap();
	for other in std::fs::read_dir(&seeds).unwrap().flatten() {
		let used = std::fs::metadata(other.path().join("used")).and_then(|m| m.modified());
		if other.path() != root && used.is_ok_and(|t| t.elapsed().is_ok_and(|age| age > STALE)) {
			// Another process may be pruning it too.
			let _ = std::fs::remove_dir_all(other.path());
		}
	}
	root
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
