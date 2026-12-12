//! The vango-driver binary. Its code lives in the library: only this link carries the build
//! script's rpath.

#![feature(rustc_private)]

// Links the compiler's dylib, which holds the rustc crates the library uses.
extern crate rustc_driver;

fn main() -> std::process::ExitCode {
	vango_driver::main()
}
