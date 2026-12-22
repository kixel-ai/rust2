//! The stable exporter and the gate's native and web checks.

use std::ffi::{OsStr, OsString};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use crate::driver::Driver;
use crate::moq::{self, Consumer, Facade};
use crate::toolchain::{
	Repo,
	Toolchain::{Nightly, Stable},
};
use crate::{Error, Result, clear, run};

mod c;
mod native;
use native::{Caller, Feature, Program};
#[cfg(test)]
mod test;

#[derive(Debug, PartialEq, Eq)]
pub enum Task {
	Run(Vec<OsString>),
	Pin,
	Fixtures(&'static [&'static str]),
	Transcripts(PathBuf),
	Macros,
	Census(Option<PathBuf>),
	Drift(Option<PathBuf>),
	Api(String, Option<PathBuf>),
	Native(Caller, Option<PathBuf>),
	Link(Program, PathBuf),
	Export(Option<PathBuf>, Vec<Feature>),
	BenchGo,
	BenchSwift,
	BenchNode,
	BenchStd(&'static str),
	Benchmark(OsString, Vec<OsString>),
	Guard(&'static [&'static str]),
	Standin(Facade, Option<PathBuf>),
	Write(Option<PathBuf>),
	C(Option<PathBuf>),
	CheckBoth,
	Surface { check: bool },
}

const SHIM: &str = "RUST2_CARGO_SHIM";
const SYSROOT: &str = "RUST2_SYSROOT";
const GUARDS: &[&str] = &[SHIM, SYSROOT];

pub fn parse(recipe: &OsStr, args: Vec<OsString>) -> Result<Task> {
	let checkout = args.first().filter(|arg| !arg.is_empty()).map(PathBuf::from);
	let benchmark = || Task::Benchmark(recipe.to_owned(), args.clone());
	let build = || checkout.clone().unwrap_or_else(|| native::BUILD.into());
	let path = |arg: &OsString| (!arg.is_empty()).then(|| PathBuf::from(arg));
	match (recipe.to_str(), args.as_slice()) {
		(Some("shapes"), []) => Ok(Task::Fixtures(&["shapes::nightly"])),
		(Some("oracle"), []) => Ok(Task::Fixtures(&["oracle::nightly"])),
		(Some("protocol"), []) => Ok(Task::Fixtures(&["protocol_nightly"])),
		(Some("corpus"), []) => Ok(Task::Fixtures(&["--release", "--", "--exact", "corpus::nightly"])),
		(Some("corpus-update"), []) => Ok(Task::Fixtures(&["--", "--exact", "corpus::update"])),
		(Some("browsers"), []) => Ok(Task::Fixtures(&[
			"--",
			"--exact",
			"api_browsers",
			"audioworklet_browsers",
			"clock_browsers",
			"codecs_browsers",
			"family_browsers",
			"family_bundles",
			"host_browsers",
			"message_browsers",
			"transport_browsers",
		])),
		(Some("android"), []) => Ok(Task::Fixtures(&["--", "--exact", "api_android"])),
		(Some("sanitize"), []) => Ok(Task::Fixtures(&[
			"--",
			"--exact",
			"api_asan",
			"api_tsan",
			"api_valgrind",
			"api_swift_tsan",
			"api_go_checked",
			"api_python_debug",
			"api_miri",
		])),
		(Some("transcripts"), [dir]) if !dir.is_empty() => Ok(Task::Transcripts(dir.into())),
		(Some("macros"), []) => Ok(Task::Macros),
		(Some("census"), [] | [_]) => Ok(Task::Census(checkout)),
		(Some("drift"), [] | [_]) => Ok(Task::Drift(checkout)),
		(Some("moq-api"), [target] | [target, _]) => {
			let target = target
				.to_str()
				.filter(|s| !s.is_empty() && s.bytes().all(|b| b.is_ascii_alphanumeric() || b"-_.".contains(&b)))
				.ok_or_else(|| Error::msg(format!("invalid target triple {target:?}")))?;
			Ok(Task::Api(target.into(), args.get(1).and_then(path)))
		}
		(Some("moq"), [] | [_]) => Ok(Task::Native(Caller::All, checkout)),
		(Some("moq-node"), [] | [_]) => Ok(Task::Native(Caller::Node, checkout)),
		(Some("moq-cpp"), [] | [_]) => Ok(Task::Native(Caller::Static(Program::Cpp), checkout)),
		(Some("moq-swift"), [] | [_]) => Ok(Task::Native(Caller::Static(Program::Swift), checkout)),
		(Some("moq-cpp-run"), [] | [_]) => Ok(Task::Link(Program::Cpp, build())),
		(Some("moq-swift-run"), [] | [_]) => Ok(Task::Link(Program::Swift, build())),
		(Some("moq-export"), [_, features @ ..]) if !features.is_empty() => Ok(Task::Export(
			checkout,
			features.iter().map(Feature::parse).collect::<Result<_>>()?,
		)),
		(Some("bench-go"), []) => Ok(Task::BenchGo),
		(Some("bench-swift"), []) => Ok(Task::BenchSwift),
		(Some("bench-node"), []) => Ok(Task::BenchNode),
		(Some("bench-std"), [dir]) if dir == "web" => Ok(Task::BenchStd("target/bench-ts")),
		(Some("bench-std"), [dir]) if dir == "caller" => Ok(Task::BenchStd("target/caller-size")),
		(Some("mbx-shim"), []) => Ok(Task::Guard(&[SHIM])),
		(Some("mir-sysroot"), []) => Ok(Task::Guard(&[SYSROOT])),
		(Some("mbx-shim"), [next]) if next == "mir-sysroot" => Ok(Task::Guard(GUARDS)),
		(Some("bench" | "bench-build" | "bench-run" | "self-profile"), [] | [_])
		| (Some("bench-android" | "caller-size"), [] | [_] | [_, _])
		| (Some("bench-rust"), [])
		| (Some("bench-program"), [_])
		| (Some("hooks"), [_, ..])
		| (Some("count"), _) => Ok(benchmark()),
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
	pub fn run(self, repo: &Repo, invocation: &Path) -> Result<()> {
		match self {
			Self::Fixtures(filters) => {
				let mut test = fixtures(repo)?;
				let _slot = rust2_step::fixture_run(repo.root(), &mut test)?;
				test.args(["--profile", "nightly"]);
				run(test.args(filters))
			}
			Self::Transcripts(path) => {
				let out = invocation.join(path);
				fs::create_dir_all(&out)?;
				let mut test = fixtures(repo)?;
				let _slot = rust2_step::fixture_run(repo.root(), &mut test)?;
				run(test
					.env("RUST2_TRANSCRIPTS", out)
					.args(["--", "--exact", "transcripts"]))
			}
			Self::Macros => run(command(repo, "bash")?.arg("c/src/macros.sh")),
			Self::Guard(vars) => guard(vars),
			Self::Benchmark(name, args) => {
				if name == "bench" || name == "bench-run" {
					guard(GUARDS)?;
				}
				if name == "self-profile" {
					guard(&[SYSROOT])?;
				}
				crate::bench::ffi::execute(repo, &name, args)
			}
			Self::Census(path) => {
				Facade::Native.write(repo, path.as_deref())?;
				run(export(repo, &exporter(repo)?)?.args([
					"--manifest-path",
					".work/moq-ffi/Cargo.toml",
					"--census",
					"target/census",
				]))
			}
			Self::Drift(path) => {
				Facade::Native.write(repo, path.as_deref())?;
				let walked = repo.root().join("ffi/target/moq-walked");
				clear(&walked)?;
				run(export(repo, &exporter(repo)?)?
					.env("RUST2_FFI_WALKED", &walked)
					.args(["--manifest-path", ".work/moq-ffi/Cargo.toml", "--api"])
					.arg(walked.with_extension("json")))?;
				let mut test = fixtures(repo)?;
				let _slot = rust2_step::fixture_run(repo.root(), &mut test)?;
				run(test
					.env("RUST2_FFI_WALKED", &walked)
					.args(["--", "--exact", "drift::moq"]))
			}
			Self::Api(target, path) => stage(repo, &target, path.as_deref()),
			Self::Native(caller, path) => {
				let driver = exporter(repo)?;
				write(repo, &driver, path.as_deref())?;
				caller.run(repo, &driver)
			}
			Self::Link(program, build) => program.run(repo, &build),
			Self::Export(path, features) => {
				write(repo, &exporter(repo)?, path.as_deref())?;
				native::build(repo, &features)
			}
			Self::BenchGo => native::go_module(repo, "target/bench-go", "moq/bench/export.go"),
			Self::BenchSwift => native::swift(repo, None),
			Self::BenchNode => native::node_program(
				repo,
				&exporter(repo)?,
				"target/bench-node",
				"target/bench-node-src/export.ts",
			),
			Self::BenchStd(dir) => native::std_install(repo, &exporter(repo)?, dir),
			Self::Pin => Consumer::Ffi.pin(repo).map(drop),
			Self::Standin(facade, path) => facade.write(repo, path.as_deref()).map(drop),
			// A direct export takes the published runtime unless the caller sets RUST2_STD.
			Self::Run(args) => run(exporter(repo)?
				.command()?
				.current_dir(repo.root().join("ffi"))
				.args(args)),
			Self::Write(path) => write(repo, &exporter(repo)?, path.as_deref()),
			Self::C(path) => {
				check_export(repo, &exporter(repo)?, path.as_deref())?;
				c::test(repo)
			}
			Self::CheckBoth | Self::Surface { .. } => {
				let driver = exporter(repo)?;
				check_export(repo, &driver, None)?;
				// Finish pinning both facades before any parallel reader uses the checkout.
				Facade::CheckWeb.write(repo, None)?;
				let surfaces = || surface(repo, &driver, self != Self::Surface { check: false });
				if self == Self::CheckBoth {
					both(|| c::test(repo), surfaces)
				} else {
					surfaces()
				}
			}
		}
	}
}

fn guard(vars: &[&str]) -> Result<()> {
	for name in vars {
		if std::env::var_os(name).is_none_or(|v| v.is_empty()) {
			return Err(Error::msg(if *name == SHIM {
				"no mbx Cargo shim: run mbx setup once, then reenter the dev shell".into()
			} else {
				format!("{name} is unset or empty: run this in the dev shell")
			}));
		}
	}
	Ok(())
}

pub(crate) fn command(repo: &Repo, program: impl AsRef<OsStr>) -> Result<Command> {
	let mut cmd = repo.command(Nightly, program)?;
	cmd.current_dir(repo.root().join("ffi")).env("RUST2_STD", runtime(repo));
	Ok(cmd)
}

fn runtime(repo: &Repo) -> OsString {
	std::env::var_os("RUST2_STD").unwrap_or_else(|| repo.root().join("ffi/std").into())
}

fn fixtures(repo: &Repo) -> Result<Command> {
	repo.ensure_nightly()?;
	let mut cmd = repo.cargo(Stable)?;
	repo.clippy(Stable, &mut cmd)?;
	cmd.args([
		"nextest",
		"run",
		"--locked",
		"-p",
		"rust2-ffi-tests",
		"--run-ignored",
		"only",
		"--test",
		"fixtures",
	]);
	Ok(cmd)
}

pub fn exporter(repo: &Repo) -> Result<Driver<'_>> {
	build_exporter(repo, false)
}

pub(crate) fn build_exporter(repo: &Repo, release: bool) -> Result<Driver<'_>> {
	let build = |toolchain, name: &str| {
		let mut cmd = repo.cargo(toolchain)?;
		cmd.args(["build", "--locked", "--quiet"]);
		if release {
			// Keep the benchmark build identical to the package and generation recipes.
			cmd.arg("--release");
		} else {
			// Match Tests::ffi. With --bin alone Cargo unifies workspace features,
			// so the fixtures rebuild the extractor behind their lock.
			cmd.args(["--package", name]);
			repo.clippy(toolchain, &mut cmd)?;
		}
		cmd.args(["--bin", name, "--message-format=json-render-diagnostics"]);
		Driver::build(repo, &mut cmd, name)
	};
	Ok(build(Stable, "rust2-ffi")?.with_extractor(build(Nightly, "rust2-extract")?))
}

fn export(repo: &Repo, driver: &Driver<'_>) -> Result<Command> {
	let mut cmd = driver.command()?;
	cmd.current_dir(repo.root().join("ffi")).env("RUST2_STD", runtime(repo));
	Ok(cmd)
}

/// A staged API and the exported host must describe one source tree.
fn write(repo: &Repo, driver: &Driver<'_>, checkout: Option<&Path>) -> Result<()> {
	write_from(repo, driver, checkout, Facade::Native)
}

pub(crate) fn benchmark_export(repo: &Repo, checkout: &str, features: &[&str]) -> Result<()> {
	let checkout = (!checkout.is_empty()).then(|| Path::new(checkout));
	let features = features
		.iter()
		.map(|f| Feature::parse(&OsString::from(f)))
		.collect::<Result<Vec<_>>>()?;
	write_from(repo, &exporter(repo)?, checkout, Facade::Benchmark)?;
	native::build(repo, &features)
}

fn write_from(repo: &Repo, driver: &Driver<'_>, checkout: Option<&Path>, facade: Facade) -> Result<()> {
	let src = facade.write(repo, checkout)?;
	let dir = facade.dir(repo);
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
	for api in staged_apis(&repo.root().join("ffi/target/moq-api"), facade, before.as_deref())? {
		cmd.arg("--with").arg(api);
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

fn staged_apis(dir: &Path, facade: Facade, source: Option<&[u8]>) -> Result<Vec<PathBuf>> {
	// moq-api stages only Native. The benchmark's extra export gives it
	// a different source stamp even for the same MoQ checkout.
	if facade != Facade::Native || !dir.try_exists()? {
		return Ok(Vec::new());
	}
	let mut apis = crate::files(dir, "json")?;
	apis.sort();
	for api in &apis {
		if source.is_none() || fs::read(api.with_extension("source")).ok().as_deref() != source {
			return Err(Error::msg(format!(
				"{} was staged from other sources: stage it again with just ffi moq-api or delete it",
				api.display()
			)));
		}
	}
	Ok(apis)
}

// The C and surface checks consume only this host's export. Never merge
// staged APIs or touch a benchmark's facade, Cargo clean directory or output.
fn check_export(repo: &Repo, driver: &Driver<'_>, checkout: Option<&Path>) -> Result<()> {
	Facade::Check.write(repo, checkout)?;
	run(check_command(repo, driver, Facade::Check)?.args(["--out", "target/check/moq"]))
}

fn check_command(repo: &Repo, driver: &Driver<'_>, facade: Facade) -> Result<Command> {
	let dir = facade.dir(repo);
	let mut cmd = export(repo, driver)?;
	cmd.env("CARGO_TARGET_DIR", dir.join("target/rust2-ffi"))
		.arg("--manifest-path")
		.arg(dir.join("Cargo.toml"));
	Ok(cmd)
}

const LINUX: &str = "x86_64-unknown-linux-gnu";
const PYTHON: &str = if cfg!(windows) { "python" } else { "python3" };

fn surface(repo: &Repo, driver: &Driver<'_>, check: bool) -> Result<()> {
	let dir = repo.root().join("ffi");
	let native = if cfg!(all(target_os = "linux", target_arch = "x86_64")) {
		"target/check/moq"
	} else {
		run(check_command(repo, driver, Facade::Check)?.args(["--target", LINUX, "--out", "target/surface/moq"]))?;
		"target/surface/moq"
	};
	if !check {
		let mut update = repo.cargo(Stable)?;
		repo.clippy(Stable, &mut update)?;
		let _slot = rust2_step::fixture_run(repo.root(), &mut update)?;
		run(update.current_dir(&dir).env("UPDATE_EXPECT", "1").args([
			"nextest",
			"run",
			"--locked",
			"-p",
			"rust2-ffi-tests",
			"api_surface",
		]))?;
	}
	let std = "target/surface/std";
	clear(&dir.join(std))?;
	run(export(repo, driver)?.args(["--std", std]))?;
	let mut build = repo.cargo(Stable)?;
	repo.clippy(Stable, &mut build)?;
	build.args([
		"build",
		"--locked",
		"--quiet",
		"-p",
		"rust2-pack-cli",
		"--bin",
		"rust2-pack",
		"--message-format=json-render-diagnostics",
	]);
	let pack = Driver::build(repo, &mut build, "rust2-pack")?;
	let render = |args: &[&str]| {
		run(pack
			.command()?
			.current_dir(&dir)
			.arg("surface")
			.args(check.then_some("--check"))
			.args(args))
	};
	let web = || {
		run(check_command(repo, driver, Facade::CheckWeb)?.args([
			"--target",
			"wasm32-wasip1",
			"--out",
			"target/surface/moq-web",
		]))
	};
	// The native render reads only its export and std. When updating snapshots,
	// finish both exports before writing any of them.
	let native_surfaces = || {
		render(&["std", std])?;
		render(&["moq", native, std])
	};
	if check {
		both(web, native_surfaces)?;
	} else {
		web()?;
		native_surfaces()?;
	}
	render(&["moq-web", "target/surface/moq-web", std])
}

/// Wait for both checks, reporting the first in recipe order if both fail.
fn both(first: impl FnOnce() -> Result<()> + Send, second: impl FnOnce() -> Result<()>) -> Result<()> {
	std::thread::scope(|scope| {
		let first = scope.spawn(first);
		let second = second();
		first.join().unwrap().and(second)
	})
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

/// Stage only APIs whose source tree can be identified again by the merging host.
fn stage(repo: &Repo, target: &str, checkout: Option<&Path>) -> Result<()> {
	let src = Facade::Native.write(repo, checkout)?;
	let dir = Facade::Native.dir(repo);
	let stamp = dir.join("source");
	if !stamp.try_exists()? {
		return Err(Error::msg(
			"moq-api needs a git checkout to identify its sources".into(),
		));
	}
	let before = fs::read(stamp)?;
	let out = repo.root().join("ffi/target/moq-api");
	fs::create_dir_all(&out)?;
	let api = out.join(format!("{target}.json"));
	let source = api.with_extension("source");
	for path in [&api, &source] {
		if path.try_exists()? {
			fs::remove_file(path)?;
		}
	}
	let driver = exporter(repo)?;
	let mut cmd = export(repo, &driver)?;
	if target.contains("-android") {
		let ndk = std::env::var_os("ANDROID_NDK_HOME")
			.filter(|v| !v.is_empty())
			.ok_or_else(|| Error::msg("ANDROID_NDK_HOME must name the NDK".into()))?;
		android(&mut cmd, Path::new(&ndk), target)?;
	}
	run(cmd
		.args([
			"--manifest-path",
			".work/moq-ffi/Cargo.toml",
			"--target",
			target,
			"--api",
		])
		.arg(&api))?;
	if moq::source(repo, &src, &dir)?.as_ref() != Some(&before) {
		fs::remove_file(api)?;
		return Err(Error::msg(format!(
			"moq's sources changed while staging the {target} API: stage it again"
		)));
	}
	Ok(fs::write(source, before)?)
}

fn android(cmd: &mut Command, ndk: &Path, target: &str) -> Result<()> {
	let host = if cfg!(target_os = "macos") {
		"darwin-x86_64"
	} else {
		"linux-x86_64"
	};
	let bin = ndk.join("toolchains/llvm/prebuilt").join(host).join("bin");
	let clang = bin.join(format!("{}24-clang", target.replace("armv7-", "armv7a-")));
	if !clang.is_file() {
		return Err(Error::msg(format!("missing NDK compiler {}", clang.display())));
	}
	let var = target.replace('-', "_");
	cmd.env(format!("CC_{var}"), clang)
		.env(format!("AR_{var}"), bin.join("llvm-ar"));
	Ok(())
}
