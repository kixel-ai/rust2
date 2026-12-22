use std::ffi::{CStr, CString};
use std::fs;
use std::io;
use std::os::fd::{AsRawFd, FromRawFd, OwnedFd};
use std::os::unix::ffi::OsStrExt;

use std::path::Path;

use landlock::{
	ABI, Access, AccessFs, CompatLevel, Compatible, PathBeneath, PathFd, Ruleset, RulesetAttr, RulesetCreatedAttr,
	RulesetStatus,
};

fn namespaces() -> io::Result<()> {
	// SAFETY: these calls affect only this single-threaded batch launcher.
	let (uid, gid) = unsafe { (libc::geteuid(), libc::getegid()) };
	// SAFETY: this launcher owns its namespace state and has only one thread.
	if unsafe { libc::unshare(libc::CLONE_NEWUSER | libc::CLONE_NEWNET | libc::CLONE_NEWIPC | libc::CLONE_NEWNS) } == -1
	{
		return Err(io::Error::last_os_error());
	}
	fn map(path: &str, value: String) -> io::Result<()> {
		fs::write(path, value).map_err(|e| io::Error::new(e.kind(), format!("{path}: {e}")))
	}
	map("/proc/self/uid_map", format!("{uid} {uid} 1"))?;
	map("/proc/self/setgroups", "deny".into())?;
	map("/proc/self/gid_map", format!("{gid} {gid} 1"))?;
	// SAFETY: the fresh network namespace has only lo. Both ioctls take this initialized ifreq.
	unsafe {
		let fd = libc::socket(libc::AF_INET, libc::SOCK_DGRAM | libc::SOCK_CLOEXEC, 0);
		if fd == -1 {
			return Err(io::Error::last_os_error());
		}
		let fd = OwnedFd::from_raw_fd(fd);
		let mut interface: libc::ifreq = std::mem::zeroed();
		interface.ifr_name[0] = b'l' as _;
		interface.ifr_name[1] = b'o' as _;
		if libc::ioctl(fd.as_raw_fd(), libc::SIOCGIFFLAGS, &mut interface) == -1 {
			return Err(io::Error::last_os_error());
		}
		interface.ifr_ifru.ifru_flags |= libc::IFF_UP as libc::c_short;
		if libc::ioctl(fd.as_raw_fd(), libc::SIOCSIFFLAGS, &interface) == -1 {
			return Err(io::Error::last_os_error());
		}
		// A test started by root must also lose the namespace setup capabilities on exec.
		if libc::prctl(
			libc::PR_SET_SECUREBITS,
			libc::SECBIT_NOROOT | libc::SECBIT_NOROOT_LOCKED,
			0,
			0,
			0,
		) == -1
		{
			return Err(io::Error::last_os_error());
		}
		// Landlock applies to new opens. A scheduler or caller may have left descriptors
		// open from outside this namespace; only stdio and our constructor witness survive.
		if libc::syscall(libc::SYS_close_range, 3u32, u32::MAX, libc::CLOSE_RANGE_CLOEXEC) == -1 {
			return Err(io::Error::last_os_error());
		}
	}
	Ok(())
}

/// Protects metadata operations outside scratch, including chmod and utimensat, which Landlock
/// does not mediate. Every inherited submount and every alias must be read-only too.
fn private_mounts(tmp: &Path, target_tmp: &Path, preload: &Path) -> io::Result<()> {
	fn attributes(path: &CStr, flags: u32, set: u64, clear: u64) -> io::Result<()> {
		let attr = libc::mount_attr {
			attr_set: set,
			attr_clr: clear,
			propagation: 0,
			userns_fd: 0,
		};
		// SAFETY: path and the kernel ABI structure remain live for the syscall.
		if unsafe {
			libc::syscall(
				libc::SYS_mount_setattr,
				libc::AT_FDCWD,
				path.as_ptr(),
				flags,
				&attr,
				size_of_val(&attr),
			)
		} < 0
		{
			return Err(io::Error::last_os_error());
		}
		Ok(())
	}
	let guest = target_tmp.join("preload");
	let tmp = CString::new(tmp.as_os_str().as_bytes())?;
	let target_tmp = CString::new(target_tmp.as_os_str().as_bytes())?;
	let recursive = libc::AT_RECURSIVE as u32;
	// SAFETY: the propagation change takes only the root path and flags.
	if unsafe {
		libc::mount(
			std::ptr::null(),
			c"/".as_ptr(),
			std::ptr::null(),
			libc::MS_PRIVATE | libc::MS_REC,
			std::ptr::null(),
		)
	} < 0
	{
		return Err(io::Error::last_os_error());
	}
	// SAFETY: both mount arguments are the same live NUL-terminated path.
	// The new bind mount gives scratch its own mount flags. Its parent and the rest of the
	// namespace stay read-only, even when the caller put TMPDIR inside the workspace.
	if unsafe {
		libc::mount(
			tmp.as_ptr(),
			tmp.as_ptr(),
			std::ptr::null(),
			libc::MS_BIND,
			std::ptr::null(),
		)
	} < 0
	{
		return Err(io::Error::last_os_error());
	}
	// env!("CARGO_TARGET_TMPDIR") is compiled into integration tests.
	// Give it a private alias of the batch scratch, never the host directory.
	// SAFETY: both paths are live, NUL-terminated names in our private namespace.
	if unsafe {
		libc::mount(
			tmp.as_ptr(),
			target_tmp.as_ptr(),
			std::ptr::null(),
			libc::MS_BIND,
			std::ptr::null(),
		)
	} < 0
	{
		return Err(io::Error::last_os_error());
	}
	if !preload.as_os_str().is_empty() {
		// Keep LD_PRELOAD stable for descendants. The recursive read-only
		// remount below protects the library even inside writable scratch.
		fs::File::create_new(&guest)?;
		let source = CString::new(preload.as_os_str().as_bytes())?;
		let dest = CString::new(guest.as_os_str().as_bytes())?;
		// SAFETY: both paths are live and the bind is private to this batch.
		if unsafe {
			libc::mount(
				source.as_ptr(),
				dest.as_ptr(),
				std::ptr::null(),
				libc::MS_BIND,
				std::ptr::null(),
			)
		} < 0
		{
			return Err(io::Error::last_os_error());
		}
	}
	attributes(c"/", recursive, libc::MOUNT_ATTR_RDONLY, 0)?;
	attributes(&tmp, 0, 0, libc::MOUNT_ATTR_RDONLY)?;
	attributes(&target_tmp, 0, 0, libc::MOUNT_ATTR_RDONLY)
}

fn filesystem(
	workspace: &Path,
	executable: &Path,
	preload: &Path,
	tmp: &Path,
	libraries: Option<&std::ffi::OsStr>,
) -> Result<(), Box<dyn std::error::Error>> {
	// ABI 2 handles writes, creation, deletion and cross-directory renames. Truncation needs
	// ABI 3, but the read-only mounts already refuse it outside scratch.
	let abi = ABI::V2;
	let all = AccessFs::from_all(abi);
	let read = AccessFs::from_read(abi);
	let mut rules = Ruleset::default()
		.set_compatibility(CompatLevel::HardRequirement)
		.handle_access(all)?
		.create()?;
	let mut paths = vec![
		workspace.to_path_buf(),
		executable.to_path_buf(),
		std::env::current_dir()?,
	];
	if !preload.as_os_str().is_empty() {
		paths.push(preload.into());
	}
	for dir in [
		"/lib",
		"/lib64",
		"/usr/lib",
		"/usr/lib64",
		"/bin",
		"/usr/bin",
		"/nix/store",
		"/usr/local/lib",
		"/usr/local/lib64",
		"/etc/ld.so.cache",
		"/etc/hosts",
		"/etc/host.conf",
		"/etc/nsswitch.conf",
		"/etc/resolv.conf",
		"/etc/gai.conf",
		"/etc/ssl/certs",
		"/etc/pki/tls/certs",
		"/proc/self/fd",
		// Programs size caches by it, and a batch that reads it is never replayed.
		// Leave out cgroup limits, which every `available_parallelism` call would read.
		"/proc/meminfo",
	] {
		let dir = Path::new(dir);
		if dir.try_exists()? {
			paths.push(dir.to_owned());
		}
	}
	// These entrypoints may resolve outside the allowed certificate directories.
	// Grant only each bundle file, excluding sibling email and code-signing roots.
	for bundle in [
		"/etc/ssl/certs/ca-certificates.crt",
		"/etc/pki/tls/certs/ca-bundle.crt",
		"/etc/ssl/ca-bundle.pem",
		"/etc/ssl/cert.pem",
		"/etc/pki/tls/cert.pem",
	] {
		let bundle = Path::new(bundle);
		if bundle.is_file() {
			rules = rules.add_rule(PathBeneath::new(PathFd::new(bundle)?, AccessFs::ReadFile))?;
		}
	}
	if let Some(libraries) = libraries {
		for dir in std::env::split_paths(libraries) {
			if dir.is_absolute() && dir.try_exists()? {
				paths.push(dir);
			}
		}
	}
	for path in paths {
		let access = if path.is_dir() {
			read
		} else {
			read & !landlock::BitFlags::from(AccessFs::ReadDir)
		};
		rules = rules.add_rule(PathBeneath::new(PathFd::new(&path)?, access))?;
	}
	// These character devices discard writes. They do not expose writable host files.
	for device in ["/dev/null", "/dev/zero", "/dev/full"] {
		let path = Path::new(device);
		if path.try_exists()? {
			rules = rules.add_rule(PathBeneath::new(
				PathFd::new(path)?,
				AccessFs::ReadFile | AccessFs::WriteFile,
			))?;
		}
	}
	let status = rules
		.add_rule(PathBeneath::new(PathFd::new(tmp)?, all))?
		.restrict_self()?;
	if status.ruleset != RulesetStatus::FullyEnforced {
		return Err("Landlock did not enforce the full filesystem policy".into());
	}
	Ok(())
}

pub(super) fn enter(workspace: &Path, exe: &Path, library: &Path, tmp: &Path, target_tmp: &Path) -> anyhow::Result<()> {
	use anyhow::Context;
	namespaces().context("creating test namespaces (requires unprivileged user namespaces, or pass --no-sandbox)")?;
	private_mounts(tmp, target_tmp, library).context("making mounts read-only outside test scratch")?;
	filesystem(
		workspace,
		exe,
		library,
		tmp,
		std::env::var_os("LD_LIBRARY_PATH").as_deref(),
	)
	.map_err(|e| anyhow::anyhow!("restricting test filesystem (requires Landlock ABI 2, or pass --no-sandbox): {e}"))
}
