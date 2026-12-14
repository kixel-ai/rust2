//! Wait on stdout, process exit and cancellation together. EOF is not a process lifetime:
//! even an unrelated process can have received a copy of the write end.

use super::*;
use rustix::{
	event::{PollFd, PollFlags, poll},
	io::{Errno, ioctl_fionread},
};
use std::{
	os::{fd::AsRawFd, unix::net::UnixStream},
	sync::OnceLock,
};

#[cfg(target_os = "linux")]
mod linux;
#[cfg(target_os = "linux")]
use linux::supervise;
#[cfg(not(target_os = "linux"))]
mod group;
#[cfg(not(target_os = "linux"))]
use group::supervise;

// Vango runs tests as its final operation. A single, never-drained socket wakes every
// current and subsequent shard, including one racing the signal in spawn.
static CANCEL: OnceLock<io::Result<UnixStream>> = OnceLock::new();
static WRITER: OnceLock<UnixStream> = OnceLock::new();

extern "C" fn cancel(_: libc::c_int) {
	if let Some(writer) = WRITER.get() {
		// SAFETY: shutdown is async-signal-safe and the socket is never closed.
		unsafe { libc::shutdown(writer.as_raw_fd(), libc::SHUT_WR) };
	}
}

fn install() -> io::Result<UnixStream> {
	let (reader, writer) = UnixStream::pair()?;
	WRITER.set(writer).expect("only one signal handler installation");
	for signal in [libc::SIGINT, libc::SIGTERM, libc::SIGHUP] {
		// SAFETY: cancel has the signal handler ABI and lasts for the process lifetime.
		if unsafe { libc::signal(signal, cancel as *const () as libc::sighandler_t) } == libc::SIG_ERR {
			return Err(io::Error::last_os_error());
		}
	}
	Ok(reader)
}

pub(super) fn run(
	command: Command,
	timeout: Duration,
	mut progress: impl FnMut(&[u8]) -> bool,
) -> io::Result<(Timed, Duration)> {
	let cancel = CANCEL
		.get_or_init(install)
		.as_ref()
		.map_err(|e| io::Error::other(e.to_string()))?;
	let mut deadline = Instant::now() + timeout;
	supervise(command, |mut stdout, exit| {
		let mut buf = [0; 8192];
		let mut fds = [
			PollFd::new(cancel, PollFlags::IN),
			PollFd::new(exit, PollFlags::IN),
			PollFd::new(&stdout, PollFlags::IN),
		];
		let mut open = true;
		let exited = loop {
			let Some(left) = deadline.checked_duration_since(Instant::now()) else {
				break false;
			};
			let slice = left.min(Duration::from_millis(i32::MAX as u64));
			match poll(&mut fds[..if open { 3 } else { 2 }], Some(&slice.try_into().unwrap())) {
				Ok(0) | Err(Errno::INTR) => continue,
				Err(e) => return Err(e.into()),
				Ok(_) => {}
			}
			if !fds[0].revents().is_empty() {
				return Err(io::Error::new(io::ErrorKind::Interrupted, "test run cancelled"));
			}
			if !fds[1].revents().is_empty() {
				break true;
			}
			let n = rustix::io::retry_on_intr(|| rustix::io::read(&stdout, &mut buf[..]))?;
			open = n != 0;
			if open && progress(&buf[..n]) {
				deadline = Instant::now() + timeout;
			}
		};
		// Bound even a continuously writing descendant
		// by the bytes already available, without waiting for EOF.
		if open {
			let available = ioctl_fionread(&stdout)?;
			let mut rest = (&mut stdout).take(available);
			loop {
				let n = rest.read(&mut buf)?;
				if n == 0 {
					break;
				}
				progress(&buf[..n]);
			}
		}
		Ok(exited)
	})
}
