//! Persistent, namespace-scoped caching for build actions.

pub mod cache;
mod client;
mod daemon;
mod depfile;
mod diagnostic;
mod ipc;
mod model;
mod mounts;
mod process;
mod protocol;
mod remote;
mod restore;
mod seed;
mod store;
pub mod telemetry;
mod timed;
mod tool;
mod trace;

use std::io;

pub use blake3::{Hash as Digest, Hasher};
pub use client::{CacheHit, Claim, Client, Commit, InputSearch, Producer, Waiter};
pub use daemon::hub::{Grants, Hub, HubTls, Oidc};
pub use daemon::{CONNECTIONS_PER_SOCKET, Config, Daemon};
pub use depfile::{Depfile, DepfileError, Escaping};
pub use diagnostic::{DiagnosticOutcome, DiagnosticPolicy};
pub use ipc::Endpoint;
#[cfg(target_os = "linux")]
pub use ipc::{Role, SystemSocket};
pub use model::{
	ActionResult, Artifact, Backend, CachedOutput, CommitOutcome, Counters, Gc, Health, InputSet, Mode, Namespace,
	Observation, Output, Payload, RemoteStatus, Source, Stats, Status, Submission, Uploads,
};
pub use mounts::Mounts;
pub use process::{Child, wait};
pub use remote::Remote;
pub use restore::RestoreMethod;
pub use seed::Seed;
pub use timed::{Capture, TestTrace, Timed, timed};
pub use tool::{default_linker, which_in};
pub use trace::{Input, Reads, Trace};

/// Whether a linker driver reads `name` in a way that can change what it links: search and rpath
/// variables and Nix's wrapper settings. Both build tools key a linking action on these, as written,
/// beside the resolved linker's content, rather than on `PATH`, which differs by host and checkout.
pub fn linker_var(name: &str) -> bool {
	const LINKER: &[&str] = &[
		"LIBRARY_PATH",
		"LD_RUN_PATH",
		"COMPILER_PATH",
		"GCC_EXEC_PREFIX",
		"LIB",
		"LIBPATH",
		"LINK",
		"_LINK_",
		"ZERO_AR_DATE",
	];
	LINKER.contains(&name) || nix_var(name)
}

/// Whether `name` is a Nix compiler or linker wrapper setting that changes what the wrapper runs or passes.
pub fn nix_var(name: &str) -> bool {
	const NIX: &[&str] = &["FLAGS", "HARDENING", "RPATH", "WRAPPER", "BINTOOLS", "_CC"];
	name.starts_with("NIX_") && NIX.iter().any(|part| name.contains(part))
}

/// A transport, store, or request failure.
#[derive(Debug, thiserror::Error)]
pub enum Error {
	#[error(transparent)]
	Io(#[from] io::Error),
	#[error(transparent)]
	Database(#[from] rusqlite::Error),
	#[error(transparent)]
	Json(#[from] serde_json::Error),
	#[error("invalid cache request: {0}")]
	Invalid(&'static str),
	#[error("cache request refused: {0}")]
	Refused(String),
	/// The daemon's store work pool, or the socket's buffers, staging share, claim cap, or upload cap, is
	/// full. A lookup compiles locally, and a refused upload is not cached.
	#[error("cache daemon is busy")]
	Busy,
	/// An upload referenced a blob by digest that its namespace does not hold. Resend it whole.
	#[error("cache upload omitted a blob its namespace lacks")]
	Omitted,
	#[error("cache invariant failed: {0}")]
	Corrupt(&'static str),
	#[error("cache worker failed: {0}")]
	Worker(#[from] tokio::task::JoinError),
}

/// The outcome of a cache operation.
pub type Result<T> = std::result::Result<T, Error>;
