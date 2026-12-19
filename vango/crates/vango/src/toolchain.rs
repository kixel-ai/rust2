//! The stock `rustc` a build runs, identified for cache keys.

use std::{
	ffi::OsStr,
	path::{Path, PathBuf},
	process::Command,
	sync::OnceLock,
};

use anyhow::{Context, Result, bail};
use cargo_platform::Cfg;

use crate::{config::Config, package::CrateType, unit::CompileKind};

/// A `rustc` and the facts about it that a build depends on.
#[derive(Debug)]
pub struct Toolchain {
	pub rustc: PathBuf,
	pub rustdoc: PathBuf,
	/// `rustc -vV`, which names the release, commit, host, and LLVM version.
	pub version: String,
	pub sysroot: PathBuf,
	/// What build scripts, proc macros, and their dependencies compile for, and without `--target`
	/// everything else too.
	pub host: Platform,
	/// The `--target` platform, which gets its own units apart from the host's.
	pub target: Option<Platform>,
	/// Whether rustc accepts `-Z` flags: a nightly or dev channel, or `RUSTC_BOOTSTRAP=1`. Cargo
	/// switches such as `panic-abort-tests` take effect only then.
	pub unstable: bool,
	/// The workspace members' lint driver, wrapping `rustc`.
	pub lint_driver: Option<LintDriver>,
}

/// One platform units compile for, with the configuration Cargo applies to it.
#[derive(Debug)]
pub struct Platform {
	pub triple: String,
	pub cfg: Vec<Cfg>,
	pub rustflags: Vec<String>,
	/// The configured `[target] linker`.
	pub linker: Option<PathBuf>,
	/// The linker rustc runs, which [`crate::link::linker`] resolves when a unit first links.
	pub resolved: OnceLock<crate::link::Linker>,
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
	pub fn probe(config: &Config, cwd: &Path, target: Option<&str>) -> Result<Self> {
		let rustc = &config.rustc;
		let bootstrap = config.effective_env("RUSTC_BOOTSTRAP");
		let version = run(rustc, &["-vV"], cwd)?;
		let host = version
			.lines()
			.find_map(|line| line.strip_prefix("host: "))
			.context("`rustc -vV` names no host")?
			.to_owned();
		// Cargo's alias for the host's own triple, which still builds apart from host units.
		let target = target.map(|target| if target == "host-tuple" { host.as_str() } else { target });
		let probe = |triple: &str, flags: Option<&[String]>| -> Result<Platform> {
			let probe_cfg = |flags: &[String]| -> Result<Vec<Cfg>> {
				let mut args = vec!["--print", "cfg"];
				if target.is_some() {
					args.extend(["--target", triple]);
				}
				args.extend(flags.iter().map(String::as_str));
				run_env(rustc, &args, cwd, bootstrap.as_deref())?
					.lines()
					.map(|line| line.parse().with_context(|| format!("parsing cfg '{line}'")))
					.collect()
			};
			let (cfg, rustflags) = match flags {
				Some(flags) => (probe_cfg(flags)?, flags.to_vec()),
				None => {
					// Matching cfg-based rustflags needs a first probe. Freeze the flags used for the
					// final probe so the resolver, build scripts and compiler all see the same target.
					let initial = config.rustflags(triple, None)?;
					let mut cfg = probe_cfg(&initial)?;
					let rustflags = config.rustflags(triple, Some(&cfg))?;
					if rustflags != initial {
						cfg = probe_cfg(&rustflags)?;
					}
					(cfg, rustflags)
				}
			};
			config.validate_target(triple, &cfg)?;
			Ok(Platform {
				linker: config.linker(triple, &cfg)?.map(Path::to_owned),
				triple: triple.to_owned(),
				cfg,
				rustflags,
				resolved: OnceLock::new(),
			})
		};
		// With `--target`, host units take rustflags only from `[host]`, which vango refuses, as
		// Cargo's `host_artifact_uses_only_host_config`; without it they share the target's.
		let (host, target) = match target {
			None => (probe(&host, None)?, None),
			Some(target) => (probe(&host, Some(&[]))?, Some(probe(target, None)?)),
		};
		let sysroot = run(rustc, &["--print", "sysroot"], cwd)?.trim().into();
		let release = version
			.lines()
			.find_map(|line| line.strip_prefix("release: "))
			.context("`rustc -vV` names no release")?;
		// rustc's own rule: `1` unlocks any channel, `-1` locks even nightly, and a crate list
		// unlocks only those crates, which vango cannot rely on for every unit.
		let unstable = match bootstrap.as_deref().and_then(|value| value.to_str()) {
			Some("1") => true,
			Some("-1") => false,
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
			version,
			sysroot,
			host,
			target,
			unstable,
			lint_driver,
		})
	}

	/// The platform a unit of `kind` compiles for.
	pub fn platform(&self, kind: CompileKind) -> &Platform {
		match (kind, &self.target) {
			(CompileKind::Target, Some(target)) => target,
			_ => &self.host,
		}
	}
}

impl Platform {
	pub fn cfg(&self, key: &str) -> Option<&str> {
		self.cfg.iter().find_map(|cfg| match cfg {
			Cfg::KeyPair(name, value) if name.as_str() == key => Some(value.as_str()),
			_ => None,
		})
	}

	pub fn os(&self) -> Option<&str> {
		self.cfg("target_os")
	}

	/// The extension rustc gives an executable crate, as Cargo's `TargetInfo::file_types`.
	fn exe_extension(&self) -> Option<&'static str> {
		match (self.cfg("target_os"), self.cfg("target_arch")) {
			(Some("windows"), _) => Some("exe"),
			(Some("emscripten"), _) => Some("js"),
			(Some("uefi"), _) => Some("efi"),
			(_, Some("wasm32" | "wasm64")) => Some("wasm"),
			_ => None,
		}
	}

	/// The file name rustc gives an executable crate.
	pub fn exe(&self, stem: &str) -> String {
		match self.exe_extension() {
			Some(extension) => format!("{stem}.{extension}"),
			None => stem.to_owned(),
		}
	}

	/// The `(prefix, suffix)` around the crate name of each file rustc writes for a library crate
	/// type, as Cargo's `TargetInfo::file_types`: the library itself, then any Windows import and
	/// export files, which the linker may not write (an MSVC DLL that exports nothing has no import
	/// library, and lld writes no `.dll.exp`). Empty for `bin`.
	pub fn lib_files(&self, crate_type: CrateType) -> &'static [(&'static str, &'static str)] {
		let windows = self.cfg("target_os") == Some("windows");
		let msvc = windows && self.cfg("target_env") == Some("msvc");
		let wasm = matches!(self.cfg("target_arch"), Some("wasm32" | "wasm64"));
		let apple = self.cfg("target_vendor") == Some("apple");
		match crate_type {
			CrateType::Bin => &[],
			CrateType::Lib | CrateType::RLib => &[("lib", ".rlib")],
			CrateType::StaticLib if msvc => &[("", ".lib")],
			CrateType::StaticLib => &[("lib", ".a")],
			CrateType::DyLib | CrateType::CDyLib | CrateType::ProcMacro => {
				if msvc {
					&[("", ".dll"), ("", ".dll.lib"), ("", ".dll.exp")]
				} else if windows {
					&[("", ".dll"), ("lib", ".dll.a")]
				} else if wasm {
					&[("", ".wasm")]
				} else if apple {
					&[("lib", ".dylib")]
				} else {
					&[("lib", ".so")]
				}
			}
		}
	}

	/// The executable among a compile's outputs.
	pub fn find_exe<'a>(&self, files: &'a [PathBuf]) -> Option<&'a PathBuf> {
		let extension = self.exe_extension();
		files
			.iter()
			.find(|f| f.extension().map(|e| e.to_str()) == extension.map(Some))
	}
}

#[cfg(test)]
mod test;

fn run(program: &Path, args: &[&str], cwd: &Path) -> Result<String> {
	run_env(program, args, cwd, None)
}

fn run_env(program: &Path, args: &[&str], cwd: &Path, bootstrap: Option<&OsStr>) -> Result<String> {
	let mut command = Command::new(program);
	command.args(args).current_dir(cwd);
	if let Some(bootstrap) = bootstrap {
		command.env("RUSTC_BOOTSTRAP", bootstrap);
	}
	let output = command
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
