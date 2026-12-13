use std::{
	ffi::{CStr, CString},
	fs, io,
	os::unix::{
		ffi::OsStrExt,
		fs::{PermissionsExt, symlink},
		process::CommandExt,
	},
	path::{Path, PathBuf},
	process::Command,
	ptr,
	sync::Arc,
};

/// Build the directory skeleton and allocate every syscall argument before forking.
pub(super) struct Plan {
	_root: tempfile::TempDir,
	root: CString,
	cwd: CString,
	uid: String,
	gid: String,
	binds: Vec<(CString, CString, libc::c_ulong)>,
}

impl Plan {
	pub fn new(paths: &[(&str, PathBuf)], cwd: &Path) -> io::Result<Self> {
		let dir = tempfile::Builder::new()
			.prefix(".vango-root")
			.permissions(fs::Permissions::from_mode(0o700))
			.tempdir()?;
		let root = dir.path().canonicalize()?;
		let mut binds = Vec::new();
		let mut bind = |source: &Path, destination: &Path, recursive: bool| -> io::Result<()> {
			if !source.is_absolute() {
				return Err(io::ErrorKind::InvalidInput.into());
			}
			let flags = if recursive {
				libc::MS_BIND | libc::MS_REC
			} else {
				libc::MS_BIND
			};
			binds.push((
				CString::new(source.as_os_str().as_bytes())?,
				CString::new(destination.as_os_str().as_bytes())?,
				flags,
			));
			Ok(())
		};
		// Preserve top-level symlinks (e.g. /lib -> usr/lib) and submounts (e.g. /nix/store).
		fs::create_dir(root.join("vango"))?;
		for entry in fs::read_dir("/")? {
			let entry = entry?;
			let name = PathBuf::from(entry.file_name());
			if name == Path::new("vango") {
				continue;
			}
			let dest = root.join(&name);
			let kind = entry.file_type()?;
			if kind.is_symlink() {
				symlink(fs::read_link(entry.path())?, dest)?;
			} else {
				if kind.is_dir() {
					fs::create_dir(dest)?;
				} else {
					fs::File::create_new(dest)?;
				}
				bind(&entry.path(), &name, kind.is_dir())?;
			}
		}
		for (guest, host) in paths {
			let guest = Path::new(guest.trim_start_matches('/'));
			fs::create_dir(root.join(guest))?;
			bind(host, guest, true)?;
		}
		let uid = rustix::process::geteuid().as_raw();
		let gid = rustix::process::getegid().as_raw();
		Ok(Self {
			_root: dir,
			root: CString::new(root.as_os_str().as_bytes())?,
			cwd: CString::new(cwd.as_os_str().as_bytes())?,
			uid: format!("{uid} {uid} 1"),
			gid: format!("{gid} {gid} 1"),
			binds,
		})
	}

	pub fn probe(&self) -> io::Result<()> {
		// SAFETY: the child uses only the preallocated syscall arguments in enter and exits without
		// touching the parent's locks or running destructors.
		let pid = unsafe { libc::fork() };
		if pid < 0 {
			return Err(io::Error::last_os_error());
		}
		if pid == 0 {
			let code = match self.enter(&self.cwd) {
				Ok(()) => 0,
				Err(error) => error.raw_os_error().unwrap_or(libc::EIO),
			};
			// SAFETY: _exit runs no handlers in the child.
			unsafe { libc::_exit(code) }
		}
		let mut status = 0;
		// SAFETY: pid is our unreaped child and status is a writable integer.
		while unsafe { libc::waitpid(pid, &mut status, 0) } < 0 {
			let error = io::Error::last_os_error();
			if error.kind() != io::ErrorKind::Interrupted {
				return Err(error);
			}
		}
		if !libc::WIFEXITED(status) {
			return Err(io::Error::other("namespace probe terminated"));
		}
		match libc::WEXITSTATUS(status) {
			0 => Ok(()),
			code => Err(io::Error::from_raw_os_error(code)),
		}
	}

	pub fn configure(self: &Arc<Self>, command: &mut Command, cwd: &Path) -> io::Result<()> {
		let cwd = CString::new(cwd.as_os_str().as_bytes())?;
		let plan = self.clone();
		// SAFETY: enter only issues syscalls with arguments prepared here in the parent.
		unsafe {
			command.pre_exec(move || plan.enter(&cwd));
		}
		Ok(())
	}

	fn enter(&self, cwd: &CStr) -> io::Result<()> {
		// SAFETY: every path is NUL terminated and lives through the syscall. The null mount
		// arguments are ignored for bind and propagation changes. Only the child changes namespace.
		unsafe {
			check(libc::unshare(libc::CLONE_NEWUSER | libc::CLONE_NEWNS))?;
			write_map(c"/proc/self/uid_map", &self.uid)?;
			write_map(c"/proc/self/setgroups", "deny")?;
			write_map(c"/proc/self/gid_map", &self.gid)?;
			check(libc::mount(
				ptr::null(),
				c"/".as_ptr(),
				ptr::null(),
				libc::MS_PRIVATE | libc::MS_REC,
				ptr::null(),
			))?;
			let root = self.root.as_ptr();
			check(libc::mount(root, root, ptr::null(), libc::MS_BIND, ptr::null()))?;
			check(libc::chdir(root))?;
			for (source, dest, flags) in &self.binds {
				check(libc::mount(
					source.as_ptr(),
					dest.as_ptr(),
					ptr::null(),
					*flags,
					ptr::null(),
				))?;
			}
			// Stack the old root on the new one and detach it, as in pivot_root(2).
			let dot = c".".as_ptr();
			check(libc::syscall(libc::SYS_pivot_root, dot, dot) as libc::c_int)?;
			check(libc::umount2(dot, libc::MNT_DETACH))?;
			check(libc::chdir(cwd.as_ptr()))
		}
	}
}

fn check(result: libc::c_int) -> io::Result<()> {
	if result < 0 {
		Err(io::Error::last_os_error())
	} else {
		Ok(())
	}
}

fn write_map(path: &CStr, value: &str) -> io::Result<()> {
	// SAFETY: path is NUL terminated, value has len readable bytes and we own the descriptor.
	unsafe {
		let fd = libc::open(path.as_ptr(), libc::O_WRONLY | libc::O_CLOEXEC);
		check(fd)?;
		let written = libc::write(fd, value.as_ptr().cast(), value.len());
		let result = check(written as libc::c_int);
		libc::close(fd);
		result?;
		if written as usize != value.len() {
			return Err(io::Error::from_raw_os_error(libc::EIO));
		}
		Ok(())
	}
}
