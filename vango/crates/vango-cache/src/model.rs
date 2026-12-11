use std::{collections::BTreeMap, io, path::PathBuf, time::Duration};

use serde::{Deserialize, Serialize};

use crate::{Digest, Error, Result};

pub(crate) const INLINE: u64 = 128 * 1024;
pub(crate) const FRAME: usize = 1024 * 1024;
pub(crate) const INPUT_SET: usize = 4 * 1024;
pub(crate) const RECENT_SETS: u32 = 4;

/// Visibility and trust boundary for an action or an input observation.
#[derive(Clone, Copy, Debug, Deserialize, Eq, Hash, PartialEq, Serialize)]
pub enum Namespace {
	Local,
	Agent,
	Public,
	Private,
	ReleasePublic,
	ReleasePrivate,
}

/// Client-side names and digests of inputs observed during a build.
#[derive(Clone, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
#[serde(transparent)]
pub struct InputSet(pub BTreeMap<String, Digest>);

impl InputSet {
	/// Rehash each observation using the caller's worktree and input naming rules.
	pub fn matches(&self, mut digest: impl FnMut(&str) -> io::Result<Digest>) -> io::Result<bool> {
		for (name, expected) in &self.0 {
			match digest(name) {
				Ok(actual) if actual == *expected => {}
				Ok(_) => return Ok(false),
				Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(false),
				Err(error) => return Err(error),
			}
		}
		Ok(true)
	}

	pub(crate) fn encode(&self) -> Result<Vec<u8>> {
		let encoded = serde_json::to_vec(self)?;
		if encoded.len() > INPUT_SET {
			return Err(Error::Invalid("input observation exceeds 4 KiB"));
		}
		Ok(encoded)
	}
}

/// The pre-discovery invocation key and the inputs actually used by an action.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct Observation {
	pub invocation: Digest,
	pub inputs: InputSet,
}

/// A logical output name. The client maps file names to its own destinations.
#[derive(Clone, Debug, Deserialize, Eq, Ord, PartialEq, PartialOrd, Serialize)]
pub enum Artifact {
	File(String),
	Stdout,
	Stderr,
	Diagnostics,
	BuildDirectives,
}

/// File permissions and whether the producer permits hardlink restores.
#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub enum Mode {
	Immutable,
	Writable,
	Executable,
}

/// A payload supplied inline or read from a producer-owned file.
#[derive(Debug)]
pub enum Payload {
	Bytes(Vec<u8>),
	File(PathBuf),
}

/// One output offered by the producer.
#[derive(Debug)]
pub struct Output {
	pub artifact: Artifact,
	pub mode: Mode,
	pub payload: Payload,
}

/// A completed action and its user plus system compile CPU time.
#[derive(Debug)]
pub struct Submission {
	pub key: Digest,
	pub observation: Option<Observation>,
	pub cpu_time: Duration,
	pub outputs: Vec<Output>,
}

/// The visible output metadata on a cache hit.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct ActionResult {
	pub key: Digest,
	pub observation: Option<Observation>,
	pub cpu_time: Duration,
	pub outputs: Vec<CachedOutput>,
}

/// An output's logical name, permissions, and length.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct CachedOutput {
	pub artifact: Artifact,
	pub mode: Mode,
	pub size: u64,
}

/// Whether the submitted action became the stored result.
#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub enum CommitOutcome {
	Stored,
	AlreadyPresent,
}

/// Cache counters since the daemon opened its store.
#[derive(Clone, Copy, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
pub struct Stats {
	pub local_hits: u64,
	pub local_misses: u64,
	pub remote_hits: u64,
	pub compile_cpu_ns_saved: u64,
	pub actions: u64,
	pub blobs: u64,
	pub bytes: u64,
}

/// Counts from an LRU collection pass.
#[derive(Clone, Copy, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
pub struct Gc {
	pub actions_removed: u64,
	pub blobs_removed: u64,
	pub bytes_remaining: u64,
}
