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
		// Preserve dispositions inherited from nohup and background shells.
		let mut action = std::mem::MaybeUninit::<libc::sigaction>::uninit();
		// SAFETY: a null new action only queries the disposition. Success
		// initializes the old action in the supplied storage.
		if unsafe { libc::sigaction(signal, std::ptr::null(), action.as_mut_ptr()) } != 0 {
			return Err(io::Error::last_os_error());
		}
		// SAFETY: sigaction succeeded above.
		if unsafe { action.assume_init().sa_sigaction } == libc::SIG_IGN {
			continue;
		}
		// SAFETY: cancel has the signal handler ABI and lasts for the process lifetime.
		if unsafe { libc::signal(signal, cancel as *const () as libc::sighandler_t) } == libc::SIG_ERR {
			return Err(io::Error::last_os_error());
		}
	}
	Ok(reader)
}

pub(super) fn run(
	command: Command,
	mut deadline: Deadline<'_>,
	mut output: Option<&mut Vec<u8>>,
	trace: Option<&mut Option<crate::Reads>>,
	mounts: Option<&Mounts>,
) -> io::Result<(Timed, Duration)> {
	let cancel = CANCEL
		.get_or_init(install)
		.as_ref()
		.map_err(|e| io::Error::other(e.to_string()))?;
	supervise(command, trace, mounts, |stdout, exit| {
		let mut buf = [0; 8192];
		let mut fds = vec![PollFd::new(cancel, PollFlags::IN), PollFd::new(exit, PollFlags::IN)];
		if let Some(pipe) = &stdout {
			fds.push(PollFd::new(pipe, PollFlags::IN));
		}
		let exited = loop {
			let left = deadline.wait()?;
			let slice = left.min(Duration::from_millis(i32::MAX as u64));
			match poll(&mut fds, Some(&slice.try_into().unwrap())) {
				Err(Errno::INTR) => continue,
				Err(e) => return Err(e.into()),
				Ok(_) => {}
			}
			if !fds[0].revents().is_empty() {
				return Err(io::Error::new(io::ErrorKind::Interrupted, "test run cancelled"));
			}
			if !fds[1].revents().is_empty() {
				break true;
			}
			if left.is_zero() {
				break false;
			}
			if fds.get(2).is_none_or(|fd| fd.revents().is_empty()) {
				continue;
			}
			let pipe = stdout.as_ref().expect("stdout readiness");
			let n = rustix::io::retry_on_intr(|| rustix::io::read(pipe, &mut buf[..]))?;
			if n == 0 {
				fds.pop();
			} else {
				output.as_mut().expect("piped stdout").extend_from_slice(&buf[..n]);
			}
		};
		// Bound even a continuously writing descendant
		// by the bytes already available, without waiting for EOF.
		if let (Some(pipe), Some(bytes)) = (stdout, output) {
			let available = ioctl_fionread(&pipe)?;
			pipe.take(available).read_to_end(bytes)?;
		}
		Ok(exited)
	})
}
