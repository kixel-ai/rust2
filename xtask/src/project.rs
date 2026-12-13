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

pub const PROJECTS: [Project; 3] = [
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
	// The driver front end and rust2-lite.
	Project {
		name: "driver",
		toolchain: Toolchain::Nightly,
		dir: "driver",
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
		run(repo.cargo(self.toolchain)?.args(["fmt", "--check"]).args(packages))
	}

	/// Run the tests, enforcing clippy from the same compile. A test this host can't run, as
	/// sh/dispatch.sh's `needs` declares, is left out and named last, as `just ci` refuses it.
	pub fn test(&self, repo: &Repo, args: &[OsString]) -> Result<()> {
		let refused = output(
			// PATH's bash, since Windows searches System32, where WSL's launcher lives, first.
			Command::new(find("bash", std::env::var_os("PATH").as_deref())?)
				.current_dir(repo.root())
				.args(["sh/dispatch.sh", "refused"])
				.arg(format!("test_{}", self.name)),
		)?;
		let refused = String::from_utf8(refused).map_err(|err| Error::msg(format!("sh/dispatch.sh refused: {err}")))?;
		let mut command = repo.cargo(self.toolchain)?;
		repo.clippy(self.toolchain, &mut command)?;
		command
			.args(["nextest", "run", "--locked"])
			.args(self.packages(repo)?)
			.args(self.test_args)
			.args(exclude(args, &refused)?);
		let result = run(&mut command);
		for line in refused.lines() {
			let (name, why) = line.split_once('\t').unwrap_or((line, ""));
			eprintln!("left out {name}: {why}");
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
		run(repo.cargo(self.toolchain)?.arg("fmt").args(&packages))
	}

	/// The project's packages as cargo's `-p` flags, for a command that would otherwise reach
	/// every member of its workspace.
	fn packages(&self, repo: &Repo) -> Result<Vec<OsString>> {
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

/// `args` without the tests `refused` names, one per line before a tab. nextest unions
/// filtersets, so the caller's join the exclusion in one, which name filters narrow.
fn exclude(args: &[OsString], refused: &str) -> Result<Vec<OsString>> {
	let names: Vec<&str> = refused
		.lines()
		.map(|line| line.split_once('\t').map_or(line, |(name, _)| name))
		.collect();
	if names.is_empty() {
		return Ok(args.to_vec());
	}
	let mut rest = Vec::new();
	let mut filters = Vec::new();
	let mut args = args.iter();
	let text = |arg: &OsString| {
		arg.to_str()
			.map(str::to_owned)
			.ok_or_else(|| Error::msg(format!("a filterset that is not UTF-8: {}", arg.display())))
	};
	while let Some(arg) = args.next() {
		let Some(flag) = arg.to_str() else {
			rest.push(arg.clone());
			continue;
		};
		if flag == "--" {
			rest.push(arg.clone());
			rest.extend(args.by_ref().cloned());
		} else if ["-E", "--filterset", "--filter-expr"].contains(&flag) {
			let value = args
				.next()
				.ok_or_else(|| Error::msg(format!("{flag} takes a filterset")))?;
			filters.push(text(value)?);
		} else if let Some(value) = flag
			.strip_prefix("--filterset=")
			.or_else(|| flag.strip_prefix("--filter-expr="))
			.or_else(|| flag.strip_prefix("-E"))
		{
			filters.push(value.to_owned());
		} else {
			rest.push(arg.clone());
		}
	}
	let tests: Vec<String> = names.iter().map(|name| format!("test(={name})")).collect();
	let mut filter = format!("not ({})", tests.join(" | "));
	if !filters.is_empty() {
		let any: Vec<String> = filters.iter().map(|f| format!("({f})")).collect();
		filter = format!("({}) and {filter}", any.join(" or "));
	}
	Ok([OsString::from("-E"), OsString::from(filter)]
		.into_iter()
		.chain(rest)
		.collect())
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
