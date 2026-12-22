//! Private handoff between the stable generators and their compiler helper.
use crate::{Cargo, Diagnostic, Names, Target, facts::Proofs, ir::Api, report::Report};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
pub mod config;
pub mod wasm;
/// Target flags for leaf analysis.
pub mod leaf {
	/// The flags each crate compiled for an export's target adds to rustc's, after the
	/// consumer's: all of its MIR, which `cargo check` encodes none of; an assertion at every
	/// arithmetic overflow, whatever the profile picks; and the MIR optimized as a dev build's
	/// is, whatever the profile's opt level. A build script cannot see whether a build checks
	/// overflow, so the glue's cannot compare it with the check's; a body proven with every
	/// assertion is proven without any too, since an assertion is no leaf. An optimization keeps
	/// what a body does, so the proof holds of the bodies a release build optimizes further, and
	/// the release profile's MIR inlining, measured on moq's stand-in, would add 13% to the
	/// export's CPU time and 17% to its peak memory for no leaf more. The MIR itself costs it
	/// about 9% and 5% (`bench/ffi/README.md`'s "The export's build cost").
	pub const FLAGS: [&str; 3] = ["-Zalways-encode-mir", "-Coverflow-checks=on", "-Zmir-opt-level=1"];
}
/// What cargo passes the crates of one target, as its query of that target shows it.
#[derive(Clone, serde::Serialize, serde::Deserialize)]
pub struct Recorded {
	/// The rustc cargo resolved, which the glue builds with.
	pub rustc: PathBuf,
	/// The consumer's rustflags for the target, from wherever cargo read them.
	pub flags: Vec<String>,
}

impl Recorded {
	/// The file in `dir` the wrapper writes into.
	pub fn path(dir: &Path) -> PathBuf {
		dir.join("target.json")
	}
}

/// One invocation, in a private directory owned by the CLI.
#[derive(Serialize, Deserialize)]
pub struct CallbackContext {
	pub ffi_exe: PathBuf,
	pub extract_exe: PathBuf,
	pub mode: Mode,
}

/// Staging uses no callback.
#[derive(Serialize, Deserialize)]
pub enum Mode {
	Census {
		dir: PathBuf,
	},
	Export {
		out: PathBuf,
		reuse: PathBuf,
		baseline: Option<PathBuf>,
		/// Whether the baseline is the package's own committed one, whose facts must hold too.
		committed: bool,
		defaults: Vec<PathBuf>,
		imports: Vec<PathBuf>,
		patch: String,
	},
}

/// The child owns strings that are static in the collector.
pub type ReportDto = Report<String>;

/// A resolved baseline or the read failure to report in diagnostic order.
pub type Baseline = (PathBuf, Result<Target, String>);

/// Borrow the live compiler data when sending and own it in the child.
#[derive(Serialize, Deserialize)]
pub enum CallbackRequest<T = Target, R = ReportDto> {
	Export {
		target: T,
		cargo: Cargo,
		baseline: Option<Box<Baseline>>,
		/// By target, what its check proved, to compare with a committed baseline.
		proofs: BTreeMap<String, Proofs>,
		has_errors: bool,
	},
	Census {
		api: Api,
		report: R,
		lib: String,
		locations: BTreeMap<u32, String>,
	},
}

/// The only changes generation makes to the API.
#[derive(Serialize, Deserialize)]
pub struct ApiStamp {
	pub rules: u32,
	pub names: Names,
}

/// The compiler emits the diagnostics and commits the final API or census.
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub enum CallbackReply {
	Export {
		diagnostics: Vec<Diagnostic>,
		write_api: Option<ApiStamp>,
		error: Option<String>,
	},
	Census {
		text: String,
	},
}
