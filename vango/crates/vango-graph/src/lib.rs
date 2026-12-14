//! A Cargo workspace read from its manifests and `Cargo.lock` alone, with no Cargo subprocess and
//! no registry cache, and the single-pass manifest linter built on it.

pub mod config;
pub mod discover;
pub mod lint;
pub mod lock;
pub mod manifest;
pub mod package;
pub mod source;
pub mod workspace;
