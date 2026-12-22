use std::{
	io,
	path::{Path, PathBuf},
};

use crate::{Error, Namespace, Result, store::Scope};

#[cfg(all(test, target_os = "linux"))]
mod test;
#[cfg(unix)]
mod unix;
#[cfg(windows)]
pub(crate) mod windows;

#[cfg(target_os = "linux")]
pub(crate) use unix::Owners;
#[cfg(unix)]
pub(crate) use unix::{Listener, Stream, receive_file, send_file};
#[cfg(windows)]
pub(crate) use windows::{Listener, Stream};

/// A local cache endpoint and how the client authenticates the daemon behind it.
#[derive(Clone, Debug)]
pub struct Endpoint {
	path: PathBuf,
	#[cfg(unix)]
	trust: Trust,
}

#[cfg(unix)]
#[derive(Clone, Copy, Debug)]
pub(crate) enum Trust {
	/// The listening process runs as this UID.
	Peer(u32),
	/// A supervisor mounted the socket, as in a Nix build, whose user namespace hides the daemon's UID.
	#[cfg(target_os = "linux")]
	Mount,
}

/// The variable naming the local daemon's pipe on Windows, which points a client or daemon elsewhere, as
/// `XDG_RUNTIME_DIR` does on Unix.
#[cfg(windows)]
const PIPE: &str = "VANGO_PIPE";

impl Endpoint {
	/// Discover the single-user socket or named pipe: on Unix `vango.sock` in `XDG_RUNTIME_DIR`, and on
	/// Windows the pipe `VANGO_PIPE` names, else the user's own.
	pub fn local() -> Result<Self> {
		#[cfg(unix)]
		{
			let dir = match std::env::var_os("XDG_RUNTIME_DIR") {
				Some(dir) => PathBuf::from(dir),
				#[cfg(target_os = "macos")]
				None => unix::mac_runtime_dir()?,
				#[cfg(not(target_os = "macos"))]
				None => return Err(Error::Invalid("set XDG_RUNTIME_DIR or choose a system socket")),
			};
			Self::at(dir.join("vango.sock"))
		}
		#[cfg(windows)]
		match std::env::var_os(PIPE) {
			Some(pipe) => Self::at(pipe),
			None => Self::at(windows::default_pipe()?),
		}
	}

	/// Use an explicit single-user socket or named pipe.
	pub fn at(path: impl Into<PathBuf>) -> Result<Self> {
		let path = path.into();
		#[cfg(unix)]
		{
			if !path.is_absolute() {
				return Err(Error::Invalid("Unix socket path must be absolute"));
			}
			Ok(Self {
				path,
				trust: Trust::Peer(rustix::process::geteuid().as_raw()),
			})
		}
		#[cfg(windows)]
		{
			if !path.to_string_lossy().starts_with(r"\\.\pipe\") {
				return Err(Error::Invalid("expected a local Windows named pipe path"));
			}
			Ok(Self { path })
		}
	}

	/// Select one of the system daemon's sockets. Nix roles trust the socket the build's supervisor
	/// mounted, since the build's user namespace cannot name root. Other roles require a root peer.
	#[cfg(target_os = "linux")]
	pub fn system(role: Role) -> Self {
		Self::system_at(Path::new("/run/vango"), role)
	}

	#[cfg(target_os = "linux")]
	pub(crate) fn system_at(directory: &Path, role: Role) -> Self {
		Self {
			path: directory.join(role.socket()),
			trust: match role {
				Role::NixPublic | Role::NixPrivate => Trust::Mount,
				_ => Trust::Peer(0),
			},
		}
	}

	/// The socket or pipe name used by the endpoint.
	pub fn path(&self) -> &Path {
		&self.path
	}

	pub(crate) async fn connect(&self) -> Result<Stream> {
		#[cfg(unix)]
		return unix::connect(self).await;
		#[cfg(windows)]
		windows::connect(self).await
	}
}

/// A Linux system socket's fixed role and kernel-enforced group.
#[cfg(target_os = "linux")]
#[derive(Clone, Copy, Debug)]
pub struct SystemSocket {
	pub role: Role,
	pub group: u32,
}

/// A system socket's mutually isolated visibility and trust role.
#[cfg(target_os = "linux")]
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub enum Role {
	Admin,
	Agent,
	NixPublic,
	NixPrivate,
	CiPublic,
	CiPrivate,
	ReleasePublic,
	ReleasePrivate,
}

#[cfg(target_os = "linux")]
impl Role {
	/// The fixed basename under /run/vango.
	pub fn socket(self) -> &'static str {
		match self {
			Self::Admin => "admin.sock",
			Self::Agent => "agent.sock",
			Self::NixPublic => "nix-public.sock",
			Self::NixPrivate => "nix-private.sock",
			Self::CiPublic => "ci-public.sock",
			Self::CiPrivate => "ci-private.sock",
			Self::ReleasePublic => "release-public.sock",
			Self::ReleasePrivate => "release-private.sock",
		}
	}

	/// The one namespace this role may write.
	pub fn writes(self) -> Option<Namespace> {
		match self {
			Self::Agent => Some(Namespace::Agent),
			Self::CiPublic => Some(Namespace::Public),
			Self::CiPrivate => Some(Namespace::Private),
			Self::ReleasePublic => Some(Namespace::ReleasePublic),
			Self::ReleasePrivate => Some(Namespace::ReleasePrivate),
			Self::Admin | Self::NixPublic | Self::NixPrivate => None,
		}
	}

	/// The namespaces this role may read, in the order a client should look them up: its own writes
	/// first, then the widest shared result.
	pub fn reads(self) -> &'static [Namespace] {
		match self {
			Self::Admin => &[],
			Self::Agent => &[Namespace::Agent, Namespace::Public, Namespace::ReleasePublic],
			Self::NixPublic | Self::CiPublic => &[Namespace::Public, Namespace::ReleasePublic],
			Self::NixPrivate | Self::CiPrivate => &[Namespace::Private, Namespace::ReleasePrivate],
			Self::ReleasePublic => &[Namespace::ReleasePublic],
			Self::ReleasePrivate => &[Namespace::ReleasePrivate],
		}
	}
}

#[derive(Clone, Copy)]
pub(crate) enum Access {
	Owner,
	#[cfg(target_os = "linux")]
	System(Role, u32),
}

impl Access {
	pub fn admin(self) -> Result<()> {
		match self {
			Self::Owner => Ok(()),
			#[cfg(target_os = "linux")]
			Self::System(Role::Admin, 0) => Ok(()),
			#[cfg(target_os = "linux")]
			Self::System(..) => Err(denied()),
		}
	}

	/// A single-user daemon's owner reads and writes every namespace, leaving the remote's credential as
	/// each namespace's boundary. A system socket reaches only its role's namespaces.
	pub fn scope(self, namespace: Namespace, _write: bool) -> Result<Scope> {
		let uid = match self {
			Self::Owner => 0,
			#[cfg(target_os = "linux")]
			Self::System(role, uid) => {
				let permitted = role.writes() == Some(namespace) || !_write && role.reads().contains(&namespace);
				if !permitted {
					return Err(denied());
				}
				if namespace == Namespace::Agent { uid } else { 0 }
			}
		};
		Ok(Scope {
			namespace,
			uid,
			local_only: false,
		})
	}
}

pub(super) fn denied() -> Error {
	io::Error::new(io::ErrorKind::PermissionDenied, "cache scope denied").into()
}
