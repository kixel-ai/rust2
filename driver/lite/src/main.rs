//! rust2-lite's entry point, which links the compiler and runs the library.

#![feature(rustc_private)]

extern crate rustc_driver;

fn main() -> std::process::ExitCode {
	rust2_lite::main()
}
