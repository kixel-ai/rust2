//! The rust2-ts driver, which the `rust2-ts` launcher runs. Its code lives in the library,
//! whose compile mbx caches.

#![feature(rustc_private)]

// Links the compiler's dylib, which holds the rustc crates the library uses.
extern crate rustc_driver;

fn main() -> std::process::ExitCode {
	rust2_ts::main()
}
