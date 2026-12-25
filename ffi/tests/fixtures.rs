//! The api fixture is exported, built as a static library, and driven from C by
//! `tests/api.c`, from C++ by `tests/api.cpp`, from Kotlin by `tests/api.kt` on the JVM
//! and, shrunk by R8, on Android, from Python by `tests/api.py`, from Swift by
//! `tests/api.swift`, and from Go by `tests/api.go`, whose transcripts must match the fixture's own script run natively.
//! The reject fixture's export must fail at each item it cannot export, and generated
//! type shapes round-trip in every language ([`shapes`]).

#[path = "fixtures/corpus.rs"]
mod corpus;
#[path = "fixtures/drift.rs"]
mod drift;
#[path = "fixtures/oracle.rs"]
mod oracle;
#[path = "fixtures/protocol.rs"]
mod protocol;
#[path = "fixtures/shapes.rs"]
mod shapes;
#[path = "fixtures/transcript/mod.rs"]
mod transcript;

use std::collections::{BTreeMap, BTreeSet};
use std::env::consts::EXE_SUFFIX;
use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};
use std::sync::OnceLock;

use rust2_step as step;
use step::{Step, Tests, check, output};

/// The tests of rust2-ffi, whose package's directory holds theirs.
static TESTS: Tests = step::tests!("rust2-ffi");

/// rust2-ffi's directory, which holds this package.
fn manifest_dir() -> PathBuf {
	TESTS.driver_dir().to_path_buf()
}

/// The nightly workspace's root, whose toolchain the fixtures share.
fn workspace_dir() -> PathBuf {
	manifest_dir().parent().unwrap().join("nightly")
}

/// The fixtures' own workspace, where cargo resolves a fixture by its package's name.
fn fixtures_dir() -> PathBuf {
	manifest_dir().join("fixtures")
}

/// The tests' scratch, apart from every other driver's in the workspace's shared target.
fn scratch() -> PathBuf {
	TESTS.scratch()
}

/// The host's target, which rustc builds for by default.
fn host() -> &'static str {
	static HOST: OnceLock<String> = OnceLock::new();
	HOST.get_or_init(|| {
		let rustc = run(Command::new(std::env::var_os("RUSTC").unwrap_or_else(|| "rustc".into())).arg("-vV"));
		let version = String::from_utf8_lossy(&rustc.stdout).into_owned();
		let host = version.lines().find_map(|line| line.strip_prefix("host: "));
		host.expect("rustc -vV names the host").to_string()
	})
}

/// A wasm32 target, which has an item the host lacks and a variant of an enum.
const WASM: &str = "wasm32-unknown-unknown";

/// The target the api fixture's binding serves besides the host's: wasm32, whose std
/// imports its platform, which the web binding implements with web APIs.
const WEB: &str = "wasm32-wasip1";

/// The flags the release builder (`ffi/release/package.py`'s `WEB_RUSTFLAGS`) checks and
/// builds [`WEB`]'s module with, which every export here checks with too, so the module each
/// test builds is the one a published package holds, built as its check was.
const WEB_RUSTFLAGS: &str = "-Ctarget-feature=+simd128";

/// npm, which Windows installs as a batch launcher alone, which Rust finds only by its full name.
const NPM: &str = if cfg!(windows) { "npm.cmd" } else { "npm" };

/// The targets an export a test builds every binding of serves: the host's, [`WEB`], and
/// [`go_target`] where it is not the host.
fn binding_targets() -> Vec<&'static str> {
	let mut targets = vec![host(), WEB];
	if go_target() != host() {
		targets.push(go_target());
	}
	targets
}

/// The target whose static library Go links: the host's, but on Windows MinGW's, which Go
/// links through, with the GCC and `ar` mise.windows.toml pins. Another than the host's is
/// added to the toolchain first, once a run, as package.py adds its own: the toolchain file
/// names only the targets every host needs.
fn go_target() -> &'static str {
	let target = match host() {
		"x86_64-pc-windows-msvc" => "x86_64-pc-windows-gnu",
		host => host,
	};
	if target != host() {
		static ADDED: OnceLock<()> = OnceLock::new();
		TESTS.once(&ADDED, "go-target", || {
			run(Command::new("rustup")
				.env_remove("RUSTUP_TOOLCHAIN")
				.args(["target", "add", target])
				.current_dir(workspace_dir()));
		});
	}
	target
}

/// Go links the host archive without LLVM bitcode. For a different [`go_target`],
/// build with the checked C entry points in `glue` before stripping it.
fn go_staticlib(out: &Path, glue: &Path, lib: &str, host_lib: impl FnOnce() -> PathBuf) -> PathBuf {
	let archive = if go_target() == host() {
		host_lib()
	} else {
		run(cargo()
			.args(["build", "--quiet", "--locked", "--manifest-path"])
			.arg(out.join("Cargo.toml"))
			.arg("--target-dir")
			.arg(glue)
			.args(["--target", go_target(), "--features", "c"])
			.env("RUSTFLAGS", "-D warnings"));
		glue.join(go_target()).join("debug").join(format!("lib{lib}.a"))
	};
	// Strip once alongside the build. Each consumer copies the result into its own module.
	// Nightly Shapes crates share a Cargo target directory.
	let stripped = glue.with_file_name(format!("lib{lib}-go.a"));
	let objcopy = llvm_objcopy();
	Step {
		tests: &crate::TESTS,
		stamp: &step::stamp(&stripped),
		reads: &[&archive, objcopy],
		writes: &[&stripped],
	}
	.compile(
		Command::new(objcopy)
			.args(["--remove-section=.llvmbc", "--remove-section=.llvmcmd"])
			.args(["--remove-section=__LLVM,__bitcode", "--remove-section=__LLVM,__cmdline"])
			.arg(&archive)
			.arg(&stripped),
	);
	stripped
}

/// Cargo, on a `PATH` without what changes each run, as a Cargo shim's session does: build
/// scripts that read `PATH`, such as pyo3's, would otherwise run again each time, and
/// rebuild the glue.
fn cargo() -> Command {
	// Wait for the shared extractor build before shapes or corpus can select a bare nightly
	// channel for metadata. This also keeps the GNU target install ahead of the extractor.
	let _ = rust2_ffi();
	// The outer mbx session already supplies RUSTC_WRAPPER. Re-entering its
	// Cargo shim for "run" can restore the stable test runner's Clippy wrapper.
	let mut cmd = Command::new(
		std::env::var_os("RUST2_TOOLCHAIN")
			.map(|root| PathBuf::from(root).join(format!("bin/cargo{EXE_SUFFIX}")))
			.unwrap_or_else(|| "cargo".into()),
	);
	step::nightly_env(&mut cmd, &workspace_dir());
	cmd.env_remove("RUSTC_WORKSPACE_WRAPPER")
		.env_remove("CARGO_BUILD_WARNINGS");
	cmd
}

/// The exporter, whose check inherits the test run's cache session. The glue builds with
/// this checkout's runtime, not the `rust2-std` crates.io holds.
fn rust2_ffi() -> Command {
	// A direct MSVC run can otherwise install MinGW during the extractor build.
	go_target();
	let mut cmd = TESTS.ffi(manifest_dir().parent().unwrap());
	step::nightly_env(&mut cmd, &workspace_dir());
	cmd.env("RUST2_STD", manifest_dir().join("std"))
		.env("CARGO_TARGET_WASM32_WASIP1_RUSTFLAGS", WEB_RUSTFLAGS);
	cmd
}

/// Cargo owns both public streams even when the private generator fails.
#[cfg(unix)]
#[test]
fn callback() {
	let export = rust2_ffi();
	let mut cmd = Command::new("python3");
	for (key, value) in export.get_envs() {
		match value {
			Some(value) => cmd.env(key, value),
			None => cmd.env_remove(key),
		};
	}
	run(cmd
		.arg("-I")
		.arg(manifest_dir().join("tests/callback.py"))
		.arg(export.get_program()));
}

/// The shared library a crate of the lib `name` builds.
fn shared(name: &str) -> String {
	match (cfg!(windows), cfg!(target_os = "macos")) {
		(true, _) => format!("{name}.dll"),
		(_, true) => format!("lib{name}.dylib"),
		_ => format!("lib{name}.so"),
	}
}

/// What `output` printed, its lines ended as native Rust ends them: the JVM ends them
/// with `\r\n` on Windows.
fn printed(output: &Output) -> String {
	let printed = String::from_utf8_lossy(&output.stdout);
	match cfg!(windows) {
		true => printed.replace("\r\n", "\n"),
		false => printed.into_owned(),
	}
}

fn run(cmd: &mut Command) -> Output {
	let output = output(cmd);
	check(cmd, &output);
	output
}

/// Export the fixture `name` into `out` for `targets` into one binding, else the host,
/// with these cargo args, which must succeed.
fn export(name: &str, out: &Path, targets: &[&str], cargo: &[&str]) {
	exported(&mut exporter(name, out, targets, &[], cargo), out, &[]);
}

/// What the exporter printed exporting as [`export`] does, which must fail.
fn refuse(name: &str, out: &Path, targets: &[&str], cargo: &[&str]) -> Output {
	refused(&mut exporter(name, out, targets, &[], cargo), out, &[])
}

/// `cmd`, an export of a fixture into `out` that must succeed, as a step: replayed while the
/// exporter, its arguments, and what it reads are unchanged, [`export_reads`] with `inputs`.
fn exported(cmd: &mut Command, out: &Path, inputs: &[&Path]) -> Output {
	let reads = export_reads(out, inputs);
	let reads: Vec<&Path> = reads.iter().map(PathBuf::as_path).collect();
	Step {
		tests: &crate::TESTS,
		stamp: &step::stamp(out),
		reads: &reads,
		writes: &[out],
	}
	.update(cmd)
}

/// `cmd`, an export of a fixture into `out` that must fail, as a step, as [`exported`].
fn refused(cmd: &mut Command, out: &Path, inputs: &[&Path]) -> Output {
	let reads = export_reads(out, inputs);
	let reads: Vec<&Path> = reads.iter().map(PathBuf::as_path).collect();
	Step {
		tests: &crate::TESTS,
		stamp: &step::stamp(out),
		reads: &reads,
		writes: &[out],
	}
	.output(cmd)
}

/// What an export of a fixture into `out` reads besides its program and arguments: the
/// fixtures, with their workspace's manifest and lockfile but not a `target` a build there
/// left, the toolchain, cargo's config wherever cargo reads it, which is from the fixture's
/// directory up and in its home, the `go.mod` of any Go module above `out`, which holds the
/// export's Go packages, and `inputs`, the files its arguments name, such as a baseline.
fn export_reads(out: &Path, inputs: &[&Path]) -> Vec<PathBuf> {
	let mut reads = fixture_reads();
	reads.extend(out.ancestors().skip(1).map(|dir| dir.join("go.mod")));
	reads.extend(inputs.iter().map(|input| input.to_path_buf()));
	reads
}

fn fixture_reads() -> Vec<PathBuf> {
	let mut reads: Vec<PathBuf> = (std::fs::read_dir(fixtures_dir()).unwrap())
		.map(|entry| entry.unwrap().path())
		.filter(|path| !path.ends_with("target"))
		.collect();
	reads.push(workspace_dir().join("rust-toolchain.toml"));
	// The web crates the fixtures depend on by path from outside the fixtures.
	let web = manifest_dir().parent().unwrap().join("web");
	reads.extend(["host", "codecs", "message", "streams", "transport"].map(|name| web.join(name)));
	reads.extend(cargo_config(&fixtures_dir()));
	reads.sort();
	reads
}

/// `cmd`, an export of the scratch package in `dir` into `out` that must succeed, as a step:
/// replayed while the exporter, its arguments, the package, [`package_reads`], and the
/// `go.mod` of any Go module above `out` are unchanged.
fn package_exported(cmd: &mut Command, dir: &Path, out: &Path) -> Output {
	package_step(dir, out, &[], |step| step.update(cmd))
}

/// `run` on the step of an export of the scratch package in `dir` into `out`.
fn package_step(dir: &Path, out: &Path, dependencies: &[&str], run: impl FnOnce(&Step) -> Output) -> Output {
	let mut reads = package_reads(dir);
	for dependency in dependencies {
		reads.extend(package_reads(&dir.join(dependency)));
	}
	reads.extend(out.ancestors().skip(1).map(|dir| dir.join("go.mod")));
	let reads: Vec<&Path> = reads.iter().map(PathBuf::as_path).collect();
	run(&Step {
		tests: &crate::TESTS,
		stamp: &step::stamp(out),
		reads: &reads,
		writes: &[out],
	})
}

/// Export a scratch facade and its local dependencies into its own output directory.
fn scratch_export(dir: &Path, dependencies: &[&str], args: &[&str]) -> PathBuf {
	// mbx can link the target directory elsewhere. Cargo and Go search from its real path.
	let dir = dir.canonicalize().unwrap();
	let out = dir.join("out");
	package_step(&dir, &out, dependencies, |step| {
		step.update(
			rust2_ffi()
				.arg("--manifest-path")
				.arg(dir.join("Cargo.toml"))
				.arg("--out")
				.arg(&out)
				.args(args)
				.env("CARGO_TARGET_DIR", dir.join("build")),
		)
	});
	out
}

/// What an export or census of the scratch package in `dir` reads besides its program and
/// arguments: its manifest, lockfile, and sources, and cargo's config from there and from
/// here up. Not the whole directory, which holds what the export writes and builds.
fn package_reads(dir: &Path) -> Vec<PathBuf> {
	let mut reads: Vec<PathBuf> = ["Cargo.toml", "Cargo.lock", "src", "examples", "rust-toolchain.toml"]
		.iter()
		.map(|file| dir.join(file))
		.collect();
	reads.extend(cargo_config(dir));
	if !dir.starts_with(manifest_dir()) {
		reads.extend(cargo_config(&manifest_dir()));
	}
	reads
}

/// The config files cargo reads run from `dir`: in it and each directory above, and in
/// cargo's home.
fn cargo_config(dir: &Path) -> Vec<PathBuf> {
	let home = std::env::var_os("CARGO_HOME")
		.map(PathBuf::from)
		.or_else(|| std::env::home_dir().map(|home| home.join(".cargo")));
	let configs = dir.ancestors().map(|dir| dir.join(".cargo")).chain(home);
	configs
		.flat_map(|config| [config.join("config.toml"), config.join("config")])
		.collect()
}

/// The export of the fixture `name`, with `args` for rust2-ffi besides. It checks in a
/// target directory of its own, `builds/` in the scratch directory and then `out`'s path in
/// it: cargo locks one for the whole of a check, so exports sharing one would run one at a
/// time, and a test that clears the tree around `out` leaves it warm.
fn exporter(name: &str, out: &Path, targets: &[&str], args: &[&std::ffi::OsStr], cargo: &[&str]) -> Command {
	let fixture = fixtures_dir().join(name);
	// These fixtures enable their deliberate breakages and refusals only for negative cases.
	let cargo = if matches!(name, "lock" | "lacks") && cargo.is_empty() {
		&["--no-default-features"][..]
	} else {
		cargo
	};
	let scratch = scratch();
	let rel = out
		.strip_prefix(&scratch)
		.unwrap_or_else(|_| panic!("{} is not in the scratch directory", out.display()));
	let build = scratch.join("builds").join(rel);
	let mut command = rust2_ffi();
	command
		.arg("--manifest-path")
		.arg(fixture.join("Cargo.toml"))
		.arg("--out")
		.arg(out)
		.args(targets.iter().flat_map(|target| ["--target", target]))
		.args(args)
		.arg("--")
		.args(cargo)
		.env("CARGO_TARGET_DIR", build);
	command
}

/// The host libraries shared by the bindings that link the C ABI or load JNI.
#[derive(serde::Serialize, serde::Deserialize)]
struct HostGlue {
	out: PathBuf,
	staticlib: PathBuf,
	/// Where cargo built the static library and the shared one Kotlin loads.
	lib: PathBuf,
	/// What a program linking the static library links besides, as rustc prints it.
	native: Vec<String>,
}

fn api_go_staticlib() -> &'static Path {
	static LIB: OnceLock<PathBuf> = OnceLock::new();
	TESTS.once(&LIB, "api-go", || {
		go_staticlib(api_export(), &scratch().join("api/glue-go"), "api", || {
			api_host().staticlib.clone()
		})
	})
}

/// The fixture's script as data, typed against the export's API, which each language's
/// test generates its own differential script from.
fn transcript() -> &'static transcript::Transcript {
	static TRANSCRIPT: OnceLock<transcript::Transcript> = OnceLock::new();
	TRANSCRIPT.get_or_init(|| {
		transcript::Transcript::load(
			&api_export().join("api.json"),
			&manifest_dir().join("fixtures/api/examples/transcript.rs"),
		)
	})
}

/// The api fixture's checks as the release builder takes them, into `RUST2_TRANSCRIPTS`: a
/// directory each, `python`, `cpp`, `web`, `go`, and `swift`, holding the test as
/// `check.<ext>` beside its generated script. Only the export runs. Glue and native references are unnecessary.
#[test]
#[ignore = "writes outside the target: just ffi transcripts <dir>"]
fn transcripts() {
	let dir = PathBuf::from(std::env::var_os("RUST2_TRANSCRIPTS").expect("RUST2_TRANSCRIPTS names the directory"));
	let out = scratch().join("transcripts").join("out");
	// The export `api_export` makes, so each script is the one its test runs.
	export("api", &out, &binding_targets(), &API_CARGO);
	let t = transcript::Transcript::load(
		&out.join("api.json"),
		&manifest_dir().join("fixtures/api/examples/transcript.rs"),
	);
	let tests = manifest_dir().join("tests");
	// The web script imports the test's hooks by its name, which is `check.ts` here.
	let typescript = transcript::typescript::emit(&t, transcript::typescript::Binding::Web);
	let hooks = "import * as hook from \"./api.ts\";";
	assert_eq!(
		typescript.matches(hooks).count(),
		1,
		"the web script imports the hooks once"
	);
	let typescript = typescript.replace(hooks, "import * as hook from \"./check.ts\";");
	for (language, check, file, script) in [
		("python", "api.py", "transcript.py", transcript::python::emit(&t)),
		("cpp", "api.cpp", "transcript.hpp", transcript::cpp::emit(&t)),
		("web", "api.ts", "transcript.ts", typescript),
		("go", "api.go", "transcript.go", transcript::go::emit(&t)),
		("swift", "api.swift", "transcript.swift", transcript::swift::emit(&t)),
	] {
		let checks = dir.join(language);
		if checks.exists() {
			std::fs::remove_dir_all(&checks).unwrap();
		}
		let ext = Path::new(check).extension().unwrap();
		step::copy(&tests.join(check), &checks.join("check").with_extension(ext));
		step::write(&checks.join(file), script);
	}
}

/// Each target's `surface/api` files, each binding's API as its language
/// renders it, match the export its tests make, or with `UPDATE_EXPECT` are written from it.
/// They are x86_64 Linux's, whose targets they name: another host exports for it by name.
#[test]
fn api_surface() {
	const LINUX: &str = "x86_64-unknown-linux-gnu";
	let out = match host() {
		LINUX => api_export().to_path_buf(),
		_ => {
			let out = scratch().join("api-surface").join("out");
			export("api", &out, &[LINUX, WEB], &API_CARGO);
			out
		}
	};
	let check = std::env::var_os("UPDATE_EXPECT").is_none().then_some("--check");
	run(Command::new("cargo")
		.args([
			"run",
			"--locked",
			"--quiet",
			"-p",
			"rust2-pack",
			"--bin",
			"rust2-pack",
			"--",
		])
		.current_dir(manifest_dir())
		.arg("surface")
		.args(check)
		.arg("api")
		.arg(&out)
		.arg(std_web().parent().unwrap()));
}

/// `contents` written as `file` in a scratch directory of `language`'s, which the
/// language's test puts on its path.
fn generated(language: &str, file: &str, contents: &str) -> PathBuf {
	let dir = scratch().join("api").join(format!("{language}-transcript"));
	// Written only when it changes, so what builds from it stays fresh.
	step::write(&dir.join(file), contents);
	dir
}

/// The directory of `transcript.hpp`, which `tests/api.cpp` includes: the transcript as
/// C++.
fn cpp_transcript() -> PathBuf {
	generated("cpp", "transcript.hpp", &transcript::cpp::emit(transcript()))
}

/// The cargo args each export of the api fixture its tests build takes: a feature of the
/// facade's that enables one in a crate it re-exports, which the C library must build with,
/// and the dev profile its tests build, so its leaves are leaf calls in them.
const API_CARGO: [&str; 4] = ["--profile", "dev", "--features", "doubled"];

/// The api fixture's export for the host and wasm32, which the web binding runs, once a run:
/// [`api_surface`] reads its declarations alone.
fn api_export() -> &'static Path {
	static OUT: OnceLock<PathBuf> = OnceLock::new();
	TESTS.once(&OUT, "api-export", || {
		let out = scratch().join("api").join("out");
		let walked = drift::api_walked();
		let mut cmd = exporter("api", &out, &binding_targets(), &[], &API_CARGO);
		let reads = export_reads(&out, &[]);
		Step {
			tests: &TESTS,
			stamp: &step::stamp(&out),
			reads: &reads.iter().map(PathBuf::as_path).collect::<Vec<_>>(),
			writes: &[&out, &walked],
		}
		.update(cmd.env(drift::WALKED, &walked));
		out
	})
}

fn glue(out: &Path, target: &Path) -> Command {
	let mut cmd = cargo();
	cmd.args(["rustc", "--lib", "--quiet", "--locked", "--manifest-path"])
		.arg(out.join("Cargo.toml"))
		.arg("--target-dir")
		.arg(target)
		.env("RUSTFLAGS", "-D warnings");
	cmd
}

fn python_glue(out: &Path, target: &Path) {
	run(glue(out, target).args(["--features", "python", "--crate-type", "cdylib"]));
}

fn host_glue(name: &str, out: &Path, target: &Path) -> HostGlue {
	// A --print in RUSTFLAGS makes mbx bypass every dependency. Only the static library needs it.
	let built = run(glue(out, target).args(["--features", "kotlin,c", "--", "--print=native-static-libs"]));
	let lib = target.join("debug");
	let staticlib = lib.join(if cfg!(target_env = "msvc") {
		format!("{name}.lib")
	} else {
		format!("lib{name}.a")
	});
	HostGlue {
		staticlib,
		out: out.to_path_buf(),
		lib,
		native: native_libs(&built),
	}
}

fn api_host() -> &'static HostGlue {
	static HOST: OnceLock<HostGlue> = OnceLock::new();
	TESTS.once(&HOST, "api-host", || {
		host_glue("api", api_export(), &scratch().join("api/glue"))
	})
}

// CPython's symbols would leave C links undefined. A separate target keeps both
// feature sets fresh, and staging the module elsewhere preserves the export's stamp.
fn api_python_dir() -> &'static Path {
	static PYTHON: OnceLock<PathBuf> = OnceLock::new();
	TESTS.once(&PYTHON, "api-python", || {
		let out = api_export();
		let target = scratch().join("api/glue-python");
		python_glue(out, &target);
		let lib = target.join("debug").join(PYTHON_LIB);
		assert_only_entries(&lib, &["PyInit__api", "PyModExport__api"]);
		let dir = scratch().join("api/python");
		step::copy(&lib, &dir.join(PYTHON_LIB));
		copy_python(out, "api", &dir);
		dir
	})
}

fn reference(name: &str, reads: &[PathBuf], cmd: &mut Command) -> String {
	let reads: Vec<_> = reads.iter().map(PathBuf::as_path).collect();
	printed(&replayed(name, &reads, cmd, true, false))
}

fn api_example(action: &str, name: &str) -> Command {
	let mut cmd = cargo();
	cmd.arg(action)
		.args(["--quiet", "--locked", "--package", "api-fixture", "--example", name])
		.args(API_CARGO)
		.current_dir(fixtures_dir());
	cmd
}

mod native {
	use super::{OnceLock, TESTS, api_example, fixture_reads, reference, scratch};

	macro_rules! examples {
		($($name:ident),*) => {
			$(
				pub(super) fn $name() -> &'static str {
					static OUTPUT: OnceLock<String> = OnceLock::new();
					let key = concat!("api-", stringify!($name));
					TESTS.once(&OUTPUT, key, || {
						reference(
							key,
							&fixture_reads(),
							api_example("run", stringify!($name))
								.arg("--target-dir")
								.arg(scratch().join("api/examples")),
						)
					})
				}
			)*
		};
	}

	examples!(transcript, payloads, outputs, byte_fields, refs, returns);
}

/// What a use of a handle lent from another's value prints once that value was borrowed
/// exclusively, after `$what`, the function called as its binding names it.
macro_rules! outlived {
	($what:literal) => {
		concat!(
			$what,
			": a handle or borrow lent from another is invalid, as the other was borrowed exclusively, moved out, or freed since: get it from the other again"
		)
	};
}

/// The directory of the C script generated from the transcript, which `tests/api.c`
/// includes.
fn c_transcript() -> PathBuf {
	let header = std::fs::read_to_string(api_export().join("include").join("api.h")).unwrap();
	generated("c", "transcript.c", &transcript::c::emit(transcript(), &header))
}

/// The C compiler: `CC`, else on MSVC's target the Clang beside `RUST2_CLANG`'s clang++, which
/// mise.windows.toml pins, and elsewhere `cc`. On MSVC's target it is a Clang driver, which
/// links the dynamic C runtime, as rustc's libraries and `-MD` do.
fn cc() -> Command {
	let mut cmd = match std::env::var_os("CC") {
		Some(cc) => Command::new(cc),
		None if cfg!(target_env = "msvc") => {
			let clang = std::env::var_os("RUST2_CLANG")
				.expect("RUST2_CLANG names Clang 23's clang++: run this within mise.windows.toml's pins");
			Command::new(Path::new(&clang).with_file_name(format!("clang{EXE_SUFFIX}")))
		}
		None => Command::new("cc"),
	};
	if cfg!(target_env = "msvc") {
		cmd.arg("-fms-runtime-lib=dll");
	}
	cmd
}

/// The libraries rustc printed that a static library links beside it, as [`cc`] takes them:
/// MSVC's are its linker's own arguments, which Clang passes on.
fn c_native(native: &[String]) -> Vec<String> {
	(native.iter())
		.map(|lib| match cfg!(target_env = "msvc") {
			true => format!("-Wl,{lib}"),
			false => lib.clone(),
		})
		.collect()
}

/// `tests/api.c` built by [`cc`] against the api fixture's static library.
fn api_c_exe(api: &HostGlue) -> PathBuf {
	let exe = scratch().join("api").join(format!("api-test{EXE_SUFFIX}"));
	let tests = manifest_dir().join("tests");
	let src = tests.join("api.c");
	let thread = tests.join("thread.h");
	let include = api.out.join("include");
	let script = c_transcript();
	Step {
		tests: &crate::TESTS,
		stamp: &step::stamp(&exe),
		reads: &[&src, &thread, &include, &script, &api.staticlib],
		writes: &[&exe],
	}
	.run(
		cc().args(["-std=c11", "-pedantic", "-Wall", "-Wextra", "-Werror", "-g", "-I"])
			.arg(&include)
			.arg("-I")
			.arg(&script)
			.arg(&src)
			.arg(&api.staticlib)
			.args(c_native(&api.native))
			.arg("-o")
			.arg(&exe),
	);
	exe
}

/// The sorted, deduplicated symbols a shared library defines for others to bind, as the object
/// format spells them: its dynamic symbols, or on Windows, a DLL's export table, which llvm-nm
/// doesn't read.
fn exported_symbols(lib: &Path) -> Vec<String> {
	let tool = |name: &str| llvm_objcopy().with_file_name(format!("{name}{EXE_SUFFIX}"));
	let mut found: Vec<String> = if cfg!(windows) {
		let exports = run(Command::new(tool("llvm-readobj")).arg("--coff-exports").arg(lib));
		(String::from_utf8_lossy(&exports.stdout).lines())
			.filter_map(|line| line.trim().strip_prefix("Name: "))
			.map(str::to_string)
			.collect()
	} else {
		let dynamic = if cfg!(target_os = "macos") {
			None
		} else {
			Some("--dynamic")
		};
		let found = run(Command::new(tool("llvm-nm"))
			.args(dynamic)
			.args(["--defined-only", "--extern-only", "--format=just-symbols"])
			.arg(lib));
		(String::from_utf8_lossy(&found.stdout).lines())
			.map(str::to_string)
			.collect()
	};
	found.sort();
	found.dedup();
	found
}

/// That a binding's library, built with its feature alone, exports none of the C ABI, which
/// the runtime never calls by name, and exports `entries`, which it does, a trailing `*` for any
/// that starts so.
fn assert_only_entries(lib: &Path, entries: &[&str]) {
	let mangle = if cfg!(target_os = "macos") { "_" } else { "" };
	let found = exported_symbols(lib);
	let c: Vec<&String> = found
		.iter()
		.filter(|s| s.starts_with(&format!("{mangle}api_")))
		.collect();
	assert!(c.is_empty(), "{} exports the C ABI: {c:?}", lib.display());
	for entry in entries {
		let want = format!("{mangle}{entry}");
		let has = match want.strip_suffix('*') {
			Some(prefix) => found.iter().any(|s| s.starts_with(prefix)),
			None => found.contains(&want),
		};
		assert!(has, "{} lacks {entry}: {found:?}", lib.display());
	}
}

/// The C functions `exports.txt` lists for the features the shared library builds with are
/// exactly those it exports, as the release builder keeps them global in a static library.
#[test]
fn api_exports() {
	let api = api_host();
	let listed = std::fs::read_to_string(api.out.join("exports.txt")).unwrap();
	// Swift and Go link the same checked references as C.
	for only in [
		"api_ref_bytes c web",
		"api_buf_as_ref c web",
		"api_str_as_ref c web",
		"api_Book_title_ref c web",
	] {
		assert!(listed.lines().any(|line| line == only), "exports.txt lacks `{only}`");
	}
	let mangle = if cfg!(target_os = "macos") { "_" } else { "" };
	let mut want: Vec<String> = (listed.lines())
		.filter(|line| !line.starts_with('#'))
		.filter_map(|line| {
			let mut words = line.split(' ');
			let name = words.next().unwrap();
			let features: Vec<&str> = words.collect();
			let built = features.is_empty() || features.iter().any(|f| ["kotlin", "c"].contains(f));
			built.then(|| format!("{mangle}{name}"))
		})
		.collect();
	want.sort();
	let found = exported_symbols(&api.lib.join(shared("api")));
	assert_eq!(
		found, want,
		"the shared library exports other C functions than exports.txt lists"
	);
}

/// One case of a statically linked binding driver. The executable contains the binding
/// and its transcript. The nightly samples even a previously passing case afresh.
fn native_case(exe: &Path, case: Option<&str>, success: bool) -> Output {
	let name = exe.file_name().unwrap().to_str().unwrap();
	replayed(
		&format!("{name}/{}", case.unwrap_or("transcript")),
		&[],
		Command::new(exe).args(case),
		success,
		true,
	)
}

#[test]
fn api_c() {
	let api = api_host();
	let exe = api_c_exe(api);
	let c = native_case(&exe, None, true);
	assert_eq!(
		String::from_utf8_lossy(&c.stdout),
		native::transcript(),
		"the C transcript differs from the native one"
	);
	header_wasm32(api);
	typed_refs(api);
	// A non-null status takes each failed check, which changed nothing.
	native_case(&exe, Some("statuses"), true);
	// A value that is not Send stays on its thread; one freed after that exited leaks.
	native_case(&exe, Some("threads"), true);
	let orphan = native_case(&exe, Some("orphan"), true);
	assert_eq!(
		String::from_utf8_lossy(&orphan.stderr),
		"rust2-ffi: api::Local leaks: it is not Send, and its thread exited before it was freed\n"
	);
	let outputs = native_case(&exe, Some("outputs"), true);
	assert_eq!(
		printed(&outputs),
		native::outputs(),
		"the C outputs differ from the native ones"
	);
	// The borrows `_ref` functions return, checked on each use as Rust's borrow checker
	// checks them.
	let refs = native_case(&exe, Some("refs"), true);
	assert_eq!(printed(&refs), native::refs(), "the C refs differ from the native ones");

	// Each broken contract aborts, naming the function and what broke.
	for (case, message) in [
		("moved", "api_Counter_get: a handle's value was moved out"),
		("borrowed", "api_Channel_clear: a handle is already borrowed"),
		("utf8", "api_greet: a string is not UTF-8"),
		("str utf8", "api_str_as_ref: a string is not UTF-8"),
		("str split", "api_str_as_ref: a string is not UTF-8"),
		(
			"finished",
			"api_Channel_recv_poll: a future is polled after it finished",
		),
		("enum", "api_greet: an enum value is invalid"),
		("bound", "api_count: a bound's kind is invalid"),
		("array", "api_vec_u16_free: an array is not as Rust returned it"),
		("future", "api_after: a future's poll is null"),
		("started", "api_after_start: a future's poll is null"),
		("start", "api_yielded_start: a future's handle pointer is null"),
		("lent", "api_Registry_edit: a lent handle was freed"),
		(
			"lent moved",
			"api_Counter_into_label: a handle a call lent is borrowed exclusively or moved out, or a shared borrow is used as a &mut one",
		),
		("null", "api_Registry_edit: a function is null"),
		("returned", "api_made: a returned buffer is not one buf_copy made"),
		("reader", "api_tail: a reader's function is null"),
		("outlived", outlived!("api_Meter_count")),
		(
			"lent shared",
			"api_Meter_reset: a handle a call lent is borrowed exclusively or moved out, or a shared borrow is used as a &mut one",
		),
		("target", "api_wasm_only: it is not on this library's target"),
		(
			"variant",
			"api_pointer_bits: the variant is not on this library's target",
		),
		(
			"plain variant",
			"api_is_family: the variant is not on this library's target",
		),
		("zero", "api_next_hop: a NonZero is zero"),
		("unset closure", "api_call_packet: a closure set no output"),
		("unset", "api_widened_start: a future's ready poll set no output"),
		("set twice", "api_u32_slot_set: an output slot is set twice"),
		(
			"pending set",
			"api_widened_start: a future's pending poll set an output",
		),
		("null slot", "api_u32_slot_set: an output slot is null"),
	] {
		let output = native_case(&exe, Some(case), false);
		failed(&output, case);
		let stderr = String::from_utf8_lossy(&output.stderr);
		assert!(stderr.contains(message), "{case} printed {stderr}");
	}
}

/// Each wrong argument must fail on its own. The native transcript exercises the matching calls.
fn typed_refs(api: &HostGlue) {
	let dir = scratch().join("api");
	let compile = |name: &str, call: &str| {
		let src = dir.join(format!("{name}.c"));
		std::fs::write(
			&src,
			format!(
				"#include \"api.h\"\nextern api_Book *book;\nextern api_Shelf *shelf;\nextern api_Scratch *scratch;\nextern std_buf buf;\n\
                void f(void);\nvoid f(void) {{\n\tstd_status status = 0;\n\t(void){call};\n}}\n"
			),
		)
		.unwrap();
		// Nix's cc wrapper recognizes -c as compile-only. With -fsyntax-only it adds
		// linker paths that Clang rejects under -Werror before checking the call.
		let mut cmd = cc();
		cmd.args(["-std=c11", "-pedantic", "-Wall", "-Wextra", "-Werror", "-c", "-I"])
			.arg(api.out.join("include"))
			.arg(&src)
			.arg("-o")
			.arg(src.with_extension("o"));
		cmd
	};
	run(&mut compile(
		"valid_ref",
		"api_Book_pages_ref(api_Book_as_ref(book), &status)",
	));
	for (i, (call, expected)) in [
		("api_len_ref((api_str_arg){.is_view = true, .view = buf}, &status)", "api_bytes_arg"),
		("api_Shelf_titled_ref(api_Shelf_as_ref(shelf), (api_str_arg){.is_view = true, .view = buf}, &status)", "std_str_ref"),
		("api_parse_cert_ref((api_str_arg){.is_view = true, .view = buf}, NULL, NULL, &status)", "std_str_ref"),
		("api_byte_len_ref((api_bytes_arg){.is_view = true, .view = buf}, &status)", "std_bytes_ref"),
		("api_first_word_ref(api_buf_as_ref(buf), &status)", "std_str_ref"),
		("api_vec_view_ref(api_bytes_as_ref(buf), &status)", "api_vec_u8_ref"),
		("api_bytes_view_ref(api_buf_as_ref(buf), &status)", "api_bytes_ref"),
		("api_text_of_ref(api_str_as_ref(buf), &status)", "api_string_ref"),
		(
			"api_points_view_ref(api_slice_Point_as_ref((api_vec_Point){0}), &status)",
			"api_vec_Point_ref",
		),
		(
			"api_Score_take_ref(api_Score_as_ref(api_Score_of(1)), &status)",
			"api_Score_mut",
		),
		("api_Book_pages_ref(api_Shelf_as_ref(shelf), &status)", "api_Book_ref"),
		(
			"api_head_ref(api_Scratch_bytes_mut_ref(api_Scratch_as_mut(scratch), &status), 1, &status)",
			"std_bytes_ref",
		),
		(
			"api_first_word_ref(api_Scratch_text_mut_ref(api_Scratch_as_mut(scratch), &status), &status)",
			"std_str_ref",
		),
		("api_Book_pages_ref(api_buf_as_ref(buf), &status)", "api_Book_ref"),
		(
			"api_Book_retitle_ref(api_Book_as_ref(book), (api_str_arg){.loan = api_str_as_ref(buf)}, &status)",
			"api_Book_mut",
		),
		(
			"api_Book_retitle_ref(api_Shelf_as_mut(shelf), (api_str_arg){.loan = api_str_as_ref(buf)}, &status)",
			"api_Book_mut",
		),
		(
			"api_Book_retitle_ref(api_Shelf_book_ref(api_Shelf_as_ref(shelf), 0, &status), (api_str_arg){.loan = api_str_as_ref(buf)}, &status)",
			"api_Book_mut",
		),
		("api_Book_clone_ref(api_Shelf_as_ref(shelf), &status)", "api_Book_ref"),
		(
			"api_Book_eq_ref(api_Book_as_ref(book), api_Shelf_as_ref(shelf), &status)",
			"api_Book_ref",
		),
		("api_head_ref(api_Book_as_ref(book), 1, &status)", "std_bytes_ref"),
		("api_ref_bytes(api_Book_as_ref(book), &status)", "std_bytes_ref"),
		(
			"api_thicker_ref(api_Book_as_ref(book), api_Shelf_as_ref(shelf), &status)",
			"api_Book_ref",
		),
	]
	.into_iter()
	.enumerate()
	{
		let refused = output(&mut compile(&format!("wrong_ref_{i}"), call));
		failed(&refused, call);
		let stderr = String::from_utf8_lossy(&refused.stderr);
		assert!(
			stderr.contains(expected),
			"{call} expected {expected}, printed {stderr}"
		);
	}
}

/// The header compiled for wasm32, its other target, which tests/api.c cannot reach: it
/// defines wasm32's constants and no 64-bit target's, by conditions `-Wundef` finds clean.
/// Through the dev shell's Clang 23, `RUST2_CLANG`, which Linux, where the merge gate runs,
/// requires; a platform's own may have no wasm32 backend.
fn header_wasm32(api: &HostGlue) {
	let clang = std::env::var_os("RUST2_CLANG");
	assert!(
		clang.is_some() || !cfg!(target_os = "linux"),
		"RUST2_CLANG names Clang 23's clang++: run this in the dev shell"
	);
	let Some(clang) = clang else {
		return;
	};
	let src = scratch().join("api").join("wasm32.c");
	std::fs::write(
		&src,
		"#include \"api.h\"\n\n#ifdef API_WORD\n#error \"API_WORD is a 64-bit target's\"\n#endif\n\n\
		_Static_assert(API_WASM_PAGE == 65536, \"wasm32 has API_WASM_PAGE\");\n\
		_Static_assert(sizeof(std_ref) == 24 && offsetof(std_ref, epoch_and_kind) == 16, \"std_ref is 24 bytes on wasm32\");\n",
	)
	.unwrap();
	run(Command::new(clang)
		.args(["-x", "c", "--target=wasm32-wasip1", "-ffreestanding", "-fsyntax-only"])
		.args(["-std=c11", "-pedantic", "-Wall", "-Wextra", "-Wundef", "-Werror"])
		// Nix's wrapper adds the host's linker flags and hardening, which wasm32 refuses.
		.arg("-Wno-unused-command-line-argument")
		.env("NIX_HARDENING_ENABLE", "")
		.arg("-I")
		.arg(api.out.join("include"))
		.arg(&src));
}

/// Random sequences of the ownership protocol's steps through the C ABI, by
/// `tests/protocol.c`, each matching what the model says each step returns.
#[test]
fn api_protocol() {
	let dir = scratch().join("api").join("protocol");
	let exe = api_protocol_driver(&dir);
	let scripts = protocol::scripts(0, PROTOCOL_SEEDS, PROTOCOL_STEPS, protocol::Profile::C);
	protocol::covered(&scripts);
	protocol::check(&dir.join("scripts"), &scripts, &[], |_| Command::new(&exe));
}

/// The gate's protocol scripts: how many, and their random steps each.
const PROTOCOL_SEEDS: u64 = 500;
const PROTOCOL_STEPS: usize = 100;

/// Longer protocol scripts from other seeds, as the nightly runs them.
#[test]
#[ignore = "slow: just ffi protocol"]
fn api_protocol_nightly() {
	let dir = scratch().join("api").join("protocol");
	protocol::Nightly::C.check(&dir.join("nightly"), || api_protocol_driver(&dir));
}

fn api_protocol_driver(dir: &Path) -> PathBuf {
	let api = api_host();
	protocol_c(dir, &[], &api.staticlib, &api.native)
}

/// `tests/protocol.c` built in `dir` against `lib`, with `flags` to the compiler.
fn protocol_c(dir: &Path, flags: &[&str], lib: &Path, native: &[String]) -> PathBuf {
	std::fs::create_dir_all(dir).unwrap();
	let exe = dir.join(format!("protocol{EXE_SUFFIX}"));
	let mut compiler = if flags.is_empty() { cc() } else { Command::new("clang") };
	let tests = manifest_dir().join("tests");
	let src = tests.join("protocol.c");
	let thread = tests.join("thread.h");
	let include = api_export().join("include");
	Step {
		tests: &crate::TESTS,
		stamp: &step::stamp(&exe),
		reads: &[&src, &thread, &include, lib],
		writes: &[&exe],
	}
	.run(
		compiler
			.args(["-std=c11", "-pedantic", "-g", "-Wall", "-Wextra", "-Werror"])
			.args(flags)
			.arg("-I")
			.arg(&include)
			.arg(&src)
			.arg(lib)
			.args(c_native(native))
			.arg("-o")
			.arg(&exe),
	);
	exe
}

/// The C and C++ scripts against the glue built under AddressSanitizer, whose leak check
/// catches what a cancelled future or a freed handle keeps.
#[test]
#[ignore = "needs clang and the nightly's rust-src: just ffi sanitize"]
fn api_asan() {
	sanitized("address");
}

/// The C and C++ scripts against the glue built under ThreadSanitizer, which catches a
/// race between a wake on one thread and a poll on another.
#[test]
#[ignore = "needs clang and the nightly's rust-src: just ffi sanitize"]
fn api_tsan() {
	sanitized("thread");
}

/// The Go script under Go's race detector, which catches a race between an object's
/// `Close` and the nursery that pushes it out on another goroutine, and with cgocheck2,
/// which catches a Go pointer stored in memory Rust owns.
#[test]
#[ignore = "slow: just ffi sanitize"]
fn api_go_checked() {
	let dir = scratch().join("api").join("go-checked");
	let module = dir.join("module");
	go_layout(
		&module,
		&std::fs::read_to_string(manifest_dir().join("tests").join("api.go")).unwrap(),
	);
	// The transcript's script, generated beside it in its package.
	step::write(&module.join("transcript.go"), transcript::go::emit(transcript()));
	let exe = dir.join(format!("api-test{EXE_SUFFIX}"));
	run(go(&module, &["build", "-race", "-o"])
		.arg(&exe)
		.env("GOEXPERIMENT", "cgocheck2"));
	// Every report fails the run.
	let env = [("GORACE", "halt_on_error=1")];
	let output = run(Command::new(&exe).envs(env));
	assert_eq!(
		String::from_utf8_lossy(&output.stdout),
		native::transcript(),
		"the Go transcript under the race detector and cgocheck2 differs from the native one"
	);
	for case in ["futures", "owned", "closed", "bytes", "closures", "checks", "payloads"] {
		run(Command::new(&exe).arg(case).envs(env));
	}
}

/// The C and C++ scripts under Valgrind's memcheck, against the library uninstrumented, as the
/// gate builds it though with the sanitize shell's debuginfo, so it also sees what a
/// sanitizer's own build of std would hide, such as a read of memory nothing wrote. A definite or indirect leak fails the run too.
#[test]
#[ignore = "needs Valgrind: just ffi sanitize"]
fn api_valgrind() {
	let api = api_host();
	let c = api_c_exe(api);
	let cpp = cpp_exe(&api.out.join("include"), &cpp_transcript(), 23, true);
	for (exe, cases) in [
		(&c, &["statuses", "threads", "outputs", "refs"][..]),
		(&cpp, &["futures", "lifetimes", "checks", "outputs"]),
	] {
		for case in std::iter::once(None).chain(cases.iter().copied().map(Some)) {
			let output = run(Command::new("valgrind")
				.args([
					"--quiet",
					"--error-exitcode=99",
					"--exit-on-first-error=yes",
					"--track-origins=yes",
					"--leak-check=full",
					"--errors-for-leak-kinds=definite,indirect",
				])
				.arg(exe)
				.args(case));
			if case.is_none() {
				assert_eq!(
					String::from_utf8_lossy(&output.stdout),
					native::transcript(),
					"{} under Valgrind differs from the native transcript",
					exe.display()
				);
			}
		}
	}
}

/// The api fixture's glue built, std included, under the `sanitizer`: its static library,
/// and what a program linking it links besides.
fn sanitized_glue(sanitizer: &str) -> (PathBuf, Vec<String>) {
	let dir = scratch().join("api").join(sanitizer);
	// On aarch64, the runtime's atomics call `__aarch64_*` helpers, which the instrumented
	// compiler_builtins would define and answer by reading a flag through a shadow check, before
	// the runtime has mapped its shadow: every run would crash in `__asan_init` or `__tsan_init`.
	// Without them the link takes the toolchain's own, which are not instrumented.
	let outline = if cfg!(target_arch = "aarch64") {
		" -Ctarget-feature=-outline-atomics"
	} else {
		""
	};
	let built = run(cargo()
		.args(["build", "--quiet", "--locked", "-Zbuild-std", "--target", host()])
		.args(["--features", "c"])
		.arg("--manifest-path")
		.arg(api_export().join("Cargo.toml"))
		.arg("--target-dir")
		.arg(dir.join("glue"))
		.env(
			"RUSTFLAGS",
			format!("-D warnings -Zsanitizer={sanitizer} --print=native-static-libs{outline}"),
		));
	let native = native_libs(&built);
	(dir.join("glue").join(host()).join("debug").join("libapi.a"), native)
}

/// Every report fails the run, rather than only those the sanitizer deems fatal.
const SANITIZER_ENV: [(&str, &str); 3] = [
	("ASAN_OPTIONS", "detect_leaks=1:abort_on_error=1"),
	("TSAN_OPTIONS", "halt_on_error=1"),
	("UBSAN_OPTIONS", "halt_on_error=1:print_stacktrace=1"),
];

/// Build the api fixture's glue under the `sanitizer`, and run the C and C++ scripts and
/// the protocol scripts' C driver against it, built by clang under the same one.
fn sanitized(sanitizer: &str) {
	let dir = scratch().join("api").join(sanitizer);
	let (lib, native) = sanitized_glue(sanitizer);
	let tests = manifest_dir().join("tests");
	// UndefinedBehaviorSanitizer rides with AddressSanitizer on the C and C++ side, whose
	// undefined behavior Rust's checks cannot see. `-fno-wrapv` overrides a hardened
	// compiler's, such as Nix's, which would define signed overflow and so hide it.
	let sanitize: &[&str] = match sanitizer {
		"address" => &[
			"-fsanitize=address,undefined",
			"-fno-sanitize-recover=all",
			"-fno-wrapv",
		],
		"thread" => &["-fsanitize=thread"],
		other => panic!("no C flags for the {other} sanitizer"),
	};
	// Each language's generated script, which its test includes.
	let scripts = [c_transcript(), cpp_transcript()];
	for (compiler, std, src, args) in [
		("clang", "-std=c11", "api.c", &["threads", "outputs"][..]),
		(
			"clang++",
			"-std=c++23",
			"api.cpp",
			&["futures", "lifetimes", "checks", "outputs"][..],
		),
	] {
		let exe = dir.join(src.replace('.', "-"));
		run(Command::new(compiler)
			.args([std, "-g", "-Wall", "-Wextra", "-Werror"])
			.args(sanitize)
			.arg("-I")
			.arg(api_export().join("include"))
			.args(
				scripts
					.iter()
					.flat_map(|dir| [std::ffi::OsStr::new("-I"), dir.as_os_str()]),
			)
			.arg(tests.join(src))
			.arg(&lib)
			.args(&native)
			.arg("-o")
			.arg(&exe));
		let output = run(Command::new(&exe).envs(SANITIZER_ENV));
		assert_eq!(
			String::from_utf8_lossy(&output.stdout),
			native::transcript(),
			"{src} under {sanitizer} differs from the native transcript"
		);
		for arg in args {
			run(Command::new(&exe).arg(arg).envs(SANITIZER_ENV));
		}
	}
	// The protocol scripts, whose steps on two threads free and drop what the other made.
	let exe = protocol_c(&dir.join("protocol"), sanitize, &lib, &native);
	protocol::check(
		&dir.join("protocol").join("scripts"),
		&protocol::scripts(0, PROTOCOL_SEEDS, 200, protocol::Profile::C),
		&[],
		|_| {
			let mut cmd = Command::new(&exe);
			cmd.envs(SANITIZER_ENV);
			cmd
		},
	);
}

/// The glue's `extern "C"` functions driven from Rust under Miri, by `tests/miri/api.rs`
/// and the protocol scripts' driver `tests/miri/protocol.rs`, mounted as test modules of a
/// copy of the export.
#[test]
#[ignore = "needs the nightly's miri: just ffi sanitize"]
fn api_miri() {
	let copy = scratch().join("api").join("miri");
	let _ = std::fs::remove_dir_all(&copy);
	std::fs::create_dir_all(copy.join("src")).unwrap();
	for file in ["Cargo.toml", "Cargo.lock", "build.rs"] {
		std::fs::copy(api_export().join(file), copy.join(file)).unwrap();
	}
	for file in ["lib.rs", "c.rs"] {
		std::fs::copy(api_export().join("src").join(file), copy.join("src").join(file)).unwrap();
	}
	let mut lib = std::fs::read_to_string(copy.join("src").join("lib.rs")).unwrap();
	for (module, file) in [("miri", "api.rs"), ("protocol", "protocol.rs")] {
		lib.push_str(&format!(
			"\n#[cfg(test)]\n#[path = {:?}]\nmod {module};\n",
			manifest_dir().join("tests").join("miri").join(file)
		));
	}
	std::fs::write(copy.join("src").join("lib.rs"), lib).unwrap();
	run(cargo()
		.args(["miri", "test", "--locked", "--lib", "--manifest-path"])
		.arg(copy.join("Cargo.toml"))
		.env("MIRIFLAGS", "-Zmiri-strict-provenance"));
}

/// The C++ header with exceptions and RTTI both enabled and disabled,
/// runs the same script, then checks its futures' semantics and who owns each handle.
#[test]
fn api_cpp() {
	let include = api_export().join("include");
	let generated = cpp_transcript();
	// Each build below is its own, so they run beside each other.
	let mut jobs: Vec<Box<dyn FnOnce() + Send + '_>> = Vec::new();
	for (standard, plain) in [(23, true), (23, false)] {
		let (include, generated) = (&include, &generated);
		jobs.push(Box::new(move || cpp_standard(include, generated, standard, plain)));
	}

	if !cfg!(target_env = "msvc") {
		// Only the diagnostic cases need the precompiled header.
		jobs.push(Box::new(|| cpp_strict(&include, &generated)));
	}
	if cfg!(target_os = "linux") {
		for plain in [true, false] {
			let (include, generated) = (&include, &generated);
			jobs.push(Box::new(move || cpp_floor(include, generated, plain)));
		}
	}

	// Each crate's header builds alone, needing only the headers it includes.
	let headers = std::fs::read_dir(include.join("api")).unwrap();
	let mut headers: Vec<String> = headers
		.map(|entry| entry.unwrap().file_name().into_string().unwrap())
		.collect();
	headers.sort();
	assert!(headers.len() > 2, "the api fixture has a header per crate: {headers:?}");
	for header in headers {
		let include = &include;
		jobs.push(Box::new(move || {
			let src = scratch().join("api").join(format!("alone-{header}.cpp"));
			// A crate header must also define the proxies its callers use.
			let read = if header == "api.hpp" {
				"std::uint32_t read_book(const api::Shelf &s) { return s.book(0)->pages(); }\n"
			} else {
				""
			};
			step::write(&src, format!("#include \"api/{header}\"\n{read}int main() {{}}\n"));
			let obj = src.with_extension("obj");
			Step {
				tests: &TESTS,
				stamp: &step::stamp(&obj),
				reads: &[&src, include],
				writes: &[&obj],
			}
			.compile(&mut cxx_command(&[include], 23, true, &src, &obj, None));
		}));
	}

	jobs.push(Box::new(|| cpp_contract(api_host())));
	step::parallel(jobs);
}

fn edge_export() -> &'static Path {
	static OUT: OnceLock<PathBuf> = OnceLock::new();
	TESTS.once(&OUT, "edge-export", || {
		let out = scratch().join("edge/out");
		export("edge", &out, &[], &[]);
		out
	})
}

/// Two exports in one translation unit share rust2-std: each header includes its own copy of
/// `rust2/std.h` and `rust2/std.hpp`, the same files, so each type is declared once and
/// C++'s `api::buf` is `edge::buf`, which one export returns and the other takes.
#[test]
fn two_exports_share_std() {
	let api = api_export().join("include");
	let edge = edge_export().join("include");
	let src = scratch().join("edge/both.cpp");
	let obj = scratch().join("edge/both.obj");
	step::write(
		&src,
		"#include \"api.hpp\"\n#include \"edge.hpp\"\n\n#include <type_traits>\n\n\
		inline bool both(const rs::static_str &s, const rs::static_bytes &b) {\n\
			(void)api::Name::borrowed(s); (void)api::Der::from_slice(b); return edge::intern(s, b);\n}\n\
		static_assert(std::is_same_v<api::buf, edge::buf>, \"one rs::buf\");\n\
		static_assert(std::is_same_v<api::str, edge::str>, \"one rs::str\");\n\
		static_assert(std::is_same_v<api::duration, edge::duration>, \"one rs::duration\");\n\
		static_assert(api::detail::thread::drains != edge::detail::thread::drains, \"each drains its own threads\");\n",
	);
	Step {
		tests: &TESTS,
		stamp: &step::stamp(&obj),
		reads: &[&src, &api, &edge],
		writes: &[&obj],
	}
	.compile(&mut cxx_command(&[&api, &edge], 23, true, &src, &obj, None));
}

/// `Rust2Std`'s raw entry points for bindings are `@unsafe`: a caller building with
/// `-strict-memory-safety` is warned at each, and once each is marked `unsafe`, at none.
#[test]
fn std_swift_unsafe_bridge() {
	swift_libs();
	let dir = scratch().join("std-swift-unsafe");
	std::fs::create_dir_all(&dir).unwrap();
	let source = |mark: &str| {
		format!(
			"import CRust2Std\nimport Rust2Std\n\n\
			public func bridge(_ bytes: Bytes, _ buf: std_buf, _ c: std_duration) -> Swift.Int {{\n\
			\tlet storage = {mark}bytes.unsafeStorage\n\
			\tlet owner = {mark}bytes.unsafeOwner\n\
			\tlet shared = {mark}storage.withUnsafeBytes {{ {mark}owner?.unsafeShare($0) }}\n\
			\tlet made = {mark}_BufOwner(unsafeBuf: buf)\n\
			\tlet one = {mark}NonZero(unsafeUnchecked: 1 as Swift.UInt8)\n\
			\tlet duration = {mark}RustDuration(unsafeC: c)\n\
			\treturn ({mark}shared?.len ?? 0) + Bytes(owner: made).count + Swift.Int(one.value) + Swift.Int(duration.secs)\n}}\n"
		)
	};
	let typecheck = |name: &str, mark: &str| {
		let file = dir.join(name);
		step::write(&file, source(mark));
		let mut cmd = swiftc(&std_swift_dir(), 13);
		cmd.args([
			"-swift-version",
			"6",
			"-parse-as-library",
			"-strict-memory-safety",
			"-typecheck",
		])
		.arg("-I")
		.arg(manifest_dir().join("target").join("swift-std-c"))
		.arg(&file);
		cmd
	};
	let mut cmd = typecheck("unmarked.swift", "");
	let output = output(&mut cmd);
	assert!(!output.status.success(), "{cmd:?} let the unmarked bridge pass");
	let stderr = String::from_utf8_lossy(&output.stderr);
	for entry in [
		"unsafeStorage",
		"unsafeOwner",
		"unsafeShare",
		"init(unsafeBuf:)",
		"init(unsafeUnchecked:)",
		"init(unsafeC:)",
	] {
		assert!(
			stderr
				.lines()
				.any(|line| line.contains("unsafe") && line.contains(&format!("'{entry}"))),
			"-strict-memory-safety let {entry} pass unmarked:\n{stderr}"
		);
	}
	run(&mut typecheck("marked.swift", "unsafe "));
}

/// The forms the generated Swift and moq's caller take around two compiler crashes, each
/// built as the nightly job that crashed builds it.
#[test]
fn swift_crashes() {
	swift_libs();
	let dir = scratch().join("swift-crashes");
	std::fs::create_dir_all(&dir).unwrap();
	for (file, macos, args) in [
		("swift_async_crash.swift", 13, ["-swift-version", "6", "-O"].as_slice()),
		("swift_catch_crash.swift", 15, &[]),
	] {
		run(swiftc(&std_swift_dir(), macos)
			.args(args)
			.args(["-parse-as-library", "-module-name", "Crash", "-c"])
			.arg(manifest_dir().join("tests").join(file))
			.arg("-o")
			.arg(dir.join(file).with_extension("o")));
	}
}

/// Two exports' Swift modules in one program share rust2-std's: each imports and re-exports
/// `Rust2Std`, so `Api.Bytes` is `Edge.Bytes`, and each header's `rust2/std.h` is the one in
/// std.h's clang module, `CRust2Std`, as SwiftPM's search path for the std package finds it.
#[test]
fn two_exports_share_std_swift() {
	let SwiftApi { swiftmodule, .. } = swift_api();
	let out = edge_export();
	// Without its own copy, Edge's header finds the api export's, whose module map holds it,
	// as an export's package finds the one std package's. Staged apart from the export, which
	// its step would otherwise find changed and run again.
	let staged = scratch().join("edge").join("std-swift-staged");
	for part in ["swift", "include"] {
		step::mirror(&out.join(part), &staged.join(part));
	}
	step::remove(&staged.join("include").join("rust2"));
	let dir = staged.join("build");
	std::fs::create_dir_all(&dir).unwrap();
	let module = staged.join("swift");
	let std_include = api_export().join("include");
	// Optimized, as SwiftPM builds a release: only then does LLVM split its async functions.
	run(swiftc(&module, 13)
		.args(["-O", "-swift-version", "6", "-parse-as-library"])
		.args(["-module-name", "Edge", "-I"])
		.arg(std_include.join("rust2"))
		.arg("-Xcc")
		.arg(format!("-I{}", std_include.display()))
		.args(["-emit-module", "-emit-module-path"])
		.arg(dir.join("Edge.swiftmodule"))
		.args(["-emit-library", "-static", "-o"])
		.arg(dir.join("libEdge.a"))
		.arg(module.join("edge.swift")));
	let main = dir.join("main.swift");
	step::write(
		&main,
		"import Api\nimport Edge\n\nlet bytes: Edge.Bytes = Api.Bytes([1, 2, 3])\nlet duration: Api.RustDuration = Edge.RustDuration.seconds(1)\nlet text = Api.StaticStr(\"x\")\nlet data = Edge.StaticBytes([1 as UInt8])\nlet _ = Api.Name.borrowed(text)\nlet _ = Api.Der.fromSlice(data)\nlet _ = Edge.intern(text, data)\n",
	);
	run(swiftc(&api_export().join("swift"), 13)
		.args(["-swift-version", "6", "-typecheck", "-I"])
		.arg(swiftmodule.parent().unwrap())
		.arg("-I")
		.arg(&dir)
		.arg("-I")
		.arg(&module)
		.arg("-Xcc")
		.arg(format!("-I{}", std_include.display()))
		.arg(&main));
}

/// Two exports' Kotlin in one JVM share the `rust2.std` package, which each writes alike:
/// one export takes the `Bytes` the other lent, reading them through the library that made
/// them, and returns them lent by its own. Each library frees the bytes it lent, though the
/// second library to load registered the `Bytes` natives last: the first lends 66 MiB, past
/// its 64 MiB budget, one MiB at a time, each freed before the next and lent, not copied, as
/// only its own frees take bytes off its budget, and the second still lends after them all.
/// They share its borrow types too, each borrow copied, closed, and drained through the library
/// that made it, whichever loaded last, and refused by the other's calls.
#[test]
fn two_exports_share_kotlin_std() {
	let api = api_export();
	let twin = package("twin", &[("src/lib.rs", TWIN_RUST)]);
	let out = scratch_export(&twin, &[], &[]);
	let glue = twin.join("glue");
	run(cargo()
		.args([
			"build",
			"--quiet",
			"--locked",
			"--features",
			"kotlin",
			"--manifest-path",
		])
		.arg(out.join("Cargo.toml"))
		.arg("--target-dir")
		.arg(&glue)
		.env("RUSTFLAGS", "-D warnings"));
	let std = |out: &Path| {
		let dir = out.join("kotlin").join("rust2").join("std");
		let mut files: Vec<_> = std::fs::read_dir(&dir)
			.unwrap()
			.map(|entry| {
				let path = entry.unwrap().path();
				(path.file_name().unwrap().to_owned(), std::fs::read(&path).unwrap())
			})
			.collect();
		files.sort();
		files
	};
	assert_eq!(std(api), std(&out), "the two exports write other rust2.std packages");
	let dir = scratch().join("twin").join("kotlin");
	let main = dir.join("main.kt");
	let borrows = dir.join("borrows.kt");
	step::write(&main, TWIN_KOTLIN);
	step::write(&borrows, TWIN_BORROWS);
	let classes = dir.join("classes");
	let jar = PathBuf::from(coroutines());
	// Compile the second export against the same API and rust2.std classes the script uses.
	let api_classes = kotlin_classes();
	let source = out.join("kotlin/twin.kt");
	Step {
		tests: &TESTS,
		stamp: &step::stamp(&classes),
		reads: &[api_classes, &jar, &source, &main, &borrows],
		writes: &[&classes],
	}
	.compile(
		kotlin_tool("kotlinc")
			.args(["-Werror", "-cp"])
			.arg(std::env::join_paths([api_classes, &jar]).unwrap())
			.arg(&source)
			.arg(&main)
			.arg(&borrows)
			.arg("-d")
			.arg(&classes),
	);
	let libs = std::env::join_paths([api_host().lib.as_path(), &glue.join("debug")]).unwrap();
	for program in ["caller.MainKt", "caller.BorrowsKt"] {
		run(kotlin_run()
			.arg("-J-Xcheck:jni")
			.arg(format!("-Djava.library.path={}", libs.to_string_lossy()))
			.arg("-cp")
			.arg(std::env::join_paths([classes.as_path(), api_classes, &jar]).unwrap())
			.arg(program));
	}
}

/// [`two_exports_share_kotlin_std`]'s second export, whose `Label` and `first_word` are named
/// as the api fixture's.
const TWIN_RUST: &str = r#"use std::cell::Cell;
use std::rc::Rc;

pub fn intern(text: &'static str, bytes: &'static [u8]) -> bool {
	text.as_bytes() == bytes
}

/// The bytes given, returned.
pub fn echo(bytes: Vec<u8>) -> Vec<u8> {
	bytes
}

/// `len` bytes of `byte`.
pub fn fill(byte: u8, len: u32) -> Vec<u8> {
	vec![byte; len as usize]
}

/// The first word of `text`, lent from it.
pub fn first_word(text: &str) -> &str {
	text.split(' ').next().unwrap_or_default()
}

/// How many bytes `bytes` are.
pub fn count(bytes: &[u8]) -> u32 {
	bytes.len() as u32
}

/// A record laid out apart from the api fixture's of its name.
pub struct Label {
	pub id: u64,
	pub name: String,
}

/// The label's name, lent from it.
pub fn label_name(label: &Label) -> &str {
	&label.name
}

/// A totally ordered object.
#[derive(Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Rank(String);

impl Rank {
	pub fn new(name: String) -> Self {
		Self(name)
	}

	/// This rank, lent.
	pub fn lent(&self) -> &Self {
		self
	}

	/// This rank, lent exclusively.
	pub fn lent_mut(&mut self) -> &mut Self {
		self
	}

	/// How many bytes name it.
	pub fn len(&self) -> usize {
		self.0.len()
	}

	pub fn is_empty(&self) -> bool {
		self.0.is_empty()
	}
}

/// A partially ordered object.
#[derive(PartialEq, PartialOrd)]
pub struct Weight(f64);

impl Weight {
	pub fn new(grams: f64) -> Self {
		Self(grams)
	}

	/// This weight, lent.
	pub fn lent(&self) -> &Self {
		self
	}
}

/// What calls back as it drops.
pub struct Fuse(Box<dyn Fn() -> char + Send + Sync>);

impl Fuse {
	pub fn new(lit: impl Fn() -> char + Send + Sync + 'static) -> Self {
		Self(Box::new(lit))
	}
}

impl Drop for Fuse {
	fn drop(&mut self) {
		(self.0)();
	}
}

/// A pad which stays on its thread.
pub struct Pad(Rc<Cell<u32>>);

impl Pad {
	pub fn new() -> Self {
		Self(Rc::new(Cell::new(0)))
	}

	/// A leaf borrowing the pad until it drops.
	pub fn leaf(&mut self) -> Leaf<'_> {
		Leaf(&self.0)
	}
}

impl Default for Pad {
	fn default() -> Self {
		Self::new()
	}
}

/// A leaf of a pad, which stays on its thread too.
pub struct Leaf<'a>(&'a Rc<Cell<u32>>);

impl Leaf<'_> {
	/// Count once.
	pub fn turn(&self) -> u32 {
		self.0.set(self.0.get() + 1);
		self.0.get()
	}
}
"#;

/// [`two_exports_share_kotlin_std`]'s program of borrows, which loads the twin first.
const TWIN_BORROWS: &str = r#"package caller

import api.asRef as apiRef
import java.util.concurrent.atomic.AtomicReference
import kotlin.concurrent.thread
import rust2.std.*
import twin.asRef as twinRef

fun thrown(block: () -> Unit): Throwable? = runCatching(block).exceptionOrNull()

fun refused(what: String, block: () -> Unit) {
	val e = thrown(block)
	check(e is ClassCastException && e.message == "a borrow another export's library made", "$what is refused: $e")
}

fun main() {
	val text = Str("one two").twinRef()
	val word: BorrowedStr = twin.firstWord(text)
	val pad = twin.Pad.new()
	val leaf = pad.leaf()
	check(leaf.turn() == 1u, "a leaf counts")
	// The api fixture's library loads now, after every value of the twin's above.
	val other = Str("one three").apiRef()
	val words: List<BorrowedStr> = listOf(word, api.firstWord(other))
	check(words[0] == words[1] && words.toSet().size == 1, "borrows of two exports share a type, each copied by its own library")
	check(Bytes(byteArrayOf(1)).twinRef() == Bytes(byteArrayOf(1)).apiRef(), "borrowed bytes compare across exports")

	refused("the twin's text, by the api fixture,") { api.firstWord(word) }
	refused("the api fixture's text, by the twin,") { twin.firstWord(other) }
	refused("the api fixture's bytes, as a view,") { twin.count(Bytes(byteArrayOf(1)).apiRef()) }
	check(twin.count(Bytes(byteArrayOf(1)).twinRef()) == 1u, "the twin's own bytes pass as a view")
	val label = api.Label(Str("red"), null, null).apiRef()
	@Suppress("UNCHECKED_CAST")
	refused("a record of one name, through a cast,") { twin.labelName(label as Ref<twin.Label>) }

	// Closed through the twin, whose borrow table alone ends what it lent.
	text.close()
	check(thrown { word.copy() } is IllegalStateException, "a closed value ends what the twin lent")
	check(words[1].copy() == Str("one"), "and nothing the api fixture did")

	// A leaf another thread closes drops on this one, whose drain, in the twin, ends its borrow
	// of the pad as the pad's close is refused.
	check(thrown { pad.close() } is IllegalStateException, "a pad a leaf borrows refuses its close")
	thread { leaf.close() }.join()
	pad.close()
	check(thrown { pad.leaf() }?.message == "Pad is closed", "a close drains its own library's drops and tries again")

	val low = twin.Rank.new(Str("a"))
	val high = twin.Rank.new(Str("b"))
	val held = twin.Rank.new(Str("c"))
	val exclusive = held.lentMut()
	for ((a, b, c) in listOf(listOf(low, high, exclusive), listOf(low.lent(), high.lent(), exclusive), listOf(low, high.lent(), exclusive), listOf(low.lent(), high, exclusive))) {
		check(a < b && b > a && b < c && c > a && a.compareTo(low) == 0 && low.compareTo(a) == 0, "a rank orders with its borrows, either way")
		check(a.partialCompareTo(b) == -1 && b.partialCompareTo(a) == 1 && c.partialCompareTo(b) == 1, "partially too")
		check(a == low && low == a && a.hashCode() == low.hashCode() && a != b, "a rank equals its borrows, either way")
	}
	check(listOf(high, low).sorted() == listOf(low, high) && maxOf(low, high) == high, "ranks sort")
	check(held > low && thrown { exclusive > low } is IllegalStateException, "a comparison of the lender ends its exclusive borrow")
	check(low.lent().len() == USize(1uL), "a borrow returns a value class")
	val grams = twin.Weight.new(1.0)
	val none = twin.Weight.new(Double.NaN)
	check(grams.partialCompareTo(none.lent()) == null && none.lent().partialCompareTo(grams) == null, "an unordered borrow is null either way")
	check(grams.partialCompareTo(grams.lent()) == 0 && grams.lent().partialCompareTo(twin.Weight.new(2.0)) == -1, "a partial order needs no Ord")

	// The exports share one cleaner, which outlives a drop the twin's throws on it.
	val threw = AtomicReference<Throwable>()
	Thread.setDefaultUncaughtExceptionHandler { _, e -> threw.set(e) }
	lapse()
	until("the GC frees the fuse, whose drop throws") { threw.get() != null }
	check(threw.get() is IllegalArgumentException, "what a drop threw is uncaught: ${threw.get()}")
	val before = api.dropped()
	check(api.tokenBytes(1u, 4096u).size == 4096, "the api fixture lends 4 KiB")
	until("the GC frees the api fixture's bytes after") { api.dropped() > before }
}

// Leave a fuse unreached, and push it out of this thread's nursery.
fun lapse() {
	twin.Fuse.new { Scalar(0xD800) }
	repeat(64) { twin.Weight.new(0.0) }
}

fun until(what: String, done: () -> Boolean) {
	val deadline = System.nanoTime() + 10_000_000_000L
	while (!done()) {
		check(System.nanoTime() < deadline, what)
		Runtime.getRuntime().gc()
		Thread.sleep(1)
	}
}
"#;

/// [`two_exports_share_kotlin_std`]'s program.
const TWIN_KOTLIN: &str = r#"@file:OptIn(rust2.std.RuntimeApi::class)

package caller

import rust2.std.Bytes

fun check(ok: Boolean, what: String) {
	if (!ok) throw IllegalStateException(what)
}

// Bytes Rust lent, not copied, which only bytes past 1 KiB are.
fun lent(bytes: Bytes): Boolean = bytes.owner != 0L && bytes.owner != Bytes.DIRECT

// Wait until the GC frees the api fixture's bytes, its drops reaching [n].
fun collected(n: UInt, what: String) {
	val deadline = System.nanoTime() + 10_000_000_000L
	while (api.dropped() < n) {
		check(System.nanoTime() < deadline, what)
		Runtime.getRuntime().gc()
		Thread.sleep(1)
	}
	check(api.dropped() == n, what)
}

// A MiB the api fixture's library lends, checked lent and read, none left reachable.
fun lendOnce(round: Int) {
	val bytes = api.tokenBytes(9u, (1 shl 20).toUInt())
	check(lent(bytes), "the api fixture's library lends its MiB $round, freed or not")
	check(bytes[(1 shl 20) - 1] == 9.toByte(), "a MiB the api fixture lent reads through the twin's natives")
}

fun shared() {
	val made = api.tokenBytes(7u, 4096u)
	check(lent(made), "the api fixture lends 4 KiB")
	val echoed = twin.echo(made)
	check(lent(echoed), "the twin lends back what it took")
	check(echoed == made && echoed[4095] == 7.toByte(), "the twin takes the api fixture's bytes")
	check(api.prefixed(echoed, null) == made, "the api fixture takes the twin's bytes")
}

fun main() {
	// The api fixture's library loads first, so the twin's registers the Bytes natives last.
	val before = api.dropped()
	check(twin.fill(1u, 0u).size == 0, "the twin loads")
	val text = rust2.std.StaticStr("abc")
	val bytes = rust2.std.StaticBytes("abc".encodeToByteArray())
	check(api.internedName(text).toString() == "abc", "api reads shared text")
	api.Der.fromSlice(bytes).use { check(it.bytes().toByteArray().decodeToString() == "abc", "api reads shared bytes") }
	check(twin.intern(text, bytes), "the twin interns both snapshots")
	shared()
	collected(before + 1u, "the GC frees the bytes the two exports shared")
	for (round in 1..66) {
		lendOnce(round)
		collected(before + 1u + round.toUInt(), "the GC frees the MiB $round the api fixture lent")
	}
	val filled = twin.fill(3u, 2048u)
	check(lent(filled) && filled[2047] == 3.toByte(), "the twin still lends once the api fixture's bytes are freed")
}
"#;

/// Compile the transcript while Cargo builds the host library. Only the link needs it.
fn cpp_exe(include: &Path, generated: &Path, standard: u8, plain: bool) -> PathBuf {
	let exe = scratch()
		.join("api")
		.join(format!("api-c++{standard}-{plain}{EXE_SUFFIX}"));
	let obj = exe.with_extension("obj");
	let src = manifest_dir().join("tests").join("api.cpp");
	Step {
		tests: &TESTS,
		stamp: &step::stamp(&obj),
		reads: &[&src, include, generated],
		writes: &[&obj],
	}
	.compile(&mut cxx_command(
		&[include, generated],
		standard,
		plain,
		&src,
		&obj,
		None,
	));

	let api = api_host();
	let mut cmd = step::cxx().unwrap();
	if cfg!(target_env = "msvc") {
		let mut out = OsString::from("-Fe");
		out.push(&exe);
		cmd.arg("-nologo").arg(&obj).arg(out).arg("-link");
	} else {
		cmd.arg(&obj).arg("-o").arg(&exe);
	}
	Step {
		tests: &TESTS,
		stamp: &step::stamp(&exe),
		reads: &[&obj, &api.staticlib],
		writes: &[&exe],
	}
	.compile(cmd.arg(&api.staticlib).args(&api.native));
	exe
}

/// `tests/api.cpp` at C++`standard`, with exceptions and RTTI off if `plain`: its transcript
/// matches the native one, and each broken contract aborts with its message.
fn cpp_standard(include: &Path, generated: &Path, standard: u8, plain: bool) {
	let exe = cpp_exe(include, generated, standard, plain);
	let cpp = native_case(&exe, None, true);
	assert_eq!(
		String::from_utf8_lossy(&cpp.stdout),
		native::transcript(),
		"the C++{standard} transcript differs from the native one"
	);
	native_case(&exe, Some("futures"), true);
	let outputs = native_case(&exe, Some("outputs"), true);
	assert_eq!(
		printed(&outputs),
		native::outputs(),
		"the C++{standard} outputs differ from the native ones"
	);
	// Without exceptions, it prints all but what an input's exception reaches, which ends it.
	let payloads = native_case(&exe, Some("payloads"), true);
	let payloads = String::from_utf8_lossy(&payloads.stdout);
	match plain {
		true => assert!(
			native::payloads().starts_with(&*payloads)
				&& native::payloads()[payloads.len()..].starts_with("drop failed\n"),
			"the C++{standard} payloads differ from the native ones:\n{payloads}"
		),
		false => assert_eq!(
			payloads,
			native::payloads(),
			"the C++{standard} payloads differ from the native ones"
		),
	}
	// Each allocation of a call that is not `async` fails before Rust starts it.
	if !plain {
		native_case(&exe, Some("eager"), true);
	}
	native_case(&exe, Some("lifetimes"), true);
	native_case(&exe, Some("checks"), true);
	let rehomed = native_case(&exe, Some("rehomed"), true);
	assert_eq!(String::from_utf8_lossy(&rehomed.stdout), "scaled by 7\n");
	for (case, message) in [
		("moved", "Counter::get: a handle's value was moved out"),
		("moved from", "api_Counter_get_ref: a handle is null"),
		("moved mutable proxy", "use of moved ref_mut"),
		("moved mutable argument", "use of moved ref_mut"),
		("moved mutable reborrow", "use of moved ref_mut"),
		("shared moved from", "api_Gauge_into_level: a handle is null"),
		("payload moved from", "api_awaited_poll: a future is null"),
		("shared moved out", "Gauge::into_level: a handle's value was moved out"),
		("lent copied", "a lent object was copied past its call"),
		("value", "value() of a result that holds an error"),
		("deref", "value() of a result that holds an error"),
		("error", "error() of a result that holds a value"),
		(
			"finished",
			"api_Channel_recv_poll: a future is polled after it finished",
		),
		(
			"lent moved",
			"Counter::into_label: a handle a call lent is borrowed exclusively or moved out, or a shared borrow is used as a &mut one",
		),
		("lent kept", "a lent object was moved out of"),
		("overread", "api_tail: a reader read more than it was asked"),
		("null view", "a view of null bytes has a length"),
		("outlived", outlived!("Meter::count")),
		("owner destroyed", outlived!("Counter")),
		("value destroyed", outlived!("str")),
		("value mutated", outlived!("Point")),
		("bytes mutated", outlived!("slice_u8")),
		("parent mutated", outlived!("Counter")),
		(
			"lent ledger",
			"Ledger::published: a handle is borrowed exclusively by the value Ledger::edit returned",
		),
	] {
		let output = native_case(&exe, Some(case), false);
		failed(&output, &format!("C++{standard} {case}"));
		let stderr = String::from_utf8_lossy(&output.stderr);
		assert!(stderr.contains(message), "C++{standard} {case} printed {stderr}");
	}
}

/// A C++ program whose header names another contract or std ABI than its library's aborts
/// at load, non-dumpable from a constructor that runs before the header's check, as `broken`
/// is.
fn cpp_contract(api: &HostGlue) {
	for (name, header, message) in [
		(
			"contract",
			"#undef API_CONTRACT\n#define API_CONTRACT ((uint64_t)0)",
			"api/rt.hpp and the library are from different builds",
		),
		(
			"std-abi",
			"#undef API_STD_ABI\n#define API_STD_ABI ((uint32_t)0)",
			"api/rt.hpp and the library use different std ABIs",
		),
	] {
		let mismatched = scratch().join("api").join(format!("{name}.cpp"));
		step::write(
			&mismatched,
			format!(
				r#"#ifdef __linux__
#include <cstdio>
#include <cstdlib>
#include <sys/prctl.h>
__attribute__((constructor(101))) static void nodump() {{
	if (prctl(PR_SET_DUMPABLE, 0, 0, 0, 0) != 0) {{
		std::perror("prctl");
		std::_Exit(1);
	}}
}}
#endif
#include "api.h"
{header}
#include "api.hpp"
int main() {{}}
"#
			),
		);
		let exe = scratch().join("api").join(format!("{name}{EXE_SUFFIX}"));
		cxx(&api.link(), 23, false, &mismatched, &exe);
		let output = native_case(&exe, None, false);
		failed(&output, &format!("a mismatched {name}"));
		let stderr = String::from_utf8_lossy(&output.stderr);
		assert!(stderr.contains(message), "a mismatched {name} printed {stderr}");
	}
}

/// The whole script compiles with GCC 13, the oldest GCC the C++ header supports and Ubuntu
/// 24.04's default, which the dev shell's `RUST2_GCC13` names. The other builds run it.
fn cpp_floor(include: &Path, generated: &Path, plain: bool) {
	let gcc = std::env::var_os("RUST2_GCC13").expect("RUST2_GCC13 names GCC 13's g++: run this in the dev shell");
	let src = manifest_dir().join("tests").join("api.cpp");
	let obj = scratch().join("api").join(format!("api-gcc13-{plain}.o"));
	Step {
		tests: &TESTS,
		stamp: &step::stamp(&obj),
		reads: &[&src, include, generated],
		writes: &[&obj],
	}
	.compile(&mut cxx_command_with(
		Command::new(gcc),
		&[include, generated],
		23,
		plain,
		&src,
		&obj,
		None,
	));
}

/// Clang's ownership, must-use, and reserved-name checks: the whole script builds clean
/// under them, so neither header declares a name C or C++ reserves, and each case of
/// `tests/api_strict.cpp` fails with its diagnostic. The dev shell's Clang 23,
/// `RUST2_CLANG`, adds `-Wlifetime-safety`; Linux, where the merge gate runs, requires it,
/// and elsewhere without it, as on the nightly's Apple Clang leg, the platform's `clang++`
/// runs every check but that one.
fn cpp_strict(include: &Path, generated: &Path) {
	let clang23 = std::env::var_os("RUST2_CLANG");
	assert!(
		clang23.is_some() || !cfg!(target_os = "linux"),
		"RUST2_CLANG names Clang 23's clang++: run this in the dev shell"
	);
	let lifetimes = clang23.is_some();
	let compiler = clang23.unwrap_or_else(|| "clang++".into());
	let tests = manifest_dir().join("tests");
	let dir = scratch().join("api").join("strict");
	std::fs::create_dir_all(&dir).unwrap();
	let clang = || {
		let mut cmd = Command::new(&compiler);
		cmd.args([
			"-std=c++23",
			"-Wconsumed",
			"-Wdangling",
			"-Wreserved-identifier",
			"-Werror",
		]);
		if lifetimes {
			cmd.arg("-Wlifetime-safety");
		}
		cmd.arg("-I").arg(include);
		cmd
	};
	let mut jobs: Vec<Box<dyn FnOnce() + Send + '_>> = Vec::new();
	// Parse the same headers once for all the independent diagnostic cases.
	// Step keys their contents, so touching a header must not invalidate the PCH.
	let pch = dir.join("api.pch");
	Step {
		tests: &TESTS,
		stamp: &step::stamp(&pch),
		reads: &[include],
		writes: &[&pch],
	}
	.run(
		clang()
			.args(["-c", "-x", "c++-header", "-Xclang", "-fno-pch-timestamp"])
			.arg(include.join("api.hpp"))
			.arg("-o")
			.arg(&pch),
	);
	let src = tests.join("api.cpp");
	let api_dir = dir.clone();
	let mut cmd = clang();
	jobs.push(Box::new(move || {
		let object = api_dir.join("api.o");
		Step {
			tests: &TESTS,
			stamp: &api_dir.join("api.stamp"),
			reads: &[&src, include, generated],
			writes: &[&object],
		}
		.compile(cmd.arg("-c").arg("-I").arg(generated).arg(&src).arg("-o").arg(&object));
	}));
	let src = tests.join("api_strict.cpp");
	let mut compile = |case: u8, message: Option<&'static str>| {
		let (src, pch, dir) = (src.clone(), pch.clone(), dir.clone());
		let mut cmd = clang();
		jobs.push(Box::new(move || {
			cmd.args(["-c", "-include-pch"])
				.arg(&pch)
				.arg(format!("-DCASE={case}"))
				.arg(&src)
				.arg("-o")
				.arg(dir.join(format!("api_strict-{case}.o")));
			let step = Step {
				tests: &TESTS,
				stamp: &dir.join(format!("api_strict-{case}.stamp")),
				reads: &[&src, &pch],
				writes: &[],
			};
			if let Some(message) = message {
				let output = step.output(&mut cmd);
				assert!(!output.status.success(), "case {case} built");
				let stderr = String::from_utf8_lossy(&output.stderr);
				assert!(stderr.contains(message), "case {case} printed {stderr}");
			} else {
				step.run(&mut cmd);
			}
		}));
	};
	compile(0, None);
	for (case, message) in [
		(
			1,
			"invalid invocation of method 'get' on object 'c' while it is in the 'consumed' state",
		),
		(
			2,
			"invalid invocation of method 'get' on object 'c' while it is in the 'consumed' state",
		),
		(
			3,
			"invalid invocation of method 'into_level' on a temporary object while it is in the 'consumed' state",
		),
		(
			4,
			"invalid invocation of method 'into_level' on a temporary object while it is in the 'consumed' state",
		),
		(5, "'this' argument to member function 'into_label' is an lvalue"),
		(6, "no matching member function for call to 'emplace'"),
		(7, "temporary whose address is used as value of local variable 'name'"),
		(13, "temporary whose address is used as value of local variable 'loan'"),
		(8, "no viable conversion from 'texts'"),
		(
			9,
			"no viable conversion from 'std::vector<std::tuple<api::str, api::Counter>>'",
		),
		(
			10,
			"ignoring return value of type 'task' declared with 'nodiscard' attribute",
		),
		(11, "ignoring return value of type 'result<"),
		(14, "ignoring return value of type 'result<"),
		(12, "local variable 'bytes' does not live long enough"),
		(15, "is not a constant expression"),
		(16, "is not a constant expression"),
		(17, "is not a constant expression"),
		(18, "is not a constant expression"),
		(19, "is not a constant expression"),
		(20, "is not a constant expression"),
		(21, "is not a constant expression"),
		(22, "no viable conversion from 'std::string'"),
	] {
		if case == 12 && !lifetimes {
			continue;
		}
		compile(case, Some(message));
	}
	step::parallel(jobs);
}

/// What a program links of an export: its headers, its static library, and what that
/// links besides.
struct Link<'a> {
	include: PathBuf,
	staticlib: PathBuf,
	native: &'a [String],
}

impl HostGlue {
	fn link(&self) -> Link<'_> {
		Link {
			include: self.out.join("include"),
			staticlib: self.staticlib.clone(),
			native: &self.native,
		}
	}
}

/// Build the C++ `src` against the `link`ed library into `exe`, at C++`standard`, with
/// exceptions and RTTI off if `plain`, and warnings as errors: by `CXX` or the platform's
/// compiler, given MSVC's flags where the target is MSVC's.
fn cxx(link: &Link, standard: u8, plain: bool, src: &Path, exe: &Path) {
	let step = Step {
		tests: &crate::TESTS,
		stamp: &step::stamp(exe),
		reads: &[src, &link.include, &link.staticlib],
		writes: &[exe],
	};
	step.compile(&mut cxx_command(&[], standard, plain, src, exe, Some(link)));
}

/// Compile `src` to an object or, with `link`, build the executable in one command.
fn cxx_command(
	extra_includes: &[&Path],
	standard: u8,
	plain: bool,
	src: &Path,
	exe: &Path,
	link: Option<&Link>,
) -> Command {
	cxx_command_with(step::cxx().unwrap(), extra_includes, standard, plain, src, exe, link)
}

/// `cxx_command` by the compiler `cmd` runs.
fn cxx_command_with(
	mut cmd: Command,
	extra_includes: &[&Path],
	standard: u8,
	plain: bool,
	src: &Path,
	exe: &Path,
	link: Option<&Link>,
) -> Command {
	let headers = || {
		link.into_iter()
			.map(|l| l.include.as_path())
			.chain(extra_includes.iter().copied())
	};
	if cfg!(target_env = "msvc") {
		// MSVC's C++23 is `c++latest`; its objects go beside `exe`.
		let standard = match standard {
			23 => "c++latest".to_string(),
			n => format!("c++{n}"),
		};
		cmd.args([
			"-nologo",
			&format!("-std:{standard}"),
			"-permissive-",
			"-W4",
			"-WX",
			"-MD",
		]);
		cmd.args(match plain {
			true => &["-EHs-c-", "-D_HAS_EXCEPTIONS=0", "-GR-"][..],
			false => &["-EHsc", "-GR"],
		});
		let mut obj = OsString::from("-Fo");
		obj.push(exe.with_extension("obj"));
		for header in headers() {
			cmd.arg("-I").arg(header);
		}
		cmd.arg(src).arg(obj);
		let Some(link) = link else {
			cmd.arg("-c");
			return cmd;
		};
		let mut out = OsString::from("-Fe");
		out.push(exe);
		cmd.arg(out);
		cmd.arg("-link").arg(&link.staticlib).args(link.native);
		return cmd;
	}
	cmd.arg(format!("-std=c++{standard}"));
	if plain {
		cmd.args(["-fno-exceptions", "-fno-rtti"]);
	}
	// -Wshadow stands in for MSVC's warnings that a name hides another, and
	// -Wmismatched-tags for C4099, a class declared `struct` or a struct `class`.
	cmd.args([
		"-pedantic",
		"-Wall",
		"-Wextra",
		"-Wshadow",
		"-Wmismatched-tags",
		"-Werror",
	]);
	for header in headers() {
		cmd.arg("-I").arg(header);
	}
	cmd.arg(src);
	if let Some(link) = link {
		cmd.arg(&link.staticlib).args(link.native);
	} else {
		cmd.arg("-c");
	}
	cmd.arg("-o").arg(exe);
	cmd
}

/// Random sequences of the ownership protocol's steps through the C++ header, by
/// `tests/protocol.cpp`, each matching what the model says each step returns: never a
/// failed check, which aborts in C++.
#[test]
fn api_cpp_protocol() {
	cpp_protocol(&protocol::scripts(
		0,
		PROTOCOL_SEEDS,
		PROTOCOL_STEPS,
		protocol::Profile::CPP,
	));
}

/// Longer protocol scripts through the C++ header, as the nightly runs them.
#[test]
#[ignore = "slow: just ffi protocol"]
fn api_cpp_protocol_nightly() {
	cpp_protocol(&protocol::scripts(PROTOCOL_SEEDS, 5000, 400, protocol::Profile::CPP));
}

fn cpp_protocol(scripts: &[protocol::Script]) {
	let api = api_host();
	let dir = scratch().join("api").join("protocol-cpp");
	std::fs::create_dir_all(&dir).unwrap();
	let exe = dir.join(format!("protocol{EXE_SUFFIX}"));
	cxx(
		&api.link(),
		23,
		true,
		&manifest_dir().join("tests").join("protocol.cpp"),
		&exe,
	);
	protocol::check_all(&dir.join("scripts"), scripts, &[], || Command::new(&exe));
}

/// The generated Kotlin, compiled with `tests/api.kt` against the library's JNI
/// functions, runs its script on the JVM and refuses a library of another contract.
#[test]
fn api_kotlin() {
	// The script and protocol read the compiled classes in their own JVMs.
	// Only the bundled caller needs to wait for compression.
	std::thread::scope(|scope| {
		let packed = scope.spawn(packed_library);
		let classes = kotlin_classes();
		let api = api_host();
		scope.spawn(move || kotlin_script(api, classes));
		kotlin_callers(api, classes, &packed.join().unwrap());
	});
}

fn kotlin_script(api: &HostGlue, classes: &Path) {
	// Each run replays while what the JVM loads of the binding is unchanged.
	let reads = kotlin_reads(&api.lib, classes);
	let reads = reads.each_ref().map(PathBuf::as_path);
	kotlin(
		native::transcript(),
		&[
			// Each output `within` and its kin hand back, as native Rust prints it but for the
			// drops, which a lambda that returned or never started cannot print.
			("payloads", &undropped(native::payloads())),
			("outputs", native::outputs()),
			("returns", native::returns()),
		],
		&|args| kotlin_vm(&api.lib, &[classes], args),
		&|cmd, case, success| replayed(&format!("kotlin/{case}"), &reads, cmd, success, true),
	);
	// The protocol scripts, through `tests/protocol.kt`, compiled with the rest.
	protocol::check_all(
		&scratch().join("api").join("protocol").join("kotlin"),
		&protocol::scripts(0, KOTLIN_PROTOCOL_SEEDS, PROTOCOL_STEPS, protocol::Profile::KOTLIN),
		&reads,
		|| protocol_kotlin(api, classes),
	);
}

fn kotlin_callers(api: &HostGlue, classes: &Path, packed: &Path) {
	// Plain Java calls the same classes: javac refuses a `catch` of an exception no function
	// declares, and a companion's function called on its class.
	let callers = scratch().join("api").join("java");
	let stdlib = kotlin_stdlib();
	let classpath = std::env::join_paths([classes, stdlib.as_path()]).unwrap();
	Step {
		tests: &crate::TESTS,
		stamp: &step::stamp(&callers),
		reads: &[classes, &manifest_dir().join("tests").join("Caller.java"), &stdlib],
		writes: &[&callers],
	}
	.compile(
		Command::new("javac")
			.args(["-Werror", "-Xlint:all", "-cp"])
			.arg(&classpath)
			.arg("-d")
			.arg(&callers)
			.arg(manifest_dir().join("tests").join("Caller.java")),
	);
	// What each borrow's type refuses, one line each: a shared borrow where a mutable one is
	// required, of an object or a value; a value where its borrow must outlive the call; a
	// borrow of another Rust type, though of one Kotlin type; and a method lending from its
	// receiver on a value no borrow holds.
	let refused = [
		"fun mutable(value: LedgerRef) = needsMutable(value)",
		"fun exclusive(label: Ref<Label>) = renameLabel(label, Str(\"x\"))",
		"fun lent(text: Str) = firstWord(text)",
		"fun other(bytes: Ref<RustVecU8>) = bytesView(bytes)",
		"fun unnamed(parts: List<rust2.std.Bytes>) = joined(rust2.std.Arg.of(parts))",
		"fun receiver(label: Label) = label.words()",
	];
	let negative = scratch().join("api").join("kotlin-negative");
	let negative_src = negative.join("Wrong.kt");
	step::write(
		&negative_src,
		format!(
			"import api.*\nimport rust2.std.Ref\nimport rust2.std.Str\nfun needsMutable(value: LedgerRefMut) {{}}\n{}\n",
			refused.join("\n")
		),
	);
	let output = kotlin_tool("kotlinc")
		.args(["-Werror", "-cp"])
		.arg(classes)
		.arg(&negative_src)
		.arg("-d")
		.arg(negative.join("classes"))
		.output()
		.expect("kotlinc runs the Kotlin negative compile test");
	let stderr = String::from_utf8_lossy(&output.stderr);
	let errors: Vec<usize> = (stderr.lines())
		.filter_map(|line| line.split_once("Wrong.kt:")?.1.split_once(": error: "))
		.map(|(at, _)| at.split(':').next().unwrap().parse().unwrap())
		.collect();
	assert_eq!(
		errors,
		[5, 6, 7, 8, 9, 10],
		"Kotlin refuses each misuse of a borrow, and nothing else: {stderr}"
	);
	let caller = run(Command::new("java")
		.arg(format!("-Djava.library.path={}", api.lib.display()))
		.arg("-cp")
		.arg(std::env::join_paths([callers.as_path(), classes, stdlib.as_path()]).unwrap())
		.arg("Caller"));
	assert_eq!(printed(&caller), "java\n", "plain Java calls the binding");
	bundled_library(api, packed, &[callers.as_path(), classes, stdlib.as_path()]);
	jvm_names_exist(api, classes);

	let generated = std::fs::read_to_string(api.out.join("kotlin/api.kt")).expect("generated Kotlin");
	for method in ["divide", "corner", "fingerprint", "return_values"] {
		let declaration = generated
			.lines()
			.find(|line| {
				line.contains(&format!("external fun {method}("))
					|| line.contains(&format!("external fun {method}_ref("))
			})
			.expect("return method");
		assert!(
			!declaration.ends_with(": ByteArray") && !declaration.ends_with(": ByteArray?"),
			"{method} still returns an encoded array: {declaration}"
		);
	}

	// The same classes, with another contract than the library's in place of theirs,
	// refuse to load it: a _Native.class of its own, ahead on the classpath, leaves the
	// compiled classes as they were.
	let bytes = std::fs::read(classes.join("api").join("_Native.class")).unwrap();
	let contract = kotlin_contract(&api.out.join("kotlin").join("api.kt")).to_be_bytes();
	let at: Vec<usize> = (0..bytes.len() - 8).filter(|&i| bytes[i..i + 8] == contract).collect();
	assert_eq!(at.len(), 1, "_Native.class holds the contract once");
	let mut mismatched = bytes.clone();
	mismatched[at[0]] ^= 0xff;
	let shadow = scratch().join("api").join("kotlin-mismatched");
	step::write(&shadow.join("api").join("_Native.class"), &mismatched);
	let output = kotlin_vm(&api.lib, &[&shadow, classes], &[]).output().unwrap();
	failed(&output, "a mismatched contract");
	let stderr = String::from_utf8_lossy(&output.stderr);
	assert!(
		stderr.contains("api.kt and the library are from different builds"),
		"a mismatched contract printed {stderr}"
	);

	// A _Native from another build lacking the leaves `__contract` registers throws the
	// JVM's NoSuchMethodError from its initializer, rather than aborting.
	let lacking = scratch().join("api").join("kotlin-lacking");
	let source = lacking.join("src").join("_Native.java");
	step::write(
		&source,
		"package api;\n\npublic final class _Native {\n\tstatic {\n\t\tSystem.loadLibrary(\"api\");\n\t\t__contract();\n\t}\n\n\tstatic native long __contract();\n\n\tpublic static void main(String[] args) {}\n}\n",
	);
	run(Command::new("javac")
		.arg("-d")
		.arg(lacking.join("classes"))
		.arg(&source));
	let output = no_core(
		Command::new("java")
			.arg("-Xcheck:jni")
			.arg(format!("-Djava.library.path={}", api.lib.display()))
			.arg("-cp")
			.arg(lacking.join("classes"))
			.arg("api._Native"),
	)
	.output()
	.unwrap();
	failed(&output, "a _Native lacking its leaves");
	let stderr = String::from_utf8_lossy(&output.stderr);
	assert!(
		output.status.code().is_some()
			&& stderr.contains("java.lang.NoSuchMethodError")
			&& stderr.contains("at api._Native.__contract(Native Method)"),
		"a _Native lacking its leaves exited with {} and printed {stderr}",
		output.status
	);
}

/// The api fixture's Kotlin, with its `rust2.std` package and the runtime its `_Native` holds,
/// compiles as a release's does, by `release/package.py`'s `kotlin_classes`: against
/// android.jar and no JDK, whose `System.getProperty` is nullable where a JDK's is not, with
/// warnings as errors.
#[test]
fn api_kotlin_android_classes() {
	let jar = PathBuf::from(
		std::env::var_os("ANDROID_JAR")
			.expect("ANDROID_JAR names the android.jar the Kotlin compiles against: run this in the dev shell"),
	);
	let release = manifest_dir().join("release");
	let coroutines = PathBuf::from(coroutines());
	Step {
		tests: &crate::TESTS,
		stamp: &step::stamp(&scratch().join("api").join("kotlin-android")),
		reads: &[
			&api_export().join("kotlin"),
			&release.join("package.py"),
			&jar,
			&coroutines,
		],
		writes: &[],
	}
	.run(
		Command::new("python3")
			.args([
				"-I",
				"-c",
				"import sys; sys.path.insert(0, sys.argv[1]); import package; package.kotlin_classes('api', sys.argv[2], 'api')",
			])
			.arg(&release)
			.arg(api_export()),
	);
}

/// The api fixture exported for the Android `target` alone with [`WEB`], and its Kotlin
/// compiled with `tests/api.kt`'s script and Kotlin's runtime into an app's jar, returned
/// beside the export. `wide` is whether `target` has `WORD`, which a 32-bit one lacks, so
/// the binding does: one declared in its package stands in for api.kt's check, and conflicts
/// with the binding's if it has one after all.
fn android_kotlin(target: &str, wide: bool) -> (PathBuf, PathBuf) {
	let dir = scratch().join("api").join(target);
	let out = dir.join("out");
	export("api", &out, &[target, WEB], &API_CARGO);
	let jar = dir.join("app.jar");
	let script = kotlin_transcript();
	let mut compile = kotlinc(&out, &script, &jar);
	let word = dir.join("word.kt");
	if !wide {
		step::write(&word, "package api\n\nval WORD: rust2.std.USize? = null\n");
		compile.arg(&word);
	}
	Step {
		tests: &crate::TESTS,
		stamp: &step::stamp(&jar),
		reads: &[
			&out.join("kotlin"),
			&manifest_dir().join("tests").join("api.kt"),
			&script,
			&manifest_dir().join("tests").join("protocol.kt"),
			&PathBuf::from(coroutines()),
			&word,
		],
		writes: &[&jar],
	}
	.run(compile.arg("-include-runtime"));
	(out, jar)
}

/// `tests/api.kt` compiles against the binding of a 32-bit Android target, whose `usize`
/// is narrower than the host's and which lacks `WORD`, as [`api_android`] compiles it for
/// the x86 emulator: no device or NDK is needed to see it fail.
#[test]
fn api_kotlin_android_32_bit() {
	android_kotlin("i686-linux-android", false);
}

/// The same script on Android: the classes, shrunk by R8 into an app's dex with only the
/// generated rules keeping what JNI looks up, run on ART under CheckJNI on the device adb
/// reaches against the library the NDK builds for its ABI, both for API 24, the oldest moq's
/// Android library supports, and matched to the script run natively there.
#[test]
#[ignore = "needs the Android SDK and NDK, cargo-ndk, and a device: just ffi android"]
fn api_android() {
	const DEVICE: &str = "/data/local/tmp/rust2-ffi";
	let sdk = PathBuf::from(std::env::var_os("ANDROID_HOME").expect("ANDROID_HOME names the Android SDK"));
	let adb = sdk.join("platform-tools").join("adb");
	let dir = scratch().join("api").join("android");
	let _ = std::fs::remove_dir_all(&dir);
	std::fs::create_dir_all(&dir).unwrap();

	let abi = run(Command::new(&adb).args(["shell", "getprop", "ro.product.cpu.abi"]));
	let abi = String::from_utf8_lossy(&abi.stdout).trim().to_string();
	// Exported for the device's target, the only one its crate builds for.
	let (target, wide) = match abi.as_str() {
		"arm64-v8a" => ("aarch64-linux-android", true),
		"x86_64" => ("x86_64-linux-android", true),
		"x86" => ("i686-linux-android", false),
		abi => panic!("the android shell's toolchain has no target for the device's ABI {abi}"),
	};
	let (out, jar) = android_kotlin(target, wide);
	run(cargo()
		.args(["ndk", "--target", &abi, "--platform", "24", "--output-dir"])
		.arg(dir.join("lib"))
		.args(["build", "--quiet", "--locked", "--manifest-path"])
		.arg(out.join("Cargo.toml"))
		// Apart from the host's glue, whose units share the export's names.
		.arg("--target-dir")
		.arg(dir.join("glue"))
		.args(["--features", "kotlin"])
		.env("RUSTFLAGS", "-D warnings"));

	// The fixture's script, built for the device as the library is, whose run there is what
	// the Kotlin must print: a 32-bit ABI's `usize` differs from the host's.
	let transcript = dir.join("transcript");
	run(cargo()
		.args([
			"ndk",
			"--target",
			&abi,
			"--platform",
			"24",
			"build",
			"--quiet",
			"--locked",
		])
		.args([
			"--package",
			"api-fixture",
			"--example",
			"transcript",
			"--features",
			"doubled",
		])
		.arg("--target-dir")
		.arg(&transcript)
		.current_dir(fixtures_dir()));

	// Every segment aligns to the 16 KB pages Google Play requires of a 64-bit library from
	// 2027-02-01, whichever NDK built it: r27 and older align to 4 KB unless told otherwise.
	let lib = dir.join("lib").join(&abi).join("libapi.so");
	let segments = run(Command::new("readelf").args(["--wide", "--program-headers"]).arg(&lib));
	let segments = String::from_utf8_lossy(&segments.stdout);
	let aligns: Vec<u64> = segments
		.lines()
		.filter(|line| line.trim_start().starts_with("LOAD"))
		.map(|line| {
			let align = line.split_whitespace().last().unwrap();
			u64::from_str_radix(align.trim_start_matches("0x"), 16).unwrap()
		})
		.collect();
	assert!(!aligns.is_empty(), "readelf listed no LOAD segment:\n{segments}");
	assert!(
		aligns.iter().all(|&align| align >= 16384),
		"{} is not aligned to 16 KB pages:\n{segments}",
		lib.display()
	);

	// The app: the script's entry point, kept as an app keeps its own, and everything it
	// reaches, which R8 shrinks and renames, keeping only what the rules keep: the
	// generated ones, and those kotlinx-coroutines' jar holds, which an app's build reads
	// from it. Kotlin's annotations are on an app's classpath, not in its dex. The
	// script's functions marked `OwnFrame` are kept too, as R8 would inline them into their
	// caller, whose frame ART's interpreter keeps reaching what they held.
	run(Command::new("jar")
		.arg("xf")
		.arg(coroutines())
		.arg("META-INF/com.android.tools/r8/coroutines.pro")
		.current_dir(&dir));
	let app = dir.join("app.pro");
	std::fs::write(
		&app,
		format!(
			"-keep class ApiKt {{ public static void main(java.lang.String[]); @OwnFrame static <methods>; }}\n-dontwarn org.jetbrains.annotations.**\n-printusage {}\n",
			dir.join("usage.txt").display()
		),
	)
	.unwrap();
	let dex = dir.join("dex");
	std::fs::create_dir_all(&dex).unwrap();
	run(Command::new("java")
		.arg("-cp")
		.arg(newest(&sdk.join("build-tools"), "lib/d8.jar"))
		.args(["com.android.tools.r8.R8", "--release", "--min-api", "24", "--lib"])
		.arg(newest(&sdk.join("platforms"), "android.jar"))
		.arg("--pg-conf")
		.arg(out.join("kotlin").join("api.pro"))
		.arg("--pg-conf")
		.arg(dir.join("META-INF/com.android.tools/r8/coroutines.pro"))
		.arg("--pg-conf")
		.arg(&app)
		.arg("--output")
		.arg(&dex)
		.arg(&jar)
		.arg(coroutines()));
	// R8 strips the generated Kotlin the script never reaches.
	let usage = std::fs::read_to_string(dir.join("usage.txt")).unwrap();
	assert!(
		usage.lines().any(|line| line.starts_with("api.")),
		"R8 stripped none of the generated Kotlin:\n{usage}"
	);
	// And keeps every `@FastNative` annotation, which ART reads off the dex, and the method
	// itself, which `__contract` registers.
	let marked = std::fs::read_to_string(out.join("kotlin").join("api.kt"))
		.unwrap()
		.matches("@dalvik.annotation.optimization.FastNative\n")
		.count();
	assert!(marked > 0, "the api fixture has no fast method");
	let dump = run(Command::new(newest(&sdk.join("build-tools"), "dexdump"))
		.arg("-a")
		.arg(dex.join("classes.dex")));
	let kept = String::from_utf8_lossy(&dump.stdout)
		.matches("VISIBILITY_BUILD Ldalvik/annotation/optimization/FastNative;")
		.count();
	assert_eq!(kept, marked, "R8 kept {kept} of the {marked} @FastNative methods");

	run(Command::new(&adb)
		.args(["shell", "rm", "-rf", DEVICE, "&&", "mkdir", "-p"])
		.arg(format!("{DEVICE}/dalvik-cache")));
	run(Command::new(&adb)
		.arg("push")
		.arg(dex.join("classes.dex"))
		.arg(dir.join("lib").join(&abi).join("libapi.so"))
		.arg(
			transcript
				.join(target)
				.join("debug")
				.join("examples")
				.join("transcript"),
		)
		.arg(DEVICE));
	let native = run(Command::new(&adb).args(["shell", &format!("{DEVICE}/transcript")]));
	let native = String::from_utf8_lossy(&native.stdout);
	let art = |args: &[&str]| {
		let args: String = args.iter().map(|arg| format!(" '{arg}'")).collect();
		let mut cmd = Command::new(&adb);
		cmd.arg("shell").arg(format!(
			"echo $$; ANDROID_DATA={DEVICE} exec dalvikvm -Xcheck:jni -Djava.library.path={DEVICE} -cp {DEVICE}/classes.dex ApiKt{args}"
		));
		cmd
	};
	// A device's state is its own, so nothing replays there. A VM killed by a signal it was
	// not meant to raise fails with its tombstone, which holds the only backtrace there is.
	kotlin(&native, &[], &art, &|cmd, case, success| {
		let mut output = output(cmd);
		let stdout = String::from_utf8_lossy(&output.stdout).into_owned();
		let (pid, rest) = stdout.split_once('\n').unwrap_or((&stdout, ""));
		let pid = pid.trim().to_string();
		assert!(
			pid.parse::<u32>().is_ok(),
			"{case} printed no process id first ({}): {stdout}\n{}",
			output.status,
			String::from_utf8_lossy(&output.stderr)
		);
		output.stdout = rest.as_bytes().to_vec();
		// adb's status is the shell's: 128 and the signal for a VM it killed. A case meant to
		// fail aborts, with SIGABRT.
		let signal = output
			.status
			.code()
			.filter(|code| (129..=192).contains(code))
			.map(|code| code - 128);
		if let Some(signal) = signal.filter(|&signal| success || signal != 6) {
			let dump = tombstone(&adb, &pid, None);
			panic!(
				"Kotlin {case} died of signal {signal}:\n{}\n{}\ntombstone:\n{dump}",
				String::from_utf8_lossy(&output.stdout),
				String::from_utf8_lossy(&output.stderr)
			);
		}
		if success {
			check(cmd, &output);
		}
		output
	});

	// An abort or a panic must reach logcat and bionic's abort message, which the tombstone
	// shows: an app's stderr goes nowhere. The tombstone is logged as the crash dump
	// finishes, after the process died, and one from an earlier run may still arrive, so the
	// case prints its process id, and the read takes the abort message that follows the
	// tombstone of that process.
	for (case, logged, tombstone) in [
		(
			"callback threw",
			"api::Log::log: a call into Kotlin threw",
			"Abort message: 'api::Log::log: a call into Kotlin threw'",
		),
		(
			"panicked",
			"called `Option::unwrap()` on a `None` value",
			"Abort message: 'panicked at",
		),
	] {
		run(Command::new(&adb).args(["logcat", "-c"]));
		let mut cmd = Command::new(&adb);
		cmd.arg("shell").arg(format!(
			"echo $$; ANDROID_DATA={DEVICE} exec dalvikvm -Djava.library.path={DEVICE} -cp {DEVICE}/classes.dex ApiKt '{case}'"
		));
		let output = self::output(&mut cmd);
		failed(&output, case);
		let stdout = String::from_utf8_lossy(&output.stdout);
		let pid = stdout.lines().next().unwrap_or_default().trim().to_string();
		assert!(
			pid.parse::<u32>().is_ok(),
			"{case} printed no process id first ({}): {stdout}\n{}",
			output.status,
			String::from_utf8_lossy(&output.stderr)
		);
		let log = run(Command::new(&adb).args(["logcat", "-d", "-s", "rust2-ffi:F"]));
		let log = String::from_utf8_lossy(&log.stdout);
		assert!(log.contains(logged), "{case} logged {log}");
		let dump = self::tombstone(&adb, &pid, Some("Abort message"));
		let dump = dump.lines().last().unwrap_or_default();
		assert!(dump.contains(tombstone), "{case}'s tombstone showed {dump:?}");
	}
}

/// The tombstone logcat shows of process `pid` on the device `adb` reaches, up to the line
/// holding `until`, else to the end of its backtrace. A dump is logged as it finishes, after
/// the process died, and one of an earlier process may still arrive, so it starts at `pid`'s,
/// read as it arrives and bounded by the device-side timeout.
fn tombstone(adb: &Path, pid: &str, until: Option<&str>) -> String {
	let ours = format!("pid: {pid},");
	let mut reader = Command::new(adb)
		.args(["shell", "timeout", "120", "logcat", "-s", "DEBUG:F"])
		.stdout(std::process::Stdio::piped())
		.spawn()
		.unwrap();
	let mut dump = String::new();
	let mut frames = false;
	for line in std::io::BufRead::lines(std::io::BufReader::new(reader.stdout.take().unwrap())) {
		let line = line.unwrap();
		if dump.is_empty() && !line.contains(&ours) {
			continue;
		}
		let frame = line.contains(" #");
		if frames && !frame {
			break;
		}
		frames |= frame && until.is_none();
		dump.push_str(&line);
		dump.push('\n');
		if until.is_some_and(|until| line.contains(until)) {
			break;
		}
	}
	let _ = reader.kill();
	let _ = reader.wait();
	dump
}

/// The transcript as Kotlin, written beside the scratch directory's other files, whose
/// `transcript()` `tests/api.kt`'s script calls.
fn kotlin_transcript() -> PathBuf {
	generated("kotlin", "Transcript.kt", &transcript::kotlin::emit(transcript())).join("Transcript.kt")
}

/// The gate's Kotlin protocol scripts, fewer than C's, as each costs the JVM more.
const KOTLIN_PROTOCOL_SEEDS: u64 = 100;

/// `tests/protocol.kt`, compiled into `classes` with the api fixture's Kotlin, on the JVM.
fn protocol_kotlin(api: &HostGlue, classes: &Path) -> Command {
	let mut cmd = kotlin_run();
	cmd.arg(format!("-Djava.library.path={}", api.lib.display()))
		.arg("-cp")
		.arg(std::env::join_paths([classes.as_os_str(), &coroutines()]).unwrap())
		.arg("ProtocolKt");
	cmd
}

/// The JVM running the api fixture's Kotlin from `classpath` with `args`.
fn kotlin_vm(lib: &Path, classpath: &[&Path], args: &[&str]) -> Command {
	let jar = PathBuf::from(coroutines());
	let mut cmd = kotlin_run();
	cmd.arg("-J-Xcheck:jni")
		.arg(format!("-Djava.library.path={}", lib.display()))
		.arg("-cp")
		.arg(std::env::join_paths(classpath.iter().copied().chain([jar.as_path()])).unwrap())
		.arg("ApiKt")
		.args(args);
	cmd
}

/// What the JVM loads of the api fixture's Kotlin besides its runtime: the classes, the
/// coroutines jar, and the library.
fn kotlin_reads(lib: &Path, classes: &Path) -> [PathBuf; 3] {
	[classes.to_path_buf(), PathBuf::from(coroutines()), lib.join(PYTHON_LIB)]
}

/// Longer Kotlin protocol scripts from other seeds, as the nightly runs them.
#[test]
#[ignore = "slow: just ffi protocol"]
fn api_kotlin_protocol_nightly() {
	let classes = kotlin_classes();
	let api = api_host();
	protocol::check_all(
		&scratch().join("api").join("protocol").join("kotlin-nightly"),
		&protocol::scripts(PROTOCOL_SEEDS, 2000, 400, protocol::Profile::KOTLIN),
		&kotlin_reads(&api.lib, classes).each_ref().map(PathBuf::as_path),
		|| protocol_kotlin(api, classes),
	);
}

/// The api fixture's Kotlin, `tests/api.kt`, the transcript's script, and
/// `tests/protocol.kt`, compiled.
fn kotlin_classes() -> &'static Path {
	static CLASSES: OnceLock<PathBuf> = OnceLock::new();
	TESTS.once(&CLASSES, "api-kotlin", || {
		let out = api_export();
		let classes = scratch().join("api").join("kotlin");
		let jar = PathBuf::from(coroutines());
		let script = kotlin_transcript();
		Step {
			tests: &crate::TESTS,
			stamp: &step::stamp(&classes),
			reads: &[
				&out.join("kotlin"),
				&manifest_dir().join("tests").join("api.kt"),
				&script,
				&manifest_dir().join("tests").join("protocol.kt"),
				&jar,
			],
			writes: &[&classes],
		}
		.compile(&mut kotlinc(out, &script, &classes));
		classes
	})
}

fn packed_library() -> PathBuf {
	let api = api_host();
	let file = shared("api");
	// The library XZ-compressed as release/package.py's `xz` packs it, behind the x86 branch
	// filter on x86_64, whose decoding XZ for Java must match. Packed outside the jar's
	// directory, which each run clears, and replayed while the library is unchanged: XZ's
	// strongest preset takes seconds.
	let library = api.lib.join(&file);
	let packed = scratch().join("api").join("bundled-xz").join(format!("{file}.xz"));
	std::fs::create_dir_all(packed.parent().unwrap()).unwrap();
	Step {
		tests: &crate::TESTS,
		stamp: &step::stamp(&packed),
		reads: &[&library],
		writes: &[&packed],
	}
	.run(
		Command::new(std::env::var_os("PYTHON").unwrap_or_else(|| "python3".into()))
			.args(["-I", "-c"])
			.arg(
				"import lzma, sys; data = open(sys.argv[1], 'rb').read(); \
			filters = [{'id': lzma.FILTER_LZMA2, 'preset': 9 | lzma.PRESET_EXTREME, 'dict_size': min(max(len(data), 4096), 64 << 20)}]; \
			filters[:0] = [{'id': lzma.FILTER_X86}] if sys.argv[3].startswith('x86_64-') else []; \
			open(sys.argv[2], 'wb').write(lzma.compress(data, format=lzma.FORMAT_XZ, check=lzma.CHECK_CRC64, filters=filters))",
			)
			.arg(&library)
			.arg(&packed)
			.arg(host()),
	);
	packed
}

/// The classes on `classpath` load the library a desktop jar bundles, as the release's jar
/// does, with no library path and a relative temporary directory, leaving no copy behind
/// where the system lets it go, nor of a copy that fails to load, and refuse a jar bundling
/// none for this host. A library the release XZ-compresses loads through XZ for Java, and
/// without it fails naming the dependency.
fn bundled_library(api: &HostGlue, packed: &Path, classpath: &[&Path]) {
	let file = shared("api");
	let bundled = scratch().join("api").join("bundled");
	let temp = scratch().join("api").join("bundled-temp");
	for dir in [&bundled, &temp] {
		let _ = std::fs::remove_dir_all(dir);
	}
	std::fs::create_dir_all(bundled.join("api").join("native").join(host())).unwrap();
	std::fs::create_dir_all(&temp).unwrap();
	std::fs::copy(
		api.lib.join(&file),
		bundled.join("api").join("native").join(host()).join(&file),
	)
	.unwrap();
	let xz = PathBuf::from(xz_java());
	let caller_with = |index: String, extra: &[&Path]| {
		std::fs::write(bundled.join("api").join("api.natives"), index).unwrap();
		// A relative temporary directory, which the loader must make absolute for System.load.
		Command::new("java")
			.current_dir(scratch().join("api"))
			.arg("-Djava.io.tmpdir=bundled-temp")
			.arg("-cp")
			.arg(std::env::join_paths([bundled.as_path()].iter().chain(classpath).chain(extra)).unwrap())
			.arg("Caller")
			.output()
			.expect("java runs")
	};
	let caller = |index: String| caller_with(index, &[]);
	let loaded = caller(format!("aarch64-apple-darwin lib.dylib\n{} {file}\n", host()));
	assert!(
		loaded.status.success() && printed(&loaded) == "java\n",
		"the bundled library loads: {}",
		String::from_utf8_lossy(&loaded.stderr)
	);
	// Windows keeps a loaded library's file: its directory stays, marked for a later load to
	// sweep once its process ends, as the next load does.
	let left = || {
		let left: Vec<_> = std::fs::read_dir(&temp).unwrap().map(|e| e.unwrap().path()).collect();
		match cfg!(windows) {
			true => assert!(
				left.len() == 1 && left[0].join("stale").is_file(),
				"one stale copy: {left:?}"
			),
			false => assert!(left.is_empty(), "the loaded copy is gone: {left:?}"),
		}
		left
	};
	left();
	std::fs::copy(
		packed,
		bundled
			.join("api")
			.join("native")
			.join(host())
			.join(format!("{file}.xz")),
	)
	.unwrap();
	let index = format!("{} {file}.xz\n", host());
	let unpacked = caller_with(index.clone(), &[xz.as_path()]);
	assert!(
		unpacked.status.success() && printed(&unpacked) == "java\n",
		"the XZ-compressed library loads: {}",
		String::from_utf8_lossy(&unpacked.stderr)
	);
	let missing = caller(index);
	let stderr = String::from_utf8_lossy(&missing.stderr);
	assert!(
		!missing.status.success() && stderr.contains("put org.tukaani:xz"),
		"an XZ-compressed library without XZ for Java names it: {stderr}"
	);
	let left = left();
	std::fs::write(
		bundled.join("api").join("native").join(host()).join("broken"),
		b"not a library",
	)
	.unwrap();
	let broken = caller(format!("{} broken\n", host()));
	let after: Vec<_> = std::fs::read_dir(&temp).unwrap().map(|e| e.unwrap().path()).collect();
	assert!(
		!broken.status.success() && after == left,
		"a copy that fails to load is gone: {after:?}, {}",
		String::from_utf8_lossy(&broken.stderr)
	);
	let refused = caller(format!("riscv64gc-unknown-linux-gnu {file}\n"));
	let stderr = String::from_utf8_lossy(&refused.stderr);
	assert!(
		!refused.status.success() && stderr.contains(&format!("not this host's {}", host())),
		"a jar without this host's library refuses it: {stderr}"
	);
}

/// Each JVM name the api fixture's lock records is a public method of its class, as javap
/// reads `classes`, the compiled Kotlin: the class of the type the function is a member of,
/// or the file's for one at the top level or of a borrow.
fn jvm_names_exist(api: &HostGlue, classes: &Path) {
	let json: serde_json::Value =
		serde_json::from_slice(&std::fs::read(api.out.join("api.json")).unwrap()).expect("the export's API");
	let names = json["names"]["Kotlin"].as_object().expect("Kotlin's names");
	let jvm: Vec<(String, &str)> = (names.iter())
		.filter_map(|(key, jvm)| {
			let (_, path) = key.strip_suffix(" / jvm")?.split_once(' ')?;
			// The last `::` outside a generic method's arguments, as `api::Area::scaled<api::Point>`'s.
			let mut depth = 0;
			let at = (path.char_indices()).rfind(|&(k, c)| {
				depth += match c {
					'>' => 1,
					'<' => -1,
					_ => 0,
				};
				depth == 0 && path[k..].starts_with("::")
			})?;
			let owner = &path[..at.0];
			let jvm = jvm.as_str().unwrap();
			let class = match names.get(&format!("type {owner}")) {
				// A method only a borrow of the type has is an extension, named by the type too.
				Some(class) if !jvm.starts_with(&format!("{}_", class.as_str().unwrap())) => {
					format!("api.{}", class.as_str().unwrap())
				}
				_ => "api.ApiKt".to_string(),
			};
			Some((class, jvm))
		})
		.collect();
	assert!(jvm.len() > 100, "the lock records JVM names: {}", jvm.len());
	// Every class the generated Kotlin declares, but an anonymous one, such as a lambda's.
	let all: Vec<String> = (std::fs::read_dir(classes.join("api")).unwrap())
		.filter_map(|entry| {
			let file = entry.unwrap().file_name().into_string().unwrap();
			let class = file.strip_suffix(".class")?;
			let anonymous = (class.split('$').skip(1)).any(|part| part.starts_with(|c: char| c.is_ascii_digit()));
			(!anonymous).then(|| format!("api.{class}"))
		})
		.collect();
	let javap = run(Command::new("javap").arg("-public").arg("-cp").arg(classes).args(&all));
	// Each class, by its header, and the public methods and constructors javap lists of it.
	let mut declared: Vec<(String, String, Vec<String>)> = Vec::new();
	for line in String::from_utf8_lossy(&javap.stdout).lines() {
		let words: Vec<&str> = line.split(['(', ' ']).collect();
		if let Some(at) = words.iter().position(|w| ["class", "interface"].contains(w)) {
			let class = words[at + 1].split('<').next().unwrap().to_string();
			declared.push((class, line.to_string(), Vec::new()));
		} else if line.contains('(') {
			declared.last_mut().unwrap().2.push(line.trim().to_string());
		}
	}
	let name = |method: &str| {
		method
			.split_once('(')
			.unwrap()
			.0
			.rsplit(' ')
			.next()
			.unwrap()
			.to_string()
	};
	let methods: BTreeSet<(String, String)> = (declared.iter())
		.flat_map(|(class, _, methods)| methods.iter().map(|m| (class.clone(), name(m))))
		.collect();
	let missing: Vec<&(String, &str)> = (jvm.iter())
		.filter(|(class, name)| !methods.contains(&(class.clone(), name.to_string())))
		.collect();
	assert!(
		missing.is_empty(),
		"JVM names the lock records that no class has: {missing:?}"
	);
	java_reaches(&declared);
}

/// No public method of the api fixture's compiled Kotlin, each class of `declared` by its
/// header and its methods as javap lists them, is one only Kotlin calls, but its own form of
/// one plain Java reaches otherwise: Java names no method that is a keyword or no
/// identifier, such as Kotlin's mangled `count-pVg5ArA`, and calls no constructor taking a
/// `DefaultConstructorMarker`, which Kotlin makes of one taking an inline class.
fn java_reaches(declared: &[(String, String, Vec<String>)]) {
	const KEYWORDS: &[&str] = &[
		"_",
		"abstract",
		"assert",
		"boolean",
		"break",
		"byte",
		"case",
		"catch",
		"char",
		"class",
		"const",
		"continue",
		"default",
		"do",
		"double",
		"else",
		"enum",
		"extends",
		"false",
		"final",
		"finally",
		"float",
		"for",
		"goto",
		"if",
		"implements",
		"import",
		"instanceof",
		"int",
		"interface",
		"long",
		"native",
		"new",
		"null",
		"package",
		"private",
		"protected",
		"public",
		"return",
		"short",
		"static",
		"strictfp",
		"super",
		"switch",
		"synchronized",
		"this",
		"throw",
		"throws",
		"transient",
		"true",
		"try",
		"void",
		"volatile",
		"while",
	];
	let classes: BTreeSet<&str> = declared.iter().map(|(class, ..)| class.as_str()).collect();
	// Whether every class that implements `interface`, the shared or exclusive access to an
	// object, has the bridge `name`: Kotlin declares nothing `internal` in an interface.
	let bridged = |interface: &str, name: &str| {
		let mut kinds = BTreeSet::from([interface]);
		// An exclusive access extends the shared one, whichever javap lists first.
		for _ in 0..2 {
			for (class, header, _) in declared {
				if header
					.split([' ', ','])
					.skip_while(|w| *w != class)
					.any(|w| kinds.contains(w))
				{
					kinds.insert(class);
				}
			}
		}
		let mut classes = (declared.iter())
			.filter(|(class, header, _)| kinds.contains(class.as_str()) && header.contains(" class "))
			.peekable();
		classes.peek().is_some()
			&& classes.all(|(.., methods)| {
				methods
					.iter()
					.any(|m| !m.contains(" static ") && m.contains(&format!(" {name}(")))
			})
	};
	let mut unreachable = Vec::new();
	for (class, header, methods) in declared {
		// The runtime's internals, which only the generated code calls.
		if class.starts_with("api._Native") {
			continue;
		}
		let value = methods.iter().any(|m| m.contains(" box-impl("));
		let name = |method: &str| {
			method
				.split_once('(')
				.unwrap()
				.0
				.rsplit(' ')
				.next()
				.unwrap()
				.to_string()
		};
		let java = |name: &str| {
			name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '$')
				&& !name.starts_with(|c: char| c.is_ascii_digit())
				&& !KEYWORDS.contains(&name)
		};
		// The methods Java calls, each by its name and whether it is static.
		let called: BTreeSet<(String, bool)> = (methods.iter())
			.map(|m| (name(m), m.contains(" static ")))
			.filter(|(name, _)| java(name))
			.collect();
		// Whether Java calls a twin of `method`, the Kotlin form `name`. One the generator pins
		// as `name-kotlin` has a bridge of the same kind named `name`, but `default`'s, which
		// Java reserves, is `default_`. A value class's member, which Kotlin mangles itself, has
		// a bridge named as it is before the mangling, or with the `_`s that keep it apart from
		// another method of its class, or for a getter, as its property is.
		let twin = |method: &str, name: &str| {
			if let Some(base) = name.strip_suffix("-kotlin") {
				let base = if base == "default" { "default_" } else { base };
				let interface = class.strip_suffix("$DefaultImpls").unwrap_or(class);
				if interface.ends_with("Ref") || interface.ends_with("RefMut") {
					return bridged(interface, base);
				}
				return called.contains(&(base.to_string(), method.contains(" static ")));
			}
			let base = name.split('-').next().unwrap();
			let property = (base.strip_prefix("get"))
				.filter(|rest| rest.starts_with(|c: char| c.is_ascii_uppercase()))
				.map(|rest| rest[..1].to_ascii_lowercase() + &rest[1..]);
			let apart = |called: &str, base: &str| {
				called
					.strip_prefix(base)
					.is_some_and(|rest| rest.chars().all(|c| c == '_'))
			};
			(called.iter())
				.any(|(called, _)| apart(called, base) || property.as_ref().is_some_and(|p| apart(called, p)))
		};
		let mut made = false;
		for method in methods {
			let name = name(method);
			let name = name.as_str();
			if name == class {
				made |= !method.ends_with("kotlin.jvm.internal.DefaultConstructorMarker);");
				continue;
			}
			made |= method.contains(" static ") && method.contains(&format!(" {class} of("));
			let base = name.split('-').next().unwrap();
			let kotlin = [
				// A value class's box, and what it overrides of `Object`'s.
				value && ["constructor", "box", "unbox", "equals", "hashCode", "toString"].contains(&base),
				// A value class's member, a function Java reaches through its bridge, or a getter
				// Kotlin mangles, which overrides one, so takes no `@JvmName`.
				(name.ends_with("-impl") || name.ends_with("-kotlin") || name.starts_with("get") || value)
					&& twin(method, name),
				// What Kotlin declares of a data class.
				name.starts_with("component") || name.starts_with("copy-"),
				// A callback interface's method, which Java implements through `Java`.
				method.contains(" abstract ") && classes.contains(format!("{class}$Java").as_str()),
				// The codecs.
				class == "api.ApiKt" && (name.starts_with("w_") || name.starts_with("r_")),
				name.contains('$'),
				// The runtime's sealed interface, whose port Java reads through a static of each
				// class implementing it.
				class == "api.SocketAddr" && name.starts_with("getPort-"),
				// The runtime's conversion to Kotlin's own value class.
				class == "api.Duration" && name.starts_with("toKotlinDuration-"),
			];
			if !java(name) && !kotlin.contains(&true) {
				unreachable.push(format!("{class}: {method}"));
			}
		}
		// A data class or an exception Java makes.
		let data = methods.iter().any(|m| m.contains(" copy(") || m.contains(" copy-"));
		if (data || header.contains(" extends java.lang.Exception")) && !made {
			unreachable.push(format!("{class}: no constructor"));
		}
	}
	assert!(
		unreachable.is_empty(),
		"what plain Java cannot call:\n{}",
		unreachable.join("\n")
	);
}

/// kotlinc compiling the generated Kotlin with `tests/api.kt`, the transcript `script`,
/// and `tests/protocol.kt` into `dest`.
fn kotlinc(out: &Path, script: &Path, dest: &Path) -> Command {
	let mut cmd = kotlin_tool("kotlinc");
	// These short-lived compiler JVMs compete with Clang and Cargo for CPU on macOS.
	// Use only the first JIT tier for the compiler, leaving the tested JVM unchanged.
	if cfg!(target_os = "macos") {
		cmd.arg("-J-XX:TieredStopAtLevel=1");
	}
	cmd.args(["-Werror", "-cp"])
		.arg(coroutines())
		// The generated Kotlin, `api.kt` and the `rust2.std` package beside it.
		.arg(out.join("kotlin"))
		.arg(manifest_dir().join("tests").join("api.kt"))
		.arg(script)
		.arg(manifest_dir().join("tests").join("protocol.kt"))
		.arg("-d")
		.arg(dest);
	cmd
}

/// Kotlin's `tool`, `kotlinc` or `kotlin`, which Windows has only as a batch file, which
/// `Command` runs only by its name with `.bat`.
fn kotlin_tool(tool: &str) -> Command {
	Command::new(match cfg!(windows) {
		true => format!("{tool}.bat"),
		false => tool.to_string(),
	})
}

/// The `kotlin` runner, printing UTF-8 as native Rust does, not the console's encoding,
/// which on Windows is not.
fn kotlin_run() -> Command {
	let mut cmd = kotlin_tool("kotlin");
	cmd.args(["-Dstdout.encoding=UTF-8", "-Dstderr.encoding=UTF-8"]);
	cmd
}

/// The Kotlin standard library's jar, beside the `kotlinc` on `PATH`, which plain Java
/// compiles and runs against.
fn kotlin_stdlib() -> PathBuf {
	let path = std::env::var_os("PATH").expect("PATH is set");
	let kotlinc = std::env::split_paths(&path)
		.map(|dir| dir.join("kotlinc"))
		.find(|bin| bin.is_file())
		.expect("kotlinc is on PATH: run this in the dev shell");
	let home = real(&kotlinc);
	let jar = home
		.parent()
		.unwrap()
		.parent()
		.unwrap()
		.join("lib")
		.join("kotlin-stdlib.jar");
	assert!(jar.is_file(), "{} is missing", jar.display());
	jar
}

/// kotlinx-coroutines' jar.
fn coroutines() -> OsString {
	std::env::var_os("KOTLINX_COROUTINES")
		.expect("KOTLINX_COROUTINES names kotlinx-coroutines' jar: run this in the dev shell")
}

fn xz_java() -> OsString {
	std::env::var_os("XZ_JAVA").expect("XZ_JAVA names XZ for Java's jar: run this in the dev shell")
}

/// `path` in the entry of `dir` of the highest version that holds it, as the SDK names its
/// build tools and platforms: a newer entry may lack it.
fn newest(dir: &Path, path: &str) -> PathBuf {
	let version = |entry: &PathBuf| -> Vec<u32> {
		let name = entry.file_name().unwrap().to_string_lossy().into_owned();
		name.split(|c: char| !c.is_ascii_digit())
			.filter_map(|n| n.parse().ok())
			.collect()
	};
	std::fs::read_dir(dir)
		.unwrap_or_else(|err| panic!("reading {}: {err}", dir.display()))
		.map(|entry| entry.unwrap().path())
		.filter(|entry| entry.join(path).exists())
		.max_by_key(version)
		.unwrap_or_else(|| panic!("no entry of {} holds {path}", dir.display()))
		.join(path)
}

/// `tests/api.kt`'s script, run by `vm` with each argument list, prints the native
/// transcript, and each case of `compared` what it pairs the case with; then its futures,
/// what the GC frees, what only its types bound, and each contract it fails loud on. `ran`
/// runs each by its case, which must succeed or fail.
fn kotlin(
	native: &str,
	compared: &[(&str, &str)],
	vm: &dyn Fn(&[&str]) -> Command,
	ran: &dyn Fn(&mut Command, &str, bool) -> Output,
) {
	let cases: Vec<&str> = std::iter::once("transcript")
		.chain(compared.iter().map(|(case, _)| *case))
		.chain(["clash", "checks"])
		.collect();
	let output = ran(&mut vm(&batch(&cases)), "batch", true);
	jni_checked(&output, "the Kotlin batch");
	let printed = batched("the Kotlin batch", &output, &cases);
	assert_eq!(
		printed["transcript"], native,
		"the Kotlin transcript differs from the native one"
	);
	for (case, expected) in compared {
		assert_eq!(
			printed[case], *expected,
			"the Kotlin {case} differ from the native ones"
		);
	}
	// Each counts what the GC frees, so in a VM of its own.
	for case in ["futures", "owned"] {
		jni_checked(&ran(&mut vm(&[case]), case, true), case);
	}
	for (case, message) in [
		("moved", "IllegalStateException: Counter is closed"),
		("boxed moved", "IllegalStateException: Node is closed"),
		("lent kept", "Counter is closed"),
		(
			"lent moved",
			"Counter.intoLabel: a handle a call lent is borrowed exclusively or moved out, or a shared borrow is used as a &mut one",
		),
		("panicked", "called `Option::unwrap()` on a `None` value"),
		("callback threw", "api::Log::log: a call into Kotlin threw"),
		("closure threw", "api_made: a call into Kotlin threw"),
		("closure failed", "api_drive: a call into Kotlin threw"),
		("reader threw", "SeekableByteChannel.read: a call into Kotlin threw"),
		("outlived", outlived!("Meter.count")),
	] {
		// Under a piped core pattern the handler still runs at a limit of 0, so the
		// status reports a core though none is written.
		let output = ran(no_core(&mut vm(&[case])), case, false);
		assert!(!output.status.success(), "Kotlin {case} did not fail");
		// A throwing closure is where a JNI call may follow a pending exception.
		jni_checked(&output, case);
		let stderr = String::from_utf8_lossy(&output.stderr);
		assert!(stderr.contains(message), "Kotlin {case} printed {stderr}");
	}
}

/// Asserts the run of `what` drew no warning from HotSpot's CheckJNI, which only warns of
/// a JNI call while an exception may be pending or of a local reference past its frame's
/// capacity, and on stdout. ART's CheckJNI aborts instead.
fn jni_checked(output: &Output, what: &str) {
	for printed in [&output.stdout, &output.stderr] {
		let printed = String::from_utf8_lossy(printed);
		assert!(
			!printed.contains("WARNING in native method") && !printed.contains("WARNING: JNI"),
			"CheckJNI warned in {what}:\n{printed}"
		);
	}
}

/// Asserts the run of `what` failed, as a broken contract must, and on Linux, where the test
/// programs make themselves non-dumpable, without dumping core: each core costs the host a
/// write and a run of its crash handler. Elsewhere the host's own core limit decides.
fn failed(output: &Output, what: &str) {
	assert!(!output.status.success(), "{what} did not fail");
	#[cfg(target_os = "linux")]
	assert!(
		!std::os::unix::process::ExitStatusExt::core_dumped(&output.status),
		"{what} dumped core"
	);
}

/// `cmd` with a core-size limit of 0 on Linux, so a JVM case that aborts writes no core. The
/// JVM cannot mark itself non-dumpable as the other test programs do, since JDK 21 calls C
/// only through a preview API, so the host's crash handler still starts and logs the crash.
fn no_core(cmd: &mut Command) -> &mut Command {
	#[cfg(target_os = "linux")]
	{
		use std::ffi::{c_int, c_ulong};
		use std::os::unix::process::CommandExt;

		#[repr(C)]
		struct Rlimit {
			cur: c_ulong,
			max: c_ulong,
		}
		unsafe extern "C" {
			fn setrlimit(resource: c_int, limit: *const Rlimit) -> c_int;
		}
		const RLIMIT_CORE: c_int = 4;
		// SAFETY: setrlimit is async-signal-safe and touches only the child.
		unsafe {
			cmd.pre_exec(|| {
				if setrlimit(RLIMIT_CORE, &Rlimit { cur: 0, max: 0 }) == 0 {
					Ok(())
				} else {
					Err(std::io::Error::last_os_error())
				}
			});
		}
	}
	cmd
}

/// The library `python/api.py` loads from beside itself.
const PYTHON_LIB: &str = match (cfg!(windows), cfg!(target_os = "macos")) {
	(true, _) => "api.dll",
	(_, true) => "libapi.dylib",
	_ => "libapi.so",
};

/// `tests/api.py`'s script, run by `PYTHON` or `python3`, prints the native transcript; then
/// its futures, what frees what nobody closed, the values Python's types bound, and each
/// contract it fails loud on.
#[test]
fn api_python() {
	python_checks(&interpreter("PYTHON", "python3"), api_python_dir());
}

/// The CPython the environment variable `var` names, or else `default`.
fn interpreter(var: &str, default: &str) -> std::ffi::OsString {
	std::env::var_os(var).unwrap_or_else(|| default.into())
}

/// The export `out`'s Python module `name`, copied into `dir` beside the `rust2_std` it
/// imports, as the export writes them.
fn copy_python(out: &Path, name: &str, dir: &Path) {
	let module = format!("{name}.py");
	step::copy(&out.join("python").join(&module), &dir.join(&module));
	step::mirror(&out.join("python").join("rust2_std"), &dir.join("rust2_std"));
}

/// `cmd` without the sysconfig settings a Nix shell exports for its own CPython, so a debug
/// build can find its own data.
fn sysconfig_free(mut cmd: Command) -> Command {
	cmd.env_remove("_PYTHON_SYSCONFIGDATA_NAME")
		.env_remove("_PYTHON_HOST_PLATFORM");
	cmd
}

/// `api_python`'s checks on a debug build of the newest CPython, which asserts what a
/// release build trusts of the runtime's reference counting, then each of them looped,
/// leaving the interpreter's references and memory blocks as they were.
#[test]
#[ignore = "needs a debug CPython, which builds from source: just ffi sanitize"]
fn api_python_debug() {
	let interpreter = std::env::var_os("RUST2_PYTHON_DEBUG")
		.expect("RUST2_PYTHON_DEBUG names a debug CPython: run this in the sanitize shell");
	python_checks(&interpreter, api_python_dir());
	let output = run(sysconfig_free(Command::new(&interpreter))
		.args(["-P", "-X", "dev", "-W", "error"])
		.arg(manifest_dir().join("tests").join("api.py"))
		.arg("leaks")
		.env(
			"PYTHONPATH",
			std::env::join_paths([api_python_dir(), &python_transcript()]).unwrap(),
		));
	assert!(
		output.stdout.is_empty(),
		"leaks printed {}",
		String::from_utf8_lossy(&output.stdout)
	);
}

/// The directory of the Python script generated from the transcript, which `tests/api.py`
/// imports.
fn python_transcript() -> PathBuf {
	generated("python", "transcript.py", &transcript::python::emit(transcript()))
}

/// `api_python`'s checks, run by `interpreter` on the module and library in `dir`.
fn python_checks(interpreter: &std::ffi::OsStr, dir: &Path) {
	let scripts = python_transcript();
	let script = manifest_dir().join("tests").join("api.py");
	// Each run of a case is replayed while what it reads is unchanged: the script, the
	// module and library, and the transcript.
	let python = |dir: &Path, args: &[&str], success: bool| {
		let mut cmd = sysconfig_free(Command::new(interpreter));
		// `-P` keeps `tests/` off the path, where `api.py` is this script; dev mode and
		// warnings as errors fail on what the runtime only warns of.
		cmd.args(["-P", "-X", "dev", "-W", "error"])
			.arg(&script)
			.args(args)
			.env("PYTHONPATH", std::env::join_paths([dir, &scripts]).unwrap());
		let program = Path::new(interpreter).file_name().unwrap().display();
		let name = format!(
			"python/{program}-{}-{}",
			dir.file_name().unwrap().display(),
			args.join("-")
		);
		replayed(&name, &[dir, &scripts, &script], &mut cmd, success, true)
	};
	let cases = [
		"transcript",
		"payloads",
		"outputs",
		"values",
		"calls",
		"checks",
		"borrows",
		"leaf",
		"idioms",
	];
	let printed = batched("the Python batch", &python(dir, &batch(&cases), true), &cases);
	for (case, native) in [
		("transcript", native::transcript()),
		("payloads", native::payloads()),
		("outputs", native::outputs()),
	] {
		assert_eq!(printed[case], native, "the Python {case} differs from the native one");
	}
	// Each counts what the collector frees, or, as `threads` does, races threads through
	// first use, so in an interpreter of its own.
	for case in ["futures", "owned", "threads"] {
		python(dir, &[case], true);
	}
	for (case, message) in [
		("moved", "ValueError: Counter.get: a handle's value was moved out"),
		("boxed moved", "ValueError: Node.sum: a handle's value was moved out"),
		("lent kept", "ValueError: CounterRefMut is closed"),
		("lent held", "CounterRefMut: a call still holds it when its lend ends"),
		("callback threw", "api::Log::log: a call into Python raised"),
		("foreign cancelled", "a future Rust polls raised"),
		("outlived", concat!("ValueError: ", outlived!("Meter.count"))),
		("family", "ValueError: an IPv6 address has no Rust SocketAddrV4"),
		("ip family", "ValueError: an IPv6 address has no Rust Ipv4Addr"),
		(
			"ip scope",
			"ValueError: an IPv6 address with a scope has no Rust IpAddr",
		),
		("kept threw", "Spawned.new: a call into Python raised"),
		("returned", "made: a call into Python raised"),
		("reader kept", "read: a reader kept a view of its buffer past the read"),
	] {
		let output = python(dir, &[case], false);
		failed(&output, &format!("Python {case}"));
		let stderr = String::from_utf8_lossy(&output.stderr);
		assert!(stderr.contains(message), "Python {case} printed {stderr}");
	}

	// The same Python, with another contract than the library's in place of its own,
	// refuses to load it.
	let mismatched = dir.with_file_name(format!("{}-mismatched", dir.file_name().unwrap().display()));
	step::copy(&dir.join(PYTHON_LIB), &mismatched.join(PYTHON_LIB));
	step::mirror(&dir.join("rust2_std"), &mismatched.join("rust2_std"));
	let source = std::fs::read_to_string(dir.join("api.py")).unwrap();
	let at = source
		.find("_n.contract() != 0x")
		.expect("the Python checks its contract")
		+ 19;
	let flipped = match &source[at..at + 1] {
		"0" => "1",
		_ => "0",
	};
	let source = format!("{}{flipped}{}", &source[..at], &source[at + 1..]);
	step::write(&mismatched.join("api.py"), source);
	let output = python(&mismatched, &[], false);
	failed(&output, "a mismatched contract");
	let stderr = String::from_utf8_lossy(&output.stderr);
	assert!(
		stderr.contains("api.py and the library are from different builds"),
		"a mismatched contract printed {stderr}"
	);
}

/// A free-threaded CPython, which no `abi3` library runs in, gets an `ImportError` from
/// `api.py`, where loading the library by its path would crash before 3.15: each of its
/// extension suffixes, appended on the GIL build, which loads from beside the module whatever
/// its list holds, is refused, and a GIL build's is not.
#[test]
fn api_free_threaded() {
	let abi3 = api_python_dir();
	let gil = |suffix: &str| {
		let mut cmd = sysconfig_free(Command::new(interpreter("PYTHON", "python3")));
		cmd.args(["-P", "-c"])
			.arg(format!(
				"import importlib.machinery as m; m.EXTENSION_SUFFIXES.append('{suffix}'); import api"
			))
			.env("PYTHONPATH", abi3);
		cmd.output().unwrap_or_else(|err| panic!("running {cmd:?}: {err}"))
	};
	for suffix in [
		".cp314t-win_amd64.pyd",
		"_d.cp314t-win_amd64.pyd",
		".cp315t-win_amd64.pyd",
		".cpython-313t-darwin.so",
		".cpython-314t-aarch64-linux-gnu.so",
		".cpython-314td-x86_64-linux-gnu.so",
	] {
		let output = gil(suffix);
		assert_eq!(output.status.code(), Some(1), "{suffix} was not refused: {output:?}");
		assert!(
			String::from_utf8_lossy(&output.stderr)
				.contains("for CPython's stable ABI with a GIL, which this one lacks"),
			"{suffix} printed {output:?}"
		);
	}
	for suffix in [
		".cp314-win_amd64.pyd",
		"_d.cp314-win_amd64.pyd",
		".cpython-314-darwin.so",
		".cpython-314d-x86_64-linux-gnu.so",
	] {
		let output = gil(suffix);
		assert!(output.status.success(), "{suffix} was refused: {output:?}");
	}
}

/// Random sequences of the ownership protocol's steps through the Python, by
/// `tests/protocol.py`, each matching what the model says each step returns.
#[test]
fn api_python_protocol() {
	python_protocol(&protocol::scripts(0, 40, 100, protocol::Profile::PYTHON), "scripts");
}

/// Longer Python protocol scripts from other seeds, as the nightly runs them.
#[test]
#[ignore = "slow: just ffi protocol"]
fn api_python_protocol_nightly() {
	python_protocol(&protocol::scripts(40, 1000, 400, protocol::Profile::PYTHON), "nightly");
}

fn python_protocol(scripts: &[protocol::Script], dir: &str) {
	let python = std::env::var_os("PYTHON").unwrap_or_else(|| "python3".into());
	let script = manifest_dir().join("tests").join("protocol.py");
	protocol::check(
		&scratch().join("api").join("python-protocol").join(dir),
		scripts,
		&[api_python_dir(), &script],
		|_| {
			let mut cmd = Command::new(&python);
			// As `api_python` runs its script: off the path, in dev mode, warnings as errors.
			cmd.args(["-P", "-X", "dev", "-W", "error"])
				.arg(&script)
				.env("PYTHONPATH", api_python_dir());
			cmd
		},
	);
}

/// The api fixture's Python, and `tests/api_types.py` calling it as a typed caller does,
/// pass mypy and pyright, both strict, at the oldest CPython its extension loads in, and
/// `tests/bare_builtins.py` finds it reading no builtin by its bare name. Apart from
/// `api_python`, which the runners without the dev shell's checkers run alone.
#[test]
fn api_py_types() {
	let dir = scratch().join("api").join("python-types");
	let module = dir.join("api.py");
	let caller = dir.join("api_types.py");
	copy_python(api_export(), "api", &dir);
	step::copy(&manifest_dir().join("tests").join("api_types.py"), &caller);
	run(
		Command::new(std::env::var_os("PYTHON").unwrap_or_else(|| "python3".into()))
			.arg("-I")
			.arg(manifest_dir().join("tests").join("bare_builtins.py"))
			.arg(&module),
	);
	// Rooted in `dir`, so `import api` finds the module rather than `tests/api.py`.
	let config = dir.join("pyrightconfig.json");
	step::copy(&manifest_dir().join("tests").join("pyright.json"), &config);
	// rust2_std too, which the module's own hash leaves out.
	let std = dir.join("rust2_std");
	let mut mypy = Command::new("mypy");
	mypy.args(["--strict", "--python-version", "3.11", "--cache-dir"])
		.arg(if cfg!(target_os = "linux") {
			PathBuf::from("/dev/null")
		} else {
			scratch().join("mypy")
		})
		.args([&module, &caller, &std]);
	// npm installs a batch launcher on Windows.
	let mut pyright = Command::new(if cfg!(windows) { "pyright.cmd" } else { "pyright" });
	pyright.arg("-p").arg(&config).args([&module, &caller, &std]);
	for (checker, mut cmd) in [("mypy", mypy), ("pyright", pyright)] {
		let step = Step {
			tests: &crate::TESTS,
			stamp: &dir.join(format!("{checker}.stamp")),
			reads: &[&module, &caller, &config, &std],
			writes: &[],
		};
		if checker == "mypy" {
			step.compile(&mut cmd);
		} else {
			// Node uses io_uring, which cannot supply a complete trace.
			step.run(&mut cmd);
		}
	}
}

/// The contract a Kotlin file checks its library against.
fn kotlin_contract(kotlin: &Path) -> u64 {
	let kotlin = std::fs::read_to_string(kotlin).unwrap();
	let at = kotlin
		.find("__contract().toULong() == 0x")
		.expect("the Kotlin checks its contract");
	let hex = &kotlin[at..].split("0x").nth(1).expect("a hex contract")[..16];
	u64::from_str_radix(hex, 16).unwrap()
}

/// The generated Swift, built as the module `Api` with warnings as errors in Swift 6's
/// language mode and type-checked in Swift 5's, which moq's package builds in, runs
/// `tests/api.swift`'s script, its futures, and what releasing frees, then fails loud on
/// each broken contract and on a library of another contract. Each contract Swift's
/// compiler checks, a move or a borrow, fails to compile instead.
#[test]
fn api_swift() {
	let SwiftApi {
		dir,
		module,
		include,
		source,
		collections,
		built,
		std,
		swiftmodule,
		lib,
	} = swift_api();
	let api = api_host();
	// The Clang module the test and the contract program import on Linux.
	let nodump = manifest_dir().join("tests").join("nodump");
	step::parallel(vec![
		Box::new(|| {
			// The test's executor preference is macOS 15's.
			let exe = dir.join("swift-api");
			let test = manifest_dir().join("tests").join("api.swift");
			let script = swift_transcript();
			let step = Step {
				tests: &crate::TESTS,
				stamp: &step::stamp(&exe),
				reads: &[
					&test,
					&script,
					&nodump,
					&module,
					&include,
					&built,
					&std,
					&swiftmodule,
					&lib,
					&api.staticlib,
				],
				writes: &[&exe],
			};
			step.run(
				swiftc(&module, 15)
					.args(["-parse-as-library", "-I"])
					.arg(&dir)
					.arg(&test)
					.arg(&script)
					.arg(&lib)
					.args(&collections)
					.arg(&api.staticlib)
					.args(&api.native)
					.arg("-o")
					.arg(&exe),
			);
			let swift = native_case(&exe, None, true);
			assert_eq!(
				String::from_utf8_lossy(&swift.stdout),
				native::transcript(),
				"the Swift transcript differs from the native one"
			);
			native_case(&exe, Some("checks"), true);
			native_case(&exe, Some("futures"), true);
			let payloads = native_case(&exe, Some("payloads"), true);
			assert_eq!(
				String::from_utf8_lossy(&payloads.stdout),
				native::payloads(),
				"the Swift payloads differ from the native ones"
			);
			let outputs = native_case(&exe, Some("outputs"), true);
			assert_eq!(
				printed(&outputs),
				native::outputs(),
				"the Swift outputs differ from the native ones"
			);
			native_case(&exe, Some("owned"), true);
			native_case(&exe, Some("shared"), true);
			// What only wasm32 has, a program of its own, which the test leaves out so that it
			// compiles against the release builder's export, which has no wasm32.
			let targets_test = manifest_dir().join("tests").join("targets.swift");
			let targets = dir.join("swift-targets");
			let step = Step {
				tests: &crate::TESTS,
				stamp: &step::stamp(&targets),
				reads: &[
					&targets_test,
					&nodump,
					&module,
					&include,
					&built,
					&std,
					&swiftmodule,
					&lib,
					&api.staticlib,
				],
				writes: &[&targets],
			};
			step.run(
				swiftc(&module, 15)
					.args(["-parse-as-library", "-I"])
					.arg(&dir)
					.arg(&targets_test)
					.arg(&lib)
					.args(&collections)
					.arg(&api.staticlib)
					.args(&api.native)
					.arg("-o")
					.arg(&targets),
			);
			native_case(&targets, None, true);
			for (program, case, message) in [
				(&exe, "outlived", outlived!("Meter.count")),
				(&exe, "witness", "Refusal.description: Refusal is closed"),
				(
					&targets,
					"variant",
					"api_Platform.Wasm: it is not on this library's target",
				),
				(
					&targets,
					"plain variant",
					"api_Family.Wasm: it is not on this library's target",
				),
				(
					&targets,
					"debug",
					"Booth.debugDescription: it is not on this library's target",
				),
				(&targets, "eq", "Booth.==: it is not on this library's target"),
			] {
				let output = native_case(program, Some(case), false);
				failed(&output, &format!("Swift {case}"));
				let stderr = String::from_utf8_lossy(&output.stderr);
				assert!(stderr.contains(message), "Swift {case} printed {stderr}");
			}
		}),
		Box::new(|| {
			// The same Swift, with another contract than the library's in place of its own, refuses
			// it at the first call.
			let generated = std::fs::read_to_string(&source).unwrap();
			let at = generated
				.find("let expected: Swift.UInt64 = 0x")
				.expect("the Swift checks its contract")
				+ "let expected: Swift.UInt64 = 0x".len();
			let mut mismatched = generated.clone();
			let digit = if &generated[at..at + 1] == "0" { "1" } else { "0" };
			mismatched.replace_range(at..at + 1, digit);
			let contract = dir.join("contract");
			let (swift, main) = (contract.join("api.swift"), contract.join("main.swift"));
			step::write(&swift, mismatched);
			// Non-dumpable before the check fails, as `broken` is.
			step::write(
				&main,
				"#if os(Linux)\nimport Glibc\nimport NoDump\n\nif nodump() != 0 {\n\tperror(\"prctl\")\n\texit(1)\n}\n#endif\n_ = dropped()\n",
			);
			let exe = contract.join("swift-contract");
			let step = Step {
				tests: &crate::TESTS,
				stamp: &step::stamp(&exe),
				reads: &[&swift, &main, &nodump, &module, &include, &built, &std, &api.staticlib],
				writes: &[&exe],
			};
			step.run(
				swiftc(&module, 13)
					.args(["-module-name", "Api"])
					.arg(&swift)
					.arg(&main)
					.args(&collections)
					.arg(&api.staticlib)
					.args(&api.native)
					.arg("-o")
					.arg(&exe),
			);
			let output = native_case(&exe, None, false);
			failed(&output, "a mismatched contract");
			let stderr = String::from_utf8_lossy(&output.stderr);
			assert!(
				stderr.contains("api.swift and the library are from different builds"),
				"a mismatched contract printed {stderr}"
			);
		}),
		Box::new(|| {
			// Each in a build of its own, since the first error stops the rest; move checking runs
			// on SIL, which type-checking alone skips.
			let test = manifest_dir().join("tests").join("api_strict.swift");
			for (case, message) in [
				("WRONG_ERROR", "cannot be converted to error type"),
				("SHARED_MUTATION", "has no member 'retitle'"),
				("MOVED", "'c' used after consume"),
				("BOXED_MOVED", "'tail' used after consume"),
				(
					"LENT_MOVED",
					"missing reinitialization of inout parameter 'counter' after consume",
				),
				("LENT_KEPT", "implicit conversion to 'Tally?' is consuming"),
				("SPAN_KEPT", "lifetime-dependent variable 'kept' escapes its scope"),
			] {
				let step = Step {
					tests: &crate::TESTS,
					stamp: &dir.join(format!("{case}.stamp")),
					reads: &[&test, &module, &include, &built, &std, &swiftmodule],
					writes: &[],
				};
				let output = step.output(
					swiftc(&module, 15)
						.args(["-parse-as-library", "-wmo", "-emit-sil", "-o"])
						.arg(dir.join(format!("{case}.sil")))
						.args(["-I"])
						.arg(&dir)
						.arg(format!("-D{case}"))
						.arg(&test),
				);
				assert!(!output.status.success(), "Swift {case} compiled");
				let stderr = String::from_utf8_lossy(&output.stderr);
				assert!(stderr.contains(message), "Swift {case} printed {stderr}");
			}
		}),
		Box::new(|| {
			let step = Step {
				tests: &crate::TESTS,
				stamp: &dir.join("typecheck.stamp"),
				reads: &[&module, &include, &built, &std],
				writes: &[],
			};
			step.run(
				swiftc(&module, 13)
					.args(["-swift-version", "5", "-typecheck"])
					.arg(&source),
			);
		}),
	]);
}

/// `tests/api.swift`'s script, its futures, and what releasing frees, under
/// ThreadSanitizer, against the glue built under it: it catches a race between a wake on
/// Rust's thread and the task it resumes, or an executor's job and a release.
#[test]
#[ignore = "needs the nightly's rust-src and Swift's ThreadSanitizer: just ffi sanitize"]
fn api_swift_tsan() {
	let (glue, native) = sanitized_glue("thread");
	let dir = scratch().join("api").join("swift-thread");
	let module = api_export().join("swift");
	let collections = swift_libs();
	let (swiftmodule, lib) = (dir.join("Api.swiftmodule"), dir.join("libApi.a"));
	std::fs::create_dir_all(&dir).unwrap();
	run(swiftc(&module, 13)
		.args([
			"-sanitize=thread",
			"-swift-version",
			"6",
			"-parse-as-library",
			"-module-name",
			"Api",
		])
		.args(["-emit-module", "-emit-module-path"])
		.arg(&swiftmodule)
		.args(["-emit-library", "-static", "-o"])
		.arg(&lib)
		.arg(module.join("api.swift")));
	let exe = dir.join("api-test");
	run(swiftc(&module, 15)
		.args(["-sanitize=thread", "-parse-as-library", "-I"])
		.arg(&dir)
		.arg(manifest_dir().join("tests").join("api.swift"))
		.arg(swift_transcript())
		.arg(&lib)
		.args(&collections)
		.arg(&glue)
		.args(&native)
		.arg("-o")
		.arg(&exe));
	// What Swift's own runtime and Dispatch do goes unchecked, as Darwin's default has it:
	// they are uninstrumented, so TSan would miss the atomics that order a task's frame
	// before its runtime frees it, and report that free as a race.
	let env = [("TSAN_OPTIONS", "halt_on_error=1:ignore_noninstrumented_modules=1")];
	let output = run(Command::new(&exe).envs(env));
	assert_eq!(
		String::from_utf8_lossy(&output.stdout),
		native::transcript(),
		"the Swift transcript under ThreadSanitizer differs from the native one"
	);
	for case in ["checks", "futures", "owned", "shared"] {
		run(Command::new(&exe).arg(case).envs(env));
	}
}

/// The Swift script generated from the transcript, which `tests/api.swift` calls.
fn swift_transcript() -> PathBuf {
	generated("swift", "transcript.swift", &transcript::swift::emit(transcript())).join("transcript.swift")
}

/// The api fixture's Swift, built as the module `Api` in Swift 6's language mode.
struct SwiftApi {
	dir: PathBuf,
	/// The generated Swift's directory, with the C header's module map.
	module: PathBuf,
	include: PathBuf,
	source: PathBuf,
	/// swift-collections' and `Rust2Std`'s libraries, and where each was built.
	collections: Vec<PathBuf>,
	built: PathBuf,
	std: PathBuf,
	swiftmodule: PathBuf,
	lib: PathBuf,
}

fn swift_api() -> SwiftApi {
	let dir = scratch().join("api").join("swift");
	let module = api_export().join("swift");
	let include = api_export().join("include");
	let source = module.join("api.swift");
	let collections = swift_libs();
	let (built, std) = (collections_dir(), std_swift_dir());
	let (swiftmodule, lib) = (dir.join("Api.swiftmodule"), dir.join("libApi.a"));
	let step = Step {
		tests: &crate::TESTS,
		stamp: &dir.join("Api.stamp"),
		reads: &[&module, &include, &built, &std],
		writes: &[&swiftmodule, &lib],
	};
	// Once, under a lock: the Swift tests share its outputs, which a second build running
	// beside the first would remove.
	static BUILT: OnceLock<()> = OnceLock::new();
	TESTS.once(&BUILT, "swift", || {
		std::fs::create_dir_all(&dir).unwrap();
		step.run(
			swiftc(&module, 13)
				.args(["-swift-version", "6", "-parse-as-library", "-module-name", "Api"])
				.args(["-emit-module", "-emit-module-path"])
				.arg(&swiftmodule)
				.args(["-emit-library", "-static", "-o"])
				.arg(&lib)
				.arg(&source),
		);
	});
	SwiftApi {
		dir,
		module,
		include,
		source,
		collections,
		built,
		std,
		swiftmodule,
		lib,
	}
}

/// Random sequences of the ownership protocol's steps through the Swift, by
/// `tests/protocol.swift`, each matching what the model says each step returns: none Swift's
/// compiler would refuse, and each future an async call awaited as it is made.
#[test]
fn api_swift_protocol() {
	swift_protocol(&protocol::scripts(
		0,
		PROTOCOL_SEEDS,
		PROTOCOL_STEPS,
		protocol::Profile::SWIFT,
	));
}

/// Longer protocol scripts through the Swift, as the nightly runs them.
#[test]
#[ignore = "slow: just ffi protocol"]
fn api_swift_protocol_nightly() {
	swift_protocol(&protocol::scripts(PROTOCOL_SEEDS, 5000, 400, protocol::Profile::SWIFT));
}

fn swift_protocol(scripts: &[protocol::Script]) {
	let api = api_host();
	let swift = swift_api();
	let dir = scratch().join("api").join("protocol-swift");
	let exe = dir.join(format!("protocol{EXE_SUFFIX}"));
	let src = manifest_dir().join("tests").join("protocol.swift");
	let step = Step {
		tests: &crate::TESTS,
		stamp: &step::stamp(&exe),
		reads: &[
			&src,
			&swift.module,
			&swift.include,
			&swift.built,
			&swift.std,
			&swift.swiftmodule,
			&swift.lib,
			&api.staticlib,
		],
		writes: &[&exe],
	};
	std::fs::create_dir_all(&dir).unwrap();
	// Its executor preference is macOS 15's.
	step.run(
		swiftc(&swift.module, 15)
			.args(["-parse-as-library", "-I"])
			.arg(&swift.dir)
			.arg(&src)
			.arg(&swift.lib)
			.args(&swift.collections)
			.arg(&api.staticlib)
			.args(&api.native)
			.arg("-o")
			.arg(&exe),
	);
	protocol::check_all(&dir.join("scripts"), scripts, &[], || Command::new(&exe));
}

/// Node's script running the WASI program its first argument names.
const WASI_MAIN: &str = "import { WASI } from 'node:wasi';\n\
	import { readFileSync } from 'node:fs';\n\
	const wasi = new WASI({ version: 'preview1', args: [], env: {}, returnOnExit: false });\n\
	const module = await WebAssembly.compile(readFileSync(process.argv[1]));\n\
	wasi.start(await WebAssembly.instantiate(module, wasi.getImportObject()));\n";

/// The fixture's script compiled for wasm32-wasip1 and run under Node's WASI: native Rust on
/// the target the web binding serves, whose `usize` is 32 bits.
fn wasm_transcript() -> &'static str {
	static OUTPUT: OnceLock<String> = OnceLock::new();
	TESTS.once(&OUTPUT, "api-wasi", || {
		let target = scratch().join("api/transcript-wasm");
		wasi_reference(
			&fixture_reads(),
			api_example("build", "transcript")
				.args(["--target", WEB, "--target-dir"])
				.arg(&target),
			&target.join(WEB).join("debug/examples/transcript.wasm"),
		)
	})
}

// Cargo owns the module. A runner change only invalidates the Node step.
fn wasi_reference(reads: &[PathBuf], build: &mut Command, wasm: &Path) -> String {
	let reads: Vec<_> = reads.iter().map(PathBuf::as_path).collect();
	Step {
		tests: &TESTS,
		stamp: &step::stamp(wasm),
		reads: &reads,
		writes: &[wasm],
	}
	.update(build);
	let output = Step {
		tests: &TESTS,
		stamp: &wasm.with_extension("wasi.stamp"),
		reads: &[wasm],
		writes: &[],
	}
	.run(
		Command::new("node")
			.args(["--no-warnings", "--input-type=module", "-e", WASI_MAIN])
			.arg(wasm),
	);
	printed(&output)
}

#[derive(serde::Serialize, serde::Deserialize)]
struct Web {
	dir: PathBuf,
	wasm: PathBuf,
}

fn web() -> &'static Web {
	static WEB_BUILT: OnceLock<Web> = OnceLock::new();
	TESTS.once(&WEB_BUILT, "web", || {
		let dir = scratch().join("api").join("web");
		let target = scratch().join("api").join("glue-web");
		let built = run(cargo()
			.args([
				"build",
				"--quiet",
				"--locked",
				"--message-format=json",
				"--manifest-path",
			])
			.arg(api_export().join("Cargo.toml"))
			.arg("--target-dir")
			.arg(&target)
			.args(["--target", WEB, "--features", "web"])
			.env("RUSTFLAGS", format!("-D warnings {WEB_RUSTFLAGS}")));
		let proof = std::fs::read_to_string(api_export().join("build.rs")).unwrap();
		assert!(
			proof.contains("simd128"),
			"the export's proof of {WEB} lacks {WEB_RUSTFLAGS}, so its module builds unproven"
		);
		// Built under the profile, features, and flags its export checked, it is proven.
		assert!(
			proven(&built),
			"the module built as {WEB}'s export checked it is unproven"
		);
		step::mirror(&api_export().join("web"), &dir.join("web"));
		install_std(&dir);
		step::copy(&manifest_dir().join("tests").join("api.ts"), &dir.join("api.ts"));
		let scripts = generated(
			"typescript",
			"transcript.ts",
			&transcript::typescript::emit(transcript(), transcript::typescript::Binding::Web),
		);
		step::copy(&scripts.join("transcript.ts"), &dir.join("transcript.ts"));
		step::copy(
			&manifest_dir().join("tests").join("protocol.ts"),
			&dir.join("protocol.ts"),
		);
		step::copy(
			&manifest_dir().join("tests").join("ts_surface.ts"),
			&dir.join("ts_surface.ts"),
		);
		step::write(&dir.join("tsconfig.json"), TSCONFIG);
		Web {
			dir,
			wasm: target.join(WEB).join("debug").join("api.wasm"),
		}
	})
}

/// Whether a glue build's build script, in its `--message-format=json` output, set
/// `cfg(rust2_ffi_proven)`, the check's proof that its leaves are leaves.
fn proven(built: &Output) -> bool {
	String::from_utf8_lossy(&built.stdout).lines().any(|line| {
		let message: serde_json::Value = serde_json::from_str(line).unwrap();
		message["reason"] == "build-script-executed"
			&& (message["cfgs"].as_array().unwrap().iter())
				.any(|cfg| cfg.as_str().unwrap().starts_with("rust2_ffi_proven"))
	})
}

/// `@rust2/std` as this rust2-ffi holds it, which `--std` writes: the package every web and
/// Node binding imports, as npm installs it.
fn std_web() -> &'static Path {
	static BUILT: OnceLock<PathBuf> = OnceLock::new();
	TESTS.once(&BUILT, "std", || {
		let dir = scratch().join("std");
		run(rust2_ffi().arg("--std").arg(&dir));
		dir.join("web")
	})
}

/// `@rust2/std` installed into `dir`, as npm installs it into a caller's project, from this
/// rust2-ffi's own copy, with a `package.json` beside it, through which Deno resolves it.
fn install_std(dir: &Path) {
	step::mirror(std_web(), &dir.join("node_modules").join("@rust2").join("std"));
	let manifest = dir.join("package.json");
	if !manifest.exists() {
		step::write(&manifest, "{ \"type\": \"module\", \"private\": true }\n");
	}
}

/// What a run of `tests/api.ts` did: whether it finished, and what it printed.
struct Ran {
	ok: bool,
	stdout: String,
	stderr: String,
}

impl From<Output> for Ran {
	fn from(output: Output) -> Self {
		Self {
			ok: output.status.success(),
			stdout: String::from_utf8_lossy(&output.stdout).into_owned(),
			stderr: String::from_utf8_lossy(&output.stderr).into_owned(),
		}
	}
}

/// A run of a program over `reads`, which hold what it runs and loads besides its runtime,
/// as a step that writes nothing: replayed while the program, its arguments, directory,
/// environment, and `reads` are unchanged, keeping only the outcome `success` expects. Its
/// stamp is `runs/<name>`, which no other run shares. A `scheduled` run reruns under
/// `RUST2_FRESH`, as [`Step::scheduled`] says: each run of a binding's cases is, as most race
/// threads (its `threads`, Kotlin's `owned`, Python's `futures`), and telling those apart
/// case by case would be one more thing to keep right for nothing, since only the nightly
/// pays for it.
fn replayed(name: &str, reads: &[&Path], cmd: &mut Command, success: bool, scheduled: bool) -> Output {
	let stamp = scratch().join("runs").join(format!("{}.stamp", name.replace(' ', "-")));
	let mut step = Step {
		tests: &crate::TESTS,
		stamp: &stamp,
		reads,
		writes: &[],
	};
	if scheduled {
		step = step.scheduled();
	}
	match success {
		true if !scheduled && cmd.get_program() == "tsc" => step.compile(cmd),
		true => step.run(cmd),
		false => step.output(cmd),
	}
}

/// What a test driver prints on stdout before each case of a batch it runs, then the case's
/// name and a line break: the ASCII record separator, which no case prints.
const CASE: &str = "\u{1e}case ";

/// The arguments that run `cases` in order in one process of a test driver: `batch` and
/// their names, `transcript` naming the script the driver runs given none. Only cases that
/// neither count drops across a collection nor race first use share one, as an earlier case
/// would leave garbage for the collector and first use done; the transcript runs first, so
/// it sees the state a process starts with, then those whose output is compared, before an
/// uncompared one could print into theirs.
fn batch<'a>(cases: &[&'a str]) -> Vec<&'a str> {
	std::iter::once("batch").chain(cases.iter().copied()).collect()
}

/// What each of `cases` printed on stdout, by its name, in `output`, a run of them that
/// succeeded as [`batch`] makes. `what` names the run.
fn batched<'a>(what: &str, output: &Output, cases: &[&'a str]) -> BTreeMap<&'a str, String> {
	let stdout = printed(output);
	let mut parts = stdout.split(CASE);
	assert_eq!(parts.next(), Some(""), "{what} printed before its first case");
	let ran: Vec<(&str, &str)> = parts.map(|part| part.split_once('\n').unwrap_or((part, ""))).collect();
	let names: Vec<&str> = ran.iter().map(|(name, _)| *name).collect();
	assert_eq!(names, cases, "{what} ran other cases than its batch's");
	cases
		.iter()
		.copied()
		.zip(ran.into_iter().map(|(_, printed)| printed.to_string()))
		.collect()
}

/// The cases of `tests/api.ts`, and of `tests/node.ts`, that run in one process of a
/// runtime, as [`batch`] says: the rest count what the collector or a teardown frees, or,
/// as Node's `futures` does, load another copy of the binding.
const SHARED_CASES: [&str; 7] = [
	"transcript",
	"payloads",
	"outputs",
	"refs",
	"closed",
	"bounds",
	"checks",
];

/// The cases of `tests/api.ts` that must pass, after its transcript: `owned`, `bytes`, and
/// `unload collected` check what the garbage collector frees, so only a runtime exposing it
/// runs them.
const WEB_CASES: [&str; 9] = [
	"futures",
	"owned",
	"closed",
	"bytes",
	"bounds",
	"grown",
	"checks",
	"unload",
	"unload collected",
];

/// The cases of `tests/api.ts` that break a contract, each failing with its message.
const WEB_BROKEN: [(&str, &str); 10] = [
	(
		"broken batch",
		"a closure: a call into JavaScript threw RangeError: after lowering the payload",
	),
	("moved", "Counter.get: a handle's value was moved out"),
	("boxed moved", "Node.sum: a handle's value was moved out"),
	("lent kept", "Counter is closed"),
	(
		"lent moved",
		"a closure: a call into JavaScript threw Error: Counter.intoLabel: a handle a call lent is borrowed exclusively or moved out, or a shared borrow is used as a &mut one",
	),
	(
		"callback threw",
		"api::Log::log: a call into JavaScript threw Error: a log failed",
	),
	(
		"closure threw",
		"a closure: a call into JavaScript threw Error: a poll failed",
	),
	("later poll trapped", "api_tail: a reader read more than it was asked"),
	("reader threw", "api_tail: a reader read more than it was asked"),
	("outlived", outlived!("Meter.count")),
];

/// Checks what `tests/api.ts` did on `runtime`, `ran` naming each case's run: it printed
/// what native Rust prints on the binding's target, passed each of `cases`, and failed each
/// broken one with its message.
fn web_checks(runtime: &str, cases: &[&str], ran: &mut dyn FnMut(Option<&str>) -> Ran) {
	let transcript = ran(None);
	assert!(transcript.ok, "{runtime}'s transcript failed:\n{}", transcript.stderr);
	assert_eq!(
		transcript.stdout,
		wasm_transcript(),
		"{runtime}'s transcript differs from native Rust's on {WEB}"
	);
	for &case in cases {
		let run = ran(Some(case));
		assert!(run.ok, "{runtime}'s {case} failed:\n{}{}", run.stdout, run.stderr);
		if case == "bytes" {
			assert_eq!(
				run.stdout,
				native::byte_fields(),
				"{runtime}'s byte fields differ from native Rust's"
			);
		}
	}
	let payloads = ran(Some("payloads"));
	assert!(payloads.ok, "{runtime}'s payloads failed:\n{}", payloads.stderr);
	assert_eq!(
		payloads.stdout,
		undropped(native::payloads()),
		"{runtime}'s payloads differ from the native ones"
	);
	let outputs = ran(Some("outputs"));
	assert!(outputs.ok, "{runtime}'s outputs failed:\n{}", outputs.stderr);
	assert_eq!(
		outputs.stdout,
		native::outputs(),
		"{runtime}'s outputs differ from the native ones"
	);
	let refs = ran(Some("refs"));
	assert!(refs.ok, "{runtime}'s refs failed:\n{}", refs.stderr);
	assert_eq!(
		refs.stdout,
		native::refs(),
		"{runtime}'s refs differ from the native ones"
	);
	for (case, message) in WEB_BROKEN {
		let run = ran(Some(case));
		assert!(!run.ok, "{runtime}'s {case} did not fail");
		assert!(
			run.stderr.contains(message),
			"{runtime}'s {case} printed {}",
			run.stderr
		);
		// A case checking what follows the failure says it got that far.
		if case == "later poll trapped" {
			assert!(
				run.stdout.contains("later poll checked"),
				"{runtime}'s {case} printed {}",
				run.stdout
			);
		}
	}
}

/// The lines of `payloads`, native Rust's, but the drop of each input: a promise JavaScript
/// passes has no hook that says when Rust drops it.
fn undropped(payloads: &str) -> String {
	(payloads.lines())
		.filter(|line| !line.starts_with("drop "))
		.map(|line| format!("{line}\n"))
		.collect()
}

/// `tests/api.ts`'s script on `runtime`, Node, Deno, or Bun, with `args`, from beside the
/// binding.
fn web_script(runtime: &str, args: &[&str]) -> Command {
	let web = web();
	let mut cmd = Command::new(runtime);
	if runtime == "deno" {
		// Its cache in the test's own directory, and its errors without color, as matched.
		cmd.args(["run", "--allow-read", "--allow-env"])
			.env("DENO_DIR", scratch().join("deno"))
			.env("DENO_NO_UPDATE_CHECK", "1")
			.env("NO_COLOR", "1");
	}
	cmd.arg("api.ts")
		.args(args)
		.current_dir(&web.dir)
		.env("RUST2_WASM", &web.wasm);
	cmd
}

/// Random sequences of the ownership protocol's steps through the web binding on Node and
/// on Deno, by `tests/protocol.ts`, each matching what the model says each step returns.
#[test]
fn api_web_protocol() {
	for runtime in ["node", "deno"] {
		web_protocol(runtime, "scripts", 0, PROTOCOL_SEEDS, PROTOCOL_STEPS);
	}
}

/// Longer protocol scripts from other seeds through the web binding on Node, as the
/// nightly runs them.
#[test]
#[ignore = "slow: just ffi protocol"]
fn api_web_protocol_nightly() {
	web_protocol("node", "nightly", PROTOCOL_SEEDS, 5000, 400);
}

/// `count` scripts from `first` of `steps` each, through `tests/protocol.ts` in processes
/// of `runtime`, Node or Deno, a batch of `check_all`'s each.
fn web_protocol(runtime: &str, name: &str, first: u64, count: u64, steps: usize) {
	let web = web();
	let scripts = protocol::scripts(first, count, steps, protocol::Profile::TS);
	let driver = || {
		let mut cmd = Command::new(runtime);
		match runtime {
			"deno" => cmd
				.args(["run", "--allow-read", "--allow-write", "--allow-env"])
				.env("DENO_DIR", scratch().join("deno"))
				.env("DENO_NO_UPDATE_CHECK", "1")
				.env("NO_COLOR", "1"),
			_ => cmd.arg("--no-warnings"),
		};
		cmd.arg("protocol.ts")
			.current_dir(&web.dir)
			.env("RUST2_WASM", &web.wasm);
		cmd
	};
	let dir = scratch().join("api").join("web-protocol").join(runtime).join(name);
	protocol::check_all(&dir, &scripts, &[&web.dir, &web.wasm], driver);
}

/// The generated TypeScript runs `tests/api.ts`'s script on Node, Deno, and Bun, over the
/// module the crate's `web` feature builds for wasm32-wasip1: it prints what native Rust
/// prints on that target, then checks its futures, what disposing and the garbage collector
/// free, what a closed object refuses, how bytes cross, and what a call lent bytes reads once
/// memory grows, and fails loud on each contract it breaks; a binding of another contract
/// refuses the module, and one of std ABI 1 fails at import.
#[test]
fn api_web() {
	let web = web();
	let dir = &web.dir;
	replayed("tsc/web", &[dir], Command::new("tsc").arg("-p").arg(dir), true, false);
	replayed(
		"deno/web",
		&[dir],
		Command::new("deno")
			.args(["check", "api.ts", "protocol.ts"])
			.current_dir(dir)
			.env("DENO_DIR", scratch().join("deno"))
			.env("DENO_NO_UPDATE_CHECK", "1")
			.env("NO_COLOR", "1"),
		true,
		false,
	);
	for runtime in ["node", "deno", "bun"] {
		// Each run replays while the staged directory and the module are unchanged.
		let ran = |name: &str, args: &[&str], success: bool| {
			let name = format!("web/{runtime}-{name}");
			replayed(
				&name,
				&[&web.dir, &web.wasm],
				&mut web_script(runtime, args),
				success,
				true,
			)
		};
		let output = ran("batch", &batch(&SHARED_CASES), true);
		let mut printed = batched(&format!("{runtime}'s batch"), &output, &SHARED_CASES);
		web_checks(runtime, &WEB_CASES, &mut |case| {
			let case = case.unwrap_or("transcript");
			match printed.remove(case) {
				Some(stdout) => Ran {
					ok: true,
					stdout,
					stderr: String::new(),
				},
				None => ran(case, &[case], !WEB_BROKEN.iter().any(|(broken, _)| *broken == case)).into(),
			}
		});
	}

	// The same binding, with another contract than the module's in place of its own,
	// refuses it as it loads. Beside the staged directory, not in it: the steps that read it
	// would rerun after each change to these.
	let contract = scratch().join("api").join("web-contract");
	step::mirror(&api_export().join("web"), &contract.join("web"));
	install_std(&contract);
	let index = contract.join("web").join("index.ts");
	let source = std::fs::read_to_string(api_export().join("web").join("index.ts")).unwrap();
	let at = source.find("contract: 0x").expect("the binding checks its contract") + "contract: 0x".len();
	let mut mismatched = source.clone();
	let digit = if &source[at..at + 1] == "0" { "1" } else { "0" };
	mismatched.replace_range(at..at + 1, digit);
	step::write(&index, mismatched);
	step::write(
		&contract.join("main.ts"),
		"import { readFileSync } from \"node:fs\";\nimport * as api from \"./web/index.ts\";\n\nawait api.load(readFileSync(process.env.RUST2_WASM!));\n",
	);
	let output = Command::new("node")
		.arg("main.ts")
		.current_dir(&contract)
		.env("RUST2_WASM", &web.wasm)
		.output()
		.unwrap();
	assert!(!output.status.success(), "a mismatched contract loaded");
	let stderr = String::from_utf8_lossy(&output.stderr);
	assert!(
		stderr.contains("index.ts and the module are from different builds"),
		"a mismatched contract printed {stderr}"
	);

	// A binding of std ABI 1, whose runtime imports `bytesRead`, fails at import against
	// this `@rust2/std` rather than take another library's copy for its own buffer.
	let abi1 = scratch().join("api").join("web-std-abi1");
	step::mirror(&api_export().join("web"), &abi1.join("web"));
	install_std(&abi1);
	let rt = abi1.join("web").join("rt.ts");
	let source = std::fs::read_to_string(&rt).unwrap();
	assert!(source.contains("\tbytesArg,\n"), "the runtime imports bytesArg");
	step::write(&rt, source.replace("bytesArg", "bytesRead"));
	step::copy(&contract.join("main.ts"), &abi1.join("main.ts"));
	let output = Command::new("node")
		.arg("main.ts")
		.current_dir(&abi1)
		.env("RUST2_WASM", &web.wasm)
		.output()
		.unwrap();
	assert!(!output.status.success(), "a std ABI 1 runtime loaded");
	let stderr = String::from_utf8_lossy(&output.stderr);
	assert!(
		stderr.contains("does not provide an export named 'bytesRead'"),
		"a std ABI 1 runtime printed {stderr}"
	);
}

/// Two instances of the api fixture's module, each loaded through its own copy of the web
/// binding, as two exports in one page are, on Node, Deno, and Bun: by `tests/instances.ts`,
/// bytes one lends cross into the other as a copy in its memory, read the same, and stay the
/// lender's to free. When one drops the other's pending receive, the next message stays queued.
#[test]
fn web_instances() {
	let web = web();
	let dir = scratch().join("api").join("web-instances");
	for side in ["a", "b"] {
		step::mirror(&api_export().join("web"), &dir.join(side));
	}
	install_std(&dir);
	step::copy(
		&manifest_dir().join("tests").join("instances.ts"),
		&dir.join("instances.ts"),
	);
	step::copy(
		&manifest_dir().join("tests").join("call-cancel.ts"),
		&dir.join("call-cancel.ts"),
	);
	// `TSCONFIG`'s options, over the script and both bindings.
	let files = r#""include": ["api.ts", "transcript.ts", "protocol.ts", "ts_surface.ts", "web/*.ts"],
	"exclude": ["web/*.d.ts"]"#;
	assert!(TSCONFIG.contains(files), "TSCONFIG names the web test's files");
	let tsconfig = TSCONFIG.replace(
		files,
		r#""include": ["instances.ts", "a/*.ts", "b/*.ts"],
	"exclude": ["a/*.d.ts", "b/*.d.ts"]"#,
	);
	step::write(&dir.join("tsconfig.json"), tsconfig);
	replayed(
		"tsc/web-instances",
		&[&dir],
		Command::new("tsc").arg("-p").arg(&dir),
		true,
		false,
	);
	for runtime in ["node", "deno", "bun"] {
		let mut cmd = Command::new(runtime);
		if runtime == "deno" {
			cmd.args(["run", "--allow-read", "--allow-env"])
				.env("DENO_DIR", scratch().join("deno"))
				.env("DENO_NO_UPDATE_CHECK", "1")
				.env("NO_COLOR", "1");
		}
		let ran = run(cmd.arg("instances.ts").current_dir(&dir).env("RUST2_WASM", &web.wasm));
		assert_eq!(String::from_utf8_lossy(&ran.stdout), "ok\n", "{runtime}'s instances");
	}
}

/// The clock fixture's web binding, beside a copy of `tests/clock.ts` type-checked by `tsc`,
/// and the module the crate's `web` feature builds for wasm32-wasip1, whose C functions each
/// enter the module's own clock, which serves kio's timers.
#[derive(serde::Serialize, serde::Deserialize)]
struct ClockWeb {
	dir: PathBuf,
	wasm: PathBuf,
}

fn clock_web() -> &'static ClockWeb {
	static BUILT: OnceLock<ClockWeb> = OnceLock::new();
	TESTS.once(&BUILT, "clock-web", || {
		let root = scratch().join("clock");
		let out = root.join("out");
		export("clock", &out, &[WEB], &[]);
		let glue = std::fs::read_to_string(out.join("src").join("c.rs")).unwrap();
		assert!(glue.contains("crate::web::clock()"), "the C functions enter no clock");
		// It reaches no host module, so its binding carries none of their shims.
		let host = std::fs::read_to_string(out.join("web").join("host.ts")).unwrap();
		assert!(
			!host.contains("#region"),
			"the clock's binding carries host shims:\n{host}"
		);
		let target = root.join("glue-web");
		run(cargo()
			.args(["build", "--quiet", "--locked", "--manifest-path"])
			.arg(out.join("Cargo.toml"))
			.arg("--target-dir")
			.arg(&target)
			.args(["--target", WEB, "--features", "web"])
			.env("RUSTFLAGS", "-D warnings"));
		let dir = root.join("web");
		step::mirror(&out.join("web"), &dir.join("web"));
		install_std(&dir);
		step::copy(&manifest_dir().join("tests").join("clock.ts"), &dir.join("clock.ts"));
		let files = r#""include": ["api.ts", "transcript.ts", "protocol.ts", "ts_surface.ts", "web/*.ts"],"#;
		assert!(TSCONFIG.contains(files), "TSCONFIG names the web test's files");
		step::write(
			&dir.join("tsconfig.json"),
			TSCONFIG.replace(files, r#""include": ["clock.ts", "web/*.ts"],"#),
		);
		replayed(
			"tsc/web-clock",
			&[&dir],
			Command::new("tsc").arg("-p").arg(&dir),
			true,
			false,
		);
		ClockWeb {
			dir,
			wasm: target.join(WEB).join("debug").join("clock.wasm"),
		}
	})
}

/// kio's timers in a web module, which runs no Tokio reactor for kio's host timers, so they
/// arm on the module's own clock: the clock fixture's export, on Node, Deno, and Bun, by
/// `tests/clock.ts`, on a clock the script moves. An accept's deadline expires it with no
/// handshake and no poll after its first, armed as it is made or first polled; a handshake
/// before it wins; the timer follows the earliest deadline; and a cancelled accept leaves none.
#[test]
fn web_clock() {
	let web = clock_web();
	for runtime in ["node", "deno", "bun"] {
		let mut cmd = Command::new(runtime);
		if runtime == "deno" {
			cmd.args(["run", "--allow-read", "--allow-env"])
				.env("DENO_DIR", scratch().join("deno"))
				.env("DENO_NO_UPDATE_CHECK", "1")
				.env("NO_COLOR", "1");
		}
		let ran = run(cmd.arg("clock.ts").current_dir(&web.dir).env("RUST2_WASM", &web.wasm));
		assert_eq!(String::from_utf8_lossy(&ran.stdout), "ok\n", "{runtime}'s clock");
	}
}

/// The scripts that run the host fixture's web module: `tests/host.ts` its objects and
/// promises, and `tests/streams.ts` its streams.
const HOST_SCRIPTS: [&str; 2] = ["host", "streams"];

/// A fixture's web binding, beside a copy of each of its scripts under `tests/` type-checked
/// by `tsc`, and its module, as [`clock_web`] builds the clock fixture's.
#[derive(serde::Serialize, serde::Deserialize)]
struct HostWeb {
	dir: PathBuf,
	wasm: PathBuf,
}

/// The host fixture's [`HostWeb`]: it reaches the handle, promise, and streams host modules,
/// through `Js`'s drop, `JsPromise`, and rust2-web-streams.
fn host_web() -> &'static HostWeb {
	static BUILT: OnceLock<HostWeb> = OnceLock::new();
	TESTS.once(&BUILT, "host-web", || {
		fixture_web(
			"host",
			&HOST_SCRIPTS,
			&["rust2-web/handle@1", "rust2-web/promise@1", "rust2-web/streams@1"],
		)
	})
}

/// The message fixture's [`HostWeb`]: it reaches the handle host module, through `Js`'s
/// drop, and the message one, through rust2-web-message, but no promise.
fn message_web() -> &'static HostWeb {
	static BUILT: OnceLock<HostWeb> = OnceLock::new();
	TESTS.once(&BUILT, "message-web", || {
		fixture_web("message", &["message"], &["rust2-web/handle@1", "rust2-web/message@1"])
	})
}

/// The codecs fixture's [`HostWeb`]: it reaches the handle and promise host modules, and
/// rust2-web-codecs' own.
fn codecs_web() -> &'static HostWeb {
	static BUILT: OnceLock<HostWeb> = OnceLock::new();
	TESTS.once(&BUILT, "codecs-web", || {
		fixture_web(
			"codecs",
			&["codecs"],
			&["rust2-web/handle@1", "rust2-web/promise@1", "rust2-web/codecs@1"],
		)
	})
}

/// The transport fixture's [`HostWeb`]: it reaches the WebTransport, WebSocket, and fetch
/// host modules through rust2-web-transport, and the handle, promise, and streams ones
/// through what that holds, awaits, and reads.
fn transport_web() -> &'static HostWeb {
	static BUILT: OnceLock<HostWeb> = OnceLock::new();
	TESTS.once(&BUILT, "transport-web", || {
		fixture_web(
			"transport",
			&["transport"],
			&[
				"rust2-web/handle@1",
				"rust2-web/promise@1",
				"rust2-web/streams@1",
				"rust2-web/webtransport@1",
				"rust2-web/websocket@1",
				"rust2-web/fetch@1",
			],
		)
	})
}

/// Export `fixture` for the web, checking its binding's `host.ts` carries each host module
/// of `reached` once and no other, and build its module and glue beside `scripts`.
fn fixture_web(fixture: &str, scripts: &[&str], reached: &[&str]) -> HostWeb {
	let root = scratch().join(fixture);
	let out = root.join("out");
	export(fixture, &out, &[WEB], &[]);
	let host = std::fs::read_to_string(out.join("web").join("host.ts")).unwrap();
	for module in host_modules() {
		let region = format!("// #region host {module}\n");
		assert_eq!(
			host.matches(&region).count(),
			usize::from(reached.contains(&module.as_str())),
			"the {fixture} binding's host.ts carries {module} as often as it reaches it:\n{host}"
		);
	}
	let target = root.join("glue-web");
	run(cargo()
		.args(["build", "--quiet", "--locked", "--manifest-path"])
		.arg(out.join("Cargo.toml"))
		.arg("--target-dir")
		.arg(&target)
		.args(["--target", WEB, "--features", "web"])
		.env("RUSTFLAGS", format!("-D warnings {WEB_RUSTFLAGS}")));
	let dir = root.join("web");
	step::mirror(&out.join("web"), &dir.join("web"));
	install_std(&dir);
	let mut include = String::new();
	for script in scripts {
		let file = format!("{script}.ts");
		step::copy(&manifest_dir().join("tests").join(&file), &dir.join(&file));
		include.push_str(&format!(r#""{file}", "#));
	}
	let files = r#""include": ["api.ts", "transcript.ts", "protocol.ts", "ts_surface.ts", "web/*.ts"],"#;
	assert!(TSCONFIG.contains(files), "TSCONFIG names the web test's files");
	step::write(
		&dir.join("tsconfig.json"),
		TSCONFIG.replace(files, &format!(r#""include": [{include}"web/*.ts"],"#)),
	);
	replayed(
		&format!("tsc/web-{fixture}"),
		&[&dir],
		Command::new("tsc").arg("-p").arg(&dir),
		true,
		false,
	);
	HostWeb {
		dir,
		wasm: target.join(WEB).join("debug").join(format!("{fixture}.wasm")),
	}
}

/// The host fixture exported for this host instead, whose every binding but the web's leaves
/// out each function taking or returning a JavaScript object: the header declares none, and
/// the glue builds them only under its `web` feature, so the native library links though
/// what it keeps still drops one, which off the web never exists.
#[test]
fn host_native() {
	let root = scratch().join("host").join("native");
	let out = root.join("out");
	export("host", &out, &[], &[]);
	let header = std::fs::read_to_string(out.join("include").join("host.h")).unwrap();
	assert!(
		header.contains("host_release(") && header.contains("host_sleep("),
		"{header}"
	);
	for js in ["host_echo(", "host_copy(", "host_hold(", "host_close(", "host_within("] {
		assert!(!header.contains(js), "the header declares {js}");
	}
	let exports = std::fs::read_to_string(out.join("exports.txt")).unwrap();
	assert!(exports.lines().any(|line| line == "host_echo web"), "{exports}");
	run(cargo()
		.args(["build", "--quiet", "--locked", "--manifest-path"])
		.arg(out.join("Cargo.toml"))
		.arg("--target-dir")
		.arg(root.join("glue"))
		.args(["--features", "c"])
		.env("RUSTFLAGS", "-D warnings"));
}

/// Each host module the runtime's `host.ts` implements, by its region.
fn host_modules() -> Vec<String> {
	let host = std::fs::read_to_string(manifest_dir().join("wasm/runtime/host.ts")).unwrap();
	let modules: Vec<String> = (host.lines())
		.filter_map(|line| line.strip_prefix("// #region host "))
		.map(str::to_string)
		.collect();
	assert!(!modules.is_empty(), "host.ts implements no host module");
	modules
}

/// JavaScript objects and promises a crate holds through rust2-web-host, on Node, Deno, and
/// Bun, by `tests/host.ts`: an object crosses by its token both ways, checked by `instanceof`
/// as it crosses in, and Rust's drop frees the token or closes the object; a promise is a
/// future woken on a microtask, whose drop before it settles unsubscribes and cancels a
/// `std.Call`, which a deadline on the module's clock composes with, and which an unloaded
/// module never wakes.
#[test]
fn web_host() {
	host_script("host");
}

/// Streams a crate reads and writes through rust2-web-streams, on Node, Deno, and Bun, by
/// `tests/streams.ts`: bytes through a reader and a writer, each copied
/// once; whole chunks and objects; backpressure through `ready`; a read a cancelled call
/// leaves in flight, which the next takes; errors by their class; and a drop that cancels or
/// closes the stream, releases its lock, and leaves no token behind.
#[test]
fn web_streams() {
	host_script("streams");
}

/// Run `script`, one of [`HOST_SCRIPTS`], against the host fixture's web module on Node,
/// Deno, and Bun.
fn host_script(script: &str) {
	let web = host_web();
	for runtime in ["node", "deno", "bun"] {
		let mut cmd = Command::new(runtime);
		if runtime == "deno" {
			cmd.args(["run", "--allow-read", "--allow-env", "--v8-flags=--expose-gc"])
				.env("DENO_DIR", scratch().join("deno"))
				.env("DENO_NO_UPDATE_CHECK", "1")
				.env("NO_COLOR", "1");
		}
		let ran = run(cmd
			.arg(format!("{script}.ts"))
			.current_dir(&web.dir)
			.env("RUST2_WASM", &web.wasm));
		assert_eq!(String::from_utf8_lossy(&ran.stdout), "ok\n", "{runtime}'s {script}");
	}
}

/// Typed messages a crate posts and receives through rust2-web-message, on Node, Deno, and
/// Bun across a `MessageChannel`: each packs as the plain value TypeScript names and
/// returns exactly, a value of another shape fails to unpack, an object it holds is
/// transferred, detaching the sender's, and a dropped or unloaded receiver stops listening.
#[test]
fn web_message() {
	let web = message_web();
	for runtime in ["node", "deno", "bun"] {
		let mut cmd = Command::new(runtime);
		if runtime == "deno" {
			cmd.args(["run", "--allow-read", "--allow-env"])
				.env("DENO_DIR", scratch().join("deno"))
				.env("DENO_NO_UPDATE_CHECK", "1")
				.env("NO_COLOR", "1");
		}
		let ran = run(cmd.arg("message.ts").current_dir(&web.dir).env("RUST2_WASM", &web.wasm));
		assert_eq!(String::from_utf8_lossy(&ran.stdout), "ok\n", "{runtime}'s message");
	}
}

/// A loopback server a test's script reaches, which serves until its drop closes its stdin.
struct Server {
	child: std::process::Child,
	/// The JSON object it printed once it listened.
	listening: serde_json::Value,
}

impl Server {
	fn start(cmd: &mut Command) -> Self {
		use std::io::BufRead;
		let mut child = (cmd.stdin(std::process::Stdio::piped()))
			.stdout(std::process::Stdio::piped())
			.spawn()
			.unwrap_or_else(|e| panic!("{cmd:?}: {e}"));
		let mut line = String::new();
		std::io::BufReader::new(child.stdout.take().unwrap())
			.read_line(&mut line)
			.unwrap();
		let listening = serde_json::from_str(&line).unwrap_or_else(|e| panic!("{cmd:?} printed {line:?}: {e}"));
		Self { child, listening }
	}

	/// What it printed as `key`.
	fn get(&self, key: &str) -> &str {
		self.listening[key].as_str().unwrap()
	}
}

impl Drop for Server {
	fn drop(&mut self) {
		drop(self.child.stdin.take());
		let _ = self.child.wait();
	}
}

/// `tests/transport_server.ts`, the HTTP and WebSocket server `tests/transport.ts` reaches.
fn transport_server() -> Server {
	Server::start(Command::new("bun").arg(manifest_dir().join("tests").join("transport_server.ts")))
}

/// Requests and sockets a crate makes through rust2-web-transport, on Node, Deno, and Bun,
/// by `tests/transport.ts` against `tests/transport_server.ts`: a request's method, headers'
/// bytes, and body reach the server, and its response's status, headers, and body return
/// exactly; a forbidden header or a body for a `GET` fails before sending, and a dropped or
/// unloaded request aborts. A socket picks a subprotocol, echoes binary and text messages in
/// order, waits while the runtime buffers too much, and reports each close's code, reason,
/// and cleanness either side closes it with; a dropped or unloaded one closes. None of these
/// runtimes has `WebTransport`, whose session fails as unsupported.
#[test]
fn web_transport() {
	let web = transport_web();
	let server = transport_server();
	for runtime in ["node", "deno", "bun"] {
		let mut cmd = Command::new(runtime);
		if runtime == "deno" {
			cmd.args(["run", "--allow-read", "--allow-env", "--allow-net=127.0.0.1"])
				.env("DENO_DIR", scratch().join("deno"))
				.env("DENO_NO_UPDATE_CHECK", "1")
				.env("NO_COLOR", "1");
		}
		let ran = run(cmd
			.arg("transport.ts")
			.current_dir(&web.dir)
			.env("RUST2_WASM", &web.wasm)
			.env("RUST2_TEST_HTTP", server.get("http")));
		assert_eq!(String::from_utf8_lossy(&ran.stdout), "ok\n", "{runtime}'s transport");
	}
}

/// Where the engine lacks `Symbol.dispose`, as stable Safari does, `@rust2/std` defines it as
/// the registry's symbol before its classes, or the web runtime's, key a method on it, even
/// where a bundler evaluates `@rust2/std` at its first use, which `dispose.ts` checks of each.
#[test]
fn web_without_dispose() {
	let std = manifest_dir().join("js/runtime/std.ts");
	for entry in [&std, &manifest_dir().join("wasm/runtime/rt.ts")] {
		run(Command::new("node")
			.arg(manifest_dir().join("tests").join("dispose.ts"))
			.arg(entry)
			.arg(&std));
	}
}

/// Install the actual npm tarballs in a clean consumer, without registry access.
fn install_package(dir: &Path, package: &Path, asset: &str) -> (PathBuf, String) {
	let manifest: serde_json::Value =
		serde_json::from_str(&std::fs::read_to_string(package.join("package.json")).unwrap()).unwrap();
	let name = manifest["name"]
		.as_str()
		.expect("package.json names the package")
		.to_owned();
	let npm = |dir: &Path| {
		let mut cmd = Command::new(NPM);
		cmd.current_dir(dir)
			.env("npm_config_cache", scratch().join("npm"))
			.env("npm_config_update_notifier", "false")
			.env("npm_config_fund", "false")
			.env("npm_config_audit", "false");
		cmd
	};
	let packed = run(npm(package).args(["pack", "--silent", "--pack-destination"]).arg(dir));
	let tarball = dir.join(String::from_utf8_lossy(&packed.stdout).trim());
	let consumer = dir.join("consumer");
	if consumer.exists() {
		std::fs::remove_dir_all(&consumer).unwrap();
	}
	// `@rust2/std` as npm packs this rust2-ffi's, which the binding depends on.
	let packed_std = run(npm(std_web()).args(["pack", "--silent", "--pack-destination"]).arg(dir));
	let std_tarball = dir.join(String::from_utf8_lossy(&packed_std.stdout).trim());
	run(Command::new("python3")
		.arg("-I")
		.arg(manifest_dir().join("release/package.py"))
		.args(["std", "--record"])
		.arg(&std_tarball));
	let dependency = serde_json::json!({
		(name.as_str()): format!("file:{}", tarball.display()),
		"@rust2/std": format!("file:{}", std_tarball.display()),
	});
	step::write(
		&consumer.join("package.json"),
		serde_json::json!({ "type": "module", "private": true, "dependencies": dependency }).to_string(),
	);
	run(npm(&consumer).args(["install", "--offline", "--ignore-scripts"]));
	// What npm installed is the package's JavaScript and declarations, not its TypeScript.
	let installed = consumer.join("node_modules").join(&name);
	assert!(installed.join("index.js").exists() && installed.join("index.d.ts").exists());
	assert!(installed.join(asset).exists());
	assert!(
		!installed.join("index.ts").exists(),
		"the npm package ships its TypeScript"
	);
	(consumer, name)
}

/// Check the installed addon and std declarations with NodeNext resolution, then run the
/// same transcript against each host's own Node-API implementation.
#[test]
fn api_node_package() {
	let dir = scratch().join("api").join("node-package");
	let node = node_dir();
	let package = dir.join("package");
	step::mirror(&api_export().join("node"), &package);
	step::copy(&node.join("node/api.node"), &package.join("api.node"));
	let (consumer, name) = install_package(&dir, &package, "api.node");
	let imports = run(Command::new("node")
		.arg(manifest_dir().join("tests/node-package.ts"))
		.arg(&package)
		.arg(std_web())
		.current_dir(&consumer));
	let imports = String::from_utf8(imports.stdout).unwrap();
	for file in ["api.ts", "transcript.ts"] {
		let script = std::fs::read_to_string(node.join(file)).unwrap();
		let mut caller = String::new();
		for line in script.lines() {
			if let Some((before, module)) = line.split_once("from \"./node/") {
				let module = module.strip_suffix(".js\";").unwrap();
				let path = if module == "index" {
					name.clone()
				} else {
					format!("{name}/{module}")
				};
				caller.push_str(&format!("{before}from {path:?};\n"));
			} else {
				caller.push_str(line);
				caller.push('\n');
			}
		}
		if file == "api.ts" {
			caller.push_str(&imports);
			caller.push_str("await script();\n");
		}
		step::write(&consumer.join(file), caller);
	}
	step::write(&consumer.join("tsconfig.json"), TSCONFIG_PACKAGE);
	run(Command::new("tsc").arg("-p").arg(&consumer));
	for runtime in ["node", "deno", "bun"] {
		let mut cmd = Command::new(runtime);
		if runtime == "deno" {
			cmd.args(["run", "--allow-read", "--allow-env", "--allow-ffi"])
				.env("DENO_DIR", scratch().join("deno"))
				.env("DENO_NO_UPDATE_CHECK", "1");
		}
		let ran = Ran::from(output(cmd.arg("api.ts").current_dir(&consumer)));
		assert!(ran.ok, "{runtime} failed to run the installed addon:\n{}", ran.stderr);
		assert_eq!(ran.stdout, native::transcript(), "{runtime} installed addon");
	}
}

/// The web binding as a registry serves it: packed by npm with the module beside it,
/// installed from that tarball into a project of its own, and `tests/api.ts` importing it by
/// the package's name type-checks against its declarations alone, with no `skipLibCheck`.
/// The script's transcript runs the package's JavaScript on Node, which strips no type under
/// `node_modules`, Deno, and Bun, and `load` finds the module beside it by default.
#[test]
fn api_web_package() {
	let web = web();
	let dir = scratch().join("api").join("web-package");
	let package = dir.join("package");
	step::mirror(&api_export().join("web"), &package);
	step::copy(&web.wasm, &package.join("api.wasm"));
	let (consumer, name) = install_package(&dir, &package, "api.wasm");
	let name = name.as_str();
	// Verify the installed package itself, including every typed export and declaration.
	let verify = |consumer: &Path| {
		let mut cmd = Command::new("cargo");
		cmd.args([
			"run",
			"--locked",
			"--quiet",
			"-p",
			"rust2-pack",
			"--bin",
			"rust2-pack",
			"--",
			"package",
		])
		.current_dir(manifest_dir())
		.arg(consumer)
		.arg(name)
		.arg(api_export().join("web"))
		.arg(std_web().parent().unwrap());
		cmd
	};
	run(&mut verify(&consumer));
	// Restore the copy between mutations so each failure has a single cause.
	let copy = dir.join("mutated");
	step::mirror(&consumer, &copy);
	for (package, file, from, to, diagnostic) in [
		(name, "index.d.ts", "export { URL$ as URL };", "", "declaration differs"),
		(
			name,
			"index.d.ts",
			"hasText(note: Note): boolean",
			"hasText(note: Note): number",
			"declaration differs",
		),
		(name, "package.json", "./index.d.ts", "./missing.d.ts", "./missing.d.ts"),
		(name, "package.json", "./*.d.ts", "./missing/*.d.ts", "./missing/*.d.ts"),
		(
			"@rust2/std",
			"package.json",
			"./std.d.ts",
			"./missing.d.ts",
			"./missing.d.ts",
		),
		(
			"@rust2/std",
			"std.d.ts",
			"f32Number(v: f32): number",
			"f32Number(v: f32): string",
			"declaration differs",
		),
	] {
		let path = copy.join("node_modules").join(package).join(file);
		let original = std::fs::read_to_string(&path).unwrap();
		assert_eq!(
			original.matches(from).count(),
			1,
			"{package} {file}: expected one {from}"
		);
		step::write(&path, original.replace(from, to));
		let result = Ran::from(output(&mut verify(&copy)));
		assert!(
			!result.ok && result.stderr.contains(package) && result.stderr.contains(diagnostic),
			"{package} {from}: {}",
			result.stderr
		);
		step::write(&path, original);
	}
	// Each import of the binding is of the package instead; the script's own two files,
	// `api.ts` and the transcript's, still import each other by path.
	let imports = |script: String| -> String {
		let script = script
			.replace("\"./web/index.ts\"", &format!("\"{name}\""))
			.replace("\"./web/", &format!("\"{name}/"));
		let package = format!("from \"{name}/");
		let script: String = (script.lines())
			.map(|line| match line.contains(&package) {
				true => format!("{}\n", line.replace(".ts\";", "\";")),
				false => format!("{line}\n"),
			})
			.collect();
		assert!(
			!script.contains("./web/"),
			"the script imports the binding by a path the rewrite missed"
		);
		script
	};
	let transcript = generated(
		"typescript",
		"transcript.ts",
		&transcript::typescript::emit(transcript(), transcript::typescript::Binding::Web),
	);
	for file in [
		manifest_dir().join("tests").join("api.ts"),
		transcript.join("transcript.ts"),
	] {
		let script = std::fs::read_to_string(&file).unwrap();
		step::write(&consumer.join(file.file_name().unwrap()), imports(script));
	}
	step::write(&consumer.join("tsconfig.json"), TSCONFIG_PACKAGE);
	run(Command::new("tsc").arg("-p").arg(&consumer));
	for runtime in ["node", "deno", "bun"] {
		let mut cmd = Command::new(runtime);
		if runtime == "deno" {
			cmd.args(["run", "--allow-read", "--allow-env"])
				.env("DENO_DIR", scratch().join("deno"))
				.env("DENO_NO_UPDATE_CHECK", "1")
				.env("NO_COLOR", "1");
		}
		let ran = Ran::from(output(cmd.arg("api.ts").current_dir(&consumer)));
		assert!(ran.ok, "{runtime}'s transcript of the package failed:\n{}", ran.stderr);
		assert_eq!(
			ran.stdout,
			wasm_transcript(),
			"{runtime}'s transcript of the package differs from native Rust's"
		);
	}
}

/// Stage only shipped modules. When a .ts sits beside a .d.ts, tsc resolves even a
/// .js import to the implementation, hiding errors in the declaration.
fn node_modules(source: &Path, dest: &Path) {
	step::mirror(source, dest);
	for entry in std::fs::read_dir(dest).unwrap() {
		let path = entry.unwrap().path();
		if path.extension().is_some_and(|ext| ext == "ts") && !path.to_string_lossy().ends_with(".d.ts") {
			std::fs::remove_file(path).unwrap();
		}
	}
}

/// Stage the addon under the package name used by its ESM loader.
fn node_addon(export: &Path, target: &Path, dir: &Path, name: &str) {
	run(cargo()
		.args(["build", "--quiet", "--locked", "--manifest-path"])
		.arg(export.join("Cargo.toml"))
		.arg("--target-dir")
		.arg(target)
		.args(["--features", "node"])
		.env("RUSTFLAGS", "-D warnings"));
	let lib = target.join("debug").join(shared(name));
	assert_only_entries(&lib, &["napi_register_module_v1"]);
	node_modules(&export.join("node"), dir);
	step::copy(&lib, &dir.join(format!("{name}.node")));
}

/// The api fixture's Node binding, `node/`, beside the addon the crate's `node` feature
/// builds as `node/api.node`, which its index registers at import: `tests/node.ts` runs
/// `tests/api.ts`'s script and cases through it.
fn node_dir() -> &'static Path {
	static BUILT: OnceLock<PathBuf> = OnceLock::new();
	TESTS.once(&BUILT, "node", || {
		let dir = scratch().join("api").join("node");
		let target = scratch().join("api").join("glue-node");
		node_addon(api_export(), &target, &dir.join("node"), "api");
		node_modules(&api_export().join("node"), &dir.join("copy"));
		node_modules(&api_export().join("node"), &dir.join("sibling"));
		install_std(&dir);
		step::copy(&dir.join("node/api.node"), &dir.join("copy/api.node"));
		step::copy(&dir.join("node/api.node"), &dir.join("sibling/api.node"));
		// Both loaders resolve the original native image. A stale seal and a
		// second registration must fail independently during ESM evaluation.
		let loader = std::fs::read_to_string(dir.join("node/index.js")).unwrap();
		let stale = loader.replacen(".$init(", ".$init(1n ^ ", 1);
		assert_ne!(loader, stale);
		step::write(&dir.join("node/stale.js"), stale);
		step::write(&dir.join("node/duplicate.js"), loader);
		step::write(&dir.join("api.ts"), node_imports(&node_check()));
		step::copy(&manifest_dir().join("tests").join("node.ts"), &dir.join("node.ts"));
		step::copy(
			&manifest_dir().join("tests/node-terminate.mjs"),
			&dir.join("node-terminate.mjs"),
		);
		step::copy(
			&manifest_dir().join("tests").join("call-cancel.ts"),
			&dir.join("call-cancel.ts"),
		);
		step::write(&dir.join("protocol.ts"), node_imports(&node_protocol_script()));
		step::write(
			&dir.join("ts_surface.ts"),
			node_imports(&std::fs::read_to_string(manifest_dir().join("tests").join("ts_surface.ts")).unwrap()),
		);
		step::write(
			&dir.join("transcript.ts"),
			transcript::typescript::emit(transcript(), transcript::typescript::Binding::Node),
		);
		let tsconfig = TSCONFIG.replace("\"web/*.ts\"", "\"node.ts\", \"node/*.d.ts\"");
		step::write(&dir.join("tsconfig.json"), tsconfig);
		replayed(
			"tsc/node",
			&[&dir],
			Command::new("tsc").arg("-p").arg(&dir),
			true,
			false,
		);
		dir
	})
}

/// Only binding imports change. The driver's own modules are TypeScript on both hosts.
fn node_imports(script: &str) -> String {
	script
		.lines()
		.map(|line| {
			if line.starts_with("import ") && (line.contains("./web/") || line.contains("./node/")) {
				format!("{}\n", line.replace("./web/", "./node/").replace(".ts\";", ".js\";"))
			} else {
				format!("{line}\n")
			}
		})
		.collect()
}

/// `tests/api.ts` importing Node's binding, its cases exported for `tests/node.ts`, which
/// loads the binding as its `main` does the web's, without its region of wasm32's items,
/// which tsc would find missing from a binding of native targets alone.
fn node_check() -> String {
	let check = binding_check("node");
	let check = check
		.replace("import * as rt from \"./node/rt.ts\";\n", "")
		.replace(
			"const pathFrom = rt.pathFrom;",
			"const pathFrom = (value: string) => ({ bytes: enc(String(std.str(value))) });",
		)
		.replace(
			"const pathText = rt.pathText;",
			"const pathText = (p: std.PathBuf) => new TextDecoder('utf-8', { ignoreBOM: true }).decode(p.bytes);",
		)
		// There is no linear memory on Node. Transferring one return must
		// leave a second live return and the original Rust digest intact.
		.replace(
			"const memory = rt.mem().buffer;",
			"const memory = Digest.sumGet(digest).buffer;",
		)
		.replace(
			"const memorySize = () => rt.mem().buffer.byteLength;",
			"const memorySize = () => 0;",
		);
	let start = check.find("// #region web-opaque").unwrap();
	let stop = check.find("// #endregion web-opaque").unwrap();
	let check = format!("{}{}", &check[..start], &check[stop..]);
	let start = check.find("\t// #region wasm32").expect("api.ts has wasm32's region");
	let end = "\t// #endregion wasm32\n";
	let stop = check.find(end).expect("api.ts ends wasm32's region") + end.len();
	let check = format!("{}{}", &check[..start], &check[stop..]);
	// Windows has no `stray`, which only Unix and WASI paths spell: its unspelled path is a
	// lone surrogate, which is WTF-8's `ed a0 80`, as the native transcript's is.
	if cfg!(windows) {
		let stray = "\treturn api.stray();\n";
		assert_eq!(
			check.matches(stray).count(),
			1,
			"api.ts takes its unspelled path from stray"
		);
		return check.replace(stray, "\treturn { bytes: bytes(0xed, 0xa0, 0x80) };\n");
	}
	check
}

/// `tests/protocol.ts` running its scripts through Node's binding: importing it with the
/// addon beside it rather than the web's module.
fn node_protocol_script() -> String {
	let script = std::fs::read_to_string(manifest_dir().join("tests").join("protocol.ts")).unwrap();
	let load = "await api.load(await WebAssembly.compile(fs.readFileSync(process.env[\"RUST2_WASM\"]!)));";
	assert!(script.contains(load), "protocol.ts loads the module as this rewrites");
	assert!(
		script.contains("from \"./web/"),
		"protocol.ts imports the binding as this rewrites"
	);
	script.replace("from \"./web/", "from \"./node/").replace(load, "")
}

/// The cases of `tests/node.ts` that must pass, each in a process of its own, besides
/// [`SHARED_CASES`]: `threads`, `workers`, and `teardown`, then `tests/api.ts`'s but `grown`,
/// as the addon's memory never grows.
const NODE_CASES: [&str; 6] = ["threads", "workers", "teardown", "futures", "owned", "bytes"];

/// A worker can be terminated even while its queued close is running.
#[test]
fn node_terminate() {
	run(Command::new("node").arg("node-terminate.mjs").current_dir(node_dir()));
}

/// Check ownership at the point Rust accepts an argument, including reentry from Clone.
#[test]
fn node_arguments() {
	let dir = package("arguments", &[("src/lib.rs", include_str!("fixtures/node.rs"))]);
	let export = scratch_export(&dir, &[], &["--", "--offline"]);
	node_addon(&export, &dir.join("glue"), &dir.join("node"), "arguments");
	install_std(&dir);
	step::mirror(&dir.join("node"), &dir.join("sibling"));
	// The addon again, over a runtime library that hands back what a caller tampered with.
	let forged = dir.join("forged");
	step::mirror(&dir.join("node"), &forged.join("node"));
	install_std(&forged);
	let std = forged.join("node_modules/@rust2/std/std.js");
	let source = std::fs::read_to_string(&std).unwrap();
	let made = "opaque: (sealed) => new Opaque(close, sealed),";
	assert!(source.contains(made), "std.js makes an opaque value another way");
	let tampered = source.replace(
		made,
		"opaque: (sealed) => ((forge = (_, bit) => new Opaque(close, sealed ^ (1n << bit))), new Opaque(close, sealed)),",
	);
	step::write(&std, format!("export let forge;\n{tampered}"));
	step::copy(&manifest_dir().join("tests/node-arguments.mjs"), &dir.join("test.mjs"));
	run(Command::new("node").args(["--expose-gc", "test.mjs"]).current_dir(dir));
}

/// The api fixture's Node binding runs `tests/node.ts` on Node, Deno, and Bun, over the
/// addon the crate's `node` feature builds: it prints what native Rust prints, then passes
/// each case and fails each broken one with its message, as the web's does.
#[test]
fn api_node() {
	let dir = node_dir();
	for runtime in ["node", "deno", "bun"] {
		// Replayed while the staged directory, which holds all they load, is unchanged.
		let ran = |name: &str, args: &[&str], success: bool| {
			let mut cmd = Command::new(runtime);
			// The broken cases deliberately abort the addon. Bun's crash reporter
			// otherwise starts a network request inheriting the test's output pipes.
			if runtime == "bun" {
				cmd.env("BUN_ENABLE_CRASH_REPORTING", "0");
			}
			if runtime == "deno" {
				cmd.args(["run", "--allow-read", "--allow-env", "--allow-ffi"])
					.env("DENO_DIR", scratch().join("deno"))
					.env("DENO_NO_UPDATE_CHECK", "1")
					.env("NO_COLOR", "1");
			}
			let name = format!("node/{runtime}-{name}");
			replayed(
				&name,
				&[dir],
				cmd.arg("node.ts").args(args).current_dir(dir),
				success,
				true,
			)
		};
		let output = ran("batch", &batch(&SHARED_CASES), true);
		let printed = batched(&format!("{runtime}'s batch"), &output, &SHARED_CASES);
		assert_eq!(
			printed["transcript"],
			native::transcript(),
			"{runtime}'s transcript differs from native Rust's"
		);
		assert_eq!(
			printed["payloads"],
			undropped(native::payloads()),
			"{runtime}'s payloads differ from the native ones"
		);
		assert_eq!(
			printed["outputs"],
			native::outputs(),
			"{runtime}'s outputs differ from the native ones"
		);
		assert_eq!(
			printed["refs"],
			native::refs(),
			"{runtime}'s refs differ from the native ones"
		);
		for case in NODE_CASES {
			let output = ran(case, &[case], true);
			if case == "bytes" {
				assert_eq!(
					crate::printed(&output),
					native::byte_fields(),
					"{runtime}'s byte fields differ from native Rust's"
				);
			}
		}
		for (case, message) in WEB_BROKEN {
			let run = Ran::from(ran(case, &[case], false));
			assert!(!run.ok, "{runtime}'s {case} did not fail");
			assert!(
				run.stderr.contains(message),
				"{runtime}'s {case} printed {}",
				run.stderr
			);
		}
	}
}

/// Random sequences of the ownership protocol's steps through Node's binding on Node, Deno,
/// and Bun, by `tests/protocol.ts`, each matching what the model says each step returns, as
/// the web's do.
#[test]
fn api_node_protocol() {
	for runtime in ["node", "deno", "bun"] {
		node_protocol(runtime, "scripts", 0, PROTOCOL_SEEDS, PROTOCOL_STEPS);
	}
}

/// Longer protocol scripts from other seeds through Node's binding on Node, as the nightly
/// runs them.
#[test]
#[ignore = "slow: just ffi protocol"]
fn api_node_protocol_nightly() {
	node_protocol("node", "nightly", PROTOCOL_SEEDS, 5000, 400);
}

/// `count` scripts from `first` of `steps` each, through `tests/protocol.ts` in processes
/// of `runtime`, Node, Deno, or Bun, a batch of `check_all`'s each, over Node's binding.
fn node_protocol(runtime: &str, name: &str, first: u64, count: u64, steps: usize) {
	let dir = node_dir();
	let scripts = protocol::scripts(first, count, steps, protocol::Profile::TS);
	let driver = || {
		let mut cmd = Command::new(runtime);
		match runtime {
			"deno" => cmd
				.args(["run", "--allow-read", "--allow-write", "--allow-env", "--allow-ffi"])
				.env("DENO_DIR", scratch().join("deno"))
				.env("DENO_NO_UPDATE_CHECK", "1")
				.env("NO_COLOR", "1"),
			"node" => cmd.arg("--no-warnings"),
			_ => &mut cmd,
		};
		cmd.arg("protocol.ts").current_dir(dir);
		cmd
	};
	let out = scratch().join("api").join("node-protocol").join(runtime).join(name);
	protocol::check_all(&out, &scripts, &[dir], driver);
}

/// `api_web`'s checks in headless Chromium, Firefox, and WebKit, which only the bench shell
/// carries, WebKit on Linux alone, where nixpkgs builds it: `tests/browser.ts` bundles the
/// script and runs each case in a frame of its own.
/// Firefox and WebKit expose no garbage collector to a page, so they run none of `owned`,
/// `bytes`, and `unload collected`. The script's `using` runs in WebKit as the engine has it, and lowered as `tsc` and
/// esbuild lower it, each of which keys on `Symbol.dispose`. Playwright's WebKit has the symbol,
/// which stable Safari lacks: `web_without_dispose` covers its absence.
#[test]
#[ignore = "the nightly's, in the bench shell: just ffi browsers"]
fn api_browsers() {
	let web = web();
	for (browser, lowering) in [
		("chromium", "bun"),
		("firefox", "bun"),
		("webkit", "native"),
		("webkit", "esbuild"),
		("webkit", "tsc"),
	]
	.into_iter()
	.filter(|(browser, _)| *browser != "webkit" || cfg!(target_os = "linux"))
	{
		let cases: Vec<&str> = match browser {
			"chromium" => WEB_CASES.to_vec(),
			_ => WEB_CASES
				.into_iter()
				.filter(|c| !matches!(*c, "owned" | "bytes" | "unload collected"))
				.collect(),
		};
		let all = std::iter::once("-")
			.chain(cases.iter().copied())
			// The payloads, outputs, and refs cases, which `web_checks` runs apart from `cases`.
			.chain(["payloads", "outputs", "refs"])
			.chain(WEB_BROKEN.iter().map(|(case, _)| *case));
		let output = run(Command::new("bun")
			.arg(manifest_dir().join("tests").join("browser.ts"))
			.args([browser, lowering])
			.arg(&web.dir)
			.arg("api")
			.arg(&web.wasm)
			.arg(scratch().join("api").join(format!("{browser}-{lowering}")))
			.args(all));
		let mut runs: std::collections::HashMap<String, Ran> = String::from_utf8_lossy(&output.stdout)
			.lines()
			.map(|line| {
				let v: serde_json::Value = serde_json::from_str(line).expect("browser.ts prints a case's JSON");
				let text = |key: &str| v[key].as_str().expect("a case's output is text").to_string();
				let ran = Ran {
					ok: v["ok"].as_bool().expect("a case says whether it passed"),
					stdout: text("stdout"),
					stderr: text("stderr"),
				};
				(text("case"), ran)
			})
			.collect();
		web_checks(&format!("{browser} ({lowering})"), &cases, &mut |case| {
			let case = case.unwrap_or("-");
			runs.remove(case).unwrap_or_else(|| panic!("{browser} ran no {case}"))
		});
	}
}

/// Compare a worklet's rendered samples with the same DSP running natively.
#[test]
#[ignore = "the nightly's, in the bench shell: just ffi browsers"]
fn audioworklet_browsers() {
	#[path = "../fixtures/dsp/src/lib.rs"]
	mod dsp;
	let web = fixture_web("dsp", &["audioworklet"], &[]);
	let expected = dsp::attenuate((0..512).map(|i| i as f32 / 256.0 - 1.0).collect());
	for browser in ["chromium", "firefox", "webkit"]
		.into_iter()
		.filter(|browser| *browser != "webkit" || cfg!(target_os = "linux"))
	{
		let output = run(Command::new("bun")
			.arg(manifest_dir().join("tests/browser.ts"))
			.args([browser, "native"])
			.arg(&web.dir)
			.arg("audioworklet")
			.arg(&web.wasm)
			.arg(scratch().join("dsp").join(browser))
			.arg("-"));
		let ran: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
		assert!(ran["ok"] == true, "{browser}: {ran}");
		let samples: Vec<f32> = serde_json::from_str(ran["stdout"].as_str().unwrap()).unwrap();
		assert_eq!(samples, expected, "{browser}");
	}
}

/// `web_clock`'s check in headless Chromium, Firefox, and WebKit, as `api_browsers` runs
/// `api_web`'s, in the browser's own event loop.
#[test]
#[ignore = "the nightly's, in the bench shell: just ffi browsers"]
fn clock_browsers() {
	let web = clock_web();
	for (browser, lowering) in [("chromium", "bun"), ("firefox", "bun"), ("webkit", "native")]
		.into_iter()
		.filter(|(browser, _)| *browser != "webkit" || cfg!(target_os = "linux"))
	{
		let output = run(Command::new("bun")
			.arg(manifest_dir().join("tests").join("browser.ts"))
			.args([browser, lowering])
			.arg(&web.dir)
			.arg("clock")
			.arg(&web.wasm)
			.arg(scratch().join("clock").join(format!("{browser}-{lowering}")))
			.arg("-"));
		let line = String::from_utf8_lossy(&output.stdout);
		let ran: serde_json::Value = serde_json::from_str(line.trim()).expect("browser.ts prints the case's JSON");
		assert!(ran["ok"] == true && ran["stdout"] == "ok\n", "{browser}'s clock: {ran}");
	}
}

/// `web_host`'s and `web_streams`' checks in headless Chromium, Firefox, and WebKit, as
/// `clock_browsers` runs `web_clock`'s: Firefox and WebKit expose no garbage collector, so
/// the scripts skip what only a collection shows there.
#[test]
#[ignore = "the nightly's, in the bench shell: just ffi browsers"]
fn host_browsers() {
	let web = host_web();
	for (browser, lowering) in [("chromium", "bun"), ("firefox", "bun"), ("webkit", "native")]
		.into_iter()
		.filter(|(browser, _)| *browser != "webkit" || cfg!(target_os = "linux"))
	{
		for script in HOST_SCRIPTS {
			let output = run(Command::new("bun")
				.arg(manifest_dir().join("tests").join("browser.ts"))
				.args([browser, lowering])
				.arg(&web.dir)
				.arg(script)
				.arg(&web.wasm)
				.arg(scratch().join("host").join(format!("{browser}-{lowering}-{script}")))
				.arg("-"));
			let line = String::from_utf8_lossy(&output.stdout);
			let ran: serde_json::Value = serde_json::from_str(line.trim()).expect("browser.ts prints the case's JSON");
			assert!(
				ran["ok"] == true && ran["stdout"] == "ok\n",
				"{browser}'s {script}: {ran}"
			);
		}
	}
}

/// `web_message`'s check in headless Chromium, Firefox, and WebKit, as `host_browsers` runs
/// `web_host`'s, adding a real `Worker` whose own module answers through its global scope,
/// and the browser's own transferables: a `ReadableStream`, a `VideoFrame`, and an
/// `OffscreenCanvas`.
#[test]
#[ignore = "the nightly's, in the bench shell: just ffi browsers"]
fn message_browsers() {
	let web = message_web();
	for (browser, lowering) in [("chromium", "bun"), ("firefox", "bun"), ("webkit", "native")]
		.into_iter()
		.filter(|(browser, _)| *browser != "webkit" || cfg!(target_os = "linux"))
	{
		let output = run(Command::new("bun")
			.arg(manifest_dir().join("tests").join("browser.ts"))
			.args([browser, lowering])
			.arg(&web.dir)
			.arg("message")
			.arg(&web.wasm)
			.arg(scratch().join("message").join(format!("{browser}-{lowering}")))
			.arg("-"));
		let line = String::from_utf8_lossy(&output.stdout);
		let ran: serde_json::Value = serde_json::from_str(line.trim()).expect("browser.ts prints the case's JSON");
		assert!(
			ran["ok"] == true && ran["stdout"] == "ok\n",
			"{browser}'s message: {ran}"
		);
	}
}

/// WebCodecs a crate drives through rust2-web-codecs, on Node, which has none: each codec,
/// frame, and support check fails as Rust's error, a `TypeError` or `ReferenceError` the
/// script checks, and the module serves the next call, before and after an unload.
#[test]
fn web_codecs() {
	let web = codecs_web();
	let ran = run(Command::new("node")
		.args(["codecs.ts", "node"])
		.current_dir(&web.dir)
		.env("RUST2_WASM", &web.wasm));
	assert_eq!(String::from_utf8_lossy(&ran.stdout), "ok\n", "Node's codecs");
}

/// `tests/codecs.ts` in headless Chromium, Firefox, and WebKit, as `host_browsers` runs
/// `web_host`'s: H.264, VP8, VP9, AV1, and Opus round trips through Rust's memory, each
/// engine's support, its error transcripts, and every codec, frame, and audio closed on
/// Rust's drop and the module's unload. Playwright's WebKit round-trips only VP8 and Opus, and
/// the script checks what it reports of the rest.
#[test]
#[ignore = "the nightly's, in the bench shell: just ffi browsers"]
fn codecs_browsers() {
	let web = codecs_web();
	for (browser, lowering) in [("chromium", "bun"), ("firefox", "bun"), ("webkit", "native")]
		.into_iter()
		.filter(|(browser, _)| *browser != "webkit" || cfg!(target_os = "linux"))
	{
		let output = run(Command::new("bun")
			.arg(manifest_dir().join("tests").join("browser.ts"))
			.args([browser, lowering])
			.arg(&web.dir)
			.arg("codecs")
			.arg(&web.wasm)
			.arg(scratch().join("codecs").join(format!("{browser}-{lowering}")))
			.arg(browser));
		let line = String::from_utf8_lossy(&output.stdout);
		let ran: serde_json::Value = serde_json::from_str(line.trim()).expect("browser.ts prints the case's JSON");
		assert!(
			ran["ok"] == true && ran["stdout"] == "ok\n",
			"{browser}'s codecs: {ran}"
		);
	}
}

/// `web_transport`'s check in headless Chromium, Firefox, and WebKit, as `host_browsers`
/// runs `web_host`'s, adding sessions to `tests/transport_server.py`'s loopback WebTransport
/// server, pinned by its certificate's hash: streams each way echo whole, a reset or stop
/// reaches the other side with its code, datagrams echo, and a session's close reaches the
/// other side with its code and reason, as a dropped or unloaded one does. WebKit has no
/// `WebTransport`, whose session fails as unsupported.
#[test]
#[ignore = "the nightly's, in the bench shell: just ffi browsers"]
fn transport_browsers() {
	let web = transport_web();
	let http = transport_server();
	let wt = Server::start(Command::new("python3").arg(manifest_dir().join("tests").join("transport_server.py")));
	for (browser, lowering) in [("chromium", "bun"), ("firefox", "bun"), ("webkit", "native")]
		.into_iter()
		.filter(|(browser, _)| *browser != "webkit" || cfg!(target_os = "linux"))
	{
		let output = run(Command::new("bun")
			.arg(manifest_dir().join("tests").join("browser.ts"))
			.args([browser, lowering])
			.arg(&web.dir)
			.arg("transport")
			.arg(&web.wasm)
			.arg(scratch().join("transport").join(format!("{browser}-{lowering}")))
			.arg("-")
			.env("RUST2_TEST_HTTP", http.get("http"))
			.env("RUST2_TEST_WT", wt.get("url"))
			.env("RUST2_TEST_WT_HASH", wt.get("hash")));
		let line = String::from_utf8_lossy(&output.stdout);
		let ran: serde_json::Value = serde_json::from_str(line.trim()).expect("browser.ts prints the case's JSON");
		assert!(
			ran["ok"] == true && ran["stdout"] == "ok\n",
			"{browser}'s transport: {ran}"
		);
	}
}

/// `tests/api.ts` importing the binding in `dir` beside it instead of the web's, without the
/// web's glue or its `main`, its cases exported for a script loading the binding as its
/// `main` does the web's, such as `tests/node.ts`.
fn binding_check(dir: &str) -> String {
	// A Windows checkout's line endings, which the rewrites below match as LF.
	let check = std::fs::read_to_string(manifest_dir().join("tests").join("api.ts")).unwrap();
	let check = check.replace("\r\n", "\n").replace("\"./web/", &format!("\"./{dir}/"));
	let glue = format!("import * as g from \"./{dir}/glue.ts\";\n");
	assert_eq!(check.matches(&glue).count(), 1, "api.ts imports the web's glue once");
	let check = check.replace(&glue, "");
	let main = "\nasync function main(): Promise<void> {";
	let at = check.find(main).expect("api.ts has its main");
	check[..=at].to_string()
}

/// What `tsc` checks a web binding and its caller with: strict, with no name unused, on the
/// ES2024 a binding needs, as Node runs it, with no ambient types but the DOM's and Node's,
/// and with only erasable syntax and declarations each file states, which type strippers
/// and `isolatedDeclarations` emitters need.
const TSCONFIG: &str = r#"{
	"compilerOptions": {
		"strict": true,
		"noEmit": true,
		"pretty": false,
		"noImplicitOverride": true,
		"noUnusedLocals": true,
		"noUnusedParameters": true,
		"target": "es2024",
		"lib": ["es2024", "esnext.disposable", "dom"],
		"module": "esnext",
		"moduleResolution": "bundler",
		"allowImportingTsExtensions": true,
		"verbatimModuleSyntax": true,
		"erasableSyntaxOnly": true,
		"declaration": true,
		"isolatedDeclarations": true,
		"skipLibCheck": true,
		"types": []
	},
	"include": ["api.ts", "transcript.ts", "protocol.ts", "ts_surface.ts", "web/*.ts"],
	"exclude": ["web/*.d.ts"]
}
"#;

/// What `tsc` checks `tests/family.ts` with against a crate family's npm packages: as
/// `TSCONFIG_PACKAGE`, with the isolated declarations a family's own packages are emitted under.
const TSCONFIG_FAMILY: &str = r#"{
	"compilerOptions": {
		"strict": true,
		"noEmit": true,
		"declaration": true,
		"isolatedDeclarations": true,
		"pretty": false,
		"noUnusedLocals": true,
		"noUnusedParameters": true,
		"target": "es2024",
		"lib": ["es2024", "esnext.disposable", "dom"],
		"module": "nodenext",
		"moduleResolution": "nodenext",
		"verbatimModuleSyntax": true,
		"erasableSyntaxOnly": true,
		"types": []
	},
	"include": ["family.ts"]
}
"#;

/// What `tsc` checks a caller of a binding's npm package with: as `TSCONFIG`, but
/// resolving the package as Node does, through its `exports` and declarations alone.
const TSCONFIG_PACKAGE: &str = r#"{
	"compilerOptions": {
		"strict": true,
		"noEmit": true,
		"pretty": false,
		"noUnusedLocals": true,
		"noUnusedParameters": true,
		"target": "es2024",
		"lib": ["es2024", "esnext.disposable", "dom"],
		"module": "nodenext",
		"moduleResolution": "nodenext",
		"allowImportingTsExtensions": true,
		"verbatimModuleSyntax": true,
		"erasableSyntaxOnly": true,
		"declaration": true,
		"isolatedDeclarations": true,
		"types": []
	},
	"include": ["api.ts", "transcript.ts"]
}
"#;

/// `path` through its links, as every tool reads it: not Windows' `\\?\` form, which
/// `canonicalize` gives and not every tool reads.
fn real(path: &Path) -> PathBuf {
	let real = std::fs::canonicalize(path).unwrap_or_else(|err| panic!("resolving {}: {err}", path.display()));
	match real.to_str().and_then(|real| real.strip_prefix(r"\\?\")) {
		Some(drive) if !drive.starts_with(r"UNC\") => PathBuf::from(drive),
		_ => real,
	}
}

/// A directory's `file:` URL.
fn url(dir: &Path) -> String {
	let path = dir.display().to_string().replace('\\', "/");
	match path.starts_with('/') {
		true => format!("file://{path}"),
		false => format!("file:///{path}"),
	}
}

/// Shared with xtask, including the lock on the checkout and built modules.
fn swift_libs() -> Vec<PathBuf> {
	static BUILT: OnceLock<Vec<PathBuf>> = OnceLock::new();
	TESTS
		.once(&BUILT, "swift-libs", || step::swift_libs(&manifest_dir()).unwrap())
		.clone()
}

fn collections_dir() -> PathBuf {
	manifest_dir().join("target").join("swift-collections").join("build")
}

/// Where the shared Swift build writes `Rust2Std`.
fn std_swift_dir() -> PathBuf {
	manifest_dir().join("target").join("swift-std")
}

/// swiftc, with warnings as errors, finding the C header's module in `module`, the export's
/// `swift`, and std.h's beside the export's copy, swift-collections' in [`collections_dir`],
/// `Rust2Std` in [`std_swift_dir`], and `tests/nodump`'s, at this macOS deployment target on
/// macOS: 13 is the oldest the generated `Swift.Duration` allows.
fn swiftc(module: &Path, macos: u8) -> Command {
	let mut cmd = Command::new("swiftc");
	step::swift_target(&mut cmd, macos);
	cmd.args(["-warnings-as-errors", "-I"])
		.arg(module)
		.arg("-I")
		.arg(module.parent().unwrap().join("include").join("rust2"))
		.arg("-I")
		.arg(collections_dir())
		.arg("-I")
		.arg(std_swift_dir())
		.arg("-I")
		.arg(manifest_dir().join("tests").join("nodump"));
	cmd
}

/// The generated Go, vetted and built through cgo against the static library, runs
/// `tests/api.go`'s script, its futures, and what closing and the GC free, then fails loud
/// on each broken contract and on a library of another contract.
#[test]
fn api_go() {
	let dir = scratch().join("api").join("go");
	let module = dir.join("module");
	go_layout(
		&module,
		&std::fs::read_to_string(manifest_dir().join("tests").join("api.go")).unwrap(),
	);
	// The transcript's script, generated beside it in its package.
	step::write(&module.join("transcript.go"), transcript::go::emit(transcript()));
	// What only wasm32 has, a program of its own, which the test leaves out so that it
	// compiles against the release builder's export, which has no wasm32.
	step::copy(
		&manifest_dir().join("tests").join("targets.go"),
		&module.join("targets").join("main.go"),
	);
	// Its checks of a path Windows lacks, a file each, as each export types them apart.
	for file in ["stray.go", "stray_windows.go"] {
		step::copy(
			&manifest_dir().join("tests").join(format!("targets_{file}")),
			&module.join("targets").join(file),
		);
	}
	let vet = |name: &str, root: &Path| {
		let step = Step {
			tests: &crate::TESTS,
			stamp: &dir.join(format!("{name}.stamp")),
			reads: &[&module],
			writes: &[],
		};
		step.run(&mut go(root, &["vet", "./..."]));
	};
	// The export's vet and the contract's build share no work with the module's vet and
	// build, so the three run beside each other. Local builds reuse the vet cache.
	// Vango builds isolate their cache and can replay the entire link.
	step::parallel(vec![
		Box::new(|| vet("vet-export", &module.join("export"))),
		Box::new(|| {
			vet("vet", &module);
			go_script(&dir, &module);
		}),
		Box::new(|| go_contract(&dir)),
	]);
}

/// `tests/api.go` and `tests/targets.go` built in `module` and run: the transcript matches the
/// native one, and each broken contract and missing target panics with its message.
fn go_script(dir: &Path, module: &Path) {
	let exe = dir.join(format!("api-test{EXE_SUFFIX}"));
	go_build(module, &exe);
	let output = run(&mut Command::new(&exe));
	assert_eq!(
		String::from_utf8_lossy(&output.stdout),
		native::transcript(),
		"the Go transcript differs from the native one"
	);
	run(Command::new(&exe).arg("futures"));
	run(Command::new(&exe).arg("owned"));
	run(Command::new(&exe).arg("closed"));
	run(Command::new(&exe).arg("bytes"));
	run(Command::new(&exe).arg("closures"));
	run(Command::new(&exe).arg("checks"));
	// But for the drop of an input Rust gave up on, which may never have started.
	let payloads = run(Command::new(&exe).arg("payloads"));
	assert_eq!(
		String::from_utf8_lossy(&payloads.stdout),
		native::payloads().replace("drop late\n", ""),
		"the Go payloads differ from the native ones"
	);
	let outputs = run(Command::new(&exe).arg("outputs"));
	assert_eq!(
		printed(&outputs),
		native::outputs(),
		"the Go outputs differ from the native ones"
	);
	for (case, message) in [
		(
			"lent moved",
			"Counter.IntoLabel: a handle a call lent is borrowed exclusively or moved out, or a shared borrow is used as a &mut one",
		),
		("nil reader", "a nil io.ReadSeeker"),
		("returned zero", "a zero Moment, which only Rust makes"),
		("outlived", outlived!("Meter.Count")),
		("callback panicked", "a log failed"),
	] {
		let output = Command::new(&exe).arg(case).output().unwrap();
		failed(&output, &format!("Go {case}"));
		let stderr = String::from_utf8_lossy(&output.stderr);
		assert!(stderr.contains(message), "Go {case} printed {stderr}");
	}
	let targets = dir.join(format!("targets-test{EXE_SUFFIX}"));
	let step = Step {
		tests: &crate::TESTS,
		stamp: &step::stamp(&targets),
		reads: &[module],
		writes: &[&targets],
	};
	step.compile(go(module, &["build", "-o"]).arg(&targets).arg("./targets"));
	run(&mut Command::new(&targets));
	for (case, message) in [
		("target", "api_wasm_only: it is not on this library's target"),
		("variant", "api_Platform.Wasm: it is not on this library's target"),
		("plain variant", "api_Family.Wasm: it is not on this library's target"),
	] {
		let output = Command::new(&targets).arg(case).output().unwrap();
		failed(&output, &format!("Go {case}"));
		let stderr = String::from_utf8_lossy(&output.stderr);
		assert!(stderr.contains(message), "Go {case} printed {stderr}");
	}
}

/// The same packages, with another contract than the library's in place of their own,
/// refuse it when they load: in a module of their own, which leaves the test's as it was.
fn go_contract(dir: &Path) {
	let contract = dir.join("contract");
	go_layout(
		&contract,
		"package main\n\nimport \"api/api\"\n\nfunc main() {\n\tapi.Dropped()\n}\n",
	);
	let runtime = contract.join("export").join("rt").join("rt.go");
	let generated = std::fs::read_to_string(&runtime).unwrap();
	let at = generated
		.find("const expected = 0x")
		.expect("the Go checks its contract")
		+ "const expected = 0x".len();
	let mut mismatched = generated.clone();
	let digit = if &generated[at..at + 1] == "0" { "1" } else { "0" };
	mismatched.replace_range(at..at + 1, digit);
	step::write(&runtime, mismatched);
	let exe = dir.join(format!("contract-test{EXE_SUFFIX}"));
	go_build(&contract, &exe);
	let output = Command::new(&exe).output().unwrap();
	failed(&output, "a mismatched contract");
	let stderr = String::from_utf8_lossy(&output.stderr);
	assert!(
		stderr.contains("the Go of api and the library are from different builds"),
		"a mismatched contract printed {stderr}"
	);
}

/// Lay out `module` as a Go module whose main package is `main`, requiring the export's
/// module of a package per crate, with the static library its runtime links.
fn go_layout(module: &Path, main: &str) {
	step::mirror(&api_export().join("go"), &module.join("export"));
	go_library(api_go_staticlib(), &module.join("export"));
	// rust2-std's Go module as this checkout has it, which the module proxy may not hold yet,
	// in the workspace the go command finds from the module and the export alike.
	step::mirror(&go_std(), &module.join("std"));
	step::write(&module.join("main.go"), main);
	step::write(
		&module.join("go.mod"),
		"module apitest\n\ngo 1.24\n\nrequire api v0.0.0\n\nreplace api => ./export\n",
	);
	step::write(
		&module.join("go.work"),
		"go 1.24\n\nuse (\n\t.\n\t./export\n\t./std\n)\n",
	);
}

/// rust2-std's Go module in this checkout.
pub(crate) fn go_std() -> PathBuf {
	manifest_dir().join("runtime/go/std")
}

/// The path of [`go_std`]'s module.
pub(crate) fn go_std_module() -> String {
	let go_mod = std::fs::read_to_string(go_std().join("go.mod")).unwrap();
	go_mod
		.lines()
		.next()
		.and_then(|line| line.strip_prefix("module "))
		.unwrap()
		.to_string()
}

/// A workspace of the Go module holding `dir` and this checkout's rust2-std module, which the
/// module proxy may not hold yet, for `GOWORK`: in the scratch directory, so an export's own
/// output holds no file it did not write.
pub(crate) fn go_work(dir: &Path) -> PathBuf {
	// Real, as the go command finds the module from its working directory, which its callers
	// make real too: Unix resolves a link in it, but Windows keeps it.
	let dir = real(dir);
	let module = dir.ancestors().find(|dir| dir.join("go.mod").is_file()).unwrap();
	let name = module
		.strip_prefix(real(&scratch()))
		.unwrap_or(module)
		.to_string_lossy()
		.replace(['/', '\\', ':'], "_");
	let work = scratch().join("go-work").join(name).with_extension("work");
	step::write(
		&work,
		format!(
			"go 1.24\n\nuse (\n\t{}\n\t{}\n)\n",
			module.display(),
			go_std().display()
		),
	);
	work
}

/// Random sequences of the ownership protocol's steps through the Go, by
/// `tests/protocol.go`, each matching what the model says each step returns.
#[test]
fn api_go_protocol() {
	let scripts = protocol::scripts(0, 100, 100, protocol::Profile::GO);
	let built = scratch().join("api").join("go-protocol");
	let exe = go_protocol_driver(&built);
	protocol::check(&built.join("scripts"), &scripts, &[], |_| Command::new(&exe));
}

/// Longer Go protocol scripts from other seeds, as the nightly runs them.
#[test]
#[ignore = "slow: just ffi protocol"]
fn api_go_protocol_nightly() {
	let built = scratch().join("api").join("go-protocol");
	protocol::Nightly::Go.check(&built.join("nightly"), || go_protocol_driver(&built));
}

fn go_protocol_driver(built: &Path) -> PathBuf {
	let module = built.join("module");
	go_layout(
		&module,
		&std::fs::read_to_string(manifest_dir().join("tests").join("protocol.go")).unwrap(),
	);
	let exe = built.join(format!("protocol{EXE_SUFFIX}"));
	go_build(&module, &exe);
	exe
}

/// Build the Go `module` into `exe` against the api fixture's static library.
fn go_build(module: &Path, exe: &Path) {
	let step = Step {
		tests: &crate::TESTS,
		stamp: &step::stamp(exe),
		reads: &[module],
		writes: &[exe],
	};
	step.compile(go(module, &["build", "-o"]).arg(exe));
}

/// Under a `go.mod`, the generated packages import each other by its module, as the go
/// command reads it from a block among comments, and the export writes no `go.mod` of its own.
#[test]
fn go_module() {
	let module = package(
		"go_module",
		&[(
			"go.mod",
			"// module example.com/commented\nmodule ( // the app\n\t\"example.com/app\" // quoted\n)\n\ngo 1.24\n",
		)],
	);
	// Start each actual export with only its input files, including the module a caller
	// supplied inside the output. A replay requires the exact files that export produced.
	let fresh_export = |out: &Path, seed: Option<&Path>| {
		let mut reads = package_reads(&module);
		reads.extend(out.ancestors().skip(1).map(|dir| dir.join("go.mod")));
		reads.extend(seed.map(Path::to_path_buf));
		let reads: Vec<&Path> = reads.iter().map(PathBuf::as_path).collect();
		let cmd = || {
			let mut cmd = rust2_ffi();
			cmd.arg("--manifest-path")
				.arg(module.join("Cargo.toml"))
				.arg("--out")
				.arg(out)
				.env("CARGO_TARGET_DIR", module.join("build"));
			// For Go's target, whose packages alone the vet below compiles here.
			if go_target() != host() {
				cmd.args(["--target", go_target()]);
			}
			cmd
		};
		Step {
			tests: &crate::TESTS,
			stamp: &step::stamp(out),
			reads: &reads,
			writes: &[out],
		}
		.check(&cmd(), || {
			step::remove(out);
			if let Some(seed) = seed {
				step::copy(seed, &out.join("go/go.mod"));
			}
			run(&mut cmd());
		});
	};
	let out = module.join("sub").join("out");
	fresh_export(&out, None);
	assert!(
		!out.join("go").join("go.mod").exists(),
		"the export wrote a go.mod under one"
	);
	let api = std::fs::read_to_string(out.join("go/gomodule/ffi_cgo.go")).unwrap();
	assert!(api.contains("\"example.com/app/sub/out/go/rt\""), "{api}");

	// A go.mod in go/ itself makes it a module, as a release's is, which the export keeps
	// as it is, above any other, but for the requirement of rust2-std's Go module, which its
	// packages import, and which naming it in another directive is not.
	let own = module.join("own");
	let std = go_std_module();
	let go_mod = format!(
		"module example.com/own/v2 // a release\n\ngo 1.24\n\nreplace {std} => {}\n",
		go_std().display()
	);
	let seed = module.join("own.mod");
	step::write(&seed, &go_mod);
	fresh_export(&own, Some(&seed));
	let versions: BTreeMap<String, String> =
		serde_json::from_str(&std::fs::read_to_string(manifest_dir().join("release/std.json")).unwrap()).unwrap();
	assert_eq!(
		std::fs::read_to_string(own.join("go").join("go.mod")).unwrap(),
		format!("{go_mod}\nrequire {std} v{}\n", versions["go"])
	);
	let api = std::fs::read_to_string(own.join("go/gomodule/ffi_cgo.go")).unwrap();
	assert!(api.contains("\"example.com/own/v2/rt\""), "{api}");
	vet(&own.join("go"));
}

fn export_files(out: &Path) -> BTreeMap<PathBuf, Vec<u8>> {
	let mut found = BTreeMap::new();
	let mut dirs = vec![out.to_path_buf()];
	while let Some(dir) = dirs.pop() {
		for entry in std::fs::read_dir(&dir).unwrap() {
			let path = entry.unwrap().path();
			match path.is_dir() {
				true => dirs.push(path),
				false => {
					let name = path.strip_prefix(out).unwrap().to_path_buf();
					found.insert(name, std::fs::read(&path).unwrap());
				}
			}
		}
	}
	found
}

/// A checkout at another path, with the export beside it as before, exports the same
/// bytes: the crate's version hashes its manifest, which names the facade, its sibling
/// crates, and the runtime `RUST2_STD` patches in relative to the export, and cargo hashes
/// that version into every symbol.
#[test]
fn export_is_relocatable() {
	let files = [
		(
			"Cargo.toml",
			"[package]\nname = \"relocatable\"\nversion = \"0.0.0\"\nedition = \"2024\"\n\n\
			[dependencies]\nunder = { package = \"relocatable-under\", path = \"under\" }\n\n\
			[workspace]\nexclude = [\"under\"]\n",
		),
		("src/lib.rs", "pub use under::one;\n\npub fn two() -> u32 {\n\t2\n}\n"),
		(
			"under/Cargo.toml",
			"[package]\nname = \"relocatable-under\"\nversion = \"0.0.0\"\nedition = \"2024\"\n\n[lib]\nname = \"under\"\n",
		),
		("under/src/lib.rs", "pub fn one() -> u32 {\n\t1\n}\n"),
	];
	let export = |checkout: PathBuf| {
		write_all(&checkout, &files);
		// Each checkout carries its own runtime. Its build output lives at the workspace root,
		// so copying it directly avoids loading the whole stable workspace with cargo package.
		step::mirror(&manifest_dir().join("std"), &checkout.join("std"));
		let checkout = checkout.canonicalize().unwrap();
		let out = checkout.join("out");
		package_step(&checkout, &out, &["under", "std"], |step| {
			step.update(
				rust2_ffi()
					.arg("--manifest-path")
					.arg(checkout.join("Cargo.toml"))
					.arg("--out")
					.arg(&out)
					.env("RUST2_STD", checkout.join("std"))
					.env("CARGO_TARGET_DIR", checkout.join("build")),
			)
		});
		export_files(&out)
	};
	// With no symlink in it, which an export's own path must lack to be written relative.
	let root = std::fs::canonicalize(scratch()).unwrap().join("relocatable");
	let near = export(root.join("near"));
	let far = export(root.join("far/deeper/still"));
	let manifest = String::from_utf8(near[Path::new("Cargo.toml")].clone()).unwrap();
	assert!(manifest.contains("path = \"..\""), "{manifest}");
	assert!(manifest.contains("path = \"../std\""), "{manifest}");
	assert!(
		near.keys().eq(far.keys()) && near == far,
		"an export at another path differs: {:?}",
		near.iter()
			.filter(|(k, v)| far.get(*k) != Some(*v))
			.map(|(k, _)| k)
			.collect::<Vec<_>>()
	);
}

/// A type a signature names that the root does not reach, as moq-net's `kio::Pending`,
/// exports by its public path in its own crate, through a re-export or a module, even from a
/// crate the facade re-exports nothing from; one no public path names stays refused. Such a
/// crate's error still crosses as its message, and its type an `Arc` holds stays an opaque
/// handle, refused bare.
#[test]
fn unreached_types() {
	let package = package(
		"unreached_types",
		&[
			(
				"Cargo.toml",
				"[package]\nname = \"unreached_types\"\nversion = \"0.0.0\"\nedition = \"2024\"\n\n[lib]\nname = \"pkg\"\n\n\
				[features]\nrefused = []\n\n[dependencies]\nkio = { package = \"unreached-kio\", path = \"kio\" }\n\
				net = { package = \"unreached-net\", path = \"net\" }\n\
				conv = { package = \"unreached-conv\", path = \"conv\" }\n\n[workspace]\nexclude = [\"kio\", \"net\", \"conv\"]\n",
			),
			(
				"src/lib.rs",
				"pub use kio::Ready;\n\npub fn pending() -> kio::Pending {\n\tkio::Pending(1)\n}\n\n\
				pub fn version() -> kio::version::Version {\n\tkio::version::Version { major: 2 }\n}\n\n\
				#[cfg(feature = \"refused\")] pub fn seal() -> kio::Sealed {\n\tkio::sealed()\n}\n\n\
				pub fn connect() -> Result<net::Link, net::Fault> {\n\tnet::connect()\n}\n\n\
				pub fn handle() -> std::sync::Arc<net::Handle> {\n\tstd::sync::Arc::new(net::Handle(4))\n}\n\n\
				#[cfg(feature = \"refused\")] pub fn bare(handle: &net::Handle) -> u32 {\n\thandle.0\n}\n\n\
				#[cfg(feature = \"refused\")] pub fn opaque() -> Result<(), net::Opaque> {\n\tErr(net::Opaque)\n}\n\n\
				pub fn closed() -> net::Closed {\n\tnet::closed()\n}\n\n\
				pub enum Failure {\n\tNet(net::Fault),\n}\n\npub fn fail() -> Failure {\n\tFailure::Net(net::Fault)\n}\n\n\
				pub struct Buffer(Vec<u32>);\n\nimpl Buffer {\n\tpub fn new() -> Self {\n\t\tSelf(vec![1])\n\t}\n\n\
				\tpub fn drain(&mut self) -> impl Iterator<Item = u32> + '_ {\n\t\tnet::drain(&mut self.0)\n\t}\n}\n\n\
				pub fn copied(items: &[u32]) -> impl Iterator<Item = u32> + '_ {\n\titems.iter().copied()\n}\n\n\
				#[derive(Clone)]\npub struct Held<'a>(&'a u32);\n\nimpl Held<'_> {\n\tpub fn get(&self) -> u32 {\n\t\t*self.0\n\t}\n}\n\n\
				pub fn wrap(x: &u32) -> impl Clone + '_ {\n\tSome(Held(x))\n}\n\n#[derive(Clone)]\npub struct Own(u32);\n\nimpl Own {\n\tpub fn get(&self) -> u32 {\n\t\tself.0\n\t}\n}\n\npub fn own() -> impl Clone {\n\tSome(Own(1))\n}\n\n\
				#[cfg(feature = \"refused\")] impl Buffer {\n\tpub fn first(&self) -> impl Clone + '_ {\n\t\tOwn(self.0[0])\n\t}\n}\n\n\
				pub struct Counter(u32);\n\nimpl Counter {\n\tpub fn get(&self) -> u32 {\n\t\tself.0\n\t}\n}\n\n\
				impl Buffer {\n\tfn counter(&self) -> impl Into<Counter> + '_ {\n\t\tCounter(self.0[0])\n\t}\n\n\
				\tpub fn best(&self) -> impl Into<Counter> + '_ {\n\t\tself.counter()\n\t}\n}\n\n\
				pub fn copied_again(items: &[u32]) -> impl Iterator<Item = u32> + '_ {\n\tcopied(items)\n}\n\n\
				pub fn take(value: impl Into<conv::Value>) -> u32 {\n\tvalue.into().get()\n}\n",
			),
			(
				"net/Cargo.toml",
				"[package]\nname = \"unreached-net\"\nversion = \"0.0.0\"\nedition = \"2024\"\n\n[lib]\nname = \"net\"\n",
			),
			(
				"net/src/lib.rs",
				"mod link {\n\tpub struct Link(pub u32);\n\n\timpl Link {\n\t\tpub fn id(&self) -> u32 {\n\t\t\tself.0\n\t\t}\n\t}\n}\n\n\
				pub use link::Link;\n\npub struct Handle(pub u32);\n\n#[derive(Debug)]\npub struct Fault;\n\n\
				impl std::fmt::Display for Fault {\n\tfn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {\n\t\tf.write_str(\"fault\")\n\t}\n}\n\n\
				impl std::error::Error for Fault {}\n\n\
				pub struct Opaque;\n\nmod closed {\n\tpub struct Closed;\n}\n\npub type Closed = closed::Closed;\n\n\
				pub fn closed() -> closed::Closed {\n\tclosed::Closed\n}\n\n\
				pub fn connect() -> Result<Link, Fault> {\n\tOk(Link(1))\n}\n\n\
				pub struct Drain<'a>(&'a mut Vec<u32>);\n\n\
				pub fn drain(items: &mut Vec<u32>) -> Drain<'_> {\n\tDrain(items)\n}\n\n\
				impl Iterator for Drain<'_> {\n\ttype Item = u32;\n\n\tfn next(&mut self) -> Option<u32> {\n\t\tself.0.pop()\n\t}\n}\n",
			),
			(
				"conv/Cargo.toml",
				"[package]\nname = \"unreached-conv\"\nversion = \"0.0.0\"\nedition = \"2024\"\n\n[lib]\nname = \"conv\"\n",
			),
			(
				"conv/src/lib.rs",
				"pub struct Value(u32);\n\nimpl Value {\n\tpub fn new(n: u32) -> Self {\n\t\tSelf(n)\n\t}\n\n\tpub fn get(&self) -> u32 {\n\t\tself.0\n\t}\n}\n",
			),
			(
				"kio/Cargo.toml",
				"[package]\nname = \"unreached-kio\"\nversion = \"0.0.0\"\nedition = \"2024\"\n\n[lib]\nname = \"kio\"\n",
			),
			(
				"kio/src/lib.rs",
				"pub struct Ready;\n\nmod pollable {\n\tpub struct Pending(pub u32);\n\n\timpl Pending {\n\t\tpub fn id(&self) -> u32 {\n\t\t\tself.0\n\t\t}\n\t}\n}\n\npub use pollable::Pending;\n\n\
				pub mod version {\n\t#[derive(Clone, Copy)]\n\tpub struct Version {\n\t\tpub major: u32,\n\t}\n}\n\n\
				mod sealed {\n\tpub struct Sealed(pub u32);\n}\n\npub type Sealed = sealed::Sealed;\n\n\
				pub fn sealed() -> sealed::Sealed {\n\tsealed::Sealed(3)\n}\n",
			),
		],
	);
	// The export builds, naming `kio`'s types through its own dependency on `kio`.
	let out = package.join("out");
	run(rust2_ffi()
		.arg("--manifest-path")
		.arg(package.join("Cargo.toml"))
		.arg("--out")
		.arg(&out)
		.args(["--", "--no-default-features"])
		.env("CARGO_TARGET_DIR", package.join("build")));
	let glue = std::fs::read_to_string(out.join("src/c.rs")).unwrap();
	// An `impl Iterator + '_` collected at the call holds no borrow past it.
	assert!(glue.contains("fn pkg_copied("), "{glue}");
	// So does one returning another's, whose hidden type is revealed in full.
	assert!(glue.contains("fn pkg_copied_again("), "{glue}");
	// A conversion target only an `impl Into` names is reached, and taken.
	assert!(
		glue.contains("rt::Object::<::conv_reached::Value>::reserve(p0, takes, w)"),
		"{glue}"
	);
	assert!(glue.contains("::kio_reached::Pending"), "{glue}");
	// `net`'s error crosses as its message, or holds `Failure`, which holds it, an object, and
	// its `Arc` crosses as an opaque handle.
	assert!(
		glue.contains("::net_reached::Link") && !glue.contains("Fault") && !glue.contains("net_reached::Handle"),
		"{glue}"
	);
	// Apart from the export's own build, which cleans the facade each time.
	run(cargo()
		.arg("build")
		.arg("--manifest-path")
		.arg(out.join("Cargo.toml"))
		.env("CARGO_TARGET_DIR", package.join("glue")));
	// Staged on another host, with the checkout elsewhere, the merged export depends on the
	// exporting host's `kio`, not the staging host's, though only the staged target reaches it.
	let staged = package.join("wasm.json");
	run(rust2_ffi()
		.arg("--manifest-path")
		.arg(package.join("Cargo.toml"))
		.args(["--api", staged.to_str().unwrap(), "--target", WASM])
		.args(["--", "--no-default-features"])
		.env("CARGO_TARGET_DIR", package.join("build")));
	let moved = scratch().join("unreached_types-moved");
	let _ = std::fs::remove_dir_all(&moved);
	for dir in ["src", "kio", "net", "conv"] {
		step::mirror(&package.join(dir), &moved.join(dir));
	}
	std::fs::copy(package.join("Cargo.toml"), moved.join("Cargo.toml")).unwrap();
	let lib = std::fs::read_to_string(package.join("src/lib.rs")).unwrap();
	let (head, rest) = lib.split_once("pub fn pending").unwrap();
	let rest = &rest[rest.find("#[cfg(feature = \"refused\")] pub fn seal").unwrap()..];
	std::fs::write(moved.join("src/lib.rs"), format!("{head}{rest}")).unwrap();
	run(rust2_ffi()
		.arg("--manifest-path")
		.arg(moved.join("Cargo.toml"))
		.arg("--out")
		.arg(moved.join("out"))
		.arg("--with")
		.arg(&staged)
		.args(["--", "--no-default-features"])
		.env("CARGO_TARGET_DIR", moved.join("build")));
	let manifest = std::fs::read_to_string(moved.join("out/Cargo.toml")).unwrap();
	// Relative to the export, or absolute where the scratch path holds a symlink.
	let table: toml::Table = manifest.parse().unwrap();
	let kio = table["target"][WASM]["dependencies"]["kio_reached"]["path"]
		.as_str()
		.unwrap();
	assert!(kio == "../kio" || Path::new(kio) == moved.join("kio"), "{manifest}");
	// The census, with the items that fail the export.
	let census = package.join("census");
	let output = rust2_ffi()
		.arg("--manifest-path")
		.arg(package.join("Cargo.toml"))
		.arg("--census")
		.arg(&census)
		.args(["--", "--features", "refused"])
		.env("CARGO_TARGET_DIR", package.join("build"))
		.output()
		.unwrap();
	assert!(
		output.status.success(),
		"the census failed:\n{}",
		String::from_utf8_lossy(&output.stderr)
	);
	let report = std::fs::read_to_string(census.join("unreached_types.md")).unwrap();
	// `Pending`, `Version`, `Link`, `Failure`, `Buffer`, and `conv::Value` export; `Sealed`
	// alone is refused as unreached, though an alias names it. `net`'s error in `Failure` is
	// never reached, so a handle holds it by value, and `Failure`, which holds it, is an object.
	assert!(report.contains("| Types | 6 | 0 |"), "{report}");
	assert!(
		report.contains("- `Failure`: object in a value `net::Fault`"),
		"{report}"
	);
	// A type an `Arc` holds, and a `Result`'s error without `Display`, stay refused as
	// foreign; one no public path names is held by value instead.
	for refused in [
		"fn `bare` at src/lib.rs:23:29: foreign type `net::Handle`",
		"fn `opaque` at src/lib.rs:27:29: foreign type `net::Opaque`",
	] {
		assert!(report.contains(&host_path(refused, "src/lib.rs")), "{report}");
	}
	assert!(!report.contains("`closed`"), "{report}");
	// `impl Iterator + '_` lends a borrow of the receiver, so `drain` is refused and `Drain`
	// left out with it, rather than glue that does not build; so is `wrap`, whose hidden
	// `Option` holds a borrowing `Held`.
	assert!(
		report.contains("- `Buffer::drain`: type C never holds `net::Drain`"),
		"{report}"
	);
	assert!(report.contains("- `wrap`: type C never holds `Held`"), "{report}");
	// So is `best`, whose `impl Into<Counter> + '_` hides another `impl Trait` hiding a
	// `Counter`, an object its handle would hold the receiver's borrow for.
	assert!(
		report.contains("- `Buffer::best`: type C never holds `Counter`"),
		"{report}"
	);
	// The glue cannot destructure a hidden type it cannot name, so only an object crosses
	// through an `impl Trait`: `own`'s `Option` is refused, and `Own` left out with it.
	assert!(report.contains("- `own`: type C never holds `Own`"), "{report}");
	assert!(
		report.contains(&host_path(
			"fn `seal` at src/lib.rs:11:29: type not reachable from the crate root `kio::sealed::Sealed`",
			"src/lib.rs"
		)),
		"{report}"
	);
	assert_eq!(report.matches("not reachable").count(), 3, "{report}");
}

/// `go vet` over an export's `go/`, which the header beside it lets cgo check unlinked, in a
/// workspace with this checkout's rust2-std module.
fn vet(go: &Path) {
	run(Command::new("go")
		.args(["vet", "./..."])
		.current_dir(real(go))
		.env("GOWORK", go_work(go))
		.env("CGO_ENABLED", "1")
		.env("GOFLAGS", "-buildvcs=false")
		.env("GOTOOLCHAIN", "local"));
}

/// Copy [`go_staticlib`]'s stripped archive into the module's runtime under the name
/// its `#cgo LDFLAGS` line links.
fn go_library(lib: &Path, export: &Path) {
	let rt = std::fs::read_to_string(export.join("rt").join("rt.go")).unwrap();
	let mut names = rt.lines().filter_map(|line| {
		let flags = line.strip_prefix("#cgo ")?.split_once(" LDFLAGS: ${SRCDIR}/")?.1;
		Some(flags.split(' ').next().unwrap().to_string())
	});
	let (Some(name), None) = (names.next(), names.next()) else {
		panic!("the Go links no one library for the host: {rt}");
	};
	step::copy(lib, &export.join("rt").join(name));
}

/// The nightly's llvm-objcopy, which reads every target's objects.
fn llvm_objcopy() -> &'static Path {
	static OBJCOPY: OnceLock<PathBuf> = OnceLock::new();
	OBJCOPY.get_or_init(|| {
		let mut cmd = Command::new("rustc");
		step::nightly_env(&mut cmd, &workspace_dir());
		let sysroot = run(cmd.args(["--print", "sysroot"]));
		let sysroot = PathBuf::from(String::from_utf8_lossy(&sysroot.stdout).trim());
		let bin = sysroot.join("lib").join("rustlib").join(host()).join("bin");
		bin.join(format!("llvm-objcopy{EXE_SUFFIX}"))
	})
}

/// The Go command in `module`, with cgo enabled to link the fixture's static library.
fn go(module: &Path, args: &[&str]) -> Command {
	let mut cmd = Command::new("go");
	// cgo probes each generated declaration through the C compiler. On Linux the
	// dev shell's Clang handles the large API and shapes packages much faster than GCC.
	if cfg!(target_os = "linux")
		&& let Some(clang) = std::env::var_os("RUST2_CLANG")
	{
		cmd.env("CC", Path::new(&clang).with_file_name("clang"));
	}
	cmd.args(args)
		.current_dir(module)
		.env("CGO_ENABLED", "1")
		// The module is no checkout of its own, and must build with the Go on PATH.
		.env("GOFLAGS", "-buildvcs=false")
		.env("GOTOOLCHAIN", "local");
	cmd
}

/// Exporting an unchanged crate again moves no file's mtime, the lockfile's included, so a
/// build of the export stays fresh, and drops a file it no longer writes from a directory
/// it owns, but not the addon a build of Node's binding puts in `node/`. That export
/// reuses the first's files, but writes again one changed since, and every file once the
/// API changes.
#[test]
fn reexport() {
	let package = package("reexport", &[]);
	let out = package.join("out");
	// Without an earlier run's, such as the addon it planted in node/, which no export removes.
	let _ = std::fs::remove_dir_all(&out);
	let export = || {
		run(rust2_ffi()
			.arg("--manifest-path")
			.arg(package.join("Cargo.toml"))
			.arg("--out")
			.arg(&out)
			.env("CARGO_TARGET_DIR", package.join("build")))
	};
	export();
	fn files(dir: &Path) -> Vec<PathBuf> {
		let mut found = Vec::new();
		for entry in std::fs::read_dir(dir).unwrap() {
			let path = entry.unwrap().path();
			match path.is_dir() {
				true => found.extend(files(&path)),
				false => found.push(path),
			}
		}
		found.sort();
		found
	}
	let written = files(&out);
	assert!(written.contains(&out.join("Cargo.lock")), "{written:?}");
	// In the past, so a rewrite would move it.
	let past = std::time::SystemTime::UNIX_EPOCH + std::time::Duration::from_secs(1 << 30);
	for file in &written {
		let file = std::fs::File::options().write(true).open(file).unwrap();
		file.set_modified(past).unwrap();
	}
	// The record of what the export wrote, which an export that reuses it leaves alone.
	let exports = package.join("build").join("exports");
	let records = files(&exports);
	assert_eq!(records.len(), 1, "{records:?}");
	let record = &records[0];
	std::fs::File::options()
		.write(true)
		.open(record)
		.unwrap()
		.set_modified(past)
		.unwrap();
	let stray = out.join("go").join("stray").join("stray.go");
	step::write(&stray, "package stray\n");
	// rust2-std's directory too, where a module map another rust2-ffi wrote would still
	// define a clang module.
	let stray_std = out.join("include").join("rust2").join("stray.modulemap");
	step::write(&stray_std, "module Stray {}\n");
	let built = out.join("node").join("reexport.node");
	step::write(&built, "\u{7f}ELF");
	export();
	let mut kept = written.clone();
	kept.push(built);
	kept.sort();
	assert_eq!(
		files(&out),
		kept,
		"the second export wrote other files, or removed the addon a build put in node/"
	);
	for file in &written {
		let mtime = std::fs::metadata(file).unwrap().modified().unwrap();
		assert_eq!(mtime, past, "the second export rewrote {}", file.display());
	}
	assert!(
		!stray.parent().unwrap().exists(),
		"the export kept what it no longer writes"
	);
	assert!(
		!stray_std.exists(),
		"the export kept a file in rust2-std's headers it does not write"
	);
	let reused = || std::fs::metadata(record).unwrap().modified().unwrap() == past;
	assert!(reused(), "the export of an unchanged crate generated its files again");
	let header = out.join("include").join("reexport.h");
	let written = std::fs::read_to_string(&header).unwrap();
	step::write(&header, "changed\n");
	export();
	assert_eq!(
		std::fs::read_to_string(&header).unwrap(),
		written,
		"the export reused a file changed since"
	);
	assert!(!reused(), "the export kept the record of files that changed since");
	// A directory the export owns, or one within it, moved away and linked back, is replaced
	// by the files.
	#[cfg(unix)]
	for dir in [out.join("go"), out.join("go").join("rt")] {
		let moved = scratch().join("reexport-moved");
		let _ = std::fs::remove_dir_all(&moved);
		std::fs::rename(&dir, &moved).unwrap();
		std::os::unix::fs::symlink(&moved, &dir).unwrap();
		let linked = files(&dir);
		assert!(!linked.is_empty(), "the export wrote nothing in {}", dir.display());
		export();
		assert!(!dir.is_symlink(), "the export kept the link at {}", dir.display());
		assert_eq!(files(&dir), linked, "the export reused files behind a link it removed");
	}
	step::write(
		&package.join("src").join("lib.rs"),
		"pub fn one() -> u32 {\n\t1\n}\n\npub fn two() -> u32 {\n\t2\n}\n",
	);
	export();
	assert!(
		std::fs::read_to_string(&header).unwrap().contains("reexport_two("),
		"the export reused the files of another API"
	);
	// An item it refuses leaves the exported API as it was, but the export fails, writing nothing.
	let api = out.join("api.json");
	std::fs::File::options()
		.write(true)
		.open(&api)
		.unwrap()
		.set_modified(past)
		.unwrap();
	step::write(
		&package.join("src").join("lib.rs"),
		"pub fn one() -> u32 {\n\t1\n}\n\npub fn two() -> u32 {\n\t2\n}\n\npub fn pair(pair: (&str, u8)) -> u8 {\n\tpair.1\n}\n",
	);
	let failed = rust2_ffi()
		.arg("--manifest-path")
		.arg(package.join("Cargo.toml"))
		.arg("--out")
		.arg(&out)
		.env("CARGO_TARGET_DIR", package.join("build"))
		.output()
		.unwrap();
	assert!(!failed.status.success(), "the export of a refused item passed");
	assert_eq!(
		std::fs::metadata(&api).unwrap().modified().unwrap(),
		past,
		"a failed export wrote its API"
	);
}

/// A step replays while what it reads and what it wrote are as it left them, and runs again
/// once either changes; a failure a test expects replays too.
#[test]
fn step_reruns_on_change() {
	let dir = scratch().join("step");
	let _ = std::fs::remove_dir_all(&dir);
	let (input, repo) = (dir.join("input"), dir.join("repo"));
	step::write(&input, "one");
	let stamp = dir.join("init.stamp");
	let step = Step {
		tests: &crate::TESTS,
		stamp: &stamp,
		reads: &[&input],
		writes: &[&repo],
	};
	let head = repo.join(".git").join("HEAD");
	let past = std::time::SystemTime::UNIX_EPOCH + std::time::Duration::from_secs(1 << 30);
	// Whether the step ran since `head` was last set in the past.
	let ran = |run: &dyn Fn()| {
		let file = std::fs::File::options().write(true).open(&head).unwrap();
		file.set_modified(past).unwrap();
		run();
		std::fs::metadata(&head).unwrap().modified().unwrap() != past
	};
	let init = || {
		step.run(Command::new("git").args(["init", "--quiet"]).arg(&repo));
	};
	init();
	assert!(!ran(&init), "an unchanged step ran again");
	step::write(&input, "two");
	assert!(ran(&init), "a step whose input changed replayed");
	step::write(&repo.join("stray"), "");
	assert!(ran(&init), "a step whose output changed replayed");
	assert!(
		!repo.join("stray").exists(),
		"a step's run kept what an earlier one left"
	);

	let stamp = dir.join("failed.stamp");
	let failed = Step {
		tests: &crate::TESTS,
		stamp: &stamp,
		reads: &[&input],
		writes: &[],
	};
	let first = failed.output(Command::new("git").arg("--no-such-flag"));
	assert!(
		!first.status.success() && stamp.exists(),
		"an expected failure was not kept"
	);
	let again = failed.output(Command::new("git").arg("--no-such-flag"));
	assert_eq!((again.status, again.stderr), (first.status, first.stderr));
}

/// A relative `CARGO_TARGET_DIR` is the caller's, wherever cargo runs.
#[test]
fn relative_target() {
	let dir = scratch().join("relative");
	std::fs::create_dir_all(&dir).unwrap();
	let census = dir.join("census");
	let output = rust2_ffi()
		.arg("--manifest-path")
		.arg(manifest_dir().join("fixtures/api/Cargo.toml"))
		.arg("--census")
		.arg(&census)
		.current_dir(&dir)
		.env("CARGO_TARGET_DIR", "build")
		.output()
		.expect("running rust2-ffi");
	let stderr = String::from_utf8_lossy(&output.stderr);
	assert!(output.status.success(), "the census failed:\n{stderr}");
	let text = std::fs::read_to_string(census.join("api-fixture.md")).unwrap();
	// The fixture exports whole: every row counts no refusal.
	let refused = (text.lines())
		.take_while(|line| !line.starts_with("Exported types:"))
		.filter_map(|line| line.split(" | ").nth(2)?.parse::<usize>().ok());
	assert_eq!(refused.sum::<usize>(), 0, "the census refuses some:\n{text}");
	for line in [
		"- `Lease`: object no export returns",
		"- `Void`: object no export returns",
		"- `release`: type C never holds `Lease`",
		"- `handover`: type C never holds `tls::held::Handoff`",
		"- `Unnamed`: generic type no export instantiates",
		"- `blame`: type C never holds `tls::held::Invalid`",
		// A type parameter only another crate's trait bounds, which no export implements.
		"- `pump`: bound no type C holds meets `tls::held::Stream`",
	] {
		assert!(text.contains(line), "the census lists no `{line}`:\n{text}");
	}
	// Its error a handle C never holds, `verify` still exports, the error as its message.
	assert!(!text.contains("`verify`"), "the census lists `verify`:\n{text}");
	// Nor does `parse_cert`'s, though it borrows the text.
	assert!(!text.contains("`parse_cert`"), "the census lists `parse_cert`:\n{text}");
	assert!(dir.join("build").exists());
}

#[test]
fn reject() {
	let out = scratch().join("reject").join("out");
	let output = refuse("reject", &out, &[], &[]);
	assert!(!output.status.success(), "exporting reject succeeded");
	let errors = refusals(&output);
	// Every refusal says how to change the facade.
	for error in &errors {
		assert!(error.contains("\n\thelp: "), "no help for {error}");
	}
	let expected = manifest_dir().join("fixtures/reject/expected.txt");
	let source = "reject/src/lib.rs";
	let found = errors.join("\n") + "\n";
	if std::env::var_os("UPDATE_EXPECT").is_some() {
		std::fs::write(&expected, portable_path(&found, source)).unwrap();
		return;
	}
	assert_eq!(found, host_path(&std::fs::read_to_string(expected).unwrap(), source));
}

/// `text`, which names the source `path` with `/` as the expected files spell it, in the
/// host's form, as rustc's diagnostics name it: with `\` on Windows.
fn host_path(text: &str, path: &str) -> String {
	text.replace(path, &path.replace('/', std::path::MAIN_SEPARATOR_STR))
}

/// `text`, which names the source `path` in the host's form, as the expected files spell it.
fn portable_path(text: &str, path: &str) -> String {
	text.replace(&path.replace('/', std::path::MAIN_SEPARATOR_STR), path)
}

/// A function instantiating itself without end, two ways at each step, refused at the
/// recursion limit as rustc's collector refuses it, rather than walked until memory runs out.
#[test]
fn lacks_recursion() {
	let dir = scratch().join("lacks").join("recursion");
	let output = refuse("lacks", &dir, &[WEB], &["--features", "recursion"]);
	assert!(!output.status.success(), "exporting lacks succeeded");
	let stderr = String::from_utf8_lossy(&output.stderr);
	assert!(
		stderr.contains("rust2-ffi: reached the recursion limit while instantiating `lacks::nest`"),
		"{stderr}"
	);
}

/// What the web target's host lacks, refused at the call in the crate's own code nearest
/// it, by every route the walk follows. Without the call of an undefined C function, whose
/// module would not link, the module builds anyway: what it imports that the binding does
/// not implement is exactly what the refusals name.
#[test]
fn lacks() {
	let dir = scratch().join("lacks");
	let output = refuse("lacks", &dir.join("undefined"), &[WEB], &["--features", "undefined"]);
	assert!(!output.status.success(), "exporting lacks succeeded");
	let prefix = format!("{}{}", manifest_dir().display(), std::path::MAIN_SEPARATOR);
	let refused: Vec<String> = errors(&output).iter().map(|e| e.replace(&prefix, "")).collect();
	let expected = manifest_dir().join("fixtures/lacks/expected.txt");
	let source = "fixtures/lacks/src/lib.rs";
	let found = refused.join("\n") + "\n";
	if std::env::var_os("UPDATE_EXPECT").is_some() {
		std::fs::write(&expected, portable_path(&found, source)).unwrap();
	} else {
		assert_eq!(found, host_path(&std::fs::read_to_string(&expected).unwrap(), source));
	}

	let out = dir.join("out");
	let output = refuse("lacks", &out, &[WEB], &[]);
	assert!(!output.status.success(), "exporting lacks succeeded");
	// Each `module.name` a refusal names.
	let named: BTreeSet<String> = (errors(&output).iter())
		.flat_map(|error| {
			error
				.split('`')
				.skip(1)
				.step_by(2)
				.map(str::to_string)
				.collect::<Vec<_>>()
		})
		.filter(|token| {
			token
				.split_once('.')
				.is_some_and(|(m, n)| !m.is_empty() && !n.contains(['.', ' ', ':']))
		})
		.collect();
	let target = dir.join("glue");
	run(cargo()
		.args(["build", "--quiet", "--locked", "--manifest-path"])
		.arg(out.join("Cargo.toml"))
		.arg("--target-dir")
		.arg(&target)
		.args(["--target", WEB, "--features", "web"])
		.env("RUSTFLAGS", WEB_RUSTFLAGS));
	let wasm = std::fs::read(target.join(WEB).join("debug").join("lacks.wasm")).unwrap();
	// The WASI functions the runtime implements, each a method of its `wasi` object.
	let runtime = std::fs::read_to_string(manifest_dir().join("wasm/runtime/rt.ts")).unwrap();
	let wasi = &runtime[runtime.find("\nconst wasi = {\n").unwrap()..];
	let wasi = &wasi[..wasi.find("\n};\n").unwrap()];
	let implemented: Vec<&str> = (wasi.lines())
		.filter_map(|line| line.strip_prefix('\t')?.split_once('(').map(|(name, _)| name))
		.filter(|name| name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_'))
		.collect();
	// The binding's own module's functions: each the generated TypeScript names.
	let binding: String = (std::fs::read_dir(out.join("web")).unwrap())
		.map(|entry| std::fs::read_to_string(entry.unwrap().path()).unwrap())
		.collect();
	// The host modules' functions, each a method of its module's object.
	let host = std::fs::read_to_string(manifest_dir().join("wasm/runtime/host.ts")).unwrap();
	let hosted = |module: &str, name: &str| {
		let Some(at) = host.find(&format!("// #region host {module}\n")) else {
			return false;
		};
		let region = &host[at..];
		region[..region.find("// #endregion").unwrap()].contains(&format!("\n\t{name}("))
	};
	let mut lacking = BTreeSet::new();
	for payload in wasmparser::Parser::new(0).parse_all(&wasm) {
		if let wasmparser::Payload::ImportSection(section) = payload.unwrap() {
			for import in section.into_imports() {
				let import = import.unwrap();
				let has = match import.module {
					"rust2" => binding.contains(import.name),
					"wasi_snapshot_preview1" => implemented.contains(&import.name),
					module => hosted(module, import.name),
				};
				if !has {
					lacking.insert(format!("{}.{}", import.module, import.name));
				}
			}
		}
	}
	assert!(!lacking.is_empty(), "the module imports nothing the host lacks");
	assert_eq!(
		lacking, named,
		"the module's imports the host lacks, and what the export refused"
	);
}

/// Each of rust2-ffi's errors the export printed, sorted: at its span, then each of its
/// notes at its own.
fn errors(output: &Output) -> Vec<String> {
	diagnostics(output, false)
}

/// [`errors`], each with its `help:` notes after its span notes, which a refusal carries
/// for how to change the facade. A baseline break's names a path, so [`errors`] leaves it out.
fn refusals(output: &Output) -> Vec<String> {
	diagnostics(output, true)
}

fn diagnostics(output: &Output, helps: bool) -> Vec<String> {
	let stderr = String::from_utf8_lossy(&output.stderr);
	let lines: Vec<&str> = stderr.lines().collect();
	let at = |i: usize| {
		lines[i + 1..]
			.iter()
			.take_while(|l| !l.starts_with("error") && !l.starts_with("warning") && !l.starts_with("note: "))
			.find_map(|l| l.trim_start().strip_prefix("--> "))
			.unwrap_or("no span")
	};
	let mut errors: Vec<String> = Vec::new();
	let mut ours = false;
	for (i, line) in lines.iter().enumerate() {
		if let Some(error) = line.strip_prefix("error: rust2-ffi:") {
			errors.push(format!("{}: rust2-ffi:{error}", at(i)));
			ours = true;
		} else if line.starts_with("error") || line.starts_with("warning") {
			ours = false;
		} else if let Some(note) = line.strip_prefix("note: ")
			&& ours
		{
			let error = errors.last_mut().expect("a note follows its error");
			*error += &format!("\n\t{}: note: {note}", at(i));
		} else if helps
			&& ours
			&& let Some(help) = line.trim_start().strip_prefix("= help: ")
		{
			let error = errors.last_mut().expect("a help follows its error");
			*error += &format!("\n\thelp: {help}");
		}
	}
	errors.sort();
	errors
}

#[test]
fn auto_baseline() {
	let dir = package("auto_baseline", &[]);
	let baseline = dir.join("api.json");
	let _ = std::fs::remove_file(&baseline);
	let cli = |mode: &str, path: &Path| {
		let mut cmd = rust2_ffi();
		cmd.arg("--manifest-path")
			.arg(dir.join("Cargo.toml"))
			.arg(mode)
			.arg(path)
			.env("CARGO_TARGET_DIR", dir.join("build"));
		cmd
	};
	let out = dir.join("out");
	run(&mut cli("--out", &out));
	let api = out.join("api.json");
	let before = std::fs::read(&api).unwrap();
	std::fs::write(&baseline, &before).unwrap();
	write_all(&dir, &[("src/lib.rs", "pub fn two() -> u32 { 2 }\n")]);
	let fails = |cmd: &mut Command, message: &str| {
		let output = output(cmd);
		let stderr = String::from_utf8_lossy(&output.stderr);
		assert!(
			!output.status.success() && stderr.contains(message),
			"{cmd:?}: {stderr}"
		);
	};
	fails(
		&mut cli("--out", &out),
		"the API breaks the baseline at fn `auto_baseline::one`",
	);
	assert_eq!(std::fs::read(&api).unwrap(), before);
	fails(&mut cli("--out", &dir), "the api.json the export writes");
	run(cli("--out", &out).arg("--no-baseline"));
	fails(cli("--out", &dir).arg("--baseline").arg(&api), "would overwrite");
	run(cli("--out", &dir.join("other")).arg("--baseline").arg(&api));
	assert_eq!(std::fs::read(&baseline).unwrap(), before);
	fails(
		cli("--out", &out).arg("--baseline").arg(&api).arg("--no-baseline"),
		"mutually exclusive",
	);
	for mode in ["--census", "--api"] {
		fails(cli(mode, &out).arg("--no-baseline"), "with --out");
	}
}

/// Exports against the committed `api.json` that lose what it proves: each fails at its item,
/// naming the facts, the target, and the calls down to what broke the proof, while a change
/// that loses nothing, or a loss already accepted, passes.
#[test]
fn lost_facts() {
	let source = |[locked, looped, checked, dynamic, retyped, eq, drop, deref, extra]: [&str; 9]| {
		format!(
			"use std::sync::Mutex;\n\nstatic SHARED: Mutex<()> = Mutex::new(());\n\n\
			fn wait(n: u64) -> u64 {{\n\tlet _guard = SHARED.lock();\n\tn\n}}\n\n\
			trait Read {{\n\tfn read(&self) -> u64;\n}}\n\n\
			impl Read for u64 {{\n\tfn read(&self) -> u64 {{\n\t\t*self\n\t}}\n}}\n\n\
			pub struct Counter {{\n\tn: u64,\n}}\n\n\
			impl Counter {{\n\
			\tpub fn new(n: u64) -> Self {{\n\t\tSelf {{ n }}\n\t}}\n\n\
			\tpub fn locked(&self) -> u64 {{\n\t\t{locked}\n\t}}\n\n\
			\tpub fn looped(&self) -> u64 {{\n\t\t{looped}\n\t}}\n\n\
			\tpub fn checked(&self) -> u64 {{\n\t\t{checked}\n\t}}\n\n\
			\tpub fn dynamic(&self) -> u64 {{\n\t\t{dynamic}\n\t}}\n\n\
			\tpub fn retyped(&self) -> {retyped}\n}}\n\n\
			{eq}\npub struct Part(u64);\n\n\
			#[derive(PartialEq)]\npub struct Key {{\n\tpart: Part,\n}}\n\n\
			impl Key {{\n\tpub fn new(n: u64) -> Self {{\n\t\tSelf {{ part: Part(n) }}\n\t}}\n}}\n\n\
			pub struct Held(u64);\n\nimpl Held {{\n\tpub fn new(n: u64) -> Self {{\n\t\tSelf(n)\n\t}}\n}}\n\n\
			impl Drop for Held {{\n\tfn drop(&mut self) {{\n\t\t{drop}\n\t}}\n}}\n{extra}\n\
			pub struct Named {{\n\tpub text: String,\n\tn: u64,\n}}\n\n\
			impl Named {{\n\tpub fn new(n: u64) -> Self {{\n\t\tSelf {{ text: String::new(), n }}\n\t}}\n}}\n\n\
			pub struct Outer(Named);\n\nimpl Outer {{\n\tpub fn new(n: u64) -> Self {{\n\t\tSelf(Named::new(n))\n\t}}\n}}\n\n\
			impl std::ops::Deref for Outer {{\n\ttype Target = Named;\n\n\tfn deref(&self) -> &Named {{\n\t\t{deref}\n\t}}\n}}\n"
		)
	};
	const READ: &str = "self.n";
	const KEPT: [&str; 9] = [
		READ,
		READ,
		READ,
		READ,
		"u64 {\n\t\tself.n\n\t}",
		"#[derive(PartialEq)]",
		"self.0 = 0;",
		"&self.0",
		"\npub fn gained(n: u64) -> u64 {\n\twait(n)\n}\n",
	];
	const CUSTOM: &str = "\n#[global_allocator]\nstatic CUSTOM: std::alloc::System = std::alloc::System;\n";
	// Two targets, so a loss on one names it alone.
	let targets = [WASM, host()];
	let committed = scratch().join("lost_facts-base/out/api.json");
	// Each source in a package of its own, whose committed baseline is the first's export.
	let export = |case: &str, source: &str, args: &[&str], cargo: &[&str]| {
		let manifest = "[package]\nname = \"lost_facts\"\nversion = \"0.0.0\"\nedition = \"2024\"\n\n\
			[dependencies]\nheap = { path = \"heap\", optional = true }\n\n[workspace]\n";
		let heap = "[package]\nname = \"heap\"\nversion = \"0.0.0\"\nedition = \"2024\"\n";
		let dir = package(
			&format!("lost_facts-{case}"),
			&[
				("Cargo.toml", manifest),
				("src/lib.rs", source),
				("heap/Cargo.toml", heap),
				("heap/src/lib.rs", CUSTOM),
			],
		);
		if case != "base" {
			step::copy(&committed, &dir.join("api.json"));
		}
		let mut cmd = rust2_ffi();
		cmd.arg("--manifest-path")
			.arg(dir.join("Cargo.toml"))
			.arg("--out")
			.arg(dir.join("out"))
			.args(targets.iter().flat_map(|target| ["--target", target]))
			.args(args)
			.arg("--")
			.args(cargo)
			.env("CARGO_TARGET_DIR", dir.join("build"));
		(output(&mut cmd), dir)
	};
	let passes = |case: &str, source: &str, args: &[&str], cargo: &[&str]| {
		let (output, dir) = export(case, source, args, cargo);
		assert!(
			output.status.success(),
			"{case} failed:\n{}",
			String::from_utf8_lossy(&output.stderr)
		);
		std::fs::read_to_string(dir.join("out/api.json")).unwrap()
	};
	// Each error and note whose span is in the package, after the source line it is at.
	let fails = |case: &str, source: &str| {
		let (output, dir) = export(case, source, &[], &[]);
		assert!(!output.status.success(), "{case} passed");
		assert!(!dir.join("out/api.json").exists(), "{case} wrote its API");
		let lines: Vec<&str> = source.lines().collect();
		(errors(&output).join("\n").lines())
			.filter_map(|line| {
				let (at, what) = line.trim_start().split_once("src/lib.rs:")?.1.split_once(": ")?;
				let row: usize = at.split(':').next()?.parse().ok()?;
				// std's crates have a `src/lib.rs` too.
				let line = lines.get(row - 1).filter(|_| !line.contains("library/"))?;
				Some(format!("{} <- {what}", line.trim()))
			})
			.collect::<Vec<String>>()
	};
	let with = |changes: &[(usize, &'static str)]| {
		let mut parts = KEPT;
		for &(at, part) in changes {
			parts[at] = part;
		}
		source(parts)
	};
	let api = passes("base", &source(KEPT), &[], &[]);
	assert!(!api.contains("\"causes\""), "api.json holds what moves with a body");
	let locks = with(&[(0, "wait(self.n)")]);
	let slow = || {
		let errors = fails(
			"slow",
			&with(&[
				(0, "wait(self.n)"),
				(
					1,
					"let mut n = self.n;\n\t\twhile n > 9 {\n\t\t\tn = n.wrapping_sub(2);\n\t\t}\n\t\tn",
				),
				(
					2,
					"#[cfg(target_arch = \"wasm32\")]\n\t\treturn self.n + 1;\n\t\t#[cfg(not(target_arch = \"wasm32\"))]\n\t\tself.n",
				),
				(3, "let read: &dyn Read = &self.n;\n\t\tread.read()"),
				// Its break is all it reports.
				(4, "u32 {\n\t\twait(self.n) as u32\n\t}"),
				(
					5,
					"impl PartialEq for Part {\n\tfn eq(&self, other: &Self) -> bool {\n\t\twait(self.0) == other.0\n\t}\n}\n",
				),
				(6, "wait(self.0);"),
				// A field lent where it lies is proven, until the way to it is not.
				(7, "wait(self.0.n);\n\t\t&self.0"),
			]),
		);
		let mut both = targets;
		both.sort();
		let both = both.join(", ");
		let all = "`no_block`, `no_foreign_callback`";
		let lost = |item: &str, facts: &str, targets: &str, bindings: &str| {
			format!("rust2-ffi: {item} is no longer proven {facts} on {targets}, which can slow its {bindings}")
		};
		let method = |name: &str, facts: &str, targets: &str, bindings: &str| {
			let what = lost(&format!("fn `lost_facts::Counter::{name}`"), facts, targets, bindings);
			format!("pub fn {name}(&self) -> u64 {{ <- {what}")
		};
		let every = "Kotlin, Node, Python bindings";
		assert_eq!(
			errors,
			[
				method("locked", all, &both, every),
				format!("wait(self.n) <- note: {all} breaks here: it calls `wait`"),
				"let _guard = SHARED.lock(); <- note: which calls `std::sync::Mutex::<()>::lock`".to_string(),
				method("looped", "`no_block`", &both, every),
				"while n > 9 { <- note: `no_block` breaks here: it loops, which bounds no number of steps"
					.to_string(),
				method("checked", all, WASM, every),
				format!(
					"return self.n + 1; <- note: {all} breaks here: it panics on arithmetic overflow, which runs the panic hook"
				),
				method("dynamic", all, &both, every),
				format!("read.read() <- note: {all} breaks here: it calls `<dyn Read as Read>::read`"),
				"fn read(&self) -> u64; <- note: which is called through `dyn`, which may run any impl".to_string(),
				"pub fn retyped(&self) -> u32 { <- rust2-ffi: the API breaks the baseline at fn `lost_facts::Counter::retyped`: its return type"
					.to_string(),
				format!(
					"pub struct Key {{ <- {}",
					lost("type `lost_facts::Key`", "`leaf_eq`", &both, "Python binding")
				),
				"part: Part, <- note: `leaf_eq` breaks here: it compares or hashes a `Part`".to_string(),
				"impl PartialEq for Part { <- note: which runs an impl for `Part` that is not derived".to_string(),
				format!(
					"pub struct Held(u64); <- {}",
					lost("type `lost_facts::Held`", "`trivial_drop`", &both, "Python binding")
				),
				"wait(self.0); <- note: which calls `wait`".to_string(),
				"let _guard = SHARED.lock(); <- note: which calls `std::sync::Mutex::<()>::lock`".to_string(),
				format!(
					"pub text: String, <- {}",
					lost("field `lost_facts::Outer::text`", all, &both, every)
				),
				format!("pub struct Outer(Named); <- note: {all} breaks here: it is reached through the `Deref` of `Outer`"),
				"wait(self.0.n); <- note: which calls `wait`".to_string(),
				"let _guard = SHARED.lock(); <- note: which calls `std::sync::Mutex::<()>::lock`".to_string(),
			]
		);
	};
	let allocator = || {
		let errors = fails("allocator", &with(&[(8, CUSTOM)]));
		let chain = |fact: &str| {
			format!(
				"#[global_allocator] <- note: `{fact}` breaks here: it frees memory through the `#[global_allocator]` of the crate `lost_facts`, which may run any code"
			)
		};
		let items: Vec<&str> = errors
			.iter()
			.step_by(2)
			.map(|e| e.split(" <- ").next().unwrap())
			.collect();
		assert_eq!(
			items,
			[
				"pub struct Counter {",
				"pub struct Key {",
				"pub struct Held(u64);",
				"#[global_allocator]"
			]
		);
		let library = errors.iter().find(|e| e.contains("library `lost_facts`")).unwrap();
		assert!(library.contains("`system_allocator` on "), "{library}");
		assert!(
			library.ends_with("which can slow its Node, Python bindings"),
			"{library}"
		);
		let notes: Vec<&String> = errors.iter().skip(1).step_by(2).collect();
		let freed = chain("trivial_drop");
		assert_eq!(notes, [&freed, &freed, &freed, &chain("system_allocator")]);
	};
	// One a dependency sets, at its attribute there.
	let dependency = || {
		let source = with(&[(8, "\nextern crate heap;\n")]);
		let (output, _) = export("dependency", &source, &[], &["--features", "heap"]);
		assert!(!output.status.success());
		let errors = errors(&output).join("\n");
		let breaks = errors.lines().any(|line| {
			line.contains("heap/src/lib.rs:2:1: note: `system_allocator` breaks here")
				&& line.contains("`#[global_allocator]` of the crate `heap`")
		});
		assert!(breaks, "{errors}");
	};
	step::parallel(vec![
		Box::new(slow),
		Box::new(allocator),
		Box::new(dependency),
		// Every body moved, one of them now proven.
		Box::new(|| {
			let moved = format!(
				"// Moved.\n\n{}",
				with(&[(8, "\npub fn gained(n: u64) -> u64 {\n\tn\n}\n")])
			);
			passes("moved", &moved, &[], &[]);
		}),
		// An atomic's one step, which a static no longer rules out.
		Box::new(|| {
			let counted = with(&[(
				0,
				"static READS: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);\n\t\t\
				READS.fetch_add(1, std::sync::atomic::Ordering::Relaxed);\n\t\tself.n",
			)]);
			passes("static", &counted, &[], &[]);
		}),
		// The last release's API, which the loss was accepted since.
		Box::new(|| {
			passes("accepted", &locks, &["--baseline", committed.to_str().unwrap()], &[]);
		}),
		// Another profile's bodies, which prove other facts.
		Box::new(|| {
			passes("profile", &locks, &[], &["--profile", "dev"]);
		}),
	]);
}

/// Cleanup must refuse a baseline anywhere below a replaced directory, and adding a thrown
/// type can remove a Swift overload without changing its Rust function.
fn lock_host() {
	let dir = scratch().join("lock-host");
	let base = dir.join("base");
	export("lock", &base, &[], &[]);
	let baseline = base.join("api.json");
	let before = std::fs::read(&baseline).unwrap();
	for replaced in ["go", "include/lock"] {
		let out = dir.join(replaced.replace('/', "-"));
		let baseline = out.join(replaced).join("nested/baseline.json");
		std::fs::create_dir_all(baseline.parent().unwrap()).unwrap();
		std::fs::write(&baseline, &before).unwrap();
		let args = ["--baseline".as_ref(), baseline.as_os_str()];
		let output = exporter("lock", &out, &[], &args, &[]).output().unwrap();
		assert!(!output.status.success(), "export deleted baseline inside {replaced}");
		assert_eq!(std::fs::read(&baseline).unwrap(), before);
		assert!(String::from_utf8_lossy(&output.stderr).contains("export replaces"));
	}

	let args = ["--baseline".as_ref(), baseline.as_os_str()];
	let out = dir.join("thrown");
	let _ = std::fs::remove_dir_all(&out);
	let output = refused(
		&mut exporter("lock", &out, &[], &args, &["--features", "thrown"]),
		&out,
		&[&baseline],
	);
	assert!(!output.status.success(), "removed Swift overload passed the lock");
	let stderr = String::from_utf8_lossy(&output.stderr);
	assert!(
		stderr.contains(
			"overload omitting Rust parameter indices 0 (zero-based): its Swift name `debugDescription` is no longer exported"
		),
		"{stderr}"
	);
	assert!(!out.join("api.json").exists());
}

/// The lock fixture exported for wasm32 and the host, whose API each check of the lock takes
/// as its baseline.
struct LockBase {
	dir: PathBuf,
	targets: [&'static str; 2],
	baseline: PathBuf,
	before: Vec<u8>,
}

impl LockBase {
	/// A baseline without names, of every language or of one, refuses the export, and one
	/// without any still has its structure checked.
	fn missing_names(&self) {
		let LockBase {
			dir, targets, before, ..
		} = self;
		let targets: &[&str] = targets;
		let json: serde_json::Value = serde_json::from_slice(before).unwrap();
		for missing in ["all", "Go"] {
			let mut bad = json.clone();
			if missing == "all" {
				bad.as_object_mut().unwrap().remove("names");
			} else {
				bad["names"].as_object_mut().unwrap().remove(missing);
			}
			let path = dir.join(format!("missing-{missing}.json"));
			std::fs::write(&path, serde_json::to_vec(&bad).unwrap()).unwrap();
			let args = ["--baseline".as_ref(), path.as_os_str()];
			let out = dir.join(format!("missing-{missing}"));
			let _ = std::fs::remove_dir_all(&out);
			let output = refused(&mut exporter("lock", &out, targets, &args, &[]), &out, &[&path]);
			assert!(!output.status.success());
			assert_eq!(
				String::from_utf8_lossy(&output.stderr)
					.matches("baseline lacks")
					.count(),
				1
			);
			assert!(!out.exists(), "a baseline without names wrote {}", out.display());
		}
		// A baseline from before names were kept still has its structure checked.
		let path = dir.join("missing-all.json");
		let args = ["--baseline".as_ref(), path.as_os_str()];
		let out = dir.join("missing-next");
		let _ = std::fs::remove_dir_all(&out);
		let output = refused(
			&mut exporter("lock", &out, targets, &args, &["--features", "next"]),
			&out,
			&[&path],
		);
		assert!(!out.exists(), "a refused export wrote {}", out.display());
		assert!(!output.status.success());
		let stderr = String::from_utf8_lossy(&output.stderr);
		assert!(stderr.contains("baseline lacks binding names"), "{stderr}");
		assert!(
			stderr.contains("the API breaks the baseline at fn `lock::removed`: it is removed"),
			"no structural break against a baseline without names:\n{stderr}"
		);
	}

	/// A baseline the export would overwrite, by its path or a hard link, refuses it.
	fn own_baseline(&self) {
		let LockBase {
			dir,
			targets,
			baseline,
			before,
		} = self;
		let targets: &[&str] = targets;
		let args = ["--baseline".as_ref(), baseline.as_os_str()];
		let itself = exporter("lock", &dir.join("base"), targets, &args, &[])
			.output()
			.expect("running rust2-ffi");
		assert!(!itself.status.success(), "a baseline the export would overwrite passed");
		assert_eq!(
			std::fs::read(baseline).unwrap(),
			*before,
			"the export overwrote its baseline"
		);
		let linked = dir.join("linked");
		let _ = std::fs::remove_dir_all(&linked);
		std::fs::create_dir_all(&linked).unwrap();
		std::fs::hard_link(baseline, linked.join("api.json")).unwrap();
		let args = ["--baseline".as_ref(), baseline.as_os_str()];
		let link = exporter("lock", &linked, targets, &args, &[])
			.output()
			.expect("running rust2-ffi");
		assert!(
			!link.status.success(),
			"a hard-linked baseline the export would overwrite passed"
		);
		assert_eq!(
			std::fs::read(baseline).unwrap(),
			*before,
			"the export overwrote its hard-linked baseline"
		);
	}

	/// A baseline of another library breaks, as every path starts with the library's name.
	fn other_library(&self) {
		let LockBase {
			dir, targets, before, ..
		} = self;
		let targets: &[&str] = targets;
		let renamed = dir.join("renamed.json");
		std::fs::write(
			&renamed,
			String::from_utf8(before.clone())
				.unwrap()
				.replace("\"lock\"", "\"other\""),
		)
		.unwrap();
		let args = ["--baseline".as_ref(), renamed.as_os_str()];
		let out = dir.join("renamed");
		let other = refused(&mut exporter("lock", &out, targets, &args, &[]), &out, &[&renamed]);
		assert!(!other.status.success(), "a baseline of another library passed");
		let stderr = String::from_utf8_lossy(&other.stderr);
		assert!(
			stderr.contains("library `other`: it is now `lock`"),
			"no library error:\n{stderr}"
		);
	}

	/// A baseline an earlier export wrote, before records had their sizes, still reads.
	fn older(&self) {
		let LockBase {
			dir, targets, before, ..
		} = self;
		let targets: &[&str] = targets;
		let older = dir.join("older.json");
		let mut json = String::from_utf8(before.clone()).unwrap();
		while let Some(at) = json.find(",\"sizes\":{") {
			let end = at + json[at..].find('}').unwrap() + 1;
			json.replace_range(at..end, "");
		}
		std::fs::write(&older, json).unwrap();
		let args = ["--baseline".as_ref(), older.as_os_str()];
		let out = dir.join("older");
		exported(&mut exporter("lock", &out, targets, &args, &[]), &out, &[&older]);
	}

	/// The export with the baseline and `feature`, which must break it.
	fn locked(&self, feature: &str) -> Output {
		let LockBase {
			dir, targets, baseline, ..
		} = self;
		let targets: &[&str] = targets;
		let args = ["--baseline".as_ref(), baseline.as_os_str()];
		let out = dir.join(feature);
		let cargo = ["--features", feature];
		refused(&mut exporter("lock", &out, targets, &args, &cargo), &out, &[baseline])
	}

	/// An addition passes.
	fn added(&self) {
		let LockBase {
			dir, targets, baseline, ..
		} = self;
		let targets: &[&str] = targets;
		let args = ["--baseline".as_ref(), baseline.as_os_str()];
		let out = dir.join("added");
		exported(
			&mut exporter("lock", &out, targets, &args, &["--features", "added"]),
			&out,
			&[baseline],
		);
		// `Gauge::raise` borrows a gauge exclusively, which gives no other call taking one a
		// status it lacked, in C or Swift: each took one already.
		let base = baseline.parent().unwrap();
		for (file, level, gauge_level) in [
			("include/lock.h", "lock_Gauge_level(", "lock_gauge_level("),
			("swift/lock.swift", "lock_Gauge_level_ref(", "lock_gauge_level_ref("),
		] {
			let [then, now] = [base, &out].map(|dir| std::fs::read_to_string(dir.join(file)).unwrap());
			for mark in [level, gauge_level, "lock_Gauge_eq(", "lock_Gauge_debug("] {
				let line = then
					.lines()
					.find(|line| line.contains(mark))
					.unwrap_or_else(|| panic!("{file} lacks {mark}"));
				assert!(
					line.contains("status") || line.contains("s_"),
					"{file}'s call takes no status: {line}"
				);
				assert!(now.lines().any(|l| l == line), "{file} changed `{line}`");
			}
			let swift = (file.ends_with(".swift")).then(|| then.lines().filter(|l| l.contains("public func level()")));
			for line in swift.into_iter().flatten() {
				assert!(line.contains("throws"), "{line}");
				assert!(now.lines().any(|l| l == line), "{file} changed `{line}`");
			}
		}
		// Kotlin throws `samples` and `samples_set` apart under one error key, which the
		// transcript, knowing no Kotlin type, refuses to resolve rather than name either class.
		let source = dir.join("added-transcript.rs");
		std::fs::write(&source, "fn main() {}").unwrap();
		let t = transcript::Transcript::load(&dir.join("added").join("api.json"), &source);
		for name in ["samples", "samples_set"] {
			let f = t.api.functions.iter().find(|f| f.path == ["lock", name]).unwrap();
			let err = f.err.as_ref().unwrap();
			let panic = step::caught(|| t.error("Kotlin", err))
				.err()
				.unwrap_or_else(|| panic!("Kotlin's exception of {name} resolved"));
			let message = panic.downcast_ref::<String>().unwrap();
			assert!(message.contains("cannot tell apart"), "{message}");
		}
	}

	/// A baseline from before an exception was known by its native type too, whose key alone
	/// names one class of those an addition gives it, passes an addition.
	fn legacy(&self) {
		let LockBase {
			dir, targets, before, ..
		} = self;
		let targets: &[&str] = targets;
		let original: serde_json::Value = serde_json::from_slice(before).unwrap();
		let mut legacy = original.clone();
		for names in legacy["names"].as_object_mut().unwrap().values_mut() {
			names.as_object_mut().unwrap().retain(|key, _| !key.contains(" / as "));
		}
		assert_ne!(legacy, original, "the baseline holds no native exception key to drop");
		let path = dir.join("legacy.json");
		std::fs::write(&path, serde_json::to_vec(&legacy).unwrap()).unwrap();
		let args = ["--baseline".as_ref(), path.as_os_str()];
		// An addition passes it too.
		let out = dir.join("legacy");
		exported(
			&mut exporter("lock", &out, targets, &args, &["--features", "added"]),
			&out,
			&[&path],
		);
	}

	/// A checked-only baseline loses the old argument shape. An unstamped
	/// baseline also predates a status on every call taking a handle.
	fn rule_changes(&self) {
		let LockBase {
			dir, targets, before, ..
		} = self;
		let targets: &[&str] = targets;
		let mut json: serde_json::Value = serde_json::from_slice(before).unwrap();
		assert_eq!(json["rules"], 7, "the baseline is stamped");
		// Rules 6 predates the types C++ and Go check once, which every name of text takes.
		json["rules"] = 6.into();
		let path = dir.join("unchecked.json");
		std::fs::write(&path, serde_json::to_vec(&json).unwrap()).unwrap();
		let args = ["--baseline".as_ref(), path.as_os_str()];
		let out = dir.join("unchecked");
		let output = refused(&mut exporter("lock", &out, targets, &args, &[]), &out, &[&path]);
		let stderr = String::from_utf8_lossy(&output.stderr);
		assert!(
			stderr.contains("lock::intern") && stderr.contains("predates C++'s checked"),
			"{stderr}"
		);

		json["rules"] = 5.into();
		let path = dir.join("pre-static.json");
		std::fs::write(&path, serde_json::to_vec(&json).unwrap()).unwrap();
		let args = ["--baseline".as_ref(), path.as_os_str()];
		let out = dir.join("pre-static");
		let output = refused(&mut exporter("lock", &out, targets, &args, &[]), &out, &[&path]);
		let stderr = String::from_utf8_lossy(&output.stderr);
		assert!(
			stderr.contains("lock::intern") && stderr.contains("predates StaticStr"),
			"{stderr}"
		);

		json["rules"] = 3.into();
		let path = dir.join("checked.json");
		std::fs::write(&path, serde_json::to_vec(&json).unwrap()).unwrap();
		let args = ["--baseline".as_ref(), path.as_os_str()];
		let out = dir.join("checked");
		let output = refused(&mut exporter("lock", &out, targets, &args, &[]), &out, &[&path]);
		let stderr = String::from_utf8_lossy(&output.stderr);
		assert!(
			stderr.contains("text, key, what it returns, and now text, key (view or loan), what it returns"),
			"{stderr}"
		);

		json.as_object_mut().unwrap().remove("rules");
		let path = dir.join("unstamped.json");
		std::fs::write(&path, serde_json::to_vec(&json).unwrap()).unwrap();
		let args = ["--baseline".as_ref(), path.as_os_str()];
		let out = dir.join("unstamped");
		let output = refused(&mut exporter("lock", &out, targets, &args, &[]), &out, &[&path]);
		assert!(!output.status.success(), "an unstamped baseline passed");
		let stderr = String::from_utf8_lossy(&output.stderr);
		let predates = |ty: &str| {
			stderr.contains(&format!(
				"type `{ty}`: the baseline predates a status on every call taking a handle"
			))
		};
		assert!(predates("lock::Gauge") && predates("lock::Token"), "{stderr}");
		// `Meter::add` borrows a meter exclusively, so each call took a status already.
		assert!(!predates("lock::Meter"), "{stderr}");
		// A later rust2-ffi's rules, which this one cannot read, refuse the baseline.
		json["rules"] = 8.into();
		let path = dir.join("later.json");
		std::fs::write(&path, serde_json::to_vec(&json).unwrap()).unwrap();
		let args = ["--baseline".as_ref(), path.as_os_str()];
		let out = dir.join("later");
		let output = refused(&mut exporter("lock", &out, targets, &args, &[]), &out, &[&path]);
		assert!(!output.status.success(), "a later baseline passed");
		let stderr = String::from_utf8_lossy(&output.stderr);
		assert!(
			stderr.contains("follows the C ABI's rules 8, which a later rust2-ffi wrote"),
			"{stderr}"
		);
	}

	/// A generator that respells a native type, such as an alias it renames, renames no class.
	fn respelled(&self) {
		let LockBase {
			dir, targets, before, ..
		} = self;
		let targets: &[&str] = targets;
		let original: serde_json::Value = serde_json::from_slice(before).unwrap();
		let mut respelled = original.clone();
		for names in respelled["names"].as_object_mut().unwrap().values_mut() {
			let names = names.as_object_mut().unwrap();
			*names = std::mem::take(names)
				.into_iter()
				.map(|(key, name)| match key.contains(" / as ") {
					true => (format!("{key}_respelled"), name),
					false => (key, name),
				})
				.collect();
		}
		assert_ne!(
			respelled, original,
			"the baseline holds no native exception key to respell"
		);
		let path = dir.join("respelled.json");
		std::fs::write(&path, serde_json::to_vec(&respelled).unwrap()).unwrap();
		let args = ["--baseline".as_ref(), path.as_os_str()];
		let out = dir.join("respelled");
		exported(
			&mut exporter("lock", &out, targets, &args, &["--features", "added"]),
			&out,
			&[&path],
		);
	}

	/// Binding renames that keep every C name break the lock: classes and members, a C++
	/// member, wrappers and exception classes, and a Go `Default`.
	fn renames(&self) {
		let LockBase { dir, .. } = self;
		let renames = self.locked("names,members,wrappers,defaults");
		assert!(!renames.status.success(), "binding renames passed the lock");
		let stderr = String::from_utf8_lossy(&renames.stderr);
		for (language, new) in [
			("Kotlin", "GraphicsEncoder_Finish"),
			("Swift", "GraphicsEncoder_Finish"),
			("Go", "GraphicsEncoder_Finish"),
			("Python", "GraphicsEncoder_Finish"),
		] {
			assert!(
				stderr.contains(&format!("its {language} name `GraphicsEncoderFinish` is now `{new}`")),
				"missing class rename for {language}:\n{stderr}"
			);
		}
		for (language, old, new) in [
			("Kotlin", "smoothStep", "smoothStep_"),
			("Swift", "smoothStep", "smoothStep_"),
		] {
			assert!(
				stderr.contains(&format!("its {language} name `{old}` is now `{new}`")),
				"missing member rename for {language}:\n{stderr}"
			);
		}
		// Python's and Go's cases spell `smooth_step` alone as its Rust, so it keeps its name.
		for (language, old) in [("Python", "smooth_step"), ("Go", "SmoothStep")] {
			assert!(
				!stderr.contains(&format!("its {language} name `{old}` is now")),
				"a {language} name spelled as its Rust moved:\n{stderr}"
			);
		}
		assert!(!stderr.contains("its C name"), "a C name changed:\n{stderr}");
		assert!(!dir.join("names,members,wrappers,defaults/api.json").exists());
		for text in [
			"its C++ name `value` is now `value_`",
			"type `lock::Meter` / Default: its Go name `MeterDefault` is now `MeterDefault_`",
			"its Kotlin name `StringException` is now `StringException_`",
			"its Python name `StringException` is now `StringException_`",
			"its Swift name `StringError` is now `StringError_`",
			"its Go name `ModeFast` is now `ModeFast_`",
			"its Go name `GoString` is now `GoString_`",
			"/ overload omitting Rust parameter indices 0 (zero-based): its Swift name `debugDescription` is now `debugDescription_`",
		] {
			assert!(stderr.contains(text), "missing {text}:\n{stderr}");
		}
	}

	/// An exception class a closure's error names is locked too.
	fn closures(&self) {
		let LockBase { dir, targets, .. } = self;
		let targets: &[&str] = targets;
		let closure_base = dir.join("closure-base");
		export("lock", &closure_base, targets, &["--features", "closures"]);
		let closure_baseline = closure_base.join("api.json");
		let args = ["--baseline".as_ref(), closure_baseline.as_os_str()];
		let out = dir.join("closure-break");
		let output = refused(
			&mut exporter("lock", &out, targets, &args, &["--features", "closures,wrappers"]),
			&out,
			&[&closure_baseline],
		);
		assert!(!output.status.success());
		let stderr = String::from_utf8_lossy(&output.stderr);
		for (language, new) in [("Kotlin", "StringException_"), ("Python", "StringException_")] {
			assert!(
				stderr.contains(&format!(
					"exception class for `string`: its {language} name `StringException` is now `{new}`"
				)),
				"{stderr}"
			);
		}
	}

	/// Breaking the baseline fails at each break, as `expected.txt` lists them.
	fn next(&self) {
		let LockBase { dir, .. } = self;
		let next = self.locked("next");
		assert!(!next.status.success(), "breaking the baseline passed");
		assert!(
			!dir.join("next").join("api.json").exists(),
			"a broken export wrote its API"
		);
		let errors = errors(&next).join("\n") + "\n";
		assert!(
			errors.contains("text, key (view or loan), what it returns, and now text, key, what it returns"),
			"{errors}"
		);
		let expected = manifest_dir().join("fixtures/lock/expected.txt");
		let source = "lock/src/lib.rs";
		if std::env::var_os("UPDATE_EXPECT").is_some() {
			std::fs::write(&expected, portable_path(&errors, source)).unwrap();
			return;
		}
		assert_eq!(errors, host_path(&std::fs::read_to_string(expected).unwrap(), source));
	}
}

/// The lock fixture exported for wasm32, staged, and the host, then again against that
/// export's API as the baseline: with `next`, which must fail at each break, and with
/// `added`, which must pass.
#[test]
fn lock() {
	let dir = scratch().join("lock");
	let targets = [WASM, host()];
	export("lock", &dir.join("base"), &targets, &[]);
	let baseline = dir.join("base").join("api.json");
	let before = std::fs::read(&baseline).unwrap();
	let json: serde_json::Value = serde_json::from_slice(&before).unwrap();
	for language in ["C++", "Kotlin", "Swift", "Python", "Go"] {
		assert!(
			json["names"][language]["const lock::DEPTH"].is_string(),
			"{language} constant name missing"
		);
	}
	let base = LockBase {
		dir,
		targets,
		baseline,
		before,
	};
	// Every check at once, as each export checks in a target directory of its own.
	let base = &base;
	step::parallel(vec![
		Box::new(lock_host),
		Box::new(|| base.missing_names()),
		Box::new(|| base.own_baseline()),
		Box::new(|| base.other_library()),
		Box::new(|| base.older()),
		Box::new(|| base.added()),
		Box::new(|| base.legacy()),
		Box::new(|| base.rule_changes()),
		Box::new(|| base.respelled()),
		Box::new(|| base.renames()),
		Box::new(|| base.closures()),
		Box::new(|| base.next()),
	]);
}

/// The C library builds the facade's dependencies with what the facade enables in them,
/// so a feature enabled directly in one fails loud.
#[test]
fn feature_of_dependency() {
	let out = scratch().join("feature").join("out");
	let output = refuse("api", &out, &[], &["--features", "bytes/std"]);
	assert!(!output.status.success(), "exporting with bytes/std succeeded");
	let stderr = String::from_utf8_lossy(&output.stderr);
	assert!(
		stderr.contains(
			"--features bytes/std: the export builds api-fixture's dependencies with only the features it enables in them"
		),
		"{stderr}"
	);
}

/// A one-function package named `name` in its own workspace, written into scratch, with
/// `files` in place of its own or besides: each written once, so a second run moves no
/// mtime and cargo finds the package fresh.
fn package(name: &str, files: &[(&str, &str)]) -> PathBuf {
	let package = scratch().join(name);
	let manifest = format!("[package]\nname = \"{name}\"\nversion = \"0.0.0\"\nedition = \"2024\"\n\n[workspace]\n");
	let defaults = [
		("Cargo.toml", manifest.as_str()),
		("src/lib.rs", "pub fn one() -> u32 {\n\t1\n}\n"),
	];
	let defaults = defaults
		.into_iter()
		.filter(|(path, _)| files.iter().all(|(file, _)| file != path));
	write_all(&package, &defaults.collect::<Vec<_>>());
	write_all(&package, files);
	package
}

/// The system libraries rustc prints that a static library cargo built with
/// `--print=native-static-libs` links beside it.
fn native_libs(built: &Output) -> Vec<String> {
	String::from_utf8_lossy(&built.stderr)
		.lines()
		.find_map(|line| line.strip_prefix("note: native-static-libs: "))
		.expect("rustc prints the static library's native libraries")
		.split_whitespace()
		.map(str::to_string)
		.collect()
}

/// A `no_std` facade's API still names the system libraries std links, as the glue's
/// static library links std whatever the facade does: those rustc prints for its glue.
#[test]
fn no_std_links() {
	let package = package(
		"no_std_links",
		&[(
			"src/lib.rs",
			"#![cfg_attr(not(test), no_std)]\n\npub fn one() -> u32 {\n\t1\n}\n",
		)],
	);
	let out = package.join("out");
	let output = rust2_ffi()
		.arg("--manifest-path")
		.arg(package.join("Cargo.toml"))
		.arg("--out")
		.arg(&out)
		.env("CARGO_TARGET_DIR", package.join("build"))
		.output()
		.unwrap();
	assert!(
		output.status.success(),
		"exporting failed:\n{}",
		String::from_utf8_lossy(&output.stderr)
	);
	let exported: serde_json::Value =
		serde_json::from_str(&std::fs::read_to_string(out.join("api.json")).unwrap()).unwrap();
	let links: Vec<String> = serde_json::from_value(exported["api"]["links"][host()].clone()).unwrap();
	let built = run(cargo()
		.args(["build", "--quiet", "--locked", "--lib", "--manifest-path"])
		.arg(out.join("Cargo.toml"))
		.arg("--target-dir")
		.arg(package.join("glue"))
		.env("RUSTFLAGS", "--print=native-static-libs"));
	assert_eq!(links, native_libs(&built));
}

/// rustc's arguments in an argfile, as a consumer's rustflags name one: inside it, an
/// argument starting with `@` is itself, not another file. Rustflags too long for the
/// environment the check passes them on in, which cargo passes rustc in an argfile of its
/// own, fail the export.
#[test]
fn argfile() {
	let package = package("argfile", &[]);
	let argfile = package.join("flags");
	std::fs::write(&argfile, "--remap-path-prefix\n@a=/\n").unwrap();
	let config = |flags: &str| [(".cargo/config.toml", format!("build.rustflags = [{flags:?}]\n"))];
	let [(path, text)] = config(&format!("@{}", argfile.display()));
	write_all(&package, &[(path, &text)]);
	let output = census(&package.join("Cargo.toml"), &[]).output().unwrap();
	assert!(
		output.status.success(),
		"the census failed:\n{}",
		String::from_utf8_lossy(&output.stderr)
	);
	// Past what one environment variable holds on Windows, and past what cargo passes rustc
	// without an argfile on any platform. Windows's command line holds no more than its
	// variable, so there cargo's argfile comes first.
	let too_long = "rustflags are too long to pass on";
	for (len, error) in [
		(1 << 16, if cfg!(windows) { too_long } else { "rustflags take" }),
		(1 << 21, too_long),
	] {
		let [(path, text)] = config(&format!("--cfg=a{}", "a".repeat(len)));
		write_all(&package, &[(path, &text)]);
		let output = census(&package.join("Cargo.toml"), &[]).output().unwrap();
		let stderr = String::from_utf8_lossy(&output.stderr);
		assert!(!output.status.success() && stderr.contains(error), "{stderr}");
	}
}

/// A compiler cache in cargo's `RUSTC_WRAPPER`, as mbx's Cargo shim sets one, wraps every
/// crate: the workspace's own through the exporter's wrapper, and every other crate with
/// the exporter as rustc, the consumer's rustflags and then the export's on its command
/// line, which the cache keys it by. A crate of the workspace's own that the export only
/// compiles the exporter hands back to the cache, as cargo runs a crate outside it.
/// A sibling crate compiled with its workspace's root remapped, as mbx's
/// `share_workspace_root` remaps its session's root and vango-shim remaps a member's working
/// directory to `.`, keeps the spans an export records for its items relative to the workspace. A refusal or baseline break still points at the
/// local file and shows the item's source, even when the remapped name has no local path.
#[cfg(unix)]
#[test]
fn remapped_spans() {
	// With no symlink in it, so each spelling of the root is the one given here.
	let scratch = std::fs::canonicalize(scratch()).unwrap();
	let physical = scratch.join("span-build");
	let root = physical.join("remapped_spans");
	let session = |name: &str, target: &Path| {
		let dir = scratch.join(format!("span-session-{name}"));
		std::fs::create_dir_all(&dir).unwrap();
		let link = dir.join("target");
		if link.symlink_metadata().is_err() {
			std::os::unix::fs::symlink(target, &link).unwrap();
		}
		dir
	};
	let mbx = session("linked", &physical);
	write_all(
		&root,
		&[
			(
				"Cargo.toml",
				"[package]\nname = \"remapped\"\nversion = \"0.0.0\"\nedition = \"2024\"\n\n\
				[dependencies]\nsibling = { package = \"remapped-sibling\", path = \"sibling\" }\n\n\
				[features]\nrefuse = [\"sibling/refuse\"]\nwide = [\"sibling/wide\"]\n\n\
				[workspace]\nmembers = [\"sibling\"]\n",
			),
			("src/lib.rs", "pub use sibling::*;\n\npub fn one() -> u32 {\n\t1\n}\n"),
			(
				"sibling/Cargo.toml",
				"[package]\nname = \"remapped-sibling\"\nversion = \"0.0.0\"\nedition = \"2024\"\n\n[lib]\nname = \"sibling\"\n\n[features]\nrefuse = []\nwide = []\n",
			),
			// rustc remaps the diagnostic name when it starts with the remapped root.
			(
				"sibling/src/lib.rs",
				&format!(
					"#[path = {:?}]\nmod items;\npub use items::*;\n\npub fn two() -> u32 {{\n\t2\n}}\n",
					root.join("sibling/src/items.rs")
				),
			),
			(
				"sibling/src/items.rs",
				"#[cfg(not(feature = \"wide\"))]\npub fn three() -> u32 {\n\t3\n}\n\n\
				#[cfg(feature = \"wide\")]\npub fn three() -> u64 {\n\t3\n}\n\n\
				#[cfg(feature = \"refuse\")]\npub fn unsupported(value: (&str, u8)) -> u8 {\n\tvalue.1\n}\n\n\
				#[cfg(feature = \"refuse\")]\nmacro_rules! generate {\n\
				\t() => { pub fn generated(value: (&str, u8)) -> u8 { value.1 } }\n}\n\
				#[cfg(feature = \"refuse\")]\ngenerate!();\n",
			),
			// mbx compiles each crate but the facade, which the exporter compiles itself.
			(
				"remap.sh",
				"#!/bin/sh\ncase \" $* \" in\n*' --crate-name remapped '*) exec \"$@\" ;;\nesac\n\
				exec \"$@\" \"--remap-path-prefix=$REMAP_FROM=$REMAP_TO\"\n",
			),
			// vango-shim compiles each crate but the facade too, from the workspace's root.
			(
				"shim.sh",
				"#!/bin/sh\ncase \" $* \" in\n*' --crate-name remapped '*) exec \"$@\" ;;\nesac\n\
				exec \"$@\" \"--remap-path-prefix=$PWD=.\"\n",
			),
		],
	);
	for wrapper in ["remap.sh", "shim.sh"] {
		std::fs::set_permissions(root.join(wrapper), std::os::unix::fs::PermissionsExt::from_mode(0o755)).unwrap();
	}
	/// The compiler cache an export runs under.
	#[derive(Clone, Copy)]
	enum Cache<'a> {
		Plain,
		/// mbx, with its session's root.
		Mbx(&'a Path),
		Target(&'a Path),
		Shim,
	}
	let linked = scratch.join("span-build-link");
	if std::fs::symlink_metadata(&linked).is_err() {
		std::os::unix::fs::symlink(&root, &linked).unwrap();
	}
	let exporter = |name: &str, workspace: &Path, cache: Cache| {
		let out = root.join(name);
		// Cargo's fingerprint lacks the flag a wrapper adds, so a sibling built without it stays.
		let build = root.join(format!("build-{name}"));
		let _ = std::fs::remove_dir_all(&build);
		let mut export = rust2_ffi();
		export
			.arg("--manifest-path")
			.arg(workspace.join("Cargo.toml"))
			.arg("--out")
			.arg(&out)
			.env("CARGO_TARGET_DIR", &build)
			.env_remove("RUSTC_WRAPPER")
			.env_remove("MBX_WORKSPACE_ROOT");
		match cache {
			Cache::Plain => {}
			Cache::Mbx(session) | Cache::Target(session) => {
				let (from, to) = match cache {
					Cache::Target(_) => (physical.as_path(), "${workspace}/target"),
					_ => (session, "${workspace}"),
				};
				export
					.env("RUSTC_WRAPPER", root.join("remap.sh"))
					.env("REMAP_FROM", from)
					.env("REMAP_TO", to)
					.env("MBX_WORKSPACE_ROOT", session);
			}
			Cache::Shim => {
				export.env("RUSTC_WRAPPER", root.join("shim.sh"));
			}
		}
		export
	};
	let spans = |name: &str, workspace: &Path, cache: Cache| {
		let mut export = exporter(name, workspace, cache);
		run(export.args(["--", "--no-default-features"]));
		let api: serde_json::Value =
			serde_json::from_slice(&std::fs::read(root.join(name).join("api.json")).unwrap()).unwrap();
		let mut spans = Vec::new();
		let mut values = vec![&api];
		while let Some(value) = values.pop() {
			match value {
				serde_json::Value::Object(map) => {
					spans.extend(map.get("span").cloned());
					values.extend(map.values());
				}
				serde_json::Value::Array(items) => values.extend(items),
				_ => {}
			}
		}
		spans
	};
	let plain = spans("plain", &root, Cache::Plain);
	for file in ["src/lib.rs", "sibling/src/lib.rs", "sibling/src/items.rs"] {
		assert!(
			plain.iter().any(|span| span["root"] == 0 && span["file"] == file),
			"no span in {file}: {plain:?}"
		);
	}
	assert_eq!(spans("remapped", &root, Cache::Mbx(&root)), plain);
	// A session outside the workspace, as the tests' own holds each export under it.
	assert_eq!(spans("session", &root, Cache::Mbx(&scratch)), plain);
	assert_eq!(spans("target-link", &root, Cache::Target(&mbx)), plain);
	assert!(export_files(&root.join("plain")) == export_files(&root.join("target-link")));
	assert_eq!(spans("shim", &root, Cache::Shim), plain);
	assert_eq!(spans("linked", &linked, Cache::Plain), plain);

	let diagnostics = |name: &str, cache: Cache, args: &[&str], expected: &[(&str, &str)]| {
		let output = output(exporter(name, &root, cache).args(args));
		let stderr = String::from_utf8_lossy(&output.stderr);
		assert!(!output.status.success(), "{stderr}");
		let path = root.join("sibling/src/items.rs");
		for &(message, source) in expected {
			let block = stderr
				.split("\n\n")
				.find(|block| block.contains(message))
				.unwrap_or_else(|| panic!("{stderr}"));
			assert!(block.contains(&format!("--> {}:", path.display())), "{block}");
			assert!(block.contains(source), "{block}");
		}
	};
	for (name, cache) in [
		("plain", Cache::Plain),
		("remapped", Cache::Mbx(&root)),
		("session", Cache::Mbx(&scratch)),
		("target-link", Cache::Target(&mbx)),
		("shim", Cache::Shim),
	] {
		diagnostics(
			&format!("{name}-refusal"),
			cache,
			&["--", "--features", "refuse"],
			&[
				(
					"cannot export fn `unsupported`",
					"| pub fn unsupported(value: (&str, u8)) -> u8 {",
				),
				("cannot export fn `generated`", "| generate!();"),
			],
		);
		diagnostics(
			&format!("{name}-break"),
			cache,
			&[
				"--baseline",
				root.join("plain/api.json").to_str().unwrap(),
				"--",
				"--features",
				"wide",
			],
			&[(
				"the API breaks the baseline at fn `remapped::three`",
				"| pub fn three() -> u64 {",
			)],
		);
	}
	// Only the mapped copy changes. rustc still compiles the original dependency.
	let items = "sibling/src/items.rs";
	let source = std::fs::read_to_string(root.join(items)).unwrap();
	for (case, target, contents) in [
		("missing", scratch.join("absent"), None),
		("outside", scratch.join("unapproved"), Some(source.clone())),
		("stale", root.join("stale-copy"), Some(source.replace("three", "other"))),
	] {
		if let Some(contents) = contents {
			let copy = target.join("remapped_spans").join(items);
			std::fs::create_dir_all(copy.parent().unwrap()).unwrap();
			std::fs::write(copy, contents).unwrap();
		}
		let dir = session(case, &target);
		let cache = Cache::Target(&dir);
		let output = output(exporter(case, &root, cache).args(["--", "--features", "refuse"]));
		let stderr = String::from_utf8_lossy(&output.stderr);
		assert!(!output.status.success(), "{stderr}");
		assert!(stderr.contains("cannot export fn `unsupported`"), "{stderr}");
		assert!(
			stderr.contains("--> ${workspace}/target/remapped_spans/sibling/src/items.rs:"),
			"{stderr}"
		);
	}
}

#[cfg(unix)]
#[test]
fn cached() {
	let package = package(
		"cached",
		&[
			(
				"Cargo.toml",
				"[package]\nname = \"cached\"\nversion = \"0.0.0\"\nedition = \"2024\"\n\n\
				[dependencies]\ndep = { path = \"../cached_dep\" }\nsibling = { path = \"sibling\" }\n\n\
				[workspace]\nmembers = [\"sibling\"]\n",
			),
			("src/lib.rs", "pub use dep::one;\npub use sibling::two;\n"),
			(
				"sibling/Cargo.toml",
				"[package]\nname = \"sibling\"\nversion = \"0.0.0\"\nedition = \"2024\"\n",
			),
			("sibling/src/lib.rs", "pub fn two() -> u32 {\n\t2\n}\n"),
			// Cargo queries the target once without these, which it reads only from the
			// target's `cfg`s, and again with them.
			(
				".cargo/config.toml",
				"[target.'cfg(all())']\nrustflags = [\"--cfg\", \"consumer\"]\n",
			),
		],
	);
	write_all(
		&package.with_file_name("cached_dep"),
		&[
			(
				"Cargo.toml",
				"[package]\nname = \"dep\"\nversion = \"0.0.0\"\nedition = \"2024\"\n",
			),
			("src/lib.rs", "pub fn one() -> u32 {\n\t1\n}\n"),
		],
	);
	// Concurrent crates can interleave even one shell printf across multiple writes.
	// For a given crate the outer wrapper logs before launching the inner one.
	let build = package.join("build");
	let logs = build.join("wrapped");
	let wrapper = package.join("wrapper.sh");
	let cargo = package.join("cargo.sh");
	write_all(
		&package,
		&[
			(
				"wrapper.sh",
				&format!(
					"#!/bin/sh -e\nif [ -n \"$CARGO_CRATE_NAME\" ]; then\n  printf '%s\\n' \"$*\" >> '{}/'\"$CARGO_CRATE_NAME\"\nfi\nexec \"$@\"\n",
					logs.display()
				),
			),
			(
				"cargo.sh",
				&format!(
					"#!/bin/sh\nRUSTC_WRAPPER='{}' exec '{}' \"$@\"\n",
					wrapper.display(),
					env!("CARGO")
				),
			),
		],
	);
	for script in [&wrapper, &cargo] {
		std::fs::set_permissions(script, std::os::unix::fs::PermissionsExt::from_mode(0o755)).unwrap();
	}
	// A cache wraps rustc from its Cargo shim, or, inside its session, as the tests run
	// under mbx, from the environment the exporter inherits.
	for inherited in [false, true] {
		if build.try_exists().unwrap() {
			std::fs::remove_dir_all(&build).unwrap();
		}
		std::fs::create_dir_all(&logs).unwrap();
		let mut census = census(&package.join("Cargo.toml"), &[]);
		match inherited {
			false => census.env("CARGO", &cargo),
			true => census.env("CARGO", env!("CARGO")).env("RUSTC_WRAPPER", &wrapper),
		};
		run(&mut census);
		let log = ["dep", "sibling", "cached"]
			.map(|name| std::fs::read_to_string(logs.join(name)).unwrap())
			.concat();
		let compiled = |krate: &str| {
			let line = log
				.lines()
				.find(|line| line.contains(&format!("--crate-name {krate} ")));
			let line = line.unwrap_or_else(|| panic!("{krate} was not compiled through the cache:\n{log}"));
			line.split(' ').map(str::to_string).collect::<Vec<_>>()
		};
		let (dep, facade) = (compiled("dep"), compiled("cached"));
		// Cargo passes its rustc to the workspace's wrapper alone.
		assert_ne!(dep[0], facade[0], "{log}");
		assert_eq!(dep[0], facade[1], "{log}");
		// The sibling reaches the cache twice: from cargo, as the facade does, then handed back
		// with the exporter as rustc, as the dep does.
		let sibling = log.lines().filter(|line| line.contains("--crate-name sibling "));
		let sibling = sibling.map(|line| line.split(' ').next().unwrap()).collect::<Vec<_>>();
		assert_eq!(sibling, [&facade[0], &dep[0]], "{log}");
		// The facade, whose compilation writes the export, is not handed back.
		assert_eq!(log.matches("--crate-name cached ").count(), 1, "{log}");
		let flags = [
			"--cfg",
			"consumer",
			"-Zalways-encode-mir",
			"-Coverflow-checks=on",
			"-Zmir-opt-level=1",
		];
		for krate in [&dep, &facade] {
			assert!(krate.windows(flags.len()).any(|run| run == flags), "{log}");
		}
	}
}

/// A census of the package whose manifest is `manifest` with these cargo args, to run.
fn census(manifest: &Path, cargo: &[&str]) -> Command {
	let dir = manifest.parent().unwrap();
	let mut cmd = rust2_ffi();
	cmd.arg("--manifest-path")
		.arg(manifest)
		.arg("--census")
		.arg(dir.join("census"))
		.arg("--")
		.args(cargo)
		.env("CARGO_TARGET_DIR", dir.join("build"));
	cmd
}

/// A flag given twice is an error, not the last one silently winning.
#[test]
fn flag_twice() {
	let output = rust2_ffi()
		.args(["--census", "census", "--manifest-path", "a/Cargo.toml"])
		.args(["--manifest-path", "b/Cargo.toml"])
		.output()
		.unwrap();
	assert!(!output.status.success());
	let stderr = String::from_utf8_lossy(&output.stderr);
	assert!(stderr.contains("--manifest-path is given twice"), "{stderr}");
}

/// A refused trait counts in the census's table, so a census whose rows sum to no refusal
/// refuses nothing.
#[test]
fn census_counts_traits() {
	let package = package(
		"census_counts_traits",
		&[("src/lib.rs", "pub unsafe trait Trusted {\n\tfn id(&self) -> u32;\n}\n")],
	);
	let output = census(&package.join("Cargo.toml"), &[]).output().unwrap();
	assert!(
		output.status.success(),
		"the census failed:\n{}",
		String::from_utf8_lossy(&output.stderr)
	);
	let report = std::fs::read_to_string(package.join("census/census_counts_traits.md")).unwrap();
	assert!(report.contains("| Traits | 0 | 1 | 0% |"), "{report}");
}

/// The depth an instance may nest to counts what inference names, not only what the
/// signatures spell: an async function's output, and a parameter's implementor, a
/// method's too, which only an instance of its type names.
#[test]
fn census_depth() {
	let lib = "pub struct Wrap<T>(pub T);\n\n\
		pub async fn make() -> Wrap<u8> {\n\tWrap(0)\n}\n\n\
		pub trait Seed: Copy {\n\tfn seed(&self) -> u8;\n}\n\n\
		#[derive(Clone, Copy)]\npub struct Held<T>(pub T);\n\n\
		impl Seed for Held<u16> {\n\tfn seed(&self) -> u8 {\n\t\t1\n\t}\n}\n\n\
		pub fn plant(seed: impl Seed) -> u8 {\n\tseed.seed()\n}\n\n\
		#[derive(Clone, Copy)]\npub struct Host<T = u8>(pub T);\n\n\
		pub trait Grow: Copy {\n\tfn grow(&self) -> u8;\n}\n\n\
		impl Grow for Held<Host<u16>> {\n\tfn grow(&self) -> u8 {\n\t\t2\n\t}\n}\n\n\
		impl<T> Host<T> {\n\tpub fn plant(&self, seed: impl Grow) -> u8 {\n\t\tseed.grow()\n\t}\n}\n";
	let package = package("census_depth", &[("src/lib.rs", lib)]);
	let output = census(&package.join("Cargo.toml"), &[]).output().unwrap();
	assert!(
		output.status.success(),
		"the census failed:\n{}",
		String::from_utf8_lossy(&output.stderr)
	);
	let report = std::fs::read_to_string(package.join("census/census_depth.md")).unwrap();
	assert!(!report.contains("instance deeper"), "{report}");
	assert!(report.contains("| Functions | 2 | 0 |"), "{report}");
	assert!(
		report.contains("| Methods and fields of exported types | 2 | 0 |"),
		"{report}"
	);
}

/// A method Swift refuses leaves out only itself, not the accessors of a field of its name.
#[test]
fn census_swift_field() {
	let lib = "pub struct Token(u8);\n\n\
		pub struct Gate {\n\tpub open: u8,\n\tshut: u8,\n}\n\n\
		pub fn gate() -> Gate {\n\tGate { open: 0, shut: 0 }\n}\n\n\
		impl Gate {\n\tpub fn open(&self, among: Option<&Token>, and: Option<&Token>, also: Option<&Token>) -> u8 {\n\t\t\
		[among, and, also].into_iter().flatten().map(|t| t.0).sum::<u8>() + self.shut\n\t}\n}\n\n\
		pub fn token() -> Token {\n\tToken(1)\n}\n";
	let package = package("census_swift_field", &[("src/lib.rs", lib)]);
	let output = census(&package.join("Cargo.toml"), &[]).output().unwrap();
	assert!(
		output.status.success(),
		"the census failed:\n{}",
		String::from_utf8_lossy(&output.stderr)
	);
	let report = std::fs::read_to_string(package.join("census/census_swift_field.md")).unwrap();
	// The field, by its getter, exports; the method alone is refused.
	assert!(
		report.contains("| Methods and fields of exported types | 1 | 1 |"),
		"{report}"
	);
	assert!(report.contains("- method `Gate::open`"), "{report}");
}

/// A function only C's `std_ref` carries fails the export, so the census counts it refused
/// alone, not exported too.
#[test]
fn census_std_ref_only() {
	let lib = "pub struct Lone(u32);\n\n\
		pub fn lone() -> Lone {\n\tLone(1)\n}\n\n\
		pub fn first<'a>(a: &'a Lone, _b: &Lone) -> &'a Lone {\n\ta\n}\n\n\
		pub fn split(a: &Lone) -> (Option<&Lone>, u32) { (Some(a), 1) }\n\n\
		pub fn problem(a: &Lone) -> Result<u32, &Lone> { Err(a) }\n\n\
		impl Lone {\n\tpub fn id(&self) -> u32 {\n\t\tself.0\n\t}\n\n\t\
		pub fn either<'a>(&'a self, other: &'a Lone) -> &'a Lone {\n\t\tif other.0 > self.0 { other } else { self }\n\t}\n}\n";
	let package = package("census_std_ref_only", &[("src/lib.rs", lib)]);
	let output = census(&package.join("Cargo.toml"), &[]).output().unwrap();
	assert!(
		output.status.success(),
		"the census failed:\n{}",
		String::from_utf8_lossy(&output.stderr)
	);
	let report = std::fs::read_to_string(package.join("census/census_std_ref_only.md")).unwrap();
	assert!(report.contains("| Functions | 1 | 3 |"), "{report}");
	assert!(
		report.contains("| Methods and fields of exported types | 1 | 1 |"),
		"{report}"
	);
}

/// Finding the exports keeps to the check's `--locked`: it neither writes a lockfile the
/// check then accepts, nor passes.
#[test]
fn locked() {
	let package = package("locked", &[]);
	let _ = std::fs::remove_file(package.join("Cargo.lock"));
	let output = census(&package.join("Cargo.toml"), &["--locked"]).output().unwrap();
	assert!(!output.status.success(), "a census without a lockfile passed --locked");
	assert!(!package.join("Cargo.lock").exists(), "the lockfile was written");
}

/// Two crates of one crate name export through the facade, which shares their name too,
/// by names it calls them that the glue names too, `bytes` and its own crate name, with
/// their sources remapped.
#[test]
fn lookalike() {
	let package = package(
		"lookalike",
		&[
			(
				"Cargo.toml",
				"[package]\nname = \"lookalike\"\nversion = \"0.0.0\"\nedition = \"2024\"\n\n[lib]\nname = \"shared\"\n\n\
				[dependencies]\nshared = { package = \"lookalike-exp\", path = \"exp\" }\n\
				bytes = { package = \"lookalike-other\", path = \"other\" }\n\n\
				[workspace]\nexclude = [\"exp\", \"other\"]\n",
			),
			(
				"src/lib.rs",
				"pub mod exp {\n\tpub use shared::Size;\n}\n\npub mod other {\n\tpub use bytes::Size;\n}\n\n\
				pub fn total(a: shared::Size, b: bytes::Size) -> u32 {\n\ta.width + b.width\n}\n",
			),
		],
	);
	let write = |path: &str, text: &str| {
		step::write(&package.join(path), text);
	};
	// Both libraries are crate `shared`.
	for name in ["exp", "other"] {
		write(
			&format!("{name}/Cargo.toml"),
			&format!(
				"[package]\nname = \"lookalike-{name}\"\nversion = \"0.0.0\"\nedition = \"2024\"\n\n[lib]\nname = \"shared\"\n"
			),
		);
		write(
			&format!("{name}/src/lib.rs"),
			"pub struct Size {\n\tpub width: u32,\n}\n\nimpl Size {\n\tpub fn new(width: u32) -> Self {\n\t\tSelf { width }\n\t}\n}\n",
		);
	}
	let out = package.join("out");
	let remap = format!("--remap-path-prefix={}=/src", package.display());
	let output = rust2_ffi()
		.arg("--manifest-path")
		.arg(package.join("Cargo.toml"))
		.arg("--out")
		.arg(&out)
		.env("CARGO_TARGET_DIR", package.join("build"))
		.env("RUSTFLAGS", remap)
		.output()
		.unwrap();
	assert!(
		output.status.success(),
		"the export failed:\n{}",
		String::from_utf8_lossy(&output.stderr)
	);
	run(cargo()
		.args(["build", "--quiet", "--locked", "--manifest-path"])
		.arg(out.join("Cargo.toml"))
		.arg("--target-dir")
		.arg(package.join("glue"))
		.env("RUSTFLAGS", "-D warnings"));
}

/// A facade whose lib takes a standard library crate's name exports its own items, which
/// are not the standard library's, such as a `SocketAddrV4` record.
#[test]
fn standard_names() {
	let check = |name: &str| {
		let manifest = format!(
			"[package]\nname = \"standard_{name}\"\nversion = \"0.0.0\"\nedition = \"2024\"\n\n[lib]\nname = \"{name}\"\n\n[workspace]\n"
		);
		let lib = "pub struct SocketAddrV4 {\n\tpub port: u16,\n}\n\npub fn port(addr: SocketAddrV4) -> u16 {\n\taddr.port\n}\n";
		let package = package(
			&format!("standard_{name}"),
			&[("Cargo.toml", &manifest), ("src/lib.rs", lib)],
		);
		let out = scratch_export(&package, &[], &["--", "--offline"]);
		let header = std::fs::read_to_string(out.join("include").join(format!("{name}.h"))).unwrap();
		assert!(
			header.contains(&format!("{name}_SocketAddrV4 addr")),
			"lib `{name}`'s own SocketAddrV4 is no record:\n{header}"
		);
	};
	step::parallel(vec![
		Box::new(|| check("core")),
		Box::new(|| check("alloc")),
		Box::new(|| check("std")),
	]);
}

/// A `Copy` type crosses as its bytes only when its fields fill it under any field order
/// a `rustc` may pick, with a byte for an enum's tag where no field has a niche to hold
/// one, in a model no target varies, so the export's targets agree; any other is a handle.
/// A huge array is judged without walking its elements: a
/// zero-sized element repeated `usize::MAX` times, or a 1 TiB array of bytes, which no
/// export returns, so it is left out only after it is judged.
#[test]
fn opaque_values() {
	let lib = "#![allow(dead_code)]\n\n#[derive(Clone, Copy)]\npub struct Marker([(); usize::MAX]);\n\nimpl Marker {\n\tpub fn new() -> Self {\n\t\tSelf([(); usize::MAX])\n\t}\n}\n\npub fn take(marker: Marker) -> u32 {\n\tmarker.0.len().count_ones()\n}\n\n\
		#[cfg(target_pointer_width = \"64\")]\n#[derive(Clone, Copy)]\npub struct Huge([u8; 1 << 40]);\n\n#[cfg(target_pointer_width = \"64\")]\npub fn first(huge: &Huge) -> u8 {\n\thuge.0[0]\n}\n\n\
		#[derive(Clone, Copy)]\n#[repr(C)]\nstruct Pair {\n\ta: u8,\n\tb: u16,\n}\n\n\
		#[derive(Clone, Copy)]\npub struct Pairs([Pair; 3]);\n\npub fn pairs() -> Pairs {\n\tPairs([Pair { a: 1, b: 2 }; 3])\n}\n\n\
		#[derive(Clone, Copy)]\npub struct Flag(bool, u8, [u16; 3]);\n\npub fn flag() -> Flag {\n\tFlag(true, 1, [2; 3])\n}\n\n\
		#[derive(Clone, Copy)]\nenum Two {\n\tA(u8),\n\tB(i8),\n}\n\n#[derive(Clone, Copy)]\npub struct Tagged(Two);\n\npub fn tagged() -> Tagged {\n\tTagged(Two::B(-1))\n}\n\n\
		#[derive(Clone, Copy)]\nenum Uneven {\n\tA(u32),\n\tB(u16),\n}\n\n#[derive(Clone, Copy)]\npub struct Wide(Uneven);\n\npub fn wide() -> Wide {\n\tWide(Uneven::B(1))\n}\n\n\
		#[derive(Clone, Copy)]\nenum Niche {\n\tA(bool, u8),\n\tB(u8, u8),\n}\n\n#[derive(Clone, Copy)]\npub struct Niched(Niche);\n\npub fn niched() -> Niched {\n\tNiched(Niche::A(true, 1))\n}\n\n\
		#[derive(Clone, Copy)]\npub struct Word(usize, u32);\n\npub fn word() -> Word {\n\tWord(1, 2)\n}\n\n\
		#[derive(Clone, Copy)]\n#[repr(C)]\npub struct Mixed(u32, u64, u32);\n\npub fn mixed() -> Mixed {\n\tMixed(1, 2, 3)\n}\n\n\
		#[derive(Clone, Copy)]\n#[repr(C)]\npub struct MixedWord(usize, u64);\n\npub fn mixed_word() -> MixedWord {\n\tMixedWord(1, 2)\n}\n\n\
		#[derive(Clone, Copy)]\n#[repr(C)]\npub struct Words(u64, usize, usize);\n\npub fn words() -> Words {\n\tWords(1, 2, 3)\n}\n\n\
		#[derive(Clone, Copy)]\n#[repr(u8)]\nenum Kind {\n\tA,\n\tB,\n}\n\n#[derive(Clone, Copy)]\n#[repr(C)]\npub struct Ordered(u64, u32, u16, u8, Kind);\n\npub fn ordered() -> Ordered {\n\tOrdered(1, 2, 3, 4, Kind::B)\n}\n\n\
		#[derive(Clone, Copy)]\npub struct Scaled {\n\tvalue: u64,\n\tscale: Option<std::num::NonZero<u64>>,\n}\n\npub fn scaled() -> Scaled {\n\tScaled { value: 1, scale: None }\n}\n\n\
		#[derive(Clone, Copy)]\npub struct Lent(Option<&'static u32>);\n\npub fn lent() -> Lent {\n\tLent(None)\n}\n\n\
		#[derive(Clone, Copy)]\npub struct Nested(Option<Option<bool>>);\n\npub fn nested() -> Nested {\n\tNested(Some(None))\n}\n\n\
		#[derive(Clone, Copy)]\npub struct Chars(Option<char>);\n\npub fn chars() -> Chars {\n\tChars(None)\n}\n\n\
		#[derive(Clone, Copy)]\npub struct Unset(Option<u32>);\n\npub fn unset() -> Unset {\n\tUnset(None)\n}\n\n\
		#[derive(Clone, Copy)]\npub struct Narrow(Option<(u32, std::num::NonZero<u32>)>);\n\npub fn narrow() -> Narrow {\n\tNarrow(None)\n}\n\n\
		#[derive(Clone, Copy)]\npub struct Sliced(Option<&'static [u8]>);\n\npub fn sliced() -> Sliced {\n\tSliced(None)\n}\n";
	let package = package("opaque_values", &[("src/lib.rs", lib)]);
	let out = package.join("out");
	run(rust2_ffi()
		.arg("--manifest-path")
		.arg(package.join("Cargo.toml"))
		.arg("--out")
		.arg(&out)
		.args(["--target", WASM, "--target", host(), "--", "--offline"])
		.env("CARGO_TARGET_DIR", package.join("build")));
	build_offline(&out, &package.join("glue"));
	let header = std::fs::read_to_string(package.join("out/include/opaque_values.h")).unwrap();
	assert!(
		header.contains("\tuint8_t opaque[1];\n} opaque_values_Marker;"),
		"Marker is no opaque value:\n{header}"
	);
	// A `bool` beside integers that fill the struct; a tag byte beside each variant's byte;
	// fields in an order `repr(C)` keeps that leaves no gap, a `repr(u8)` tag among them;
	// two `usize`s after a `u64`, which fill it at either pointer width; a `None` that writes
	// its niche's whole scalar, a `u64`'s, a pointer's at either width, a `bool`'s an outer
	// `None` shares with an inner one, or a `char`'s.
	for value in [
		"Flag", "Tagged", "Ordered", "Words", "Scaled", "Lent", "Nested", "Chars",
	] {
		assert!(
			header.contains(&format!("}} opaque_values_{value};")),
			"{value} is no opaque value:\n{header}"
		);
	}
	// Padding after each `u8`; a tag and a `u16` short of a `u32`'s room; a niche the tag
	// may hide in, leaving `B` a byte short; padding after the `u32` on a 64-bit target,
	// though none on wasm32, so a handle on both; a `u64` that `repr(C)` keeps after a `u32`,
	// or after a `usize`, which is a gap on wasm32 alone; a `None` with no niche, writing
	// only its tag, or with a niche narrower than its payload, a `NonZero<u32>`'s beside a
	// `u32`, or a slice's pointer beside its length.
	for handle in [
		"Pairs",
		"Wide",
		"Niched",
		"Word",
		"Mixed",
		"MixedWord",
		"Unset",
		"Narrow",
		"Sliced",
	] {
		assert!(
			header.contains(&format!("void opaque_values_{handle}_free(")),
			"{handle} is no handle:\n{header}"
		);
	}
	let glue = std::fs::read_to_string(package.join("out/src/c.rs")).unwrap();
	assert!(
		glue.contains("const SIZE: usize = 8;") && !glue.contains("PADDING"),
		"Flag's size is not asserted:\n{glue}"
	);
}

/// A facade whose lib takes the name of a foreign type's crate maps that crate's type
/// through a dependency of its own, apart from the glue's dependency on the facade.
#[test]
fn foreign_lib_name() {
	let package = package(
		"foreign_lib_name",
		&[
			(
				"Cargo.toml",
				"[package]\nname = \"foreign_lib_name\"\nversion = \"0.0.0\"\nedition = \"2024\"\n\n[lib]\nname = \"url\"\n\n\
				[dependencies]\nurl_dep = { package = \"url\", version = \"2\" }\nsmallvec = \"1.16\"\n[features]\nmedia = [\"url_dep/serde\", \"smallvec/serde\"]\n\n[workspace]\n",
			),
			(
				"src/lib.rs",
				"pub fn echo(url: url_dep::Url) -> url_dep::Url {\n\turl\n}\n",
			),
		],
	);
	// Forwarded features must reuse both the adapter's and the runtime's dependency names.
	let export = || {
		let mut cmd = rust2_ffi();
		cmd.arg("--manifest-path")
			.arg(package.join("Cargo.toml"))
			.env("CARGO_TARGET_DIR", package.join("build"));
		cmd
	};
	let reduced = package.join("reduced.json");
	run(export()
		.arg("--api")
		.arg(&reduced)
		.args(["--", "--features", "url_dep/serde,smallvec/serde"]));
	run(export()
		.arg("--out")
		.arg(package.join("out"))
		.arg("--with-default")
		.arg(reduced));
	build_offline(&package.join("out/default"), &package.join("glue"));
}

/// A facade's own types keep their names, even where a foreign type's path and role name
/// would spell them: `serde_json::Value` is `Value`, apart from `Json`.
#[test]
fn foreign_role_names() {
	let package = package(
		"foreign_role_names",
		&[
			(
				"Cargo.toml",
				"[package]\nname = \"foreign_role_names\"\nversion = \"0.0.0\"\nedition = \"2024\"\n\n\
				[lib]\nname = \"serde_json\"\n\n[workspace]\n",
			),
			(
				"src/lib.rs",
				"pub struct Value {\n\tpub n: u32,\n}\n\npub struct Json {\n\tpub n: u32,\n}\n",
			),
		],
	);
	export_and_build(&package, &[]);
}

/// The glue declares the facade's `rust-version`, raised to the 1.87 its runtime, `rust2-std`, needs.
#[test]
fn rust_version() {
	let package = package(
		"rust_version",
		&[(
			"Cargo.toml",
			"[package]\nname = \"rust_version\"\nversion = \"0.0.0\"\nedition = \"2021\"\nrust-version = \"1.70\"\n\n[workspace]\n",
		)],
	);
	let out = package.join("out");
	run(rust2_ffi()
		.arg("--manifest-path")
		.arg(package.join("Cargo.toml"))
		.arg("--out")
		.arg(&out)
		.env("CARGO_TARGET_DIR", package.join("build")));
	let manifest = std::fs::read_to_string(out.join("Cargo.toml")).unwrap();
	assert!(manifest.contains("rust-version = \"1.87\"\n"), "{manifest}");
}

/// A dependency the facade's dev-dependency enables an optional dependency of, which
/// cargo's resolution holds but neither the check nor the glue builds, moves nothing.
#[test]
fn dev_feature() {
	let package = package("dev_feature", &[]);
	let dep = |name: &str, rest: &str| {
		format!("[package]\nname = \"{name}\"\nversion = \"1.0.0\"\nedition = \"2024\"\n{rest}")
	};
	write_all(
		&package,
		&[
			(
				"Cargo.toml",
				"[package]\nname = \"dev_feature\"\nversion = \"0.0.0\"\nedition = \"2024\"\n\n\
				[dependencies]\ninner = { path = \"inner\" }\n\n\
				[dev-dependencies]\ninner = { path = \"inner\", features = [\"extra\"] }\n\n\
				[workspace]\nexclude = [\"inner\", \"extra\"]\n",
			),
			(
				"inner/Cargo.toml",
				&dep(
					"inner",
					"\n[dependencies]\nextra = { path = \"../extra\", optional = true }\n\n[features]\nextra = [\"dep:extra\"]\n",
				),
			),
			("inner/src/lib.rs", ""),
			("extra/Cargo.toml", &dep("extra", "")),
			("extra/src/lib.rs", ""),
		],
	);
	export_and_build(&package, &[]);
}

/// A build script that asks the compiler's channel, as `rustversion` does, through cargo's
/// wrapper, gets the channel of the rustc cargo resolved, which the glue builds with, not
/// the nightly the export checks on: a stable rustc exports the stable item alone.
#[test]
fn channel() {
	let package = package(
		"channel",
		&[
			(
				"build.rs",
				"use std::process::Command;\n\n\
				fn main() {\n\
				\tlet rustc = std::env::var_os(\"RUSTC\").unwrap();\n\
				\tlet mut cmd = match std::env::var_os(\"RUSTC_WRAPPER\").filter(|w| !w.is_empty()) {\n\
				\t\tSome(wrapper) => {\n\t\t\tlet mut cmd = Command::new(wrapper);\n\t\t\tcmd.arg(rustc);\n\t\t\tcmd\n\t\t}\n\
				\t\tNone => Command::new(rustc),\n\
				\t};\n\
				\tlet version = cmd.arg(\"--version\").output().unwrap();\n\
				\tassert!(version.status.success());\n\
				\tprintln!(\"cargo::rustc-check-cfg=cfg(nightly)\");\n\
				\tif String::from_utf8(version.stdout).unwrap().contains(\"nightly\") {\n\
				\t\tprintln!(\"cargo::rustc-cfg=nightly\");\n\
				\t}\n\
				}\n",
			),
			(
				"src/lib.rs",
				"#[cfg(nightly)]\npub fn nightly() -> u32 {\n\t1\n}\n\n\
				#[cfg(not(nightly))]\npub fn stable() -> u32 {\n\t2\n}\n",
			),
		],
	);
	let stable = stable_rustc();
	for mode in ["explicit", "path"] {
		let out = package.join(mode);
		let mut cmd = rust2_ffi();
		if mode == "explicit" {
			cmd.env("RUSTC", &stable);
		} else {
			let path = step::path();
			let dirs = std::iter::once(stable.parent().unwrap().to_owned()).chain(std::env::split_paths(&path));
			cmd.env_remove("RUSTC").env("PATH", std::env::join_paths(dirs).unwrap());
		}
		run(cmd
			.arg("--manifest-path")
			.arg(package.join("Cargo.toml"))
			.arg("--out")
			.arg(&out)
			.env("CARGO_TARGET_DIR", out.with_extension("build")));
		let header = std::fs::read_to_string(out.join("include/channel.h")).unwrap();
		assert!(
			header.contains("channel_stable(") && !header.contains("channel_nightly("),
			"{mode}: {header}"
		);
	}
}

/// A stable rustc from PATH, as the repository's root resolves it: the dev shell puts the
/// root's stable toolchain on PATH behind the exporter's nightly, and rustup picks it from
/// the root's `rust-toolchain.toml` unless the environment names another. Elsewhere, a
/// standalone stable rustc earlier on PATH wins instead. mise's pins, on Windows, leave Rust to
/// rustup, which gives the root's `rust-toolchain.toml`'s, as the stable workspace builds with.
fn stable_rustc() -> PathBuf {
	let root = manifest_dir().parent().unwrap().to_path_buf();
	if std::env::var_os("RUST2_TOOLS").is_some_and(|tools| tools == "mise") {
		let pin: toml::Table = std::fs::read_to_string(root.join("rust-toolchain.toml"))
			.unwrap()
			.parse()
			.unwrap();
		let channel = pin["toolchain"]["channel"].as_str().unwrap();
		let sysroot = run(Command::new("rustc")
			.arg("--print=sysroot")
			.env("RUSTUP_TOOLCHAIN", channel));
		return Path::new(String::from_utf8(sysroot.stdout).unwrap().trim())
			.join("bin")
			.join(format!("rustc{EXE_SUFFIX}"));
	}
	let path = std::env::var_os("PATH").unwrap_or_default();
	let rustc = |dir: &Path, arg: &str| {
		let output = Command::new(dir.join(format!("rustc{}", std::env::consts::EXE_SUFFIX)))
			.arg(arg)
			.current_dir(&root)
			.env_remove("RUSTUP_TOOLCHAIN")
			.output()
			.ok()?;
		output
			.status
			.success()
			.then(|| String::from_utf8(output.stdout).unwrap())
	};
	let stable = std::env::split_paths(&path).find(|dir| {
		rustc(dir, "-vV").is_some_and(|v| v.lines().any(|l| l.starts_with("release: ") && !l.contains('-')))
	});
	let stable = stable.expect("no stable rustc on PATH");
	let sysroot = rustc(&stable, "--print=sysroot").unwrap();
	Path::new(sysroot.trim())
		.join("bin")
		.join(format!("rustc{}", std::env::consts::EXE_SUFFIX))
}

/// Each target exports the API it compiles, at its widths, and its crate builds for that
/// target alone: wasm32 has a function the host lacks, lacks one the host has, and a
/// 32-bit `usize`, which Kotlin's 64-bit `ULong` crosses into checked.
#[test]
fn target() {
	let shared = "pub fn halve(n: usize) -> usize {\n\tn / 2\n}\n\n\
		#[cfg(target_arch = \"wasm32\")]\npub fn wasm() -> u32 {\n\t32\n}\n\n\
		#[cfg(not(target_arch = \"wasm32\"))]\npub fn desktop() -> u32 {\n\t64\n}\n";
	// Items whose definitions differ between targets, which one binding cannot serve: a
	// `Copy` type whose array is a `usize` long fills its `repr(C)` layout on a 64-bit
	// target alone, so it is a value there and a handle on wasm32.
	let differing = "pub const MAX: usize = usize::MAX;\n\n\
		#[cfg(target_arch = \"wasm32\")]\npub fn width() -> u32 {\n\t32\n}\n\n\
		#[cfg(not(target_arch = \"wasm32\"))]\npub fn width() -> u64 {\n\t64\n}\n\n\
		#[derive(Clone, Copy)]\n#[repr(C)]\npub struct WordBytes([u8; size_of::<usize>()], u64);\n\n\
		pub fn word_bytes() -> WordBytes {\n\tWordBytes([0; size_of::<usize>()], 2)\n}\n";
	// Each run starts from these, and drops `differing` partway, which rebuilds the glue.
	let package = package("targeted", &[("src/lib.rs", &format!("{shared}\n{differing}"))]);
	let exporter = |args: &[&str]| {
		let mut cmd = rust2_ffi();
		cmd.arg("--manifest-path")
			.arg(package.join("Cargo.toml"))
			.args(args)
			.env("CARGO_TARGET_DIR", package.join("build"));
		cmd
	};
	let export = |name: &str, args: &[&str]| {
		let out = package.join(name);
		run(exporter(&["--out", out.to_str().unwrap()]).args(args));
		let header = std::fs::read_to_string(out.join("include/targeted.h")).unwrap();
		(out, header)
	};
	let (host_out, header) = export("host", &[]);
	assert!(
		header.contains("targeted_desktop(") && !header.contains("targeted_wasm("),
		"{header}"
	);
	assert!(header.contains(&u64::MAX.to_string()), "{header}");
	// The exports share a target directory, where each export's units are its own though
	// they are the same package at the same path in its workspace: on a second run, with
	// every file's mtime kept, `wasm` would otherwise reuse `merged`'s build script.
	let target = package.join("glue");
	build_offline(&host_out, &target);
	let (wasm, header) = export("wasm", &["--target", WASM]);
	assert!(
		header.contains("targeted_wasm(") && !header.contains("targeted_desktop("),
		"{header}"
	);
	assert!(
		header.contains(&u32::MAX.to_string()) && !header.contains(&u64::MAX.to_string()),
		"{header}"
	);
	let glue = |out: &Path, args: &[&str]| {
		let mut cmd = cargo();
		cmd.args([
			"check",
			"--quiet",
			"--offline",
			"--features",
			"kotlin",
			"--manifest-path",
		])
		.arg(out.join("Cargo.toml"))
		.arg("--target-dir")
		.arg(&target)
		.args(args)
		.env("RUSTFLAGS", "-D warnings");
		cmd
	};
	run(&mut glue(&wasm, &["--target", WASM]));
	let output = glue(&wasm, &[]).output().unwrap();
	let stderr = String::from_utf8_lossy(&output.stderr);
	assert!(!output.status.success(), "wasm32's export built for the host");
	assert!(stderr.contains(&format!("exported for {WASM}, not ")), "{stderr}");

	// One binding cannot serve an item whose definition differs between its targets: each
	// is refused at its span, naming both.
	let merged = package.join("merged");
	// From an earlier run's export.
	let _ = std::fs::remove_dir_all(&merged);
	let output = exporter(&["--out", merged.to_str().unwrap(), "--target", host(), "--target", WASM])
		.output()
		.unwrap();
	let stderr = String::from_utf8_lossy(&output.stderr);
	assert!(!output.status.success(), "differing items exported");
	let (first, second) = match host() < WASM {
		true => (host(), WASM),
		false => (WASM, host()),
	};
	for what in [
		"const `targeted::MAX`",
		"fn `targeted::width`",
		"fn `targeted::word_bytes`",
	] {
		let differs = format!("rust2-ffi: {what} differs between {first} and {second}");
		assert!(stderr.contains(&differs), "{stderr}");
	}
	assert!(!merged.exists(), "a refused export wrote {}", merged.display());

	// Staged on another host, with the checkout elsewhere, an item keeps its span there.
	let staged = package.join("differing.json");
	run(&mut exporter(&["--api", staged.to_str().unwrap(), "--target", WASM]));
	let moved = scratch().join("targeted-moved");
	for file in ["Cargo.toml", "src/lib.rs"] {
		std::fs::create_dir_all(moved.join(file).parent().unwrap()).unwrap();
		std::fs::copy(package.join(file), moved.join(file)).unwrap();
	}
	let output = rust2_ffi()
		.arg("--manifest-path")
		.arg(moved.join("Cargo.toml"))
		.arg("--out")
		.arg(moved.join("out"))
		.arg("--with")
		.arg(&staged)
		.env("CARGO_TARGET_DIR", moved.join("build"))
		.output()
		.unwrap();
	let stderr = String::from_utf8_lossy(&output.stderr);
	assert!(!output.status.success(), "differing items exported");
	// Each target's span shows its own line of the moved checkout.
	assert!(
		stderr.contains("pub fn width() -> u32") && stderr.contains("pub fn width() -> u64"),
		"{stderr}"
	);

	// Without them, one binding serves both targets, each with only its own items.
	write_all(&package, &[("src/lib.rs", shared)]);
	let (merged, header) = export("merged", &["--target", host(), "--target", WASM]);
	assert!(
		header.contains("targeted_desktop(")
			&& header.contains("targeted_wasm(")
			&& header.contains("targeted_target("),
		"{header}"
	);
	run(&mut glue(&merged, &["--target", WASM]));
	run(&mut glue(&merged, &[]));

	// A target staged on its own host merges into the same binding.
	let staged = package.join("wasm.json");
	run(&mut exporter(&["--api", staged.to_str().unwrap(), "--target", WASM]));
	let (_, joined) = export("joined", &["--with", staged.to_str().unwrap()]);
	assert_eq!(joined, header);

	// The full host API needs the optional feature. The limited target cannot even compile it.
	let manifest = package.join("Cargo.toml");
	let contents = std::fs::read_to_string(&manifest).unwrap();
	std::fs::write(manifest, format!("{contents}\n[features]\nextra = []\n")).unwrap();
	write_all(
		&package,
		&[(
			"src/lib.rs",
			"#[cfg(feature = \"extra\")] pub fn extra() -> u32 { 3 }\n\
		#[cfg(all(feature = \"extra\", target_arch = \"wasm32\"))] compile_error!(\"unavailable\");\n",
		)],
	);
	run(&mut exporter(&[
		"--api",
		staged.to_str().unwrap(),
		"--target",
		WASM,
		"--",
		"--no-default-features",
	]));
	let (limited, header) = export("limited", &["--with", staged.to_str().unwrap()]);
	assert!(header.contains("targeted_extra("), "{header}");
	run(&mut glue(&limited, &["--target", WASM]));
	run(&mut glue(&limited, &[]));

	// A census or a staged API is of one target.
	for output in ["--census", "--api"] {
		let out = package.join("one");
		let output = exporter(&[output, out.to_str().unwrap(), "--target", host(), "--target", WASM])
			.output()
			.unwrap();
		let stderr = String::from_utf8_lossy(&output.stderr);
		assert!(!output.status.success() && stderr.contains("one --target"), "{stderr}");
	}
}

/// A facade over two crates, `net` and the optional `mux`, whose function takes `net`'s
/// handle, as a crate family's do, in the scratch directory `dir`.
fn family(dir: &str) -> PathBuf {
	package(
		dir,
		&[
			(
				"Cargo.toml",
				r#"[workspace]
[package]
name = "family"
version = "0.1.0"
edition = "2024"
[features]
media = ["dep:family-mux"]
[dependencies]
family-net = { path = "net" }
family-mux = { path = "mux", optional = true }
"#,
			),
			(
				"net/Cargo.toml",
				"[package]\nname='family-net'\nversion='0.1.0'\nedition='2024'\n[features]\nasync=[]\n",
			),
			(
				"net/src/lib.rs",
				r#"pub struct Client(u32);
impl Client {
    #[cfg(feature = "async")]
    pub fn new(x: u32) -> Self { Self(x) }
    pub fn value(&self) -> u32 { self.0 }
    pub async fn later(&self, borrow: bool) -> std::borrow::Cow<'_, [f32]> {
        self.samples(borrow)
    }
    pub fn samples(&self, borrow: bool) -> std::borrow::Cow<'_, [f32]> {
        if borrow { std::borrow::Cow::Borrowed(&[-0.5]) }
        else { std::borrow::Cow::Owned(vec![self.0 as f32]) }
    }
}"#,
			),
			(
				"src/main.rs",
				r#"use std::future::Future;
use std::task::{Context, Waker};
fn main() {
    let client = family_net::Client::new(42);
    for borrow in [true, false] {
        let mut future = std::pin::pin!(client.later(borrow));
        let result = future.as_mut().poll(&mut Context::from_waker(Waker::noop()));
        println!("{:?} {:?}", client.samples(borrow), match result { std::task::Poll::Ready(v) => v, _ => unreachable!() });
    }
}"#,
			),
			(
				"mux/Cargo.toml",
				"[package]\nname='family-mux'\nversion='0.1.0'\nedition='2024'\n[dependencies]\nfamily-net={path='../net',features=['async']}\n",
			),
			(
				"mux/src/lib.rs",
				"pub const MEDIA: u32 = 1; pub fn read(c: &family_net::Client) -> u32 { c.value() }",
			),
			(
				"src/lib.rs",
				r#"#[cfg(feature = "media")]
pub mod mux { pub use family_mux::*; }
pub mod net { pub use family_net::*; }"#,
			),
		],
	)
}

/// Each crate's web entry holds the functions only the web binding exports, those taking or
/// returning a JavaScript object, and a crate holding nothing else still gets an entry.
#[test]
fn family_web_only_functions() {
	let host = manifest_dir().parent().unwrap().join("web/host");
	let host = format!("rust2-web-host={{path={:?}}}", host.to_str().unwrap());
	let dir = package(
		"family-web-only",
		&[
			(
				"Cargo.toml",
				"[workspace]\n[package]\nname='family'\nversion='0.1.0'\nedition='2024'\n[dependencies]\nfamily-net={path='net'}\nfamily-js={path='js'}\n",
			),
			(
				"src/lib.rs",
				"pub mod net { pub use family_net::*; }\npub mod js { pub use family_js::*; }\n",
			),
			(
				"net/Cargo.toml",
				&format!("[package]\nname='family-net'\nversion='0.1.0'\nedition='2024'\n[dependencies]\n{host}\n"),
			),
			(
				"net/src/lib.rs",
				"use rust2_web_host::{Js, ReadableStream};\npub fn one() -> u32 { 1 }\npub fn pass(s: Js<ReadableStream>) -> Js<ReadableStream> { s }\n",
			),
			(
				"js/Cargo.toml",
				&format!("[package]\nname='family-js'\nversion='0.1.0'\nedition='2024'\n[dependencies]\n{host}\n"),
			),
			(
				"js/src/lib.rs",
				"use rust2_web_host::{Js, ReadableStream};\npub fn echo(s: Js<ReadableStream>) -> Js<ReadableStream> { s }\n",
			),
		],
	);
	let out = dir.join("out");
	run(rust2_ffi()
		.arg("--manifest-path")
		.arg(dir.join("Cargo.toml"))
		.args(["--target", WEB])
		.arg("--out")
		.arg(&out)
		.env("CARGO_TARGET_DIR", dir.join("build")));
	let entry = |krate: &str| std::fs::read_to_string(out.join("web/packages").join(krate).join("index.d.ts")).unwrap();
	let (net, js) = (entry("family-net"), entry("family-js"));
	assert!(net.contains("{ netOne }") && net.contains("{ netPass }"), "{net}");
	assert!(js.contains("{ jsEcho }"), "{js}");
	let api: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(out.join("api.json")).unwrap()).unwrap();
	assert_eq!(api["names"]["TypeScript"]["crate family_js"], "family-js");
	// No native binding exports `echo`, so `js` has no native package.
	assert!(!out.join("python/packages/family_js.py").exists());
}

/// One generated Python file must accept either build and keep class registration
/// stable even when the optional crate precedes a shared class in export order.
#[test]
fn family_variants() {
	let dir = family("family");
	let export = |output: &str, path: &str| {
		let mut cmd = rust2_ffi();
		cmd.arg("--manifest-path")
			.arg(dir.join("Cargo.toml"))
			.arg(output)
			.arg(dir.join(path))
			.env("CARGO_TARGET_DIR", dir.join("build"));
		cmd
	};
	run(export("--api", "net.json")
		.env("RUST2_FFI_UNIFY", r#"[["family-net","0.1.0",["async"]]]"#)
		.args(["--", "--no-default-features"]));
	let out = dir.join("out");
	// The scratch directory outlives a run, and one stopped during the overwrite check below
	// leaves its handwritten file, which the exporter rightly refuses to replace.
	let file = out.join("python/packages/family_mux.py");
	if let Err(err) = std::fs::remove_file(&file) {
		assert_eq!(err.kind(), std::io::ErrorKind::NotFound, "{}: {err}", file.display());
	}
	run(export("--out", "out").arg("--with-default").arg(dir.join("net.json")));
	let lib = PYTHON_LIB.replace("api", "family");
	let include = out.join("include/family");
	let net = std::fs::read_to_string(include.join("net.h")).unwrap();
	let mux = std::fs::read_to_string(include.join("mux.h")).unwrap();
	assert!(net.contains("family_net_Client_new") && !net.contains("family_mux_read"));
	assert!(mux.contains("family_mux_read") && !mux.contains("family_net_Client_new"));
	let python = dir.join("variants");
	if python.exists() {
		std::fs::remove_dir_all(&python).unwrap();
	}
	copy_python(&out, "family", &python);
	for name in ["family_net.py", "family_mux.py"] {
		step::copy(&out.join("python/packages").join(name), &python.join(name));
	}
	let core = python.join("family");
	std::fs::create_dir_all(&core).unwrap();
	std::fs::rename(python.join("family.py"), core.join("__init__.py")).unwrap();
	step::write(&core.join("_release"), "0.1.0");
	let platform = dir.join("platform");
	if platform.exists() {
		std::fs::remove_dir_all(&platform).unwrap();
	}
	let reference = run(cargo()
		.current_dir(&dir)
		.args(["run", "--quiet", "--features", "family-net/async"])
		.env("CARGO_TARGET_DIR", dir.join("build")));
	let stale = platform.join("family_native_all");
	std::fs::create_dir_all(&stale).unwrap();
	step::write(&stale.join("_release"), "0.0.1");
	step::write(&stale.join(&lib), "wrong release");
	for (source, variant, test) in [
		(out.join("default"), "default", "assert c.value() == 42"),
		(
			out.clone(),
			"all",
			"import family_mux; assert family_mux.mux_read(c) == 42",
		),
	] {
		let target = dir.join("glue");
		python_glue(&source, &target);
		let native = platform.join(format!("family_native_{variant}"));
		std::fs::create_dir_all(&native).unwrap();
		step::write(&native.join("_release"), "0.1.0");
		step::copy(&target.join("debug").join(&lib), &native.join(&lib));
		let actual = run(Command::new("python3")
			.current_dir(&python)
			.env("PYTHONPATH", &platform)
			.arg("-c")
			.arg(format!(
				r#"import asyncio, family_net
c = family_net.NetClient.new(42)
async def check():
    for borrow in (True, False):
        print(c.samples(borrow).tolist(), (await c.later(borrow)).tolist())
asyncio.run(check())
{test}"#
			)));
		assert_eq!(printed(&actual), printed(&reference));
	}
	let generated = [
		"python/packages/family_mux.py",
		"swift/packages/FamilyMux.swift",
		"kotlin/packages/mux.kt",
		"default/build.rs",
		"default/Cargo.toml",
		"default/Cargo.lock",
	];
	let siblings = [
		"python/packages/app.py",
		"swift/packages/App.swift",
		"kotlin/packages/app.kt",
		"default/app.rs",
	];
	for path in siblings {
		step::write(&out.join(path), "my code");
	}
	let full = || {
		let mut cmd = export("--out", "out");
		cmd.arg("--with-default").arg(dir.join("net.json"));
		cmd
	};
	let stray = out.join("python/packages/old.py");
	step::write(&stray, "# Generated by rust2-ffi.\n");
	run(&mut full());
	assert!(!stray.exists());
	// A conflict on a cache hit must be detected before pruning the stray file.
	let before = std::fs::read(&file).unwrap();
	step::write(&file, "my code");
	step::write(&stray, "# Generated by rust2-ffi.\n");
	let result = full().output().unwrap();
	failed(&result, "handwritten destination");
	assert!(String::from_utf8_lossy(&result.stderr).contains("refusing to overwrite"));
	assert!(stray.exists());
	assert_eq!(std::fs::read_to_string(&file).unwrap(), "my code");
	std::fs::write(file, before).unwrap();
	run(export("--out", "out").args(["--", "--no-default-features"]));
	for path in generated {
		assert!(!out.join(path).exists(), "{path}");
	}
	for path in siblings {
		assert_eq!(std::fs::read_to_string(out.join(path)).unwrap(), "my code");
	}
}

/// The family fixture's npm packages, as `package.py web` packs them from its export and
/// modules, the full one and the default one, which holds `net` alone, each installed by npm
/// from its tarball into a consumer project, beside `tests/family.ts` and the `tsconfig.json`
/// that checks it.
fn family_web() -> &'static Path {
	static BUILT: OnceLock<PathBuf> = OnceLock::new();
	TESTS.once(&BUILT, "family-web", || {
		let dir = family("family-web");
		let out = dir.join("out");
		let export = || {
			let mut cmd = rust2_ffi();
			cmd.arg("--manifest-path")
				.arg(dir.join("Cargo.toml"))
				.args(["--target", WEB])
				.env("CARGO_TARGET_DIR", dir.join("build"));
			cmd
		};
		// The default build's API, as `package.py web` stages it: `mux` needs `media`, so it
		// holds `net` alone, with the feature `mux` turns on in the full build.
		run(export()
			.arg("--api")
			.arg(dir.join("net.json"))
			.env("RUST2_FFI_UNIFY", r#"[["family-net","0.1.0",["async"]]]"#)
			.args(["--", "--no-default-features"]));
		run(export().arg("--out").arg(&out).arg("--with-default").arg(dir.join("net.json")));
		let module = |crate_dir: &Path, target: &Path| {
			run(cargo()
				.args(["build", "--quiet", "--locked", "--manifest-path"])
				.arg(crate_dir.join("Cargo.toml"))
				.arg("--target-dir")
				.arg(target)
				.args(["--target", WEB, "--features", "web"])
				.env("RUSTFLAGS", format!("-D warnings {WEB_RUSTFLAGS}")));
			target.join(WEB).join("debug").join("family.wasm")
		};
		let wasm = module(&out, &dir.join("glue-web"));
		let reduced = module(&out.join("default"), &dir.join("glue-web-default"));
		let packed = dir.join("packed");
		let listed = run(Command::new("python3")
			.arg("-I")
			.arg("-c")
			.arg(
				"import json, sys\nsys.path.insert(0, sys.argv[1])\nimport package\n\
				 reduced = package.Path(sys.argv[6])\n\
				 npm = package.web_package(package.facts(sys.argv[2]), sys.argv[3] + '/web', sys.argv[4], 'family', sys.argv[5], reduced)\n\
				 print(json.dumps([str(p) for p in [npm, *package.web_family(npm, package.Path(sys.argv[3]), 'family', reduced)]]))",
			)
			.arg(manifest_dir().join("release"))
			.arg(dir.join("Cargo.toml"))
			.arg(&out)
			.arg(&wasm)
			.arg(&packed)
			.arg(&reduced)
			.env("SOURCE_DATE_EPOCH", "1700000000"));
		let packages: Vec<PathBuf> = serde_json::from_slice(&listed.stdout).expect("the packager lists its packages");
		let npm = |dir: &Path| {
			let mut cmd = Command::new(NPM);
			cmd.current_dir(dir)
				.env("npm_config_cache", scratch().join("npm"))
				.env("npm_config_update_notifier", "false")
				.env("npm_config_fund", "false")
				.env("npm_config_audit", "false");
			cmd
		};
		let tarballs = dir.join("tarballs");
		if tarballs.exists() {
			std::fs::remove_dir_all(&tarballs).unwrap();
		}
		std::fs::create_dir_all(&tarballs).unwrap();
		let mut dependencies = serde_json::Map::new();
		for package in packages.iter().map(PathBuf::as_path).chain([std_web()]) {
			let manifest: serde_json::Value =
				serde_json::from_str(&std::fs::read_to_string(package.join("package.json")).unwrap()).unwrap();
			let tarball = run(npm(package)
				.args(["pack", "--silent", "--pack-destination"])
				.arg(&tarballs));
			let tarball = tarballs.join(String::from_utf8_lossy(&tarball.stdout).trim());
			let name = manifest["name"].as_str().expect("package.json names the package");
			dependencies.insert(name.into(), format!("file:{}", tarball.display()).into());
		}
		let consumer = dir.join("consumer");
		if consumer.exists() {
			std::fs::remove_dir_all(&consumer).unwrap();
		}
		step::write(
			&consumer.join("package.json"),
			serde_json::json!({ "type": "module", "private": true, "dependencies": dependencies }).to_string(),
		);
		run(npm(&consumer).args(["install", "--offline", "--ignore-scripts"]));
		for script in FAMILY_SCRIPTS {
			step::copy(&manifest_dir().join("tests").join(script), &consumer.join(script));
		}
		step::write(&consumer.join("tsconfig.json"), TSCONFIG_FAMILY);
		consumer
	})
}

/// The family's checks, which `family_web` copies into its consumer.
const FAMILY_SCRIPTS: [&str; 4] = ["family.ts", "family-check.js", "family-default.js", "family-mixed.js"];

/// A crate family's npm packages share the one module the aggregate holds, which no other
/// holds: `tests/family.ts` passes a handle one crate's package returns into another's
/// function and unloads through either, after `tsc` checks it against the installed
/// declarations alone, strictly and with isolated declarations, on Node, Deno, and Bun. There
/// `load()` with no source reads the installed full module, even through the default crate's
/// package alone.
#[test]
fn family_web_packages() {
	let consumer = family_web();
	let modules = consumer.join("node_modules/@family");
	let mut wasm: Vec<_> = (std::fs::read_dir(&modules).unwrap())
		.flat_map(|package| std::fs::read_dir(package.unwrap().path()).unwrap())
		.map(|file| file.unwrap().path())
		.filter(|path| path.extension() == Some("wasm".as_ref()))
		.collect();
	wasm.sort();
	assert_eq!(
		wasm,
		[family_wasm(consumer, false), family_wasm(consumer, true)],
		"the aggregate alone holds the modules"
	);
	// Only the entrypoints that register a module keep their side effects in a bundle.
	for (package, effects) in [
		("family", r#"["./index-all.js"]"#),
		("family-mux", r#"["./index.js"]"#),
		("family-net", r#"["./index.js"]"#),
	] {
		let manifest: serde_json::Value =
			serde_json::from_str(&std::fs::read_to_string(modules.join(package).join("package.json")).unwrap())
				.unwrap();
		assert_eq!(manifest["sideEffects"].to_string(), effects, "{package}'s side effects");
	}
	run(Command::new("tsc").arg("-p").arg(consumer));
	for runtime in ["node", "deno", "bun"] {
		for (script, expected) in [
			("family.ts", "ok\n".to_string()),
			("family-default.js", family_loaded(consumer, true)),
			("family-mixed.js", family_loaded(consumer, true)),
		] {
			let ran = Ran::from(output(js_runtime(runtime).arg(script).current_dir(consumer)));
			assert!(
				ran.ok && ran.stdout == expected,
				"{runtime}'s {script} failed:\n{}{}",
				ran.stdout,
				ran.stderr
			);
		}
	}
}

/// `runtime`, Node, Deno, or Bun, running a script that reads files and the environment.
fn js_runtime(runtime: &str) -> Command {
	let mut cmd = Command::new(runtime);
	if runtime == "deno" {
		cmd.args(["run", "--allow-read", "--allow-env"])
			.env("DENO_DIR", scratch().join("deno"))
			.env("DENO_NO_UPDATE_CHECK", "1")
			.env("NO_COLOR", "1");
	}
	cmd
}

/// `family_web_packages`'s check in headless Chromium and Firefox, bundled from the
/// consumer's installed packages, over the full module the aggregate holds, and
/// `family_bundles`'s Vite and webpack bundles, each fetching its own module.
#[test]
#[ignore = "the nightly's, in the bench shell: just ffi browsers"]
fn family_browsers() {
	let consumer = family_web();
	let bundles = family_bundles_built();
	for browser in ["chromium", "firefox"] {
		let mut bundled = Command::new("bun");
		bundled
			.arg(manifest_dir().join("tests").join("browser.ts"))
			.args([browser, "bun"])
			.arg(consumer)
			.arg("family")
			.arg(family_wasm(consumer, true))
			.arg(scratch().join("family-web").join(browser))
			.arg("-");
		let mut runs = vec![(bundled, "ok\n".to_string())];
		for bundle in bundles {
			let mut cmd = Command::new("bun");
			cmd.arg(manifest_dir().join("tests").join("browser.ts"))
				.args([browser, "prebuilt"])
				.arg(&bundle.dir)
				.arg(&bundle.script)
				.arg(family_wasm(consumer, true))
				.arg(
					scratch()
						.join("family-web")
						.join(format!("{browser}-{}-{}", bundle.bundler, bundle.script)),
				)
				.arg("-");
			runs.push((cmd, family_loaded(consumer, bundle.full)));
		}
		for (mut cmd, expected) in runs {
			let output = run(&mut cmd);
			let line = String::from_utf8_lossy(&output.stdout);
			let ran: serde_json::Value = serde_json::from_str(line.trim()).expect("browser.ts prints the case's JSON");
			assert!(
				ran["ok"] == true && ran["stdout"] == expected.as_str(),
				"{browser}'s family check {cmd:?}: {ran}"
			);
		}
	}
}

/// One of `family_bundles_built`'s bundles: `script` (`family-default` or `family-mixed`),
/// bundled by `bundler` into `dir` as `<script>.js`, which loads the full module or the default one.
#[derive(serde::Serialize, serde::Deserialize)]
struct FamilyBundle {
	bundler: String,
	script: String,
	dir: PathBuf,
	full: bool,
}

/// The family's checks, each bundled for the browser from the consumer's installed packages
/// by Vite and by webpack, which emit the module(s) the imported entrypoints name alone: the
/// default one for `net`'s package alone, and both once `mux`'s joins it.
fn family_bundles_built() -> &'static [FamilyBundle] {
	static BUILT: OnceLock<Vec<FamilyBundle>> = OnceLock::new();
	TESTS.once(&BUILT, "family-bundles", family_bundles_build)
}

fn family_bundles_build() -> Vec<FamilyBundle> {
	let consumer = family_web();
	let out = scratch().join("family-web").join("bundles");
	if out.exists() {
		std::fs::remove_dir_all(&out).unwrap();
	}
	let mut bundles = Vec::new();
	for bundler in ["vite", "webpack"] {
		for (script, full) in [("family-default", false), ("family-mixed", true)] {
			let dir = out.join(bundler).join(script);
			let entry = consumer.join(format!("{script}.js"));
			let config = out.join(format!("{bundler}-{script}.config.mjs"));
			let json = |path: &Path| serde_json::Value::from(path.to_str().unwrap()).to_string();
			let (text, mut cmd) = match bundler {
				"vite" => (
					format!(
						"export default {{ root: {root}, logLevel: \"warn\", base: \"./\", build: {{ outDir: {dir}, emptyOutDir: true, target: \"esnext\", minify: false, rolldownOptions: {{ input: {{ {script:?}: {entry} }}, output: {{ entryFileNames: \"[name].js\" }} }} }} }};\n",
						root = json(consumer),
						dir = json(&dir),
						entry = json(&entry),
					),
					Command::new("vite"),
				),
				_ => (
					format!(
						"export default {{ mode: \"production\", context: {root}, target: \"web\", entry: {{ {script:?}: {entry} }}, experiments: {{ outputModule: true }}, output: {{ path: {dir}, filename: \"[name].js\", module: true, assetModuleFilename: \"assets/[name]-[contenthash][ext]\", clean: true }}, optimization: {{ minimize: false }}, performance: {{ hints: false }} }};\n",
						root = json(consumer),
						dir = json(&dir),
						entry = json(&entry),
					),
					Command::new("webpack"),
				),
			};
			step::write(&config, text);
			if bundler == "vite" {
				cmd.arg("build");
			}
			run(cmd.arg("--config").arg(&config).current_dir(consumer));
			bundles.push(FamilyBundle {
				bundler: bundler.into(),
				script: script.into(),
				dir,
				full,
			});
		}
	}
	bundles
}

/// Vite's and webpack's bundles of the family's checks emit only the modules their imported
/// entrypoints name, and `load()` with no source fetches the one they need: the default module
/// for `net`'s package alone. Each runs on Node beside a different release of the aggregate,
/// whose module it must not take for its own.
#[test]
#[ignore = "the nightly's, in the bench shell: just ffi browsers"]
fn family_bundles() {
	let consumer = family_web();
	let (full, default) = (
		std::fs::read(family_wasm(consumer, true)).unwrap(),
		std::fs::read(family_wasm(consumer, false)).unwrap(),
	);
	for bundle in family_bundles_built() {
		// Vite and webpack each emit their assets beside the bundle or under `assets/`.
		let mut emitted: Vec<_> = [bundle.dir.clone(), bundle.dir.join("assets")]
			.iter()
			.filter(|dir| dir.is_dir())
			.flat_map(|dir| std::fs::read_dir(dir).unwrap())
			.map(|file| file.unwrap().path())
			.filter(|path| path.extension() == Some("wasm".as_ref()))
			.map(|path| std::fs::read(path).unwrap())
			.collect();
		emitted.sort();
		// `mux`'s package names the full module beside the default one `net`'s names.
		let mut expected = if bundle.full {
			vec![default.clone(), full.clone()]
		} else {
			vec![default.clone()]
		};
		expected.sort();
		let sizes = |modules: &[Vec<u8>]| modules.iter().map(Vec::len).collect::<Vec<_>>();
		assert!(
			emitted == expected,
			"{}'s {} bundle emits the modules of {:?} bytes, not the {:?} its entrypoints name",
			bundle.bundler,
			bundle.script,
			sizes(&emitted),
			sizes(&expected)
		);
		// A different release of the aggregate installed beside the bundle, whose module is no module.
		let other = bundle.dir.parent().unwrap().join("node_modules/@family/family");
		step::mirror(&consumer.join("node_modules/@family/family"), &other);
		let manifest = other.join("package.json");
		let text = std::fs::read_to_string(&manifest).unwrap();
		step::write(
			&manifest,
			text.replace("\"version\": \"0.1.0\"", "\"version\": \"0.0.1\""),
		);
		for name in ["family.wasm", "family.default.wasm"] {
			step::write(&other.join(name), "a different release");
		}
		let ran = Ran::from(output(
			Command::new("node")
				.arg(bundle.dir.join(format!("{}.js", bundle.script)))
				.current_dir(&bundle.dir),
		));
		let expected = family_loaded(consumer, bundle.full);
		assert!(
			ran.ok && ran.stdout == expected,
			"{}'s {} bundle on Node:\n{}{}",
			bundle.bundler,
			bundle.script,
			ran.stdout,
			ran.stderr
		);
	}
}

/// What `family-default.js` and `family-mixed.js` print once each of their two loads compiled
/// the full module or the default one, which their sizes tell apart.
fn family_loaded(consumer: &Path, full: bool) -> String {
	let size = |full| std::fs::metadata(family_wasm(consumer, full)).unwrap().len();
	assert_ne!(size(true), size(false), "the full and default modules' sizes differ");
	format!("ok {0},{0}\n", size(full))
}

/// A full or default module the aggregate holds, as npm installed it into `consumer`.
fn family_wasm(consumer: &Path, full: bool) -> PathBuf {
	let name = if full { "family.wasm" } else { "family.default.wasm" };
	consumer.join("node_modules/@family/family").join(name)
}

#[test]
fn default_only_item() {
	let dir = package(
		"default-only",
		&[
			(
				"Cargo.toml",
				"[workspace]\n[package]\nname='subset'\nversion='0.1.0'\nedition='2024'\n[features]\nmedia=[]\n",
			),
			(
				"src/lib.rs",
				"#[cfg(not(feature = \"media\"))]\npub const ONLY: u32 = 3;\npub fn both() {}\n",
			),
		],
	);
	let mut command = rust2_ffi();
	command.current_dir(&dir);
	run(command.args(["--api", "default.json", "--", "--no-default-features"]));
	let output = rust2_ffi()
		.current_dir(&dir)
		.args(["--out", "out", "--with-default", "default.json"])
		.output()
		.unwrap();
	failed(&output, "default-only constant");
	let err = String::from_utf8_lossy(&output.stderr);
	assert!(
		err.contains("only in the default API") && err.contains("ONLY") && err.contains("lib.rs:2"),
		"{err}"
	);
}

#[test]
fn family_imports() {
	// The lower crate's public path wins even when mux shortens it.
	let dir = package(
		"family-imports",
		&[
			("Cargo.toml", "[workspace]\nmembers=['net','mux']\n"),
			(
				"net/Cargo.toml",
				"[package]\nname='family-net'\nversion='0.1.0'\nedition='2024'\n",
			),
			(
				"mux/Cargo.toml",
				"[package]\nname='family-mux'\nversion='0.1.0'\nedition='2024'\n[dependencies]\nrenamed={package='family-net',path='../net'}\n",
			),
		],
	);
	step::write(
		&dir.join("net/src/lib.rs"),
		"pub mod path { pub struct Client(u32); impl Client { pub fn new(x: u32) -> Self { Self(x) } pub fn value(&self) -> u32 { self.0 } } } pub struct Wrapper<T>(T); pub fn wrap(c: path::Client) -> Wrapper<path::Client> { Wrapper(c) }",
	);
	step::write(
		&dir.join("mux/src/lib.rs"),
		"pub use renamed::path::Client; pub fn read(c: &Client) -> u32 { c.value() }",
	);
	let mut lower = rust2_ffi();
	lower
		.arg("--manifest-path")
		.arg(dir.join("net/Cargo.toml"))
		.arg("--out")
		.arg(dir.join("lower"));
	run(&mut lower);
	let mut upper = rust2_ffi();
	upper
		.arg("--manifest-path")
		.arg(dir.join("mux/Cargo.toml"))
		.arg("--out")
		.arg(dir.join("upper"))
		.arg("--import")
		.arg(dir.join("lower/api.json"));
	let manifest = dir.join("mux/Cargo.toml");
	let original = std::fs::read_to_string(&manifest).unwrap();
	for section in [
		None,
		Some("dev-dependencies"),
		Some("build-dependencies"),
		Some("target.'cfg(any())'.dependencies"),
	] {
		let (package, edge) = original.split_once("[dependencies]").unwrap();
		let deps = section.map(|s| format!("[{s}]{edge}")).unwrap_or_default();
		step::write(&manifest, format!("{package}{deps}"));
		let output = upper.output().unwrap();
		failed(&output, "unreachable import");
		let error = String::from_utf8_lossy(&output.stderr);
		assert!(error.contains("expected one resolved dependency"), "{error}");
	}
	step::write(
		&manifest,
		original.replace("[dependencies]", "[target.'cfg(all())'.dependencies]"),
	);
	run(&mut upper);
	let header = std::fs::read_to_string(dir.join("upper/include/family.h")).unwrap();
	assert_eq!(header.matches("family_net_path_Client_new(").count(), 1);
	assert!(header.contains("family_mux_read(const family_net_path_Client *"));
	assert!(!header.contains("family_mux_family_net"));
	// A rejected re-export must leave the facade that the old bindings depend on intact.
	let baseline = dir.join("mux/api.json");
	std::fs::copy(dir.join("upper/api.json"), &baseline).unwrap();
	let facade = dir.join("upper/family/Cargo.toml");
	let previous = std::fs::read_to_string(&facade).unwrap();
	let lock = dir.join("upper/family/Cargo.lock");
	let locked = std::fs::read(&lock).unwrap();
	step::write(&manifest, original.replace("0.1.0", "0.2.0"));
	let source = dir.join("mux/src/lib.rs");
	let before = std::fs::read_to_string(&source).unwrap();
	step::write(&source, "pub use renamed::path::Client;");
	let output = upper.output().unwrap();
	failed(&output, "removed family function");
	let error = String::from_utf8(output.stderr).unwrap();
	assert!(
		error.contains("breaks the baseline") && error.contains("read"),
		"{error}"
	);
	assert_eq!(std::fs::read_to_string(&facade).unwrap(), previous);
	assert_eq!(std::fs::read(&lock).unwrap(), locked);
	step::write(&source, before);
	run(&mut upper);
	assert!(
		std::fs::read_to_string(&facade)
			.unwrap()
			.contains("version = \"0.2.0\"")
	);
	std::fs::remove_file(baseline).unwrap();
	run(&mut upper);
	// A stale contract fails even when the upper crate's export is cached.
	let path = dir.join("lower/api.json");
	let mut abi: serde_json::Value = serde_json::from_slice(&std::fs::read(&path).unwrap()).unwrap();
	let client = abi["api"]["objects"]
		.as_array_mut()
		.unwrap()
		.iter_mut()
		.find(|o| o["path"].as_array().unwrap().last().unwrap() == "Client")
		.unwrap();
	client["methods"][0]["params"][0]["ty"]["Int"] = "U64".into();
	std::fs::write(path, serde_json::to_vec(&abi).unwrap()).unwrap();
	let output = upper.output().unwrap();
	failed(&output, "changed import");
	let error = String::from_utf8(output.stderr).unwrap();
	assert!(error.contains("--import") && error.contains("new"), "{error}");
}

/// Writes each `(path, text)` into `dir`, leaving a file that already holds its text alone,
/// so cargo finds a package written again fresh.
fn write_all(dir: &Path, files: &[(&str, &str)]) {
	for (path, text) in files {
		step::write(&dir.join(path), text);
	}
}

/// Export the package in `dir` with cargo `args`, then build its glue offline from
/// here, with the lockfile the check resolved.
fn export_and_build(dir: &Path, args: &[&str]) {
	let out = dir.join("out");
	let output = rust2_ffi()
		.arg("--manifest-path")
		.arg(dir.join("Cargo.toml"))
		.arg("--out")
		.arg(&out)
		.arg("--")
		.args(args)
		.env("CARGO_TARGET_DIR", dir.join("build"))
		.output()
		.unwrap();
	assert!(
		output.status.success(),
		"the export failed:\n{}",
		String::from_utf8_lossy(&output.stderr)
	);
	build_offline(&out, &dir.join("glue"));
}

/// Build the export in `out` offline from here, into `target`, once a fetch has brought
/// the registry crates its manifest names, such as `bytes` and `jni-sys`, as any first
/// build would: offline, the build shows it needs none of the config the check read.
fn build_offline(out: &Path, target: &Path) {
	run(cargo()
		.args(["fetch", "--quiet", "--locked", "--manifest-path"])
		.arg(out.join("Cargo.toml")));
	run(cargo()
		.args(["build", "--quiet", "--locked", "--offline", "--manifest-path"])
		.arg(out.join("Cargo.toml"))
		.arg("--target-dir")
		.arg(target)
		.env("RUSTFLAGS", "-D warnings"));
}

/// The glue of an API that passes no handle, out-parameter, or callback builds without
/// warnings in every language's module too, writing no import it leaves unused.
#[test]
fn plain() {
	let package = package("plain", &[]);
	export_and_build(&package, &[]);
	run(cargo()
		.args([
			"check",
			"--quiet",
			"--offline",
			"--features",
			"kotlin,python",
			"--manifest-path",
		])
		.arg(package.join("out").join("Cargo.toml"))
		.arg("--target-dir")
		.arg(package.join("glue"))
		.env("RUSTFLAGS", "-D warnings"));
}

/// A facade that reaches `bytes`, whose `Take` its signature names though it re-exports
/// nothing of the crate, builds with the one dependency on it the glue's own `Bytes` shares:
/// cargo refuses two under different names.
#[test]
fn reaches_bytes() {
	let package = package(
		"reaches_bytes",
		&[
			(
				"Cargo.toml",
				"[package]\nname = \"reaches_bytes\"\nversion = \"0.0.0\"\nedition = \"2024\"\n\n\
				[dependencies]\nbytes = \"1\"\n\n[workspace]\n",
			),
			(
				"src/lib.rs",
				"pub fn limited(bytes: bytes::Bytes) -> bytes::buf::Take<bytes::Bytes> {\n\tbytes::Buf::take(bytes, 2)\n}\n",
			),
		],
	);
	export_and_build(&package, &["--offline"]);
}

/// A facade whose `bytes` is a `path` dependency that only the host's API reaches: the glue
/// declares `bytes` once, from the facade's source, for every target, never also as the
/// registry's, which cargo refuses as one name from two sources.
#[test]
fn reaches_bytes_on_the_host() {
	// The registry's `bytes`, copied beside the facade to be its `path` dependency.
	let source = package("reaches_bytes_source", &[]);
	write_all(
		&source,
		&[(
			"Cargo.toml",
			"[package]\nname = \"reaches_bytes_source\"\nversion = \"0.0.0\"\nedition = \"2024\"\n\n\
			[dependencies]\nbytes = \"1\"\n\n[workspace]\n",
		)],
	);
	run(cargo()
		.args(["fetch", "--quiet", "--manifest-path"])
		.arg(source.join("Cargo.toml")));
	let metadata = run(cargo()
		.args(["metadata", "--format-version", "1", "--offline", "--manifest-path"])
		.arg(source.join("Cargo.toml")));
	let metadata: serde_json::Value = serde_json::from_slice(&metadata.stdout).unwrap();
	let registry = (metadata["packages"].as_array().unwrap().iter())
		.find(|p| p["name"] == "bytes")
		.map(|p| {
			Path::new(p["manifest_path"].as_str().unwrap())
				.parent()
				.unwrap()
				.to_path_buf()
		})
		.unwrap();
	let package = package(
		"reaches_bytes_host",
		&[
			(
				"Cargo.toml",
				"[package]\nname = \"reaches_bytes_host\"\nversion = \"0.0.0\"\nedition = \"2024\"\n\n\
				[dependencies]\nbytes = { path = \"bytes\" }\n\n[workspace]\nexclude = [\"bytes\"]\n",
			),
			(
				"src/lib.rs",
				"#[cfg(not(target_arch = \"wasm32\"))]\npub fn limited(bytes: bytes::Bytes) -> bytes::buf::Take<bytes::Bytes> {\n\tbytes::Buf::take(bytes, 2)\n}\n\n\
				pub fn both() -> u32 {\n\t1\n}\n",
			),
		],
	);
	step::mirror(&registry, &package.join("bytes"));
	let out = package.join("out");
	run(rust2_ffi()
		.arg("--manifest-path")
		.arg(package.join("Cargo.toml"))
		.arg("--out")
		.arg(&out)
		.args(["--target", WASM, "--target", host(), "--", "--offline"])
		.env("CARGO_TARGET_DIR", package.join("build")));
	let manifest = std::fs::read_to_string(out.join("Cargo.toml")).unwrap();
	let declared: Vec<&str> = manifest.lines().filter(|l| l.starts_with("bytes = ")).collect();
	assert!(
		declared.len() == 1 && declared[0].contains("path"),
		"bytes is declared once, from the facade's source:\n{manifest}"
	);
	build_offline(&out, &package.join("glue"));
}

/// A dependency the facade re-exports from, patched in for a registry dependency, is
/// patched into the glue's build too, though the dependency goes by its library's crate
/// name. So is a dependency of no platform's, which cargo resolves all the same.
#[test]
fn patched() {
	let package = package(
		"patched",
		&[
			(
				"dep/Cargo.toml",
				"[package]\nname = \"rust2-ffi-patched-dep\"\nversion = \"1.0.0\"\nedition = \"2024\"\n\n\
			[lib]\nname = \"rust2_ffi_patched_core\"\n",
			),
			("dep/src/lib.rs", "pub struct Size {\n\tpub width: u32,\n}\n"),
			(
				"inactive/Cargo.toml",
				"[package]\nname = \"rust2-ffi-patched-inactive\"\nversion = \"1.0.0\"\nedition = \"2024\"\n",
			),
			("inactive/src/lib.rs", ""),
			(
				"Cargo.toml",
				"[package]\nname = \"patched\"\nversion = \"0.0.0\"\nedition = \"2024\"\n\n\
			[dependencies]\nrust2-ffi-patched-dep = \"1\"\n\n\
			[target.'cfg(any())'.dependencies]\nrust2-ffi-patched-inactive = \"1\"\n\n\
			[patch.crates-io]\nrust2-ffi-patched-dep = { path = \"dep\" }\n\
			rust2-ffi-patched-inactive = { path = \"inactive\" }\n\n\
			[workspace]\nexclude = [\"dep\", \"inactive\"]\n",
			),
			(
				"src/lib.rs",
				"pub use rust2_ffi_patched_core::Size;\n\npub fn width(size: Size) -> u32 {\n\tsize.width\n}\n",
			),
		],
	);
	export_and_build(&package, &["--offline"]);
}

/// A commit of all of `dir`'s files.
const COMMIT: [&str; 8] = [
	"-c",
	"user.name=t",
	"-c",
	"user.email=t@t",
	"commit",
	"--quiet",
	"-am",
	"commit",
];

/// A commit's dates, fixed so a repository made again from the same files has the same
/// commits, whose checkout cargo then reuses.
const GIT_DATES: [(&str, &str); 2] = [
	("GIT_AUTHOR_DATE", "2000-01-01T00:00:00Z"),
	("GIT_COMMITTER_DATE", "2000-01-01T00:00:00Z"),
];

/// The URL of a new git repository in `dir`, whose branch `main` holds `files`.
fn repository(dir: &Path, files: &[(&str, &str)]) -> String {
	let _ = std::fs::remove_dir_all(dir);
	write_all(dir, files);
	for args in [
		&["init", "--quiet", "--initial-branch", "main"][..],
		&["add", "."],
		&COMMIT,
	] {
		run(Command::new("git").args(args).envs(GIT_DATES).current_dir(dir));
	}
	url(dir)
}

/// A dependency patched in from a git repository that holds two versions of it, the patch
/// picking one by version, is carried with the version it resolved to.
#[test]
fn git_patched() {
	let dir = scratch().join("git_patched");
	let manifest =
		|version| format!("[package]\nname = \"rust2-ffi-git-dep\"\nversion = \"{version}\"\nedition = \"2024\"\n");
	let stale = repository(
		&dir.join("stale"),
		&[("Cargo.toml", &manifest("1.0.0")), ("src/lib.rs", "")],
	);
	let fresh = repository(
		&dir.join("fresh"),
		&[
			("one/Cargo.toml", &manifest("1.0.0")),
			("one/src/lib.rs", ""),
			("two/Cargo.toml", &manifest("2.0.0")),
			("two/src/lib.rs", ""),
		],
	);
	let text = format!(
		"[package]\nname = \"git_patched\"\nversion = \"0.0.0\"\nedition = \"2024\"\n\n\
		[dependencies]\nrust2-ffi-git-dep = {{ git = \"{stale}\" }}\n\n\
		[patch.\"{stale}\"]\nrust2-ffi-git-dep = {{ git = \"{fresh}\", version = \"1\" }}\n\n\
		[workspace]\nexclude = [\"stale\", \"fresh\"]\n"
	);
	let package = package("git_patched", &[("Cargo.toml", &text)]);
	export_and_build(&package, &[]);
}

/// A dependency the facade re-exports from, which the workspace `[replace]`s by a spec
/// naming no package, is carried as
/// a `[patch]` of it, which resolves alike since a replacement keeps its version. A
/// replacement from the source it replaces is an error, since no patch can carry it.
#[test]
fn replaced() {
	let package = scratch().join("replaced");
	// A git repository the dependency names, whose default branch lacks the field the
	// package reads, named for the package so the spec names it by its URL.
	let manifest = "[package]\nname = \"rust2-ffi-replaced-dep\"\nversion = \"1.0.0\"\nedition = \"2024\"\n";
	let git = package.join("rust2-ffi-replaced-dep");
	let url = repository(
		&git,
		&[
			("Cargo.toml", manifest),
			("src/lib.rs", "pub struct Size {\n\tpub height: u32,\n}\n"),
		],
	);
	run(Command::new("git")
		.args(["checkout", "--quiet", "-b", "fixed"])
		.current_dir(&git));
	write_all(&git, &[("src/lib.rs", "pub struct Size {\n\tpub width: u32,\n}\n")]);
	run(Command::new("git").args(COMMIT).envs(GIT_DATES).current_dir(&git));
	let files = |replacement: &str| {
		write_all(
			&package,
			&[
				("dep/Cargo.toml", manifest),
				("dep/src/lib.rs", "pub struct Size {\n\tpub width: u32,\n}\n"),
				(
					"Cargo.toml",
					&format!(
						"[package]\nname = \"replaced\"\nversion = \"0.0.0\"\nedition = \"2024\"\n\n\
						[dependencies]\nrust2-ffi-replaced-dep = {{ git = \"{url}\", branch = \"main\" }}\n\n\
						[replace]\n\"{url}#1.0.0\" = {replacement}\n\n\
						[workspace]\nexclude = [\"dep\", \"rust2-ffi-replaced-dep\"]\n"
					),
				),
				(
					"src/lib.rs",
					"pub use rust2_ffi_replaced_dep::Size;\n\npub fn width(size: Size) -> u32 {\n\tsize.width\n}\n",
				),
			],
		);
	};
	files("{ path = \"dep\" }");
	export_and_build(&package, &[]);
	files(&format!("{{ git = \"{url}\", branch = \"fixed\" }}"));
	let output = census(&package.join("Cargo.toml"), &[]).output().unwrap();
	assert!(!output.status.success(), "a replacement from its own source passed");
	let stderr = String::from_utf8_lossy(&output.stderr);
	assert!(
		stderr.contains("rust2-ffi-replaced-dep 1.0.0 is replaced from its own source"),
		"{stderr}"
	);
}

/// Patches in cargo's config, which cargo reads only where the check runs, reach the glue
/// as the check resolved them: an ancestor's file through its `include`, with paths from
/// the directory holding its `.cargo`, outranking the manifest's patch of the same
/// dependency under another spelling of its source, and a `--config` value's `include`,
/// from the package's directory. Both name that source by a registry only the config
/// defines, whose index the environment overrides.
#[test]
fn config_patched() {
	let root = scratch().join("config-patched");
	let write = |path: &str, text: &str| {
		step::write(&root.join(path), text);
	};
	let dep = |dir: &str, name: &str, item: &str| {
		write(
			&format!("{dir}/Cargo.toml"),
			&format!("[package]\nname = \"{name}\"\nversion = \"1.0.0\"\nedition = \"2024\"\n"),
		);
		write(&format!("{dir}/src/lib.rs"), item);
	};
	dep(
		"pkg/dep",
		"rust2-ffi-config-dep",
		"pub struct Size {\n\tpub width: u32,\n}\n",
	);
	// What the manifest patches in, which lacks the field the package reads.
	dep(
		"pkg/stale",
		"rust2-ffi-config-dep",
		"pub struct Size {\n\tpub height: u32,\n}\n",
	);
	dep(
		"pkg/cli",
		"rust2-ffi-config-cli",
		"pub struct Margin {\n\tpub width: u32,\n}\n",
	);
	write(".cargo/config.toml", "include = [\"patch.toml\"]\n");
	write(
		".cargo/patch.toml",
		"[registries.index]\nindex = \"https://example.com/index\"\n\n\
		[patch.index]\nrust2-ffi-config-dep = { path = \"pkg/dep\" }\n",
	);
	write(
		"pkg/.cargo/cli.toml",
		"[patch.index]\nrust2-ffi-config-cli = { path = \"cli\" }\n",
	);
	write(
		"pkg/Cargo.toml",
		"[package]\nname = \"config-patched\"\nversion = \"0.0.0\"\nedition = \"2024\"\n\n\
		[dependencies]\nrust2-ffi-config-cli = \"1\"\nrust2-ffi-config-dep = \"1\"\n\n\
		[patch.'https://github.com/rust-lang/crates.io-index']\nrust2-ffi-config-dep = { path = \"stale\" }\n\n\
		[workspace]\nexclude = [\"cli\", \"dep\", \"stale\"]\n",
	);
	write(
		"pkg/src/lib.rs",
		"pub use rust2_ffi_config_cli::Margin;\npub use rust2_ffi_config_dep::Size;\n\n\
		pub fn width(size: Size, cli: Margin) -> u32 {\n\tsize.width + cli.width\n}\n",
	);
	let out = root.join("out");
	let output = rust2_ffi()
		.arg("--manifest-path")
		.arg(root.join("pkg/Cargo.toml"))
		.arg("--out")
		.arg(&out)
		.args(["--", "--offline", "--config", "include = [\".cargo/cli.toml\"]"])
		.env("CARGO_TARGET_DIR", root.join("build"))
		// What the check resolves `index` by, outranking its config.
		.env(
			"CARGO_REGISTRIES_INDEX_INDEX",
			"https://github.com/rust-lang/crates.io-index",
		)
		.output()
		.unwrap();
	assert!(
		output.status.success(),
		"the export failed:\n{}",
		String::from_utf8_lossy(&output.stderr)
	);
	// Built from here, where none of that config is read.
	build_offline(&out, &root.join("glue"));
}

/// Inspect the exported facts and the JNI methods selected from them, including
/// the failure path of a handle check and the factory for a Result.
#[test]
fn mir_effects() {
	let source = r#"
pub struct Plain(u64);
impl Plain {
    pub fn new(n: u64) -> Self { Self(n) }
    pub fn read(&self) -> u64 { self.0 }
}
pub struct Buffer(Box<u64>);
impl Buffer { pub fn new(n: u64) -> Self { Self(Box::new(n)) } }
pub struct Locked(u64);
impl Locked { pub fn new(n: u64) -> Self { Self(n) } }
impl Drop for Locked { fn drop(&mut self) { lock(); } }
pub fn lock() { static M: std::sync::Mutex<()> = std::sync::Mutex::new(()); drop(M.lock()); }
pub fn join() { std::thread::spawn(|| {}).join().unwrap(); }
pub fn callback(f: impl Fn()) { f(); }
pub fn invert(x: u64) -> u64 { !x }
pub struct Pair { pub a: u64, pub b: u64 }
pub fn pair(a: u64, b: u64) -> Pair { Pair { a, b } }
pub enum Mode { First, Second }
impl Clone for Mode { fn clone(&self) -> Self { lock(); Mode::First } }
pub fn mode() -> &'static Mode { &Mode::First }
pub fn boxed(v: Box<u64>) -> Box<u64> { v }
pub fn walk(mut x: u64) -> u64 { while x != 0 { x = x.wrapping_sub(1); } x }
pub fn result(x: u64) -> Result<u64, u64> { Ok(x) }
static COUNT: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
pub fn counted() -> u64 { COUNT.fetch_add(1, std::sync::atomic::Ordering::Relaxed) }
impl Plain {
    pub fn again(&self) -> Self { Self(self.0) }
    pub fn perhaps(&self) -> Option<Self> { Some(Self(self.0)) }
    pub fn lent(&self) -> &Name { static N: Name = Name { text: String::new() }; &N }
    pub fn sized(&self, text: &str) -> u64 { text.len() as u64 }
    pub fn listed(&self) -> [u64; 1] { [self.0] }
    pub fn kept(&self) -> Kept { Kept { plain: Self(self.0), on: true } }
    pub fn denied(&self) -> Result<(), std::fmt::Error> { Err(std::fmt::Error) }
}
pub struct Kept { pub plain: Plain, pub on: bool }
#[derive(PartialEq, Hash)]
pub struct Name { pub text: String }
impl Name { pub fn text(&self) -> &str { &self.text } }
impl Clone for Name { fn clone(&self) -> Self { lock(); Self { text: String::new() } } }
pub fn names(name: &Name) -> [&Name; 1] { [name] }
pub fn within(kept: &Kept) -> bool { kept.on }
pub fn measured(bytes: Option<&[u8]>) -> u64 { match bytes { Some(bytes) => bytes.len() as u64, None => 0 } }
pub struct Rung(pub u64);
impl PartialEq for Rung { fn eq(&self, _: &Self) -> bool { lock(); true } }
impl Eq for Rung {}
impl PartialOrd for Rung { fn partial_cmp(&self, o: &Self) -> Option<std::cmp::Ordering> { Some(self.cmp(o)) } }
impl Ord for Rung { fn cmp(&self, _: &Self) -> std::cmp::Ordering { lock(); std::cmp::Ordering::Equal } }
pub fn rungs(rungs: &std::collections::BTreeSet<Rung>) -> u64 { rungs.len() as u64 }
"#;
	for (name, allocator) in [
		("effects", ""),
		(
			"allocated",
			"#[global_allocator] static CUSTOM: std::alloc::System = std::alloc::System;",
		),
	] {
		let dir = package(name, &[("src/lib.rs", &format!("{source}\n{allocator}\n"))]);
		let out = dir.join("out");
		let mut cmd = rust2_ffi();
		cmd.arg("--manifest-path")
			.arg(dir.join("Cargo.toml"))
			.arg("--out")
			.arg(&out);
		package_exported(&mut cmd, &dir, &out);
		let json: serde_json::Value = serde_json::from_slice(&std::fs::read(out.join("api.json")).unwrap()).unwrap();
		let api = &json["api"];
		let item = |kind: &str, key: &str| {
			api[kind]
				.as_array()
				.unwrap()
				.iter()
				.find(|f| f["path"][1] == key)
				.unwrap()
		};
		assert_eq!(item("objects", "Plain")["trivial_drop"], allocator.is_empty());
		assert_eq!(item("objects", "Buffer")["trivial_drop"], allocator.is_empty());
		assert_eq!(item("objects", "Locked")["trivial_drop"], false);
		for key in ["lock", "join", "callback", "walk"] {
			assert_eq!(item("functions", key)["no_block"], false, "{key}");
		}
		assert_eq!(item("functions", "callback")["no_foreign_callback"], false);
		assert_eq!(item("functions", "walk")["no_foreign_callback"], true);
		for key in ["invert", "result"] {
			assert_eq!(item("functions", key)["no_block"], true, "{key}");
		}
		let jni = std::fs::read_to_string(out.join("src/jni/mod.rs")).unwrap();
		assert!(jni.contains("invert$fast"));
		assert!(!jni.contains("mode$fast") && !jni.contains("boxed$fast"));
		assert!(jni.contains("pair$fast"));
		// `counted` reads a static, which no loop here waits on.
		assert!(jni.contains("counted$fast"));
		assert_eq!(jni.matches("$fast").count(), 3);
		assert_eq!(api["system_allocator"], allocator.is_empty());
		// How Python makes each call, by whether it allocates: one that does keeps the GIL only
		// under the system's allocator.
		let python = std::fs::read_to_string(out.join("src/python/mod.rs")).unwrap();
		let made = |item: &str| {
			let entries = ["(", "_ref("].map(|end| format!(" fn f_{item}{end}"));
			let at = (entries.iter())
				.find_map(|entry| python.find(entry))
				.unwrap_or_else(|| panic!("no entry of {item}"));
			let region = python[at..]
				.split("py::Region::")
				.nth(1)
				.expect("each call names its region");
			region.split(' ').next().unwrap().to_string()
		};
		let allocating = match allocator {
			"" => "Bounded",
			_ => "Open",
		};
		for (item, how) in [
			("invert", "Bounded"),
			("counted", "Bounded"),
			("pair", "Bounded"),
			("result_", "Bounded"),
			// Borrows, of what outlives the call or of what its argument already owns.
			("mode", "Bounded"),
			("within", "Bounded"),
			("rungs", "Bounded"),
			("Plain_read", "Bounded"),
			("Plain_lent", "Bounded"),
			("Plain_sized", "Bounded"),
			("Name_text", "Bounded"),
			("Plain_again", allocating),
			("Plain_perhaps", allocating),
			("Plain_kept", allocating),
			("Plain_listed", allocating),
			("boxed", allocating),
			// It frees the buffer Python hands over.
			("measured", allocating),
			// A loop, which waits on nothing but has no bound.
			("walk", "Quiet"),
			// What each glue runs of the crate's: a `Display`, a `Clone`, and an `Ord`.
			("Plain_denied", "Open"),
			("names", "Open"),
			("set_Rung_as", "Open"),
			("lock", "Open"),
		] {
			assert_eq!(made(item), how, "{name}::{item}");
		}
	}
}

/// A leaf is proven against the profile the export checks, release unless its cargo args pick
/// another, and a build under another makes no leaf call. A method that runs a hook only
/// with debug assertions on is a leaf of a release check; built for dev, Python makes it as
/// any other call, releasing the GIL, which the hook's thread needs. Kept, the call would wait
/// on that thread for good, which the hook fails loud on instead. Every overflow asserts in
/// the check, so arithmetic is no leaf even in release, where a build may still check it.
#[test]
fn leaf_profile() {
	let package = package(
		"leaf_profile",
		&[
			(
				"Cargo.toml",
				"[package]\nname = \"leaf_profile\"\nversion = \"0.0.0\"\nedition = \"2024\"\n\n\
				[profile.ship]\ninherits = \"release\"\n\n\
				[profile.bench]\ndebug-assertions = true\n\n[workspace]\n",
			),
			(
				"src/lib.rs",
				"use std::sync::Mutex;\n\n\
				static HOOK: Mutex<Option<Box<dyn Fn() + Send>>> = Mutex::new(None);\n\n\
				pub fn hook(f: impl Fn() + Send + 'static) {\n\t*HOOK.lock().unwrap() = Some(Box::new(f));\n}\n\n\
				fn run_hook() {\n\
				\tlet Some(f) = HOOK.lock().unwrap().take() else {\n\t\treturn;\n\t};\n\
				\tlet (done, ran) = std::sync::mpsc::channel();\n\
				\tstd::thread::spawn(move || {\n\t\tf();\n\t\tlet _ = done.send(f);\n\t});\n\
				\tlet f = ran.recv_timeout(std::time::Duration::from_secs(30)).expect(\"the hook ran: the call kept the GIL\");\n\
				\t*HOOK.lock().unwrap() = Some(f);\n}\n\n\
				pub struct Counter {\n\tn: u64,\n}\n\n\
				impl Counter {\n\
				\tpub fn new(n: u64) -> Self {\n\t\tSelf { n }\n\t}\n\n\
				\tpub fn debugged(&self) -> u64 {\n\t\t#[cfg(debug_assertions)]\n\t\trun_hook();\n\t\tself.n\n\t}\n\n\
				\tpub fn released(&self) -> u64 {\n\t\t#[cfg(not(debug_assertions))]\n\t\trun_hook();\n\t\tself.n\n\t}\n\n\
				\tpub fn next(&self) -> u64 {\n\t\tself.n + 1\n\t}\n}\n",
			),
		],
	);
	let last = std::cell::RefCell::new(PathBuf::new());
	// Which of Counter's methods are leaves, and the profile they were proven under: its
	// `PROFILE`, and the directory a build under it alone builds in. Each set of cargo args
	// exports into a directory of its own, so each export replays while the package is
	// unchanged. A build builds the export made last.
	let exported = |cargo: &[&str]| {
		let out = package.join("outs").join(match cargo {
			[] => "default".to_string(),
			_ => cargo.concat().replace('-', ""),
		});
		let mut cmd = rust2_ffi();
		cmd.arg("--manifest-path")
			.arg(package.join("Cargo.toml"))
			.arg("--out")
			.arg(&out)
			.arg("--")
			.args(cargo)
			.env("CARGO_TARGET_DIR", package.join("build"));
		package_exported(&mut cmd, &package, &out);
		*last.borrow_mut() = out.clone();
		let api: serde_json::Value =
			serde_json::from_str(&std::fs::read_to_string(out.join("api.json")).unwrap()).unwrap();
		let api = &api["api"];
		let methods = api["objects"][0]["methods"].as_array().unwrap();
		let leaves: Vec<&str> = (methods.iter())
			.filter(|m| !m["receiver"].is_null() && m["no_block"] == true)
			.map(|m| m["path"].as_array().unwrap().last().unwrap().as_str().unwrap())
			.collect();
		let profile = &api["profiles"][host()];
		(
			leaves.join(" "),
			profile["root"].as_str().unwrap().to_string(),
			profile["dir"].as_str().map(str::to_string),
		)
	};
	let profiled =
		|leaves: &str, root: &str, dir: Option<&str>| (leaves.to_string(), root.to_string(), dir.map(str::to_string));
	// Its build of the Python extension under the profile `dir` names (`test` in `debug`), with `RUSTFLAGS`,
	// cargo's `--config`s, and the environment `with` adds, which says whether its build
	// script found the check's profile, and the Python calling a method with a hook set,
	// which times out if the call kept the GIL.
	let python = |check: &str, dir: &str, rustflags: &str, with: (&[&str], &[(&str, &str)]), name: &str| {
		let out = last.borrow().clone();
		// Apart for each check, as cargo keeps the library of whichever unit it built last.
		let target = package.join("glue").join(check);
		let (profile, dir) = match dir {
			"debug" => ("dev", "debug"),
			"test" => ("test", "debug"),
			dir => (dir, dir),
		};
		let built = run(cargo()
			.args(["build", "--locked", "--message-format=json", "--manifest-path"])
			.arg(out.join("Cargo.toml"))
			.arg("--target-dir")
			.arg(&target)
			.args(["--profile", profile, "--features", "python"])
			.args(with.0.iter().flat_map(|config| ["--config", config]))
			.envs(with.1.iter().copied())
			.env("RUSTFLAGS", format!("-D warnings {rustflags}")));
		// Beside a copy of the Python, as the export's directory holds only what it wrote,
		// which its stamp digests.
		let lib = shared("leaf_profile");
		let module = package.join("python").join(check);
		step::copy(&target.join(dir).join(&lib), &module.join(&lib));
		copy_python(&out, "leaf_profile", &module);
		let proven = proven(&built);
		let script = format!(
			"import threading\nimport leaf_profile as m\nran = []\nm.hook(lambda: ran.append(threading.get_ident()))\n\
			assert m.Counter.new(3).{name}() == 3\nassert len(ran) == 1 and ran[0] != threading.get_ident(), ran\n"
		);
		run(
			Command::new(std::env::var_os("PYTHON").unwrap_or_else(|| "python3".into()))
				.args(["-P", "-c", &script])
				.env("PYTHONPATH", &module),
		);
		proven
	};
	// `bench` sets its own debug assertions on top of `release`, in the directory they
	// share, so a release check proves no build.
	assert_eq!(exported(&[]), profiled("debugged", "release", None));
	assert!(
		!python("release", "debug", "", (&[], &[]), "debugged"),
		"a dev build ran the release check's leaves"
	);
	assert_eq!(
		exported(&["--profile", "dev"]),
		profiled("released", "debug", Some("debug"))
	);
	assert!(
		python("dev", "debug", "", (&[], &[]), "debugged"),
		"a dev build did not run the dev check's leaves"
	);
	// A build whose target cfgs, `DEBUG`, or profile variables are not the check's makes no
	// leaf call, though it builds in the same directory: its build script runs again.
	let api = last.borrow().join("api.json");
	let api: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(api).unwrap()).unwrap();
	let debug = api["api"]["profiles"][host()]["debug"].as_bool().unwrap();
	let undebugged = format!("profile.dev.debug={}", !debug);
	for (rustflags, with) in [
		("--cfg rust2_extra --check-cfg cfg(rust2_extra)", (&[][..], &[][..])),
		("", (&[undebugged.as_str()][..], &[][..])),
		(
			"",
			(
				&[][..],
				&[("CARGO_PROFILE_DEV_BUILD_OVERRIDE_DEBUG_ASSERTIONS", "true")][..],
			),
		),
	] {
		assert!(
			!python("dev", "debug", rustflags, with, "debugged"),
			"a build with {rustflags:?} and {with:?} ran the check's leaves"
		);
	}
	// `test` builds in `dev`'s directory, where the check never saw its variables apply.
	assert!(
		!python(
			"dev",
			"test",
			"",
			(&[], &[("CARGO_PROFILE_TEST_BUILD_OVERRIDE_DEBUG_ASSERTIONS", "true")]),
			"debugged"
		),
		"a test build with its own build-override debug assertions ran the dev check's leaves"
	);
	assert!(
		python("dev", "debug", "", (&[], &[]), "debugged"),
		"a dev build did not run the dev check's leaves again"
	);
	// The nightly the export ran lists `cfg`s a stable rustc keeps back, so the check also
	// records them as the nightly lists them acting as a stable release.
	let stable = stable_rustc();
	assert!(
		python(
			"dev-stable",
			"debug",
			"",
			(&[], &[("RUSTC", stable.to_str().unwrap())]),
			"debugged"
		),
		"a stable build did not run the dev check's leaves"
	);
	// Debug assertions `RUSTFLAGS` turns off, which the build script may not see, still
	// make no leaf call: `released` runs the hook, and would time out keeping the GIL.
	python(
		"dev-unasserted",
		"debug",
		"-C debug-assertions=off",
		(&[], &[]),
		"released",
	);
	assert_eq!(
		exported(&["--profile", "ship"]),
		profiled("debugged", "release", Some("ship"))
	);
	assert!(
		python("ship", "ship", "", (&[], &[]), "released"),
		"a build under the check's profile did not run its leaves"
	);
	assert!(
		!python("ship", "release", "", (&[], &[]), "released"),
		"a build under another profile of its `PROFILE` ran the check's leaves"
	);
}

/// The workspace's profiles reach the glue's build, with an override of a package the
/// library builds, but not one of a package only a test builds; an override naming no
/// package, or `*`, is an error at its line.
#[test]
fn profiled() {
	let package = package("profiled", &[]);
	let files = |spec: &str| {
		write_all(
			&package,
			&[
				(
					"Cargo.toml",
					&format!(
						"[package]\nname = \"profiled\"\nversion = \"0.0.0\"\nedition = \"2024\"\n\n\
						[profile.dev]\nopt-level = 1\n\n\
						[profile.dev.package.\"{spec}\"]\nopt-level = 2\n\n\
						[profile.dev.package.rust2-ffi-profiled-dev]\nopt-level = 3\n\n\
						[dev-dependencies]\nrust2-ffi-profiled-dev = {{ path = \"dev\" }}\n\n\
						[workspace]\nexclude = [\"dev\"]\n"
					),
				),
				("src/lib.rs", "pub fn one() -> u32 {\n\t1\n}\n"),
				(
					"dev/Cargo.toml",
					"[package]\nname = \"rust2-ffi-profiled-dev\"\nversion = \"0.0.0\"\nedition = \"2024\"\n",
				),
				("dev/src/lib.rs", ""),
			],
		);
	};
	files("profiled");
	export_and_build(&package, &[]);
	let manifest = std::fs::read_to_string(package.join("out/Cargo.toml")).unwrap();
	let glue: toml::Table = toml::from_str(&manifest).unwrap();
	assert_eq!(
		glue["profile"]["dev"]["package"]["profiled"]["opt-level"].as_integer(),
		Some(2),
		"{manifest}"
	);
	assert_eq!(
		glue["profile"]["dev"]["package"]["profiled-ffi"]["opt-level"].as_integer(),
		Some(2),
		"{manifest}"
	);
	assert!(!manifest.contains("rust2-ffi-profiled-dev"), "{manifest}");
	files("missing");
	let output = census(&package.join("Cargo.toml"), &[]).output().unwrap();
	assert!(!output.status.success(), "an override of no package passed");
	let stderr = String::from_utf8_lossy(&output.stderr);
	assert!(
		stderr.contains("Cargo.toml:9: `profile.dev.package.missing` names no package the workspace resolves"),
		"{stderr}"
	);
	files("*");
	let output = census(&package.join("Cargo.toml"), &[]).output().unwrap();
	assert!(!output.status.success(), "a wildcard override passed");
	let stderr = String::from_utf8_lossy(&output.stderr);
	assert!(
		stderr.contains("Cargo.toml:9: `profile.dev.package.\"*\"` would reach"),
		"{stderr}"
	);
}

/// A loop's element is typed among the locals in scope at the loop, not those its body
/// binds over them, as Rust evaluates it before the body runs.
#[test]
fn transcript_loop_scope() {
	let lock = api_export().join("api.json");
	let source = scratch().join("api").join("loop-scope.rs");
	std::fs::write(
		&source,
		"fn main() { let x = 1u8; for n in [x] { match api::divide(7, 2) { \
		 Ok((x, _)) => println!(\"{n} {x}\"), Err(e) => println!(\"{e}\") } } }",
	)
	.unwrap();
	let t = transcript::Transcript::load(&lock, &source);
	let Some(transcript::Step::Match { ok, .. }) = t.steps.last() else {
		panic!("the loop's body matches last")
	};
	let Some(transcript::Step::Print(pieces)) = ok.steps.last() else {
		panic!("the arm prints")
	};
	let names: Vec<&str> = (pieces.iter())
		.filter_map(|p| match p {
			transcript::Piece::Value(
				transcript::Expr {
					kind: transcript::Kind::Var(name),
					..
				},
				_,
			) => Some(name.as_str()),
			_ => None,
		})
		.collect();
	assert_eq!(names, ["x", "x2"]);

	// An element naming the loop's own binding, and a constant naming a later one, resolve
	// as Rust resolves them when an overload is picked.
	std::fs::write(
		&source,
		"const A: u64 = B; const B: u64 = 1; \
		 fn main() { let x = 1u64; for x in [x] { println!(\"{}\", api::same_u64(x)); } println!(\"{}\", api::same_u64(A)); }",
	)
	.unwrap();
	transcript::Transcript::load(&lock, &source);
}

/// What no binding's script could say as Rust does fails to parse, naming its line.
#[test]
fn transcript_refusals() {
	let lock = api_export().join("api.json");
	let source = scratch().join("api").join("refusals.rs");
	// A function `transcript.rs` defines, as each language's hook.
	let hooks = "fn set(n: &mut u32) -> u32 { *n = 1; 1 } fn gap(a: u32, b: u32) -> u32 { b - a }";
	for (body, refusal) in [
		(
			"let mut n = 0u32; println!(\"{}\", api::reach(n, (), set(&mut n)));",
			"one changes n, which another reads",
		),
		(
			"let t = api::Tally::new(); let x: u32 = gap(t.bump(), t.bump()); println!(\"{x}\");",
			"two have an effect",
		),
		(
			"let n = 7u32; api::each(1, |_| { drop(n); });",
			"a drop in a closure of n",
		),
		(
			"let t = api::Token::new(7); for item in [t] { println!(\"inside\"); }",
			"which holds a handle",
		),
		(
			"let mut pair = (api::Score::of(2), 1u8); let n = pair.0.take(); println!(\"{n}\");",
			"a value's &mut self method on anything but a local",
		),
		(
			"let x: Option<Option<Option<u32>>> = None; println!(\"{}\", x.is_none());",
			"an option of an option of an option",
		),
		(
			"let x: Option<Box<Option<Option<u32>>>> = None; println!(\"{}\", x.is_some());",
			"an option of an option of an option",
		),
		(
			"let x: Option<Option<()>> = Some(None); println!(\"{}\", x.is_none());",
			"an option of an option of an option or of ()",
		),
		(
			"for mut n in [7u32] { set(&mut n); println!(\"{n}\"); }",
			"a for loop binding a mutable name",
		),
		("let n = 7i32; println!(\"{n:x}\");", "hex of Int(I32)"),
		(
			"let x: Option<u32> = Some(1); println!(\"{}\", x.map_or(0u32, |_| 7));",
			"a map_or closure's parameter other than a name",
		),
		("{ let x = 1u8; println!(\"{x}\"); }", "a block of its own"),
		(
			"for n in [1u8] { let x = n; println!(\"{x}\"); }",
			"a let in a for loop's body",
		),
		("let api_ = 1u8; println!(\"{api_}\");", "a local named other than"),
		(
			"let n: usize = usize::MAX - 1; println!(\"{n}\");",
			"a pointer-sized value past 32 bits",
		),
		(
			"let mut s = api::Score::of(2); println!(\"{} {}\", s.take(), s.count());",
			"a value's &mut self method",
		),
		(
			"let mut s = api::Score::of(2); println!(\"{} {}\", api::Score::take(&mut s), s.count());",
			"a value's &mut self method",
		),
		(
			"println!(\"{}\", api::same_u64(usize::MAX as u64));",
			"a pointer-sized value past 32 bits",
		),
		(
			"match api::divide(7, 2) { Ok(_) if true => println!(\"a\"), Ok(_) => println!(\"b\"), Err(_) => println!(\"c\") }",
			"an arm other than Ok, Err, Some, or None",
		),
		(
			"match api::divide(7, 2) { Ok(_) => println!(\"a\"), Ok(_) => println!(\"b\"), Err(_) => println!(\"c\") }",
			"a second Ok arm",
		),
		(
			"let mut s = api::Score::of(2); let t = api::Score::of(3); \
			 for n in [s, s] { s.add(t); println!(\"{}\", n.count()); }",
			"an element reading a local its body changes",
		),
		(
			"let t = api::Tally::new(); println!(\"{}\", api::reach(t.bump(), (), t.bump()));",
			"two have an effect",
		),
		(
			"let mut n = 0u32; println!(\"{}\", api::reach(n, (), api::each(1, |_| { api::Clash::listed(vec![7], &mut n); })));",
			"one changes n, which another reads",
		),
		(
			"let mut p = api::Packaged { api: 2 }; \
			 for n in [p, p] { api::Clash::listed(vec![7], &mut p.api); println!(\"{}\", n.api); }",
			"an element reading a local its body changes",
		),
	] {
		std::fs::write(&source, format!("{hooks} fn main() {{ {body} }}")).unwrap();
		let panic = step::caught(|| transcript::Transcript::load(&lock, &source))
			.err()
			.unwrap_or_else(|| panic!("{body} parsed"));
		let message = panic.downcast_ref::<String>().unwrap();
		assert!(
			message.starts_with("transcript.rs:1:") && message.contains(refusal),
			"{body}: {message}"
		);
	}
}
