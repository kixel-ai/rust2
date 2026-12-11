//! The api fixture is exported, built as a static library, and driven from C by
//! `tests/api.c`, from C++ by `tests/api.cpp`, from Kotlin by `tests/api.kt` on the JVM
//! and, shrunk by R8, on Android, from Python by `tests/api.py`, from Swift by
//! `tests/api.swift`, from Go by `tests/api.go`, and from Dart by `tests/api.dart`, whose
//! transcripts must match the fixture's own script run natively.
//! The reject fixture's export must fail at each item it cannot export, and generated
//! type shapes round-trip in every language ([`shapes`]).

#[path = "fixtures/corpus.rs"]
mod corpus;
#[path = "fixtures/protocol.rs"]
mod protocol;
#[path = "fixtures/shapes.rs"]
mod shapes;
#[path = "fixtures/step.rs"]
mod step;
#[path = "fixtures/transcript/mod.rs"]
mod transcript;

use std::collections::{BTreeMap, BTreeSet};
use std::env::consts::EXE_SUFFIX;
use std::ffi::OsString;
use std::fmt::Write as _;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};
use std::sync::OnceLock;

use step::Step;

fn manifest_dir() -> PathBuf {
	PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

/// The nightly workspace's root, whose toolchain the fixtures share.
fn workspace_dir() -> PathBuf {
	manifest_dir().parent().unwrap().to_path_buf()
}

/// The fixtures' own workspace, where cargo resolves a fixture by its package's name.
fn fixtures_dir() -> PathBuf {
	manifest_dir().join("fixtures")
}

/// Where the api fixture's examples build when run natively, apart from the nightly
/// workspace's target.
fn examples_dir() -> PathBuf {
	scratch().join("api").join("examples")
}

/// The tests' scratch, apart from every other driver's in the workspace's shared target.
fn scratch() -> PathBuf {
	let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(env!("CARGO_PKG_NAME"));
	std::fs::create_dir_all(&dir).unwrap();
	dir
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
		step::once(&ADDED, "go-target", || {
			run(Command::new("rustup")
				.args(["target", "add", target])
				.current_dir(workspace_dir()));
		});
	}
	target
}

/// The static library Go links of the glue crate `lib` in the export `out`: `host`'s,
/// unless [`go_target`] is another, built then into `glue` with no binding's feature, as Go
/// needs only the C ABI.
fn go_staticlib(out: &Path, glue: &Path, lib: &str, host_lib: PathBuf) -> PathBuf {
	if go_target() == host() {
		return host_lib;
	}
	run(cargo()
		.args(["build", "--quiet", "--locked", "--manifest-path"])
		.arg(out.join("Cargo.toml"))
		.arg("--target-dir")
		.arg(glue)
		.args(["--target", go_target()])
		.env("RUSTFLAGS", "-D warnings"));
	glue.join(go_target()).join("debug").join(format!("lib{lib}.a"))
}

/// Cargo, on a `PATH` without what changes each run, as a Cargo shim's session does: build
/// scripts that read `PATH`, such as pyo3's, would otherwise run again each time, and
/// rebuild the glue.
fn cargo() -> Command {
	let mut cmd = Command::new(std::env::var_os("CARGO").unwrap_or_else(|| "cargo".into()));
	cmd.env("PATH", step::path())
		.env_remove("RUSTC_WORKSPACE_WRAPPER")
		.env_remove("CARGO_BUILD_WARNINGS");
	cmd
}

/// The exporter, whose check inherits the test run's cache session. The glue builds with
/// this checkout's runtime, not the `rust2-std` crates.io holds.
fn rust2_ffi() -> Command {
	let mut cmd = Command::new(env!("CARGO_BIN_EXE_rust2-ffi"));
	cmd.env("RUST2_STD", manifest_dir().join("runtime").join("std"));
	cmd
}

/// The shared library a crate of the lib `name` builds.
fn shared(name: &str) -> String {
	match (cfg!(windows), cfg!(target_os = "macos")) {
		(true, _) => format!("{name}.dll"),
		(_, true) => format!("lib{name}.dylib"),
		_ => format!("lib{name}.so"),
	}
}

/// What `output` printed, its lines ended as native Rust ends them: the JVM and Dart end
/// them with `\r\n` on Windows.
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

fn output(cmd: &mut Command) -> Output {
	cmd.output().unwrap_or_else(|err| panic!("running {cmd:?}: {err}"))
}

/// Asserts `cmd` succeeded, printing what it printed if not.
fn check(cmd: &Command, output: &Output) {
	assert!(
		output.status.success(),
		"{cmd:?} failed with {}:\n{}{}",
		output.status,
		String::from_utf8_lossy(&output.stdout),
		String::from_utf8_lossy(&output.stderr)
	);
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
	let mut reads: Vec<PathBuf> = (std::fs::read_dir(fixtures_dir()).unwrap())
		.map(|entry| entry.unwrap().path())
		.filter(|path| !path.ends_with("target"))
		.collect();
	reads.push(workspace_dir().join("rust-toolchain.toml"));
	reads.extend(cargo_config(&fixtures_dir()));
	reads.extend(out.ancestors().skip(1).map(|dir| dir.join("go.mod")));
	reads.extend(inputs.iter().map(|input| input.to_path_buf()));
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

/// The api fixture, exported and built once for each language's test.
#[derive(serde::Serialize, serde::Deserialize)]
struct Api {
	/// The export.
	out: PathBuf,
	/// The export's Python beside the CPython extension it loads.
	python: PathBuf,
	/// Where cargo built the static library and the shared one Kotlin and Dart load.
	lib: PathBuf,
	/// What a program linking the static library links besides, as rustc prints it.
	native: Vec<String>,
	/// The fixture's script, run natively.
	transcript: String,
	/// `within` over futures of several outputs, run natively, which each binding's
	/// `payloads` case prints too, some without the `drop` lines.
	payloads: String,
	/// Each function taking a future of a concrete output over futures of that output, run
	/// natively, which each binding's `outputs` case prints too.
	outputs: String,
}

impl Api {
	fn staticlib(&self) -> PathBuf {
		self.lib.join(match cfg!(target_env = "msvc") {
			true => "api.lib",
			false => "libapi.a",
		})
	}

	/// The static library Go links, as [`go_staticlib`] builds it.
	fn go_staticlib(&self) -> PathBuf {
		go_staticlib(
			&self.out,
			&scratch().join("api").join("glue-go"),
			"api",
			self.staticlib(),
		)
	}
}

/// The fixture's script as data, typed against the export's API, which each language's
/// test generates its own differential script from.
fn transcript() -> &'static transcript::Transcript {
	static TRANSCRIPT: OnceLock<transcript::Transcript> = OnceLock::new();
	TRANSCRIPT.get_or_init(|| {
		transcript::Transcript::load(
			&api().out.join("api.json"),
			&manifest_dir().join("fixtures/api/examples/transcript.rs"),
		)
	})
}

/// The api fixture's checks as the release builder takes them, into `RUST2_TRANSCRIPTS`: a
/// directory each, `python`, `cpp`, `web`, `dart`, `go`, and `swift`, holding the test as
/// `check.<ext>` beside its generated script. Only the export runs, not `api`'s builds.
#[test]
#[ignore = "writes outside the target: just ffi transcripts <dir>"]
fn transcripts() {
	let dir = PathBuf::from(std::env::var_os("RUST2_TRANSCRIPTS").expect("RUST2_TRANSCRIPTS names the directory"));
	let out = scratch().join("transcripts").join("out");
	// The export `api` makes, so each script is the one its test runs.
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
		("dart", "api.dart", "transcript.dart", transcript::dart::emit(&t)),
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

/// The api fixture's surface files, `surface/api`, each binding's API as its language
/// renders it, match the export its tests make, or with `UPDATE_EXPECT` are written from it.
/// They are x86_64 Linux's, whose targets they name: another host exports for it by name.
#[test]
fn api_surface() {
	const LINUX: &str = "x86_64-unknown-linux-gnu";
	let out = match host() {
		LINUX => api().out.clone(),
		_ => {
			let out = scratch().join("api-surface").join("out");
			export("api", &out, &[LINUX, WEB], &API_CARGO);
			out
		}
	};
	let check = std::env::var_os("UPDATE_EXPECT").is_none().then_some("--check");
	run(Command::new("python3")
		.arg("-I")
		.arg(manifest_dir().join("surface").join("surface.py"))
		.args(check)
		.arg("--std")
		.arg(std_web().parent().unwrap())
		.arg(&out)
		.arg(manifest_dir().join("surface").join("api")));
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

fn api() -> &'static Api {
	static API: OnceLock<Api> = OnceLock::new();
	step::once(&API, "api", || {
		let out = scratch().join("api").join("out");
		let features = ["--features", "doubled"];
		// One binding for the host and wasm32, which the web binding runs.
		export("api", &out, &binding_targets(), &API_CARGO);
		let target = scratch().join("api").join("glue");
		let build = |target: &Path, feature: &str| {
			run(cargo()
				.arg("build")
				.arg("--quiet")
				.arg("--locked")
				.arg("--manifest-path")
				.arg(out.join("Cargo.toml"))
				.arg("--target-dir")
				.arg(target)
				.args(["--features", feature])
				// Glue the exporter writes builds without warnings.
				.env("RUSTFLAGS", "-D warnings --print=native-static-libs"))
		};
		// The CPython extension's symbols would leave the C programs' links undefined, so
		// it builds apart, before the library they link, and is copied beside the Python.
		// Each build has its own target directory, since cargo keeps one fingerprint of a
		// package across its features, and each build would make the other's stale.
		let python = scratch().join("api").join("glue-python");
		build(&python, "python");
		assert_only_entries(
			&python.join("debug").join(PYTHON_LIB),
			&["PyInit__api", "PyModExport__api"],
		);
		// Beside a copy of the binding, as the export's directory holds only what it wrote,
		// which its step finds as it left it.
		let python_dir = scratch().join("api").join("python");
		step::copy(&python.join("debug").join(PYTHON_LIB), &python_dir.join(PYTHON_LIB));
		copy_python(&out, "api", &python_dir);
		// The shared library Kotlin and Dart load.
		let built = build(&target, "kotlin,dart");
		let native = native_libs(&built);
		let example = |name: &str| {
			let ran = run(cargo()
				.args([
					"run",
					"--quiet",
					"--locked",
					"--package",
					"api-fixture",
					"--example",
					name,
					"--target-dir",
				])
				.arg(examples_dir())
				.args(features)
				.current_dir(fixtures_dir()));
			String::from_utf8_lossy(&ran.stdout).into_owned()
		};
		Api {
			out,
			python: python_dir,
			lib: target.join("debug"),
			native,
			transcript: example("transcript"),
			payloads: example("payloads"),
			outputs: example("outputs"),
		}
	})
}

/// What a use of a handle lent from another's value prints once that value was borrowed
/// exclusively, after `$what`, the function called as its binding names it.
macro_rules! outlived {
	($what:literal) => {
		concat!(
			$what,
			": a handle lent from another is invalid, as the other was borrowed exclusively, moved out, or freed since: get it from the other again"
		)
	};
}

/// The directory of the C script generated from the transcript, which `tests/api.c`
/// includes.
fn c_transcript() -> PathBuf {
	let header = std::fs::read_to_string(api().out.join("include").join("api.h")).unwrap();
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
fn api_c_exe(api: &Api) -> PathBuf {
	let exe = scratch().join("api").join(format!("api-test{EXE_SUFFIX}"));
	let tests = manifest_dir().join("tests");
	let src = tests.join("api.c");
	let thread = tests.join("thread.h");
	let include = api.out.join("include");
	let script = c_transcript();
	Step {
		stamp: &step::stamp(&exe),
		reads: &[&src, &thread, &include, &script, &api.staticlib()],
		writes: &[&exe],
	}
	.run(
		cc().args(["-std=c11", "-pedantic", "-Wall", "-Wextra", "-Werror", "-g", "-I"])
			.arg(&include)
			.arg("-I")
			.arg(&script)
			.arg(&src)
			.arg(api.staticlib())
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
	let api = api();
	let listed = std::fs::read_to_string(api.out.join("exports.txt")).unwrap();
	let mangle = if cfg!(target_os = "macos") { "_" } else { "" };
	let mut want: Vec<String> = (listed.lines())
		.filter(|line| !line.starts_with('#'))
		.filter_map(|line| {
			let mut words = line.split(' ');
			let name = words.next().unwrap();
			let features: Vec<&str> = words.collect();
			let built = features.is_empty() || features.iter().any(|f| ["kotlin", "dart"].contains(f));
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
	let api = api();
	let exe = api_c_exe(api);
	let c = native_case(&exe, None, true);
	assert_eq!(
		String::from_utf8_lossy(&c.stdout),
		api.transcript,
		"the C transcript differs from the native one"
	);
	header_wasm32(api);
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
		api.outputs,
		"the C outputs differ from the native ones"
	);

	// Each broken contract aborts, naming the function and what broke.
	for (case, message) in [
		("moved", "api_Counter_get: a handle's value was moved out"),
		("borrowed", "api_Channel_clear: a handle is already borrowed"),
		("utf8", "api_greet: a string is not UTF-8"),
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
			"api_Counter_into_label: a handle a call lent is borrowed exclusively or moved out",
		),
		("null", "api_Registry_edit: a function is null"),
		("returned", "api_made: a returned buffer is not one buf_copy made"),
		("reader", "api_tail: a reader's function is null"),
		("outlived", outlived!("api_Meter_count")),
		(
			"lent shared",
			"api_Meter_reset: a handle a call lent is borrowed exclusively or moved out",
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
		("unset", "api_widened_start: a future's ready poll set no output"),
		("set twice", "api_u32_slot_set: a future's slot is set twice"),
		(
			"pending set",
			"api_widened_start: a future's pending poll set an output",
		),
		("null slot", "api_u32_slot_set: a future's slot is null"),
	] {
		let output = native_case(&exe, Some(case), false);
		failed(&output, case);
		let stderr = String::from_utf8_lossy(&output.stderr);
		assert!(stderr.contains(message), "{case} printed {stderr}");
	}
}

/// The header compiled for wasm32, its other target, which tests/api.c cannot reach: it
/// defines wasm32's constants and no 64-bit target's, by conditions `-Wundef` finds clean.
/// Through the dev shell's Clang 23, `RUST2_CLANG`, which Linux, where the merge gate runs,
/// requires; a platform's own may have no wasm32 backend.
fn header_wasm32(api: &Api) {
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
		_Static_assert(API_WASM_PAGE == 65536, \"wasm32 has API_WASM_PAGE\");\n",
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
	let api = api();
	protocol_c(api, dir, &[], &api.staticlib(), &api.native)
}

/// `tests/protocol.c` built in `dir` against `lib`, with `flags` to the compiler.
fn protocol_c(api: &Api, dir: &Path, flags: &[&str], lib: &Path, native: &[String]) -> PathBuf {
	std::fs::create_dir_all(dir).unwrap();
	let exe = dir.join(format!("protocol{EXE_SUFFIX}"));
	let mut compiler = if flags.is_empty() { cc() } else { Command::new("clang") };
	let tests = manifest_dir().join("tests");
	let src = tests.join("protocol.c");
	let thread = tests.join("thread.h");
	let include = api.out.join("include");
	Step {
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
	let api = api();
	let dir = scratch().join("api").join("go-checked");
	let module = dir.join("module");
	go_layout(
		api,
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
		api.transcript,
		"the Go transcript under the race detector and cgocheck2 differs from the native one"
	);
	for case in ["futures", "owned", "closed", "bytes", "closures", "checks", "payloads"] {
		run(Command::new(&exe).arg(case).envs(env));
	}
}

/// The C and C++ scripts under Valgrind's memcheck, against the library as the gate builds
/// it: uninstrumented, so it also sees what a sanitizer's own build of std would hide, such
/// as a read of memory nothing wrote. A definite or indirect leak fails the run too.
#[test]
#[ignore = "needs Valgrind: just ffi sanitize"]
fn api_valgrind() {
	let api = api();
	let c = api_c_exe(api);
	let cpp = scratch().join("api").join(format!("api-c++17{EXE_SUFFIX}"));
	let link = Link {
		generated: Some(cpp_transcript()),
		..api.link()
	};
	cxx(&link, 17, true, &manifest_dir().join("tests").join("api.cpp"), &cpp);
	for (exe, cases) in [
		(&c, &["statuses", "threads", "outputs"][..]),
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
					api.transcript,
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
	let api = api();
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
		.arg("--manifest-path")
		.arg(api.out.join("Cargo.toml"))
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
	let api = api();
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
			"-std=c++17",
			"api.cpp",
			&["futures", "lifetimes", "checks", "outputs"][..],
		),
	] {
		let exe = dir.join(src.replace('.', "-"));
		run(Command::new(compiler)
			.args([std, "-g", "-Wall", "-Wextra", "-Werror"])
			.args(sanitize)
			.arg("-I")
			.arg(api.out.join("include"))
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
			api.transcript,
			"{src} under {sanitizer} differs from the native transcript"
		);
		for arg in args {
			run(Command::new(&exe).arg(arg).envs(SANITIZER_ENV));
		}
	}
	// The protocol scripts, whose steps on two threads free and drop what the other made.
	let exe = protocol_c(api, &dir.join("protocol"), sanitize, &lib, &native);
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
	let api = api();
	let copy = scratch().join("api").join("miri");
	let _ = std::fs::remove_dir_all(&copy);
	std::fs::create_dir_all(copy.join("src")).unwrap();
	for file in ["Cargo.toml", "Cargo.lock", "build.rs"] {
		std::fs::copy(api.out.join(file), copy.join(file)).unwrap();
	}
	std::fs::copy(api.out.join("src").join("lib.rs"), copy.join("src").join("lib.rs")).unwrap();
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

/// The C++ header at each standard, with exceptions and RTTI on and off between them,
/// runs the same script, then checks its futures' semantics and who owns each handle.
#[test]
fn api_cpp() {
	let api = api();
	let link = Link {
		generated: Some(cpp_transcript()),
		..api.link()
	};
	// Each build below is its own, so they run beside each other.
	let mut jobs: Vec<Box<dyn FnOnce() + Send + '_>> = Vec::new();
	for (standard, plain) in [(17, true), (20, false), (23, true)] {
		let link = &link;
		jobs.push(Box::new(move || cpp_standard(api, link, standard, plain)));
	}

	if !cfg!(target_env = "msvc") {
		jobs.extend(cpp_strict(&link));
	}

	// Each crate's header builds alone, needing only the headers it includes.
	let headers = std::fs::read_dir(api.out.join("include").join("api")).unwrap();
	let mut headers: Vec<String> = headers
		.map(|entry| entry.unwrap().file_name().into_string().unwrap())
		.collect();
	headers.sort();
	assert!(headers.len() > 2, "the api fixture has a header per crate: {headers:?}");
	for header in headers {
		jobs.push(Box::new(move || {
			let src = scratch().join("api").join(format!("alone-{header}.cpp"));
			step::write(&src, format!("#include \"api/{header}\"\nint main() {{}}\n"));
			let exe = scratch().join("api").join(format!("alone-{header}{EXE_SUFFIX}"));
			cxx(&api.link(), 17, true, &src, &exe);
		}));
	}

	jobs.push(Box::new(|| cpp_contract(api)));
	step::parallel(jobs);
}

/// Two exports in one translation unit share rust2-std: each header includes its own copy of
/// `rust2/std.h` and `rust2/std.hpp`, the same files, so each type is declared once and
/// C++'s `api::buf` is `edge::buf`, which one export returns and the other takes. Their Dart
/// in one program shares rust2-std's package: importing both, each type they share names one
/// declaration, which the program names unqualified with no ambiguity. The program compiles
/// calls of edge's items named as the binding's import prefixes, by the names they had before
/// the prefixes took a `$`, though it runs none: edge's library is not built.
#[test]
fn two_exports_share_std() {
	let api = api();
	let out = scratch().join("edge").join("std");
	export("edge", &out, &[], &[]);
	let src = out.join("both.cpp");
	step::write(
		&src,
		"#include \"api.hpp\"\n#include \"edge.hpp\"\n\n#include <type_traits>\n\n\
		static_assert(std::is_same_v<api::buf, edge::buf>, \"one rs::buf\");\n\
		static_assert(std::is_same_v<api::duration, ::std_duration>, \"one std_duration\");\n\
		static_assert(api::detail::thread::drains != edge::detail::thread::drains, \"each drains its own threads\");\n",
	);
	let link = Link {
		generated: Some(out.join("include")),
		..api.link()
	};
	run(&mut cxx_command(&link, 17, true, &src, &out.join("both.o"), false));

	let dir = out.join("program");
	let main = dir.join("main.dart");
	step::write(
		&main,
		"import 'dart:typed_data';\n\nimport 'package:api/api.dart';\nimport 'package:edge/edge.dart';\n\n\
		void main() {\n  final Object shared = [U64.max, RustDuration.zero, PathBuf('a'), Mut(0), const Cancelled(), SeekFrom.end];\n  \
		final Waker? waker = null;\n  Cancelable<int>? call;\n  print('$shared $waker $call');\n}\n\n\
		List<Object> prefixed() {\n  \
		final p = Prefixed(ffi: 1, typed: Uint8List.fromList([2]), convert: 'c', std_: RustDuration.from(const Duration(seconds: 1)));\n  \
		return [p.dasync(p.std_), p.isolate(Uint8List.fromList([3]), 'd', 4), ffi_(Uint8List.fromList([5]), p.convert), std_(p.std_)];\n}\n",
	);
	let exe = dart_compile(
		"api",
		&dir,
		&api.out.join("dart/lib"),
		&api.lib.join(PYTHON_LIB),
		&main,
		&[("edge", &out.join("dart/lib"))],
	);
	let output = run(&mut dart_run(&exe, &[]));
	assert_eq!(
		printed(&output),
		"[-1, 0.000000000s, a, Instance of 'Mut<int>', Cancelled, SeekFrom.end] null null\n"
	);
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
		.arg(manifest_dir().join("runtime"))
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

/// Two exports' Swift modules in one program share rust2-std's: each imports and re-exports
/// `Rust2Std`, so `Api.Bytes` is `Edge.Bytes`, and each header's `rust2/std.h` is the one in
/// std.h's clang module, `CRust2Std`, as SwiftPM's search path for the std package finds it.
#[test]
fn two_exports_share_std_swift() {
	let api = api();
	let SwiftApi { swiftmodule, .. } = swift_api(api);
	let out = scratch().join("edge").join("std-swift");
	export("edge", &out, &[], &[]);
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
	let std_include = api.out.join("include");
	run(swiftc(&module, 13)
		.args(["-swift-version", "6", "-parse-as-library", "-module-name", "Edge", "-I"])
		.arg(std_include.join("rust2"))
		.arg("-Xcc")
		.arg(format!("-I{}", std_include.display()))
		.args(["-emit-module", "-emit-module-path"])
		.arg(dir.join("Edge.swiftmodule"))
		.arg(module.join("edge.swift")));
	let main = dir.join("main.swift");
	step::write(
		&main,
		"import Api\nimport Edge\n\nlet bytes: Edge.Bytes = Api.Bytes([1, 2, 3])\nlet duration: Api.RustDuration = Edge.RustDuration.seconds(1)\n",
	);
	run(swiftc(&api.out.join("swift"), 13)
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
#[test]
fn two_exports_share_kotlin_std() {
	let api = api();
	let twin = package(
		"twin",
		&[(
			"src/lib.rs",
			"/// The bytes given, returned.\npub fn echo(bytes: Vec<u8>) -> Vec<u8> {\n\tbytes\n}\n\n\
			/// `len` bytes of `byte`.\npub fn fill(byte: u8, len: u32) -> Vec<u8> {\n\tvec![byte; len as usize]\n}\n",
		)],
	);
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
	assert_eq!(
		std(&api.out),
		std(&out),
		"the two exports write other rust2.std packages"
	);
	let dir = scratch().join("twin").join("kotlin");
	let main = dir.join("main.kt");
	step::write(&main, TWIN_KOTLIN);
	let classes = dir.join("classes");
	let jar = PathBuf::from(coroutines());
	// The api export's every part and its copy of the package, the one an app holds.
	let sources = [api.out.join("kotlin"), out.join("kotlin").join("twin.kt"), main.clone()];
	let reads: Vec<&Path> = sources.iter().map(PathBuf::as_path).chain([jar.as_path()]).collect();
	Step {
		stamp: &step::stamp(&classes),
		reads: &reads,
		writes: &[&classes],
	}
	.run(
		kotlin_tool("kotlinc")
			.args(["-Werror", "-cp"])
			.arg(&jar)
			.args(&sources)
			.arg("-d")
			.arg(&classes),
	);
	let libs = std::env::join_paths([api.lib.as_path(), &glue.join("debug")]).unwrap();
	run(kotlin_run()
		.arg("-J-Xcheck:jni")
		.arg(format!("-Djava.library.path={}", libs.to_string_lossy()))
		.arg("-cp")
		.arg(std::env::join_paths([classes.as_path(), &jar]).unwrap())
		.arg("MainKt"));
}

/// [`two_exports_share_kotlin_std`]'s program.
const TWIN_KOTLIN: &str = r#"@file:OptIn(rust2.std.RuntimeApi::class)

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

/// `tests/api.cpp` at C++`standard`, with exceptions and RTTI off if `plain`: its transcript
/// matches the native one, and each broken contract aborts with its message.
fn cpp_standard(api: &Api, link: &Link, standard: u8, plain: bool) {
	let exe = scratch().join("api").join(format!("api-c++{standard}{EXE_SUFFIX}"));
	cxx(
		link,
		standard,
		plain,
		&manifest_dir().join("tests").join("api.cpp"),
		&exe,
	);
	let cpp = native_case(&exe, None, true);
	assert_eq!(
		String::from_utf8_lossy(&cpp.stdout),
		api.transcript,
		"the C++{standard} transcript differs from the native one"
	);
	native_case(&exe, Some("futures"), true);
	let outputs = native_case(&exe, Some("outputs"), true);
	assert_eq!(
		printed(&outputs),
		api.outputs,
		"the C++{standard} outputs differ from the native ones"
	);
	// Without exceptions, it prints all but what an input's exception reaches, which ends it.
	let payloads = native_case(&exe, Some("payloads"), true);
	let payloads = String::from_utf8_lossy(&payloads.stdout);
	match plain {
		true => assert!(
			api.payloads.starts_with(&*payloads) && api.payloads[payloads.len()..].starts_with("drop failed\n"),
			"the C++{standard} payloads differ from the native ones:\n{payloads}"
		),
		false => assert_eq!(
			payloads, api.payloads,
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
		("moved from", "api_Counter_get: a handle is null"),
		("shared moved from", "api_Gauge_into_level: a handle is null"),
		("payload moved from", "api_awaited_poll: a future is null"),
		("shared moved out", "Gauge::into_level: a handle's value was moved out"),
		("lent copied", "a lent object was copied past its call"),
		("value", "value() of a result that holds an error"),
		(
			"finished",
			"api_Channel_recv_poll: a future is polled after it finished",
		),
		(
			"lent moved",
			"Counter::into_label: a handle a call lent is borrowed exclusively or moved out",
		),
		("lent kept", "a lent object was moved out of"),
		("overread", "api_tail: a reader read more than it was asked"),
		("null view", "a view of null bytes has a length"),
		("outlived", outlived!("Meter::count")),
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
fn cpp_contract(api: &Api) {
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
		cxx(&api.link(), 17, false, &mismatched, &exe);
		let output = Command::new(&exe).output().unwrap();
		failed(&output, &format!("a mismatched {name}"));
		let stderr = String::from_utf8_lossy(&output.stderr);
		assert!(stderr.contains(message), "a mismatched {name} printed {stderr}");
	}
}

/// Clang's ownership, must-use, and reserved-name checks: the whole script builds clean
/// under them, so neither header declares a name C or C++ reserves, and each case of
/// `tests/api_strict.cpp` fails with its diagnostic. The dev shell's Clang 23,
/// `RUST2_CLANG`, adds `-Wlifetime-safety`; Linux, where the merge gate runs, requires it,
/// and elsewhere without it, as on the nightly's Apple Clang leg, the platform's `clang++`
/// runs every check but that one.
fn cpp_strict<'a>(link: &'a Link) -> Vec<Box<dyn FnOnce() + Send + 'a>> {
	let clang23 = std::env::var_os("RUST2_CLANG");
	assert!(
		clang23.is_some() || !cfg!(target_os = "linux"),
		"RUST2_CLANG names Clang 23's clang++: run this in the dev shell"
	);
	let lifetimes = clang23.is_some();
	let compiler = clang23.unwrap_or_else(|| "clang++".into());
	let tests = manifest_dir().join("tests");
	let mut jobs: Vec<Box<dyn FnOnce() + Send + 'a>> = Vec::new();
	for src in ["api.cpp", "api_strict.cpp"] {
		let (src, compiler) = (tests.join(src), compiler.clone());
		jobs.push(Box::new(move || {
			clang_strict(link, &compiler, lifetimes, &src, 0);
		}));
	}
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
		(8, "no viable conversion from 'texts'"),
		(
			9,
			"no viable conversion from 'std::vector<std::tuple<api::buf, api::Counter>>'",
		),
		(
			10,
			"ignoring return value of type 'task' declared with 'nodiscard' attribute",
		),
		(11, "ignoring return value of type 'result<"),
		(12, "local variable 'bytes' does not live long enough"),
	] {
		if case == 12 && !lifetimes {
			continue;
		}
		let (src, compiler) = (tests.join("api_strict.cpp"), compiler.clone());
		jobs.push(Box::new(move || {
			let output = clang_strict(link, &compiler, lifetimes, &src, case);
			assert!(!output.status.success(), "case {case} built");
			let stderr = String::from_utf8_lossy(&output.stderr);
			assert!(stderr.contains(message), "case {case} printed {stderr}");
		}));
	}
	jobs
}

/// Case `case` of `src` compiled by `compiler` under the strict checks, `-Wlifetime-safety`
/// too where it has `lifetimes`: case 0 must build, so only a failing case keeps a failure.
/// Each writes and stamps its own object, so the cases compile beside each other.
fn clang_strict(link: &Link, compiler: &OsString, lifetimes: bool, src: &Path, case: u8) -> Output {
	let include = &link.include;
	let generated = link
		.generated
		.as_deref()
		.expect("tests/api.cpp includes its transcript");
	let stem = src.file_stem().unwrap().to_string_lossy();
	let dir = scratch().join("api").join("strict");
	std::fs::create_dir_all(&dir).unwrap();
	let mut cmd = Command::new(compiler);
	cmd.args([
		"-std=c++17",
		"-Wconsumed",
		"-Wdangling",
		"-Wreserved-identifier",
		"-Werror",
	]);
	if lifetimes {
		cmd.arg("-Wlifetime-safety");
	}
	cmd.arg("-c")
		.arg("-I")
		.arg(include)
		.arg("-I")
		.arg(generated)
		.arg(format!("-DCASE={case}"))
		.arg(src)
		.arg("-o")
		.arg(dir.join(format!("{stem}-{case}.o")));
	let stamp = dir.join(format!("{stem}-{case}.stamp"));
	let step = Step {
		stamp: &stamp,
		reads: &[src, include, generated],
		writes: &[],
	};
	match case {
		0 => step.run(&mut cmd),
		_ => step.output(&mut cmd),
	}
}

/// What a program links of an export: its headers, its static library, and what that
/// links besides.
struct Link<'a> {
	include: PathBuf,
	staticlib: PathBuf,
	native: &'a [String],
	/// A directory of headers written for the program, such as its transcript.
	generated: Option<PathBuf>,
}

impl Api {
	fn link(&self) -> Link<'_> {
		Link {
			include: self.out.join("include"),
			staticlib: self.staticlib(),
			native: &self.native,
			generated: None,
		}
	}
}

/// Build the C++ `src` against the `link`ed library into `exe`, at C++`standard`, with
/// exceptions and RTTI off if `plain`, and warnings as errors: by `CXX` or the platform's
/// compiler, given MSVC's flags where the target is MSVC's.
fn cxx(link: &Link, standard: u8, plain: bool, src: &Path, exe: &Path) {
	let mut reads = vec![src, &link.include, &link.staticlib];
	reads.extend(link.generated.as_deref());
	let step = Step {
		stamp: &step::stamp(exe),
		reads: &reads,
		writes: &[exe],
	};
	step.run(&mut cxx_command(link, standard, plain, src, exe, true));
}

/// Use the compiler from an explicit developer environment, or discover the installed x64 tools.
fn msvc() -> Command {
	if let Some(cxx) = std::env::var_os("CXX") {
		return Command::new(cxx);
	}
	if ["INCLUDE", "LIB"]
		.iter()
		.all(|name| std::env::var_os(name).is_some_and(|value| !value.is_empty()))
	{
		return Command::new("cl");
	}

	static MSVC: OnceLock<[String; 5]> = OnceLock::new();
	let [cl, path, include, lib, libpath] = MSVC.get_or_init(|| {
		let output = run(Command::new("powershell.exe").args([
			"-NoProfile",
			"-NonInteractive",
			"-Command",
			include_str!("../msvc.ps1"),
		]));
		String::from_utf8(output.stdout)
			.expect("MSVC settings are UTF-8")
			.lines()
			.map(str::to_owned)
			.collect::<Vec<_>>()
			.try_into()
			.expect("MSVC discovery must return the compiler path and four environment variables")
	});
	let mut cmd = Command::new(cl);
	cmd.envs([("PATH", path), ("INCLUDE", include), ("LIB", lib), ("LIBPATH", libpath)]);
	cmd
}

/// The C++ compile of `src` against `link` into `exe`, linked or, for a library
/// whose host lacks the symbols it calls, compiled to an object nothing links.
fn cxx_command(link: &Link, standard: u8, plain: bool, src: &Path, exe: &Path, linked: bool) -> Command {
	let include = &link.include;
	if cfg!(target_env = "msvc") {
		// MSVC's C++23 is `c++latest`; its objects go beside `exe`.
		let mut cmd = msvc();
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
		cmd.arg("-I").arg(include);
		if let Some(generated) = &link.generated {
			cmd.arg("-I").arg(generated);
		}
		cmd.arg(src).arg(obj);
		if !linked {
			cmd.arg("-c");
			return cmd;
		}
		let mut out = OsString::from("-Fe");
		out.push(exe);
		cmd.arg(out);
		cmd.arg("-link").arg(&link.staticlib).args(link.native);
		return cmd;
	}
	let mut cmd = Command::new(std::env::var_os("CXX").unwrap_or_else(|| "c++".into()));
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
		"-I",
	])
	.arg(include);
	if let Some(generated) = &link.generated {
		cmd.arg("-I").arg(generated);
	}
	cmd.arg(src);
	if linked {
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
	let api = api();
	let dir = scratch().join("api").join("protocol-cpp");
	std::fs::create_dir_all(&dir).unwrap();
	let exe = dir.join(format!("protocol{EXE_SUFFIX}"));
	cxx(
		&api.link(),
		17,
		true,
		&manifest_dir().join("tests").join("protocol.cpp"),
		&exe,
	);
	protocol::check(&dir.join("scripts"), scripts, &[], |_| Command::new(&exe));
}

/// The generated Kotlin, compiled with `tests/api.kt` against the library's JNI
/// functions, runs its script on the JVM, then refuses a library of another contract.
#[test]
fn api_kotlin() {
	let api = api();
	let classes = kotlin_classes(api);
	let java = |classpath: &[&Path], args: &[&str]| kotlin_vm(&api.lib, classpath, args);
	// Each run replays while what the JVM loads of the binding is unchanged.
	let reads = kotlin_reads(&api.lib, &classes);
	let reads = reads.each_ref().map(PathBuf::as_path);
	let native_returns = run(cargo()
		.arg("run")
		.arg("--quiet")
		.arg("--locked")
		.arg("--package")
		.arg("api-fixture")
		.arg("--example")
		.arg("returns")
		.arg("--target-dir")
		.arg(examples_dir())
		.current_dir(fixtures_dir()));
	kotlin(
		&api.transcript,
		&[
			// Each output `within` and its kin hand back, as native Rust prints it but for the
			// drops, which a lambda that returned or never started cannot print.
			("payloads", &undropped(&api.payloads)),
			("outputs", &api.outputs),
			("returns", &printed(&native_returns)),
		],
		&|args| java(&[&classes], args),
		&|cmd, case, success| replayed(&format!("kotlin/{case}"), &reads, cmd, success, true),
	);
	// The protocol scripts, through `tests/protocol.kt`, compiled with the rest.
	protocol::check_all(
		&scratch().join("api").join("protocol").join("kotlin"),
		&protocol::scripts(0, KOTLIN_PROTOCOL_SEEDS, PROTOCOL_STEPS, protocol::Profile::KOTLIN),
		&kotlin_reads(&api.lib, &classes).each_ref().map(PathBuf::as_path),
		|| protocol_kotlin(api, &classes),
	);

	// Plain Java calls the same classes: javac refuses a `catch` of an exception no function
	// declares, and a companion's function called on its class.
	let callers = scratch().join("api").join("java");
	let stdlib = kotlin_stdlib();
	let classpath = std::env::join_paths([classes.as_path(), stdlib.as_path()]).unwrap();
	Step {
		stamp: &step::stamp(&callers),
		reads: &[&classes, &manifest_dir().join("tests").join("Caller.java"), &stdlib],
		writes: &[&callers],
	}
	.run(
		Command::new("javac")
			.args(["-Werror", "-Xlint:all", "-cp"])
			.arg(&classpath)
			.arg("-d")
			.arg(&callers)
			.arg(manifest_dir().join("tests").join("Caller.java")),
	);
	let caller = run(Command::new("java")
		.arg(format!("-Djava.library.path={}", api.lib.display()))
		.arg("-cp")
		.arg(std::env::join_paths([callers.as_path(), classes.as_path(), stdlib.as_path()]).unwrap())
		.arg("Caller"));
	assert_eq!(printed(&caller), "java\n", "plain Java calls the binding");
	bundled_library(api, &[callers.as_path(), classes.as_path(), stdlib.as_path()]);
	jvm_names_exist(api, &classes);

	let generated = std::fs::read_to_string(api.out.join("kotlin/api.kt")).expect("generated Kotlin");
	for method in ["divide", "corner", "fingerprint", "return_values"] {
		let declaration = generated
			.lines()
			.find(|line| line.contains(&format!("external fun {method}(")))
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
	let output = java(&[&shadow, &classes], &[]).output().unwrap();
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
	let out = dir.join("out");
	export("api", &out, &[target, WEB], &API_CARGO);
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
	let jar = dir.join("app.jar");
	let mut compile = kotlinc(&out, &kotlin_transcript(), &jar);
	// Neither of a 32-bit device's targets has `WORD`, so the binding lacks it: one declared
	// in its package stands in for api.kt's check, and conflicts with the binding's if it
	// has one after all.
	if !wide {
		let word = dir.join("word.kt");
		std::fs::write(&word, "package api\n\nval WORD: ULong? = null\n").unwrap();
		compile.arg(word);
	}
	run(compile.arg("-include-runtime"));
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
	// And keeps every leaf's `@FastNative`, which ART reads off the dex, and the method
	// itself, which `__contract` registers.
	let marked = std::fs::read_to_string(out.join("kotlin").join("api.kt"))
		.unwrap()
		.matches("@dalvik.annotation.optimization.FastNative\n")
		.count();
	assert!(marked > 0, "the api fixture has no leaf to mark");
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
			"ANDROID_DATA={DEVICE} dalvikvm -Xcheck:jni -Djava.library.path={DEVICE} -cp {DEVICE}/classes.dex ApiKt{args}"
		));
		cmd
	};
	// A device's state is its own, so nothing replays there.
	kotlin(&native, &[], &art, &|cmd, _, success| match success {
		true => run(cmd),
		false => output(cmd),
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
			"{case} printed no process id first: {stdout}"
		);
		let ours = format!("pid: {pid},");
		let log = run(Command::new(&adb).args(["logcat", "-d", "-s", "rust2-ffi:F"]));
		let log = String::from_utf8_lossy(&log.stdout);
		assert!(log.contains(logged), "{case} logged {log}");
		// Read the dump as it arrives, bounded by the device-side timeout.
		let mut reader = Command::new(&adb)
			.args(["shell", "timeout", "120", "logcat", "-s", "DEBUG:F"])
			.stdout(std::process::Stdio::piped())
			.spawn()
			.unwrap();
		let mut found = false;
		let mut dump = String::new();
		for line in std::io::BufRead::lines(std::io::BufReader::new(reader.stdout.take().unwrap())) {
			let line = line.unwrap();
			found |= line.contains(&ours);
			if found && line.contains("Abort message") {
				dump = line;
				break;
			}
		}
		let _ = reader.kill();
		let _ = reader.wait();
		assert!(dump.contains(tombstone), "{case}'s tombstone showed {dump:?}");
	}
}

/// The transcript as Kotlin, written beside the scratch directory's other files, whose
/// `transcript()` `tests/api.kt`'s script calls.
fn kotlin_transcript() -> PathBuf {
	generated("kotlin", "Transcript.kt", &transcript::kotlin::emit(transcript())).join("Transcript.kt")
}

/// The gate's Kotlin protocol scripts, fewer than C's, as each costs the JVM more.
const KOTLIN_PROTOCOL_SEEDS: u64 = 100;

/// `tests/protocol.kt`, compiled into `classes` with the api fixture's Kotlin, on the JVM.
fn protocol_kotlin(api: &Api, classes: &Path) -> Command {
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
	let api = api();
	let classes = kotlin_classes(api);
	protocol::check_all(
		&scratch().join("api").join("protocol").join("kotlin-nightly"),
		&protocol::scripts(PROTOCOL_SEEDS, 2000, 400, protocol::Profile::KOTLIN),
		&kotlin_reads(&api.lib, &classes).each_ref().map(PathBuf::as_path),
		|| protocol_kotlin(api, &classes),
	);
}

/// The api fixture's Kotlin, `tests/api.kt`, the transcript's script, and
/// `tests/protocol.kt`, compiled.
fn kotlin_classes(api: &Api) -> PathBuf {
	let classes = scratch().join("api").join("kotlin");
	let jar = PathBuf::from(coroutines());
	let script = kotlin_transcript();
	Step {
		stamp: &step::stamp(&classes),
		reads: &[
			&api.out.join("kotlin").join("api.kt"),
			&api.out.join("kotlin").join("rust2"),
			&manifest_dir().join("tests").join("api.kt"),
			&script,
			&manifest_dir().join("tests").join("protocol.kt"),
			&jar,
		],
		writes: &[&classes],
	}
	.run(&mut kotlinc(&api.out, &script, &classes));
	classes
}

/// The classes on `classpath` load the library a desktop jar bundles, as the release's jar
/// does, with no library path and a relative temporary directory, leaving no copy behind
/// where the system lets it go, nor of a copy that fails to load, and refuse a jar bundling
/// none for this host. A library the release XZ-compresses loads through XZ for Java, and
/// without it fails naming the dependency.
fn bundled_library(api: &Api, classpath: &[&Path]) {
	let file = format!("{}api{}", std::env::consts::DLL_PREFIX, std::env::consts::DLL_SUFFIX);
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
	// The library XZ-compressed as release/package.py's `xz` packs it, behind the x86 branch
	// filter on x86_64, whose decoding XZ for Java must match. Packed outside the jar's
	// directory, which each run clears, and replayed while the library is unchanged: XZ's
	// strongest preset takes seconds.
	let library = api.lib.join(&file);
	let packed = scratch().join("api").join("bundled-xz").join(format!("{file}.xz"));
	std::fs::create_dir_all(packed.parent().unwrap()).unwrap();
	Step {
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
	std::fs::copy(
		&packed,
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
/// or the file's for one at the top level.
fn jvm_names_exist(api: &Api, classes: &Path) {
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
			let class = match names.get(&format!("type {owner}")) {
				Some(class) => format!("api.{}", class.as_str().unwrap()),
				None => "api.ApiKt".to_string(),
			};
			Some((class, jvm.as_str().unwrap()))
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
/// build tools and platforms: a newer entry may lack it, as a .NET 11 pack lacks `net10.0`.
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
			"Counter.intoLabel: a handle a call lent is borrowed exclusively or moved out",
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
	python_checks(&interpreter("PYTHON", "python3"), &api().python, &[]);
}

/// The CPython the environment variable `var` names, which the dev shell sets by path, as
/// each version's `python3` would shadow another's on `PATH`, or else `default`.
fn interpreter(var: &str, default: &str) -> std::ffi::OsString {
	std::env::var_os(var).unwrap_or_else(|| default.into())
}

/// The api fixture's Python beside its extension built with `python-abi3t`, on `abi3t`.
fn abi3t() -> &'static Path {
	static DIR: OnceLock<PathBuf> = OnceLock::new();
	step::once(&DIR, "python-abi3t", || python_abi3t("python-abi3t", &[], ""))
}

/// The api fixture's Python in `scratch/api/<name>`, beside its extension built on `abi3t`
/// with cargo's `args` and `rustflags`.
fn python_abi3t(name: &str, args: &[&str], rustflags: &str) -> PathBuf {
	let api = api();
	let target = scratch().join("api").join(format!("glue-{name}"));
	run(sysconfig_free(cargo())
		.args(["build", "--quiet", "--locked", "--features", "python-abi3t"])
		.args(args)
		.arg("--manifest-path")
		.arg(api.out.join("Cargo.toml"))
		.arg("--target-dir")
		.arg(&target)
		.env("RUSTFLAGS", format!("-D warnings {rustflags}"))
		// As the release builds it, with no CPython to ask.
		.env_remove("PYO3_PYTHON")
		.env("PYO3_NO_PYTHON", "1"));
	// A `--target` puts the build under the target's directory.
	let built = match args.iter().position(|arg| *arg == "--target") {
		Some(at) => target.join(args[at + 1]),
		None => target,
	};
	let dir = scratch().join("api").join(name);
	assert_only_entries(&built.join("debug").join(PYTHON_LIB), &["PyModExport__api"]);
	step::copy(&built.join("debug").join(PYTHON_LIB), &dir.join(PYTHON_LIB));
	copy_python(&api.out, "api", &dir);
	dir
}

/// The export `out`'s Python module `name`, copied into `dir` beside the `rust2_std` it
/// imports, as the export writes them.
fn copy_python(out: &Path, name: &str, dir: &Path) {
	let module = format!("{name}.py");
	step::copy(&out.join("python").join(&module), &dir.join(&module));
	step::mirror(&out.join("python").join("rust2_std"), &dir.join("rust2_std"));
}

/// `cmd` without the sysconfig settings a Nix shell exports for its own CPython, so
/// another version, a debug build, or a free-threaded build can find its own data.
fn sysconfig_free(mut cmd: Command) -> Command {
	cmd.env_remove("_PYTHON_SYSCONFIGDATA_NAME")
		.env_remove("_PYTHON_HOST_PLATFORM");
	cmd
}

/// `api_python`'s checks through the extension built on `abi3t`, threads included, on the
/// free-threaded CPython 3.15 `PYTHON_315T` names, with the GIL off; then the transcript on
/// the GIL's CPython 3.15, `PYTHON_315`, through that library, which serves it too, and
/// through the `abi3` one, which it loads by the same export.
#[test]
fn api_abi3t() {
	let dir = abi3t();
	python_checks(&interpreter("PYTHON_315T", "python3.15t"), dir, &[]);
	for dir in [dir, &api().python] {
		let output = run(sysconfig_free(Command::new(interpreter("PYTHON_315", "python3.15")))
			.args(["-P", "-X", "dev", "-W", "error"])
			.arg(manifest_dir().join("tests").join("api.py"))
			.env("PYTHONPATH", std::env::join_paths([dir, &python_transcript()]).unwrap()));
		assert_eq!(
			String::from_utf8_lossy(&output.stdout),
			api().transcript,
			"the Python transcript from {} on CPython 3.15 differs from the native one",
			dir.display()
		);
	}
}

/// `api_python`'s checks on a debug build of the newest CPython, which asserts what a
/// release build trusts of the runtime's reference counting, then each of them looped,
/// leaving the interpreter's references and memory blocks as they were.
#[test]
#[ignore = "needs a debug CPython, which builds from source: just ffi sanitize"]
fn api_python_debug() {
	let interpreter = std::env::var_os("RUST2_PYTHON_DEBUG")
		.expect("RUST2_PYTHON_DEBUG names a debug CPython: run this in the sanitize shell");
	python_checks(&interpreter, &api().python, &[]);
	let output = run(sysconfig_free(Command::new(&interpreter))
		.args(["-P", "-X", "dev", "-W", "error"])
		.arg(manifest_dir().join("tests").join("api.py"))
		.arg("leaks")
		.env(
			"PYTHONPATH",
			std::env::join_paths([&api().python, &python_transcript()]).unwrap(),
		));
	assert!(
		output.stdout.is_empty(),
		"leaks printed {}",
		String::from_utf8_lossy(&output.stdout)
	);
}

/// `api_python`'s checks, threads included, through the `abi3t` library built under
/// ThreadSanitizer, on the free-threaded CPython 3.15 built under it that `RUST2_PYTHON_TSAN`
/// names, where the GIL serializes nothing: a race in the runtime fails the run.
#[test]
#[ignore = "needs a ThreadSanitizer CPython, which builds from source: just ffi sanitize"]
fn api_python_tsan() {
	let interpreter = std::env::var_os("RUST2_PYTHON_TSAN")
		.expect("RUST2_PYTHON_TSAN names a ThreadSanitizer CPython: run this in the sanitize shell");
	// As `sanitized_glue` builds it, for the same reason.
	let outline = if cfg!(target_arch = "aarch64") {
		" -Ctarget-feature=-outline-atomics"
	} else {
		""
	};
	let dir = python_abi3t(
		"python-tsan",
		&["-Zbuild-std", "--target", host()],
		&format!("-Zsanitizer=thread{outline}"),
	);
	python_checks(&interpreter, &dir, &[("TSAN_OPTIONS", "halt_on_error=1")]);
}

/// The directory of the Python script generated from the transcript, which `tests/api.py`
/// imports.
fn python_transcript() -> PathBuf {
	generated("python", "transcript.py", &transcript::python::emit(transcript()))
}

/// `api_python`'s checks, run by `interpreter` with `env` on the module and library in `dir`.
fn python_checks(interpreter: &std::ffi::OsStr, dir: &Path, env: &[(&str, &str)]) {
	let api = api();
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
			.env("PYTHONPATH", std::env::join_paths([dir, &scripts]).unwrap())
			.envs(env.iter().copied());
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
		"leaf",
		"idioms",
	];
	let printed = batched("the Python batch", &python(dir, &batch(&cases), true), &cases);
	for (case, native) in [
		("transcript", &api.transcript),
		("payloads", &api.payloads),
		("outputs", &api.outputs),
	] {
		assert_eq!(printed[case], *native, "the Python {case} differs from the native one");
	}
	// Each counts what the collector frees, or, as `threads` does, races threads through
	// first use, so in an interpreter of its own.
	for case in ["futures", "owned", "threads"] {
		python(dir, &[case], true);
	}
	for (case, message) in [
		("moved", "ValueError: Counter.get: a handle's value was moved out"),
		("boxed moved", "ValueError: Node.sum: a handle's value was moved out"),
		("lent kept", "ValueError: Counter is closed"),
		("lent held", "Counter: a call still holds it when its lend ends"),
		(
			"lent moved",
			"RuntimeError: Counter.into_label: a handle a call lent is borrowed exclusively or moved out",
		),
		("callback threw", "api::Log::log: a call into Python raised"),
		("foreign cancelled", "a future Rust polls raised"),
		("outlived", concat!("ValueError: ", outlived!("Meter.count"))),
		("family", "ValueError: an IPv6 address has no Rust SocketAddrV4"),
		("ip family", "ValueError: an IPv6 address has no Rust Ipv4Addr"),
		(
			"ip scope",
			"ValueError: an IPv6 address with a scope has no Rust IpAddr",
		),
		("kept threw", "api_Spawned_new: a call into Python raised"),
		("returned", "api_made: a call into Python raised"),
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

/// A CPython refuses a library it cannot run with an `ImportError`, where loading it by its
/// path would crash: a free-threaded one before 3.15, `PYTHON_314T`, any, which `api.py`
/// refuses, as no stable ABI covers it; the free-threaded 3.15, `PYTHON_315T`, the `abi3`
/// library; and one before 3.15 the `abi3t` library. On Windows the loader must resolve the
/// library's `python3.dll` or `python3t.dll` before CPython can inspect its declared ABI.
#[test]
fn api_free_threaded() {
	let probe = |python: &std::ffi::OsStr, dir: &Path, code: &str| {
		let mut cmd = sysconfig_free(Command::new(python));
		// `-P` keeps the working directory off the path; PYTHONPATH replaces the dev shell's,
		// which names the GIL build's packages. An inherited `PYTHON_GIL=1` would turn the GIL
		// on in a free-threaded build.
		cmd.args(["-P", "-c", code])
			.env("PYTHONPATH", dir)
			.env_remove("PYTHON_GIL");
		cmd.output().unwrap_or_else(|err| panic!("running {cmd:?}: {err}"))
	};
	let refused = |python: &std::ffi::OsStr, dir: &Path, message: &str| {
		let output = probe(python, dir, "import api");
		// Exit 1 is an uncaught exception, where a crash has no code.
		assert_eq!(output.status.code(), Some(1), "importing under {python:?}: {output:?}");
		let stderr = String::from_utf8_lossy(&output.stderr);
		assert!(stderr.contains(message), "importing under {python:?} printed {stderr}");
	};
	let abi3 = api().python.as_path();
	for python in [
		interpreter("PYTHON_314T", "python3.14t"),
		interpreter("PYTHON_315T", "python3.15t"),
	] {
		// A GIL build would pass for the refusal's test, so check the interpreter first.
		let build = probe(&python, abi3, "import sys; sys.exit(sys._is_gil_enabled())");
		assert!(
			build.status.success(),
			"{python:?} is not a free-threaded CPython: {}",
			String::from_utf8_lossy(&build.stderr)
		);
	}
	refused(
		&interpreter("PYTHON_314T", "python3.14t"),
		abi3,
		"ImportError: api.py loads a library for CPython's stable ABI, which a free-threaded CPython has from 3.15",
	);
	let missing_dll = "ImportError: DLL load failed while importing _api:";
	refused(
		&interpreter("PYTHON_315T", "python3.15t"),
		abi3,
		if cfg!(windows) {
			missing_dll
		} else {
			"ImportError: _api: incompatible with free-threaded CPython"
		},
	);
	// The loader refuses the first `abi3t` symbol a CPython before 3.15 lacks, or on Windows
	// the free-threaded `python3t.dll` the library links.
	let missing = match (cfg!(windows), cfg!(target_os = "macos")) {
		(true, _) => missing_dll.to_string(),
		(_, true) => "symbol not found in flat namespace '_Py".to_string(),
		_ => format!("{PYTHON_LIB}: undefined symbol: Py"),
	};
	refused(&interpreter("PYTHON", "python3"), abi3t(), &missing);

	// The suffixes of the platforms this host is not, appended on the GIL build before 3.15,
	// which loads from beside the module whatever its list holds.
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
		".cpython-313t-darwin.so",
		".cpython-314t-aarch64-linux-gnu.so",
		".cpython-314td-x86_64-linux-gnu.so",
	] {
		let output = gil(suffix);
		assert_eq!(output.status.code(), Some(1), "{suffix} was not refused: {output:?}");
		assert!(
			String::from_utf8_lossy(&output.stderr).contains("which a free-threaded CPython has from 3.15"),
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
	let api = api();
	let python = std::env::var_os("PYTHON").unwrap_or_else(|| "python3".into());
	let script = manifest_dir().join("tests").join("protocol.py");
	protocol::check(
		&scratch().join("api").join("python-protocol").join(dir),
		scripts,
		&[&api.python, &script],
		|_| {
			let mut cmd = Command::new(&python);
			// As `api_python` runs its script: off the path, in dev mode, warnings as errors.
			cmd.args(["-P", "-X", "dev", "-W", "error"])
				.arg(&script)
				.env("PYTHONPATH", &api.python);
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
	copy_python(&api().out, "api", &dir);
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
		.arg(scratch().join("mypy"))
		.args([&module, &caller, &std]);
	// npm installs a batch launcher on Windows.
	let mut pyright = Command::new(if cfg!(windows) { "pyright.cmd" } else { "pyright" });
	pyright.arg("-p").arg(&config).args([&module, &caller, &std]);
	for (checker, mut cmd) in [("mypy", mypy), ("pyright", pyright)] {
		let step = Step {
			stamp: &dir.join(format!("{checker}.stamp")),
			reads: &[&module, &caller, &config, &std],
			writes: &[],
		};
		step.run(&mut cmd);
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
	let api = api();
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
	} = swift_api(api);
	let step = Step {
		stamp: &dir.join("typecheck.stamp"),
		reads: &[&module, &include, &built, &std],
		writes: &[],
	};
	step.run(
		swiftc(&module, 13)
			.args(["-swift-version", "5", "-typecheck"])
			.arg(&source),
	);
	// The test's executor preference is macOS 15's.
	let exe = dir.join("api-test");
	let test = manifest_dir().join("tests").join("api.swift");
	let script = swift_transcript();
	// The Clang module the test and the contract program import on Linux.
	let nodump = manifest_dir().join("tests").join("nodump");
	let step = Step {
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
			&api.staticlib(),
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
			.arg(api.staticlib())
			.args(&api.native)
			.arg("-o")
			.arg(&exe),
	);
	let swift = run(&mut Command::new(&exe));
	assert_eq!(
		String::from_utf8_lossy(&swift.stdout),
		api.transcript,
		"the Swift transcript differs from the native one"
	);
	run(Command::new(&exe).arg("checks"));
	run(Command::new(&exe).arg("futures"));
	let payloads = run(Command::new(&exe).arg("payloads"));
	assert_eq!(
		String::from_utf8_lossy(&payloads.stdout),
		api.payloads,
		"the Swift payloads differ from the native ones"
	);
	let outputs = run(Command::new(&exe).arg("outputs"));
	assert_eq!(
		printed(&outputs),
		api.outputs,
		"the Swift outputs differ from the native ones"
	);
	run(Command::new(&exe).arg("owned"));
	run(Command::new(&exe).arg("shared"));
	// What only wasm32 has, a program of its own, which the test leaves out so that it
	// compiles against the release builder's export, which has no wasm32.
	let targets_test = manifest_dir().join("tests").join("targets.swift");
	let targets = dir.join("targets-test");
	let step = Step {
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
			&api.staticlib(),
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
			.arg(api.staticlib())
			.args(&api.native)
			.arg("-o")
			.arg(&targets),
	);
	run(&mut Command::new(&targets));
	// Each in a build of its own, since the first error stops the rest; move checking runs
	// on SIL, which type-checking alone skips.
	for (case, message) in [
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
			stamp: &dir.join(format!("{case}.stamp")),
			reads: &[&test, &script, &nodump, &module, &include, &built, &std, &swiftmodule],
			writes: &[],
		};
		let output = step.output(
			swiftc(&module, 15)
				.args(["-parse-as-library", "-wmo", "-emit-sil", "-o"])
				.arg(dir.join("broken.sil"))
				.args(["-I"])
				.arg(&dir)
				.arg(format!("-D{case}"))
				.arg(&test)
				.arg(&script),
		);
		assert!(!output.status.success(), "Swift {case} compiled");
		let stderr = String::from_utf8_lossy(&output.stderr);
		assert!(stderr.contains(message), "Swift {case} printed {stderr}");
	}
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
		let output = Command::new(program).arg(case).output().unwrap();
		failed(&output, &format!("Swift {case}"));
		let stderr = String::from_utf8_lossy(&output.stderr);
		assert!(stderr.contains(message), "Swift {case} printed {stderr}");
	}

	// The same Swift, with another contract than the library's in place of its own, refuses
	// it at the first call.
	let generated = std::fs::read_to_string(&source).unwrap();
	let at = generated
		.find("api_contract() == 0x")
		.expect("the Swift checks its contract")
		+ "api_contract() == 0x".len();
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
	let exe = contract.join("contract");
	let step = Step {
		stamp: &step::stamp(&exe),
		reads: &[
			&swift,
			&main,
			&nodump,
			&module,
			&include,
			&built,
			&std,
			&api.staticlib(),
		],
		writes: &[&exe],
	};
	step.run(
		swiftc(&module, 13)
			.args(["-module-name", "Api"])
			.arg(&swift)
			.arg(&main)
			.args(&collections)
			.arg(api.staticlib())
			.args(&api.native)
			.arg("-o")
			.arg(&exe),
	);
	let output = Command::new(&exe).output().unwrap();
	failed(&output, "a mismatched contract");
	let stderr = String::from_utf8_lossy(&output.stderr);
	assert!(
		stderr.contains("api.swift and the library are from different builds"),
		"a mismatched contract printed {stderr}"
	);
}

/// `tests/api.swift`'s script, its futures, and what releasing frees, under
/// ThreadSanitizer, against the glue built under it: it catches a race between a wake on
/// Rust's thread and the task it resumes, or an executor's job and a release.
#[test]
#[ignore = "needs the nightly's rust-src and Swift's ThreadSanitizer: just ffi sanitize"]
fn api_swift_tsan() {
	let api = api();
	let (glue, native) = sanitized_glue("thread");
	let dir = scratch().join("api").join("swift-thread");
	let module = api.out.join("swift");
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
		api.transcript,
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

fn swift_api(api: &Api) -> SwiftApi {
	let dir = scratch().join("api").join("swift");
	let module = api.out.join("swift");
	let include = api.out.join("include");
	let source = module.join("api.swift");
	let collections = swift_libs();
	let (built, std) = (collections_dir(), std_swift_dir());
	let (swiftmodule, lib) = (dir.join("Api.swiftmodule"), dir.join("libApi.a"));
	let step = Step {
		stamp: &dir.join("Api.stamp"),
		reads: &[&module, &include, &built, &std],
		writes: &[&swiftmodule, &lib],
	};
	// Once, under a lock: the Swift tests share its outputs, which a second build running
	// beside the first would remove.
	static BUILT: OnceLock<()> = OnceLock::new();
	step::once(&BUILT, "swift", || {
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
	let api = api();
	let swift = swift_api(api);
	let dir = scratch().join("api").join("protocol-swift");
	let exe = dir.join(format!("protocol{EXE_SUFFIX}"));
	let src = manifest_dir().join("tests").join("protocol.swift");
	let step = Step {
		stamp: &step::stamp(&exe),
		reads: &[
			&src,
			&swift.module,
			&swift.include,
			&swift.built,
			&swift.std,
			&swift.swiftmodule,
			&swift.lib,
			&api.staticlib(),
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
			.arg(api.staticlib())
			.args(&api.native)
			.arg("-o")
			.arg(&exe),
	);
	protocol::check(&dir.join("scripts"), scripts, &[], |_| Command::new(&exe));
}

/// Node's script running the WASI program its first argument names.
const WASI_MAIN: &str = "import { WASI } from 'node:wasi';\n\
	import { readFileSync } from 'node:fs';\n\
	const wasi = new WASI({ version: 'preview1', args: [], env: {}, returnOnExit: false });\n\
	const module = await WebAssembly.compile(readFileSync(process.argv[1]));\n\
	wasi.start(await WebAssembly.instantiate(module, wasi.getImportObject()));\n";

/// The fixture's script compiled for wasm32-wasip1 and run under Node's WASI: native Rust on
/// the target the web binding serves, whose `usize` is 32 bits.
fn wasm_transcript() -> String {
	let built = run(cargo()
		.args([
			"build",
			"--quiet",
			"--locked",
			"--package",
			"api-fixture",
			"--example",
			"transcript",
			"--features",
			"doubled",
			"--target",
			WEB,
			"--target-dir",
		])
		.arg(scratch().join("api").join("transcript-wasm"))
		.current_dir(fixtures_dir()));
	assert!(built.status.success());
	let wasm = scratch()
		.join("api")
		.join("transcript-wasm")
		.join(WEB)
		.join("debug")
		.join("examples")
		.join("transcript.wasm");
	let transcript = run(Command::new("node")
		.args(["--no-warnings", "--input-type=module", "-e", WASI_MAIN])
		.arg(wasm));
	String::from_utf8_lossy(&transcript.stdout).into_owned()
}

/// The api fixture's web binding, beside copies of `tests/api.ts` and `tests/protocol.ts`
/// as a caller's project holds them, type-checked with no issue by `tsc` and by Deno, and the module the crate's `web` feature builds
/// for wasm32-wasip1, built once for each runtime's test.
#[derive(serde::Serialize, serde::Deserialize)]
struct Web {
	dir: PathBuf,
	wasm: PathBuf,
	/// What native Rust prints running the script on the binding's target.
	transcript: String,
}

fn web() -> &'static Web {
	static WEB_BUILT: OnceLock<Web> = OnceLock::new();
	step::once(&WEB_BUILT, "web", || {
		let api = api();
		let dir = scratch().join("api").join("web");
		let target = scratch().join("api").join("glue-web");
		run(cargo()
			.args(["build", "--quiet", "--locked", "--manifest-path"])
			.arg(api.out.join("Cargo.toml"))
			.arg("--target-dir")
			.arg(&target)
			.args(["--target", WEB, "--features", "web"])
			.env("RUSTFLAGS", "-D warnings"));
		step::mirror(&api.out.join("web"), &dir.join("web"));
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
		step::write(&dir.join("tsconfig.json"), TSCONFIG);
		// It emits nothing, so its check replays while the directory is unchanged.
		replayed("tsc/web", &[&dir], Command::new("tsc").arg("-p").arg(&dir), true, false);
		// Deno's own types too, which JSR checks a package with as it publishes.
		run(Command::new("deno")
			.args(["check", "api.ts", "protocol.ts"])
			.current_dir(&dir)
			.env("DENO_DIR", scratch().join("deno"))
			.env("DENO_NO_UPDATE_CHECK", "1")
			.env("NO_COLOR", "1"));
		Web {
			dir,
			wasm: target.join(WEB).join("debug").join("api.wasm"),
			transcript: wasm_transcript(),
		}
	})
}

/// `@rust2/std` as this rust2-ffi holds it, which `--std` writes: the package every web,
/// Node, and React Native binding imports, as npm installs it.
fn std_web() -> &'static Path {
	static BUILT: OnceLock<PathBuf> = OnceLock::new();
	step::once(&BUILT, "std", || {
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
		stamp: &stamp,
		reads,
		writes: &[],
	};
	if scheduled {
		step = step.scheduled();
	}
	match success {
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
const SHARED_CASES: [&str; 6] = ["transcript", "payloads", "outputs", "closed", "bounds", "checks"];

/// The cases of `tests/api.ts` that must pass, after its transcript: `owned` and `bytes`
/// check what the garbage collector frees, so only a runtime exposing it runs them.
const WEB_CASES: [&str; 7] = ["futures", "owned", "closed", "bytes", "bounds", "grown", "checks"];

/// The cases of `tests/api.ts` that break a contract, each failing with its message.
const WEB_BROKEN: [(&str, &str); 9] = [
	("moved", "Counter.get: a handle's value was moved out"),
	("boxed moved", "Node.sum: a handle's value was moved out"),
	("lent kept", "Counter is closed"),
	(
		"lent moved",
		"a closure: a call into JavaScript threw Error: Counter.intoLabel: a handle a call lent is borrowed exclusively or moved out",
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
		web().transcript,
		"{runtime}'s transcript differs from native Rust's on {WEB}"
	);
	for &case in cases {
		let run = ran(Some(case));
		assert!(run.ok, "{runtime}'s {case} failed:\n{}{}", run.stdout, run.stderr);
	}
	let payloads = ran(Some("payloads"));
	assert!(payloads.ok, "{runtime}'s payloads failed:\n{}", payloads.stderr);
	assert_eq!(
		payloads.stdout,
		undropped(&api().payloads),
		"{runtime}'s payloads differ from the native ones"
	);
	let outputs = ran(Some("outputs"));
	assert!(outputs.ok, "{runtime}'s outputs failed:\n{}", outputs.stderr);
	assert_eq!(
		outputs.stdout,
		api().outputs,
		"{runtime}'s outputs differ from the native ones"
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
	let api = api();
	let web = web();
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
	step::mirror(&api.out.join("web"), &contract.join("web"));
	install_std(&contract);
	let index = contract.join("web").join("index.ts");
	let source = std::fs::read_to_string(api.out.join("web").join("index.ts")).unwrap();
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
	step::mirror(&api.out.join("web"), &abi1.join("web"));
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
	let api = api();
	let web = web();
	let dir = scratch().join("api").join("web-instances");
	for side in ["a", "b"] {
		step::mirror(&api.out.join("web"), &dir.join(side));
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
	let files = r#""include": ["api.ts", "transcript.ts", "protocol.ts", "web/*.ts"],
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

/// Where the engine lacks `Symbol.dispose`, as stable Safari and Hermes do, `@rust2/std` defines
/// it as the registry's symbol before its classes, or the web and React Native runtimes', key a
/// method on it, even where a bundler evaluates `@rust2/std` at its first use, which `dispose.ts`
/// checks of each.
#[test]
fn web_without_dispose() {
	let runtime = manifest_dir().join("runtime");
	for entry in ["std.ts", "rt.ts", "rt.rn.ts"] {
		run(Command::new("node")
			.arg(manifest_dir().join("tests").join("dispose.ts"))
			.arg(runtime.join(entry))
			.arg(runtime.join("std.ts")));
	}
}

/// The web binding as a registry serves it: packed by npm with the module beside it,
/// installed from that tarball into a project of its own, and `tests/api.ts` importing it by
/// the package's name type-checks against its declarations alone, with no `skipLibCheck`.
/// The script's transcript runs the package's JavaScript on Node, which strips no type under
/// `node_modules`, Deno, and Bun, and `load` finds the module beside it by default.
#[test]
fn api_web_package() {
	let api = api();
	let web = web();
	let dir = scratch().join("api").join("web-package");
	let package = dir.join("package");
	step::mirror(&api.out.join("web"), &package);
	step::copy(&web.wasm, &package.join("api.wasm"));
	let manifest: serde_json::Value =
		serde_json::from_str(&std::fs::read_to_string(package.join("package.json")).unwrap()).unwrap();
	let name = manifest["name"].as_str().expect("package.json names the package");
	let npm = |dir: &Path| {
		let mut cmd = Command::new(NPM);
		cmd.current_dir(dir)
			.env("npm_config_cache", scratch().join("npm"))
			.env("npm_config_update_notifier", "false")
			.env("npm_config_fund", "false")
			.env("npm_config_audit", "false");
		cmd
	};
	let packed = run(npm(&package).args(["pack", "--silent", "--pack-destination"]).arg(&dir));
	let tarball = dir.join(String::from_utf8_lossy(&packed.stdout).trim());
	let consumer = dir.join("consumer");
	if consumer.exists() {
		std::fs::remove_dir_all(&consumer).unwrap();
	}
	// `@rust2/std` as npm packs this rust2-ffi's, which the binding depends on.
	let packed_std = run(npm(std_web())
		.args(["pack", "--silent", "--pack-destination"])
		.arg(&dir));
	let std_tarball = dir.join(String::from_utf8_lossy(&packed_std.stdout).trim());
	run(Command::new("python3")
		.arg("-I")
		.arg(manifest_dir().join("release/package.py"))
		.args(["std", "--record"])
		.arg(&std_tarball));
	let dependency = serde_json::json!({
		name: format!("file:{}", tarball.display()),
		"@rust2/std": format!("file:{}", std_tarball.display()),
	});
	step::write(
		&consumer.join("package.json"),
		serde_json::json!({ "type": "module", "private": true, "dependencies": dependency }).to_string(),
	);
	run(npm(&consumer).args(["install", "--offline", "--ignore-scripts"]));
	// What npm installed is the package's JavaScript and declarations, not its TypeScript.
	let installed = consumer.join("node_modules").join(name);
	assert!(installed.join("index.js").exists() && installed.join("index.d.ts").exists());
	assert!(installed.join("api.wasm").exists());
	assert!(
		!installed.join("index.ts").exists(),
		"the npm package ships its TypeScript"
	);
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
			ran.stdout, web.transcript,
			"{runtime}'s transcript of the package differs from native Rust's"
		);
	}
}

/// The api fixture's Node binding, `node/`, beside the addon the crate's `node` feature
/// builds as `node/api.node`, which `load` finds by default: `tests/node.ts` runs
/// `tests/api.ts`'s script and cases through it.
fn node_dir() -> &'static Path {
	static BUILT: OnceLock<PathBuf> = OnceLock::new();
	step::once(&BUILT, "node", || {
		let api = api();
		let dir = scratch().join("api").join("node");
		let target = scratch().join("api").join("glue-node");
		run(cargo()
			.args(["build", "--quiet", "--locked", "--manifest-path"])
			.arg(api.out.join("Cargo.toml"))
			.arg("--target-dir")
			.arg(&target)
			.args(["--features", "node"])
			.env("RUSTFLAGS", "-D warnings"));
		step::mirror(&api.out.join("node"), &dir.join("node"));
		step::mirror(&api.out.join("node"), &dir.join("copy"));
		install_std(&dir);
		// The library cargo builds, which Node loads by its name.
		assert_only_entries(&target.join("debug").join(PYTHON_LIB), &["napi_register_module_v1"]);
		step::copy(
			&target.join("debug").join(PYTHON_LIB),
			&dir.join("node").join("api.node"),
		);
		step::copy(&target.join("debug").join(PYTHON_LIB), &dir.join("sibling.node"));
		step::write(&dir.join("api.ts"), node_check());
		step::copy(&manifest_dir().join("tests").join("node.ts"), &dir.join("node.ts"));
		step::copy(
			&manifest_dir().join("tests").join("call-cancel.ts"),
			&dir.join("call-cancel.ts"),
		);
		step::write(&dir.join("protocol.ts"), node_protocol_script());
		step::write(
			&dir.join("transcript.ts"),
			transcript::typescript::emit(transcript(), transcript::typescript::Binding::Node),
		);
		let tsconfig = TSCONFIG
			.replace("\"web/*.ts\"", "\"node.ts\", \"node/*.ts\"")
			.replace("web/*.d.ts", "node/*.d.ts");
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

/// `tests/api.ts` importing Node's binding, its cases exported for `tests/node.ts`, which
/// loads the binding as its `main` does the web's, without its region of wasm32's items,
/// which tsc would find missing from a binding of native targets alone.
fn node_check() -> String {
	let check = binding_check("node");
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

/// `tests/protocol.ts` running its scripts through Node's binding: importing it, and loading
/// the addon beside it rather than the web's module.
fn node_protocol_script() -> String {
	let script = std::fs::read_to_string(manifest_dir().join("tests").join("protocol.ts")).unwrap();
	let load = "await api.load(await WebAssembly.compile(fs.readFileSync(process.env[\"RUST2_WASM\"]!)));";
	assert!(script.contains(load), "protocol.ts loads the module as this rewrites");
	assert!(
		script.contains("from \"./web/"),
		"protocol.ts imports the binding as this rewrites"
	);
	script
		.replace("from \"./web/", "from \"./node/")
		.replace(load, "await api.load(\"node/api.node\");")
}

/// The cases of `tests/node.ts` that must pass, each in a process of its own, besides
/// [`SHARED_CASES`]: `threads`, `workers`, and `teardown`, then `tests/api.ts`'s but `grown`,
/// as the addon's memory never grows.
const NODE_CASES: [&str; 6] = ["threads", "workers", "teardown", "futures", "owned", "bytes"];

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
			api().transcript,
			"{runtime}'s transcript differs from native Rust's"
		);
		assert_eq!(
			printed["payloads"],
			undropped(&api().payloads),
			"{runtime}'s payloads differ from the native ones"
		);
		assert_eq!(
			printed["outputs"],
			api().outputs,
			"{runtime}'s outputs differ from the native ones"
		);
		for case in NODE_CASES {
			ran(case, &[case], true);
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
/// Firefox and WebKit expose no garbage collector to a page, so they run neither `owned` nor
/// `bytes`. The script's `using` runs in WebKit as the engine has it, and lowered as `tsc` and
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
				.filter(|c| !matches!(*c, "owned" | "bytes"))
				.collect(),
		};
		let all = std::iter::once("-")
			.chain(cases.iter().copied())
			// The payloads and outputs cases, which `web_checks` runs apart from `cases`.
			.chain(["payloads", "outputs"])
			.chain(WEB_BROKEN.iter().map(|(case, _)| *case));
		let output = run(Command::new("bun")
			.arg(manifest_dir().join("tests").join("browser.ts"))
			.args([browser, lowering])
			.arg(&web.dir)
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

/// The api fixture's React Native binding on Hermes off a device: `tests/rn_host.cpp`, a
/// host installing the JSI module as React Native's TurboModule does, runs `tests/api.ts`'s
/// script, bundled from the generated TypeScript, and each case a runtime without
/// WebAssembly runs. `RUST2_HERMES` names a Hermes checkout built into its `build` at the
/// tag React Native's release pins, as the flake's `hermes` lays one out.
#[test]
#[ignore = "needs Hermes: just ffi react-native-host"]
fn api_react_native_host() {
	let hermes = PathBuf::from(std::env::var_os("RUST2_HERMES").expect("RUST2_HERMES names a built Hermes checkout"));
	let build = hermes.join("build");
	let api = api();
	let dir = scratch().join("api").join("react-native");
	step::mirror(&api.out.join("react-native"), &dir.join("react-native"));
	let sibling = package(
		"sibling",
		&[(
			"src/lib.rs",
			"/// Wait for the caller's future.\npub async fn wait(gate: impl std::future::Future<Output = ()> + Send) {\n\tgate.await;\n}\n",
		)],
	);
	let out = scratch_export(&sibling, &[], &["--", "--offline"]);
	let sibling_build = dir.join("glue-sibling");
	run(cargo()
		.args(["build", "--quiet", "--locked", "--manifest-path"])
		.arg(out.join("Cargo.toml"))
		.arg("--target-dir")
		.arg(&sibling_build)
		.env("RUSTFLAGS", "-D warnings"));
	step::mirror(&out.join("react-native"), &dir.join("sibling"));
	install_std(&dir);
	step::write(
		&dir.join("transcript.ts"),
		transcript::typescript::emit(transcript(), transcript::typescript::Binding::ReactNative),
	);
	step::write(&dir.join("api.ts"), binding_check("react-native"));
	step::copy(
		&manifest_dir().join("tests").join("react-native.ts"),
		&dir.join("entry.ts"),
	);
	for script in ["call-cancel.ts", "call-cancel.rn.ts"] {
		step::copy(&manifest_dir().join("tests").join(script), &dir.join(script));
	}
	// What `load` reaches of React Native only where no host installed the module.
	step::write(
		&dir.join("react-native-stub.ts"),
		"export const TurboModuleRegistry = {\n\tgetEnforcing(name: string): never {\n\t\tthrow new Error(`no TurboModule ${name} off React Native`);\n\t},\n};\nexport type TurboModule = object;\n",
	);
	// Hermes takes a script, not modules, and lacks async generators. Sloppy, as React
	// Native's Babel preset compiles a module, and with classes and private fields as Hermes
	// runs them, as `rn-program` bundles moq's.
	for (entry, bundle) in [("entry.ts", "bundle.js"), ("call-cancel.rn.ts", "call-cancel.js")] {
		run(Command::new("esbuild")
			.args([
				entry,
				"--bundle",
				"--format=iife",
				"--target=es2022",
				"--supported:async-generator=false",
				"--alias:react-native=./react-native-stub.ts",
				"--log-level=error",
			])
			.arg(format!("--outfile={bundle}"))
			.current_dir(&dir));
	}
	let host = dir.join("rn-host");
	let cpp = dir.join("react-native").join("cpp");
	let sibling_cpp = dir.join("sibling").join("cpp");
	let mut cmd = Command::new(std::env::var_os("CXX").unwrap_or_else(|| "c++".into()));
	cmd.args([
		"-std=c++17",
		"-g",
		"-Wall",
		"-Wextra",
		"-Werror",
		"-DRUST2_ON_JS_THREAD",
		"-DRUST2_PREFIX_NS=rust2_api",
		"-DRUST2_GLOBAL=\"__rust2_api\"",
		"-DRUST2_HEADER=\"api_jsi.h\"",
		"-DRUST2_TEST_SIBLING",
	])
	.arg("-I")
	.arg(api.out.join("include"))
	.arg("-I")
	.arg(out.join("include"))
	.arg("-I")
	.arg(&cpp)
	.arg("-I")
	.arg(&sibling_cpp);
	for include in [
		hermes.join("API"),
		hermes.join("API/jsi"),
		hermes.join("public"),
		hermes.join("include"),
	] {
		cmd.arg("-isystem").arg(include);
	}
	cmd.arg("-isystem")
		.arg(build.join("lib/config"))
		.arg(cpp.join("api_jsi.cpp"))
		.arg(sibling_cpp.join("sibling_jsi.cpp"))
		.arg(manifest_dir().join("tests").join("rn_host.cpp"))
		.arg("-o")
		.arg(&host)
		.arg(build.join("lib").join(shared("hermesvm")))
		.arg(build.join("jsi").join("libjsi.a"))
		.arg(api.staticlib())
		.arg(sibling_build.join("debug/libsibling.a"))
		.args(&api.native)
		.arg(format!("-Wl,-rpath,{}", build.join("lib").display()));
	run(&mut cmd);
	// Each run is bounded here, as one stuck in JavaScript never reaches the host's own check
	// that nothing is left to run. The allocator poisons what is freed, glibc's or macOS's,
	// so a read after a free crashes rather than find the bytes still there: glibc's with
	// no thread cache, whose frees it leaves unpoisoned.
	let hermes = |args: &[&str], what: &str| -> Ran {
		let out = output(
			Command::new("timeout")
				.args(["--kill-after=10", "300"])
				.arg(&host)
				.args(args)
				.env("GLIBC_TUNABLES", "glibc.malloc.tcache_count=0:glibc.malloc.perturb=165")
				.env("MallocScribble", "1")
				.current_dir(&dir),
		);
		let ran = Ran::from(out.clone());
		assert!(
			!matches!(out.status.code(), Some(124 | 137)),
			"Hermes's {what} ran past 300 s:\n{}{}",
			ran.stdout,
			ran.stderr
		);
		ran
	};
	let script = |case: Option<&str>| -> Ran {
		let mut args = vec!["bundle.js"];
		args.extend(case);
		hermes(&args, case.unwrap_or("transcript"))
	};
	let transcript = script(None);
	assert!(transcript.ok, "Hermes's transcript failed:\n{}", transcript.stderr);
	assert_eq!(
		transcript.stdout, api.transcript,
		"Hermes's transcript differs from native Rust's"
	);
	for case in REACT_NATIVE_CASES {
		let run = script(Some(case));
		assert!(run.ok, "Hermes's {case} failed:\n{}{}", run.stdout, run.stderr);
	}
	let sibling = hermes(&["call-cancel.js"], "sibling cancellation");
	assert!(
		sibling.ok,
		"Hermes's sibling cancellation failed:\n{}{}",
		sibling.stdout, sibling.stderr
	);
	let payloads = script(Some("payloads"));
	assert!(payloads.ok, "Hermes's payloads failed:\n{}", payloads.stderr);
	assert_eq!(
		payloads.stdout,
		undropped(&api.payloads),
		"Hermes's payloads differ from the native ones"
	);
	let outputs = script(Some("outputs"));
	assert!(outputs.ok, "Hermes's outputs failed:\n{}", outputs.stderr);
	assert_eq!(
		outputs.stdout, api.outputs,
		"Hermes's outputs differ from the native ones"
	);
	// A reload: the runtime destroyed with what the module holds of it, and the module
	// installed again in a new one.
	let reload = hermes(&["--reload", "bundle.js"], "reload");
	// What the first runtime still holds as it goes is left alone, even what calls into
	// JavaScript as it drops.
	let held = hermes(&["--reload", "bundle.js", "collected"], "collected reload");
	assert!(
		held.ok,
		"Hermes's collected reload failed:\n{}{}",
		held.stdout, held.stderr
	);
	assert!(reload.ok, "Hermes's reload failed:\n{}", reload.stderr);
	assert_eq!(
		reload.stdout,
		api.transcript.repeat(2),
		"Hermes's reload differs from native Rust's transcript twice"
	);
	// Each fails with the web's message, but a panic, which aborts rather than trapping, so
	// `later poll trapped` gets no further.
	for (case, message) in WEB_BROKEN {
		let run = script(Some(case));
		assert!(!run.ok, "Hermes's {case} did not fail");
		assert!(run.stderr.contains(message), "Hermes's {case} printed {}", run.stderr);
	}
}

/// The api fixture's React Native package in a new React Native app, built for release, on
/// the 64-bit Android device adb reaches: the package as `npm pack` makes it of the export,
/// with the library the NDK builds for the device's ABI in its `libs/`, autolinked as an
/// app's dependency is. Launched once with each case, the app logs what `tests/api.ts`'s
/// script prints, which must be what native Rust prints there, and passes each case React
/// Native runs; one breaking a contract aborts the app, as `api_react_native_host` checks.
#[test]
#[ignore = "needs the Android SDK and NDK, cargo-ndk, Node, the network, and a device: just ffi react-native-android"]
fn api_react_native_android() {
	const DEVICE: &str = "/data/local/tmp/rust2-ffi";
	let sdk = PathBuf::from(std::env::var_os("ANDROID_HOME").expect("ANDROID_HOME names the Android SDK"));
	let adb = sdk.join("platform-tools").join("adb");
	let dir = scratch().join("api").join("react-native-android");
	let abi = run(Command::new(&adb).args(["shell", "getprop", "ro.product.cpu.abi"]));
	let abi = String::from_utf8_lossy(&abi.stdout).trim().to_string();
	// 64-bit, whose `usize` the transcript's React Native script spells as wide.
	let target = match abi.as_str() {
		"arm64-v8a" => "aarch64-linux-android",
		"x86_64" => "x86_64-linux-android",
		abi => panic!("the test runs on a 64-bit Android ABI, not {abi}"),
	};
	let out = react_native_export(&dir, target);
	let ndk = |cmd: &mut Command| {
		cmd.args([
			"ndk",
			"--target",
			&abi,
			"--platform",
			"24",
			"build",
			"--quiet",
			"--locked",
		]);
	};
	let mut glue = cargo();
	ndk(&mut glue);
	run(glue.arg("--target-dir").arg(dir.join("glue")).current_dir(&out));
	let mut script = cargo();
	ndk(&mut script);
	run(script
		.args(TRANSCRIPT)
		.arg(dir.join("transcript"))
		.current_dir(fixtures_dir()));
	run(Command::new(&adb).args(["shell", "rm", "-rf", DEVICE, "&&", "mkdir", "-p", DEVICE]));
	run(Command::new(&adb)
		.arg("push")
		.arg(dir.join("transcript").join(target).join("debug/examples/transcript"))
		.arg(DEVICE));
	let native = run(Command::new(&adb).args(["shell", &format!("{DEVICE}/transcript")]));
	let native = String::from_utf8_lossy(&native.stdout).into_owned();

	let package = out.join("react-native");
	step::copy(
		&dir.join("glue").join(target).join("debug").join("libapi.a"),
		&package.join("libs/android").join(&abi).join("libapi.a"),
	);
	let app = react_native_app(&dir, &package);
	step::copy(
		&manifest_dir().join("tests/react-native-app/MainActivity.kt"),
		&app.join("android/app/src/main/java/dev/rust2/consumer/MainActivity.kt"),
	);
	run(Command::new(app.join("android").join("gradlew"))
		.args([
			"assembleRelease",
			"--quiet",
			&format!("-PreactNativeArchitectures={abi}"),
		])
		.current_dir(app.join("android")));
	run(Command::new(&adb)
		.args(["install", "-r", "--no-streaming"])
		.arg(app.join("android/app/build/outputs/apk/release/app-release.apk")));

	// Each case in an app of its own, read from the log as it arrives, bounded by the
	// device-side timeout.
	react_native_cases(&native, &abi, |case| {
		run(Command::new(&adb).args(["shell", "am", "force-stop", "dev.rust2.consumer"]));
		run(Command::new(&adb).args(["logcat", "-c"]));
		let reader = Command::new(&adb)
			.args([
				"shell",
				"timeout",
				"300",
				"logcat",
				"-s",
				"ReactNativeJS:V",
				"-v",
				"raw",
			])
			.stdout(std::process::Stdio::piped())
			.spawn()
			.unwrap();
		let mut start = Command::new(&adb);
		start.args(["shell", "am", "start", "-n", "dev.rust2.consumer/.MainActivity"]);
		if let Some(case) = case {
			start.args(["--es", "case", &format!("'{case}'")]);
		}
		run(&mut start);
		react_native_log(reader)
	});
}

/// `api_react_native_android`'s check on the iOS simulator booted, of the host's
/// architecture: the package's XCFramework holds the library built for it, which CocoaPods
/// vendors, and its podspec's `+load` registers the TurboModule.
#[test]
#[ignore = "needs macOS, Xcode, CocoaPods, a booted iOS simulator, Node, and the network: just ffi react-native-ios"]
fn api_react_native_ios() {
	let (target, arch) = match std::env::consts::ARCH {
		"aarch64" => ("aarch64-apple-ios-sim", "arm64"),
		"x86_64" => ("x86_64-apple-ios", "x86_64"),
		arch => panic!("no iOS simulator runs on {arch}"),
	};
	let dir = scratch().join("api").join("react-native-ios");
	let out = react_native_export(&dir, target);
	run(cargo()
		.args(["build", "--quiet", "--locked", "--target", target, "--target-dir"])
		.arg(dir.join("glue"))
		.current_dir(&out));
	run(cargo()
		.args(["build", "--target", target])
		.args(TRANSCRIPT)
		.arg(dir.join("transcript"))
		.current_dir(fixtures_dir()));
	let simctl = || {
		let mut cmd = Command::new("xcrun");
		cmd.arg("simctl");
		cmd
	};
	let native = run(simctl()
		.args(["spawn", "booted"])
		.arg(dir.join("transcript").join(target).join("debug/examples/transcript")));
	let native = String::from_utf8_lossy(&native.stdout).into_owned();

	let package = out.join("react-native");
	let framework = package.join("libs/ios/api.xcframework");
	let _ = std::fs::remove_dir_all(&framework);
	run(Command::new("xcodebuild")
		.args(["-create-xcframework", "-library"])
		.arg(dir.join("glue").join(target).join("debug").join("libapi.a"))
		.arg("-output")
		.arg(&framework));
	let app = react_native_app(&dir, &package);
	let ios = app.join("ios");
	run(Command::new("pod").args(["install", "--silent"]).current_dir(&ios));
	let built = dir.join("xcode");
	run(Command::new("xcodebuild")
		.args([
			"-workspace",
			"Consumer.xcworkspace",
			"-scheme",
			"Consumer",
			"-configuration",
			"Release",
		])
		.args([
			"-sdk",
			"iphonesimulator",
			"-quiet",
			&format!("ARCHS={arch}"),
			"-derivedDataPath",
		])
		.arg(&built)
		.arg("build")
		.current_dir(&ios));
	run(simctl()
		.args(["install", "booted"])
		.arg(built.join("Build/Products/Release-iphonesimulator/Consumer.app")));

	// The case as a launch argument, which iOS puts in the app's `NSUserDefaults` for
	// `index.js` to read; the log streamed from before the launch, ended by Perl's alarm,
	// through a terminal of `script`'s, as `log stream` buffers what it writes to a pipe.
	// `script` ends at its input's end, so that input stays open until the case's does.
	react_native_cases(&native, target, |case| {
		let mut reader = Command::new("perl")
			.args(["-e", "alarm shift; exec @ARGV", "300", "script", "-q", "/dev/null"])
			.args(["xcrun", "simctl", "spawn", "booted", "log", "stream"])
			.args(["--level", "info", "--style", "compact", "--predicate"])
			.arg("subsystem == \"com.facebook.react.log\" AND category == \"javascript\"")
			.stdin(std::process::Stdio::piped())
			.stdout(std::process::Stdio::piped())
			.spawn()
			.unwrap();
		let input = reader.stdin.take();
		let mut lines = std::io::BufRead::lines(std::io::BufReader::new(reader.stdout.take().unwrap()));
		// The line it prints as it starts reading the log, a second or more before the app's
		// first: a launch that beat it would fail the transcript, not pass.
		let mut before = String::new();
		loop {
			let line = lines.next().map(Result::unwrap);
			let line = line.unwrap_or_else(|| panic!("the log stream ended before it started:\n{before}"));
			if line.starts_with("Filtering the log data") {
				break;
			}
			before.push_str(&line);
			before.push('\n');
		}
		let mut launch = simctl();
		launch.args(["launch", "--terminate-running-process", "booted", "dev.rust2.consumer"]);
		if let Some(case) = case {
			launch.args(["-case", case]);
		}
		run(&mut launch);
		let ran = react_native_lines(lines.map(|line| line.map(|line| octal_unescaped(&line))));
		drop(input);
		let _ = reader.kill();
		let _ = reader.wait();
		ran
	});
}

/// `line` as the app logged it, from `log`'s spelling, which writes each backslash as `\134`,
/// so that every backslash it shows starts three octal digits.
fn octal_unescaped(line: &str) -> String {
	let mut bytes = Vec::with_capacity(line.len());
	let mut rest = line.as_bytes();
	while let Some((&b, tail)) = rest.split_first() {
		if b == b'\\' {
			let digits = tail.get(..3).and_then(|d| std::str::from_utf8(d).ok());
			let byte = digits.and_then(|d| u8::from_str_radix(d, 8).ok());
			bytes.push(byte.unwrap_or_else(|| panic!("log's escape is three octal digits: {line}")));
			rest = &tail[3..];
		} else {
			bytes.push(b);
			rest = tail;
		}
	}
	String::from_utf8(bytes).expect("the app logs UTF-8")
}

/// What builds the api fixture's transcript example, up to its target dir.
const TRANSCRIPT: [&str; 7] = [
	"--package",
	"api-fixture",
	"--example",
	"transcript",
	"--features",
	"doubled",
	"--target-dir",
];

/// The api fixture exported for `target` to `dir/out`.
fn react_native_export(dir: &Path, target: &str) -> PathBuf {
	let out = dir.join("out");
	let _ = std::fs::remove_dir_all(&out);
	export("api", &out, &[target], &API_CARGO);
	out
}

/// A new React Native app in `dir`, depending on the packed `package`, which runs
/// `tests/react-native.ts` and its checks over the package. `tests/react-native-app`'s
/// `package-lock.json` pins every npm package the app installs, as `Cargo.lock` pins the
/// crates: the app's own, and the CLI and template that make it, so no install resolves
/// afresh from the registry, and only the reviewed tree's scripts run. A React Native bump
/// regenerates both: the new template's `package.json` with the two devDependencies this one
/// adds to it, then `npm install --package-lock-only`.
fn react_native_app(dir: &Path, package: &Path) -> PathBuf {
	let files = manifest_dir().join("tests").join("react-native-app");
	let manifest = files.join("package.json");
	let lock = files.join("package-lock.json");
	let pinned: serde_json::Value = serde_json::from_slice(&std::fs::read(&manifest).unwrap()).unwrap();
	let ci = |dir: &Path| {
		step::copy(&manifest, &dir.join("package.json"));
		step::copy(&lock, &dir.join("package-lock.json"));
		run(Command::new(NPM).args(["ci", "--silent"]).current_dir(dir));
	};
	let packed = run(Command::new(NPM)
		.args(["pack", "--silent", "--pack-destination"])
		.arg(dir)
		.arg(package));
	let tarball = dir.join(String::from_utf8_lossy(&packed.stdout).trim());
	// `@rust2/std` as npm packs this rust2-ffi's, which the package depends on.
	let packed_std = run(Command::new(NPM)
		.args(["pack", "--silent", "--pack-destination"])
		.arg(dir)
		.arg(std_web()));
	let std_tarball = dir.join(String::from_utf8_lossy(&packed_std.stdout).trim());
	let app = dir.join("Consumer");
	if !app.exists() {
		// The pinned CLI makes the app of the pinned template, both installed apart from it,
		// and the app takes its place once checked, so a rerun never skips the check.
		let tools = dir.join("tools");
		ci(&tools);
		let made = tools.join("Consumer");
		step::remove(&made);
		let modules = tools.join("node_modules").join("@react-native-community");
		run(Command::new("node")
			.arg(modules.join("cli/build/bin.js"))
			.args(["init", "Consumer", "--version"])
			.arg(pinned["dependencies"]["react-native"].as_str().unwrap())
			.arg("--template")
			.arg(modules.join("template"))
			.args([
				"--skip-install",
				"--skip-git-init",
				"--install-pods",
				"false",
				"--package-name",
				"dev.rust2.consumer",
			])
			.current_dir(&tools));
		// The pinned manifest is the template's with the packages the check adds.
		let template: serde_json::Value =
			serde_json::from_slice(&std::fs::read(made.join("package.json")).unwrap()).unwrap();
		for (section, packages) in ["dependencies", "devDependencies"].map(|s| (s, &template[s])) {
			for (name, version) in packages.as_object().unwrap() {
				assert_eq!(
					&pinned[section][name], version,
					"tests/react-native-app/package.json pins the template's {section} {name}"
				);
			}
		}
		std::fs::rename(&made, &app).unwrap();
		step::remove(&tools);
	}
	ci(&app);
	// The packed packages beside the pinned tree, whose `--offline` resolves nothing more.
	run(Command::new(NPM)
		.args(["install", "--silent", "--offline"])
		.arg(&std_tarball)
		.arg(&tarball)
		.current_dir(&app));
	step::copy(&files.join("index.js"), &app.join("index.js"));
	step::copy(&files.join("babel.config.js"), &app.join("babel.config.js"));
	let check = app.join("check");
	let imported = |ts: &str| package_imports(ts, "api-fixture");
	step::write(
		&check.join("transcript.ts"),
		imported(&transcript::typescript::emit(
			transcript(),
			transcript::typescript::Binding::ReactNative,
		)),
	);
	step::write(&check.join("api.ts"), imported(&binding_check("react-native")));
	step::write(
		&check.join("entry.ts"),
		imported(&std::fs::read_to_string(manifest_dir().join("tests").join("react-native.ts")).unwrap()),
	);
	app
}

/// The app's transcript, launched by `launch`, must be native Rust's on `on`, and each case
/// must pass.
fn react_native_cases(native: &str, on: &str, mut launch: impl FnMut(Option<&str>) -> Ran) {
	let transcript = launch(None);
	assert!(transcript.ok, "the app's transcript failed:\n{}", transcript.stderr);
	assert_eq!(
		transcript.stdout, native,
		"the app's transcript differs from native Rust's on {on}"
	);
	for name in REACT_NATIVE_CASES {
		let ran = launch(Some(name));
		assert!(ran.ok, "the app's {name} failed:\n{}{}", ran.stdout, ran.stderr);
	}
}

/// What the app logged through `reader`'s output, to its exit.
fn react_native_log(mut reader: std::process::Child) -> Ran {
	let lines = std::io::BufRead::lines(std::io::BufReader::new(reader.stdout.take().unwrap()));
	let ran = react_native_lines(lines);
	let _ = reader.kill();
	let _ = reader.wait();
	ran
}

/// The app's run, of the log lines `index.js` marks, to the one that says it exited.
fn react_native_lines(lines: impl Iterator<Item = std::io::Result<String>>) -> Ran {
	let (mut stdout, mut stderr, mut code) = (String::new(), String::new(), None);
	for line in lines {
		let line = line.unwrap();
		// A terminal's line ends in `\r\n`.
		let line = line.strip_suffix('\r').unwrap_or(&line);
		let marked = |mark: &str| line.find(mark).map(|at| &line[at + mark.len()..]);
		if let Some(exit) = marked("rust2| exit ") {
			code = exit.trim().parse::<i32>().ok();
			break;
		} else if let Some(text) = marked("rust2| ") {
			stdout.push_str(text);
			stdout.push('\n');
		} else {
			// What the app wrote to stderr, then React Native's own lines, for a failure to show.
			stderr.push_str(marked("rust2! ").unwrap_or(line));
			stderr.push('\n');
		}
	}
	Ran {
		ok: code == Some(0),
		stdout,
		stderr,
	}
}

/// `ts` importing the package `package` where it imports the binding beside it.
fn package_imports(ts: &str, package: &str) -> String {
	let ts = ts.replace("\"./react-native/index.ts\"", &format!("\"{package}\""));
	let mut out = String::new();
	let mut rest = ts.as_str();
	while let Some(at) = rest.find("\"./react-native/") {
		out.push_str(&rest[..at]);
		let module = &rest[at + "\"./react-native/".len()..];
		let end = module.find(".ts\"").expect("an import of the binding ends in .ts");
		let _ = write!(out, "\"{package}/{}\"", &module[..end]);
		rest = &module[end + ".ts\"".len()..];
	}
	out.push_str(rest);
	out
}

/// The cases React Native runs after its transcript: `tests/react-native.ts`'s own, and
/// `tests/api.ts`'s but `grown`'s memory and a load's, which are WebAssembly's.
const REACT_NATIVE_CASES: [&str; 27] = [
	"word",
	"interleaved",
	"reentered",
	"lent",
	"badged",
	"joined",
	"uncancelled",
	"abandoned",
	"foreign",
	"sliced",
	"faked",
	"written",
	"refused",
	"replaced",
	"cancelled",
	"woken",
	"redisposed",
	"collected",
	"reinstalled",
	"forged",
	"kept",
	"futures",
	"owned",
	"closed",
	"bytes",
	"bounds",
	"checks",
];

/// `tests/api.ts` importing the binding in `dir` beside it instead of the web's, without the
/// web's glue or its `main`, its cases exported for a script loading the binding as its
/// `main` does the web's, such as `tests/react-native.ts`.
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
/// ES2024 a binding needs, as Node runs it, with no ambient types but the DOM's and Node's.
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
		"skipLibCheck": true,
		"types": []
	},
	"include": ["api.ts", "transcript.ts", "protocol.ts", "web/*.ts"],
	"exclude": ["web/*.d.ts"]
}
"#;

/// What `tsc` checks a caller of the web binding's npm package with: as `TSCONFIG`, but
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
		"types": []
	},
	"include": ["api.ts", "transcript.ts"]
}
"#;

/// The generated Dart of a small API, which uses little of the runtime and of what the
/// generator writes per type, analyzes with no issue as well: nothing it leaves unused stays.
#[test]
fn dart_small_api_lints() {
	let dir = scratch().join("edge").join("dart");
	let out = scratch().join("edge").join("out");
	export("edge", &out, &[WASM, host()], &[]);
	let lint = dir.join("lint");
	dart_lint_dir(&lint);
	step::write(
		&lint.join("edge.dart"),
		std::fs::read_to_string(out.join("dart/lib/edge.dart")).unwrap(),
	);
	let step = Step {
		stamp: &dir.join("analyze.stamp"),
		reads: &[&lint, &std_dart()],
		writes: &[],
	};
	step.run(Command::new("dart").args(["analyze", "--fatal-infos"]).arg(&lint));
}

/// The generated Dart, analyzed with no issue, runs `tests/api.dart`'s script, which prints
/// the native transcript, then its futures, what closing and the garbage collector free,
/// and each contract it fails loud on, and a Dart file of another contract fails to load.
#[test]
fn api_dart() {
	let api = api();
	let dir = scratch().join("api").join("dart");
	let generated = api.out.join("dart/lib");
	// The analyzer reads its options from the analyzed directory, so analyze a copy with them.
	let lint = dir.join("lint");
	dart_lint_dir(&lint);
	step::write(
		&lint.join("api.dart"),
		std::fs::read_to_string(generated.join("api.dart")).unwrap(),
	);
	let step = Step {
		stamp: &dir.join("analyze.stamp"),
		reads: &[&lint, &std_dart()],
		writes: &[],
	};
	step.run(Command::new("dart").args(["analyze", "--fatal-infos"]).arg(&lint));
	// What looks like a leaf but reaches user code, loops, or reads a static is no leaf
	// call. The script catches a hand-written `PartialEq`, method, or `Deref`; a getter's
	// drain it cannot, as a home drains each drop queued for it at once, apart from any
	// call. Nor is one walking a length the caller picks, which would stall the isolate
	// group's collector until it returns.
	let code = std::fs::read_to_string(generated.join("api.dart")).unwrap();
	let leaf = |symbol: &str| code.contains(&format!("(symbol: '{symbol}', isLeaf: true)"));
	assert!(
		[
			"api_Plain_eq",
			"api_Plain_hash",
			"api_Plain_n_get",
			"api_Plain_n_set",
			"api_Plain_count",
			"api_Plain_recount",
			"api_Wrapped_n_get",
			"api_Wrapped_n_set",
			"api_Wrapped_count",
			"api_Wrapped_recount",
			"api_contract"
		]
		.into_iter()
		.all(leaf),
		"a leaf is a leaf call"
	);
	assert!(
		[
			"api_Hooked_eq",
			"api_Forged_eq",
			"api_Pinned_value_get",
			"api_Part_value_get",
			"api_Part_eq",
			"api_Part_hash",
			"api_Labeled_eq",
			"api_Labeled_hash",
			"api_Plain_steps",
			"api_Buffer_blank",
			"api_Plain_locals",
			"api_Hooked_count",
			"api_Guarded_n_get",
			"api_Guarded_count"
		]
		.into_iter()
		.all(|symbol| !leaf(symbol)),
		"a call reaching user code or walking a caller's length is no leaf call"
	);
	let lib = api.lib.join(PYTHON_LIB);
	// The test and its script, as the release builder takes them, and an entry beside them
	// that imports the test, as the script does, so both name the one library.
	let checks = dir.join("checks");
	step::copy(
		&manifest_dir().join("tests").join("api.dart"),
		&checks.join("check.dart"),
	);
	step::write(&checks.join("transcript.dart"), transcript::dart::emit(transcript()));
	let main = checks.join("main.dart");
	step::write(
		&main,
		"import 'check.dart' as test;\n\nFuture<void> main(List<String> args) => test.main(args);\n",
	);
	let exe = dart_compile("api", &dir, &generated, &lib, &main, &[("checks", &checks)]);
	let dart = run(&mut dart_run(&exe, &[]));
	assert_eq!(
		printed(&dart),
		api.transcript,
		"the Dart transcript differs from the native one"
	);
	// What only wasm32 has, a program of its own, which the test leaves out so that it
	// compiles against the release builder's export, which has no wasm32.
	let targets = dart_compile(
		"api",
		&dir,
		&generated,
		&lib,
		&manifest_dir().join("tests").join("targets.dart"),
		&[],
	);
	run(&mut dart_run(&targets, &[]));
	for case in ["checks", "futures", "owned", "closed", "bytes", "bounds", "leaf"] {
		run(&mut dart_run(&exe, &[case]));
	}
	// What `within` and the others make of Dart futures: the native lines, but the drops,
	// which a Dart future cannot observe.
	let payloads = run(&mut dart_run(&exe, &["payloads"]));
	let native = undropped(&api.payloads);
	assert_eq!(
		printed(&payloads),
		native,
		"the Dart payloads differ from the native ones"
	);
	let outputs = run(&mut dart_run(&exe, &["outputs"]));
	assert_eq!(
		printed(&outputs),
		api.outputs,
		"the Dart outputs differ from the native ones"
	);
	// The protocol scripts, through `tests/protocol.dart`.
	let protocol = protocol_dart(api, &dir);
	protocol::check_all(
		&scratch().join("api").join("protocol").join("dart"),
		&protocol::scripts(0, DART_PROTOCOL_SEEDS, PROTOCOL_STEPS, protocol::Profile::DART),
		&[&protocol, &api.lib.join(PYTHON_LIB)],
		|| dart_run(&protocol, &[]),
	);
	for (case, message) in [
		("moved", "Bad state: Counter.get: a handle's value was moved out"),
		("boxed moved", "Bad state: Node.sum: a handle's value was moved out"),
		("lent kept", "Bad state: Counter is closed"),
		(
			"lent moved",
			"Bad state: Counter.intoLabel: a handle a call lent is borrowed exclusively or moved out",
		),
		("callback threw", "api::Log::log: a call into Dart threw"),
		(
			"closure threw",
			"a closure: a call into Dart threw Bad state: a poll failed",
		),
		(
			"reader threw",
			"a reader's seek: a call into Dart threw Bad state: a seek failed",
		),
		("outlived", concat!("Bad state: ", outlived!("Meter.count"))),
		("isolate exited", "the Dart isolate it calls into has exited"),
	] {
		let output = dart_run(&exe, &[case]).output().unwrap();
		failed(&output, &format!("Dart {case}"));
		let stderr = String::from_utf8_lossy(&output.stderr);
		assert!(stderr.contains(message), "Dart {case} printed {stderr}");
	}

	// The same Dart, with another contract than the library's in place of its own, refuses
	// it at the first call.
	let source = std::fs::read_to_string(generated.join("api.dart")).unwrap();
	let at = source.find("contract() == 0x").expect("the Dart checks its contract") + "contract() == 0x".len();
	let mut mismatched = source.clone();
	let digit = if &source[at..at + 1] == "0" { "1" } else { "0" };
	mismatched.replace_range(at..at + 1, digit);
	// The package apart from the program's directory, which its build writes into.
	let contract = dir.join("contract");
	let package = contract.join("package");
	step::write(&package.join("api.dart"), mismatched);
	let main = contract.join("main.dart");
	step::write(
		&main,
		"import 'package:api/api.dart' as api;\n\nvoid main() => api.dropped();\n",
	);
	let exe = dart_compile("api", &contract, &package, &lib, &main, &[]);
	let output = dart_run(&exe, &[]).output().unwrap();
	failed(&output, "a mismatched contract");
	let stderr = String::from_utf8_lossy(&output.stderr);
	assert!(
		stderr.contains("api.dart and the library are from different builds"),
		"a mismatched contract printed {stderr}"
	);
}

/// The gate's Dart protocol scripts, fewer than C's, as each step costs Dart more.
const DART_PROTOCOL_SEEDS: u64 = 100;

/// `tests/protocol.dart`, compiled in `dir` against the api fixture's Dart.
fn protocol_dart(api: &Api, dir: &Path) -> PathBuf {
	dart_compile(
		"api",
		dir,
		&api.out.join("dart/lib"),
		&api.lib.join(PYTHON_LIB),
		&manifest_dir().join("tests").join("protocol.dart"),
		&[],
	)
}

/// Longer Dart protocol scripts from other seeds, as the nightly runs them.
#[test]
#[ignore = "slow: just ffi protocol"]
fn api_dart_protocol_nightly() {
	let api = api();
	let protocol = protocol_dart(api, &scratch().join("api").join("dart"));
	protocol::check_all(
		&scratch().join("api").join("protocol").join("dart-nightly"),
		&protocol::scripts(PROTOCOL_SEEDS, 2000, 400, protocol::Profile::DART),
		&[&protocol, &api.lib.join(PYTHON_LIB)],
		|| dart_run(&protocol, &[]),
	);
}

/// `main` compiled into a kernel snapshot in `dir`, importing the generated Dart in
/// `package` as `package:<name>/<name>.dart`, whose native asset is the shared library
/// `lib`: as a package's build hook would bundle it, which `dart compile` has no flag for.
/// Each of `others` is a package of its own, by its name and its directory.
fn dart_compile(name: &str, dir: &Path, package: &Path, lib: &Path, main: &Path, others: &[(&str, &Path)]) -> PathBuf {
	let (mut cmd, kernel) = dart_kernel(name, dir, package, lib, main, others);
	// The snapshot names the library by path, so a change to it rebuilds nothing.
	let mut reads: Vec<&Path> = vec![
		main,
		package,
		&kernel.std,
		&kernel.config,
		&kernel.assets,
		&kernel.version,
	];
	reads.extend(others.iter().map(|(_, root)| *root));
	let step = Step {
		stamp: &step::stamp(&kernel.dill),
		reads: &reads,
		writes: &[&kernel.dill],
	};
	step.run(&mut cmd);
	kernel.dill
}

/// What a Dart kernel compile reads and writes besides its program and package.
struct Kernel {
	/// rust2-std's Dart package, which the package config names.
	std: PathBuf,
	config: PathBuf,
	assets: PathBuf,
	/// The SDK's version file, which keys a rebuild on the SDK.
	version: PathBuf,
	dill: PathBuf,
}

/// The compile of `main` to a kernel snapshot in `dir`, against the package `name` at
/// `package` and its native library `lib`, and each of `others`, with the package config
/// and native assets it reads written.
fn dart_kernel(
	name: &str,
	dir: &Path,
	package: &Path,
	lib: &Path,
	main: &Path,
	others: &[(&str, &Path)],
) -> (Command, Kernel) {
	let sdk = real(&which("dart"))
		.parent()
		.and_then(Path::parent)
		.expect("dart is in the SDK's bin")
		.to_path_buf();
	// Each program's own, as two compiled in one directory at once would race on one.
	let stem = main.file_stem().unwrap().to_string_lossy();
	let config = dir.join(format!("{stem}.package_config.json"));
	let std = std_dart();
	let packages: Vec<String> = [(name, package), ("rust2_std", std.as_path())]
		.into_iter()
		.chain(others.iter().copied())
		.map(|(name, root)| {
			let root = url(root);
			format!("{{\"name\": \"{name}\", \"rootUri\": \"{root}/\", \"packageUri\": \"./\"}}")
		})
		.collect();
	step::write(
		&config,
		format!("{{\"configVersion\": 2, \"packages\": [{}]}}\n", packages.join(", ")),
	);
	let os = match std::env::consts::OS {
		"macos" => "macos",
		"windows" => "windows",
		_ => "linux",
	};
	let arch = match std::env::consts::ARCH {
		"aarch64" => "arm64",
		_ => "x64",
	};
	let assets = dir.join(format!("{stem}.native_assets.yaml"));
	step::write(
		&assets,
		format!(
			"format-version: [1, 0, 0]\nnative-assets:\n  {os}_{arch}:\n    \"package:{name}/{name}.dart\": [absolute, {:?}]\n",
			lib.display().to_string()
		),
	);
	let dill = dir.join(format!("{stem}.dill"));
	let mut cmd = Command::new(sdk.join("bin").join(format!("dartaotruntime{EXE_SUFFIX}")));
	cmd.arg(sdk.join("bin/snapshots/gen_kernel_aot.dart.snapshot"))
		.arg("--platform")
		.arg(sdk.join("lib/_internal/vm_platform_strong.dill"))
		.arg("--packages")
		.arg(&config)
		.arg("--native-assets")
		.arg(&assets)
		.arg("-o")
		.arg(&dill)
		.arg(main);
	let kernel = Kernel {
		std,
		config,
		assets,
		version: sdk.join("version"),
		dill,
	};
	(cmd, kernel)
}

/// rust2-std's Dart package as the checkout holds it, its `lib/`, which every binding imports.
fn std_dart() -> PathBuf {
	manifest_dir().join("runtime").join("rust2_std")
}

/// `lint`, a directory of generated Dart analyzed with pub.dev's lints, given those lints
/// and the package config naming rust2-std's package, which the analyzer reads from there.
fn dart_lint_dir(lint: &Path) {
	step::write(
		&lint.join("analysis_options.yaml"),
		std::fs::read_to_string(manifest_dir().join("tests/dart_lints.yaml")).unwrap(),
	);
	step::write(
		&lint.join(".dart_tool").join("package_config.json"),
		format!(
			"{{\"configVersion\": 2, \"packages\": [{{\"name\": \"rust2_std\", \"rootUri\": \"{}/\", \"packageUri\": \"./\"}}]}}\n",
			url(&std_dart())
		),
	);
}

/// rust2-std's Dart package analyzes with pub.dev's lints, which score it.
#[test]
fn dart_std_lints() {
	let dir = scratch().join("std").join("dart");
	let lint = dir.join("lint");
	dart_lint_dir(&lint);
	let std = std_dart();
	for file in ["rust2_std.dart", "ffi.dart", "src/std.dart"] {
		step::copy(&std.join(file), &lint.join("lib").join(file));
	}
	let step = Step {
		stamp: &dir.join("analyze.stamp"),
		reads: &[&lint, &std_dart()],
		writes: &[],
	};
	step.run(Command::new("dart").args(["analyze", "--fatal-infos"]).arg(&lint));
}

/// The Dart VM running a kernel snapshot, with asserts on.
fn dart_run(dill: &Path, args: &[&str]) -> Command {
	let mut cmd = Command::new("dart");
	cmd.arg("--enable-asserts").arg(dill).args(args);
	cmd
}

/// A program on `PATH`.
fn which(name: &str) -> PathBuf {
	let path = std::env::var_os("PATH").expect("PATH is set");
	std::env::split_paths(&path)
		.map(|dir| dir.join(format!("{name}{EXE_SUFFIX}")))
		.find(|p| p.is_file())
		.unwrap_or_else(|| panic!("{name} is not on PATH"))
}

/// `path` through its links, as every tool reads it: not Windows' `\\?\` form, which
/// `canonicalize` gives and Dart's kernel compiler refuses, exiting 0 without writing.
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

/// The static libraries of the modules the generated Swift imports, swift-collections' and
/// rust2-std's `Rust2Std`, which `just ffi swift-collections` and `just ffi swift-std` build
/// beside their modules, where [`swiftc`] finds them. Built once, since two tests running a
/// recipe at once race on its checkout and build.
fn swift_libs() -> Vec<PathBuf> {
	static BUILT: OnceLock<()> = OnceLock::new();
	step::once(&BUILT, "swift-libs", || {
		for recipe in ["swift-collections", "swift-std"] {
			run(Command::new("just")
				.arg("--justfile")
				.arg(manifest_dir().join("justfile"))
				.arg(recipe));
		}
	});
	let build = collections_dir();
	["BasicContainers", "InternalCollectionsUtilities", "SpanPreview"]
		.iter()
		.map(|module| build.join(format!("lib{module}.a")))
		.chain([std_swift_dir().join("libRust2Std.a")])
		.collect()
}

fn collections_dir() -> PathBuf {
	manifest_dir().join("target").join("swift-collections").join("build")
}

/// Where `just ffi swift-std` builds `Rust2Std`.
fn std_swift_dir() -> PathBuf {
	manifest_dir().join("target").join("swift-std")
}

/// swiftc, with warnings as errors, finding the C header's module in `module`, the export's
/// `swift`, and std.h's beside the export's copy, swift-collections' in [`collections_dir`],
/// `Rust2Std` in [`std_swift_dir`], and `tests/nodump`'s, at this macOS deployment target on
/// macOS: 13 is the oldest the generated `Swift.Duration` allows.
fn swiftc(module: &Path, macos: u8) -> Command {
	let mut cmd = Command::new("swiftc");
	if cfg!(target_os = "macos") {
		let arch = match std::env::consts::ARCH {
			"aarch64" => "arm64",
			arch => arch,
		};
		cmd.arg("-target").arg(format!("{arch}-apple-macos{macos}"));
	}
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

/// The generated C# runs `tests/api.cs` with the transcript as C#, compiled by Roslyn
/// against .NET's reference assemblies and run by `dotnet`, prints the native transcript,
/// then fails loud on each broken contract and on a library of another contract. The binding
/// and the test compile at Unity's language level against .NET Standard 2.1 too, as IL2CPP
/// takes them, and its Unity half runs the same on CoreCLR.
#[test]
fn api_csharp() {
	let api = api();
	let dir = scratch().join("api").join("csharp");
	let script = generated("csharp", "Transcript.cs", &transcript::csharp::emit(transcript())).join("Transcript.cs");
	let binding = api.out.join("csharp").join("api.cs");
	// Not `api.dll`, the native library's name on Windows, which .NET would find first beside it.
	let exe = dir.join("test.dll");
	csc(
		Dotnet::Net,
		&exe,
		&[&binding, &manifest_dir().join("tests/api.cs"), &script],
	);
	// The test too, which the nightly's Unity player runs, in a directory of its own, since
	// its Rust2.Std.dll is .NET Standard's and the program's beside `exe` is .NET 10's.
	csc(
		Dotnet::Unity,
		&dir.join("unity").join("unity.dll"),
		&[
			&binding,
			&manifest_dir().join("tests/api.cs"),
			&script,
			&manifest_dir().join("tests/unity.cs"),
		],
	);
	// Unity's half of the binding, its callbacks delegates and its contract checked in
	// `Native`'s static constructor, run on CoreCLR.
	let unity = dir.join("net-unity").join("test.dll");
	csc(
		Dotnet::NetUnity,
		&unity,
		&[
			&binding,
			&manifest_dir().join("tests/api.cs"),
			&script,
			&manifest_dir().join("tests/unity.cs"),
		],
	);
	for exe in [&exe, &unity] {
		let ran = run(&mut csharp_run(exe, &[]));
		assert_eq!(
			String::from_utf8_lossy(&ran.stdout),
			api.transcript,
			"the C# transcript differs from the native one"
		);
		for case in ["checks", "futures"] {
			run(&mut csharp_run(exe, &[case]));
		}
		let payloads = run(&mut csharp_run(exe, &["payloads"]));
		assert_eq!(
			String::from_utf8_lossy(&payloads.stdout),
			api.payloads,
			"the C# payloads differ from the native ones"
		);
		let outputs = run(&mut csharp_run(exe, &["outputs"]));
		assert_eq!(
			printed(&outputs),
			api.outputs,
			"the C# outputs differ from the native ones"
		);
	}
	for (case, message) in [
		(
			"moved",
			"System.ObjectDisposedException: Cannot access a disposed object.\nObject name: 'Counter'.",
		),
		(
			"lent kept",
			"System.ObjectDisposedException: Cannot access a disposed object.\nObject name: 'Counter'.",
		),
		(
			"lent moved",
			"Counter.IntoLabel: a handle a call lent is borrowed exclusively or moved out",
		),
		("callback threw", "api::Log::log: a call into C# threw"),
		("closure threw", "a closure: a call into C# threw"),
		("reader threw", "a reader's seek: a call into C# threw"),
		("outlived", outlived!("Meter.Count")),
	] {
		let output = no_core(&mut csharp_run(&exe, &[case])).output().unwrap();
		failed(&output, &format!("C# {case}"));
		// An exception's message breaks its lines as the platform does.
		let stderr = String::from_utf8_lossy(&output.stderr).replace("\r\n", "\n");
		assert!(stderr.contains(message), "C# {case} printed {stderr}");
	}

	// The same C#, with another contract than the library's in place of its own, refuses it
	// at its first call.
	let source = std::fs::read_to_string(&binding).unwrap();
	let at = source.find("Contract = 0x").expect("the C# checks its contract") + "Contract = 0x".len();
	let mut mismatched = source.clone();
	let digit = if &source[at..at + 1] == "0" { "1" } else { "0" };
	mismatched.replace_range(at..at + 1, digit);
	let contract = dir.join("contract");
	step::write(&contract.join("api.cs"), mismatched);
	// Non-dumpable before the check fails, as `Fail` in `tests/api.cs` is. PR_SET_DUMPABLE is 4.
	step::write(
		&contract.join("main.cs"),
		"using System;\nusing System.Runtime.InteropServices;\n\n\
		static class Program\n{\n\
		\t[DllImport(\"libc\", EntryPoint = \"prctl\")]\n\
		\tstatic extern int Prctl(int option, ulong a, ulong b, ulong c, ulong d);\n\n\
		\tstatic void Main()\n\t{\n\
		\t\tif (OperatingSystem.IsLinux() && Prctl(4, 0, 0, 0, 0) != 0)\n\t\t{\n\
		\t\t\tConsole.Error.WriteLine(\"prctl\");\n\t\t\tEnvironment.Exit(1);\n\t\t}\n\
		\t\tApi.Lib.Dropped();\n\t}\n}\n",
	);
	for (target, name) in [(Dotnet::Net, "net"), (Dotnet::NetUnity, "net-unity")] {
		let exe = contract.join(name).join("contract.dll");
		csc(
			target,
			&exe,
			&[
				&contract.join("api.cs"),
				&contract.join("main.cs"),
				&manifest_dir().join("tests/unity.cs"),
			],
		);
		let output = no_core(&mut csharp_run(&exe, &[])).output().unwrap();
		failed(&output, &format!("a mismatched contract, {name}"));
		let stderr = String::from_utf8_lossy(&output.stderr);
		assert!(
			stderr.contains("api.cs and the library are from different builds"),
			"a mismatched contract, {name}, printed {stderr}"
		);
	}

	// A program that finds the library only through a `DllImportResolver` it sets in `Main`
	// calls it, as the contract check runs at the first call, not at load.
	let resolved = dir.join("resolved");
	step::write(
		&resolved.join("main.cs"),
		"using System;\nusing System.Runtime.InteropServices;\n\n\
		static class Program\n{\n\
		\tstatic void Main(string[] args)\n\t{\n\
		\t\tNativeLibrary.SetDllImportResolver(typeof(Program).Assembly, (name, _, _) => name == \"api\" ? NativeLibrary.Load(args[0]) : IntPtr.Zero);\n\
		\t\tApi.Lib.Dropped();\n\t}\n}\n",
	);
	let exe = resolved.join("resolved.dll");
	csc(Dotnet::Net, &exe, &[&binding, &resolved.join("main.cs")]);
	let lib = api.lib.join(format!(
		"{}api{}",
		std::env::consts::DLL_PREFIX,
		std::env::consts::DLL_SUFFIX
	));
	run(Command::new("dotnet")
		.arg(&exe)
		.arg(&lib)
		.env("DOTNET_CLI_TELEMETRY_OPTOUT", "1"));
}

/// The protocol scripts through the api fixture's C#, `tests/protocol.cs`, on .NET.
#[test]
fn api_csharp_protocol() {
	csharp_protocol(
		"scripts",
		&protocol::scripts(0, PROTOCOL_SEEDS, PROTOCOL_STEPS, protocol::Profile::CSHARP),
	);
}

/// Longer C# protocol scripts from other seeds, as the nightly runs them.
#[test]
#[ignore = "slow: just ffi protocol"]
fn api_csharp_protocol_nightly() {
	csharp_protocol(
		"nightly",
		&protocol::scripts(PROTOCOL_SEEDS, 5000, 400, protocol::Profile::CSHARP),
	);
}

fn csharp_protocol(dir: &str, scripts: &[protocol::Script]) {
	let api = api();
	// Each variant builds its own, so the gate and the nightly run together share no file.
	let built = scratch().join("api").join("csharp-protocol").join(dir);
	let exe = built.join("protocol.dll");
	std::fs::create_dir_all(&built).unwrap();
	csc(
		Dotnet::Net,
		&exe,
		&[
			&api.out.join("csharp").join("api.cs"),
			&manifest_dir().join("tests/protocol.cs"),
		],
	);
	let reads = [
		&exe,
		&exe.with_extension("runtimeconfig.json"),
		&api.lib.join(PYTHON_LIB),
	];
	let reads = reads.map(PathBuf::as_path);
	protocol::check_all(&built.join("scripts"), scripts, &reads, || csharp_run(&exe, &[]));
}

/// The same C# compiled ahead of time by NativeAOT, with its trim and AOT analyzers' warnings
/// as errors, prints the native transcript and passes its checks: `dotnet publish`, from the
/// packs the SDK carries and the NuGet package Rust2.Std as the release builder writes it, so
/// it needs no network.
#[test]
#[ignore = "slow: just ffi aot"]
fn api_csharp_aot() {
	let api = api();
	let dir = scratch().join("api").join("csharp-aot");
	let script = generated("csharp", "Transcript.cs", &transcript::csharp::emit(transcript())).join("Transcript.cs");
	let binding = api.out.join("csharp").join("api.cs");
	let tests = manifest_dir().join("tests/api.cs");
	let std = dir.join("std");
	let nupkg = run(Command::new("python3")
		.arg("-I")
		.arg(manifest_dir().join("release/package.py"))
		.args(["std", "--language", "csharp", "--out"])
		.arg(&std));
	let nupkg = PathBuf::from(String::from_utf8(nupkg.stdout).unwrap().trim());
	let name = nupkg.file_stem().unwrap().to_str().unwrap();
	let version = name.strip_prefix("Rust2.Std.").expect("the package is Rust2.Std's");
	// Copied beside the project, so no character of the checkout's path reaches its XML. Its
	// restore takes the ILCompiler from the SDK's own packs and Rust2.Std from the package's
	// directory alone, its only source, so never nuget.org's copy, and with no audit, which asks
	// nuget.org, it needs no network.
	let mut compile = String::new();
	for (source, name) in [
		(&binding, "binding.cs"),
		(&tests, "tests.cs"),
		(&script, "transcript.cs"),
	] {
		step::write(&dir.join(name), std::fs::read(source).unwrap());
		compile.push_str(&format!("    <Compile Include=\"{name}\" />\n"));
	}
	step::write(
		&dir.join("api.csproj"),
		format!(
			"<Project Sdk=\"Microsoft.NET.Sdk\">\n  <PropertyGroup>\n    <OutputType>Exe</OutputType>\n    <TargetFramework>net10.0</TargetFramework>\n    <Nullable>enable</Nullable>\n    <AllowUnsafeBlocks>true</AllowUnsafeBlocks>\n    <PublishAot>true</PublishAot>\n    <InvariantGlobalization>true</InvariantGlobalization>\n    <TreatWarningsAsErrors>true</TreatWarningsAsErrors>\n    <NuGetAudit>false</NuGetAudit>\n    <EnableDefaultCompileItems>false</EnableDefaultCompileItems>\n    <RestoreSources>{}</RestoreSources>\n  </PropertyGroup>\n  <ItemGroup>\n{compile}    <PackageReference Include=\"Rust2.Std\" Version=\"{version}\" />\n  </ItemGroup>\n</Project>\n",
			nupkg.parent().unwrap().display()
		),
	);
	let rid = match (std::env::consts::OS, std::env::consts::ARCH) {
		("linux", "x86_64") => "linux-x64",
		("linux", "aarch64") => "linux-arm64",
		("macos", "x86_64") => "osx-x64",
		("macos", "aarch64") => "osx-arm64",
		(os, arch) => panic!("no NativeAOT runtime identifier for {arch} {os}"),
	};
	// NuGet never extracts again a version its cache holds, so an edit to std.cs that keeps the
	// version would otherwise run the package an earlier run extracted.
	let cached = dir.join("packages").join("rust2.std");
	if cached.exists() {
		std::fs::remove_dir_all(&cached).unwrap();
	}
	let out = dir.join("out");
	run(Command::new("dotnet")
		.args(["publish", "--nologo", "-c", "Release", "-r", rid, "-o"])
		.arg(&out)
		.arg(dir.join("api.csproj"))
		.env("DOTNET_CLI_HOME", dir.join("home"))
		.env("NUGET_PACKAGES", dir.join("packages"))
		.env("DOTNET_CLI_TELEMETRY_OPTOUT", "1")
		.env("DOTNET_NOLOGO", "1"));
	let exe = out.join("api");
	let native = |args: &[&str]| {
		let mut cmd = Command::new(&exe);
		cmd.args(args);
		with_api_lib(&mut cmd);
		run(&mut cmd)
	};
	assert_eq!(
		String::from_utf8_lossy(&native(&[]).stdout),
		api.transcript,
		"the NativeAOT C# transcript differs from the native one"
	);
	for case in ["checks", "futures"] {
		native(&[case]);
	}
}

/// The api fixture's C# test as a Unity project, into `RUST2_UNITY`: `tests/unity`, with the
/// binding, `tests/api.cs`, and its script in `Assets`, `Rust2.Std.dll` in `Assets/Plugins`,
/// the library in `Assets/Plugins/x86_64`,
/// and the native transcript beside them as `transcript.txt`, which the nightly's player
/// built with IL2CPP must print. Linux x64 alone, the one player the nightly builds.
#[test]
#[ignore = "writes outside the target: just ffi unity <dir>"]
fn api_unity() {
	if !cfg!(all(target_os = "linux", target_arch = "x86_64")) {
		panic!("the Unity project holds the library for Linux x64 players only");
	}
	let dir = PathBuf::from(std::env::var_os("RUST2_UNITY").expect("RUST2_UNITY names the directory"));
	let api = api();
	let template = manifest_dir().join("tests").join("unity");
	let mut pending = vec![template.clone()];
	while let Some(at) = pending.pop() {
		for entry in std::fs::read_dir(&at).unwrap() {
			let path = entry.unwrap().path();
			if path.is_dir() {
				pending.push(path);
			} else {
				step::copy(&path, &dir.join(path.strip_prefix(&template).unwrap()));
			}
		}
	}
	let assets = dir.join("Assets");
	step::copy(&api.out.join("csharp").join("api.cs"), &assets.join("api.cs"));
	// Rust2.Std's assembly as the NuGet package holds it for .NET Standard 2.1, a managed plugin.
	step::copy(std_dll(Dotnet::Unity), &assets.join("Plugins").join("Rust2.Std.dll"));
	step::copy(&manifest_dir().join("tests").join("api.cs"), &assets.join("Test.cs"));
	step::write(&assets.join("Transcript.cs"), transcript::csharp::emit(transcript()));
	step::copy(
		&api.lib.join(shared("api")),
		&assets.join("Plugins").join("x86_64").join(shared("api")),
	);
	step::write(&dir.join("transcript.txt"), &api.transcript);
}

/// What a C# compile targets: .NET's own, or Unity's language level over .NET Standard 2.1.
#[derive(Clone, Copy)]
enum Dotnet {
	Net,
	/// A .NET program of Unity's code, `UNITY_5_3_OR_NEWER` defined, which runs the delegates
	/// and static constructor IL2CPP takes on CoreCLR; `Unity` checks its language level.
	/// Its arithmetic is checked, as a consumer's build may make it.
	NetUnity,
	/// A .NET library, which needs no `Main`.
	Library,
	Unity,
}

/// The .NET SDK's root, beside its `dotnet`.
fn dotnet_root() -> PathBuf {
	let dotnet = std::fs::canonicalize(which("dotnet")).unwrap();
	dotnet.parent().unwrap().to_path_buf()
}

/// `sources` compiled by Roslyn into `out`, warnings as errors, a program for `Net` and
/// `NetUnity` and a library for `Library` and `Unity`, with the runtime's `Rust2.Std.dll` it
/// references beside it, where `dotnet` loads it from.
fn csc(target: Dotnet, out: &Path, sources: &[&Path]) {
	let runtime = std_dll(target);
	let mut reads = sources.to_vec();
	reads.push(runtime);
	let step = Step {
		stamp: &out.with_extension("stamp"),
		reads: &reads,
		writes: &[out],
	};
	step.run(&mut csc_command(target, out, sources));
	step::copy(runtime, &out.with_file_name("Rust2.Std.dll"));
	if let Dotnet::Net | Dotnet::NetUnity = target {
		step::write(
			&out.with_extension("runtimeconfig.json"),
			r#"{"runtimeOptions":{"tfm":"net10.0","rollForward":"LatestPatch","framework":{"name":"Microsoft.NETCore.App","version":"10.0.0"},"configProperties":{"System.Globalization.Invariant":true}}}"#,
		);
	}
}

/// The NuGet package Rust2.Std's assembly of `runtime/std.cs` that a compile for `target`
/// references, as the package's `lib` holds it: .NET 10's for .NET, and .NET Standard 2.1's,
/// whose callbacks are delegates, for Unity's code, which `NetUnity` runs on CoreCLR.
fn std_dll(target: Dotnet) -> &'static Path {
	static NET: OnceLock<PathBuf> = OnceLock::new();
	static STANDARD: OnceLock<PathBuf> = OnceLock::new();
	let (built, flavor, standard) = match target {
		Dotnet::Net | Dotnet::Library => (&NET, "net10.0", false),
		Dotnet::NetUnity | Dotnet::Unity => (&STANDARD, "netstandard2.1", true),
	};
	// Once per run across the test processes, which all reference the one file.
	step::once(built, &format!("rust2-std-{flavor}"), || {
		let out = scratch().join("rust2-std").join(flavor).join("Rust2.Std.dll");
		let source = manifest_dir().join("runtime").join("std.cs");
		let mut cmd = roslyn(standard);
		cmd.arg("-target:library");
		match standard {
			true => cmd.arg("-langversion:9"),
			false => cmd.arg("-define:NET"),
		};
		cmd.arg(format!("-out:{}", out.display()))
			.arg(format!("-doc:{}", out.with_extension("xml").display()))
			.arg(&source);
		std::fs::create_dir_all(out.parent().unwrap()).unwrap();
		Step {
			stamp: &out.with_extension("stamp"),
			reads: &[&source],
			writes: &[&out],
		}
		.run(&mut cmd);
		out
	})
}

/// The Roslyn command [`csc`] runs, for a caller that takes its failure.
fn csc_command(target: Dotnet, out: &Path, sources: &[&Path]) -> Command {
	let mut cmd = roslyn(matches!(target, Dotnet::Unity));
	match target {
		Dotnet::Net => cmd.arg("-target:exe"),
		Dotnet::Library => cmd.arg("-target:library"),
		Dotnet::NetUnity => cmd.args(["-target:exe", "-define:UNITY_5_3_OR_NEWER", "-checked"]),
		Dotnet::Unity => cmd.args(["-target:library", "-langversion:9", "-define:UNITY_5_3_OR_NEWER"]),
	};
	// Writing the XML docs checks every doc comment is well-formed, as a consumer's
	// `GenerateDocumentationFile` with warnings as errors does.
	cmd.arg(format!("-r:{}", std_dll(target).display()))
		.arg(format!("-out:{}", out.display()))
		.arg(format!("-doc:{}", out.with_extension("xml").display()))
		.args(sources);
	std::fs::create_dir_all(out.parent().unwrap()).unwrap();
	cmd
}

/// Roslyn, warnings as errors, against .NET 10's reference assemblies, or .NET Standard 2.1's
/// as Unity compiles.
fn roslyn(standard: bool) -> Command {
	let root = dotnet_root();
	let csc = newest(&root.join("sdk"), "Roslyn/bincore/csc.dll");
	let refs = match standard {
		false => newest(&root.join("packs/Microsoft.NETCore.App.Ref"), "ref/net10.0"),
		true => PathBuf::from(std::env::var_os("NETSTANDARD_REF").expect("the dev shell sets NETSTANDARD_REF")),
	};
	let mut cmd = Command::new("dotnet");
	cmd.arg("exec").arg(csc).args([
		"-nologo",
		"-noconfig",
		"-nostdlib",
		"-unsafe",
		"-nullable:enable",
		"-warnaserror",
		"-warn:9999",
		"-optimize",
	]);
	for dll in std::fs::read_dir(&refs).unwrap() {
		let dll = dll.unwrap().path();
		if dll.extension().is_some_and(|e| e == "dll") {
			cmd.arg(format!("-r:{}", dll.display()));
		}
	}
	cmd
}

/// `exe`, a program `csc` built, run by `dotnet` with `args`, loading the api fixture's library.
fn csharp_run(exe: &Path, args: &[&str]) -> Command {
	dotnet_run(exe, args, &api().lib)
}

/// `exe`, a program `csc` built, run by `dotnet` with `args`, loading libraries from `lib`.
fn dotnet_run(exe: &Path, args: &[&str], lib: &Path) -> Command {
	let mut cmd = Command::new("dotnet");
	cmd.arg(exe).args(args).env("DOTNET_CLI_TELEMETRY_OPTOUT", "1");
	with_lib(&mut cmd, lib);
	cmd
}

/// `cmd` finding the api fixture's library where the platform's loader looks.
fn with_api_lib(cmd: &mut Command) {
	with_lib(cmd, &api().lib);
}

/// `cmd` finding the libraries in `lib` where the platform's loader looks.
fn with_lib(cmd: &mut Command, lib: &Path) {
	let var = match (cfg!(windows), cfg!(target_os = "macos")) {
		(true, _) => "PATH",
		(_, true) => "DYLD_LIBRARY_PATH",
		_ => "LD_LIBRARY_PATH",
	};
	let mut paths = vec![lib.to_path_buf()];
	paths.extend(std::env::var_os(var).iter().flat_map(std::env::split_paths));
	cmd.env(var, std::env::join_paths(paths).unwrap());
}

/// The generated Go, vetted and built through cgo against the static library, runs
/// `tests/api.go`'s script, its futures, and what closing and the GC free, then fails loud
/// on each broken contract and on a library of another contract.
#[test]
fn api_go() {
	let api = api();
	let dir = scratch().join("api").join("go");
	let module = dir.join("module");
	go_layout(
		api,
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
			stamp: &dir.join(format!("{name}.stamp")),
			reads: &[&module],
			writes: &[],
		};
		step.run(&mut go(root, &["vet", "./..."]));
	};
	// The export's vet and the contract's build share no work with the module's vet and
	// build, which reuses what that vet compiled, so the three run beside each other.
	step::parallel(vec![
		Box::new(|| vet("vet-export", &module.join("export"))),
		Box::new(|| {
			vet("vet", &module);
			go_script(api, &dir, &module);
		}),
		Box::new(|| go_contract(api, &dir)),
	]);
}

/// `tests/api.go` and `tests/targets.go` built in `module` and run: the transcript matches the
/// native one, and each broken contract and missing target panics with its message.
fn go_script(api: &Api, dir: &Path, module: &Path) {
	let exe = dir.join(format!("api-test{EXE_SUFFIX}"));
	go_build(api, module, &exe);
	let output = run(&mut Command::new(&exe));
	assert_eq!(
		String::from_utf8_lossy(&output.stdout),
		api.transcript,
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
		api.payloads.replace("drop late\n", ""),
		"the Go payloads differ from the native ones"
	);
	let outputs = run(Command::new(&exe).arg("outputs"));
	assert_eq!(
		printed(&outputs),
		api.outputs,
		"the Go outputs differ from the native ones"
	);
	for (case, message) in [
		(
			"lent moved",
			"Counter.IntoLabel: a handle a call lent is borrowed exclusively or moved out",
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
		stamp: &step::stamp(&targets),
		reads: &[module, &api.go_staticlib()],
		writes: &[&targets],
	};
	step.run(go(module, &["build", "-o"]).arg(&targets).arg("./targets"));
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
fn go_contract(api: &Api, dir: &Path) {
	let contract = dir.join("contract");
	go_layout(
		api,
		&contract,
		"package main\n\nimport \"api/api\"\n\nfunc main() {\n\tapi.Dropped()\n}\n",
	);
	let runtime = contract.join("export").join("rt").join("rt.go");
	let generated = std::fs::read_to_string(&runtime).unwrap();
	let at = generated
		.find("api_contract() != 0x")
		.expect("the Go checks its contract")
		+ "api_contract() != 0x".len();
	let mut mismatched = generated.clone();
	let digit = if &generated[at..at + 1] == "0" { "1" } else { "0" };
	mismatched.replace_range(at..at + 1, digit);
	step::write(&runtime, mismatched);
	let exe = dir.join(format!("contract-test{EXE_SUFFIX}"));
	go_build(api, &contract, &exe);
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
fn go_layout(api: &Api, module: &Path, main: &str) {
	step::mirror(&api.out.join("go"), &module.join("export"));
	go_library(&api.go_staticlib(), &module.join("export"));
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
	let api = api();
	let module = built.join("module");
	go_layout(
		api,
		&module,
		&std::fs::read_to_string(manifest_dir().join("tests").join("protocol.go")).unwrap(),
	);
	let exe = built.join(format!("protocol{EXE_SUFFIX}"));
	go_build(api, &module, &exe);
	exe
}

/// Build the Go `module` into `exe` against the api fixture's static library.
fn go_build(api: &Api, module: &Path, exe: &Path) {
	let step = Step {
		stamp: &step::stamp(exe),
		reads: &[module, &api.go_staticlib()],
		writes: &[exe],
	};
	step.run(go(module, &["build", "-o"]).arg(exe));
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
		// The checkout's own runtime, which moves with it, as each of CI's builds has its own:
		// what cargo would publish of it, without build output. What cargo generates, such as
		// Cargo.toml.orig, is on no disk.
		let runtime = manifest_dir().join("runtime").join("std");
		let listed = run(cargo()
			.args(["package", "--list", "--allow-dirty", "--offline"])
			.current_dir(&runtime));
		for name in String::from_utf8(listed.stdout).unwrap().lines() {
			let source = runtime.join(name);
			if source.is_file() {
				step::write(&checkout.join("std").join(name), std::fs::read(&source).unwrap());
			}
		}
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
		let mut found = std::collections::BTreeMap::new();
		let mut dirs = vec![out.clone()];
		while let Some(dir) = dirs.pop() {
			for entry in std::fs::read_dir(&dir).unwrap() {
				let path = entry.unwrap().path();
				match path.is_dir() {
					true => dirs.push(path),
					false => {
						let name = path.strip_prefix(&out).unwrap().to_path_buf();
						found.insert(name, std::fs::read(&path).unwrap());
					}
				}
			}
		}
		found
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
		.env("CARGO_TARGET_DIR", package.join("build")));
	let glue = std::fs::read_to_string(out.join("src/lib.rs")).unwrap();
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

/// Put the static library `lib` in the Go module `export`'s runtime, as the file the
/// export's one `#cgo LDFLAGS` line links with what else it needs, without the LLVM bitcode
/// the go command refuses there.
fn go_library(lib: &Path, export: &Path) {
	let rt = std::fs::read_to_string(export.join("rt").join("rt.go")).unwrap();
	let mut names = rt.lines().filter_map(|line| {
		let flags = line.strip_prefix("#cgo ")?.split_once(" LDFLAGS: ${SRCDIR}/")?.1;
		Some(flags.split(' ').next().unwrap().to_string())
	});
	let (Some(name), None) = (names.next(), names.next()) else {
		panic!("the Go links no one library for the host: {rt}");
	};
	// Beside the module, so layouts that tests build at once strip apart.
	let stripped = export.parent().unwrap().with_extension("a");
	let objcopy = llvm_objcopy();
	Step {
		stamp: &step::stamp(&stripped),
		reads: &[lib, objcopy],
		writes: &[&stripped],
	}
	.run(
		Command::new(objcopy)
			.args(["--remove-section=.llvmbc", "--remove-section=.llvmcmd"])
			.args(["--remove-section=__LLVM,__bitcode", "--remove-section=__LLVM,__cmdline"])
			.arg(lib)
			.arg(&stripped),
	);
	step::copy(&stripped, &export.join("rt").join(name));
}

/// The nightly's llvm-objcopy, which reads every target's objects.
fn llvm_objcopy() -> &'static Path {
	static OBJCOPY: OnceLock<PathBuf> = OnceLock::new();
	OBJCOPY.get_or_init(|| {
		let rustc = std::env::var_os("RUSTC").unwrap_or_else(|| "rustc".into());
		let sysroot = run(Command::new(rustc).args(["--print", "sysroot"]));
		let sysroot = PathBuf::from(String::from_utf8_lossy(&sysroot.stdout).trim());
		let bin = sysroot.join("lib").join("rustlib").join(host()).join("bin");
		bin.join(format!("llvm-objcopy{EXE_SUFFIX}"))
	})
}

/// The go command in `module`, whose runtime links the api fixture's static library.
fn go(module: &Path, args: &[&str]) -> Command {
	let mut cmd = Command::new("go");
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
/// it owns, but none from React Native's `libs/`, which the app builds into. That export
/// reuses the first's files, but writes again one changed since, and every file once the
/// API changes.
#[test]
fn reexport() {
	let package = package("reexport", &[]);
	let out = package.join("out");
	// Without an earlier run's, such as the library it planted in libs/, which no export removes.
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
	let built = out
		.join("react-native")
		.join("libs")
		.join("android")
		.join("arm64-v8a")
		.join("libreexport.a");
	step::write(&built, "!<arch>\n");
	export();
	let mut kept = written.clone();
	kept.push(built);
	kept.sort();
	assert_eq!(
		files(&out),
		kept,
		"the second export wrote other files, or removed what the app built into libs/"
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
		.args(["--target", WEB, "--features", "web"]));
	let wasm = std::fs::read(target.join(WEB).join("debug").join("lacks.wasm")).unwrap();
	// The WASI functions the runtime implements, each a method of its `wasi` object.
	let runtime = std::fs::read_to_string(manifest_dir().join("runtime/rt.ts")).unwrap();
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
	let mut lacking = BTreeSet::new();
	for payload in wasmparser::Parser::new(0).parse_all(&wasm) {
		if let wasmparser::Payload::ImportSection(section) = payload.unwrap() {
			for import in section.into_imports() {
				let import = import.unwrap();
				let has = match import.module {
					"rust2" => binding.contains(import.name),
					"wasi_snapshot_preview1" => implemented.contains(&import.name),
					_ => false,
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
		for missing in ["all", "Dart"] {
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
		let marks = [
			"lock_Gauge_level(",
			"lock_Gauge_eq(",
			"lock_Gauge_debug(",
			"lock_gauge_level(",
		];
		for file in ["include/lock.h", "swift/lock.swift"] {
			let [then, now] = [base, &out].map(|dir| std::fs::read_to_string(dir.join(file)).unwrap());
			let declared: Vec<&str> = (then.lines())
				.filter(|line| marks.iter().any(|mark| line.contains(mark)))
				.collect();
			assert!(
				declared.len() >= marks.len(),
				"{file} lacks some of Gauge's calls: {declared:?}"
			);
			for line in declared {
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

	/// A baseline from before an export stamped the C ABI's rules, when a call took a status
	/// only for a handle some export borrowed exclusively, moved, or lent, breaks at each
	/// object no export did, whose calls each gain one, and at no other.
	fn unstamped(&self) {
		let LockBase {
			dir, targets, before, ..
		} = self;
		let targets: &[&str] = targets;
		let mut json: serde_json::Value = serde_json::from_slice(before).unwrap();
		assert_eq!(json["rules"], 1, "the baseline is stamped");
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
		json["rules"] = 2.into();
		let path = dir.join("later.json");
		std::fs::write(&path, serde_json::to_vec(&json).unwrap()).unwrap();
		let args = ["--baseline".as_ref(), path.as_os_str()];
		let out = dir.join("later");
		let output = refused(&mut exporter("lock", &out, targets, &args, &[]), &out, &[&path]);
		assert!(!output.status.success(), "a later baseline passed");
		let stderr = String::from_utf8_lossy(&output.stderr);
		assert!(
			stderr.contains("follows the C ABI's rules 2, which a later rust2-ffi wrote"),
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
		// Dart's lints allow no `_` in a type's name, so it takes a number instead.
		for (language, new) in [
			("Kotlin", "GraphicsEncoder_Finish"),
			("Swift", "GraphicsEncoder_Finish"),
			("Go", "GraphicsEncoder_Finish"),
			("Dart", "GraphicsEncoderFinish2"),
			("Python", "GraphicsEncoder_Finish"),
			("C#", "GraphicsEncoder_Finish"),
		] {
			assert!(
				stderr.contains(&format!("its {language} name `GraphicsEncoderFinish` is now `{new}`")),
				"missing class rename for {language}:\n{stderr}"
			);
		}
		for (language, old, new) in [
			("Kotlin", "smoothStep", "smoothStep_"),
			("Swift", "smoothStep", "smoothStep_"),
			("Dart", "smoothStep", "smoothStep_"),
			("C#", "SmoothStep", "SmoothStep_"),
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
			"its Dart name `StringException` is now `StringException2`",
			"its Dart name `ShapeCircle` is now `ShapeCircle2`",
			"its Go name `ModeFast` is now `ModeFast_`",
			"its Go name `GoString` is now `GoString_`",
			"/ overload omitting Rust parameter indices 0 (zero-based): its Swift name `debugDescription` is now `debugDescription_`",
		] {
			assert!(stderr.contains(text), "missing {text}:\n{stderr}");
		}
		// C# names the added record apart from the exception class, which keeps its name: only
		// the class, function, and method renames move a C# name.
		assert_eq!(stderr.matches("its C# name").count(), 3, "a C# name changed:\n{stderr}");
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
		for (language, new) in [
			("Kotlin", "StringException_"),
			("Python", "StringException_"),
			("Dart", "StringException2"),
		] {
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
	for language in ["C++", "Kotlin", "Swift", "Dart", "Python", "Go", "C#"] {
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
		Box::new(|| base.unstamped()),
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
/// `share_workspace_root` remaps its session's root, keeps the spans an export records for
/// its items relative to the workspace. A refusal or baseline break still points at the
/// local file and shows the item's source, even when the remapped name has no local path.
#[cfg(unix)]
#[test]
fn remapped_spans() {
	// With no symlink in it, so each spelling of the root is the one given here.
	let scratch = std::fs::canonicalize(scratch()).unwrap();
	let root = scratch.join("remapped_spans");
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
				exec \"$@\" \"--remap-path-prefix=$MBX_WORKSPACE_ROOT=\\${workspace}\"\n",
			),
		],
	);
	let wrapper = root.join("remap.sh");
	std::fs::set_permissions(&wrapper, std::os::unix::fs::PermissionsExt::from_mode(0o755)).unwrap();
	let linked = scratch.join("remapped_spans_link");
	if std::fs::symlink_metadata(&linked).is_err() {
		std::os::unix::fs::symlink(&root, &linked).unwrap();
	}
	let exporter = |name: &str, workspace: &Path, session: Option<&Path>| {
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
		if let Some(session) = session {
			export.env("RUSTC_WRAPPER", &wrapper).env("MBX_WORKSPACE_ROOT", session);
		}
		export
	};
	let spans = |name: &str, workspace: &Path, session: Option<&Path>| {
		let mut export = exporter(name, workspace, session);
		run(&mut export);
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
	let plain = spans("plain", &root, None);
	for file in ["src/lib.rs", "sibling/src/lib.rs", "sibling/src/items.rs"] {
		assert!(
			plain.iter().any(|span| span["root"] == 0 && span["file"] == file),
			"no span in {file}: {plain:?}"
		);
	}
	assert_eq!(spans("remapped", &root, Some(&root)), plain);
	// A session outside the workspace, as the tests' own holds each export under it.
	assert_eq!(spans("session", &root, Some(&scratch)), plain);
	assert_eq!(spans("linked", &linked, None), plain);

	let diagnostics = |name: &str, session: Option<&Path>, args: &[&str], expected: &[(&str, &str)]| {
		let output = output(exporter(name, &root, session).args(args));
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
	for (name, session) in [
		("plain", None),
		("remapped", Some(root.as_path())),
		("session", Some(scratch.as_path())),
	] {
		diagnostics(
			&format!("{name}-refusal"),
			session,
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
			session,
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
	let log = package.join("wrapped.log");
	let wrapper = package.join("wrapper.sh");
	let cargo = package.join("cargo.sh");
	write_all(
		&package,
		&[
			(
				"wrapper.sh",
				&format!("#!/bin/sh\nprintf '%s\\n' \"$*\" >> '{}'\nexec \"$@\"\n", log.display()),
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
		let _ = std::fs::remove_file(&log);
		let _ = std::fs::remove_dir_all(package.join("build"));
		let mut census = census(&package.join("Cargo.toml"), &[]);
		match inherited {
			false => census.env("CARGO", &cargo),
			true => census.env("CARGO", env!("CARGO")).env("RUSTC_WRAPPER", &wrapper),
		};
		run(&mut census);
		let log = std::fs::read_to_string(&log).unwrap();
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
	let glue = std::fs::read_to_string(package.join("out/src/lib.rs")).unwrap();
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
				[dependencies]\nurl_dep = { package = \"url\", version = \"2\" }\n\n[workspace]\n",
			),
			(
				"src/lib.rs",
				"pub fn echo(url: url_dep::Url) -> url_dep::Url {\n\turl\n}\n",
			),
		],
	);
	export_and_build(&package, &[]);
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
	let out = package.join("out");
	run(rust2_ffi()
		.arg("--manifest-path")
		.arg(package.join("Cargo.toml"))
		.arg("--out")
		.arg(&out)
		.env("RUSTC", stable_rustc())
		.env("CARGO_TARGET_DIR", package.join("build")));
	let header = std::fs::read_to_string(out.join("include/channel.h")).unwrap();
	assert!(
		header.contains("channel_stable(") && !header.contains("channel_nightly("),
		"{header}"
	);
}

/// A stable rustc from PATH, as the repository's root resolves it: the dev shell puts the
/// root's stable toolchain on PATH behind the exporter's nightly, and rustup picks it from
/// the root's `rust-toolchain.toml` unless the environment names another. Elsewhere, a
/// standalone stable rustc earlier on PATH wins instead. mise's pins, on Windows, leave Rust to
/// rustup, which gives `rust-toolchain-stable.toml`'s, as sh/dispatch.sh's stable check runs it.
fn stable_rustc() -> PathBuf {
	let root = manifest_dir().parent().unwrap().to_path_buf();
	if std::env::var_os("RUST2_TOOLS").is_some_and(|tools| tools == "mise") {
		let pin: toml::Table = std::fs::read_to_string(root.join("rust-toolchain-stable.toml"))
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
			"kotlin,dart",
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
			"kotlin,python,dart",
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
			.filter(|m| m["leaf"] == true)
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
		let proven = String::from_utf8_lossy(&built.stdout).lines().any(|line| {
			let message: serde_json::Value = serde_json::from_str(line).unwrap();
			message["reason"] == "build-script-executed"
				&& (message["cfgs"].as_array().unwrap().iter())
					.any(|cfg| cfg.as_str().unwrap().starts_with("rust2_ffi_proven"))
		});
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
	let lock = api().out.join("api.json");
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
	let lock = api().out.join("api.json");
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
