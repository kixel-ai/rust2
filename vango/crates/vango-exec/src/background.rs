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
	if args.first().is_some_and(|arg| arg == WORKER) {
		args.remove(0);
	}
	args
}

/// Only planned compiles reach here, so rustc never needs stdin for source text.
#[cfg(windows)]
pub fn split() -> std::io::Result<Background> {
	use std::{env, io::Read, os::windows::io::AsRawHandle, process};
	use windows_sys::Win32::Foundation::{HANDLE_FLAG_INHERIT, SetHandleInformation};
	use windows_sys::Win32::System::{
		Console::STD_INPUT_HANDLE,
		Threading::{GetExitCodeProcess, INFINITE, WaitForSingleObject},
	};

	if env::args_os().next().is_some_and(|arg| arg == WORKER) {
		// Take the control pipe out of the standard handles before launching any compiler.
		let control = redirect(STD_INPUT_HANDLE, std::fs::File::open("NUL")?)?;
		// SAFETY: control owns this handle. A linker helper that outlives a failed
		// compile must not hold the launcher waiting for EOF.
		if unsafe { SetHandleInformation(control.as_raw_handle(), HANDLE_FLAG_INHERIT, 0) } == 0 {
			return Err(std::io::Error::last_os_error());
		}
		return Ok(Background { control });
	}
	let (mut wait, control) = std::io::pipe()?;
	let child = spawn(control)?;
	if matches!(wait.read(&mut [0]), Ok(1)) {
		process::exit(0);
	}
	// After spawning, even a failed wait must never run the compile a second time.
	let mut code = 1;
	// SAFETY: child owns the process handle and code is writable until both calls return.
	unsafe {
		if WaitForSingleObject(child.as_raw_handle(), INFINITE) == 0 {
			GetExitCodeProcess(child.as_raw_handle(), &mut code);
		}
	}
	process::exit(code as i32);
}

/// Command inherits *all* inheritable handles, including Cargo's own output pipes. Even after
/// redirecting our standard handles those would keep a caller waiting for EOF through the upload.
#[cfg(windows)]
fn spawn(control: std::io::PipeWriter) -> std::io::Result<std::os::windows::io::OwnedHandle> {
	use std::{
		env, io,
		os::windows::{
			ffi::OsStrExt,
			io::{AsRawHandle, FromRawHandle, OwnedHandle},
		},
		ptr::{null, null_mut},
	};
	use windows_sys::Win32::{
		Foundation::{CloseHandle, DUPLICATE_SAME_ACCESS, DuplicateHandle},
		System::{Environment::GetCommandLineW, Threading::*},
	};

	let exe: Vec<_> = env::current_exe()?.as_os_str().encode_wide().chain([0]).collect();
	// Supply the executable explicitly and prepend a private argv[0], preserving the original
	// command line verbatim (including non-Unicode arguments).
	let mut command: Vec<_> = WORKER.encode_utf16().chain([32]).collect();
	// SAFETY: Windows keeps the current process's nul-terminated command line alive.
	unsafe {
		let mut p = GetCommandLineW();
		while *p != 0 {
			command.push(*p);
			p = p.add(1);
		}
	}
	command.push(0);
	let inherit = |handle| {
		let mut copy = null_mut();
		// SAFETY: the caller keeps the stream alive. Success gives us a new owned handle.
		unsafe {
			let this = GetCurrentProcess();
			if DuplicateHandle(this, handle, this, &mut copy, 0, 1, DUPLICATE_SAME_ACCESS) == 0 {
				return Err(io::Error::last_os_error());
			}
			Ok(OwnedHandle::from_raw_handle(copy))
		}
	};
	let input = inherit(control.as_raw_handle())?;
	let out = inherit(io::stdout().as_raw_handle())?;
	let err = inherit(io::stderr().as_raw_handle())?;
	let handles = [input.as_raw_handle(), out.as_raw_handle(), err.as_raw_handle()];
	let mut bytes = 0;
	// SAFETY: a null list queries the space for one attribute. The word-aligned storage and
	// the array of live handles outlive the list, which is destroyed on both launch paths.
	unsafe {
		InitializeProcThreadAttributeList(null_mut(), 1, 0, &mut bytes);
		let mut storage = vec![0usize; bytes.div_ceil(size_of::<usize>())];
		let list = storage.as_mut_ptr().cast();
		if InitializeProcThreadAttributeList(list, 1, 0, &mut bytes) == 0 {
			return Err(io::Error::last_os_error());
		}
		let startup = STARTUPINFOEXW {
			StartupInfo: STARTUPINFOW {
				cb: size_of::<STARTUPINFOEXW>() as u32,
				dwFlags: STARTF_USESTDHANDLES,
				hStdInput: handles[0],
				hStdOutput: handles[1],
				hStdError: handles[2],
				..Default::default()
			},
			lpAttributeList: list,
		};
		let mut child = PROCESS_INFORMATION::default();
		let launched = UpdateProcThreadAttribute(
			list,
			0,
			PROC_THREAD_ATTRIBUTE_HANDLE_LIST as usize,
			handles.as_ptr().cast(),
			size_of_val(&handles),
			null_mut(),
			null(),
		) != 0
			&& CreateProcessW(
				exe.as_ptr(),
				command.as_mut_ptr(),
				null(),
				null(),
				1,
				EXTENDED_STARTUPINFO_PRESENT,
				null(),
				null(),
				&startup.StartupInfo,
				&mut child,
			) != 0;
		let error = io::Error::last_os_error();
		DeleteProcThreadAttributeList(list);
		if !launched {
			return Err(error);
		}
		CloseHandle(child.hThread);
		Ok(OwnedHandle::from_raw_handle(child.hProcess))
	}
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
	// SAFETY: The launcher gave the worker a separate duplicate for each stream. The process no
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
					.is_err()
					|| redirect(STD_ERROR_HANDLE, sink).is_err()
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
