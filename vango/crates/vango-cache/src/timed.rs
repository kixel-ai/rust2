//! Bounded test processes with per-command descendant cleanup.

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

type Progress<'a> = &'a mut dyn FnMut() -> io::Result<bool>;

/// Collect stdout for display and optionally check an independent progress source.
pub struct Capture<'a> {
	pub stdout: &'a mut Vec<u8>,
	pub progress: Option<Progress<'a>>,
}

struct Deadline<'a> {
	until: Instant,
	timeout: Duration,
	progress: Option<Progress<'a>>,
}

impl Deadline<'_> {
	// A regular file cannot wake poll. Check on every wake and periodically
	// during silence, including after stdout closes. A zero wait means we
	// checked progress at or past expiry and must still check exit and cancellation.
	fn wait(&mut self) -> io::Result<Duration> {
		let now = Instant::now();
		let Some(check) = &mut self.progress else {
			return Ok(self.until.saturating_duration_since(now));
		};
		if check()? {
			self.until = Instant::now() + self.timeout;
		}
		Ok(self.until.saturating_duration_since(now).min(Duration::from_millis(10)))
	}
}

/// Inherit stdout unless capturing. Each observed completion starts a fresh
/// deadline. On Unix, SIGINT, SIGTERM and SIGHUP cancel all shards from
/// the first test through process exit unless inherited as ignored.
pub fn timed(
	mut command: Command,
	mounts: Option<&Mounts>,
	timeout: Duration,
	capture: Option<Capture<'_>>,
	trace: Option<&mut Option<crate::Reads>>,
) -> io::Result<(Timed, Duration)> {
	if let Some(mounts) = mounts {
		let cwd = command.get_current_dir().ok_or(io::ErrorKind::InvalidInput)?.to_owned();
		mounts.configure(&mut command, &cwd)?;
	}
	let (stdout, progress) = match capture {
		Some(capture) => {
			command.stdout(Stdio::piped());
			(Some(capture.stdout), capture.progress)
		}
		None => (None, None),
	};
	let deadline = Deadline {
		until: Instant::now() + timeout,
		timeout,
		progress,
	};
	#[cfg(unix)]
	return unix::run(command, deadline, stdout, trace, mounts);
	#[cfg(windows)]
	{
		let _ = trace;
		return windows::run(command, deadline, stdout);
	}
}

#[cfg(windows)]
mod windows {
	use super::*;
	use std::process::{Child, ChildStdout};

	pub(super) fn run(
		mut command: Command,
		mut deadline: Deadline<'_>,
		mut output: Option<&mut Vec<u8>>,
	) -> io::Result<(Timed, Duration)> {
		let (mut child, group) = spawn(&mut command)?;
		let mut stdout = child.stdout.take();
		let mut buf = [0; 8192];
		// Only this thread reads the pipe. Peek before reading so even a failed
		// job termination cannot strand a reader or an exit observer in a join.
		let exited = loop {
			let left = deadline.wait()?;
			let wait = if left.is_zero() {
				0
			} else if let (Some(pipe), Some(bytes)) = (&mut stdout, &mut output) {
				let available = available(pipe)?;
				if available > 0 {
					let n = pipe.take(available).read(&mut buf)?;
					bytes.extend_from_slice(&buf[..n]);
					0
				} else {
					1
				}
			} else {
				left.as_millis().clamp(1, u128::from(u32::MAX - 1)) as u32
			};
			// SAFETY: child keeps the process handle open throughout this bounded wait.
			match unsafe { WaitForSingleObject(child.as_raw_handle(), wait) } {
				WAIT_OBJECT_0 => break true,
				WAIT_TIMEOUT if left.is_zero() => break false,
				WAIT_TIMEOUT => {}
				_ => return Err(io::Error::last_os_error()),
			}
		};
		terminate(group)?;
		let (status, cpu) = crate::wait(&mut child)?;
		if let (Some(pipe), Some(bytes)) = (stdout, output) {
			let n = available(&pipe)?;
			pipe.take(n).read_to_end(bytes)?;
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
