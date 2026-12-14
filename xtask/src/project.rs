//! A project's check, lint, test, and fix: one flow, parameterized by its workspace and directory.

use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::process::Command;

use serde::Deserialize;

use crate::toolchain::{Repo, Toolchain, find};
use crate::{Error, Result, run};

#[cfg(test)]
mod test;

/// A project of crates under one directory of a workspace.
#[derive(Debug, PartialEq, Eq)]
pub struct Project {
	pub name: &'static str,
	toolchain: Toolchain,
	/// Its directory, relative to its workspace's root.
	dir: &'static str,
	/// What its tests run with beyond the caller's arguments.
	test_args: &'static [&'static str],
}

pub const PROJECTS: [Project; 5] = [
	// `test-stub` lets the planner and workflow tests skip rustdoc and `cargo-semver-checks`; the
	// API tests keep both.
	Project {
		name: "release",
		toolchain: Toolchain::Stable,
		dir: "release",
		test_args: &["--features", "test-stub"],
	},
	Project {
		name: "vango",
		toolchain: Toolchain::Stable,
		dir: "vango",
		test_args: &[],
	},
	// The driver front end, rust2-lite and rust2-vm.
	Project {
		name: "driver",
		toolchain: Toolchain::Nightly,
		dir: "driver",
		test_args: &[],
	},
	Project {
		name: "ts",
		toolchain: Toolchain::Nightly,
		dir: "ts",
		test_args: &[],
	},
	Project {
		name: "ffi",
		toolchain: Toolchain::Nightly,
		dir: "../ffi",
		test_args: &[],
	},
];

impl Project {
	/// Lint and format-check the project.
	pub fn check(&self, repo: &Repo) -> Result<()> {
		let packages = self.packages(repo)?;
		run(repo
			.cargo(self.toolchain)?
			.args(["clippy", "--locked"])
			.args(&packages)
			.args(["--all-targets", "--", "-D", "warnings"]))?;
		self.lint_with(repo, &packages)
	}

	/// Everything `check` verifies besides the clippy compile, which `test` enforces in one pass.
	pub fn lint(&self, repo: &Repo) -> Result<()> {
		self.lint_with(repo, &self.packages(repo)?)
	}

	fn lint_with(&self, repo: &Repo, packages: &[OsString]) -> Result<()> {
		run(repo.cargo(self.toolchain)?.args(["fmt", "--check"]).args(packages))?;
		self.fixtures(repo, false)
	}

	/// Run the tests, enforcing clippy from the same compile. A test this host can't run, as
	/// sh/dispatch.sh's `needs` declares, is left out and named last, as `just ci` refuses it.
	pub fn test(&self, repo: &Repo, args: &[OsString]) -> Result<()> {
		let packages = self.packages(repo)?;
		let mut command = repo.cargo(self.toolchain)?;
		repo.clippy(self.toolchain, &mut command)?;
		command
			.args(["nextest", "run", "--locked"])
			.args(&packages)
			.args(self.test_args);
		let artifacts;
		match self.name {
			// Keep Cargo's package locks and cold sysroot builds outside the codec test's clock.
			"driver" if args.is_empty() || matches!(args, [flag, name, ..] if flag == "--test" && name == "codec") => {
				artifacts = tempfile::tempdir()?;
				let mut build = repo.cargo(self.toolchain)?;
				repo.clippy(self.toolchain, &mut build)?;
				run(build.env("RUST2_VM_PREBUILT", artifacts.path()).args([
					"test",
					"--locked",
					"-p",
					"rust2-vm",
					"--test",
					"codec",
					"--",
					"--ignored",
					"--exact",
					"prebuild",
				]))?;
				command.env("RUST2_VM_PREBUILT", artifacts.path());
			}
			"ffi" => {
				command.current_dir(repo.root().join("ffi"));
			}
			"ts" => crate::ts::prepare(repo, &packages, &mut command, args)?,
			_ => {}
		}
		// Honor the caller's Git Bash before Windows searches System32 for WSL's bash.
		let bash = find("bash", std::env::var_os("PATH").as_deref())?;
		let mut dispatch = repo.command(self.toolchain, bash)?;
		dispatch.current_dir(repo.root());
		let bytes = output(
			dispatch
				.args(["sh/dispatch.sh", "refused"])
				.arg(format!("test_{}", self.name)),
		)?;
		let text = String::from_utf8(bytes).map_err(|err| Error::msg(format!("dispatch refusals: {err}")))?;
		let refused = text
			.lines()
			.map(|line| {
				line.split_once('\t')
					.ok_or_else(|| Error::msg(format!("invalid refusal {line:?}")))
			})
			.collect::<Result<Vec<_>>>()?;
		let result = run(command.args(filters(args, &refused)?));
		for (name, reason) in refused {
			eprintln!("left out {name}: {reason}");
		}
		result
	}

	/// Apply clippy's and rustfmt's fixes, which change no program behavior.
	pub fn fix(&self, repo: &Repo) -> Result<()> {
		let packages = self.packages(repo)?;
		run(repo
			.cargo(self.toolchain)?
			.args(["clippy", "--locked", "--fix", "--allow-staged", "--allow-dirty"])
			.args(&packages)
			.arg("--all-targets"))?;
		run(repo.cargo(self.toolchain)?.arg("fmt").args(&packages))?;
		self.fixtures(repo, true)
	}

	/// Standalone fixture workspaces are outside both workspace-wide lint passes.
	fn fixtures(&self, repo: &Repo, fix: bool) -> Result<()> {
		let (dir, extra): (_, &[&str]) = match self.name {
			"ffi" => (repo.root().join("ffi"), &[]),
			"ts" => (
				repo.root().join("nightly/ts"),
				&[
					"fixtures/model",
					"fixtures/bindgen",
					"flate",
					"fixtures/encoder",
					"fixtures/zlib",
					"../../web/zlib/wasm",
				],
			),
			_ => return Ok(()),
		};
		for fixture in std::iter::once("fixtures").chain(extra.iter().copied()) {
			let manifest = Path::new(fixture).join("Cargo.toml");
			let workspace = fixture == "fixtures";
			if !workspace {
				let mut clippy = repo.cargo(self.toolchain)?;
				clippy
					.current_dir(&dir)
					.args(["clippy", "--locked", "--manifest-path"])
					.arg(&manifest);
				if fixture == "../../web/zlib/wasm" {
					clippy.args(["--lib", "--release", "--target", "wasm32-unknown-unknown"]);
				} else {
					clippy.arg("--all-targets");
				}
				if fixture == "fixtures/encoder" {
					clippy.env("RUSTFLAGS", "--cfg=web_sys_unstable_apis");
				}
				if fix {
					clippy.args(["--fix", "--allow-staged", "--allow-dirty"]);
				} else {
					clippy.args(["--", "-D", "warnings"]);
				}
				run(&mut clippy)?;
			}
			run(repo
				.cargo(self.toolchain)?
				.current_dir(&dir)
				.arg("fmt")
				.args((!fix).then_some("--check"))
				.args(workspace.then_some("--all"))
				.arg("--manifest-path")
				.arg(manifest))?;
			run(repo
				.cargo(self.toolchain)?
				.current_dir(&dir)
				.arg("shear")
				.args(fix.then_some("--fix"))
				.arg(fixture))?;
			run(repo
				.cargo(self.toolchain)?
				.current_dir(&dir)
				.arg("sort")
				.args(workspace.then_some("--workspace"))
				.args((!fix).then_some("--check"))
				.args(["--no-format", fixture]))?;
		}
		if self.name == "ts" && !fix {
			crate::ts::lint(repo)?;
		}
		Ok(())
	}

	/// The project's packages as cargo's `-p` flags, for a command that would otherwise reach
	/// every member of its workspace.
	fn packages(&self, repo: &Repo) -> Result<Vec<OsString>> {
		if self.name == "ffi" {
			// The exporter lives outside nightly/ and shares its checks with extract.
			return Ok(["-p", "rust2-ffi", "-p", "rust2-extract", "-p", "rust2-ffi-tests"]
				.map(OsString::from)
				.into());
		}
		let output =
			output(
				repo.cargo(self.toolchain)?
					.args(["metadata", "--no-deps", "--locked", "--format-version", "1"]),
			)?;
		let metadata = serde_json::from_slice(&output).map_err(|err| Error::msg(format!("cargo metadata: {err}")))?;
		let names = packages_under(&metadata, Path::new(self.dir));
		if names.is_empty() {
			return Err(Error::msg(format!(
				"no package of {}'s workspace is under {}",
				self.name, self.dir
			)));
		}
		Ok(names
			.into_iter()
			.flat_map(|name| [OsString::from("-p"), OsString::from(name)])
			.collect())
	}
}

/// Nextest unions filtersets. Intersect that union with the host exclusions.
fn filters(args: &[OsString], refused: &[(&str, &str)]) -> Result<Vec<OsString>> {
	if refused.is_empty() {
		return Ok(args.to_vec());
	}
	let mut rest = Vec::new();
	let mut filters = Vec::new();
	let mut words = args.iter();
	while let Some(word) = words.next() {
		if word == "--" {
			rest.push(word.clone());
			rest.extend(words.cloned());
			break;
		}
		let value = match word.to_str() {
			Some("-E" | "--filterset" | "--filter-expr") => Some(
				words
					.next()
					.and_then(|arg| arg.to_str())
					.ok_or_else(|| Error::msg(format!("{word:?} needs a filterset")))?,
			),
			Some(arg) => arg
				.strip_prefix("--filterset=")
				.or_else(|| arg.strip_prefix("--filter-expr="))
				.or_else(|| arg.strip_prefix("-E=").or_else(|| arg.strip_prefix("-E"))),
			None => None,
		};
		if let Some(value) = value {
			filters.push(format!("({value})"));
		} else {
			rest.push(word.clone());
		}
	}
	let tests = refused
		.iter()
		.map(|(name, _)| format!("test(={name})"))
		.collect::<Vec<_>>()
		.join(" | ");
	let mut expr = format!("not ({tests})");
	if !filters.is_empty() {
		expr = format!("({}) and {expr}", filters.join(" or "));
	}
	Ok([OsString::from("-E"), expr.into()].into_iter().chain(rest).collect())
}

/// What `cargo metadata` says of a workspace.
#[derive(Deserialize)]
pub struct Metadata {
	workspace_root: PathBuf,
	packages: Vec<Package>,
}

#[derive(Deserialize)]
struct Package {
	name: String,
	manifest_path: PathBuf,
}

/// The names of `metadata`'s packages whose manifests are under `dir` of its workspace root.
pub fn packages_under(metadata: &Metadata, dir: &Path) -> Vec<String> {
	let dir = metadata.workspace_root.join(dir);
	metadata
		.packages
		.iter()
		.filter(|package| package.manifest_path.starts_with(&dir))
		.map(|package| package.name.clone())
		.collect()
}

/// `command`'s stdout, failing on its failure.
pub fn output(command: &mut Command) -> Result<Vec<u8>> {
	command.stdout(std::process::Stdio::piped());
	let child = crate::spawn(command)?;
	let output = child
		.wait_with_output()
		.map_err(|err| Error::msg(format!("{}: {err}", crate::show(command))))?;
	crate::status(command, output.status)?;
	Ok(output.stdout)
}
