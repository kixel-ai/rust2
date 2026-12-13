use std::{
	fs::{self, File, OpenOptions},
	io::{self, Read},
	path::Path,
};

use crate::Mode;

/// The filesystem operation that restored a complete output.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum RestoreMethod {
	Reflink,
	Hardlink,
	Copy,
}

pub(crate) enum Source {
	Inline(Vec<u8>),
	File(File),
}

impl Source {
	pub fn read(self) -> Box<dyn Read + Send> {
		match self {
			Self::Inline(data) => Box::new(io::Cursor::new(data)),
			Self::File(file) => Box::new(file),
		}
	}

	pub fn restore(self, dest: &Path, mode: Mode, size: u64) -> io::Result<RestoreMethod> {
		let parent = dest
			.parent()
			.filter(|path| !path.as_os_str().is_empty())
			.unwrap_or(Path::new("."));
		let mut builder = tempfile::Builder::new();
		builder.prefix(".vango-");
		#[cfg(unix)]
		{
			use std::os::unix::fs::PermissionsExt;
			builder.permissions(fs::Permissions::from_mode(0o700));
		}
		let stage = builder.tempdir_in(parent)?;
		let staged = stage.path().join("output");
		let method = self.stage(&staged, mode, size)?;
		if method != RestoreMethod::Hardlink {
			set_mode(&staged, mode)?;
		}
		fs::rename(staged, dest)?;
		Ok(method)
	}

	fn stage(self, staged: &Path, _mode: Mode, size: u64) -> io::Result<RestoreMethod> {
		if let Self::File(file) = &self {
			match reflink(file, staged) {
				Ok(()) => return Ok(RestoreMethod::Reflink),
				Err(error) if unavailable(&error) => {}
				Err(error) => return Err(error),
			}
			#[cfg(unix)]
			if shareable(file, _mode)? {
				match hardlink(file, staged) {
					Ok(()) => return Ok(RestoreMethod::Hardlink),
					Err(error) if unavailable(&error) => {}
					Err(error) => return Err(error),
				}
			}
		}

		let mut file = OpenOptions::new().create_new(true).write(true).open(staged)?;
		if io::copy(&mut self.read().take(size), &mut file)? != size {
			return Err(io::ErrorKind::UnexpectedEof.into());
		}
		Ok(RestoreMethod::Copy)
	}
}

#[cfg(any(target_os = "linux", windows))]
fn reflink(src: &File, dest: &Path) -> io::Result<()> {
	let dst = OpenOptions::new().create_new(true).write(true).open(dest)?;
	#[cfg(target_os = "linux")]
	let result = rustix::fs::ioctl_ficlone(&dst, src).map_err(io::Error::from);
	#[cfg(windows)]
	let result = reflink_copy::reflink_file(src, &dst);
	drop(dst);
	if result.is_err() {
		fs::remove_file(dest)?;
	}
	result
}

#[cfg(target_os = "macos")]
fn reflink(src: &File, dest: &Path) -> io::Result<()> {
	use rustix::fs::{CWD, CloneFlags, fclonefileat};
	fclonefileat(src, CWD, dest, CloneFlags::NOOWNERCOPY)?;
	// APFS clones preserve the blob's mtime. Cargo would see a restored binary as
	// stale whenever one of its dependencies was written after the blob.
	File::open(dest)?.set_modified(std::time::SystemTime::now())
}

/// A hardlink shares the CAS inode. Allow it only for the sealed mode, and only when this process can
/// neither change the inode's mode nor write it: it does not own the inode and is not root.
#[cfg(unix)]
fn shareable(file: &File, mode: Mode) -> io::Result<bool> {
	use std::os::unix::fs::MetadataExt;
	let metadata = file.metadata()?;
	let user = rustix::process::geteuid().as_raw();
	Ok(mode == Mode::READ_ONLY
		&& metadata.mode() & 0o7777 == Mode::READ_ONLY.bits()
		&& metadata.uid() != user
		&& user != 0)
}

#[cfg(target_os = "linux")]
fn hardlink(src: &File, dest: &Path) -> io::Result<()> {
	use rustix::fs::{AtFlags, CWD, linkat};
	use std::os::fd::AsRawFd;
	linkat(
		CWD,
		format!("/proc/self/fd/{}", src.as_raw_fd()),
		CWD,
		dest,
		AtFlags::SYMLINK_FOLLOW,
	)
	.map_err(io::Error::from)
}

#[cfg(target_os = "macos")]
fn hardlink(src: &File, dest: &Path) -> io::Result<()> {
	use std::os::unix::ffi::OsStrExt;
	let source = rustix::fs::getpath(src).map_err(io::Error::from)?;
	fs::hard_link(Path::new(std::ffi::OsStr::from_bytes(source.to_bytes())), dest)
}

#[cfg(unix)]
fn unavailable(error: &io::Error) -> bool {
	use rustix::io::Errno;
	[
		Errno::NOTSUP,
		Errno::OPNOTSUPP,
		Errno::NOSYS,
		Errno::XDEV,
		Errno::NOTTY,
		Errno::INVAL,
		Errno::PERM,
		Errno::ACCESS,
		Errno::NOENT,
		Errno::MLINK,
	]
	.into_iter()
	.any(|errno| error.raw_os_error() == Some(errno.raw_os_error()))
}

#[cfg(windows)]
fn unavailable(error: &io::Error) -> bool {
	use windows_sys::Win32::Foundation::{
		ERROR_ACCESS_DENIED, ERROR_INVALID_FUNCTION, ERROR_INVALID_PARAMETER, ERROR_NOT_SAME_DEVICE,
		ERROR_NOT_SUPPORTED,
	};
	error.kind() == io::ErrorKind::Unsupported
		|| [
			ERROR_ACCESS_DENIED,
			ERROR_INVALID_FUNCTION,
			ERROR_INVALID_PARAMETER,
			ERROR_NOT_SAME_DEVICE,
			ERROR_NOT_SUPPORTED,
		]
		.into_iter()
		.any(|code| error.raw_os_error() == Some(code as i32))
}

#[cfg(unix)]
fn set_mode(path: &Path, mode: Mode) -> io::Result<()> {
	use std::os::unix::fs::PermissionsExt;
	fs::set_permissions(path, fs::Permissions::from_mode(mode.bits()))
}

/// Windows restores stay writable so a later restore can replace them.
#[cfg(windows)]
fn set_mode(_path: &Path, _mode: Mode) -> io::Result<()> {
	Ok(())
}
