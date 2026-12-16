//! Linux tracing. Each traced process stops in every path syscall until a supervisor thread in this
//! process has read its arguments and lets it continue unchanged. The filter needs no privilege and no
//! user namespace, and it sees raw syscalls that an `LD_PRELOAD` shim would miss, from static binaries
//! and `rustix` alike.

use std::{
	ffi::OsString,
	fs, io,
	mem::MaybeUninit,
	os::{
		fd::{AsRawFd, OwnedFd, RawFd},
		unix::{
			ffi::{OsStrExt, OsStringExt},
			process::CommandExt,
		},
	},
	path::{Component, Path, PathBuf},
	process::Command,
	thread,
};

use rustix::{
	event::{PollFd, PollFlags},
	net::{AddressFamily, RecvAncillaryBuffer, RecvAncillaryMessage, RecvFlags, SocketFlags, SocketType},
};

use super::{Mutation, Observed, Read, Reads, absent, missing_entry};
use crate::{Child, Mounts, TestTrace};

mod reaper;
#[cfg(test)]
mod test;

#[cfg(target_arch = "x86_64")]
const ARCH: u32 = 0xc000_003e;
#[cfg(target_arch = "aarch64")]
const ARCH: u32 = 0xc000_00b7;

/// Linux assigns fchmodat2 number 452 on both x86_64 and aarch64. libc omits it on GNU aarch64.
const SYS_FCHMODAT2: libc::c_long = 452;

/// `SECCOMP_USER_NOTIF_FD_SYNC_WAKE_UP`, which the `libc` crate lacks.
const SYNC_WAKE_UP: libc::c_ulong = 1;

/// x32 syscalls share x86_64's audit arch, marked by this bit in the number.
#[cfg(target_arch = "x86_64")]
const X32: u32 = 0x4000_0000;

/// Where a syscall's path resolves from.
#[derive(Clone, Copy)]
enum Base {
	/// The calling thread's working directory.
	Cwd,
	/// The directory descriptor in this argument, or the working directory for `AT_FDCWD`.
	Dir(usize),
}

/// A path argument and the directory it is relative to.
#[derive(Clone, Copy)]
struct Arg {
	base: Base,
	path: usize,
}

const fn cwd(path: usize) -> Arg {
	Arg { base: Base::Cwd, path }
}

const fn at(dir: usize, path: usize) -> Arg {
	Arg {
		base: Base::Dir(dir),
		path,
	}
}

/// How the open flags of an open-like syscall are passed.
#[derive(Clone, Copy)]
enum Flags {
	Arg(usize),
	/// `openat2`'s `struct open_how`, whose first field is the flags.
	How(usize),
}

/// What a traced syscall does with its paths.
#[derive(Clone, Copy)]
enum Effect {
	Spawn,
	/// Opens the path, which writes it when the flags ask to.
	Open(Arg, Flags),
	/// Reads the path or its metadata, or runs it.
	Read(Arg),
	ReadLink(Arg),
	Unlink(Arg),
	/// Observes the link itself, unconditionally or with AT_SYMLINK_NOFOLLOW.
	LinkInfo(Arg, Option<usize>),
	/// Lists the directory open on the descriptor in this argument.
	List(usize),
	/// Creates, removes, or truncates the path.
	Write(Arg),
	InPlace(Arg),
	WriteFd,
	WriteAt,
	/// Creates a directory at the path.
	MakeDir(Arg),
	/// Moves the first path to the second.
	Rename(Arg, Arg),
	/// Links the second path to the file at the first.
	Link(Arg, Arg),
	/// Reaches files without a path syscall, so the trace cannot be whole.
	Untraceable(&'static str),
}

/// Every syscall the filter stops, with what it does. Anything else runs untraced.
const SYSCALLS: &[(libc::c_long, Effect)] = &[
	#[cfg(target_arch = "x86_64")]
	(libc::SYS_fork, Effect::Spawn),
	#[cfg(target_arch = "x86_64")]
	(libc::SYS_vfork, Effect::Spawn),
	(libc::SYS_clone, Effect::Spawn),
	(libc::SYS_clone3, Effect::Spawn),
	#[cfg(target_arch = "x86_64")]
	(libc::SYS_open, Effect::Open(cwd(0), Flags::Arg(1))),
	(libc::SYS_openat, Effect::Open(at(0, 1), Flags::Arg(2))),
	(libc::SYS_openat2, Effect::Open(at(0, 1), Flags::How(2))),
	#[cfg(target_arch = "x86_64")]
	(libc::SYS_creat, Effect::Write(cwd(0))),
	#[cfg(target_arch = "x86_64")]
	(libc::SYS_stat, Effect::Read(cwd(0))),
	#[cfg(target_arch = "x86_64")]
	(libc::SYS_lstat, Effect::LinkInfo(cwd(0), None)),
	(libc::SYS_newfstatat, Effect::LinkInfo(at(0, 1), Some(3))),
	(libc::SYS_statx, Effect::LinkInfo(at(0, 1), Some(2))),
	#[cfg(target_arch = "x86_64")]
	(libc::SYS_access, Effect::Read(cwd(0))),
	(libc::SYS_faccessat, Effect::Read(at(0, 1))),
	(libc::SYS_faccessat2, Effect::Read(at(0, 1))),
	#[cfg(target_arch = "x86_64")]
	(libc::SYS_readlink, Effect::ReadLink(cwd(0))),
	(libc::SYS_readlinkat, Effect::ReadLink(at(0, 1))),
	(libc::SYS_execve, Effect::Read(cwd(0))),
	(libc::SYS_execveat, Effect::Read(at(0, 1))),
	#[cfg(target_arch = "x86_64")]
	(libc::SYS_getdents, Effect::List(0)),
	(libc::SYS_getdents64, Effect::List(0)),
	#[cfg(target_arch = "x86_64")]
	(libc::SYS_mkdir, Effect::MakeDir(cwd(0))),
	(libc::SYS_mkdirat, Effect::MakeDir(at(0, 1))),
	#[cfg(target_arch = "x86_64")]
	(libc::SYS_rmdir, Effect::Write(cwd(0))),
	#[cfg(target_arch = "x86_64")]
	(libc::SYS_unlink, Effect::Unlink(cwd(0))),
	(libc::SYS_unlinkat, Effect::Unlink(at(0, 1))),
	(libc::SYS_truncate, Effect::InPlace(cwd(0))),
	(libc::SYS_ftruncate, Effect::WriteFd),
	(libc::SYS_fchmod, Effect::WriteFd),
	(libc::SYS_fchown, Effect::WriteFd),
	(libc::SYS_fallocate, Effect::WriteFd),
	(libc::SYS_fsetxattr, Effect::WriteFd),
	(libc::SYS_fremovexattr, Effect::WriteFd),
	(libc::SYS_setxattr, Effect::InPlace(cwd(0))),
	(libc::SYS_lsetxattr, Effect::InPlace(cwd(0))),
	(libc::SYS_removexattr, Effect::InPlace(cwd(0))),
	(libc::SYS_lremovexattr, Effect::InPlace(cwd(0))),
	(libc::SYS_fchmodat, Effect::WriteAt),
	(SYS_FCHMODAT2, Effect::WriteAt),
	(libc::SYS_fchownat, Effect::WriteAt),
	(libc::SYS_utimensat, Effect::WriteAt),
	#[cfg(target_arch = "x86_64")]
	(libc::SYS_chmod, Effect::InPlace(cwd(0))),
	#[cfg(target_arch = "x86_64")]
	(libc::SYS_chown, Effect::InPlace(cwd(0))),
	#[cfg(target_arch = "x86_64")]
	(libc::SYS_lchown, Effect::InPlace(cwd(0))),
	#[cfg(target_arch = "x86_64")]
	(libc::SYS_utime, Effect::InPlace(cwd(0))),
	#[cfg(target_arch = "x86_64")]
	(libc::SYS_utimes, Effect::InPlace(cwd(0))),
	#[cfg(target_arch = "x86_64")]
	(libc::SYS_futimesat, Effect::WriteAt),
	#[cfg(target_arch = "x86_64")]
	(libc::SYS_rename, Effect::Rename(cwd(0), cwd(1))),
	(libc::SYS_renameat, Effect::Rename(at(0, 1), at(2, 3))),
	(libc::SYS_renameat2, Effect::Rename(at(0, 1), at(2, 3))),
	#[cfg(target_arch = "x86_64")]
	(libc::SYS_link, Effect::Link(cwd(0), cwd(1))),
	(libc::SYS_linkat, Effect::Link(at(0, 1), at(2, 3))),
	#[cfg(target_arch = "x86_64")]
	(libc::SYS_symlink, Effect::Write(cwd(1))),
	(libc::SYS_symlinkat, Effect::Write(at(1, 2))),
	(libc::SYS_io_uring_setup, Effect::Untraceable("io_uring")),
];

/// A process tree being traced.
pub struct Trace {
	supervisor: thread::JoinHandle<io::Result<Reads>>,
}

#[derive(Clone, Copy)]
enum Mode {
	Replay(Option<u64>),
	Compiler,
	Test,
	Coverage,
}

impl Mode {
	fn is_test(self) -> bool {
		matches!(self, Self::Test | Self::Coverage)
	}
}

// The jobserver crate reopens the inherited pipe at /dev/fd/N for an independent
// file description. Check both ends here and the tracee's pipe again at open,
// since a child may already have reused that descriptor for a regular file.
fn pipe(path: &Path) -> Option<u64> {
	let link = fs::read_link(path).ok()?;
	link.to_str()?.strip_prefix("pipe:[")?.strip_suffix(']')?.parse().ok()
}

fn jobserver(command: &Command) -> Option<u64> {
	let flags = command.get_envs().find(|(name, _)| *name == "CARGO_MAKEFLAGS")?.1?;
	let auth = flags
		.to_str()?
		.split_whitespace()
		.rev()
		.find_map(|arg| arg.strip_prefix("--jobserver-auth="))?;
	let (read, write) = auth.split_once(',')?;
	let end = |fd: &str| pipe(Path::new(&format!("/proc/self/fd/{}", fd.parse::<u32>().ok()?)));
	let id = end(read)?;
	(end(write)? == id).then_some(id)
}

impl Trace {
	/// Check that this process can trace a child here: the kernel supports seccomp user notification, no
	/// filter already on this process holds a listener, and the supervisor may read a child's memory. A
	/// caller picks traced or untraced execution from this once, at setup.
	pub fn probe() -> io::Result<()> {
		// Before 5.8 a listener never reports that no process holds its filter, so the supervisor could
		// not tell when to stop, and before 5.5 it cannot let a syscall continue.
		let release = rustix::system::uname();
		let release = release.release().to_string_lossy();
		let mut version = release
			.split(|c: char| !c.is_ascii_digit())
			.map(|part| part.parse::<u32>());
		if !matches!((version.next(), version.next()), (Some(Ok(major)), Some(Ok(minor))) if (major, minor) >= (5, 8)) {
			return Err(io::Error::new(
				io::ErrorKind::Unsupported,
				format!("Linux {release} predates seccomp listeners that report an unused filter (5.8)"),
			));
		}
		let filter = filter(Mode::Replay(None));
		let (parent, child) = pair()?;
		let child_fd = child.as_raw_fd();
		// SAFETY: the forked child makes only raw syscalls on memory allocated before the fork, then `_exit`s
		// without unwinding, so no lock another thread held at the fork is touched.
		let pid = unsafe { libc::fork() };
		if pid == 0 {
			// SAFETY: as above; `access` takes a NUL-terminated static string.
			let ok = install(&filter, child_fd).is_ok() && unsafe { libc::access(c"/".as_ptr(), libc::F_OK) } == 0;
			// SAFETY: `_exit` ends the child without running this process's destructors or atexit handlers.
			unsafe { libc::_exit(if ok { 0 } else { 1 }) }
		}
		drop(child);
		if pid < 0 {
			return Err(io::Error::last_os_error());
		}
		let supervisor = thread::spawn(move || supervise(parent, None, Mode::Replay(None)));
		let mut status = 0;
		loop {
			// SAFETY: `pid` is this process's own unreaped child, and `status` is a valid out pointer.
			if unsafe { libc::waitpid(pid, &mut status, 0) } == pid {
				break;
			}
			let error = io::Error::last_os_error();
			if error.kind() != io::ErrorKind::Interrupted {
				return Err(error);
			}
		}
		let reads = supervisor
			.join()
			.map_err(|_| io::Error::other("the trace supervisor panicked"))??;
		if !(libc::WIFEXITED(status) && libc::WEXITSTATUS(status) == 0) {
			return Err(io::Error::other("a child could not install a seccomp listener"));
		}
		if !reads.read.contains_key(Path::new("/")) {
			return Err(io::Error::other("the supervisor did not see a traced syscall"));
		}
		Ok(())
	}

	/// Trace a command and its descendants. A private subreaper keeps orphans below the supervisor
	/// so it may still read their memory under Yama's `ptrace_scope=1`.
	pub fn spawn(command: Command) -> io::Result<(Child, Self)> {
		Self::spawn_in(command, None)
	}

	pub(crate) fn spawn_in(command: Command, mounts: Option<Mounts>) -> io::Result<(Child, Self)> {
		let pipe = jobserver(&command);
		Self::start(command, mounts, Mode::Replay(pipe))
	}

	/// Trace a compiler whose inputs are classified at submission, never replayed as a script or test.
	pub fn compiler(mut command: Command, mounts: Option<Mounts>) -> io::Result<(Child, Self)> {
		if let Some(mounts) = &mounts {
			mounts.configure_cwd(&mut command)?;
		}
		Self::start(command, mounts, Mode::Compiler)
	}

	fn start(mut command: Command, mounts: Option<Mounts>, mode: Mode) -> io::Result<(Child, Self)> {
		let filter = filter(mode);
		let (parent, child) = pair()?;
		let child_fd = child.as_raw_fd();
		let (reader, writer) = std::os::unix::net::UnixStream::pair()?;
		// The supervisor must answer execve before spawn can return the reaper. Give it ownership
		// afterwards so even a dropped trace leaves no zombie.
		let (send, receive) = std::sync::mpsc::channel::<std::process::Child>();
		let supervisor = thread::spawn(move || {
			let reads = supervise(parent, mounts, mode);
			if let Ok(mut reaper) = receive.recv() {
				let status = reaper.wait()?;
				if !status.success() {
					return Err(io::Error::other(format!("trace reaper failed: {status}")));
				}
			}
			reads
		});
		// SAFETY: both hooks use only raw syscalls and preallocated storage. Only the command
		// returns to std's exec path, preserving its error reporting and pipe setup.
		unsafe {
			command.pre_exec(move || {
				reaper::start(&writer)?;
				install(&filter, child_fd)
			});
		}
		let spawned = command.spawn();
		drop(child);
		match spawned {
			Ok(mut reaper) => {
				let child = Child::traced(&mut reaper, reader);
				if let Err(mut error) = send.send(reaper) {
					drop(child);
					error.0.wait()?;
					return Err(io::Error::other("the trace supervisor panicked"));
				}
				Ok((child, Self { supervisor }))
			}
			Err(error) => {
				drop(send);
				let _ = supervisor.join();
				Err(error)
			}
		}
	}

	/// Timed tests already have a private subreaper. Install the filter
	/// after its fork so timeout and cancellation still reach the whole tree.
	pub(crate) fn test<'a>(
		command: &mut Command,
		mounts: Option<Mounts>,
		trace: TestTrace<'a>,
	) -> io::Result<(&'a mut Option<Reads>, Self)> {
		let (slot, mode) = match trace {
			TestTrace::Verdict(slot) => (slot, Mode::Test),
			TestTrace::Coverage(slot) => (slot, Mode::Coverage),
		};
		let filter = filter(mode);
		let (parent, child) = pair()?;
		let supervisor = thread::spawn(move || supervise(parent, mounts, mode));
		// SAFETY: install uses only preallocated storage and raw syscalls.
		unsafe {
			command.pre_exec(move || install(&filter, child.as_raw_fd()));
		}
		Ok((slot, Self { supervisor }))
	}

	/// Wait for this tree's reaper and return what the tree touched. A tree that reached files
	/// without a path syscall the filter stops fails.
	pub fn finish(self) -> io::Result<Reads> {
		self.supervisor
			.join()
			.map_err(|_| io::Error::other("the trace supervisor panicked"))?
	}
}

fn pair() -> io::Result<(OwnedFd, OwnedFd)> {
	Ok(rustix::net::socketpair(
		AddressFamily::UNIX,
		SocketType::SEQPACKET,
		SocketFlags::CLOEXEC,
		None,
	)?)
}

/// Stop path operations and foreign ABIs. Only coverage needs process creation events.
fn filter(mode: Mode) -> Vec<libc::sock_filter> {
	let op = |code: u32, k: u32, jt: u8, jf: u8| libc::sock_filter {
		code: code as u16,
		jt,
		jf,
		k,
	};
	let load = |offset: u32| op(libc::BPF_LD | libc::BPF_W | libc::BPF_ABS, offset, 0, 0);
	let ret = |action: u32| op(libc::BPF_RET | libc::BPF_K, action, 0, 0);
	let notify = ret(libc::SECCOMP_RET_USER_NOTIF);
	// `struct seccomp_data` starts with the syscall number, then the audit arch. Each test either falls
	// through to the notify after it or skips that notify.
	let mut program = vec![
		load(4),
		op(libc::BPF_JMP | libc::BPF_JEQ | libc::BPF_K, ARCH, 1, 0),
		notify,
		load(0),
	];
	#[cfg(target_arch = "x86_64")]
	program.extend([op(libc::BPF_JMP | libc::BPF_JGE | libc::BPF_K, X32, 0, 1), notify]);
	for (number, effect) in SYSCALLS {
		if !matches!(mode, Mode::Coverage) && matches!(effect, Effect::Spawn) {
			continue;
		}
		program.extend([
			op(libc::BPF_JMP | libc::BPF_JEQ | libc::BPF_K, *number as u32, 0, 1),
			notify,
		]);
	}
	program.push(ret(libc::SECCOMP_RET_ALLOW));
	program
}

/// In the child before `execve`: install the filter with a listener and send the listener to the
/// supervisor. Only raw syscalls, since the child of a multithreaded fork may not allocate or lock.
fn install(filter: &[libc::sock_filter], socket: RawFd) -> io::Result<()> {
	// SAFETY: `PR_SET_NO_NEW_PRIVS` takes plain integer arguments.
	if unsafe { libc::prctl(libc::PR_SET_NO_NEW_PRIVS, 1, 0, 0, 0) } != 0 {
		return Err(io::Error::last_os_error());
	}
	let program = libc::sock_fprog {
		len: filter.len() as u16,
		filter: filter.as_ptr().cast_mut(),
	};
	// SAFETY: `program` points at `filter`, which outlives the call, and the kernel copies it.
	let listener = unsafe {
		libc::syscall(
			libc::SYS_seccomp,
			libc::SECCOMP_SET_MODE_FILTER,
			libc::SECCOMP_FILTER_FLAG_NEW_LISTENER,
			&program,
		)
	};
	if listener < 0 {
		return Err(io::Error::last_os_error());
	}
	let listener = listener as RawFd;
	// One `SCM_RIGHTS` message carrying the listener, built on the stack.
	let mut control = [0u64; 4];
	let mut byte = 0u8;
	let mut iov = libc::iovec {
		iov_base: (&raw mut byte).cast(),
		iov_len: 1,
	};
	// SAFETY: a zeroed `msghdr` is valid, and every pointer set below outlives `sendmsg`. `control` is
	// 8-aligned and 32 bytes, more than `CMSG_SPACE` of one descriptor, so the header fits.
	let sent = unsafe {
		let mut message: libc::msghdr = std::mem::zeroed();
		message.msg_iov = &mut iov;
		message.msg_iovlen = 1;
		message.msg_control = control.as_mut_ptr().cast();
		message.msg_controllen = libc::CMSG_SPACE(size_of::<RawFd>() as u32) as _;
		let header = libc::CMSG_FIRSTHDR(&message);
		(*header).cmsg_level = libc::SOL_SOCKET;
		(*header).cmsg_type = libc::SCM_RIGHTS;
		(*header).cmsg_len = libc::CMSG_LEN(size_of::<RawFd>() as u32) as _;
		libc::CMSG_DATA(header).cast::<RawFd>().write_unaligned(listener);
		libc::sendmsg(socket, &message, 0)
	};
	let error = io::Error::last_os_error();
	// SAFETY: both descriptors are this child's own, and nothing uses them after.
	unsafe {
		libc::close(listener);
		libc::close(socket);
	}
	if sent < 0 {
		return Err(error);
	}
	Ok(())
}

/// Receive the listener, then answer every stopped syscall until no process holding the filter remains.
fn supervise(socket: OwnedFd, mounts: Option<Mounts>, mode: Mode) -> io::Result<Reads> {
	let listener = receive(&socket)?;
	drop(socket);
	// Since Linux 6.6, a stopped process and this thread hand the CPU straight to each other rather than
	// each waiting to be scheduled, which cut a traced syscall's added cost by about 40%. Earlier kernels
	// refuse the flag and answer the same notifications, only slower.
	// SAFETY: `SET_FLAGS` takes the flags by value.
	unsafe {
		libc::ioctl(listener.as_raw_fd(), libc::SECCOMP_IOCTL_NOTIF_SET_FLAGS, SYNC_WAKE_UP);
	}
	let mut reads = Reads::default();
	let mut execs = if mode.is_test() { 2usize } else { 0 };
	let mut untraceable = None;
	loop {
		let mut fds = [PollFd::new(&listener, PollFlags::IN)];
		match rustix::event::poll(&mut fds, None) {
			Ok(_) => {}
			Err(rustix::io::Errno::INTR) => continue,
			Err(error) => return Err(error.into()),
		}
		let events = fds[0].revents();
		if events.contains(PollFlags::IN) {
			// The kernel refuses a buffer that is not zeroed.
			let mut notification = MaybeUninit::<libc::seccomp_notif>::zeroed();
			// SAFETY: `RECV` fills a `seccomp_notif`, the size its request number encodes.
			if unsafe {
				libc::ioctl(
					listener.as_raw_fd(),
					libc::SECCOMP_IOCTL_NOTIF_RECV,
					notification.as_mut_ptr(),
				)
			} != 0
			{
				let error = io::Error::last_os_error();
				// The stopped process died, or a signal interrupted the wait.
				match error.raw_os_error() {
					Some(libc::ENOENT | libc::EINTR) => continue,
					_ => return Err(error),
				}
			}
			// SAFETY: `RECV` succeeded, so it initialized the notification.
			let notification = unsafe { notification.assume_init() };
			// The timed supervisor starts one single-threaded sandbox helper.
			// Start recording at its exec of the test. The executable is a declared
			// input, so only subsequent opens of it are runtime dependencies.
			let skip = execs != 0;
			if skip && notification.data.nr as libc::c_long == libc::SYS_execve {
				execs -= 1;
			}
			if matches!(mode, Mode::Coverage) && !skip {
				// Only a thread shares the parent's guard updates until process exit.
				let flags = notification.data.args[0];
				reads.subprocess |= match libc::c_long::from(notification.data.nr) {
					libc::SYS_execve | libc::SYS_execveat => true,
					#[cfg(target_arch = "x86_64")]
					libc::SYS_fork | libc::SYS_vfork => true,
					libc::SYS_clone => flags & libc::CLONE_THREAD as u64 == 0,
					libc::SYS_clone3 => {
						!read_u64(notification.pid as _, flags).is_ok_and(|f| f & libc::CLONE_THREAD as u64 != 0)
					}
					_ => false,
				};
			}
			let found: Vec<_> = if skip {
				Ok(Vec::new())
			} else {
				record(&notification, mounts.as_ref(), mode)
			}
			.unwrap_or_else(|reason| {
				untraceable.get_or_insert(reason);
				Vec::new()
			})
			.into_iter()
			.filter_map(|(slot, path)| slot.observe(&path, &reads, mode).map(|change| (change, path)))
			.collect();
			let response = libc::seccomp_notif_resp {
				id: notification.id,
				val: 0,
				error: 0,
				flags: libc::SECCOMP_USER_NOTIF_FLAG_CONTINUE as u32,
			};
			// SAFETY: `SEND` reads a `seccomp_notif_resp`.
			if unsafe { libc::ioctl(listener.as_raw_fd(), libc::SECCOMP_IOCTL_NOTIF_SEND, &response) } == 0 {
				// `SEND` succeeds only while the process is still stopped in this syscall, so what `record`
				// read was this process's, not one that reused its id.
				for (change, path) in found {
					let probe = matches!(change, Change::Probe(_));
					match change {
						Change::Read(observed) | Change::Probe(observed) => {
							reads
								.read
								.entry(path)
								.and_modify(|prior| {
									prior.probe |= probe;
									if prior.observed != observed {
										prior.observed = Observed::Unsupported("inconsistent observations");
									}
								})
								.or_insert(Read { observed, probe });
						}
						Change::Listed => {
							reads.listed.insert(path);
						}
						Change::Created => {
							reads.created.insert(path);
						}
						Change::InPlace => {
							reads.in_place.insert(path);
						}
						Change::Write(mutation) => {
							reads.written.insert(path, mutation);
						}
					}
				}
			} else {
				let error = io::Error::last_os_error();
				// A stopped process that died meanwhile needs no answer. Any other failure would leave it
				// stopped for good, so closing the listener fails its syscall instead.
				if error.raw_os_error() != Some(libc::ENOENT) {
					return Err(error);
				}
			}
		} else if events.intersects(PollFlags::HUP | PollFlags::ERR) {
			break;
		}
	}
	if execs != 0 {
		return Err(io::Error::other("test did not exec"));
	}
	match untraceable {
		Some(reason) => Err(io::Error::other(reason)),
		None => Ok(reads),
	}
}

fn receive(socket: &OwnedFd) -> io::Result<OwnedFd> {
	let mut space = [MaybeUninit::uninit(); rustix::cmsg_space!(ScmRights(1))];
	let mut control = RecvAncillaryBuffer::new(&mut space);
	let mut byte = [0u8; 1];
	let received = rustix::net::recvmsg(
		socket,
		&mut [io::IoSliceMut::new(&mut byte)],
		&mut control,
		RecvFlags::CMSG_CLOEXEC,
	)?;
	if received.bytes == 0 {
		return Err(io::Error::other(
			"the child exited before installing its seccomp filter",
		));
	}
	for message in control.drain() {
		if let RecvAncillaryMessage::ScmRights(mut fds) = message
			&& let Some(fd) = fds.next()
		{
			return Ok(fd);
		}
	}
	Err(io::Error::other("the child sent no seccomp listener"))
}

/// One stopped syscall's paths, or why the trace cannot be whole.
fn record(
	notification: &libc::seccomp_notif,
	mounts: Option<&Mounts>,
	mode: Mode,
) -> Result<Vec<(Slot, PathBuf)>, String> {
	let data = &notification.data;
	if data.arch != ARCH {
		return Err(format!(
			"a traced process made a syscall of a foreign ABI ({:#x})",
			data.arch
		));
	}
	// A scratch symlink can point at a real fixture and disappear before replay.
	// The tracer records names, so it cannot prove the target of that read.
	let number = libc::c_long::from(data.nr);
	let symlink = number == libc::SYS_symlinkat;
	#[cfg(target_arch = "x86_64")]
	let symlink = symlink || number == libc::SYS_symlink;
	if mode.is_test() && symlink {
		return Err("test created a symbolic link".into());
	}
	let Some(effect) = SYSCALLS.iter().find(|(nr, _)| *nr == number).map(|(_, effect)| *effect) else {
		return Err(format!("a traced process made an x32 syscall ({:#x})", data.nr));
	};
	let pid = notification.pid as libc::pid_t;
	let host = |path| match mounts {
		Some(mounts) => mounts.host(path),
		None => path,
	};
	let named = |arg: Arg| resolve(pid, &data.args, arg).map(|path| path.map(host));
	let mut found: Vec<(Slot, PathBuf)> = Vec::new();
	match effect {
		Effect::Spawn => {}
		Effect::Untraceable(what) => return Err(format!("a traced process used {what}")),
		Effect::Open(arg, flags) => {
			let flags = match flags {
				Flags::Arg(index) => data.args[index],
				Flags::How(index) => match read_u64(pid, data.args[index]) {
					Ok(flags) => flags,
					// As for a path: a bad pointer fails the syscall itself, and a dead process opens nothing.
					Err(error) if matches!(error.raw_os_error(), Some(libc::EFAULT | libc::ESRCH)) => {
						return Ok(Vec::new());
					}
					Err(error) => return Err(format!("reading a traced process's memory: {error}")),
				},
			} as libc::c_int;
			if let Some(path) = named(arg)? {
				if let Mode::Replay(Some(id)) = mode
					&& let Ok(fd) = path.strip_prefix("/dev/fd")
					&& let Some(fd) = fd.to_str().and_then(|fd| fd.parse::<u32>().ok())
					&& pipe(Path::new(&format!("/proc/{pid}/fd/{fd}"))) == Some(id)
				{
					return Ok(Vec::new());
				}
				// A read-write open is both a compiler dependency and a possible replay side effect.
				let read_only = flags & (libc::O_ACCMODE | libc::O_CREAT) == libc::O_RDONLY;
				let existing = (!read_only && flags & libc::O_ACCMODE != libc::O_WRONLY && flags & libc::O_TRUNC == 0)
					.then(|| fs::metadata(&path).ok())
					.flatten();
				let exclusive = libc::O_CREAT | libc::O_EXCL;
				let slot = if flags & exclusive == exclusive && missing_entry(&path) {
					Slot::Exclusive
				} else if read_only && flags & libc::O_TRUNC == 0 || existing.is_some() {
					// Shells probe their controlling terminal with O_RDWR. Only regular files
					// can hold persistent build inputs whose contents this open could replace.
					if flags & libc::O_ACCMODE == libc::O_RDWR && existing.is_some_and(|meta| meta.is_file()) {
						found.push((Slot::Possible, path.clone()));
					}
					Slot::Read
				} else if path == Path::new("/dev/null") {
					// Discarding output has no replay effect. Metadata changes are traced separately.
					return Ok(Vec::new());
				} else {
					Slot::OpenWrite
				};
				found.push((slot, path));
			}
		}
		Effect::ReadLink(arg) => found.extend(named(arg)?.map(|path| (Slot::ReadLink, path))),
		Effect::Unlink(arg) => found.extend(named(arg)?.map(|path| (Slot::Unlink, path))),
		Effect::Read(arg) => found.extend(named(arg)?.map(|path| (Slot::Read, path))),
		Effect::LinkInfo(arg, flags) => {
			let link = flags.is_none_or(|index| data.args[index] as i32 & libc::AT_SYMLINK_NOFOLLOW != 0);
			found.extend(named(arg)?.map(|path| (if link { Slot::LinkInfo } else { Slot::Read }, path)));
		}
		Effect::Write(arg) => found.extend(named(arg)?.map(|path| (Slot::Written, path))),
		Effect::InPlace(arg) => found.extend(named(arg)?.map(|path| (Slot::Possible, path))),
		Effect::WriteFd | Effect::WriteAt => {
			// futimens passes NULL to utimensat. AT_EMPTY_PATH also names the descriptor.
			let path = if matches!(effect, Effect::WriteAt) && data.args[1] != 0 {
				named(at(0, 1))?
			} else {
				None
			};
			if let Some(path) = path {
				found.push((Slot::Possible, path));
			} else {
				let fd = data.args[0] as libc::c_int;
				let path = if fd == libc::AT_FDCWD {
					link(&format!("/proc/{pid}/cwd"))?
				} else {
					descriptor(pid, fd)?
				};
				found.extend(path.map(|path| (Slot::Possible, host(path))));
			}
		}
		Effect::MakeDir(arg) => {
			if let Some(path) = named(arg)? {
				// A path that is already there fails `mkdir`, which then only looked at it, and a directory there
				// holds what others put in it.
				if fs::symlink_metadata(&path).is_err_and(|error| absent(&error)) {
					found.push((Slot::Created, path.clone()));
					found.push((Slot::Written, path));
				} else {
					found.push((Slot::Read, path));
				}
			}
		}
		Effect::Rename(from, to) => {
			found.extend(named(from)?.map(|path| (Slot::Written, path)));
			found.extend(named(to)?.map(|path| (Slot::Written, path)));
		}
		Effect::Link(from, to) => {
			found.extend(named(from)?.map(|path| (Slot::Read, path)));
			found.extend(named(to)?.map(|path| (Slot::Written, path)));
		}
		Effect::List(fd) => {
			if let Some(path) = descriptor(pid, data.args[fd] as libc::c_int)? {
				found.push((Slot::Listed, host(path)));
			}
		}
	}
	Ok(found)
}

// Sample while the syscall is still stopped. Only commit observations once SEND validates its id.
enum Change {
	InPlace,
	Read(Observed),
	Probe(Observed),
	Write(Mutation),
	Listed,
	Created,
}

impl Slot {
	fn observe(self, path: &Path, reads: &Reads, mode: Mode) -> Option<Change> {
		// Compiles only consume Reads::inputs. Avoid statting every occurrence here and again
		// after rustc exits. Still preserve a no-follow probe even after an ordinary read.
		if matches!(mode, Mode::Compiler) {
			let deferred = Observed::Unsupported("compiler-only observation");
			return match self {
				Self::Possible => Some(Change::InPlace),
				Self::Read => (!reads.read.contains_key(path)).then_some(Change::Read(deferred)),
				Self::ReadLink | Self::LinkInfo => (!reads.probed(path)).then_some(Change::Probe(deferred)),
				Self::Created => Some(Change::Created),
				Self::Listed => Some(Change::Listed),
				_ => Some(Change::Write(Mutation::External)),
			};
		}
		if reads.written.get(path) == Some(&Mutation::Temporary)
			&& fs::symlink_metadata(path).is_ok_and(|meta| meta.is_file())
		{
			match self {
				Self::Read | Self::ReadLink | Self::LinkInfo | Self::OpenWrite | Self::Possible => return None,
				Self::Unlink => return Some(Change::Write(Mutation::Removed)),
				_ => {}
			}
		}
		Some(match self {
			Self::Possible => Change::InPlace,
			Self::Read => Change::Read(Observed::at(path)),
			Self::ReadLink => Change::Probe(Observed::classify(path, true)),
			Self::LinkInfo if missing_entry(path) => Change::Probe(Observed::Absent),
			Self::LinkInfo => Change::Read(Observed::Unsupported("unsupported link probe")),
			Self::Listed => Change::Listed,
			Self::Created => Change::Created,
			// Only an exclusive create on a missing entry establishes ownership.
			Self::Exclusive
				if !reads.written.contains_key(path)
					&& Observed::at(path) == Observed::Absent
					&& missing_entry(path) =>
			{
				Change::Write(Mutation::Temporary)
			}
			Self::Exclusive | Self::OpenWrite | Self::Written | Self::Unlink => Change::Write(Mutation::External),
		})
	}
}

enum Slot {
	Possible,
	ReadLink,
	Exclusive,
	OpenWrite,
	Unlink,
	Read,
	LinkInfo,
	Listed,
	Written,
	Created,
}

/// The absolute path a syscall argument names, or `None` for an empty path (an operation on the
/// descriptor itself, which its open recorded) or a process that is gone.
fn resolve(pid: libc::pid_t, args: &[u64; 6], arg: Arg) -> Result<Option<PathBuf>, String> {
	let path = match read_path(pid, args[arg.path]) {
		Ok(path) => path,
		// A bad pointer fails the syscall itself, and a dead process reads nothing.
		Err(error) if matches!(error.raw_os_error(), Some(libc::EFAULT | libc::ESRCH)) => return Ok(None),
		Err(error) => return Err(format!("reading a traced process's memory: {error}")),
	};
	if path.is_empty() {
		return Ok(None);
	}
	let path = PathBuf::from(path);
	if path.is_absolute() {
		return Ok(Some(normal(path)));
	}
	let base = match arg.base {
		Base::Dir(index) if args[index] as libc::c_int != libc::AT_FDCWD => {
			descriptor(pid, args[index] as libc::c_int)?
		}
		_ => link(&format!("/proc/{pid}/cwd"))?,
	};
	Ok(base.map(|base| normal(base.join(path))))
}

/// The path open on a process's descriptor, or `None` when it is gone or is not a path, such as a pipe.
fn descriptor(pid: libc::pid_t, fd: libc::c_int) -> Result<Option<PathBuf>, String> {
	link(&format!("/proc/{pid}/fd/{fd}"))
}

fn link(proc: &str) -> Result<Option<PathBuf>, String> {
	match fs::read_link(proc) {
		Ok(path) if path.is_absolute() => Ok(Some(path)),
		Ok(_) => Ok(None),
		Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(None),
		Err(error) => Err(format!("reading {proc}: {error}")),
	}
}

/// An absolute path with `.` components and repeated or trailing separators dropped. `..` stays, since a
/// symlink before it decides where it leads. Most paths are already so, and are kept without rebuilding
/// them.
pub(super) fn normal(path: PathBuf) -> PathBuf {
	let bytes = path.as_os_str().as_bytes();
	let messy = bytes.len() > 1 && bytes.ends_with(b"/")
		|| bytes.ends_with(b"/.")
		|| bytes.windows(2).any(|pair| pair == b"//")
		|| bytes.windows(3).any(|triple| triple == b"/./");
	if !messy {
		return path;
	}
	path.components().filter(|part| *part != Component::CurDir).collect()
}

/// A NUL-terminated string from another process, read a page at most at a time so an unmapped page past
/// its end does not fail the read.
fn read_path(pid: libc::pid_t, mut address: u64) -> io::Result<OsString> {
	const PAGE: u64 = 4096;
	let mut path = Vec::new();
	let mut buffer = [0u8; PAGE as usize];
	// Most paths are short, so the first read copies only a little of the page.
	let mut chunk = 256;
	while path.len() <= libc::PATH_MAX as usize {
		let len = (PAGE - address % PAGE).min(chunk) as usize;
		chunk = PAGE;
		let read = read_memory(pid, address, &mut buffer[..len])?;
		if let Some(end) = buffer[..read].iter().position(|&byte| byte == 0) {
			path.extend_from_slice(&buffer[..end]);
			return Ok(OsString::from_vec(path));
		}
		path.extend_from_slice(&buffer[..read]);
		address += read as u64;
	}
	Err(io::Error::from_raw_os_error(libc::ENAMETOOLONG))
}

fn read_u64(pid: libc::pid_t, address: u64) -> io::Result<u64> {
	let mut bytes = [0u8; 8];
	if read_memory(pid, address, &mut bytes)? != bytes.len() {
		return Err(io::Error::from_raw_os_error(libc::EFAULT));
	}
	Ok(u64::from_ne_bytes(bytes))
}

fn read_memory(pid: libc::pid_t, address: u64, buffer: &mut [u8]) -> io::Result<usize> {
	let local = libc::iovec {
		iov_base: buffer.as_mut_ptr().cast(),
		iov_len: buffer.len(),
	};
	let remote = libc::iovec {
		iov_base: address as *mut libc::c_void,
		iov_len: buffer.len(),
	};
	// SAFETY: `local` describes `buffer`, which the kernel writes at most `buffer.len()` bytes of, and the
	// remote range is only read, from the other process.
	let read = unsafe { libc::process_vm_readv(pid, &local, 1, &remote, 1, 0) };
	match read {
		0 => Err(io::Error::from_raw_os_error(libc::EFAULT)),
		read if read > 0 => Ok(read as usize),
		_ => Err(io::Error::last_os_error()),
	}
}
