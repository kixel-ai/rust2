//! Lint selected workspace crates with `cargo check` or profile their monomorphizations
//! with `cargo build`. Cargo invokes this same binary as its rustc workspace wrapper.

#![feature(rustc_private)]

extern crate rustc_ast;
extern crate rustc_driver;
extern crate rustc_errors;
extern crate rustc_hir;
extern crate rustc_interface;
extern crate rustc_lint;
extern crate rustc_middle;
extern crate rustc_session;
extern crate rustc_span;
extern crate rustc_structures;

mod cli;
mod job;
mod profile;
mod rules;

use std::process::ExitCode;

/// Run the CLI, or rustc when cargo runs this binary as its wrapper.
pub fn main() -> ExitCode {
	let args: Vec<String> = std::env::args().collect();
	if let Some(invocation) = rust2_driver::rustc::Invocation::detect(&args) {
		return job::run(invocation, args);
	}
	cli::run(&args[1..])
}
