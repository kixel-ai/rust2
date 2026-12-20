//! Where each unit writes its outputs, under `<target-dir>/vango/<profile>`, apart from Cargo's own state.
//! With `--target`, target units write under `<target-dir>/vango/<triple>/<profile>` instead, as Cargo
//! splits `target/<triple>/<profile>` from the host's `target/<profile>`.

use std::{
	collections::BTreeMap,
	path::{Path, PathBuf},
};

use crate::{
	package::CrateType,
	profile::Panic,
	unit::{CompileKind, Mode, Unit},
};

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
	/// Compatible libtest adapter, when the selected compiler supports one.
	pub adapters: BTreeMap<Panic, PathBuf>,
	/// `<target-dir>/vango`, which every layout shares and cache keys name paths relative to.
	pub root: PathBuf,
	/// `<target-dir>/vango/[<triple>/]<profile>`, where final binaries are copied.
	pub dest: PathBuf,
	/// Every crate's compiler outputs, but for those in [`Layout::dylib`].
	pub deps: PathBuf,
	/// A directory per unit that writes unhashed names, as [`OutDir::Unhashed`].
	pub dylib: PathBuf,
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
			adapters: BTreeMap::new(),
			deps: dest.join("deps"),
			dylib: dest.join("dylib"),
			build: dest.join("build"),
			incremental: dest.join("incremental"),
			stamps: dest.join(".fingerprint"),
			tmp: root.join("tmp"),
			root,
			dest,
		}
	}

	pub fn published(&self, unit: &Unit) -> PathBuf {
		if unit.target.is_example() {
			self.dest.join("examples")
		} else {
			self.dest.clone()
		}
	}

	pub fn stamp(&self, meta: &str) -> PathBuf {
		self.stamps.join(format!("{meta}.json"))
	}

	/// A build script's compile output directory, or its run's directory holding `out/`.
	pub fn script_dir(&self, package: &str, meta: &str) -> PathBuf {
		self.build.join(format!("{package}-{meta}"))
	}

	/// Where a compile unit writes and how it names its files. `local` is whether its package is a path
	/// package.
	pub fn out_dir(&self, unit: &Unit, package: &str, meta: &str, local: bool) -> OutDir {
		let suffix = format!("-{meta}");
		if unit.is_custom_build() {
			OutDir::Hashed {
				dir: self.script_dir(package, meta),
				suffix,
			}
		} else if local
			&& unit.mode == Mode::Build
			&& (unit.target.crate_types.iter()).any(|t| matches!(t, CrateType::DyLib | CrateType::CDyLib))
		{
			OutDir::Unhashed(self.dylib.join(format!("{}{suffix}", crate_name(unit))))
		} else {
			OutDir::Hashed {
				dir: self.deps.clone(),
				suffix,
			}
		}
	}
}

/// Where a compile unit writes its files.
pub enum OutDir {
	/// A directory other units may share, so rustc appends `-C extra-filename` to each file name.
	Hashed { dir: PathBuf, suffix: String },
	/// A directory of the unit's own, under the crate's own name, as Cargo builds a path package's
	/// `dylib` and `cdylib`: the linker bakes the file name into the library (an ELF `SONAME`, an Apple
	/// install name, the DLL an import library names), so the copy uplifted to the profile directory
	/// must be the name the library was linked as.
	Unhashed(PathBuf),
}

impl OutDir {
	pub fn dir(&self) -> &Path {
		match self {
			OutDir::Hashed { dir, .. } | OutDir::Unhashed(dir) => dir,
		}
	}

	/// What rustc appends to each file name.
	pub fn suffix(&self) -> &str {
		match self {
			OutDir::Hashed { suffix, .. } => suffix,
			OutDir::Unhashed(_) => "",
		}
	}
}

/// The crate name rustc compiles a target as.
pub fn crate_name(unit: &Unit) -> String {
	unit.target.name.replace('-', "_")
}
