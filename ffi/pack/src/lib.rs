//! rust2-ffi's target-agnostic release checks, which read what a release ref holds from git
//! alone: `rust2-std`'s freeze ([`freeze`]) and the web std package's ([`web`]).

pub mod archive;
pub mod checks;
pub mod freeze;
pub mod git;
pub mod web;
pub mod web_pack;

pub use git::Repo;
#[cfg(test)]
mod scratch;
