//! Compiling a workspace library's unit tests once, as an overlay over the library itself.
//!
//! Where a `vango-driver` built against the toolchain's own `rustc-dev` is on `PATH`, each
//! eligible library compiles through it, exporting every private item, and its unit tests
//! compile as an overlay crate that links that library instead of compiling it a second time
//! with `--test` (see `nightly/driver/vango`). An overlay the driver refuses or fails falls back
//! to the stock `--test` compile within the same action.

use std::{collections::HashSet, env, path::PathBuf};

use anyhow::{Context, Result};
use vango_cache::Digest;

use crate::{
	cache,
	package::{CrateType, PackageId, Target},
	profile::Profile,
	rustc::Invocation,
	toolchain::Toolchain,
	unit::{Graph, Mode, Unit},
	workspace::Workspace,
};

/// The extern name an overlay links its library as, which the driver reads.
pub const LIB: &str = "__vango_lib";

/// The `vango-driver` for the build's toolchain.
#[derive(Debug)]
pub struct Driver {
	pub program: PathBuf,
	/// The driver binary's contents, which key every action it runs.
	pub digest: Digest,
}

/// Which of the driver's modes compiles a unit.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Overlay {
	/// A library, exporting every private item for its overlay.
	Lib,
	/// A library's unit tests, over that library.
	Test,
}

impl Driver {
	/// The `vango-driver` on `PATH` whose `-vV` matches the toolchain's `rustc -vV`, as only a
	/// driver built against this exact compiler can load its `rustc-dev` libraries. A workspace
	/// wrapper such as `clippy-driver` runs instead of rustc for workspace members, so then
	/// there is none: its lints stay enforced on the stock compiles.
	pub fn find(toolchain: &Toolchain) -> Result<Option<Self>> {
		if toolchain.lint_driver.is_some() {
			return Ok(None);
		}
		let Some(program) = on_path(&toolchain.host.exe("vango-driver")) else {
			return Ok(None);
		};
		let output = std::process::Command::new(&program)
			.arg("-vV")
			.output()
			.with_context(|| format!("running {} -vV", program.display()))?;
		if !output.status.success() || output.stdout != toolchain.version.as_bytes() {
			return Ok(None);
		}
		let digest = cache::file_digest(&program).with_context(|| format!("hashing {}", program.display()))?;
		Ok(Some(Self { program, digest }))
	}

	/// `invocation` run by the driver in `overlay`'s mode.
	pub fn wrap(&self, overlay: Overlay, invocation: &Invocation) -> Invocation {
		let mode = match overlay {
			Overlay::Lib => "lib",
			Overlay::Test => "test",
		};
		let mut args = Vec::with_capacity(invocation.args.len() + 1);
		args.push(mode.to_owned());
		args.extend_from_slice(&invocation.args);
		Invocation {
			program: self.program.clone(),
			args,
			..invocation.clone()
		}
	}
}

impl Overlay {
	/// The action kind that keys a unit the driver compiles apart from a stock compile.
	pub fn kind(self) -> &'static str {
		match self {
			Overlay::Lib => "vango-driver-lib",
			Overlay::Test => "vango-driver-test",
		}
	}
}

pub(crate) fn on_path(name: &str) -> Option<PathBuf> {
	env::split_paths(&env::var_os("PATH")?)
		.map(|dir| dir.join(name))
		.find(|path| path.is_file())
		// Compiles run from the workspace root, where a relative `PATH` entry names another directory.
		.and_then(|path| std::path::absolute(path).ok())
}

/// Whether the package's `lib` compiles through the driver and its unit tests over it: a
/// workspace member's plain Rust library with libtest unit tests, unoptimized, since exporting
/// every private item would keep an optimized library from internalizing them.
pub fn eligible(workspace: &Workspace, package: &PackageId, lib: &Target, profile: &Profile) -> bool {
	workspace.is_member(package)
		&& lib.test
		&& lib.harness
		&& !lib.crate_types.is_empty()
		&& lib
			.crate_types
			.iter()
			.all(|t| matches!(t, CrateType::Lib | CrateType::RLib))
		&& profile.opt_level == "0"
}

/// The packages whose lib's unit tests should compile as an overlay: those whose eligible lib
/// the graph also builds with the same features and profile, as for its integration tests,
/// binaries, doctests, or dependents. A lib only its unit tests need keeps the single stock
/// `--test` compile, which codegens only what the tests reach.
pub fn overlays(workspace: &Workspace, graph: &Graph) -> HashSet<PackageId> {
	graph
		.units
		.iter()
		.filter(|test| {
			test.mode == Mode::Test
				&& test.is_lib()
				&& eligible(workspace, &test.package, &test.target, &test.profile)
				&& graph.units.iter().any(|lib| {
					lib.mode == Mode::Build
						&& lib.package == test.package
						&& lib.target == test.target
						&& lib.features == test.features
						&& lib.profile == test.profile
						&& lib.kind == test.kind
				})
		})
		.map(|test| test.package.clone())
		.collect()
}

/// The driver mode that compiles `unit`, if any.
pub fn overlay(workspace: &Workspace, unit: &Unit) -> Option<Overlay> {
	if !unit.is_lib() || !eligible(workspace, &unit.package, &unit.target, &unit.profile) {
		return None;
	}
	match unit.mode {
		Mode::Build => Some(Overlay::Lib),
		Mode::Test if unit.deps.iter().any(|d| d.extern_name.as_deref() == Some(LIB)) => Some(Overlay::Test),
		_ => None,
	}
}

/// Only the successful test overlay writes this marker, covered by the stamp and cache.
/// A stock fallback otherwise has the same dependency edge and action key.
pub fn shared(files: &[PathBuf]) -> bool {
	files
		.iter()
		.any(|file| file.extension().is_some_and(|ext| ext == "vango"))
}

/// The stock `--test` compile an overlay falls back to: the same arguments without the library.
pub fn stock(invocation: &Invocation) -> Invocation {
	let prefix = format!("{LIB}=");
	let mut args = Vec::with_capacity(invocation.args.len());
	let mut iter = invocation.args.iter().peekable();
	while let Some(arg) = iter.next() {
		if arg == "--extern" && iter.peek().is_some_and(|value| value.starts_with(&prefix)) {
			iter.next();
			continue;
		}
		args.push(arg.clone());
	}
	Invocation {
		args,
		..invocation.clone()
	}
}

/// Why the driver ended an overlay: its refusal, or the first error the overlay's compile reported.
pub fn reason(stderr: &[u8]) -> String {
	#[derive(serde::Deserialize)]
	struct Diagnostic {
		level: String,
		message: String,
	}
	let text = String::from_utf8_lossy(stderr);
	let refusal = text.lines().rev().find(|line| line.starts_with("vango-driver: "));
	let error = || {
		text.lines()
			.filter_map(|line| serde_json::from_str::<Diagnostic>(line).ok())
			.find(|diagnostic| diagnostic.level == "error")
			.map(|diagnostic| format!("error: {}", diagnostic.message))
	};
	refusal
		.map(str::to_owned)
		.or_else(error)
		.unwrap_or_else(|| "the driver failed".to_owned())
}
