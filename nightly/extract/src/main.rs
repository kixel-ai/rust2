//! Only this link carries the compiler rpath, so mbx can cache the library.
#![feature(rustc_private)]
extern crate rustc_driver;
fn main() -> std::process::ExitCode {
	rust2_extract::run(&std::env::args().collect::<Vec<_>>()).unwrap_or_else(|| {
		eprintln!("rust2-extract is an internal compiler helper. Run rust2-ffi.");
		std::process::ExitCode::FAILURE
	})
}
