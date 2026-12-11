//! Where each unit writes its outputs, under `<target-dir>/vango/<profile>`, apart from Cargo's own state.

use std::path::{Path, PathBuf};

use crate::unit::Unit;

pub struct Layout {
	/// `<target-dir>/vango/<profile>`, where final binaries are copied.
	pub dest: PathBuf,
	/// Every crate's compiler outputs.
	pub deps: PathBuf,
	pub build: PathBuf,
	pub incremental: PathBuf,
	/// `CARGO_TARGET_TMPDIR` for integration tests.
	pub tmp: PathBuf,
	/// Each unit's local fingerprint.
	pub stamps: PathBuf,
}

impl Layout {
	pub fn new(target_dir: &Path, profile_dir: &str) -> Self {
		let dest = target_dir.join("vango").join(profile_dir);
		Self {
			deps: dest.join("deps"),
			build: dest.join("build"),
			incremental: dest.join("incremental"),
			stamps: dest.join(".fingerprint"),
			tmp: target_dir.join("vango").join("tmp"),
			dest,
		}
	}

	pub fn stamp(&self, meta: &str) -> PathBuf {
		self.stamps.join(format!("{meta}.json"))
	}

	/// A build script's compile output directory, or its run's directory holding `out/`.
	pub fn script_dir(&self, package: &str, meta: &str) -> PathBuf {
		self.build.join(format!("{package}-{meta}"))
	}

	/// Where a compile unit writes.
	pub fn out_dir(&self, unit: &Unit, package: &str, meta: &str) -> PathBuf {
		if unit.is_custom_build() {
			self.script_dir(package, meta)
		} else {
			self.deps.clone()
		}
	}
}

/// The crate name rustc compiles a target as.
pub fn crate_name(unit: &Unit) -> String {
	unit.target.name.replace('-', "_")
}
