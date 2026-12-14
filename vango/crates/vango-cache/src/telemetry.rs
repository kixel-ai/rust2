//! Attempt-local accounting. No identifiers or build data cross the daemon socket.
use std::{collections::BTreeMap, env, io, path::PathBuf};

use serde::Serialize;

use crate::Source;

/// One logical lookup after probing observations and readable namespaces.
pub enum Lookup<T> {
	Hit(T),
	Miss(Miss),
}

/// Why an action ran locally, ordered by diagnostic priority across probes.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Miss {
	NoObservation,
	InputMismatch,
	ResultUnavailable,
	Busy,
	Corrupt,
	Disabled,
	/// A build script declared no paths and the shim could not trace its reads.
	TraceUnavailable,
}

/// The disposition of one action after all probes and restores.
#[derive(Clone, Copy, Debug)]
pub enum Outcome {
	Hit(Option<Source>),
	Compiled(Option<Miss>),
	Bypassed,
	Failed,
}

/// Counts for one graph or one Cargo wrapper invocation.
#[derive(Default, Serialize)]
pub struct Summary {
	local_hit: u64,
	remote_hit: u64,
	compiled: u64,
	misses: BTreeMap<Miss, u64>,
	bypassed: u64,
	failed: u64,
	pub incomplete: bool,
}

impl Summary {
	/// Is there an attempt directory for this process?
	pub fn enabled() -> bool {
		env::var_os("VANGO_SUMMARY_DIR").is_some_and(|dir| std::path::Path::new(&dir).is_absolute())
	}

	/// Account for a finished action exactly once.
	pub fn record(&mut self, outcome: Outcome) {
		match outcome {
			Outcome::Hit(Some(Source::Local)) => self.local_hit += 1,
			Outcome::Hit(Some(Source::Remote)) => self.remote_hit += 1,
			Outcome::Hit(None) => self.incomplete = true,
			Outcome::Compiled(reason) => {
				self.compiled += 1;
				if let Some(reason) = reason {
					*self.misses.entry(reason).or_default() += 1;
				} else {
					self.incomplete = true;
				}
			}
			Outcome::Bypassed => self.bypassed += 1,
			Outcome::Failed => self.failed += 1,
		}
	}

	/// Publish a complete record in the caller's private attempt directory, if configured.
	pub fn publish(&self) {
		let Some(dir) = env::var_os("VANGO_SUMMARY_DIR")
			.map(PathBuf::from)
			.filter(|p| p.is_absolute())
		else {
			return;
		};
		// Never open a caller-provided file (which could be a pipe), wait for a reader or overwrite a peer.
		let _ = self.write(dir);
	}

	fn write(&self, dir: PathBuf) -> io::Result<()> {
		let mut file = tempfile::Builder::new()
			.prefix("vango-")
			.rand_bytes(16)
			.tempfile_in(dir)?;
		serde_json::to_writer(&mut file, self)?;
		let name = file.path().with_extension("json");
		file.persist_noclobber(name)?;
		Ok(())
	}
}
