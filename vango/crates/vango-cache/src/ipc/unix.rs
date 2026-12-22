use std::{
	fs::{self, File, OpenOptions},
	io::{self, IoSlice, IoSliceMut},
	mem::MaybeUninit,
	os::unix::fs::{DirBuilderExt, FileTypeExt, MetadataExt, OpenOptionsExt, PermissionsExt},
	path::PathBuf,
};

use rustix::{
	fd::AsFd,
	net::{
		RecvAncillaryBuffer, RecvAncillaryMessage, RecvFlags, ReturnFlags, SendAncillaryBuffer, SendAncillaryMessage,
		SendFlags,
	},
};
use tokio::{
	io::Interest,
	net::{UnixListener, UnixStream},
	time::timeout,
};

use super::{Access, Endpoint, Trust, denied};
#[cfg(target_os = "linux")]
use super::{Role, SystemSocket};
use crate::{
	Error, Result,
	protocol::{IDLE, idle},
};

pub(crate) type Stream = UnixStream;

pub(crate) struct Listener {
	socket: UnixListener,
	path: PathBuf,
	owner: u32,
	#[cfg(target_os = "linux")]
	role: Option<Role>,
	_lock: File,
}

impl Listener {
	pub fn local(endpoint: &Endpoint) -> Result<Self> {
		#[cfg(target_os = "linux")]
		return Self::bind(&endpoint.path, None);
		#[cfg(not(target_os = "linux"))]
		Self::bind(&endpoint.path)
	}

	#[cfg(target_os = "linux")]
	pub fn system(root: &std::path::Path, config: SystemSocket) -> Result<Self> {
		Self::bind(&root.join(config.role.socket()), Some(config))
	}

	fn bind(path: &std::path::Path, #[cfg(target_os = "linux")] system: Option<SystemSocket>) -> Result<Self> {
		let owner = rustix::process::geteuid().as_raw();
		let parent = path.parent().ok_or(Error::Invalid("socket needs a parent directory"))?;
		#[cfg(target_os = "linux")]
		let shared = system.is_some();
		#[cfg(not(target_os = "linux"))]
		let shared = false;
		let (mode, forbidden) = if shared { (0o755, 0o022) } else { (0o700, 0o077) };
		fs::DirBuilder::new().recursive(true).mode(mode).create(parent)?;
		let metadata = parent.symlink_metadata()?;
		if !metadata.is_dir() || metadata.uid() != owner || metadata.mode() & forbidden != 0 {
			return Err(Error::Invalid("socket directory has unsafe ownership or permissions"));
		}
		if shared {
			// A service can run with a restrictive umask, but peers need directory traversal.
			fs::set_permissions(parent, fs::Permissions::from_mode(mode))?;
		}
		let basename = path.file_name().ok_or(Error::Invalid("socket needs a file name"))?;
		let mut lock_name = basename.to_os_string();
		lock_name.push(".lock");
		let lock = OpenOptions::new()
			.create(true)
			.truncate(false)
			.write(true)
			.mode(0o600)
			.open(parent.join(lock_name))?;
		lock.try_lock().map_err(io::Error::from)?;
		match path.symlink_metadata() {
			Ok(metadata) if metadata.file_type().is_socket() && metadata.uid() == owner => fs::remove_file(path)?,
			Ok(_) => return Err(Error::Invalid("socket path is already occupied")),
			Err(error) if error.kind() == io::ErrorKind::NotFound => {}
			Err(error) => return Err(error.into()),
		}

		// Apply group and mode before placing the listening socket in the shared directory.
		let pending = tempfile::Builder::new()
			.prefix(".v")
			.permissions(fs::Permissions::from_mode(0o700))
			.tempdir_in(parent)?;
		let hidden = pending.path().join("s");
		let socket = UnixListener::bind(&hidden)?;
		#[cfg(target_os = "linux")]
		let mode = if let Some(config) = system.filter(|config| config.role != Role::Admin) {
			rustix::fs::chown(&hidden, None, Some(rustix::process::Gid::from_raw(config.group)))
				.map_err(io::Error::from)?;
			0o660
		} else {
			0o600
		};
		#[cfg(not(target_os = "linux"))]
		let mode = 0o600;
		fs::set_permissions(&hidden, fs::Permissions::from_mode(mode))?;
		fs::rename(hidden, path)?;
		Ok(Self {
			socket,
			path: path.to_path_buf(),
			owner,
			#[cfg(target_os = "linux")]
			role: system.map(|config| config.role),
			_lock: lock,
		})
	}

	/// Whether this socket's clients can commit: a local socket's owner, or a system role that writes.
	pub fn writer(&self) -> bool {
		#[cfg(target_os = "linux")]
		return self.role.is_none_or(|role| role.writes().is_some());
		#[cfg(not(target_os = "linux"))]
		true
	}

	pub async fn accept(&mut self) -> Result<(Stream, Access)> {
		loop {
			let (stream, _) = self.socket.accept().await?;
			let Ok(peer) = stream.peer_cred() else { continue };
			#[cfg(target_os = "linux")]
			if let Some(role) = self.role {
				if role != Role::Admin || peer.uid() == self.owner {
					return Ok((stream, Access::System(role, peer.uid())));
				}
				continue;
			}
			if peer.uid() == self.owner {
				// A peer that closed already can fail this, which must not end the listener.
				#[cfg(target_os = "macos")]
				if rustix::net::sockopt::set_socket_nosigpipe(&stream, true).is_err() {
					continue;
				}
				return Ok((stream, Access::Owner));
			}
		}
	}
}

impl Drop for Listener {
	fn drop(&mut self) {
		let _ = fs::remove_file(&self.path);
	}
}

pub(super) async fn connect(endpoint: &Endpoint) -> Result<Stream> {
	match endpoint.trust {
		Trust::Peer(owner) => {
			let stream = UnixStream::connect(&endpoint.path).await?;
			if stream.peer_cred()?.uid() != owner {
				return Err(denied());
			}
			Ok(stream)
		}
		#[cfg(target_os = "linux")]
		Trust::Mount => {
			mounted(&endpoint.path)?;
			Ok(UnixStream::connect(&endpoint.path).await?)
		}
	}
}

/// Accept a socket only where no unprivileged account could have placed it: the socket and each
/// ancestor belong to root, or inside a user namespace to an owner outside it (the build's supervisor),
/// and no ancestor lets group or others replace its child.
#[cfg(target_os = "linux")]
fn mounted(path: &std::path::Path) -> Result<()> {
	let owners = Owners::current()?;
	for (depth, component) in path.ancestors().enumerate() {
		let metadata = component.symlink_metadata()?;
		let placed = match depth {
			0 => metadata.file_type().is_socket(),
			// In a sticky directory, others cannot rename or remove the trusted child below it.
			_ => metadata.is_dir() && (metadata.mode() & 0o022 == 0 || metadata.mode() & 0o1000 != 0),
		};
		if !placed || !owners.trusted(metadata.uid()) {
			return Err(denied());
		}
	}
	Ok(())
}

/// The owners this process cannot impersonate: host root, and in a user namespace any unmapped owner,
/// which the kernel reports as the overflow UID.
#[cfg(target_os = "linux")]
pub(crate) struct Owners {
	root: bool,
	overflow: Option<u32>,
}

#[cfg(target_os = "linux")]
impl Owners {
	pub(crate) fn current() -> Result<Self> {
		let map = fs::read_to_string("/proc/self/uid_map")?;
		let overflow = fs::read_to_string("/proc/sys/kernel/overflowuid")?;
		let overflow = overflow
			.trim()
			.parse()
			.map_err(|_| io::Error::new(io::ErrorKind::InvalidData, "invalid overflow UID"))?;
		Self::parse(&map, overflow)
	}

	pub(super) fn parse(map: &str, overflow: u32) -> Result<Self> {
		let mut ranges = Vec::new();
		for line in map.lines() {
			let fields: Vec<u64> = line
				.split_whitespace()
				.map(str::parse)
				.collect::<std::result::Result<_, _>>()
				.map_err(|_| io::Error::new(io::ErrorKind::InvalidData, "invalid UID map"))?;
			let [inside, outside, count] = fields[..] else {
				return Err(io::Error::new(io::ErrorKind::InvalidData, "invalid UID map").into());
			};
			ranges.push((inside, outside, count));
		}
		let mapped = |uid: u32| {
			ranges
				.iter()
				.any(|&(inside, _, count)| (inside..inside + count).contains(&u64::from(uid)))
		};
		Ok(Self {
			root: ranges.iter().any(|&(inside, outside, _)| inside == 0 && outside == 0),
			overflow: (!mapped(overflow)).then_some(overflow),
		})
	}

	pub(crate) fn trusted(&self, uid: u32) -> bool {
		(uid == 0 && self.root) || Some(uid) == self.overflow
	}
}

#[cfg(all(test, target_os = "macos"))]
mod test;

/// The account's own temporary directory, which macOS fixes per user. `$TMPDIR` names it too, but a
/// shell such as `nix develop` points that at a directory of its own.
#[cfg(target_os = "macos")]
pub(super) fn mac_runtime_dir() -> Result<PathBuf> {
	use std::os::unix::ffi::OsStringExt;
	// SAFETY: a null buffer of length 0 only asks confstr for the size it needs, NUL included.
	let needed = unsafe { libc::confstr(libc::_CS_DARWIN_USER_TEMP_DIR, std::ptr::null_mut(), 0) };
	if needed == 0 {
		return Err(io::Error::last_os_error().into());
	}
	let mut dir = vec![0_u8; needed];
	// SAFETY: confstr writes at most `dir.len()` bytes into the buffer `dir` owns.
	let written = unsafe { libc::confstr(libc::_CS_DARWIN_USER_TEMP_DIR, dir.as_mut_ptr().cast(), dir.len()) };
	if written != needed {
		return Err(io::Error::other("per-user temporary directory changed while reading it").into());
	}
	dir.truncate(written - 1);
	Ok(PathBuf::from(std::ffi::OsString::from_vec(dir)).join("vango"))
}

pub(crate) async fn send_file(stream: &Stream, file: &File) -> Result<()> {
	timeout(
		IDLE,
		stream.async_io(Interest::WRITABLE, || {
			let mut space = [MaybeUninit::uninit(); rustix::cmsg_space!(ScmRights(1))];
			let mut ancillary = SendAncillaryBuffer::new(&mut space);
			let fds = [file.as_fd()];
			if !ancillary.push(SendAncillaryMessage::ScmRights(&fds)) {
				return Err(io::Error::other("file descriptor does not fit ancillary buffer"));
			}
			#[cfg(target_os = "linux")]
			let flags = SendFlags::NOSIGNAL;
			#[cfg(target_os = "macos")]
			let flags = SendFlags::empty();
			let sent = rustix::net::sendmsg(stream, &[IoSlice::new(b"F")], &mut ancillary, flags)?;
			if sent != 1 {
				return Err(io::Error::from(io::ErrorKind::WriteZero));
			}
			Ok(())
		}),
	)
	.await
	.map_err(|_| idle())??;
	Ok(())
}

pub(crate) async fn receive_file(stream: &Stream) -> Result<File> {
	Ok(timeout(
		IDLE,
		stream.async_io(Interest::READABLE, || {
			let mut space = [MaybeUninit::uninit(); rustix::cmsg_space!(ScmRights(1))];
			let mut ancillary = RecvAncillaryBuffer::new(&mut space);
			let mut byte = [0];
			#[cfg(target_os = "linux")]
			let flags = RecvFlags::CMSG_CLOEXEC;
			#[cfg(not(target_os = "linux"))]
			let flags = RecvFlags::empty();
			let result = rustix::net::recvmsg(stream, &mut [IoSliceMut::new(&mut byte)], &mut ancillary, flags)?;
			if result.bytes != 1 || result.flags.contains(ReturnFlags::CTRUNC) || byte != *b"F" {
				return Err(io::Error::new(
					io::ErrorKind::InvalidData,
					"invalid cache descriptor frame",
				));
			}
			let mut messages = ancillary.drain();
			let Some(RecvAncillaryMessage::ScmRights(mut rights)) = messages.next() else {
				return Err(io::Error::new(
					io::ErrorKind::InvalidData,
					"expected a cache file descriptor",
				));
			};
			let file = rights
				.next()
				.ok_or_else(|| io::Error::new(io::ErrorKind::InvalidData, "missing cache descriptor"))?;
			if rights.next().is_some() || messages.next().is_some() {
				return Err(io::Error::new(io::ErrorKind::InvalidData, "extra cache descriptors"));
			}
			#[cfg(not(target_os = "linux"))]
			rustix::io::fcntl_setfd(&file, rustix::io::FdFlags::CLOEXEC)?;
			Ok(File::from(file))
		}),
	)
	.await
	.map_err(|_| idle())??)
}
