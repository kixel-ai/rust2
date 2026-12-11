//! The stock `rustc` a build runs, identified for cache keys.

use std::{
	path::{Path, PathBuf},
	process::Command,
};

use anyhow::{Context, Result, bail};
use cargo_platform::Cfg;

/// A `rustc` and the facts about it that a build depends on.
#[derive(Debug)]
pub struct Toolchain {
	pub rustc: PathBuf,
	pub rustdoc: PathBuf,
	/// `rustc -vV`, which names the release, commit, host, and LLVM version.
	pub version: String,
	pub host: String,
	pub cfg: Vec<Cfg>,
	pub sysroot: PathBuf,
}

impl Toolchain {
	/// Query `rustc` from `cwd`, so a `rust-toolchain.toml` there selects it.
	pub fn probe(rustc: &Path, rustdoc: &Path, cwd: &Path) -> Result<Self> {
		let version = run(rustc, &["-vV"], cwd)?;
		let host = version
			.lines()
			.find_map(|line| line.strip_prefix("host: "))
			.context("`rustc -vV` names no host")?
			.to_owned();
		let cfg = run(rustc, &["--print", "cfg"], cwd)?
			.lines()
			.map(|line| line.parse().with_context(|| format!("parsing cfg `{line}`")))
			.collect::<Result<_>>()?;
		let sysroot = run(rustc, &["--print", "sysroot"], cwd)?.trim().into();
		Ok(Self {
			rustc: rustc.to_owned(),
			rustdoc: rustdoc.to_owned(),
			version,
			host,
			cfg,
			sysroot,
		})
	}

	pub fn os(&self) -> Option<&str> {
		self.cfg.iter().find_map(|cfg| match cfg {
			Cfg::KeyPair(key, value) if key.as_str() == "target_os" => Some(value.as_str()),
			_ => None,
		})
	}

	/// The file name rustc gives an executable crate.
	pub fn exe(&self, stem: &str) -> String {
		if self.os() == Some("windows") {
			format!("{stem}.exe")
		} else {
			stem.to_owned()
		}
	}
}

fn run(program: &Path, args: &[&str], cwd: &Path) -> Result<String> {
	let output = Command::new(program)
		.args(args)
		.current_dir(cwd)
		.output()
		.with_context(|| format!("running {}", program.display()))?;
	if !output.status.success() {
		bail!(
			"`{} {}` failed:\n{}",
			program.display(),
			args.join(" "),
			String::from_utf8_lossy(&output.stderr)
		);
	}
	String::from_utf8(output.stdout).context("rustc printed non-UTF-8 output")
}
