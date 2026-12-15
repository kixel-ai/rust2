//! Re-exec before entering namespaces. The test launcher has one thread and
//! owns its descriptor table, even when the parent runs many shards at once.
use anyhow::{Context, Result};
use std::{
	env, fs,
	os::{fd::AsRawFd, unix::process::CommandExt},
	path::PathBuf,
	process::Command,
};

pub(super) const WITNESS: i32 = 3;
pub(crate) const HELPER: &str = "__vango_test";
#[cfg(any(
	target_os = "macos",
	all(
		target_os = "linux",
		target_env = "gnu",
		any(target_arch = "x86_64", target_arch = "aarch64")
	)
))]
const LIBRARY: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/preload"));

pub(super) fn library(real_time: bool) -> Result<Option<tempfile::TempDir>> {
	if real_time {
		return Ok(None);
	}
	#[cfg(any(
		target_os = "macos",
		all(
			target_os = "linux",
			target_env = "gnu",
			any(target_arch = "x86_64", target_arch = "aarch64")
		)
	))]
	{
		let dir = tempfile::tempdir_in(env::temp_dir())?;
		fs::write(dir.path().join("preload"), LIBRARY)?;
		Ok(Some(dir))
	}
	#[cfg(not(any(
		target_os = "macos",
		all(
			target_os = "linux",
			target_env = "gnu",
			any(target_arch = "x86_64", target_arch = "aarch64")
		)
	)))]
	anyhow::bail!("no deterministic preload on this platform, pass --real-time")
}

pub(crate) fn exec() -> Result<()> {
	let mut args = env::args_os().skip(2);
	let mut next = || args.next().map(PathBuf::from).context("incomplete test invocation");
	let batch = next()?;
	let target_tmp = next()?;
	let workspace = next()?;
	let library = next()?;
	let exe = next()?;
	let mut command = Command::new(&exe);
	command.args(args);
	let marker = if library.as_os_str().is_empty() {
		None
	} else {
		Some(fs::File::create_new(batch.join("loaded"))?)
	};
	#[cfg(target_os = "linux")]
	if !workspace.as_os_str().is_empty() {
		super::sandbox::enter(&workspace, &exe, &library, &batch.join("tmp"), &target_tmp)?;
	}
	#[cfg(not(target_os = "linux"))]
	if !workspace.as_os_str().is_empty() || !target_tmp.is_absolute() {
		anyhow::bail!("test namespaces require Linux")
	}
	if let Some(marker) = &marker {
		let library = if workspace.as_os_str().is_empty() {
			library
		} else {
			target_tmp.join("preload")
		};
		if workspace.as_os_str().is_empty() {
			use std::hash::{DefaultHasher, Hash, Hasher};
			let mut seed = DefaultHasher::new();
			exe.file_name().hash(&mut seed);
			for arg in command.get_args().take_while(|arg| *arg != "--logfile") {
				arg.hash(&mut seed)
			}
			command.env("VANGO_TEST_SEED", seed.finish().to_string());
		}
		let mut fd = marker.as_raw_fd();
		if !workspace.as_os_str().is_empty() {
			// SAFETY: sandbox setup marked all non-stdio descriptors close-on-exec.
			// Reserve the same witness number in every private launcher.
			fd = unsafe { libc::dup2(fd, WITNESS) };
			if fd < 0 {
				return Err(std::io::Error::last_os_error().into());
			}
		}
		// SAFETY: only this single-threaded helper's next exec inherits the witness.
		if unsafe { libc::fcntl(fd, libc::F_SETFD, 0) } == -1 {
			return Err(std::io::Error::last_os_error().into());
		}
		command
			.env(
				if cfg!(target_os = "macos") {
					"DYLD_INSERT_LIBRARIES"
				} else {
					"LD_PRELOAD"
				},
				&library,
			)
			.env("VANGO_TEST_LOADED_FD", fd.to_string());
	}
	Err(command.exec()).with_context(|| format!("executing {}", exe.display()))
}

pub(super) fn ephemeral(key: &std::ffi::OsStr) -> bool {
	let key = key.as_encoded_bytes();
	[
		b"GITHUB_".as_slice(),
		b"ACTIONS_",
		b"RUNNER_",
		b"XDG_",
		b"DIRENV_",
		b"SSH_",
		b"CI_JOB_",
		b"CI_PIPELINE_",
	]
	.iter()
	.any(|prefix| key.starts_with(prefix))
		|| matches!(
			key,
			b"PWD"
				| b"OLDPWD" | b"SHLVL"
				| b"_" | b"TERM"
				| b"TERM_PROGRAM"
				| b"TERM_PROGRAM_VERSION"
				| b"COLORTERM"
				| b"TMUX" | b"TMUX_PANE"
				| b"SESSION_MANAGER"
				| b"USER" | b"LOGNAME"
				| b"CARGO_HOME"
				| b"CARGO_TARGET_DIR"
				| b"CARGO_BUILD_TARGET_DIR"
				| b"NIX_BUILD_TOP"
				| b"NIX_LOG_FD"
				| b"TEMPDIR" | b"out"
				| b"SHELL" | b"HOSTNAME"
				| b"CI_RUN_ID"
				| b"WINDOWID"
		)
}
