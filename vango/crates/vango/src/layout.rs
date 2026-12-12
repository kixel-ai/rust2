//! Where each unit writes its outputs, under `<target-dir>/vango/<profile>`, apart from Cargo's own state.
//! With `--target`, target units write under `<target-dir>/vango/<triple>/<profile>` instead, as Cargo
//! splits `target/<triple>/<profile>` from the host's `target/<profile>`.

use std::path::{Path, PathBuf};

use crate::unit::{CompileKind, Unit};

/// The host's layout and, with `--target`, the target's.
pub struct Layouts {
	pub host: Layout,
	pub target: Option<Layout>,
}

impl Layouts {
	pub fn new(target_dir: &Path, profile_dir: &str, triple: Option<&str>) -> Self {
		Self {
			host: Layout::new(target_dir, profile_dir, None),
			target: triple.map(|triple| Layout::new(target_dir, profile_dir, Some(triple))),
		}
	}

	/// Where units of `kind` write.
	pub fn get(&self, kind: CompileKind) -> &Layout {
		match (kind, &self.target) {
			(CompileKind::Target, Some(target)) => target,
			_ => &self.host,
		}
	}

	pub fn all(&self) -> impl Iterator<Item = &Layout> {
		std::iter::once(&self.host).chain(&self.target)
	}
}

pub struct Layout {
	/// `<target-dir>/vango`, which every layout shares and cache keys name paths relative to.
	pub root: PathBuf,
	/// `<target-dir>/vango/[<triple>/]<profile>`, where final binaries are copied.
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
	fn new(target_dir: &Path, profile_dir: &str, triple: Option<&str>) -> Self {
		let root = target_dir.join("vango");
		let dest = match triple {
			Some(triple) => root.join(triple).join(profile_dir),
			None => root.join(profile_dir),
		};
		Self {
			deps: dest.join("deps"),
			build: dest.join("build"),
			incremental: dest.join("incremental"),
			stamps: dest.join(".fingerprint"),
			tmp: root.join("tmp"),
			root,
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
