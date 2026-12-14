//! A scratch git repository for tests, whose working tree may differ from its commits.

use std::path::Path;
use std::process::Command;

use crate::Repo;

pub struct Scratch {
	dir: tempfile::TempDir,
	pub repo: Repo,
}

impl Scratch {
	pub fn new() -> Self {
		let dir = tempfile::tempdir().expect("a scratch directory");
		let repo = Repo::new(dir.path());
		let scratch = Self { dir, repo };
		scratch.git(&["init", "-q", "-b", "main"]);
		scratch.git(&["config", "core.autocrlf", "false"]);
		scratch.git(&["config", "core.symlinks", "true"]);
		scratch
	}

	pub fn path(&self) -> &Path {
		self.dir.path()
	}

	/// Write `contents` at `path` in the working tree.
	pub fn write(&self, path: &str, contents: impl AsRef<[u8]>) {
		let path = self.path().join(path);
		std::fs::create_dir_all(path.parent().expect("a file has a directory")).expect("a directory");
		std::fs::write(path, contents).expect("a written file");
	}

	/// Commit the whole working tree.
	pub fn commit(&self, message: &str) {
		self.git(&["add", "-A"]);
		self.git(&["commit", "-q", "--allow-empty", "-m", message]);
	}

	pub fn git(&self, args: &[&str]) {
		let output = Command::new("git")
			.current_dir(self.path())
			.args([
				"-c",
				"user.name=t",
				"-c",
				"user.email=t@t",
				"-c",
				"commit.gpgsign=false",
				"-c",
				"core.hooksPath=",
			])
			.args(args)
			.output()
			.expect("running git");
		assert!(
			output.status.success(),
			"git {args:?}: {}",
			String::from_utf8_lossy(&output.stderr)
		);
	}
}
