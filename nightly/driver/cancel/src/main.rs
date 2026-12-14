//! Run tests, or instrument them when Cargo invokes us as rustc.
#![feature(rustc_private)]

extern crate rustc_ast;
extern crate rustc_attr_ir;
extern crate rustc_driver;
extern crate rustc_hir;
extern crate rustc_interface;
extern crate rustc_middle;
extern crate rustc_session;
extern crate rustc_span;

mod cli;
mod instrument;

use std::path::Path;
use std::process::ExitCode;

fn main() -> ExitCode {
	let mut args: Vec<_> = std::env::args().collect();
	if let Some(invocation) = rust2_driver::rustc::Invocation::detect(&args) {
		// A registry crate can depend on an instrumented workspace member via
		// Cargo's [patch]. It needs the runtime to load that member's metadata
		// even though it bypasses the workspace instrumentation callback.
		if let Some(runtime) = std::env::var_os(instrument::KEY)
			&& args.iter().any(|arg| arg == "--target" || arg.starts_with('@'))
		{
			let dir = Path::new(&runtime).parent().expect("runtime directory");
			args.push(format!("-Ldependency={}", dir.display()));
		}
		return invocation.run("rust2-cancel", args, instrument::job);
	}
	match cli::run(&args[1..]) {
		Ok(()) => ExitCode::SUCCESS,
		Err(error) => {
			eprintln!("rust2-cancel: {error}");
			ExitCode::FAILURE
		}
	}
}
