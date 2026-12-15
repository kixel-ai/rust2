//! Stable CLI and generators for rust2-ffi.
mod census;
mod cli;
mod export;
mod glue;
mod lock;
mod reuse;
mod wasm;

use rust2_ir::extract::config::env;
use rust2_ir::{ir, merge};
use std::process::ExitCode;

/// Run the CLI, or answer a single private generator request from the extractor.
pub fn main() -> ExitCode {
	let args: Vec<String> = std::env::args().skip(1).collect();
	if args.is_empty() && std::env::var_os(env::CALLBACK).as_deref() == Some("1".as_ref()) {
		return match export::callback() {
			Ok(()) => ExitCode::SUCCESS,
			Err(err) => {
				eprintln!("{err}");
				ExitCode::FAILURE
			}
		};
	}
	cli::run(&args)
}
