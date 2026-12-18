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
	use std::io::{BufRead, ErrorKind, Read, Write};
	use std::process::Stdio;
	use std::sync::mpsc::{self, RecvTimeoutError};
	use std::time::{Duration, Instant};

	const STEP_TIMEOUT: Duration = Duration::from_secs(10);
	const ACCEPT_TIMEOUT: Duration = Duration::from_secs(120);

	let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
	listener.set_nonblocking(true).unwrap();
	let mut child = driver()
		.env("CANCEL_FIXTURE_LISTENER", listener.local_addr().unwrap().to_string())
		.args(["--filter", "inherited_output", "--", "--locked", "--test", "sweep"])
		.stdout(Stdio::piped())
		.stderr(Stdio::piped())
		.spawn()
		.unwrap();
	let (lines, report) = mpsc::channel();
	fn drain<R: Read + Send + 'static>(output: R, lines: mpsc::Sender<String>) {
		std::thread::spawn(move || {
			for line in std::io::BufReader::new(output).lines() {
				let Ok(line) = line else { break };
				if lines.send(line).is_err() {
					break;
				}
			}
		});
	}
	drain(child.stdout.take().unwrap(), lines.clone());
	drain(child.stderr.take().unwrap(), lines.clone());
	drop(lines);

	let mut output = String::new();
	let mut saw_report = false;
	let mut status = None;

	let outcome: Result<(), String> = (|| {
		let accept_deadline = Instant::now() + ACCEPT_TIMEOUT;
		let mut post_report_deadline: Option<Instant> = None;
		let mut report_open = true;
		let mut stream = loop {
			match listener.accept() {
				Ok((stream, _)) => break stream,
				Err(err) if err.kind() == ErrorKind::WouldBlock => {}
				Err(err) => return Err(format!("accept failed: {err}")),
			}
			let now = Instant::now();
			let deadline = post_report_deadline.map_or(accept_deadline, |d| d.min(accept_deadline));
			if now >= deadline {
				return Err("timed out waiting for fixture connection".into());
			}
			let wait = Duration::from_millis(20).min(deadline - now);
			if report_open {
				match report.recv_timeout(wait) {
					Ok(line) => {
						if line.contains("1 successful teardown replays") {
							saw_report = true;
							post_report_deadline.get_or_insert_with(|| Instant::now() + STEP_TIMEOUT);
						}
						output.push_str(&line);
						output.push('\n');
					}
					Err(RecvTimeoutError::Timeout) => {}
					Err(RecvTimeoutError::Disconnected) => {
						if !saw_report {
							return Err("driver exited before fixture connected".into());
						}
						report_open = false;
					}
				}
			} else {
				std::thread::sleep(wait);
			}
			if status.is_none()
				&& let Some(exit) = child.try_wait().map_err(|err| format!("try_wait failed: {err}"))?
			{
				status = Some(exit);
				if !exit.success() {
					return Err(format!("driver failed before fixture connected: {exit}"));
				}
			}
		};

		stream
			.set_nonblocking(false)
			.map_err(|err| format!("set_nonblocking failed: {err}"))?;
		stream
			.set_read_timeout(Some(STEP_TIMEOUT))
			.map_err(|err| format!("set_read_timeout failed: {err}"))?;
		stream
			.set_write_timeout(Some(STEP_TIMEOUT))
			.map_err(|err| format!("set_write_timeout failed: {err}"))?;

		let mut ready = [0];
		stream
			.read_exact(&mut ready)
			.map_err(|err| format!("reading fixture ready byte failed: {err}"))?;
		if ready != [1] {
			return Err(format!("unexpected fixture ready byte: {ready:?}"));
		}

		if !saw_report {
			let report_deadline = Instant::now() + STEP_TIMEOUT;
			loop {
				let Some(rem) = report_deadline.checked_duration_since(Instant::now()) else {
					return Err("timed out waiting for replay report".into());
				};
				match report.recv_timeout(rem) {
					Ok(line) => {
						output.push_str(&line);
						output.push('\n');
						if line.contains("1 successful teardown replays") {
							saw_report = true;
							break;
						}
					}
					Err(RecvTimeoutError::Timeout) => {
						return Err("timed out waiting for replay report".into());
					}
					Err(RecvTimeoutError::Disconnected) => {
						return Err("driver closed output before replay report".into());
					}
				}
			}
		}

		stream
			.write_all(&[1])
			.map_err(|err| format!("writing fixture release byte failed: {err}"))?;
		let mut reply = [0];
		stream
			.read_exact(&mut reply)
			.map_err(|err| format!("reading fixture acknowledgement failed: {err}"))?;
		if reply != [1] {
			return Err(format!("unexpected fixture acknowledgement: {reply:?}"));
		}
		Ok(())
	})();

	// `stream` is dropped above, closing the channel so any waiting fixture exits.
	let status = match status {
		Some(exit) => exit,
		None => {
			let wait_deadline = Instant::now() + STEP_TIMEOUT;
			loop {
				if let Some(exit) = child.try_wait().unwrap() {
					break exit;
				}
				if Instant::now() >= wait_deadline {
					let _ = child.kill();
					break child.wait().unwrap();
				}
				if let Ok(line) = report.recv_timeout(Duration::from_millis(20)) {
					output.push_str(&line);
					output.push('\n');
				}
			}
		}
	};
	while let Ok(line) = report.try_recv() {
		output.push_str(&line);
		output.push('\n');
	}
	assert!(
		outcome.is_ok() && status.success() && saw_report,
		"inherited_output failed (outcome={outcome:?}, status={status}, saw_report={saw_report}):\n{output}"
	);
}
