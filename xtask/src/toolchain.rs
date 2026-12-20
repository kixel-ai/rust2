//! The one place a command learns which toolchain it runs on.

use std::ffi::{OsStr, OsString};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::OnceLock;

use crate::{Error, Result, run};

#[cfg(test)]
mod test;

/// The workspace a command builds in, and so the toolchain it runs.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Toolchain {
	/// The root workspace, on `rust-toolchain.toml`'s stable.
	Stable,
	/// `nightly/`'s workspace, on `nightly/rust-toolchain.toml`'s nightly, which links rustc's internals.
	Nightly,
}

/// Variables a caller's cargo context leaves that would pick another toolchain, cargo, or
/// wrapper for a child: `$CARGO` under mbx's shim names the cargo it chains to, which compiles
/// uncached, and a rustup proxy exports the toolchain it ran to everything below it.
const INHERITED: [&str; 4] = [
	"CARGO",
	"RUSTUP_TOOLCHAIN",
	"RUSTC_WORKSPACE_WRAPPER",
	"CARGO_BUILD_WARNINGS",
];

/// The checkout, and how each toolchain is reached from it.
pub struct Repo {
	root: PathBuf,
	nightly: OnceLock<Nightly>,
}

/// How a command reaches the nightly.
#[derive(Debug, PartialEq, Eq)]
struct Nightly {
	channel: String,
	/// The dev shell's toolchain, with mbx's Cargo shim kept ahead of it: the PATH to run with.
	path: Option<OsString>,
	clippy_driver: PathBuf,
}

impl Repo {
	pub fn new(root: PathBuf) -> Self {
		Self {
			root,
			nightly: OnceLock::new(),
		}
	}

	pub fn root(&self) -> &Path {
		&self.root
	}

	/// The workspace directory of `toolchain`.
	pub fn workspace(&self, toolchain: Toolchain) -> PathBuf {
		match toolchain {
			Toolchain::Stable => self.root.clone(),
			Toolchain::Nightly => self.root.join("nightly"),
		}
	}

	/// `program` run in `toolchain`'s workspace on that toolchain, and nothing the caller's
	/// cargo context set: rustup selects the nightly by `RUSTUP_TOOLCHAIN`, never by the
	/// working directory alone, which a rustup proxy's export above would override.
	pub fn command(&self, toolchain: Toolchain, program: impl AsRef<OsStr>) -> Result<Command> {
		let mut command = Command::new(program);
		command.current_dir(self.workspace(toolchain));
		for name in INHERITED {
			command.env_remove(name);
		}
		if toolchain == Toolchain::Nightly {
			let nightly = self.nightly()?;
			command.env("RUSTUP_TOOLCHAIN", &nightly.channel);
			if let Some(path) = &nightly.path {
				command.env("PATH", path);
			}
		}
		Ok(command)
	}

	pub fn cargo(&self, toolchain: Toolchain) -> Result<Command> {
		self.command(toolchain, "cargo")
	}

	/// Prepare the pinned nightly toolchain before stable nextest fans out.
	pub fn ensure_nightly(&self) -> Result<()> {
		self.nightly().map(drop)
	}

	/// Enforce clippy from `command`'s own compile, which a test run then shares.
	pub fn clippy(&self, toolchain: Toolchain, command: &mut Command) -> Result<()> {
		let driver = match toolchain {
			Toolchain::Stable => find("clippy-driver", std::env::var_os("PATH").as_deref())?,
			Toolchain::Nightly => self.nightly()?.clippy_driver.clone(),
		};
		command
			.env("CARGO_BUILD_WARNINGS", "deny")
			.env("RUSTC_WORKSPACE_WRAPPER", driver);
		Ok(())
	}

	fn nightly(&self) -> Result<&Nightly> {
		if let Some(nightly) = self.nightly.get() {
			return Ok(nightly);
		}
		let file = self.root.join("nightly/rust-toolchain.toml");
		let text = std::fs::read_to_string(&file).map_err(|err| Error::msg(format!("{}: {err}", file.display())))?;
		let channel = channel(&text).ok_or_else(|| Error::msg(format!("{}: no nightly channel", file.display())))?;
		let toolchain = std::env::var_os("RUST2_TOOLCHAIN").filter(|dir| !dir.is_empty());
		let nightly = match toolchain {
			Some(dir) => {
				let bin = PathBuf::from(dir).join("bin");
				let shim = std::env::var_os("RUST2_CARGO_SHIM").filter(|dir| !dir.is_empty());
				let path = nightly_path(shim.as_deref(), &bin, std::env::var_os("PATH").as_deref())?;
				Nightly {
					channel,
					path: Some(path),
					clippy_driver: bin.join(exe("clippy-driver")),
				}
			}
			None => {
				// rustup installs the nightly with the components and targets nightly/'s file
				// names, which it reads only from there, before RUSTUP_TOOLCHAIN names it anywhere.
				let mut probe = Command::new("rustc");
				probe
					.arg("-V")
					.current_dir(self.workspace(Toolchain::Nightly))
					.stdout(Stdio::null());
				for name in INHERITED {
					probe.env_remove(name);
				}
				run(&mut probe)?;
				let clippy_driver = find("clippy-driver", std::env::var_os("PATH").as_deref())?;
				Nightly {
					channel,
					path: None,
					clippy_driver,
				}
			}
		};
		Ok(self.nightly.get_or_init(|| nightly))
	}
}

/// The `channel` a rust-toolchain.toml pins, if it is a dated nightly.
fn channel(text: &str) -> Option<String> {
	let value = text
		.lines()
		.find_map(|line| line.trim().strip_prefix("channel = \""))?
		.strip_suffix('"')?;
	let date = value.strip_prefix("nightly-")?;
	let digits = date.split('-').map(str::len).collect::<Vec<_>>();
	let dated = digits == [4, 2, 2] && date.chars().all(|c| c.is_ascii_digit() || c == '-');
	dated.then(|| value.to_owned())
}

/// The dev shell's nightly `bin` ahead of PATH, with mbx's Cargo shim ahead of both, since it
/// chains to the next cargo on PATH.
fn nightly_path(shim: Option<&OsStr>, bin: &Path, path: Option<&OsStr>) -> Result<OsString> {
	let rest = path.map(std::env::split_paths).into_iter().flatten();
	let dirs = shim
		.map(PathBuf::from)
		.into_iter()
		.chain([bin.to_path_buf()])
		.chain(rest);
	std::env::join_paths(dirs).map_err(|err| Error::msg(format!("PATH: {err}")))
}

/// `name` as the platform names an executable.
pub fn exe(name: &str) -> String {
	format!("{name}{}", std::env::consts::EXE_SUFFIX)
}

/// The first `name` on `path`.
pub fn find(name: &str, path: Option<&OsStr>) -> Result<PathBuf> {
	let file = exe(name);
	path.map(std::env::split_paths)
		.into_iter()
		.flatten()
		.map(|dir| dir.join(&file))
		.find(|candidate| candidate.is_file())
		.ok_or_else(|| Error::msg(format!("{name} is not on PATH")))
}
