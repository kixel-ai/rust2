//! rust2-ffi: export a crate's `pub` API as a C ABI and header, with no attributes.
//!
//! The binary is two programs, as rust2-ts is. Run directly, it is the CLI: it runs
//! cargo on the configured package with itself as cargo's rustc and the workspace's
//! wrapper. Run by cargo, it is rustc, through rust2-extract, which collects the configured
//! library's API after type checking and hands it to [`export`] to write.

#![feature(rustc_private)]
// `same_file`'s file identity on Windows, which a hard link shares.
#![cfg_attr(windows, feature(windows_by_handle))]

// Links the compiler's dylib, which holds the rustc crates rust2-extract uses, into the unit tests.
extern crate rustc_driver;

mod abi;
mod c;
mod census;
mod cli;
mod cpp;
mod csharp;
mod dart;
mod doc;
mod export;
mod gate;
mod glue;
mod go;
mod js;
mod jsi;
mod kotlin;
mod lock;
mod node;
mod python;
mod reuse;
mod swift;
mod wasm;
mod web;

use std::process::ExitCode;

use rust2_ir::{ir, merge};

/// Runs the CLI, or rustc when cargo runs the binary as its compiler.
pub fn main() -> ExitCode {
	let args: Vec<String> = std::env::args().collect();
	if let Some(code) = rust2_extract::run(&args, &export::Ffi) {
		return code;
	}
	cli::run(&args[1..])
}
