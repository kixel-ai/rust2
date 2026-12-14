//! vango-driver: the rustc vango runs on a toolchain that ships `rustc-dev`, so a workspace
//! library compiles once for both its build and its unit tests.
//!
//! vango runs it with the arguments it would give rustc, after a mode:
//!
//! - `lib`: compile a library as rustc would, except that every local item is reachable, so
//!   each private function is an exported symbol and each private generic carries its MIR, and
//!   write `<output stem>.vango` beside the rlib with every struct, enum, and union, and, when
//!   expansion ran `include!` or a macro from a crate besides `std`, `core`, and `alloc`, a hash
//!   of each item of library code as expansion left it.
//! - `splice <file> <line> <column>`: compile just the edited definition at that identifier
//!   over the same library, exporting its original symbol.
//! - `test`: compile the library's unit tests as an overlay over its rlib, named by
//!   `--extern __vango_lib=<rlib>`. The crate keeps its module tree, its test items, its
//!   macros, and its glob imports, imports every other name from the rlib in place of its
//!   definition or import, and sees the rlib's private items as the original crate would. It refuses, exiting nonzero, any crate
//!   whose non-test code could compile differently under `cfg(test)`, and any whose overlay
//!   does not list exactly the tests the original would, or whose library code expands
//!   differently under `cfg(test)` than the hashes the `lib` compile wrote: vango then compiles
//!   `--test` itself.
//!
//! Without a mode it is plain rustc, which answers `-vV` for vango to match it to a toolchain.

#![feature(rustc_private)]

extern crate rustc_abi;
extern crate rustc_ast;
extern crate rustc_ast_pretty;
extern crate rustc_data_structures;
extern crate rustc_driver;
extern crate rustc_errors;
extern crate rustc_expand;
extern crate rustc_hashes;
extern crate rustc_hir;
extern crate rustc_interface;
extern crate rustc_middle;
extern crate rustc_parse;
extern crate rustc_session;
extern crate rustc_span;
extern crate thin_vec;

mod adt;
mod cfg;
mod expansion;
mod library;
mod listing;
mod overlay;
mod privacy;
mod splice;

use std::process::ExitCode;

/// The `--extern` name vango gives the library a unit-test overlay compiles over.
pub const LIB: &str = "__vango_lib";

/// The exit status of a refused overlay, apart from rustc's own failures.
pub const REFUSED: u8 = 3;

pub fn main() -> ExitCode {
	rust2_driver::rustc::init();
	let args: Vec<String> = std::env::args().collect();
	if args.get(1).is_some_and(|mode| mode == "splice") {
		return splice::run(&args);
	}
	let (mode, rest) = match args.get(1).map(String::as_str) {
		Some("lib") => (Mode::Lib, &args[2..]),
		Some("test") => (Mode::Test, &args[2..]),
		_ => (Mode::Rustc, &args[1..]),
	};
	// rustc_driver takes its own program name first.
	let mut rustc = vec![args[0].clone()];
	rustc.extend_from_slice(rest);
	match mode {
		Mode::Rustc => rust2_driver::rustc::session(&rustc, &mut rustc_driver::TimePassesCallbacks::default()),
		Mode::Lib => rust2_driver::rustc::session(&rustc, &mut library::Callbacks::default()),
		Mode::Test => overlay::run(&rustc),
	}
}

enum Mode {
	Rustc,
	Lib,
	Test,
}
