//! Run a nightly driver on the workspace the caller is in.

use std::ffi::{OsStr, OsString};
use std::path::{Path, PathBuf};

use serde::Deserialize;

use crate::project::output;
use crate::toolchain::{Repo, Toolchain, find};
use crate::{Error, Result, run};

#[cfg(test)]
mod test;

/// Build the driver and run it with `args` from `cwd`, outside cargo, so its nested checks find
/// the Cargo shim on PATH rather than `$CARGO`.
pub fn run_driver(package: &str, binary: &str, repo: &Repo, cwd: &Path, args: &[OsString]) -> Result<()> {
	// Built from the caller's directory, so cargo reports the executable in the caller's target
	// directory and for the caller's build target.
	let manifest = repo.workspace(Toolchain::Nightly).join("driver/Cargo.toml");
	let mut build = repo.cargo(Toolchain::Nightly)?;
	build
		.current_dir(cwd)
		.args([
			"build",
			"--quiet",
			"--locked",
			"--release",
			"--message-format=json-render-diagnostics",
			"--package",
			package,
			"--bin",
			binary,
			"--manifest-path",
		])
		.arg(manifest);
	let mut driver = Driver::build(repo, &mut build, binary)?.command()?;
	run(driver.current_dir(cwd).args(args))
}

/// Launch apart from cargo, preserving its target directory and the driver's DLL search path.
pub struct Driver<'a> {
	repo: &'a Repo,
	exe: PathBuf,
	extract: Option<PathBuf>,
}

impl<'a> Driver<'a> {
	pub fn build(repo: &'a Repo, build: &mut std::process::Command, name: &str) -> Result<Self> {
		Ok(Self {
			repo,
			exe: executable(&output(build)?, name)?,
			extract: None,
		})
	}

	pub fn with_extractor(mut self, helper: Self) -> Self {
		self.extract = Some(helper.exe);
		self
	}

	pub fn command(&self) -> Result<std::process::Command> {
		let repo = self.repo;
		let mut command = repo.command(Toolchain::Nightly, &self.exe)?;
		if let Some(extract) = &self.extract {
			command.env("RUST2_EXTRACT", extract);
		}
		if cfg!(windows) {
			// Windows loads rustc's DLLs through PATH: the sysroot's, behind the caller's cargo.
			let path = command
				.get_envs()
				.find(|(name, _)| *name == "PATH")
				.and_then(|(_, value)| value.map(OsStr::to_owned))
				.or_else(|| std::env::var_os("PATH"));
			let cargo = find("cargo", path.as_deref())?;
			let sysroot = output(repo.command(Toolchain::Nightly, "rustc")?.args(["--print", "sysroot"]))?;
			let sysroot =
				String::from_utf8(sysroot).map_err(|err| Error::msg(format!("rustc --print sysroot: {err}")))?;
			let path = dll_path(
				cargo.parent().unwrap_or(Path::new(".")),
				Path::new(sysroot.trim_end()),
				path.as_deref(),
			)?;
			command.env("PATH", path);
		}
		Ok(command)
	}
}

/// A cargo build message, of which only an artifact's names an executable.
#[derive(Deserialize)]
struct Message {
	executable: Option<PathBuf>,
	target: Option<Target>,
}

#[derive(Deserialize)]
struct Target {
	name: String,
}

/// The executable cargo's JSON messages report.
fn executable(stdout: &[u8], name: &str) -> Result<PathBuf> {
	let mut found = None;
	for line in stdout.split(|byte| *byte == b'\n').filter(|line| !line.is_empty()) {
		let message: Message =
			serde_json::from_slice(line).map_err(|err| Error::msg(format!("cargo build's message: {err}")))?;
		if message.target.is_some_and(|target| target.name == name) {
			found = message.executable.or(found);
		}
	}
	found.ok_or_else(|| Error::msg(format!("cargo built no {name} executable")))
}

/// `path` behind the caller's cargo's directory and the sysroot's `bin`.
fn dll_path(cargo: &Path, sysroot: &Path, path: Option<&OsStr>) -> Result<OsString> {
	let rest = path.map(std::env::split_paths).into_iter().flatten();
	std::env::join_paths([cargo.to_path_buf(), sysroot.join("bin")].into_iter().chain(rest))
		.map_err(|err| Error::msg(format!("PATH: {err}")))
}
