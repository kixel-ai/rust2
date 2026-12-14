//! Runs inside Command's pre_exec hook, after std has configured the command's pipes.

use std::{
	io::{self, Write},
	mem::MaybeUninit,
	os::{
		fd::AsRawFd,
		unix::{net::UnixStream, process::ExitStatusExt},
	},
};

use rustix::fs::{Mode, OFlags, RawDir, open};

pub(super) fn start(relay: &UnixStream) -> io::Result<()> {
	// SAFETY: prctl takes plain integers. The flag is not inherited by the command.
	if unsafe { libc::prctl(libc::PR_SET_CHILD_SUBREAPER, 1, 0, 0, 0) } != 0 {
		return Err(io::Error::last_os_error());
	}
	let fds = open(
		c"/proc/self/fd",
		OFlags::RDONLY | OFlags::DIRECTORY | OFlags::CLOEXEC,
		Mode::empty(),
	)?;
	// SAFETY: fork semantics with no shared memory, stack or atfork handlers. Both branches
	// continue using only async-signal-safe operations until exec or _exit.
	let pid = unsafe { libc::syscall(libc::SYS_clone, libc::SIGCHLD, 0, 0, 0, 0) } as libc::pid_t;
	match pid {
		-1 => return Err(io::Error::last_os_error()),
		0 => return Ok(()),
		_ => {}
	}
	let ok = reap(pid, relay, fds).is_ok();
	// SAFETY: don't run inherited destructors or atexit handlers.
	unsafe { libc::_exit(i32::from(!ok)) }
}

fn reap(pid: libc::pid_t, mut relay: &UnixStream, fds: std::os::fd::OwnedFd) -> io::Result<()> {
	// Release std's exec-error pipe, stdio and every unrelated inherited pipe before waiting.
	// RawDir needs no allocator and works on Linux 5.8, before close_range.
	let mut buffer = [MaybeUninit::uninit(); 2048];
	let mut entries = RawDir::new(&fds, &mut buffer);
	while let Some(entry) = entries.next() {
		let entry = entry?;
		if let Ok(name) = entry.file_name().to_str()
			&& let Ok(fd) = name.parse::<i32>()
			&& fd != relay.as_raw_fd()
			&& fd != fds.as_raw_fd()
		{
			// SAFETY: the reaper owns its private fd table and never runs inherited destructors.
			unsafe { libc::close(fd) };
		}
	}
	let (status, cpu) = crate::process::wait_pid(pid)?;
	// The caller can drop its handle. Still collect the tree if the peer has gone away.
	let sent = relay
		.write_all(&status.into_raw().to_ne_bytes())
		.and_then(|()| relay.write_all(&(cpu.as_micros() as u64).to_ne_bytes()));
	loop {
		// SAFETY: this process has only the command's adopted descendants left.
		if unsafe { libc::waitpid(-1, std::ptr::null_mut(), libc::__WALL) } > 0 {
			continue;
		}
		let error = io::Error::last_os_error();
		match error.raw_os_error() {
			Some(libc::ECHILD) => break,
			Some(libc::EINTR) => continue,
			_ => return Err(error),
		}
	}
	match sent {
		Err(error) if error.kind() == io::ErrorKind::BrokenPipe => Ok(()),
		result => result,
	}
}
