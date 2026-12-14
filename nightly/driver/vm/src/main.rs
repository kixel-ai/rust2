#![feature(rustc_private)]
#![forbid(unsafe_code)]

extern crate rustc_driver;

fn main() -> std::process::ExitCode {
	rust2_vm::main()
}
