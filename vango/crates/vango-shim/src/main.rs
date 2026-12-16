//! Cargo frontend for the shared Vango execution engine.
fn main() -> std::process::ExitCode {
	vango_exec::shim()
}
