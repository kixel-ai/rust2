//! Breaks no rule but `--deny-async`'s.

/// Waits on nothing.
pub fn run() {
	let _ = waits();
}

async fn waits() {} //~ async_code
