//! A model check's pass, replayed while its test binary is the one it passed in.
//!
//! Loom explores the same interleavings each run of the same binary, so a model's verdict is
//! a function of the binary's bytes and the variables that steer it. An edit elsewhere, such
//! as to a backend, which leaves these binaries as they were, then waits on none of them.

use std::hash::{DefaultHasher, Hasher};
use std::path::PathBuf;

/// `None` once this test passed in a binary of these bytes, steered the same, so the test
/// returns at once; else a guard that records its pass as it drops, unless it panics.
pub fn needed() -> Option<Pass> {
	let name = std::thread::current()
		.name()
		.expect("libtest names each test's thread")
		.to_string();
	let exe = std::env::current_exe().unwrap();
	let mut hasher = DefaultHasher::new();
	hasher.write(&std::fs::read(&exe).unwrap_or_else(|err| panic!("reading {}: {err}", exe.display())));
	// loom's settings.
	let mut env: Vec<_> = std::env::vars().filter(|(var, _)| var.starts_with("LOOM_")).collect();
	env.sort();
	let key = format!("{:016x} {env:?}", hasher.finish());
	let binary = exe.file_name().unwrap().to_string_lossy();
	let binary = binary.split_once('-').map_or(&*binary, |(stem, _)| stem);
	// A model `rt::flaws_are_caught` runs with a flaw is another check than the model's own,
	// and runs beside the others with flaws of their own.
	let name = match std::env::var("RT_FLAW") {
		Ok(flaw) => format!("{name}-{flaw}"),
		Err(_) => name,
	};
	let stamp = PathBuf::from(env!("CARGO_TARGET_TMPDIR"))
		.join("verdicts")
		.join(binary)
		.join(name.replace("::", "-"));
	if std::fs::read_to_string(&stamp).is_ok_and(|passed| passed == key) {
		return None;
	}
	// No stamp outlives a run that fails.
	let _ = std::fs::remove_file(&stamp);
	Some(Pass { stamp, key })
}

/// A test still to pass, which records its pass as it drops.
pub struct Pass {
	stamp: PathBuf,
	key: String,
}

impl Drop for Pass {
	fn drop(&mut self) {
		if std::thread::panicking() {
			return;
		}
		std::fs::create_dir_all(self.stamp.parent().unwrap()).unwrap();
		// Whole or not at all: another process of this binary may be reading it.
		let partial = self.stamp.with_extension(format!("{}.partial", std::process::id()));
		std::fs::write(&partial, &self.key).unwrap();
		std::fs::rename(&partial, &self.stamp).unwrap();
	}
}
