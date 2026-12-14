//! Bounded, untraced test processes. Keep the group leader waitable until cleanup so its
//! process group ID cannot be recycled between observing exit and killing descendants.

use std::{
	io::{self, Read},
	process::{Child, Command, ExitStatus, Stdio},
	sync::mpsc,
	thread,
	time::{Duration, Instant},
};

use crate::Mounts;

/// The command's own exit status, or expiration of its last deadline.
pub enum Timed {
	Exited(ExitStatus),
	Expired,
}

/// Run in the command's package directory. Each true return from the stdout consumer starts
/// a fresh deadline. Stderr stays attached to the caller.
pub fn timed(
	mut command: Command,
	mounts: Option<&Mounts>,
	timeout: Duration,
	mut progress: impl FnMut(&[u8]) -> bool,
) -> io::Result<(Timed, Duration)> {
	if let Some(mounts) = mounts {
		let cwd = command.get_current_dir().ok_or(io::ErrorKind::InvalidInput)?.to_owned();
		mounts.configure(&mut command, &cwd)?;
	}
	let mut deadline = Instant::now() + timeout;
	let (mut child, group) = platform::spawn(command.stdout(Stdio::piped()))?;
	let mut stdout = child.stdout.take().expect("piped");
	enum Event {
		Output(Vec<u8>),
		Exit,
	}
	let result = thread::scope(|scope| {
		let (sender, receiver) = mpsc::sync_channel(4);
		let output = sender.clone();
		scope.spawn(move || {
			let mut buf = [0; 8192];
			loop {
				match stdout.read(&mut buf) {
					Ok(0) => break,
					Err(e) if e.kind() == io::ErrorKind::Interrupted => continue,
					read => {
						if output.send(read.map(|n| Event::Output(buf[..n].to_vec()))).is_err() {
							break;
						}
					}
				}
			}
		});
		let leader = &child;
		scope.spawn(move || {
			let _ = sender.send(platform::observe(leader).map(|()| Event::Exit));
		});
		let result = loop {
			let Some(left) = deadline.checked_duration_since(Instant::now()) else {
				break Ok(false);
			};
			match receiver.recv_timeout(left) {
				Ok(Ok(Event::Output(bytes))) => {
					if progress(&bytes) {
						deadline = Instant::now() + timeout;
					}
				}
				Ok(Ok(Event::Exit)) => break Ok(true),
				Ok(Err(error)) => break Err(error),
				Err(mpsc::RecvTimeoutError::Timeout) => break Ok(false),
				Err(mpsc::RecvTimeoutError::Disconnected) => break Err(io::ErrorKind::BrokenPipe.into()),
			}
		};
		// A grandchild can hold stdout open even when the command exited normally.
		platform::terminate(group)?;
		for event in receiver {
			if let Event::Output(bytes) = event? {
				progress(&bytes);
			}
		}
		result
	});
	let (status, cpu) = crate::wait(&mut child)?;
	Ok((if result? { Timed::Exited(status) } else { Timed::Expired }, cpu))
}

#[cfg(unix)]
mod platform {
	use super::*;
	use rustix::process::{Pid, Signal, WaitId, WaitIdOptions, kill_process_group, waitid};
	use std::os::unix::process::CommandExt;

	pub fn spawn(command: &mut Command) -> io::Result<(Child, Pid)> {
		let child = command.process_group(0).spawn()?;
		let group = Pid::from_child(&child);
		Ok((child, group))
	}

	pub fn observe(child: &Child) -> io::Result<()> {
		rustix::io::retry_on_intr(|| {
			waitid(
				WaitId::Pid(Pid::from_child(child)),
				WaitIdOptions::EXITED | WaitIdOptions::NOWAIT,
			)
		})?;
		Ok(())
	}

	pub fn terminate(group: Pid) -> io::Result<()> {
		match kill_process_group(group, Signal::KILL) {
			Ok(()) | Err(rustix::io::Errno::SRCH) => Ok(()),
			Err(err) => Err(err.into()),
		}
	}
}

#[cfg(windows)]
mod platform {
	use super::*;
	use std::os::windows::{
		io::{AsRawHandle, FromRawHandle, OwnedHandle},
		process::CommandExt,
	};
	use windows_sys::Win32::{
		Foundation::{HANDLE, WAIT_OBJECT_0},
		System::{
			JobObjects::{AssignProcessToJobObject, CreateJobObjectW, TerminateJobObject},
			Threading::{CREATE_SUSPENDED, INFINITE, WaitForSingleObject},
		},
	};

	#[link(name = "ntdll", kind = "raw-dylib")]
	unsafe extern "system" {
		fn NtResumeProcess(process: HANDLE) -> i32;
	}

	pub fn spawn(command: &mut Command) -> io::Result<(Child, OwnedHandle)> {
		// SAFETY: null selects default security and an unnamed job.
		let handle = unsafe { CreateJobObjectW(std::ptr::null(), std::ptr::null()) };
		if handle.is_null() {
			return Err(io::Error::last_os_error());
		}
		// SAFETY: CreateJobObjectW returned a fresh handle we own.
		let job = unsafe { OwnedHandle::from_raw_handle(handle) };
		// Assign before the first instruction so no descendant can escape the job.
		let mut child = command.creation_flags(CREATE_SUSPENDED).spawn()?;
		let process = child.as_raw_handle();
		// SAFETY: both owners remain alive and the child was created suspended.
		let error = unsafe {
			if AssignProcessToJobObject(handle, process) == 0 {
				io::Error::last_os_error()
			} else {
				let status = NtResumeProcess(process);
				if status >= 0 {
					return Ok((child, job));
				}
				io::Error::other(format!("cannot resume test (NTSTATUS {status:#x})"))
			}
		};
		child.kill()?;
		child.wait()?;
		Err(error)
	}

	pub fn observe(child: &Child) -> io::Result<()> {
		// SAFETY: the child keeps its process handle open throughout the wait.
		if unsafe { WaitForSingleObject(child.as_raw_handle(), INFINITE) } != WAIT_OBJECT_0 {
			return Err(io::Error::last_os_error());
		}
		Ok(())
	}

	pub fn terminate(job: OwnedHandle) -> io::Result<()> {
		// SAFETY: job owns a live handle to this command's private job.
		if unsafe { TerminateJobObject(job.as_raw_handle(), 1) } == 0 {
			return Err(io::Error::last_os_error());
		}
		Ok(())
	}
}
