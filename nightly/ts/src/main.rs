//! The rust2-ts launcher: plain Rust that links nothing of rustc's, so it starts without the
//! pinned nightly, and fails with the `rustup` command that installs it, or runs the
//! `rust2-ts-driver` beside it on it.

mod launch;

fn main() -> std::process::ExitCode {
	launch::DRIVER.main()
}
