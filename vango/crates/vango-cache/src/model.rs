use std::{collections::BTreeMap, io, path::PathBuf, time::Duration};

use serde::{Deserialize, Serialize};

use crate::{Digest, Error, Result};

pub(crate) const INLINE: u64 = 128 * 1024;
pub(crate) const FRAME: usize = 1024 * 1024;
pub(crate) const RECENT_SETS: u32 = 4;

/// Visibility and trust boundary for an action or an input observation.
#[derive(Clone, Copy, Debug, Deserialize, Eq, Hash, Ord, PartialEq, PartialOrd, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum Namespace {
	Local,
	Agent,
	Public,
	Private,
	ReleasePublic,
	ReleasePrivate,
}

impl Namespace {
	pub(crate) fn remote(self) -> bool {
		self != Self::Agent
	}

	/// The name used in remote paths, object keys, and grant files.
	pub fn as_str(self) -> &'static str {
		match self {
			Self::Local => "local",
			Self::Agent => "agent",
			Self::Public => "public",
			Self::Private => "private",
			Self::ReleasePublic => "release-public",
			Self::ReleasePrivate => "release-private",
		}
	}
}

impl std::str::FromStr for Namespace {
	type Err = Error;

	fn from_str(name: &str) -> Result<Self> {
		[
			Self::Local,
			Self::Agent,
			Self::Public,
			Self::Private,
			Self::ReleasePublic,
			Self::ReleasePrivate,
		]
		.into_iter()
		.find(|namespace| namespace.as_str() == name)
		.ok_or(Error::Invalid("unknown namespace"))
	}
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
				Err(error) if matches!(error.kind(), io::ErrorKind::NotFound | io::ErrorKind::PermissionDenied) => {
					return Ok(false);
				}
				Err(error) => return Err(error),
			}
		}
		Ok(true)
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

/// The producer's Unix permission bits for an output, restored exactly. Windows restores ignore them.
#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(try_from = "u32", into = "u32")]
pub struct Mode(u32);

impl Mode {
	/// `0o444`, the sealed blob mode and the only mode a restore may hardlink.
	pub const READ_ONLY: Self = Self(0o444);
	/// `0o644`.
	pub const WRITABLE: Self = Self(0o644);
	/// `0o755`.
	pub const EXECUTABLE: Self = Self(0o755);

	/// Accept permission bits without file type, setuid, setgid, or sticky bits.
	pub fn new(bits: u32) -> Result<Self> {
		if bits & !0o777 != 0 {
			return Err(Error::Invalid("output mode must be permission bits"));
		}
		Ok(Self(bits))
	}

	/// The permission bits.
	pub fn bits(self) -> u32 {
		self.0
	}
}

impl TryFrom<u32> for Mode {
	type Error = Error;

	fn try_from(bits: u32) -> Result<Self> {
		Self::new(bits)
	}
}

impl From<Mode> for u32 {
	fn from(mode: Mode) -> Self {
		mode.0
	}
}

/// A payload supplied inline or read from a producer-owned file.
#[derive(Debug)]
pub enum Payload {
	/// Bytes restored with the given mode.
	Bytes { data: Vec<u8>, mode: Mode },
	/// A regular file whose permission bits become the output's mode.
	File(PathBuf),
}

/// One output offered by the producer.
#[derive(Debug)]
pub struct Output {
	pub artifact: Artifact,
	pub payload: Payload,
}

/// A completed action and its user plus system compile CPU time.
#[derive(Debug)]
pub struct Submission {
	/// Keep this result and its observations in the daemon's local-only scope.
	pub local_only: bool,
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

/// An output's logical name, producer mode, and length.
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

/// The source of an action served by a daemon.
#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub enum Source {
	Local,
	Remote,
}

/// A constant-size snapshot of one daemon's cumulative counters.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct Counters {
	pub reset_id: String,
	pub local_hits: u64,
	pub local_misses: u64,
	pub remote_hits: u64,
	pub compile_cpu_ns_saved: u64,
	pub damaged_blobs: u64,
}

/// Cache counters since the daemon opened its store. `damaged_blobs` counts referenced blobs found damaged,
/// each of which invalidated every action using it.
#[derive(Clone, Copy, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
pub struct Stats {
	pub local_hits: u64,
	pub local_misses: u64,
	pub remote_hits: u64,
	pub compile_cpu_ns_saved: u64,
	pub damaged_blobs: u64,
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

/// The daemon's state, as `vangod status --json` reports it.
#[derive(Clone, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
pub struct Status {
	/// The configured remote cache, if any.
	pub remote: Option<RemoteStatus>,
}

/// The remote cache's reachability and upload queue.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct RemoteStatus {
	pub backend: Backend,
	pub health: Health,
	/// Uploads queued or in flight.
	pub queued: u64,
	pub uploads: Uploads,
}

/// A remote cache backend.
#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum Backend {
	/// Another `vangod` serving its store over HTTP/2.
	Hub,
	/// An immutable S3-compatible bucket, such as AWS S3, Cloudflare R2, or Backblaze B2.
	S3,
}

/// Whether the daemon currently sends requests to its remote.
#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum Health {
	Healthy,
	/// The remote asked clients to slow down (HTTP 429 or 503), so lookups miss until it recovers.
	Throttled,
	/// A connection failed. Lookups miss and uploads fail until a background probe reconnects.
	Unreachable,
}

/// Remote upload outcomes since the daemon started.
#[derive(Clone, Copy, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
pub struct Uploads {
	/// Actions the remote stored.
	pub stored: u64,
	/// Actions the remote already had.
	pub present: u64,
	/// Actions in namespaces the remote credential cannot write.
	pub denied: u64,
	/// Actions that could not be uploaded, such as while the remote was unreachable.
	pub failed: u64,
}
