use std::{
	io,
	os::windows::{
		ffi::OsStrExt,
		io::{AsRawHandle, FromRawHandle, OwnedHandle},
	},
	path::PathBuf,
	ptr::null_mut,
	time::Instant,
};

use tokio::{
	io::{AsyncRead, AsyncWrite},
	net::windows::named_pipe::{ClientOptions, NamedPipeServer, ServerOptions},
};
use windows_sys::Win32::{
	Foundation::{ERROR_INSUFFICIENT_BUFFER, ERROR_NO_DATA, ERROR_PIPE_BUSY, LocalFree},
	Security::{
		Authorization::{
			ConvertSidToStringSidW, ConvertStringSecurityDescriptorToSecurityDescriptorW, GetSecurityInfo,
			SDDL_REVISION_1, SE_FILE_OBJECT,
		},
		EqualSid, GetTokenInformation, OWNER_SECURITY_INFORMATION, PSID, SECURITY_ATTRIBUTES, TOKEN_QUERY, TOKEN_USER,
		TokenUser,
	},
	System::{
		Pipes::{GetNamedPipeClientProcessId, WaitNamedPipeW},
		Threading::{GetCurrentProcess, OpenProcess, OpenProcessToken, PROCESS_QUERY_LIMITED_INFORMATION},
	},
};

use super::{Access, Endpoint, denied};
use crate::{
	Result,
	protocol::{IDLE, idle},
};

pub(crate) trait Duplex: AsyncRead + AsyncWrite + Unpin + Send {}
impl<T: AsyncRead + AsyncWrite + Unpin + Send> Duplex for T {}
pub(crate) type Stream = Box<dyn Duplex>;

pub(crate) struct Listener {
	endpoint: Endpoint,
	current: NamedPipeServer,
	descriptor: Local,
	user: Identity,
}

impl Listener {
	pub fn local(endpoint: &Endpoint) -> Result<Self> {
		let identity = identity()?;
		let sid = sid_string(identity.sid())?;
		let sddl: Vec<_> = format!("O:{sid}D:P(A;;GA;;;{sid})").encode_utf16().chain([0]).collect();
		let mut descriptor = Local(null_mut());
		// The SID string and output pointer are valid for the duration of the call.
		if unsafe {
			ConvertStringSecurityDescriptorToSecurityDescriptorW(
				sddl.as_ptr(),
				SDDL_REVISION_1,
				&mut descriptor.0,
				null_mut(),
			)
		} == 0
		{
			return Err(io::Error::last_os_error().into());
		}
		let current = create(endpoint, &descriptor, true)?;
		Ok(Self {
			endpoint: endpoint.clone(),
			current,
			descriptor,
			user: identity,
		})
	}

	/// Whether this pipe's clients can commit, which its owner always can.
	pub fn writer(&self) -> bool {
		true
	}

	pub async fn accept(&mut self) -> Result<(Stream, Access)> {
		loop {
			let connected = match self.current.connect().await {
				Ok(()) => true,
				// An opening client can close its end before ConnectNamedPipe runs.
				Err(error) if error.raw_os_error() == Some(ERROR_NO_DATA as i32) => false,
				Err(error) => return Err(error.into()),
			};
			let next = create(&self.endpoint, &self.descriptor, false)?;
			let client = std::mem::replace(&mut self.current, next);
			// Clients reopen blobs by path, so only the daemon's own account may restore. A peer whose
			// account cannot be read is refused like any other.
			if connected && same_account(&client, &self.user).unwrap_or(false) {
				return Ok((Box::new(client), Access::Owner));
			}
		}
	}
}

fn create(endpoint: &Endpoint, descriptor: &Local, first: bool) -> io::Result<NamedPipeServer> {
	let mut attrs = SECURITY_ATTRIBUTES {
		nLength: size_of::<SECURITY_ATTRIBUTES>() as u32,
		lpSecurityDescriptor: descriptor.0,
		bInheritHandle: 0,
	};
	let mut options = ServerOptions::new();
	options.first_pipe_instance(first).reject_remote_clients(true);
	// The attributes and descriptor remain live through CreateNamedPipeW.
	unsafe {
		options.create_with_security_attributes_raw(endpoint.path(), (&mut attrs as *mut SECURITY_ATTRIBUTES).cast())
	}
}

pub(super) fn default_pipe() -> Result<PathBuf> {
	let identity = identity()?;
	Ok(PathBuf::from(format!(
		r"\\.\pipe\vango-{}",
		sid_string(identity.sid())?
	)))
}

pub(super) async fn connect(endpoint: &Endpoint) -> Result<Stream> {
	let endpoint = endpoint.clone();
	let pipe = tokio::task::spawn_blocking(move || {
		let options = ClientOptions::new();
		let name: Vec<_> = endpoint.path().as_os_str().encode_wide().chain([0]).collect();
		let deadline = Instant::now() + IDLE;
		loop {
			match options.open(endpoint.path()) {
				Ok(pipe) => return Ok(pipe),
				Err(error) if error.raw_os_error() == Some(ERROR_PIPE_BUSY as i32) => {
					let remaining = deadline.saturating_duration_since(Instant::now()).as_millis();
					if remaining == 0 {
						return Err(idle());
					}
					// The local pipe name is NUL-terminated. Wait only while its instances are busy.
					if unsafe { WaitNamedPipeW(name.as_ptr(), remaining as u32) } == 0 {
						return Err(io::Error::last_os_error());
					}
				}
				Err(error) => return Err(error),
			}
		}
	})
	.await??;
	let user = identity()?;
	let mut descriptor = Local(null_mut());
	let mut owner = null_mut();
	// The handle and output pointers are valid. The descriptor owns the returned SID.
	let code = unsafe {
		GetSecurityInfo(
			pipe.as_raw_handle(),
			SE_FILE_OBJECT,
			OWNER_SECURITY_INFORMATION,
			&mut owner,
			null_mut(),
			null_mut(),
			null_mut(),
			&mut descriptor.0,
		)
	};
	if code != 0 {
		return Err(io::Error::from_raw_os_error(code as i32).into());
	}
	// Both SIDs remain owned by live buffers.
	if owner.is_null() || unsafe { EqualSid(owner, user.sid()) } == 0 {
		return Err(denied());
	}
	Ok(Box::new(pipe))
}

/// Whether the pipe's client process runs as the daemon's account.
fn same_account(pipe: &NamedPipeServer, user: &Identity) -> io::Result<bool> {
	let mut pid = 0;
	// The pipe handle is a connected server end and the output is writable.
	if unsafe { GetNamedPipeClientProcessId(pipe.as_raw_handle(), &mut pid) } == 0 {
		return Err(io::Error::last_os_error());
	}
	// A limited query of a process needs no privilege over a same-account process.
	let process = unsafe { OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid) };
	if process.is_null() {
		return Ok(false);
	}
	// OpenProcess returned ownership of the handle.
	let process = unsafe { OwnedHandle::from_raw_handle(process) };
	let peer = identity_of(process.as_raw_handle())?;
	// Both SIDs live in their identity buffers.
	Ok(unsafe { EqualSid(peer.sid(), user.sid()) } != 0)
}

pub(crate) struct Identity(Vec<usize>);

impl Identity {
	pub(crate) fn sid(&self) -> PSID {
		// GetTokenInformation wrote a TOKEN_USER at the start of this aligned buffer.
		unsafe { (*self.0.as_ptr().cast::<TOKEN_USER>()).User.Sid }
	}
}

pub(crate) fn identity() -> io::Result<Identity> {
	// The pseudo-handle identifies this process.
	identity_of(unsafe { GetCurrentProcess() })
}

fn identity_of(process: windows_sys::Win32::Foundation::HANDLE) -> io::Result<Identity> {
	let mut token = null_mut();
	// The process handle allows a limited query, and the token output is writable.
	if unsafe { OpenProcessToken(process, TOKEN_QUERY, &mut token) } == 0 {
		return Err(io::Error::last_os_error());
	}
	// OpenProcessToken returned ownership of the handle.
	let token = unsafe { OwnedHandle::from_raw_handle(token) };
	let mut len = 0;
	// A zero-size query obtains the required buffer length.
	unsafe { GetTokenInformation(token.as_raw_handle(), TokenUser, null_mut(), 0, &mut len) };
	if io::Error::last_os_error().raw_os_error() != Some(ERROR_INSUFFICIENT_BUFFER as i32) {
		return Err(io::Error::last_os_error());
	}
	let mut buffer = vec![0_usize; (len as usize).div_ceil(size_of::<usize>())];
	// The aligned buffer has at least len bytes and remains fixed after the query.
	if unsafe {
		GetTokenInformation(
			token.as_raw_handle(),
			TokenUser,
			buffer.as_mut_ptr().cast(),
			len,
			&mut len,
		)
	} == 0
	{
		return Err(io::Error::last_os_error());
	}
	Ok(Identity(buffer))
}

pub(crate) fn sid_string(sid: PSID) -> io::Result<String> {
	let mut text = null_mut();
	// The SID is live and the call allocates a NUL-terminated string.
	if unsafe { ConvertSidToStringSidW(sid, &mut text) } == 0 {
		return Err(io::Error::last_os_error());
	}
	let _allocation = Local(text.cast());
	let mut len = 0;
	// The exported SID string is NUL-terminated and owned by the guard.
	unsafe {
		while *text.add(len) != 0 {
			len += 1;
		}
		Ok(String::from_utf16_lossy(std::slice::from_raw_parts(text, len)))
	}
}

pub(crate) struct Local(pub(crate) *mut std::ffi::c_void);

// The security descriptor has no thread affinity and is used read-only.
unsafe impl Send for Local {}

impl Drop for Local {
	fn drop(&mut self) {
		// Windows allocated this pointer, or it is still null.
		unsafe { LocalFree(self.0) };
	}
}
