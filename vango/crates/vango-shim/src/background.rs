//! Returning to Cargo as soon as a compile's result is final, while the shim goes on to upload it.
//!
//! On Unix the shim forks before it starts any thread. The parent is the process Cargo waits on: it exits
//! with the compile's status once the child detaches, or with the child's own status (rustc's, when the
//! child replaced itself with rustc) if it never does. On Windows the shim starts another copy of itself
//! with the same arguments and a pipe in place of the unused standard input.

use std::path::Path;

/// The process that carries on after Cargo has its result.
pub struct Background {
	#[cfg(unix)]
	control: std::io::PipeWriter,
	#[cfg(windows)]
	control: std::fs::File,
}

/// Split off the process that does the shim's work. Call it while this process has a single thread.
#[cfg(unix)]
pub fn split() -> std::io::Result<Background> {
	let (wait, control) = std::io::pipe()?;
	// SAFETY: the shim forks before it builds its runtime or spawns any thread, so the child is a whole
	// copy of this process and may run any code.
	match unsafe { libc::fork() } {
		-1 => Err(std::io::Error::last_os_error()),
		0 => {
			drop(wait);
			Ok(Background { control })
		}
		child => {
			drop(control);
			parent(wait, child)
		}
	}
}

#[cfg(windows)]
const WORKER: &str = "--vango-compile-worker";

/// Keep the private worker marker out of the compiler's arguments.
#[cfg(windows)]
pub fn arguments(mut args: Vec<std::ffi::OsString>) -> Vec<std::ffi::OsString> {
	if args.get(1).is_some_and(|arg| arg == WORKER) {
		args.remove(1);
	}
	args
}

/// Only planned compiles reach here, so rustc never needs stdin for source text.
#[cfg(windows)]
pub fn split() -> std::io::Result<Background> {
	use std::{env, io::Read, process};
	use windows_sys::Win32::System::Console::STD_INPUT_HANDLE;

	if env::args_os().nth(1).is_some_and(|arg| arg == WORKER) {
		// Take the control pipe out of the standard handles before launching any compiler.
		let control = redirect(STD_INPUT_HANDLE, std::fs::File::open("NUL")?)?;
		return Ok(Background { control });
	}
	let (mut wait, control) = std::io::pipe()?;
	let mut child = process::Command::new(env::current_exe()?)
		.arg(WORKER)
		.args(env::args_os().skip(1))
		.stdin(control)
		.spawn()?;
	if matches!(wait.read(&mut [0]), Ok(1)) {
		process::exit(0);
	}
	// After spawning, even a failed wait must never run the compile a second time.
	process::exit(child.wait().ok().and_then(|status| status.code()).unwrap_or(1));
}

/// Swap one of the worker's inherited standard handles, taking ownership of the old one.
#[cfg(windows)]
fn redirect(slot: u32, file: std::fs::File) -> std::io::Result<std::fs::File> {
	use std::os::windows::io::{AsRawHandle, FromRawHandle, IntoRawHandle};
	use windows_sys::Win32::{Foundation::INVALID_HANDLE_VALUE, System::Console::SetStdHandleEx};
	let mut old = std::ptr::null_mut();
	// SAFETY: the new handle stays open and old points to writable storage. The worker changes
	// stdin before launching rustc and stdout/stderr only after both forwarding threads joined.
	if unsafe { SetStdHandleEx(slot, file.as_raw_handle(), &mut old) } == 0 {
		return Err(std::io::Error::last_os_error());
	}
	let _ = file.into_raw_handle();
	if old.is_null() || old == INVALID_HANDLE_VALUE {
		return Err(std::io::Error::other("missing worker standard handle"));
	}
	// SAFETY: Command gave the worker a separate duplicate for each stream. The process no
	// longer uses this handle now that the swap succeeded.
	Ok(unsafe { std::fs::File::from_raw_handle(old) })
}

/// Wait for the child to detach or end, and exit as the compile did.
#[cfg(unix)]
fn parent(mut wait: std::io::PipeReader, child: libc::pid_t) -> ! {
	use std::io::Read;
	let mut byte = [0];
	// The child writes its byte only after a successful compile. The pipe closes without it when the
	// child exits or replaces itself with rustc, which leaves the status to `waitpid`.
	if matches!(wait.read(&mut byte), Ok(1)) {
		std::process::exit(0);
	}
	let mut status = 0;
	loop {
		// SAFETY: `child` is this process's own unreaped child, and `status` is a valid out pointer.
		if unsafe { libc::waitpid(child, &mut status, 0) } == child {
			break;
		}
		if std::io::Error::last_os_error().kind() != std::io::ErrorKind::Interrupted {
			std::process::exit(1);
		}
	}
	std::process::exit(if libc::WIFEXITED(status) {
		libc::WEXITSTATUS(status)
	} else {
		1
	});
}

impl Background {
	/// Tell Cargo the compile succeeded and leave its output pipes and process group, so the rest of
	/// this process's work, such as an upload, no longer holds up the build. What it would print from
	/// here on goes to `log`.
	pub fn detach(self, log: &Path) {
		use std::io::Write;
		let _ = std::io::stdout().flush();
		let _ = std::io::stderr().flush();
		// Cargo reads rustc's output until every holder of its pipes closes them, so this process lets go
		// of them before the parent exits.
		let sink = std::fs::OpenOptions::new()
			.append(true)
			.create(true)
			.open(log)
			.or_else(|_| {
				std::fs::OpenOptions::new()
					.write(true)
					.open(if cfg!(windows) { "NUL" } else { "/dev/null" })
			});
		if let Ok(sink) = sink {
			#[cfg(unix)]
			{
				let _ = rustix::stdio::dup2_stdout(&sink);
				let _ = rustix::stdio::dup2_stderr(&sink);
			}
			#[cfg(windows)]
			{
				use windows_sys::Win32::System::Console::{STD_ERROR_HANDLE, STD_OUTPUT_HANDLE};
				if sink
					.try_clone()
					.and_then(|out| redirect(STD_OUTPUT_HANDLE, out))
					.is_err() || redirect(STD_ERROR_HANDLE, sink).is_err()
				{
					return;
				}
			}
		}
		// A later build's Ctrl-C, sent to the terminal's foreground group, would otherwise interrupt it.
		#[cfg(unix)]
		let _ = rustix::process::setsid();
		let mut control = self.control;
		let _ = control.write_all(&[0]);
	}
}
