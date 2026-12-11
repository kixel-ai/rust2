use std::{
	fs, io,
	os::windows::{
		ffi::OsStrExt,
		fs::{MetadataExt, OpenOptionsExt},
		io::AsRawHandle,
	},
	path::Path,
	ptr::null_mut,
};

use windows_sys::Win32::{
	Foundation::ERROR_ALREADY_EXISTS,
	Security::{
		ACCESS_ALLOWED_ACE, ACE_HEADER, ACL,
		Authorization::{
			ConvertStringSecurityDescriptorToSecurityDescriptorW, GetSecurityInfo, SDDL_REVISION_1, SE_FILE_OBJECT,
		},
		DACL_SECURITY_INFORMATION, GetAce, GetSecurityDescriptorControl, OWNER_SECURITY_INFORMATION, PSID,
		SE_DACL_PROTECTED, SECURITY_ATTRIBUTES,
	},
	Storage::FileSystem::{
		CreateDirectoryW, FILE_ATTRIBUTE_REPARSE_POINT, FILE_FLAG_BACKUP_SEMANTICS, FILE_FLAG_OPEN_REPARSE_POINT,
		READ_CONTROL,
	},
	System::SystemServices::{ACCESS_ALLOWED_ACE_TYPE, ACCESS_DENIED_ACE_TYPE},
};

use crate::{
	Error, Result,
	ipc::windows::{Local, identity, sid_string},
};

const SYSTEM: &str = "S-1-5-18";
const ADMINISTRATORS: &str = "S-1-5-32-544";

/// Create the cache directory with a protected ACL granting only SYSTEM, Administrators, and the
/// daemon's account, or check that an existing one still has such an ACL. Returns whether it was created.
pub(super) fn protected_dir(path: &Path) -> Result<bool> {
	let user = sid_string(identity()?.sid())?;
	let sddl: Vec<_> = format!("O:{user}D:P(A;OICI;FA;;;SY)(A;OICI;FA;;;BA)(A;OICI;FA;;;{user})")
		.encode_utf16()
		.chain([0])
		.collect();
	let mut descriptor = Local(null_mut());
	// The SDDL string is NUL-terminated and the output pointer is writable.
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
	let attributes = SECURITY_ATTRIBUTES {
		nLength: size_of::<SECURITY_ATTRIBUTES>() as u32,
		lpSecurityDescriptor: descriptor.0,
		bInheritHandle: 0,
	};
	let created = !path.try_exists()? && create_marked(path, &attributes)?;
	validate(path, &user)?;
	Ok(created)
}

/// Create the directory beside its path with the store marker already inside, then rename it into
/// place, so a crash never leaves an unmarked directory that vangod would refuse as provisioned.
/// Returns false when another process placed it first.
fn create_marked(path: &Path, attributes: &SECURITY_ATTRIBUTES) -> Result<bool> {
	let mut staging = path.as_os_str().to_owned();
	staging.push(format!(".new-{}", std::process::id()));
	let staging = std::path::PathBuf::from(staging);
	let name: Vec<_> = staging.as_os_str().encode_wide().chain([0]).collect();
	// The name is NUL-terminated and the attributes and their descriptor outlive the call.
	if unsafe { CreateDirectoryW(name.as_ptr(), attributes) } == 0 {
		let error = io::Error::last_os_error();
		if error.raw_os_error() != Some(ERROR_ALREADY_EXISTS as i32) {
			return Err(error.into());
		}
	}
	fs::File::create(staging.join(super::MARKER))?;
	match fs::rename(&staging, path) {
		Ok(()) => Ok(true),
		Err(_) if path.try_exists()? => {
			fs::remove_dir_all(&staging)?;
			Ok(false)
		}
		Err(error) => Err(error.into()),
	}
}

fn validate(path: &Path, user: &str) -> Result<()> {
	let directory = fs::OpenOptions::new()
		.access_mode(READ_CONTROL)
		.custom_flags(FILE_FLAG_BACKUP_SEMANTICS | FILE_FLAG_OPEN_REPARSE_POINT)
		.open(path)?;
	let metadata = directory.metadata()?;
	if !metadata.is_dir() || metadata.file_attributes() & FILE_ATTRIBUTE_REPARSE_POINT != 0 {
		return Err(exposed());
	}
	let mut owner: PSID = null_mut();
	let mut dacl: *mut ACL = null_mut();
	let mut descriptor = Local(null_mut());
	// The handle is open with READ_CONTROL. The descriptor owns the returned owner and DACL.
	let code = unsafe {
		GetSecurityInfo(
			directory.as_raw_handle(),
			SE_FILE_OBJECT,
			OWNER_SECURITY_INFORMATION | DACL_SECURITY_INFORMATION,
			&mut owner,
			null_mut(),
			&mut dacl,
			null_mut(),
			&mut descriptor.0,
		)
	};
	if code != 0 {
		return Err(io::Error::from_raw_os_error(code as i32).into());
	}
	let mut control = 0;
	let mut revision = 0;
	// The descriptor is live and both outputs are writable.
	if unsafe { GetSecurityDescriptorControl(descriptor.0, &mut control, &mut revision) } == 0 {
		return Err(io::Error::last_os_error().into());
	}
	let trusted = |sid: PSID| -> io::Result<bool> {
		let sid = sid_string(sid)?;
		Ok(sid == SYSTEM || sid == ADMINISTRATORS || sid == user)
	};
	if control & SE_DACL_PROTECTED == 0 || dacl.is_null() || owner.is_null() || !trusted(owner)? {
		return Err(exposed());
	}
	// The DACL is non-null and owned by the live descriptor.
	for index in 0..unsafe { (*dacl).AceCount } {
		let mut ace = null_mut();
		// The index is below the DACL's ACE count.
		if unsafe { GetAce(dacl, u32::from(index), &mut ace) } == 0 {
			return Err(io::Error::last_os_error().into());
		}
		// Every ACE starts with a header.
		match u32::from(unsafe { (*ace.cast::<ACE_HEADER>()).AceType }) {
			ACCESS_DENIED_ACE_TYPE => {}
			ACCESS_ALLOWED_ACE_TYPE => {
				// An access-allowed ACE's SID starts at its SidStart field.
				let sid = unsafe { &raw mut (*ace.cast::<ACCESS_ALLOWED_ACE>()).SidStart };
				if !trusted(sid.cast())? {
					return Err(exposed());
				}
			}
			_ => return Err(exposed()),
		}
	}
	Ok(())
}

fn exposed() -> Error {
	Error::Invalid("Windows cache directory must grant access only to SYSTEM, Administrators, and vangod's account")
}
