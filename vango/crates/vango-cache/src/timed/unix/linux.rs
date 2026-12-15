//! Give each batch a private subreaper. A process group cannot contain a test's
//! setpgid/setsid children, and a process-wide subreaper cannot tell shards apart.

use super::*;
use rustix::{
	fs::{Mode, OFlags, RawDir, open},
	io::retry_on_intr,
	process::{Pid, PidfdFlags, Signal, WaitOptions, kill_process, pidfd_open, waitpid},
};
use std::{
	io::Write,
	mem::MaybeUninit,
	os::{
		fd::AsRawFd,
		unix::process::{CommandExt, ExitStatusExt},
	},
	process::ChildStdout,
};

pub(super) fn supervise(
	mut command: Command,
	trace: Option<&mut Option<crate::Reads>>,
	mounts: Option<&Mounts>,
	watch: impl FnOnce(Option<ChildStdout>, &UnixStream) -> io::Result<bool>,
) -> io::Result<(Timed, Duration)> {
	let (mut parent, relay) = UnixStream::pair()?;
	// SAFETY: start uses only stack buffers and raw syscalls before exec or _exit.
	unsafe {
		command.process_group(0).pre_exec(move || start(&relay));
	}
	#[cfg(any(target_arch = "x86_64", target_arch = "aarch64"))]
	let tracing = trace
		.map(|slot| crate::Trace::test(&mut command, mounts.cloned()).map(|t| (slot, t)))
		.transpose()?;
	#[cfg(not(any(target_arch = "x86_64", target_arch = "aarch64")))]
	let _ = (trace, mounts);
	let mut child = crate::Child::from(command.spawn()?);
	drop(command);
	let result = watch(child.stdout.take(), &parent);
	// A timeout, cancellation or disappearance of the runner wakes the reaper too.
	if !matches!(result, Ok(true)) {
		parent.shutdown(std::net::Shutdown::Write)?;
	}
	let (status, cpu) = child.wait()?;
	#[cfg(any(target_arch = "x86_64", target_arch = "aarch64"))]
	if let Some((slot, tracer)) = tracing {
		match tracer.finish() {
			Ok(reads) => *slot = Some(reads),
			Err(error) => eprintln!("vango: test verdict uncached: {error}"),
		}
	}
	if !status.success() {
		return Err(match status.code() {
			Some(errno) => io::Error::from_raw_os_error(errno),
			None => io::Error::other(format!("test supervisor failed: {status}")),
		});
	}
	let mut raw = [0; 4];
	parent.read_exact(&mut raw)?;
	let status = ExitStatus::from_raw(i32::from_ne_bytes(raw));
	Ok((if result? { Timed::Exited(status) } else { Timed::Expired }, cpu))
}

fn start(mut relay: &UnixStream) -> io::Result<()> {
	// SAFETY: the flag is local to this process and not inherited by the command.
	if unsafe { libc::prctl(libc::PR_SET_CHILD_SUBREAPER, 1, 0, 0, 0) } != 0 {
		return Err(io::Error::last_os_error());
	}
	let flags = OFlags::RDONLY | OFlags::CLOEXEC;
	let fds = open(c"/proc/self/fd", flags | OFlags::DIRECTORY, Mode::empty())?;
	let children = open(c"/proc/thread-self/children", flags, Mode::empty())?;
	// SAFETY: fork without atfork hooks or shared memory. Only the command returns
	// to std's exec path. The supervisor never runs inherited destructors.
	let raw = unsafe { libc::syscall(libc::SYS_clone, libc::SIGCHLD, 0, 0, 0, 0) } as i32;
	match raw {
		-1 => return Err(io::Error::last_os_error()),
		0 => return Ok(()),
		_ => {}
	}
	let result = (|| -> io::Result<()> {
		// Release std's exec-error pipe and every other inherited descriptor.
		let mut buffer = [MaybeUninit::uninit(); 2048];
		let mut entries = RawDir::new(&fds, &mut buffer);
		while let Some(entry) = entries.next() {
			if let Ok(name) = entry?.file_name().to_str()
				&& let Ok(fd) = name.parse::<i32>()
				&& ![fds.as_raw_fd(), children.as_raw_fd(), relay.as_raw_fd()].contains(&fd)
			{
				// SAFETY: the supervisor owns its private descriptor table.
				unsafe { libc::close(fd) };
			}
		}
		let pid = Pid::from_raw(raw).unwrap();
		let wait = pidfd_open(pid, PidfdFlags::empty()).and_then(|fd| {
			let mut events = [PollFd::new(&fd, PollFlags::IN), PollFd::new(relay, PollFlags::IN)];
			retry_on_intr(|| poll(&mut events, None))
		});
		let status = stop(pid)?;
		// End the case deadline as soon as the leader exits. Still reap every
		// descendant before returning, even if the parent has gone away.
		let sent = relay.write_all(&status.to_ne_bytes());
		// Killing and waiting for a direct child reparents its own children here.
		// Read from the start each time. No child PID can be reused before we reap it.
		loop {
			let mut buf = [0; 32];
			let n = retry_on_intr(|| rustix::io::pread(&children, &mut buf[..], 0))?;
			if n == 0 {
				break;
			}
			let first = buf[..n].split(|b| *b == b' ').next().unwrap();
			let pid = std::str::from_utf8(first)
				.ok()
				.and_then(|s| s.parse().ok())
				.and_then(Pid::from_raw)
				.ok_or(Errno::INVAL)?;
			stop(pid)?;
		}
		wait?;
		sent
	})();
	// SAFETY: run no inherited destructors or exit handlers.
	unsafe { libc::_exit(result.map_or_else(|e| e.raw_os_error().unwrap_or(libc::EIO), |()| 0)) }
}

fn stop(pid: Pid) -> io::Result<i32> {
	match kill_process(pid, Signal::KILL) {
		Ok(()) | Err(Errno::SRCH) => {}
		Err(e) => return Err(e.into()),
	}
	let (_, status) =
		retry_on_intr(|| waitpid(Some(pid), WaitOptions::from_bits_retain(libc::__WALL as _)))?.ok_or(Errno::CHILD)?;
	Ok(status.as_raw())
}
