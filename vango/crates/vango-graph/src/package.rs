//! The package model vango builds from: packages, their targets, and their dependency declarations,
//! in the shape and spelling of `cargo metadata`.

use std::{collections::BTreeMap, fmt, path::PathBuf};

use cargo_platform::Platform;
use semver::{Version, VersionReq};
use serde::Serialize;

use crate::source::SourceId;

/// A package's identity, rendered exactly as Cargo's package-id spec.
#[derive(Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd, Serialize)]
#[serde(transparent)]
pub struct PackageId {
	pub repr: String,
}

impl fmt::Display for PackageId {
	fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
		f.write_str(&self.repr)
	}
}

/// One package, normalized: inheritance applied and targets discovered.
#[derive(Clone, Debug)]
pub struct Package {
	pub id: PackageId,
	pub name: String,
	pub version: Version,
	/// The lock's source for a registry or git package; `None` for a path package.
	pub source: Option<String>,
	pub manifest_path: PathBuf,
	pub authors: Vec<String>,
	pub description: Option<String>,
	pub homepage: Option<String>,
	pub repository: Option<String>,
	pub license: Option<String>,
	pub license_file: Option<String>,
	pub readme: Option<String>,
	/// As the manifest spells it, which is what `CARGO_PKG_RUST_VERSION` carries.
	pub rust_version: Option<String>,
	pub links: Option<String>,
	pub default_run: Option<String>,
	pub targets: Vec<Target>,
	/// Explicit features plus the implicit feature of each optional dependency no `dep:` names.
	pub features: BTreeMap<String, Vec<String>>,
	pub dependencies: Vec<Dependency>,
}

/// One compilable target of a package.
#[derive(Clone, Debug, Eq, Hash, PartialEq, Serialize)]
pub struct Target {
	pub name: String,
	pub kind: Vec<TargetKind>,
	pub crate_types: Vec<CrateType>,
	pub src_path: PathBuf,
	pub edition: String,
	#[serde(rename = "required-features", skip_serializing_if = "Vec::is_empty")]
	pub required_features: Vec<String>,
	pub test: bool,
	#[serde(skip)]
	pub bench: bool,
	pub doctest: bool,
	/// Whether Cargo should build documentation for this target.
	pub doc: bool,
	/// `false` for `harness = false`, which Cargo's metadata omits.
	#[serde(skip)]
	pub harness: bool,
}

impl Target {
	pub fn is_example(&self) -> bool {
		self.kind.contains(&TargetKind::Example)
	}

	pub fn is_proc_macro(&self) -> bool {
		self.kind.contains(&TargetKind::ProcMacro)
	}
}

/// A target's kind, spelled as Cargo spells it.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd, Serialize)]
pub enum TargetKind {
	#[serde(rename = "bench")]
	Bench,
	#[serde(rename = "bin")]
	Bin,
	#[serde(rename = "custom-build")]
	CustomBuild,
	#[serde(rename = "cdylib")]
	CDyLib,
	#[serde(rename = "dylib")]
	DyLib,
	#[serde(rename = "example")]
	Example,
	#[serde(rename = "lib")]
	Lib,
	#[serde(rename = "proc-macro")]
	ProcMacro,
	#[serde(rename = "rlib")]
	RLib,
	#[serde(rename = "staticlib")]
	StaticLib,
	#[serde(rename = "test")]
	Test,
}

impl fmt::Display for TargetKind {
	fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
		f.write_str(match self {
			Self::Bench => "bench",
			Self::Bin => "bin",
			Self::CustomBuild => "custom-build",
			Self::CDyLib => "cdylib",
			Self::DyLib => "dylib",
			Self::Example => "example",
			Self::Lib => "lib",
			Self::ProcMacro => "proc-macro",
			Self::RLib => "rlib",
			Self::StaticLib => "staticlib",
			Self::Test => "test",
		})
	}
}

/// A crate type rustc emits.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd, Serialize)]
pub enum CrateType {
	#[serde(rename = "bin")]
	Bin,
	#[serde(rename = "lib")]
	Lib,
	#[serde(rename = "rlib")]
	RLib,
	#[serde(rename = "dylib")]
	DyLib,
	#[serde(rename = "cdylib")]
	CDyLib,
	#[serde(rename = "staticlib")]
	StaticLib,
	#[serde(rename = "proc-macro")]
	ProcMacro,
}

impl CrateType {
	/// The crate type a `crate-type` entry names.
	pub fn parse(name: &str) -> Option<Self> {
		Some(match name {
			"bin" => Self::Bin,
			"lib" => Self::Lib,
			"rlib" => Self::RLib,
			"dylib" => Self::DyLib,
			"cdylib" => Self::CDyLib,
			"staticlib" => Self::StaticLib,
			"proc-macro" => Self::ProcMacro,
			_ => return None,
		})
	}

	/// The library target kind with the same name.
	pub fn lib_kind(self) -> TargetKind {
		match self {
			Self::Bin => TargetKind::Bin,
			Self::Lib => TargetKind::Lib,
			Self::RLib => TargetKind::RLib,
			Self::DyLib => TargetKind::DyLib,
			Self::CDyLib => TargetKind::CDyLib,
			Self::StaticLib => TargetKind::StaticLib,
			Self::ProcMacro => TargetKind::ProcMacro,
		}
	}
}

impl fmt::Display for CrateType {
	fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
		self.lib_kind().fmt(f)
	}
}

/// The dependency table a declaration sits in.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum DependencyKind {
	Normal,
	Development,
	Build,
}

/// One dependency declaration, with the lock package it resolves to.
#[derive(Clone, Debug)]
pub struct Dependency {
	/// The depended-on package's name.
	pub name: String,
	/// The manifest key, when `package` renames the dependency.
	pub rename: Option<String>,
	pub source: DeclaredSource,
	pub req: VersionReq,
	pub kind: DependencyKind,
	pub target: Option<Platform>,
	pub optional: bool,
	pub uses_default_features: bool,
	pub features: Vec<String>,
	/// The lock package this declaration resolves to. `None` only where the lock may leave a
	/// declaration out: a non-member's dev-dependency or never-enabled optional dependency.
	pub resolved: Option<PackageId>,
}

impl Dependency {
	/// The name features and `dep:` values use: the manifest key.
	pub fn toml_name(&self) -> &str {
		self.rename.as_deref().unwrap_or(&self.name)
	}
}

/// Where a declaration says its package comes from, before `[patch]` applies.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum DeclaredSource {
	/// crates.io or an alternate registry.
	Registry(SourceId),
	Path(PathBuf),
	Git {
		url: String,
		reference: Option<GitReference>,
		/// The locked commit, known up front only for a path dependency inside a git package.
		precise: Option<String>,
	},
}

/// A git dependency's `branch`, `tag`, or `rev`.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum GitReference {
	Branch(String),
	Tag(String),
	Rev(String),
}

impl fmt::Display for GitReference {
	/// The query Cargo writes after a git source's URL.
	fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
		match self {
			Self::Branch(name) => write!(f, "branch={name}"),
			Self::Tag(name) => write!(f, "tag={name}"),
			Self::Rev(name) => write!(f, "rev={name}"),
		}
	}
}

/// Whether a target is a library, including proc macros.
pub fn is_lib(target: &Target) -> bool {
	target.kind.iter().any(|kind| {
		matches!(
			kind,
			TargetKind::Lib
				| TargetKind::RLib
				| TargetKind::DyLib
				| TargetKind::CDyLib
				| TargetKind::StaticLib
				| TargetKind::ProcMacro
		)
	})
}
