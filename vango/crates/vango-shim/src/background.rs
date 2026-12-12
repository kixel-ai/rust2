//! Returning to Cargo as soon as a compile's result is final, while the shim goes on to upload it.
//!
//! On Unix the shim forks before it starts any thread. The parent is the process Cargo waits on: it exits
//! with the compile's status once the child detaches, or with the child's own status (rustc's, when the
//! child replaced itself with rustc) if it never does. Elsewhere `detach` does nothing, so the upload
//! finishes before the shim exits.

use std::path::Path;

/// The process that carries on after Cargo has its result.
pub struct Background {
	#[cfg(unix)]
	control: std::io::PipeWriter,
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

#[cfg(not(unix))]
pub fn split() -> std::io::Result<Background> {
	Ok(Background {})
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
		#[cfg(unix)]
		{
			use std::io::Write;
			let _ = std::io::stdout().flush();
			let _ = std::io::stderr().flush();
			// Cargo reads rustc's output until every holder of its pipes closes them, so this process lets go
			// of them before the parent exits.
			let sink = std::fs::OpenOptions::new()
				.append(true)
				.create(true)
				.open(log)
				.or_else(|_| std::fs::OpenOptions::new().write(true).open("/dev/null"));
			if let Ok(sink) = sink {
				let _ = rustix::stdio::dup2_stdout(&sink);
				let _ = rustix::stdio::dup2_stderr(&sink);
			}
			// A later build's Ctrl-C, sent to the terminal's foreground group, would otherwise interrupt it.
			let _ = rustix::process::setsid();
			let mut control = self.control;
			let _ = control.write_all(&[0]);
		}
		#[cfg(not(unix))]
		let _ = (self, log);
	}
}
