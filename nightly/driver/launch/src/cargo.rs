//! The binary as a CLI: run cargo on a package with this binary as rustc.

use std::ffi::OsStr;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode, Stdio};

/// The compiler path that marks calls from a workspace check.
pub const RUSTC: &str = "RUST2_DRIVER_RUSTC";

/// The cache [`crate::cargo::Wrap::All`] found in `RUSTC_WRAPPER` before it took that
/// variable for the driver.
pub const CACHE: &str = "RUST2_DRIVER_CACHE";

/// Whether two compiler paths name the same executable.
pub fn same_path(path: &Path, exe: &Path) -> bool {
	path == exe
		|| (path.is_absolute()
			&& std::fs::canonicalize(path).is_ok_and(|path| std::fs::canonicalize(exe).is_ok_and(|exe| path == exe)))
}

/// The file the wrapper creates once it has run a job, so the CLI knows cargo compiled
/// the configured library at all.
pub const RAN: &str = "RUST2_DRIVER_RAN";

/// The command line every driver takes:
/// `--config <file> (--out <dir> | --census <path>) [--manifest-path <Cargo.toml>] [-- <cargo args>]`,
/// or the same without `--config` for a driver that has none, as `Args<()>`.
pub struct Args<Config = PathBuf> {
	/// The driver's config file, absolute.
	pub config: Config,
	/// What to write.
	pub output: Output,
	/// The package's `Cargo.toml`, absolute: beside the config, or else in the current
	/// directory, unless given.
	pub manifest: PathBuf,
	/// Passed on to `cargo check`.
	pub cargo: Vec<String>,
}

/// What a driver writes, absolute.
pub enum Output {
	/// Its output, into this directory.
	Dir(PathBuf),
	/// A census of what it refuses, to this file or directory, as the driver says, instead.
	Census(PathBuf),
}

impl Args {
	/// Parse `args`, without the program name, or `None` after printing `usage` for
	/// `--help`. An error ends with `usage`.
	pub fn parse(args: &[String], usage: &str) -> Result<Option<Self>, String> {
		let Some(args) = parse(args, usage, true)? else {
			return Ok(None);
		};
		let config = args
			.config
			.clone()
			.ok_or_else(|| format!("--config is required\n\n{usage}"))?;
		Ok(Some(args.with(config)))
	}
}

impl Args<()> {
	/// Parse `args` as [`Args::parse`] does, refusing `--config`.
	pub fn parse_configless(args: &[String], usage: &str) -> Result<Option<Self>, String> {
		Ok(parse(args, usage, false)?.map(|args| args.with(())))
	}
}

impl<Config> Args<Config> {
	fn with<Other>(self, config: Other) -> Args<Other> {
		Args {
			config,
			output: self.output,
			manifest: self.manifest,
			cargo: self.cargo,
		}
	}
}

/// Parse `args`, taking `--config` if `configured`, and defaulting the manifest to the
/// one beside the config, or else in the current directory.
fn parse(args: &[String], usage: &str, configured: bool) -> Result<Option<Args<Option<PathBuf>>>, String> {
	let mut config = None;
	let mut out = None;
	let mut census = None;
	let mut manifest = None;
	let mut cargo: &[String] = &[];
	let mut rest = args;
	while let [arg, tail @ ..] = rest {
		rest = tail;
		match arg.as_str() {
			"--config" if !configured => return Err(format!("unexpected argument {arg}\n\n{usage}")),
			"--config" | "--out" | "--census" | "--manifest-path" => {
				let [value, tail @ ..] = rest else {
					return Err(format!("{arg} needs a value\n\n{usage}"));
				};
				rest = tail;
				let slot = match arg.as_str() {
					"--config" => &mut config,
					"--out" => &mut out,
					"--census" => &mut census,
					_ => &mut manifest,
				};
				if slot.is_some() {
					return Err(format!("{arg} is given twice\n\n{usage}"));
				}
				*slot = Some(absolute(Path::new(value))?);
			}
			"--" => {
				cargo = rest;
				break;
			}
			"-h" | "--help" => {
				println!("{usage}");
				return Ok(None);
			}
			_ => return Err(format!("unexpected argument {arg}\n\n{usage}")),
		}
	}
	let output = match (out, census) {
		(Some(out), None) => Output::Dir(out),
		(None, Some(census)) => Output::Census(census),
		_ => return Err(format!("one of --out and --census is required\n\n{usage}")),
	};
	let manifest = match (manifest, &config) {
		(Some(manifest), _) => manifest,
		(None, Some(config)) => config
			.parent()
			.expect("an absolute file path has a parent")
			.join("Cargo.toml"),
		(None, None) => absolute(Path::new("Cargo.toml"))?,
	};
	Ok(Some(Args {
		config,
		output,
		manifest,
		cargo: cargo.to_vec(),
	}))
}

/// A `cargo check` of one package's library, with this executable, or its launcher, as rustc.
pub struct Check<'a> {
	/// The driver's name, which names its target directory.
	pub tool: &'a str,
	/// The package's `Cargo.toml`, absolute.
	pub manifest: &'a Path,
	/// The cargo package whose library the driver handles.
	pub package: &'a str,
	/// The `Cargo.toml` of a package that depends on it, which cargo resolves it through
	/// instead of its own workspace, if any, absolute.
	pub root: Option<&'a Path>,
	/// The target to check for, or `None` for the host.
	pub target: Option<&'a str>,
	/// Passed on to `cargo check`, such as `--features`.
	pub args: &'a [String],
	/// The environment cargo runs in, which the wrapper reads its job from.
	pub env: &'a [(&'a str, &'a OsStr)],
	/// Where cargo builds, absolute, if not [`target_dir`]'s for the manifest: another
	/// package's, whose crates this check then shares.
	pub target_dir: Option<&'a Path>,
	/// Where cargo runs, which it reads its config and a `--config` path from, absolute, if
	/// not the package's directory: another package's, whose config this check then shares.
	pub dir: Option<&'a Path>,
	/// Which crates cargo compiles through this executable.
	pub wrap: Wrap,
}

/// Which crates cargo compiles through the driver.
pub enum Wrap {
	/// Every crate, as cargo's `RUSTC_WRAPPER`.
	All,
	/// The workspace's own crates, as cargo's `RUSTC_WORKSPACE_WRAPPER`, and every other crate
	/// with this executable as cargo's `RUSTC`, which it compiles as rustc would: a cache in
	/// cargo's `RUSTC_WRAPPER`, such as mbx's, then serves those, and runs the wrapper for
	/// the workspace's own, whose compilation writes the driver's output. The executable
	/// tells the two apart by whether cargo passes it itself as the rustc to wrap.
	///
	/// `RUSTC` spells the executable's path apart from the wrapper's, as mbx 1.30 tells a
	/// workspace crate by cargo passing its wrapper the wrapper's own path as rustc's.
	Workspace,
}

impl Wrap {
	/// Set `cmd`'s environment so cargo compiles through `exe` as this says.
	pub fn apply(&self, cmd: &mut Command, exe: &Path) {
		// Cargo sets these for build scripts alone, which a wrapper tells its calls by.
		for (key, _) in std::env::vars_os() {
			if key.to_str().is_some_and(|key| key.starts_with("CARGO_CFG_")) {
				cmd.env_remove(key);
			}
		}
		match self {
			Wrap::All => {
				// mbx's Cargo shim forces `CARGO_INCREMENTAL=0` and keeps incremental state
				// itself, for the compiles it caches, which exclude the one the driver runs
				// itself: without this, an edit recompiles the package from nothing.
				if std::env::var_os("MBX_INCREMENTAL").is_none() {
					cmd.env("MBX_INCREMENTAL", "1");
				}
				// The driver takes cargo's wrapper, so it keeps a cache already there, such as
				// vango-shim, to hand the crates it does not select.
				match std::env::var_os("RUSTC_WRAPPER")
					.filter(|cache| !cache.is_empty() && !same_path(Path::new(cache), exe))
				{
					Some(cache) => cmd.env(CACHE, cache),
					None => cmd.env_remove(CACHE),
				};
				cmd.env("RUSTC_WRAPPER", exe)
			}
			// Only a wrapper in the environment wraps rustc, whatever cargo's config names: a
			// cache's Cargo shim sets its own, as mbx's does, and inside a cache's session,
			// such as the tests mbx runs, the session's wrapper stays, since a nested shim
			// passes cargo through without setting one.
			Wrap::Workspace => cmd
				.env_remove(CACHE)
				.env("RUSTC", rustc(exe))
				.env(RUSTC, exe)
				.env("RUSTC_WORKSPACE_WRAPPER", exe)
				.env("RUSTC_WRAPPER", std::env::var_os("RUSTC_WRAPPER").unwrap_or_default()),
		};
	}
}

impl Check<'_> {
	/// Run it. Cargo can't tell the driver's output is stale, so when it finds the package
	/// fresh and never runs the wrapper, the package is cleaned and checked again. Only
	/// then: an edit leaves the package stale, which cargo recompiles with its
	/// incremental state, a clean would delete.
	pub fn run(&self) -> Result<ExitCode, String> {
		let exe = crate::exe().map_err(|err| format!("finding this executable: {err}"))?;
		self.run_using(&exe, command)
	}

	/// Run through a separate helper, with the caller's Cargo environment.
	pub fn run_using(&self, exe: &Path, command: impl Fn() -> Command) -> Result<ExitCode, String> {
		let target_dir = match self.target_dir {
			Some(dir) => dir.to_path_buf(),
			None => target_dir(self.tool, Some(self.manifest))?,
		};
		let package_dir = (self.dir).unwrap_or_else(|| self.manifest.parent().expect("a manifest path has a parent"));
		let cargo = |subcommand: &str| {
			let mut cmd = command();
			// Cargo reads its config from where it runs, so run where the package is.
			cmd.current_dir(package_dir).envs(self.env.iter().copied());
			self.wrap.apply(&mut cmd, exe);
			cmd.arg(subcommand)
				.arg("--manifest-path")
				.arg(self.root.unwrap_or(self.manifest))
				.arg("--package")
				.arg(self.package)
				.arg("--target-dir")
				.arg(&target_dir);
			if let Some(target) = self.target {
				cmd.arg("--target").arg(target);
			}
			cmd
		};
		// Its own, since runs may share a target directory.
		let ran = target_dir.join(format!("{}-{}.ran", self.tool, std::process::id()));
		// Whether the check passed and the wrapper ran. The first check's stdout, such as
		// `--message-format=json`, is held back until it decides the run, so a caller never
		// reads a build that finished before the one that translates.
		let check = |first: bool| -> Result<Option<bool>, String> {
			match std::fs::remove_file(&ran) {
				Err(err) if err.kind() != std::io::ErrorKind::NotFound => {
					return Err(format!("removing {}: {err}", ran.display()));
				}
				_ => {}
			}
			let mut cmd = cargo("check");
			cmd.arg("--lib").args(self.args).env(RAN, &ran);
			if first {
				cmd.stdout(Stdio::piped());
			}
			let output = cmd
				.spawn()
				.and_then(|child| child.wait_with_output())
				.map_err(|err| format!("running cargo: {err}"))?;
			let compiled = ran.exists();
			let _ = std::fs::remove_file(&ran);
			let checked = output.status.success().then_some(compiled);
			if checked != Some(false) {
				std::io::stdout()
					.write_all(&output.stdout)
					.map_err(|err| format!("writing cargo's output: {err}"))?;
			}
			Ok(checked)
		};
		match check(true)? {
			None => return Ok(ExitCode::FAILURE),
			Some(true) => return Ok(ExitCode::SUCCESS),
			Some(false) => {}
		}
		// Show what it says only when it fails: `--quiet` would hide even its error.
		let clean = cargo("clean")
			.args(resolution(self.args))
			.args(profile(self.args).map(|p| ["--profile", p]).into_iter().flatten())
			.output()
			.map_err(|err| format!("running cargo clean: {err}"))?;
		if !clean.status.success() {
			return Err(format!(
				"cargo clean of {} failed ({}): {}",
				target_dir.display(),
				clean.status,
				String::from_utf8_lossy(&clean.stderr).trim()
			));
		}
		match check(false)? {
			None => Ok(ExitCode::FAILURE),
			Some(true) => Ok(ExitCode::SUCCESS),
			// A library the wrapper never recognized would otherwise succeed with nothing written.
			Some(false) => Err(format!("cargo compiled no library of package {}", self.package)),
		}
	}
}

/// `exe`'s path spelled through its directory's `.`, as [`Wrap::Workspace`] names it cargo's
/// rustc.
fn rustc(exe: &Path) -> PathBuf {
	let (Some(dir), Some(name)) = (exe.parent(), exe.file_name()) else {
		return exe.to_path_buf();
	};
	dir.join(".").join(name)
}

/// `CARGO_INCREMENTAL=1` for a translator's check, unless the caller set it: every edit
/// recompiles the analyzed package, which its incremental state shortens several times,
/// even on a host whose cargo config turns incremental compilation off for a cache.
pub fn incremental() -> Option<(&'static str, &'static OsStr)> {
	std::env::var_os("CARGO_INCREMENTAL")
		.is_none()
		.then(|| ("CARGO_INCREMENTAL", OsStr::new("1")))
}

/// Where `tool` builds, absolute: `CARGO_TARGET_DIR`, or its own directory in the target
/// directory of the workspace `manifest`, or the current directory, belongs to.
pub fn target_dir(tool: &str, manifest: Option<&Path>) -> Result<PathBuf, String> {
	match std::env::var_os("CARGO_TARGET_DIR") {
		// Absolute, as the caller meant it: cargo runs in the package's directory.
		Some(dir) => absolute(Path::new(&dir)),
		// Apart from the workspace's own builds, which a different rustc would invalidate.
		None => Ok(workspace_root(manifest)?.join("target").join(tool)),
	}
}

fn absolute(path: &Path) -> Result<PathBuf, String> {
	std::path::absolute(path).map_err(|err| format!("resolving {}: {err}", path.display()))
}

/// A `cargo` command without the caller's `RUSTC_WORKSPACE_WRAPPER` and
/// `CARGO_BUILD_WARNINGS`, the clippy and warning gates a check runs under, which would
/// otherwise fail an analyzed package's own build; the rest of the environment passes through.
pub fn command() -> Command {
	let mut cmd = Command::new(std::env::var_os("CARGO").unwrap_or_else(|| "cargo".into()));
	// Do not leak a caller's clippy/warning gate into an analyzed package's cargo calls.
	cmd.env_remove("RUSTC_WORKSPACE_WRAPPER")
		.env_remove("CARGO_BUILD_WARNINGS");
	cmd
}

/// The cargo args that pick how the workspace resolves, which `cargo clean` resolves it
/// by too: `--config`, and the lockfile and network flags; and the profile, in whose
/// directory alone it removes the package's artifacts.
fn resolution(args: &[String]) -> Vec<&str> {
	let mut picked = Vec::new();
	let mut args = args.iter().map(String::as_str);
	while let Some(arg) = args.next() {
		match arg {
			"--locked" | "--frozen" | "--offline" => picked.push(arg),
			"--config" => picked.extend([Some(arg), args.next()].into_iter().flatten()),
			_ if arg.starts_with("--config=") => picked.push(arg),
			_ => {}
		}
	}
	picked
}

/// The profile cargo args pick, if they pick one: by `--release`, `--profile`, or an `r` in a
/// group of short flags such as `-qr`.
pub fn profile(args: &[String]) -> Option<&str> {
	let mut picked = None;
	let mut args = args.iter().map(String::as_str).take_while(|a| *a != "--");
	while let Some(arg) = args.next() {
		if arg == "--release" {
			picked = Some("release");
		} else if arg == "--profile" {
			picked = args.next().or(picked);
		} else if let Some(name) = arg.strip_prefix("--profile=") {
			picked = Some(name);
		} else if let Some(group) = arg.strip_prefix('-').filter(|g| !g.starts_with('-')) {
			// A short flag that takes a value ends the group, the rest of it being the value,
			// or takes the next argument.
			for (i, flag) in group.char_indices() {
				match flag {
					'r' => picked = Some("release"),
					'p' | 'j' | 'F' | 'Z' => {
						if i + 1 == group.len() {
							args.next();
						}
						break;
					}
					_ => {}
				}
			}
		}
	}
	picked
}

/// The directory of the workspace `manifest`, or the current directory, belongs to.
pub fn workspace_root(manifest: Option<&Path>) -> Result<PathBuf, String> {
	let mut cmd = command();
	cmd.args(["locate-project", "--workspace", "--message-format", "plain"]);
	if let Some(manifest) = manifest {
		cmd.arg("--manifest-path").arg(manifest);
	}
	let output = cmd.output().map_err(|err| format!("running cargo: {err}"))?;
	if !output.status.success() {
		return Err(String::from_utf8_lossy(&output.stderr).into_owned());
	}
	let root = String::from_utf8(output.stdout).map_err(|_| "cargo printed a non-UTF-8 path".to_string())?;
	Ok(Path::new(root.trim())
		.parent()
		.expect("a manifest path has a parent")
		.to_path_buf())
}

#[cfg(test)]
mod tests {
	use super::profile;

	#[test]
	fn picks_the_profile() {
		let picked = |args: &[&str]| profile(&args.iter().map(|a| a.to_string()).collect::<Vec<_>>()).map(String::from);
		assert_eq!(picked(&[]), None);
		assert_eq!(picked(&["--release"]), Some("release".into()));
		assert_eq!(picked(&["-qr"]), Some("release".into()));
		assert_eq!(picked(&["-r", "--profile", "profiling"]), Some("profiling".into()));
		assert_eq!(picked(&["--profile=bench", "--features", "x"]), Some("bench".into()));
		// A short flag's value, in its group or the next argument, picks nothing.
		assert_eq!(picked(&["-pr"]), None);
		assert_eq!(picked(&["-qp", "r", "-j", "4"]), None);
		// Past `--`, the arguments are rustc's.
		assert_eq!(picked(&["--", "--release"]), None);
	}
}
