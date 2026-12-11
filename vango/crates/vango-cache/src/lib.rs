//! Persistent, namespace-scoped caching for build actions.

mod client;
mod daemon;
mod diagnostic;
mod ipc;
mod model;
mod protocol;
mod restore;
mod store;

use std::io;

pub use blake3::{Hash as Digest, Hasher};
pub use client::{CacheHit, Claim, Client, Producer, Waiter};
pub use daemon::{Config, Daemon};
pub use diagnostic::{DiagnosticOutcome, DiagnosticPolicy};
pub use ipc::Endpoint;
#[cfg(target_os = "linux")]
pub use ipc::{Role, SystemSocket};
pub use model::{
	ActionResult, Artifact, CachedOutput, CommitOutcome, Gc, InputSet, Mode, Namespace, Observation, Output, Payload,
	Stats, Submission,
};
pub use restore::RestoreMethod;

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
	/// The daemon's store work pool, its staging budget, or the socket's buffer or claim budget is full.
	/// Compile locally.
	#[error("cache daemon is busy")]
	Busy,
	#[error("cache invariant failed: {0}")]
	Corrupt(&'static str),
	#[error("cache worker failed: {0}")]
	Worker(#[from] tokio::task::JoinError),
}

/// The outcome of a cache operation.
pub type Result<T> = std::result::Result<T, Error>;
