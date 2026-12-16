//! Run one action's process, streaming its stderr and measuring the CPU time it spent.

use std::{
	io::{BufRead, BufReader},
	process::{Command, ExitStatus, Stdio},
	time::Duration,
};

use anyhow::{Context, Result};

use crate::rustc::Invocation;
use vango_cache::{Reads, Trace};

/// Select tracing once for the whole graph, including the invocation keys.
pub fn traced() -> bool {
	static TRACED: std::sync::LazyLock<bool> = std::sync::LazyLock::new(|| Trace::probe().is_ok());
	*TRACED
}

/// A finished process.
pub struct Finished {
	pub reads: Option<std::io::Result<Reads>>,
	pub status: ExitStatus,
	pub stderr: Vec<u8>,
	/// User plus system time of the process and the children it waited for.
	pub cpu_time: Duration,
}

/// Run `invocation`, handing each stderr line to `on_line` as it arrives.
pub fn run(
	invocation: &Invocation,
	jobserver: &jobserver::Client,
	mounts: Option<&vango_cache::Mounts>,
	on_line: impl FnMut(&str),
) -> Result<Finished> {
	execute(invocation, jobserver, mounts, traced(), on_line)
}

/// A separately scheduled linker uses its own depfile.
pub fn plain(invocation: &Invocation, jobserver: &jobserver::Client, on_line: impl FnMut(&str)) -> Result<Finished> {
	execute(invocation, jobserver, None, false, on_line)
}

fn execute(
	invocation: &Invocation,
	jobserver: &jobserver::Client,
	mounts: Option<&vango_cache::Mounts>,
	trace: bool,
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
		.stdout(Stdio::null())
		.stderr(Stdio::piped());
	jobserver.configure(&mut command);
	let (mut child, trace) = if trace {
		Trace::compiler(command, mounts.cloned()).map(|(child, trace)| (child, Some(trace)))
	} else if let Some(mounts) = mounts {
		mounts.spawn(command, false)
	} else {
		command.spawn().map(|child| (child.into(), None))
	}
	.with_context(|| format!("running {}", invocation.program.display()))?;
	let stderr = child.stderr.take().expect("piped");
	let mut captured = Vec::new();
	for line in BufReader::new(stderr).split(b'\n') {
		let line = line?;
		on_line(&String::from_utf8_lossy(&line));
		captured.extend_from_slice(&line);
		captured.push(b'\n');
	}
	let (status, cpu_time) = child.wait().context("waiting for a child process")?;
	Ok(Finished {
		reads: trace.map(Trace::finish),
		status,
		stderr: captured,
		cpu_time,
	})
}
