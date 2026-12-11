//! serde's traits and derives, which rust2-lite recognizes by crate and name.

pub use serde_derive::{Deserialize, Serialize};

pub trait Serialize {}

pub trait Deserialize<'de> {}
