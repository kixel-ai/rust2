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
pub fn run(invocation: &Invocation, jobserver: &jobserver::Client, mut on_line: impl FnMut(&str)) -> Result<Finished> {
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
	let mut child = command
		.spawn()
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
	let (status, cpu_time) = wait(child)?;
	Ok(Finished {
		status,
		stdout,
		stderr: captured,
		cpu_time,
	})
}

#[cfg(unix)]
fn wait(child: std::process::Child) -> Result<(ExitStatus, Duration)> {
	use std::os::unix::process::ExitStatusExt;

	let pid = child.id() as libc::pid_t;
	let mut status = 0;
	// SAFETY: `rusage` is plain data that `wait4` fills; the pid is our unreaped child.
	let mut usage: libc::rusage = unsafe { std::mem::zeroed() };
	loop {
		// SAFETY: `status` and `usage` are valid for writes for the duration of the call.
		let result = unsafe { libc::wait4(pid, &mut status, 0, &mut usage) };
		if result == pid {
			break;
		}
		let error = std::io::Error::last_os_error();
		if error.kind() != std::io::ErrorKind::Interrupted {
			return Err(error).context("waiting for a child process");
		}
	}
	let time = |t: libc::timeval| Duration::new(t.tv_sec as u64, t.tv_usec as u32 * 1000);
	Ok((
		ExitStatus::from_raw(status),
		time(usage.ru_utime) + time(usage.ru_stime),
	))
}

#[cfg(windows)]
fn wait(mut child: std::process::Child) -> Result<(ExitStatus, Duration)> {
	use std::os::windows::io::AsRawHandle;
	use windows_sys::Win32::{Foundation::FILETIME, System::Threading::GetProcessTimes};

	let status = child.wait()?;
	let zero = FILETIME {
		dwLowDateTime: 0,
		dwHighDateTime: 0,
	};
	let (mut created, mut exited, mut kernel, mut user) = (zero, zero, zero, zero);
	// SAFETY: the handle stays open until `child` drops, and each pointer is valid for writes.
	let ok = unsafe { GetProcessTimes(child.as_raw_handle(), &mut created, &mut exited, &mut kernel, &mut user) };
	if ok == 0 {
		return Err(std::io::Error::last_os_error()).context("reading a child's CPU time");
	}
	let ticks = |t: FILETIME| ((t.dwHighDateTime as u64) << 32) | t.dwLowDateTime as u64;
	Ok((status, Duration::from_nanos((ticks(kernel) + ticks(user)) * 100)))
}
