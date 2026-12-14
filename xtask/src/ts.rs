//! The TypeScript driver, standalone fixtures, and moq consumers.

use std::ffi::{OsStr, OsString};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use crate::moq::Consumer;
use crate::toolchain::{Repo, Toolchain::Nightly};
use crate::{Error, Result, clear, ffi, lite, run};

#[derive(Debug, PartialEq, Eq)]
pub enum Task {
	Run(Vec<OsString>),
	Pin,
	Moq(Option<PathBuf>),
	Census(Option<PathBuf>),
	Bench {
		checkout: Option<PathBuf>,
		route: Option<OsString>,
	},
	Flate,
}

pub fn parse(recipe: &OsStr, args: Vec<OsString>) -> Result<Task> {
	let path = |arg: &OsString| (!arg.is_empty()).then(|| PathBuf::from(arg));
	match (recipe.to_str(), args.as_slice()) {
		(Some("run"), _) => Ok(Task::Run(args)),
		(Some("moq-pin"), []) => Ok(Task::Pin),
		(Some("flate"), []) => Ok(Task::Flate),
		(Some("moq"), [] | [_]) => Ok(Task::Moq(args.first().and_then(path))),
		(Some("census"), [] | [_]) => Ok(Task::Census(args.first().and_then(path))),
		(Some("bench"), _) => {
			let mut checkout = None;
			let mut route = None;
			let mut words = args.into_iter();
			while let Some(word) = words.next() {
				if word == "--route" && route.is_none() {
					route = Some(
						words
							.next()
							.ok_or_else(|| Error::msg("--route needs NAME=DIR".into()))?,
					);
				} else if let Some(value) = word.to_str().and_then(|s| s.strip_prefix("--route="))
					&& route.is_none()
				{
					route = Some(value.into());
				} else if !word.as_encoded_bytes().starts_with(b"-") && checkout.is_none() {
					checkout = Some(word);
				} else {
					return Err(Error::msg(format!("unexpected bench argument {word:?}")));
				}
			}
			Ok(Task::Bench {
				checkout: checkout.as_ref().and_then(path),
				route,
			})
		}
		_ => Err(Error::msg(format!("invalid ts recipe {recipe:?} {args:?}"))),
	}
}

impl Task {
	pub fn run(self, repo: &Repo) -> Result<()> {
		let dir = repo.root().join("nightly/ts");
		let src = |checkout: Option<PathBuf>| match checkout {
			Some(path) => Ok(dir.join(path)),
			None => Consumer::Ts.pin(repo),
		};
		match self {
			Self::Run(args) => run(launcher(repo, false)?.command()?.current_dir(dir).args(args)),
			Self::Pin => Consumer::Ts.pin(repo).map(drop),
			Self::Flate => flate(repo, &dir),
			Self::Moq(checkout) => translate(repo, &src(checkout)?),
			Self::Bench { checkout, route } => {
				let src = src(checkout)?;
				translate(repo, &src)?;
				let bash = crate::toolchain::find("bash", std::env::var_os("PATH").as_deref())?;
				let mut bench = repo.command(Nightly, bash)?;
				bench.current_dir(dir).arg("bench.sh").arg(src);
				if let Some(route) = route {
					bench.arg("--route").arg(route);
				}
				run(&mut bench)
			}
			Self::Census(checkout) => {
				let src = src(checkout)?;
				let driver = launcher(repo, false)?;
				for (config, krate, report) in [
					("net", "moq-net", "moq-net"),
					("model", "moq-net", "model"),
					("kio", "kio", "kio"),
				] {
					run(driver
						.command()?
						.current_dir(&dir)
						.arg("--config")
						.arg(format!("moq/{config}.toml"))
						.arg("--manifest-path")
						.arg(src.join(format!("rs/{krate}/Cargo.toml")))
						.arg("--census")
						.arg(format!("target/census/{report}.md")))?;
				}
				Ok(())
			}
		}
	}
}

fn launcher(repo: &Repo, clippy: bool) -> Result<lite::Driver<'_>> {
	let mut build = repo.cargo(Nightly)?;
	if clippy {
		repo.clippy(Nightly, &mut build)?;
	}
	let dir = repo.root().join("nightly/ts");
	build.current_dir(&dir).args([
		"build",
		"--locked",
		"--quiet",
		"--bins",
		"--message-format=json-render-diagnostics",
	]);
	lite::Driver::build(repo, &mut build, "rust2-ts")
}

fn translate(repo: &Repo, src: &Path) -> Result<()> {
	let dir = repo.root().join("nightly/ts");
	run(launcher(repo, true)?
		.command()?
		.current_dir(&dir)
		.args(["--config", "moq/ts.toml", "--manifest-path"])
		.arg(src.join("rs/moq-net/Cargo.toml"))
		.args(["--out", "target/moq-ts"]))?;
	fs::write(
		dir.join("target/moq-ts/tsconfig.json"),
		r#"{ "extends": "../../runtime/tsconfig.json", "files": [], "include": ["**/*.ts"] }"#,
	)?;
	run(repo
		.command(Nightly, "tsc")?
		.current_dir(dir)
		.args(["-p", "target/moq-ts"]))
}

pub fn lint(repo: &Repo) -> Result<()> {
	let dir = repo.root().join("nightly/ts");
	run(repo.command(Nightly, "tsc")?.current_dir(&dir).args(["-p", "runtime"]))?;
	run(repo
		.command(Nightly, "bun")?
		.current_dir(Consumer::Ts.pin(repo)?)
		.args([
			"install",
			"--frozen-lockfile",
			"--ignore-scripts",
			"--filter",
			"@moq/net",
			"--silent",
		]))?;
	run(repo.command(Nightly, "tsc")?.current_dir(dir).args(["-p", "bench"]))
}

/// Prebuild before nextest starts any fixture's clock. Only narrow known single-target runs.
pub fn prepare(repo: &Repo, packages: &[OsString], nextest: &mut Command, args: &[OsString]) -> Result<()> {
	if let [test, name] = args
		&& test == "--test"
		&& matches!(name.to_str(), Some("metadata" | "runtime" | "launch"))
	{
		return Ok(());
	}
	let mut build = repo.cargo(Nightly)?;
	repo.clippy(Nightly, &mut build)?;
	// Libtest and nextest are two halves of one run. Share the driver build and
	// remap flags only within this invocation, even when another follows immediately.
	let started = std::time::SystemTime::now()
		.duration_since(std::time::UNIX_EPOCH)
		.unwrap()
		.as_nanos();
	let id = format!("ts-{}-{started}", std::process::id());
	for cmd in [&mut build, &mut *nextest] {
		cmd.env("RUST2_STEP_RUN_ID", &id);
		if let [.., sep, exact, name] = args
			&& sep == "--"
			&& exact == "--exact"
			&& let Some(name) = name.to_str()
			&& name != "prebuild"
		{
			let fixture = match name {
				"codec_fuzz" => "codec".to_owned(),
				_ => name.replace("::", "/"),
			};
			cmd.env("RUST2_TS_PREBUILD", fixture);
		}
	}
	run(build.args(["test", "--locked"]).args(packages).args([
		"--test",
		"fixtures",
		"--",
		"--ignored",
		"--exact",
		"prebuild",
	]))?;
	nextest.env("RUST2_TS_PREBUILT", "1");
	Ok(())
}

fn flate(repo: &Repo, dir: &Path) -> Result<()> {
	let out = dir.join("target/flate");
	let module = out.join("module");
	clear(&out.join("export"))?;
	clear(&module)?;
	let exporter = ffi::exporter(repo)?;
	run(exporter
		.command()?
		.current_dir(dir)
		.env("RUST2_STD", repo.root().join("ffi/std"))
		.args([
			"--manifest-path",
			"flate/Cargo.toml",
			"--target",
			"wasm32-wasip1",
			"--out",
		])
		.arg(out.join("export")))?;
	run(repo
		.cargo(Nightly)?
		.current_dir(dir)
		.args([
			"build",
			"--locked",
			"--quiet",
			"--release",
			"--features",
			"web",
			"--target",
			"wasm32-wasip1",
			"--manifest-path",
		])
		.arg(out.join("export/Cargo.toml"))
		.arg("--target-dir")
		.arg(out.join("target")))?;
	fs::create_dir_all(&module)?;
	for file in crate::files(&out.join("export/web"), "ts")? {
		if !file.to_string_lossy().ends_with(".d.ts") {
			fs::copy(&file, module.join(file.file_name().unwrap()))?;
		}
	}
	fs::copy(
		out.join("target/wasm32-wasip1/release/rust2_ts_flate.wasm"),
		module.join("rust2_ts_flate.wasm"),
	)?;
	run(exporter.command()?.current_dir(dir).arg("--std").arg(out.join("std")))?;
	println!("RUST2_TS_FLATE={}", module.display());
	Ok(())
}
