//! rust2-ffi's target-agnostic release tools: the checks on a binding's packages ([`checks`]), the
//! writer of their archives ([`archive`]), and what a release ref holds, read from git alone,
//! `rust2-std`'s freeze ([`freeze`]) and the web std package's ([`web`]).

pub mod archive;
pub mod checks;
pub mod freeze;
pub mod git;
pub mod web;

pub use git::Repo;
#[cfg(test)]
mod scratch;
