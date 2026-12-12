use std::{
	fs,
	io::Write,
	path::Path,
	process::{Command, Stdio},
};

use super::{Input, Trace};

/// Linux hosts this crate builds on support seccomp user notification, so a probe that fails is a broken
/// host or tracer, never a reason to skip.
#[test]
fn probe_succeeds() {
	Trace::probe().expect("seccomp user notification is unavailable on this host");
}

fn shell(dir: &Path, script: &str) -> Command {
	let mut command = Command::new("sh");
	command.arg("-c").arg(script).current_dir(dir);
	command
}

#[test]
fn classifies_what_the_tree_touched() {
	let dir = tempfile::tempdir().unwrap();
	let dir = dir.path().canonicalize().unwrap();
	fs::write(dir.join("read"), "read").unwrap();
	fs::create_dir(dir.join("listed")).unwrap();
	fs::write(dir.join("listed/entry"), "").unwrap();
	fs::create_dir(dir.join("probed")).unwrap();
	let (mut child, trace) = Trace::spawn(shell(
		&dir,
		"cat read >/dev/null && ls listed >/dev/null && test -d probed && ! test -e missing \
		 && echo out > written && mkdir made && echo inner > made/inner && cat made/inner >/dev/null \
		 && cat written >/dev/null",
	))
	.unwrap();
	assert!(child.wait().unwrap().success());
	let inputs = trace.finish().unwrap().inputs().unwrap();
	for expected in [
		Input::File(dir.join("read")),
		Input::Listing(dir.join("listed")),
		Input::Directory(dir.join("probed")),
		Input::Absent(dir.join("missing")),
	] {
		assert!(inputs.contains(&expected), "{expected:?} not in {inputs:#?}");
	}
	// What the tree wrote or made is its own output, not an input.
	for own in ["written", "made", "made/inner"] {
		assert!(
			!inputs.iter().any(|input| input.path() == dir.join(own)),
			"{own} in {inputs:#?}"
		);
	}
	// Virtual filesystems are not inputs.
	assert!(
		!inputs.iter().any(|input| input.path().starts_with("/dev")),
		"{inputs:#?}"
	);
}

#[test]
fn waits_for_descendants_that_outlive_the_child() {
	let dir = tempfile::tempdir().unwrap();
	let dir = dir.path().canonicalize().unwrap();
	fs::write(dir.join("late"), "late").unwrap();
	// The background job reads `late` only once this test writes to its stdin, after `sh` has exited.
	let mut command = shell(&dir, "exec 3<&0; (read line <&3; cat late >/dev/null) & exit 0");
	command.stdin(Stdio::piped());
	let (mut child, trace) = Trace::spawn(command).unwrap();
	let mut stdin = child.stdin.take().unwrap();
	assert!(child.wait().unwrap().success());
	stdin.write_all(b"go\n").unwrap();
	drop(stdin);
	let inputs = trace.finish().unwrap().inputs().unwrap();
	assert!(inputs.contains(&Input::File(dir.join("late"))), "{inputs:#?}");
}

#[test]
fn spawn_failure_returns_the_error() {
	let error = Trace::spawn(Command::new("/nonexistent/vango-trace")).err().unwrap();
	assert_eq!(error.kind(), std::io::ErrorKind::NotFound);
}
