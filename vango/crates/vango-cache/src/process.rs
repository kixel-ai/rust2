//! Waiting on a child process while measuring the CPU time it spent.

use std::{
	io,
	process::{self, ChildStderr, ChildStdin, ChildStdout, ExitStatus},
	time::Duration,
};

/// Wait for `child`, with the user plus system time it and the children it waited for spent, which leaves out
/// the caller's other children.
#[cfg(unix)]
pub fn wait(child: &mut process::Child) -> io::Result<(ExitStatus, Duration)> {
	let pid = libc::pid_t::try_from(child.id()).map_err(io::Error::other)?;
	wait_pid(pid)
}

#[cfg(unix)]
pub(crate) fn wait_pid(pid: libc::pid_t) -> io::Result<(ExitStatus, Duration)> {
	use std::os::unix::process::ExitStatusExt;
	let mut status = 0;
	let mut usage = std::mem::MaybeUninit::<libc::rusage>::zeroed();
	loop {
		// SAFETY: `pid` is this process's unwaited child, which std reaps only in `Child::wait`, never called
		// on it, and wait4 writes a whole status and rusage into the buffers it is given.
		if unsafe { libc::wait4(pid, &mut status, 0, usage.as_mut_ptr()) } == pid {
			break;
		}
		let error = io::Error::last_os_error();
		if error.kind() != io::ErrorKind::Interrupted {
			return Err(error);
		}
	}
	// SAFETY: wait4 returned the child, so it initialized the rusage.
	let usage = unsafe { usage.assume_init() };
	let time = |time: libc::timeval| Duration::new(time.tv_sec as u64, time.tv_usec as u32 * 1000);
	Ok((
		ExitStatus::from_raw(status),
		time(usage.ru_utime) + time(usage.ru_stime),
	))
}

#[cfg(windows)]
pub fn wait(child: &mut process::Child) -> io::Result<(ExitStatus, Duration)> {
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
		return Err(io::Error::last_os_error());
	}
	let ticks = |t: FILETIME| ((t.dwHighDateTime as u64) << 32) | t.dwLowDateTime as u64;
	Ok((status, Duration::from_nanos((ticks(kernel) + ticks(user)) * 100)))
}

/// A command whose status is independent of any traced descendants.
pub struct Child {
	/// Piped input, if requested.
	pub stdin: Option<ChildStdin>,
	/// Piped output, if requested.
	pub stdout: Option<ChildStdout>,
	/// Piped diagnostics, if requested.
	pub stderr: Option<ChildStderr>,
	completion: Completion,
}

enum Completion {
	Direct(process::Child),
	#[cfg(all(target_os = "linux", any(target_arch = "x86_64", target_arch = "aarch64")))]
	Relay(std::os::unix::net::UnixStream),
}

impl From<process::Child> for Child {
	fn from(mut child: process::Child) -> Self {
		Self {
			stdin: child.stdin.take(),
			stdout: child.stdout.take(),
			stderr: child.stderr.take(),
			completion: Completion::Direct(child),
		}
	}
}

impl Child {
	#[cfg(all(target_os = "linux", any(target_arch = "x86_64", target_arch = "aarch64")))]
	pub(crate) fn traced(reaper: &mut process::Child, relay: std::os::unix::net::UnixStream) -> Self {
		Self {
			stdin: reaper.stdin.take(),
			stdout: reaper.stdout.take(),
			stderr: reaper.stderr.take(),
			completion: Completion::Relay(relay),
		}
	}

	/// Close untaken stdin and wait for the command's exit status and user plus system CPU time.
	pub fn wait(self) -> io::Result<(ExitStatus, Duration)> {
		drop(self.stdin);
		match self.completion {
			Completion::Direct(mut child) => wait(&mut child),
			#[cfg(all(target_os = "linux", any(target_arch = "x86_64", target_arch = "aarch64")))]
			Completion::Relay(mut relay) => {
				use std::{io::Read, os::unix::process::ExitStatusExt};
				let mut status = [0; 4];
				let mut micros = [0; 8];
				relay.read_exact(&mut status)?;
				relay.read_exact(&mut micros)?;
				Ok((
					ExitStatus::from_raw(i32::from_ne_bytes(status)),
					Duration::from_micros(u64::from_ne_bytes(micros)),
				))
			}
		}
	}
}
