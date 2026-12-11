//! The rust2-lean binary. Its code lives in the library, whose compile mbx caches: only
//! this link carries the build script's rpath, which mbx leaves uncached.

#![feature(rustc_private)]

// Links the compiler's dylib, which holds the rustc crates the library uses.
extern crate rustc_driver;

fn main() -> std::process::ExitCode {
	rust2_lean::main()
}
