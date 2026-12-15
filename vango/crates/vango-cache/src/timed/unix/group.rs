use super::*;
use rustix::process::{Pid, Signal, WaitId, WaitIdOptions, kill_process_group, setsid, waitid};
use std::{os::unix::process::CommandExt, process::ChildStdout, thread};

pub(super) fn supervise(
	mut command: Command,
	trace: Option<&mut Option<crate::Reads>>,
	mounts: Option<&Mounts>,
	watch: impl FnOnce(Option<ChildStdout>, &UnixStream) -> io::Result<bool>,
) -> io::Result<(Timed, Duration)> {
	let _ = (trace, mounts);
	let (exit, notify) = UnixStream::pair()?;
	// SAFETY: setsid is async-signal-safe. A private session also identifies
	// descendants which establish their own process groups.
	unsafe {
		command.pre_exec(|| setsid().map(|_| ()).map_err(Into::into));
	}
	let mut child = command.spawn()?;
	drop(command);
	let group = Pid::from_child(&child);
	let observer = thread::spawn(move || {
		let result =
			rustix::io::retry_on_intr(|| waitid(WaitId::Pid(group), WaitIdOptions::EXITED | WaitIdOptions::NOWAIT))
				.map(|_| ());
		drop(notify);
		result
	});
	let result = watch(child.stdout.take(), &exit);
	// Keep the leader waitable until the last group signal so its ID cannot be reused.
	let cleanup = terminate(group);
	if let Err(error) = cleanup {
		// A denied group signal must not turn into an unbounded join.
		if child.kill().is_ok() {
			let _ = child.wait();
		}
		return Err(error);
	}
	let observed = observer.join().expect("exit observer panicked");
	let (status, cpu) = crate::wait(&mut child)?;
	observed?;
	Ok((if result? { Timed::Exited(status) } else { Timed::Expired }, cpu))
}

fn terminate(group: Pid) -> io::Result<()> {
	match kill_process_group(group, Signal::KILL) {
		Ok(()) | Err(Errno::SRCH) => {}
		#[cfg(target_os = "macos")]
		Err(Errno::PERM)
			if rustix::io::retry_on_intr(|| {
				waitid(
					WaitId::Pid(group),
					WaitIdOptions::EXITED | WaitIdOptions::NOWAIT | WaitIdOptions::NOHANG,
				)
			})?
			.is_some() => {}
		Err(e) => return Err(e.into()),
	}
	#[cfg(target_os = "macos")]
	stop_session(group)?;
	Ok(())
}

#[cfg(target_os = "macos")]
fn stop_session(leader: Pid) -> io::Result<()> {
	use rustix::process::{getsid, kill_process};
	// XNU returns EPERM when killpg finds only the zombie leader. Check the
	// session for live members, including descendants in other groups. Propagate
	// permission errors for those processes even if killpg succeeded partially.
	// A process can fork between enumeration and SIGKILL. Keep the leader
	// waitable while checking fresh snapshots until the session is empty.
	let deadline = Instant::now() + Duration::from_secs(5);
	let mut pids = Vec::<i32>::new();
	loop {
		if Instant::now() >= deadline {
			return Err(io::Error::new(io::ErrorKind::TimedOut, "test session did not exit"));
		}
		let bytes = i32::try_from(std::mem::size_of_val(&pids[..])).map_err(io::Error::other)?;
		let ptr = if pids.is_empty() {
			std::ptr::null_mut()
		} else {
			pids.as_mut_ptr().cast()
		};
		// SAFETY: null asks for an estimate. Otherwise ptr has bytes writable bytes.
		let count = unsafe { libc::proc_listallpids(ptr, bytes) };
		if count <= 0 {
			return Err(io::Error::last_os_error());
		}
		if count as usize >= pids.len() {
			pids.resize(count as usize * 2, 0);
			continue;
		}
		let mut found = false;
		for pid in pids[..count as usize].iter().copied().filter_map(Pid::from_raw) {
			if pid == leader || getsid(Some(pid)) != Ok(leader) {
				continue;
			}
			found = true;
			match kill_process(pid, Signal::KILL) {
				Ok(()) | Err(Errno::SRCH) => {}
				Err(e) => return Err(e.into()),
			}
		}
		if !found {
			return Ok(());
		}
		thread::yield_now();
	}
}
