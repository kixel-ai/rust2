//! Run the actual Cargo wrapper and libtest replays against an independent workspace.
use std::path::PathBuf;
use std::process::Command;

fn driver() -> Command {
	let root = PathBuf::from(std::env::var_os("CARGO_MANIFEST_DIR").unwrap());
	let mut driver = Command::new(env!("CARGO_BIN_EXE_rust2-cancel"));
	driver.current_dir(root.join("tests/fixture")).env(
		"CARGO_TARGET_DIR",
		PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("sweep"),
	);
	driver
}

fn sweep(args: &[&str], cargo: &[&str], success: bool) -> String {
	let output = driver()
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
		"calls_test boundary 0",
		"build_env boundary 0",
		"script_named_target boundary 0",
		"helper_named_target boundary 0",
		"19 tests, 6 failed",
	] {
		assert!(log.contains(message), "missing {message}: {log}");
	}
	assert!(
		log.lines()
			.any(|l| l.starts_with("second_poll boundary 1 ") && l.contains("teardown failed")),
		"{log}"
	);
	assert!(!log.contains("safe_check boundary"), "{log}");
	assert_eq!(log.matches("calls_test boundary").count(), 1, "{log}");
	assert_eq!(log.matches("nested boundary").count(), 1, "{log}");
	assert_eq!(log.matches("safe boundary").count(), 64, "{log}");
	assert!(
		!log.lines()
			.any(|l| l.starts_with("local_set boundary") && l.contains("Permit")),
		"{log}"
	);
	let log = sweep(&["--first-only", "--filter", "second_poll"], &[], true);
	assert!(log.contains("1 successful teardown replays"), "{log}");
	let log = sweep(&["--max-boundaries", "2", "--filter", "safe"], &[], true);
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
		"unguarded_boxed_borrow cannot guard the executor call",
		"4 tests, 4 failed",
	] {
		assert!(log.contains(message), "missing {message}: {log}");
	}
	// An unselected unguardable test doesn't block the rest of its package.
	sweep(&["--filter", "safe"], &["--features", "unguarded"], true);
}

#[test]
fn inherited_output() {
	use std::io::{Read, Write};
	let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
	let output = driver()
		.env("CANCEL_FIXTURE_LISTENER", listener.local_addr().unwrap().to_string())
		.args(["--filter", "inherited_output", "--", "--locked", "--test", "sweep"])
		.output()
		.unwrap();
	assert!(output.status.success(), "{output:?}");
	assert!(
		String::from_utf8_lossy(&output.stdout).contains("1 successful teardown replays"),
		"{output:?}"
	);
	let (mut stream, _) = listener.accept().unwrap();
	stream.write_all(&[1]).unwrap();
	let mut reply = [0];
	stream.read_exact(&mut reply).unwrap();
	assert_eq!(reply, [1]);
}
