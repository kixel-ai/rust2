//! The thin launcher of rust2's rustc drivers, in plain stable Rust.
//!
//! A driver links its nightly's `librustc_driver`, which only that nightly ships, at a path
//! no prebuilt binary can know. So a driver ships as two binaries: the launcher, named as the
//! tool, which links nothing of rustc's and so always starts, and the driver beside it. The
//! launcher finds the pinned nightly ([`CHANNEL`]) from rustup, or from [`TOOLCHAIN`], fails
//! with the exact `rustup` command when it or a component is missing, and runs the driver
//! with the nightly's libraries on the loader's path and its `cargo` and `rustc` pinned.
//! Cargo runs the launcher as rustc's wrapper too ([`exe`]), so each wrapped compile finds the
//! libraries the same way, with no SIP-protected shell between them on macOS to drop
//! `DYLD_LIBRARY_PATH`.

use std::ffi::{OsStr, OsString};
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode};

pub mod cargo;
pub mod sysroot;

#[cfg(test)]
mod test;

/// The nightly every driver links, which nightly/rust-toolchain.toml pins and sh/canary.sh
/// rewrites both of.
pub const CHANNEL: &str = "nightly-2026-11-12";

/// The variable naming the root of the toolchain to run, which skips rustup: Nix's, or the
/// one a launcher already resolved for the driver it runs and the wrappers that driver starts.
pub const TOOLCHAIN: &str = "RUST2_TOOLCHAIN";

/// The variable the launcher names itself in for its driver, which runs it as rustc's wrapper.
const LAUNCHER: &str = "RUST2_DRIVER_LAUNCHER";

/// The variable the launcher names the driver it runs in, so another driver that inherits
/// [`LAUNCHER`], as one a build script runs would, takes no other's launcher for its own.
const LAUNCHED: &str = "RUST2_DRIVER_LAUNCHED";

#[cfg(unix)]
const LOADER: &str = if cfg!(target_os = "macos") {
	"DYLD_LIBRARY_PATH"
} else {
	"LD_LIBRARY_PATH"
};

#[cfg(unix)]
const SAVED_LOADER: &str = "RUST2_DRIVER_SAVED_LIBRARY_PATH";

/// The file of std's sources, `rust-src`, the one component a driver needs at run time beyond
/// what every toolchain has (rustc, with the `librustc_driver` it links, cargo, and the host's
/// std): [`sysroot`] checks the MIR sysroot from it.
const RUST_SRC: &str = "lib/rustlib/src/rust/library/Cargo.lock";

/// The directory of mbx's Cargo shim, which the launcher runs as the driver's cargo so it
/// caches the dependencies, ahead of the nightly's own.
const CARGO_SHIM: &str = "RUST2_CARGO_SHIM";

/// The `rustup` command that installs everything a driver needs.
pub fn install() -> String {
	format!("rustup toolchain install {CHANNEL} --profile minimal --component rust-src")
}

/// A driver as its launcher runs it.
pub struct Driver {
	/// The tool's name, which its launcher binary has and its messages start with.
	pub tool: &'static str,
	/// The driver binary's name, beside the launcher, without the platform's suffix.
	pub driver: &'static str,
	/// The targets whose MIR sysroot `setup` builds.
	pub sysroot: &'static [&'static str],
}

impl Driver {
	/// Run the launcher: `setup`, or else the driver beside it with the process's arguments.
	pub fn main(&self) -> ExitCode {
		let args: Vec<OsString> = std::env::args_os().collect();
		let result = match args.get(1).and_then(|arg| arg.to_str()) {
			Some("setup") if args.len() == 2 => self.setup(),
			_ => self.launch(&args[1..]),
		};
		match result {
			Ok(code) => code,
			Err(err) => {
				eprintln!("{}: {err}", self.tool);
				ExitCode::FAILURE
			}
		}
	}

	/// Install the toolchain from rustup, unless [`TOOLCHAIN`] names one, and build the MIR
	/// sysroot of each of [`Driver::sysroot`]'s targets.
	fn setup(&self) -> Result<ExitCode, String> {
		if override_root()?.is_none() {
			let install = install();
			eprintln!("{}: running {install}", self.tool);
			let mut words = install.split(' ');
			let status = Command::new(words.next().expect("the command names rustup"))
				.args(words)
				.status()
				.map_err(|err| rustup_error(&err, &install))?;
			if !status.success() {
				return Err(format!("{install} failed ({status})"));
			}
		}
		for target in self.sysroot {
			let dir = sysroot::resolve(self.tool, target)?;
			println!("{}", dir.display());
		}
		Ok(ExitCode::SUCCESS)
	}

	/// Run the driver beside this launcher with `args`, in [`Toolchain::env`]'s environment.
	fn launch(&self, args: &[OsString]) -> Result<ExitCode, String> {
		let toolchain = Toolchain::resolve(self.tool)
			.map_err(|err| format!("{err}\n\nor run `{} setup`, which also builds its std", self.tool))?;
		let exe = std::env::current_exe().map_err(|err| format!("finding this executable: {err}"))?;
		let mut name = OsString::from(self.driver);
		name.push(std::env::consts::EXE_SUFFIX);
		let driver = exe.with_file_name(name);
		let mut cmd = Command::new(&driver);
		cmd.args(args).env(LAUNCHER, &exe).env(LAUNCHED, &driver);
		for (key, value) in toolchain.env() {
			cmd.env(key, value);
		}
		#[cfg(unix)]
		match std::env::var_os(LOADER) {
			Some(value) => cmd.env(SAVED_LOADER, value),
			None => cmd.env_remove(SAVED_LOADER),
		};
		run(cmd, &driver)
	}
}

/// Replace this process with `cmd`, so the driver's exit and signals are the launcher's.
#[cfg(unix)]
fn run(mut cmd: Command, driver: &Path) -> Result<ExitCode, String> {
	use std::os::unix::process::CommandExt;
	let err = cmd.exec();
	Err(format!("running {}: {err}", driver.display()))
}

/// Windows has no `exec`: wait for the driver and exit as it did.
#[cfg(not(unix))]
fn run(mut cmd: Command, driver: &Path) -> Result<ExitCode, String> {
	let status = cmd
		.status()
		.map_err(|err| format!("running {}: {err}", driver.display()))?;
	Ok(ExitCode::from(
		status.code().and_then(|code| u8::try_from(code).ok()).unwrap_or(1),
	))
}

/// The executable cargo runs as this driver: the launcher that started it, if one did, so each
/// wrapped compile finds the toolchain as the CLI did, or else this executable.
pub fn exe() -> std::io::Result<PathBuf> {
	let current = std::env::current_exe()?;
	let launched = std::env::var_os(LAUNCHED).is_some_and(|launched| {
		let launched = Path::new(&launched);
		launched == current || std::fs::canonicalize(launched).ok() == std::fs::canonicalize(&current).ok()
	});
	Ok(match std::env::var_os(LAUNCHER) {
		Some(launcher) if launched => launcher.into(),
		_ => current,
	})
}

/// The pinned nightly's root, holding `rust-src`.
pub struct Toolchain {
	root: PathBuf,
}

impl Toolchain {
	/// The toolchain [`TOOLCHAIN`] names, or else rustup's [`CHANNEL`], if it holds `rust-src`;
	/// never downloading anything. `tool` starts its messages.
	pub fn resolve(tool: &str) -> Result<Self, String> {
		match override_root()? {
			Some(root) => Self::check(root, tool, true),
			None => Self::check(rustup(tool)?, tool, false),
		}
	}

	/// The toolchain at `root`, if it holds `rust-src`, which [`TOOLCHAIN`] named if `named`,
	/// or else rustup.
	fn check(root: PathBuf, tool: &str, named: bool) -> Result<Self, String> {
		let toolchain = Self { root };
		let rustc = toolchain.bin("rustc");
		if !rustc.is_file() {
			return Err(format!(
				"the toolchain at {} holds no {}",
				toolchain.root.display(),
				rustc.display()
			));
		}
		match (toolchain.root.join(RUST_SRC).exists(), named) {
			(true, _) => Ok(toolchain),
			(false, true) => Err(format!(
				"{TOOLCHAIN} is {}, which lacks rust-src",
				toolchain.root.display()
			)),
			(false, false) => Err(format!(
				"the {CHANNEL} toolchain lacks rust-src: install everything {tool} needs with\n\n    {}",
				install()
			)),
		}
	}

	/// The toolchain's root.
	pub fn root(&self) -> &Path {
		&self.root
	}

	/// The toolchain's executable `name`.
	pub fn bin(&self, name: &str) -> PathBuf {
		self.root
			.join("bin")
			.join(format!("{name}{}", std::env::consts::EXE_SUFFIX))
	}

	/// The environment a driver runs in: the loader finds the toolchain's libraries, and cargo
	/// and rustc are the toolchain's, whatever the caller's are, as `-Zbuild-std` and a nightly
	/// rustc's MIR need, but for mbx's Cargo shim, which runs the toolchain's cargo from `PATH`.
	pub fn env(&self) -> Vec<(&'static str, OsString)> {
		let bin = self.root.join("bin");
		let cargo = match std::env::var_os(CARGO_SHIM).filter(|dir| !dir.is_empty()) {
			Some(dir) => Path::new(&dir).join(format!("cargo{}", std::env::consts::EXE_SUFFIX)),
			None => self.bin("cargo"),
		};
		vec![
			(TOOLCHAIN, self.root.clone().into_os_string()),
			("CARGO", cargo.into_os_string()),
			("RUSTC", self.bin("rustc").into_os_string()),
			// Windows loads the driver's DLLs from `PATH`.
			("PATH", prepend("PATH", &bin)),
			#[cfg(unix)]
			(LOADER, prepend(LOADER, &self.root.join("lib"))),
		]
	}
}

/// Restore the caller's loader path once the driver has loaded rustc. Otherwise even
/// linkers started inside rustc can load the nightly's LLVM instead of their own.
///
/// # Safety
/// Call only at single-threaded driver startup, before any other environment readers.
#[cfg(unix)]
pub unsafe fn restore_loader_path() {
	if std::env::var_os(LAUNCHED).is_none() {
		return;
	}
	// SAFETY: The caller guarantees exclusive access to the environment at startup.
	unsafe {
		match std::env::var_os(SAVED_LOADER) {
			Some(value) => {
				std::env::set_var(LOADER, value);
				std::env::remove_var(SAVED_LOADER);
			}
			None => std::env::remove_var(LOADER),
		}
	}
}

/// The variable `var`'s paths with `dir` first.
fn prepend(var: &str, dir: &Path) -> OsString {
	let Some(rest) = std::env::var_os(var).filter(|rest| !rest.is_empty()) else {
		return dir.as_os_str().to_owned();
	};
	let paths = std::iter::once(dir.to_path_buf()).chain(std::env::split_paths(&rest));
	std::env::join_paths(paths).unwrap_or_else(|_| dir.as_os_str().to_owned())
}

/// The absolute root [`TOOLCHAIN`] names, if it names one.
fn override_root() -> Result<Option<PathBuf>, String> {
	match std::env::var_os(TOOLCHAIN).filter(|root| !root.is_empty()) {
		Some(root) => std::path::absolute(&root)
			.map(Some)
			.map_err(|err| format!("resolving {TOOLCHAIN}: {err}")),
		None => Ok(None),
	}
}

/// The root of rustup's [`CHANNEL`], from the rustc rustup names in it. A missing toolchain
/// is an error naming the command that installs it: rustup must not install one unasked.
fn rustup(tool: &str) -> Result<PathBuf, String> {
	let install = install();
	let output = Command::new("rustup")
		.args(["which", "--toolchain", CHANNEL, "rustc"])
		.env("RUSTUP_AUTO_INSTALL", "0")
		.output()
		.map_err(|err| rustup_error(&err, &install))?;
	if !output.status.success() {
		return Err(format!(
			"{tool} needs the {CHANNEL} toolchain, which rustup has not installed ({}): install it with\n\n    {install}",
			String::from_utf8_lossy(&output.stderr).trim()
		));
	}
	let rustc = PathBuf::from(OsStr::new(String::from_utf8_lossy(&output.stdout).trim()));
	rustc
		.parent()
		.and_then(Path::parent)
		.map(Path::to_path_buf)
		.ok_or_else(|| {
			format!(
				"rustup named {} as {CHANNEL}'s rustc, which is in no toolchain",
				rustc.display()
			)
		})
}

fn rustup_error(err: &std::io::Error, install: &str) -> String {
	match err.kind() {
		std::io::ErrorKind::NotFound => format!(
			"rustup is not on PATH: set {TOOLCHAIN} to the root of a {CHANNEL} toolchain, or install rustup from https://rustup.rs, then run\n\n    {install}"
		),
		_ => format!("running rustup: {err}"),
	}
}
