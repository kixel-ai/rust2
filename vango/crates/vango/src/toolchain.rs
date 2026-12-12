//! The stock `rustc` a build runs, identified for cache keys.

use std::{
	path::{Path, PathBuf},
	process::Command,
};

use anyhow::{Context, Result, bail};
use cargo_platform::Cfg;

use crate::config::Config;

/// A `rustc` and the facts about it that a build depends on.
#[derive(Debug)]
pub struct Toolchain {
	pub rustc: PathBuf,
	pub rustdoc: PathBuf,
	/// `rustc -vV`, which names the release, commit, host, and LLVM version.
	pub version: String,
	pub host: String,
	pub cfg: Vec<Cfg>,
	pub rustflags: Vec<String>,
	pub sysroot: PathBuf,
	/// Whether rustc accepts `-Z` flags: a nightly or dev channel, or `RUSTC_BOOTSTRAP=1`. Cargo
	/// switches such as `panic-abort-tests` take effect only then.
	pub unstable: bool,
	/// The workspace members' lint driver, wrapping `rustc`.
	pub lint_driver: Option<LintDriver>,
}

/// `clippy-driver`, which Cargo runs as `clippy-driver rustc <args>` for workspace members.
#[derive(Debug)]
pub struct LintDriver {
	pub path: PathBuf,
	/// `clippy-driver --version`, which keys its lints apart from another release's.
	pub version: String,
}

impl Toolchain {
	/// Query `rustc` from `cwd`, so a `rust-toolchain.toml` there selects it.
	pub fn probe(config: &Config, cwd: &Path) -> Result<Self> {
		let rustc = &config.rustc;
		let version = run(rustc, &["-vV"], cwd)?;
		let host = version
			.lines()
			.find_map(|line| line.strip_prefix("host: "))
			.context("`rustc -vV` names no host")?
			.to_owned();
		let probe_cfg = |flags: &[String]| -> Result<Vec<Cfg>> {
			let mut args = vec!["--print", "cfg"];
			args.extend(flags.iter().map(String::as_str));
			run(rustc, &args, cwd)?
				.lines()
				.map(|line| line.parse().with_context(|| format!("parsing cfg '{line}'")))
				.collect()
		};
		// Matching cfg-based rustflags needs a first probe. Freeze the flags used for the
		// final probe so the resolver, build scripts and compiler all see the same target.
		let initial = config.rustflags(&host, None)?;
		let mut cfg = probe_cfg(&initial)?;
		let rustflags = config.rustflags(&host, Some(&cfg))?;
		if rustflags != initial {
			cfg = probe_cfg(&rustflags)?;
		}
		config.validate_targets(&host, &cfg)?;
		let sysroot = run(rustc, &["--print", "sysroot"], cwd)?.trim().into();
		let release = version
			.lines()
			.find_map(|line| line.strip_prefix("release: "))
			.context("`rustc -vV` names no release")?;
		// rustc's own rule: `1` unlocks any channel, `-1` locks even nightly, and a crate list
		// unlocks only those crates, which vango cannot rely on for every unit.
		let unstable = match std::env::var("RUSTC_BOOTSTRAP").as_deref() {
			Ok("1") => true,
			Ok("-1") => false,
			_ => release.contains("-nightly") || release.contains("-dev"),
		};
		let lint_driver = match &config.lint_driver {
			Some(path) => Some(LintDriver {
				version: run(path, &["--version"], cwd)?,
				path: path.clone(),
			}),
			None => None,
		};
		Ok(Self {
			rustc: rustc.to_owned(),
			rustdoc: config.rustdoc.clone(),
			rustflags,
			version,
			host,
			cfg,
			sysroot,
			unstable,
			lint_driver,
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
	String::from_utf8(output.stdout).with_context(|| format!("{} printed non-UTF-8 output", program.display()))
}
