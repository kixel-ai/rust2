//! Scratch workspaces for cargo-semver-checks and its integration tests.

use std::io;
use std::path::Path;

/// Keep sources and the nested target/semver-checks trees under the same canonical checkout.
/// Claim the first free slot atomically so overlapping runs never share edits or Cargo locks.
pub fn create(root: &Path, case: &str) -> io::Result<tempfile::TempDir> {
	let parent = root.join(".tmp");
	std::fs::create_dir_all(&parent)?;
	let parent = parent.canonicalize()?;
	let mut slot = 0;
	loop {
		match tempfile::Builder::new()
			.prefix(&format!("semver-{case}-{slot}"))
			.rand_bytes(0)
			.tempdir_in(&parent)
		{
			Err(error) if error.kind() == io::ErrorKind::AlreadyExists => slot += 1,
			result => return result,
		}
	}
}
