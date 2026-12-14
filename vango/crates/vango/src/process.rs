//! Run one action's process, streaming its stderr and measuring the CPU time it spent.

use std::{
	io::{BufRead, BufReader, Read},
	process::{Command, ExitStatus, Stdio},
	thread,
	time::Duration,
};

use anyhow::{Context, Result};

use crate::rustc::Invocation;

/// A finished process.
pub struct Finished {
	pub status: ExitStatus,
	pub stdout: Vec<u8>,
	pub stderr: Vec<u8>,
	/// User plus system time of the process and the children it waited for.
	pub cpu_time: Duration,
}

/// Run `invocation`, handing each stderr line to `on_line` as it arrives.
pub fn run(
	invocation: &Invocation,
	jobserver: &jobserver::Client,
	mounts: Option<&vango_cache::Mounts>,
	mut on_line: impl FnMut(&str),
) -> Result<Finished> {
	let mut command = Command::new(&invocation.program);
	for name in invocation.removed {
		command.env_remove(name);
	}
	command
		.args(&invocation.args)
		.envs(&invocation.env)
		.current_dir(&invocation.cwd)
		.stdin(Stdio::null())
		.stdout(Stdio::piped())
		.stderr(Stdio::piped());
	jobserver.configure(&mut command);
	let mut child = match mounts {
		Some(mounts) => mounts.spawn(command, false).map(|(child, _)| child),
		None => command.spawn(),
	}
	.with_context(|| format!("running {}", invocation.program.display()))?;
	let mut stdout = child.stdout.take().expect("piped");
	let stderr = child.stderr.take().expect("piped");
	let reader = thread::spawn(move || {
		let mut bytes = Vec::new();
		stdout.read_to_end(&mut bytes).map(|_| bytes)
	});
	let mut captured = Vec::new();
	for line in BufReader::new(stderr).split(b'\n') {
		let line = line?;
		on_line(&String::from_utf8_lossy(&line));
		captured.extend_from_slice(&line);
		captured.push(b'\n');
	}
	let stdout = reader.join().expect("stdout reader panicked")?;
	let (status, cpu_time) = vango_cache::wait(&mut child).context("waiting for a child process")?;
	Ok(Finished {
		status,
		stdout,
		stderr: captured,
		cpu_time,
	})
}
