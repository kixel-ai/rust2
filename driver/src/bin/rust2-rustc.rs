//! rustc, as the drivers name it cargo's for the crates they only compile: no driver's code
//! is linked in, so editing a driver leaves these bytes, which a compiler cache keys every
//! crate by, unchanged.

#![feature(rustc_private)]

extern crate rustc_driver;

fn main() -> std::process::ExitCode {
	rust2_driver::rustc::shim(&std::env::args().collect::<Vec<_>>())
}
