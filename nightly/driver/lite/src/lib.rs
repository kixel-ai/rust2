//! rust2-lite: lint a workspace's crates against rust-lite's compile-CPU rules.
//!
//! The binary is two programs, as the other drivers are. Run directly, it is the CLI: it
//! runs `cargo check` on the workspace with itself as rustc. Run by cargo as that wrapper,
//! it is rustc, which registers the `rust_lite` lint tool and its lints on each selected
//! package's crates and checks them in rustc's own lint pass.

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
