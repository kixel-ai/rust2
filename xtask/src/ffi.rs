//! The nightly exporter and the gate's native and web checks.

use std::ffi::{OsStr, OsString};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use crate::driver::Driver;
use crate::moq::{self, Consumer, Facade};
use crate::project::output;
use crate::toolchain::{
	Repo,
	Toolchain::{Nightly, Stable},
};
use crate::{Error, Result, clear, run};

mod c;
#[cfg(test)]
mod test;

#[derive(Debug, PartialEq, Eq)]
pub enum Task {
	Run(Vec<OsString>),
	Pin,
	Standin(Facade, Option<PathBuf>),
	Write(Option<PathBuf>),
	C(Option<PathBuf>),
	CheckBoth,
	Surface { check: bool },
}

pub fn parse(recipe: &OsStr, args: Vec<OsString>) -> Result<Task> {
	let checkout = args.first().filter(|arg| !arg.is_empty()).map(PathBuf::from);
	match (recipe.to_str(), args.as_slice()) {
		(Some("run"), _) => Ok(Task::Run(args)),
		(Some("moq-pin"), []) => Ok(Task::Pin),
		(Some("standin"), [_, web]) if web == "web" => Ok(Task::Standin(Facade::Web, checkout)),
		(Some("standin"), [_, web]) if web.is_empty() => Ok(Task::Standin(Facade::Native, checkout)),
		(Some("standin"), [] | [_]) => Ok(Task::Standin(Facade::Native, checkout)),
		(Some("moq-write"), [] | [_]) => Ok(Task::Write(checkout)),
		(Some("moq-c"), [flag]) if flag == "--check-surface" => Ok(Task::CheckBoth),
		(Some("moq-c"), [] | [_]) => Ok(Task::C(checkout)),
		(Some("surface"), []) => Ok(Task::Surface { check: false }),
		(Some("surface"), [flag]) if flag == "--check" => Ok(Task::Surface { check: true }),
		_ => Err(Error::msg(format!("invalid ffi recipe {recipe:?} {args:?}"))),
	}
}

impl Task {
	pub fn run(self, repo: &Repo) -> Result<()> {
		match self {
			Self::Pin => Consumer::Ffi.pin(repo).map(drop),
			Self::Standin(facade, path) => facade.write(repo, path.as_deref()).map(drop),
			// A direct export takes the published runtime unless the caller sets RUST2_STD.
			Self::Run(args) => run(exporter(repo)?
				.command()?
				.current_dir(repo.root().join("ffi"))
				.args(args)),
			Self::Write(path) => write(repo, &exporter(repo)?, path.as_deref()),
			Self::C(path) => {
				write(repo, &exporter(repo)?, path.as_deref())?;
				c::test(repo)
			}
			Self::CheckBoth | Self::Surface { .. } => {
				let driver = exporter(repo)?;
				write(repo, &driver, None)?;
				if self == Self::CheckBoth {
					c::test(repo)?;
				}
				surface(repo, &driver, self != Self::Surface { check: false })
			}
		}
	}
}

pub fn exporter(repo: &Repo) -> Result<Driver<'_>> {
	let mut build = repo.cargo(Nightly)?;
	repo.clippy(Nightly, &mut build)?;
	build.current_dir(repo.root().join("ffi")).args([
		"build",
		"--locked",
		"--quiet",
		"--bin",
		"rust2-ffi",
		"--message-format=json-render-diagnostics",
	]);
	Driver::build(repo, &mut build, "rust2-ffi")
}

fn export(repo: &Repo, driver: &Driver<'_>) -> Result<Command> {
	let mut cmd = driver.command()?;
	cmd.current_dir(repo.root().join("ffi")).env(
		"RUST2_STD",
		std::env::var_os("RUST2_STD").unwrap_or_else(|| repo.root().join("ffi/std").into()),
	);
	Ok(cmd)
}

/// A staged API and the exported host must describe one source tree.
fn write(repo: &Repo, driver: &Driver<'_>, checkout: Option<&Path>) -> Result<()> {
	let src = Facade::Native.write(repo, checkout)?;
	let dir = Facade::Native.dir(repo);
	let stamp = dir.join("source");
	let before = if stamp.try_exists()? {
		Some(fs::read(stamp)?)
	} else {
		None
	};
	let mut cmd = export(repo, driver)?;
	cmd.args([
		"--manifest-path",
		".work/moq-ffi/Cargo.toml",
		"--out",
		"target/export/moq",
	]);
	let staged = repo.root().join("ffi/target/moq-api");
	if staged.try_exists()? {
		let mut apis = crate::files(&staged, "json")?;
		apis.sort();
		for api in apis {
			if before.is_none() || fs::read(api.with_extension("source")).ok().as_ref() != before.as_ref() {
				return Err(Error::msg(format!(
					"{} was staged from other sources: stage it again with just ffi moq-api or delete it",
					api.display()
				)));
			}
			cmd.arg("--with").arg(api);
		}
	}
	run(&mut cmd)?;
	if before.is_some() && before != moq::source(repo, &src, &dir)? {
		clear(&repo.root().join("ffi/target/export/moq"))?;
		return Err(Error::msg(
			"moq's sources changed during the export: export again".into(),
		));
	}
	Ok(())
}

const LINUX: &str = "x86_64-unknown-linux-gnu";
const PYTHON: &str = if cfg!(windows) { "python" } else { "python3" };

fn surface(repo: &Repo, driver: &Driver<'_>, check: bool) -> Result<()> {
	let dir = repo.root().join("ffi");
	Facade::Web.write(repo, None)?;
	let native = if cfg!(all(target_os = "linux", target_arch = "x86_64")) {
		let api: serde_json::Value = serde_json::from_slice(&fs::read(dir.join("target/export/moq/api.json"))?)
			.map_err(|err| Error::msg(format!("reading moq's API: {err}")))?;
		if api["api"]["targets"] != serde_json::json!([LINUX]) {
			return Err(Error::msg(
				"target/export/moq merged APIs from target/moq-api: delete them for the host's export".into(),
			));
		}
		"target/export/moq"
	} else {
		run(export(repo, driver)?.args([
			"--manifest-path",
			".work/moq-ffi/Cargo.toml",
			"--target",
			LINUX,
			"--out",
			"target/surface/moq",
		]))?;
		"target/surface/moq"
	};
	if !check {
		let mut update = repo.cargo(Nightly)?;
		repo.clippy(Nightly, &mut update)?;
		run(update.current_dir(&dir).env("UPDATE_EXPECT", "1").args([
			"nextest",
			"run",
			"--locked",
			"-p",
			"rust2-ffi-tests",
			"api_surface",
		]))?;
	}
	run(export(repo, driver)?.args([
		"--manifest-path",
		".work/moq-ffi-web/Cargo.toml",
		"--target",
		"wasm32-wasip1",
		"--out",
		"target/surface/moq-web",
	]))?;
	let std = "target/surface/std";
	clear(&dir.join(std))?;
	run(export(repo, driver)?.args(["--std", std]))?;
	for args in [
		&[std, "surface/std"][..],
		&["--std", std, native, "surface/moq"],
		&["--std", std, "target/surface/moq-web", "surface/moq-web", "web.d.ts"],
	] {
		run(repo
			.command(Nightly, PYTHON)?
			.current_dir(&dir)
			.args(["-I", "surface/surface.py"])
			.args(check.then_some("--check"))
			.args(args))?;
	}
	Ok(())
}

pub fn package(repo: &Repo, out: &Path) -> Result<()> {
	Facade::Web.write(repo, None)?;
	let shim = tempfile::tempdir()?;
	let script = repo.root().join("sh/rustup-cargo.sh");
	#[cfg(unix)]
	std::os::unix::fs::symlink(script, shim.path().join("cargo"))?;
	#[cfg(windows)]
	std::os::windows::fs::symlink_file(script, shim.path().join("cargo"))?;
	let path = std::env::var_os("PATH").unwrap_or_default();
	let path = std::env::join_paths(std::iter::once(shim.path().to_owned()).chain(std::env::split_paths(&path)))
		.map_err(|err| Error::msg(format!("PATH: {err}")))?;
	// The packager replaces its own tarballs, npm and std trees. Only the export
	// needs resetting, even when the caller supplies an existing output directory.
	clear(&out.join("export"))?;
	run(repo
		.command(Stable, PYTHON)?
		.env("PATH", path)
		.env("RUST2_STD", repo.root().join("ffi/std"))
		.args([
			"-I",
			"ffi/release/package.py",
			"web",
			"--manifest-path",
			"ffi/.work/moq-ffi-web/Cargo.toml",
			"--scope",
			"kixel-ai",
			"--out",
		])
		.arg(out)
		.args(["--size-limit-percent", "90"]))
}

pub fn test(repo: &Repo, mut command: Command, args: &[OsString]) -> Result<()> {
	// Honor the caller's Git Bash before Windows searches System32 for WSL's bash.
	let bash = crate::toolchain::find("bash", std::env::var_os("PATH").as_deref())?;
	let mut dispatch = repo.command(Nightly, bash)?;
	dispatch.current_dir(repo.root());
	let bytes = output(dispatch.args(["sh/dispatch.sh", "refused", "test_ffi"]))?;
	let text = String::from_utf8(bytes).map_err(|err| Error::msg(format!("dispatch refusals: {err}")))?;
	let refused = text
		.lines()
		.map(|line| {
			line.split_once('\t')
				.ok_or_else(|| Error::msg(format!("invalid refusal {line:?}")))
		})
		.collect::<Result<Vec<_>>>()?;
	command.current_dir(repo.root().join("ffi"));
	let result = run(command.args(filters(args, &refused)?));
	for (name, reason) in refused {
		eprintln!("left out {name}: {reason}");
	}
	result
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
