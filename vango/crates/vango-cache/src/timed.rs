//! Bounded, untraced test processes with per-command descendant cleanup.

use std::{
	io::{self, Read},
	process::{Command, ExitStatus, Stdio},
	time::{Duration, Instant},
};

use crate::Mounts;

#[cfg(unix)]
mod unix;

/// The command's own exit status, or expiration of its last deadline.
pub enum Timed {
	Exited(ExitStatus),
	Expired,
}

type Progress<'a> = &'a mut dyn FnMut(&[u8]) -> io::Result<bool>;

/// Inherit stdout unless a consumer is supplied. Each true return from the consumer starts
/// a fresh deadline. On Unix the runner owns SIGINT, SIGTERM and SIGHUP from
/// the first test through process exit. Any of them cancels all shards.
pub fn timed(
	mut command: Command,
	mounts: Option<&Mounts>,
	timeout: Duration,
	progress: Option<Progress<'_>>,
) -> io::Result<(Timed, Duration)> {
	if let Some(mounts) = mounts {
		let cwd = command.get_current_dir().ok_or(io::ErrorKind::InvalidInput)?.to_owned();
		mounts.configure(&mut command, &cwd)?;
	}
	if progress.is_some() {
		command.stdout(Stdio::piped());
	}
	#[cfg(unix)]
	return unix::run(command, timeout, progress);
	#[cfg(windows)]
	return windows::run(command, timeout, progress);
}

#[cfg(windows)]
mod windows {
	use super::*;
	use std::process::{Child, ChildStdout};

	pub(super) fn run(
		mut command: Command,
		timeout: Duration,
		mut progress: Option<Progress<'_>>,
	) -> io::Result<(Timed, Duration)> {
		let mut deadline = Instant::now() + timeout;
		let (mut child, group) = spawn(&mut command)?;
		let mut stdout = child.stdout.take();
		let mut buf = [0; 8192];
		// Only this thread reads the pipe. Peek before reading so even a failed
		// job termination cannot strand a reader or an exit observer in a join.
		let exited = loop {
			let Some(left) = deadline.checked_duration_since(Instant::now()) else {
				break false;
			};
			let mut wait = left.as_millis().clamp(1, u128::from(u32::MAX - 1)) as u32;
			if let (Some(pipe), Some(feed)) = (&mut stdout, &mut progress) {
				let available = available(pipe)?;
				if available > 0 {
					let n = pipe.take(available).read(&mut buf)?;
					if feed(&buf[..n])? {
						deadline = Instant::now() + timeout;
					}
					wait = 0;
				} else {
					wait = 1;
				}
			}
			// SAFETY: child keeps the process handle open throughout this bounded wait.
			match unsafe { WaitForSingleObject(child.as_raw_handle(), wait) } {
				WAIT_OBJECT_0 => break true,
				WAIT_TIMEOUT => {}
				_ => return Err(io::Error::last_os_error()),
			}
		};
		terminate(group)?;
		let (status, cpu) = crate::wait(&mut child)?;
		if let (Some(pipe), Some(feed)) = (stdout, progress) {
			let n = available(&pipe)?;
			let mut rest = pipe.take(n);
			loop {
				let n = rest.read(&mut buf)?;
				if n == 0 {
					break;
				}
				feed(&buf[..n])?;
			}
		}
		Ok((if exited { Timed::Exited(status) } else { Timed::Expired }, cpu))
	}

	fn available(pipe: &ChildStdout) -> io::Result<u64> {
		let mut bytes = 0;
		let null = std::ptr::null_mut();
		// SAFETY: the pipe handle is live, and only the byte count is requested.
		if unsafe { PeekNamedPipe(pipe.as_raw_handle(), null, 0, null.cast(), &mut bytes, null.cast()) } == 0 {
			let error = io::Error::last_os_error();
			if error.kind() != io::ErrorKind::BrokenPipe {
				return Err(error);
			}
		}
		Ok(bytes.into())
	}

	use std::os::windows::{
		io::{AsRawHandle, FromRawHandle, OwnedHandle},
		process::CommandExt,
	};
	use windows_sys::Win32::{
		Foundation::{HANDLE, WAIT_OBJECT_0, WAIT_TIMEOUT},
		System::{
			JobObjects::{
				AssignProcessToJobObject, CreateJobObjectW, JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE,
				JOBOBJECT_EXTENDED_LIMIT_INFORMATION, JobObjectExtendedLimitInformation, SetInformationJobObject,
				TerminateJobObject,
			},
			Pipes::PeekNamedPipe,
			Threading::{CREATE_SUSPENDED, WaitForSingleObject},
		},
	};

	#[link(name = "ntdll", kind = "raw-dylib")]
	unsafe extern "system" {
		fn NtResumeProcess(process: HANDLE) -> i32;
	}

	fn spawn(command: &mut Command) -> io::Result<(Child, OwnedHandle)> {
		// SAFETY: null selects default security and an unnamed job.
		let handle = unsafe { CreateJobObjectW(std::ptr::null(), std::ptr::null()) };
		if handle.is_null() {
			return Err(io::Error::last_os_error());
		}
		// SAFETY: CreateJobObjectW returned a fresh handle we own.
		let job = unsafe { OwnedHandle::from_raw_handle(handle) };
		let mut limits = JOBOBJECT_EXTENDED_LIMIT_INFORMATION::default();
		limits.BasicLimitInformation.LimitFlags = JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE;
		// SAFETY: the job is live and the buffer matches the information class and size.
		if unsafe {
			SetInformationJobObject(
				handle,
				JobObjectExtendedLimitInformation,
				std::ptr::from_ref(&limits).cast(),
				std::mem::size_of_val(&limits) as u32,
			)
		} == 0
		{
			return Err(io::Error::last_os_error());
		}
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

	fn terminate(job: OwnedHandle) -> io::Result<()> {
		// SAFETY: job owns a live handle to this command's private job.
		if unsafe { TerminateJobObject(job.as_raw_handle(), 1) } == 0 {
			return Err(io::Error::last_os_error());
		}
		Ok(())
	}
}
