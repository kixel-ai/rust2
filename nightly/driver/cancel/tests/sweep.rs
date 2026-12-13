//! Run the actual Cargo wrapper and libtest replays against an independent workspace.
use std::path::PathBuf;
use std::process::Command;

fn sweep(args: &[&str], cargo: &[&str], success: bool) -> String {
	let root = PathBuf::from(std::env::var_os("CARGO_MANIFEST_DIR").unwrap());
	let output = Command::new(env!("CARGO_BIN_EXE_rust2-cancel"))
		.current_dir(root.join("tests/fixture"))
		.env(
			"CARGO_TARGET_DIR",
			PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("sweep"),
		)
		.args(args)
		.args(["--", "--locked"])
		.args(cargo)
		.output()
		.unwrap();
	let log = format!(
		"{}{}",
		String::from_utf8_lossy(&output.stdout),
		String::from_utf8_lossy(&output.stderr)
	)
	.replace('\\', "/");
	assert_eq!(output.status.success(), success, "{log}");
	log
}

#[test]
fn replay() {
	let log = sweep(&[], &[], false);
	for message in [
		"teardown boundary 0 Yield",
		"tests/sweep.rs:16:27",
		"destructor tripped",
		"cancel boundary 0: Poll::Pending",
		"src/lib.rs:15:4",
		"permit lost",
		"tests/sweep.rs:30:28",
		"partial drain",
		"shorter boundary 0",
		"not reached",
		"aborts boundary 0",
		"local_set boundary 0",
		"two_sites boundary 0 Poll::Pending",
		"two_sites boundary 1 Poll::Pending",
		"runtime_drop boundary 0",
		"setup_then_final boundary 0",
		"boxed_root boundary 0",
		"13 tests, 5 failed",
	] {
		assert!(log.contains(message), "missing {message}: {log}");
	}
	assert!(!log.contains("safe_check boundary"), "{log}");
	assert_eq!(log.matches("nested boundary").count(), 1, "{log}");
	assert_eq!(log.matches("safe boundary").count(), 1, "{log}");
	assert!(
		!log.lines()
			.any(|l| l.starts_with("local_set boundary") && l.contains("Permit")),
		"{log}"
	);
	let log = sweep(&["--exhaustive", "--filter", "safe"], &[], true);
	assert_eq!(log.matches("safe boundary").count(), 3, "{log}");
	let log = sweep(
		&["--exhaustive", "--max-boundaries", "2", "--filter", "safe"],
		&[],
		true,
	);
	assert_eq!(log.matches("safe boundary").count(), 2, "{log}");
}

#[test]
fn unguarded() {
	let log = sweep(&["--filter", "unguarded_"], &["--features", "unguarded"], false);
	for message in [
		"unguarded_value cannot guard the executor call at tests/unguarded.rs:6:",
		// A borrowed root would drop only the borrow.
		"unguarded_borrow cannot guard the executor call at tests/unguarded.rs:17:",
		// Only one branch's final call can be guarded.
		"unguarded_branch cannot guard the executor call at tests/unguarded.rs:2",
		"3 tests, 3 failed",
	] {
		assert!(log.contains(message), "missing {message}: {log}");
	}
	// An unselected unguardable test doesn't block the rest of its package.
	sweep(&["--filter", "safe"], &["--features", "unguarded"], true);
}
