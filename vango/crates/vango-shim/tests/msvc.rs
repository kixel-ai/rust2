//! The shim as a build script's `cl` against a live daemon, with no Cargo: the trampoline a build script's
//! run places, run as `cc` would run it.
#![cfg(windows)]

use std::{
	collections::BTreeMap,
	fs,
	path::{Path, PathBuf},
	process::{Command, Output},
	sync::mpsc,
	thread,
};

use tempfile::TempDir;
use vango_cache::{Client, Config, Daemon, Endpoint, Namespace, Stats};

const SHIM: &str = env!("CARGO_BIN_EXE_vango-shim");

#[path = "support/msvc.rs"]
mod support;
use support::msvc;

struct Fixture {
	root: TempDir,
	endpoint: Endpoint,
	trampoline: PathBuf,
}

impl Fixture {
	fn new() -> Self {
		let root = tempfile::Builder::new().prefix("vango-msvc").tempdir().unwrap();
		let name = root.path().file_name().unwrap().to_str().unwrap().to_owned();
		let endpoint = Endpoint::at(format!(r"\\.\pipe\{name}")).unwrap();
		let config = Config::local(root.path().join("store"), 1 << 30, endpoint.clone());
		let (ready, bound) = mpsc::channel();
		thread::spawn(move || {
			let runtime = tokio::runtime::Builder::new_current_thread()
				.enable_all()
				.build()
				.unwrap();
			runtime.block_on(async {
				let daemon = Daemon::bind(config).unwrap();
				ready.send(()).unwrap();
				daemon.serve().await.unwrap();
			});
		});
		bound.recv().unwrap();
		// The trampoline a build script's run places, named like the compiler it stands for.
		let trampoline = root.path().join("link/cl.exe");
		fs::create_dir_all(trampoline.parent().unwrap()).unwrap();
		fs::copy(SHIM, &trampoline).unwrap();
		Self {
			root,
			endpoint,
			trampoline,
		}
	}

	/// A package with a source that includes a header, and its build script's `OUT_DIR`.
	fn package(&self, name: &str) -> (PathBuf, PathBuf) {
		let ws = self.root.path().join(name);
		let package = ws.join("native");
		fs::create_dir_all(package.join("src")).unwrap();
		fs::write(package.join("src/value.h"), "#define VALUE 42\n").unwrap();
		fs::write(
			package.join("src/value.c"),
			"#include \"value.h\"\n#include <stdio.h>\nconst char *file(void) { return __FILE__; }\nint value(void) { int unused; return VALUE; }\n",
		)
		.unwrap();
		let target = ws.join("target");
		let out_dir = target.join(r"debug\build\native-0123\out");
		fs::create_dir_all(&out_dir).unwrap();
		fs::write(
			target.join("CACHEDIR.TAG"),
			"Signature: 8a477f597d28d172789f06886806bc55\n",
		)
		.unwrap();
		(package, out_dir)
	}

	/// Compile the package's source to an object in `OUT_DIR` as `cc` does, through the trampoline.
	fn compile(&self, package: &Path, out_dir: &Path) -> Output {
		let [cl, path, include, lib, libpath] = msvc();
		let compilers = BTreeMap::from([(self.trampoline.to_str().unwrap(), cl.as_str())]);
		let mut object = std::ffi::OsString::from("-Fo");
		object.push(out_dir.join("value.o"));
		let output = Command::new(&self.trampoline)
			.args(["-nologo", "-MD", "-O2", "-Z7", "-Brepro", "-I", "src", "-W4"])
			.arg(object)
			.args(["-c", r"src\value.c"])
			.current_dir(package)
			.env_clear()
			.envs(std::env::vars_os().filter(|(name, _)| {
				let name = name.to_string_lossy().to_ascii_uppercase();
				["SYSTEMROOT", "SYSTEMDRIVE", "WINDIR", "TEMP", "TMP", "USERPROFILE"].contains(&name.as_str())
			}))
			.envs([("PATH", path), ("INCLUDE", include), ("LIB", lib), ("LIBPATH", libpath)])
			.env("VANGO_SHIM_CC", serde_json::to_string(&compilers).unwrap())
			.env("VANGO_PIPE", self.endpoint.path())
			.env("LOCALAPPDATA", self.root.path().join("appdata"))
			.env("CARGO_HOME", self.root.path().join("cargo-home"))
			.env("OUT_DIR", out_dir)
			.env("TARGET", "x86_64-pc-windows-msvc")
			.env("HOST", "x86_64-pc-windows-msvc")
			.output()
			.unwrap();
		assert!(
			output.status.success(),
			"stdout:\n{}\nstderr:\n{}",
			String::from_utf8_lossy(&output.stdout),
			String::from_utf8_lossy(&output.stderr)
		);
		output
	}

	fn stats(&self) -> Stats {
		tokio::runtime::Builder::new_current_thread()
			.enable_all()
			.build()
			.unwrap()
			.block_on(Client::new(self.endpoint.clone(), Namespace::Local).stats())
			.unwrap()
	}
}

#[test]
fn cl_compiles_hit_across_directories_until_a_header_changes() {
	let fixture = Fixture::new();
	let (a, a_out) = fixture.package("a");
	let first = fixture.compile(&a, &a_out);
	let stderr = |output: &Output| String::from_utf8_lossy(&output.stderr).into_owned();
	assert_eq!(fixture.stats().local_hits, 0, "{}", stderr(&first));
	let stdout = String::from_utf8(first.stdout.clone()).unwrap();
	// The forwarded output keeps `cl`'s own lines and drops the header list the shim asked for.
	assert!(stdout.contains("value.c") && stdout.contains("C4101"), "{stdout}");
	assert!(!stdout.contains("value.h"), "{stdout}");

	// Another directory, as another worktree, restores the object and replays the output.
	let (b, b_out) = fixture.package("b");
	let second = fixture.compile(&b, &b_out);
	assert_eq!(fixture.stats().local_hits, 1, "{}\n{}", stderr(&first), stderr(&second));
	assert_eq!(second.stdout, first.stdout);
	let object = fs::read(a_out.join("value.o")).unwrap();
	assert_eq!(fs::read(b_out.join("value.o")).unwrap(), object);
	// The object names neither directory, only the fixed names the shim mapped them to.
	let text = String::from_utf8_lossy(&object);
	assert!(text.contains(r"\vango\cwd\src\value.c"));
	for dir in [&a, &b] {
		assert!(!text.contains(dir.to_str().unwrap()), "{}", dir.display());
	}

	// A header the arguments never name misses once it changes.
	fs::write(b.join("src/value.h"), "#define VALUE 43\n").unwrap();
	fixture.compile(&b, &b_out);
	assert_eq!(fixture.stats().local_hits, 1);
	assert_ne!(fs::read(b_out.join("value.o")).unwrap(), object);
}

/// Compare the trampoline's report with the pinned linker's own full diagnostic trace.
#[test]
fn link_report_includes_default_libraries_and_explicit_objects() {
	let [cl, path, include, lib, libpath] = msvc();
	let dir = tempfile::tempdir().unwrap();
	let root = dir.path();
	let linker = Path::new(cl).with_file_name("link.exe");
	let command = |program: &Path| {
		let mut command = Command::new(program);
		command
			.current_dir(root)
			.envs([("PATH", path), ("INCLUDE", include), ("LIB", lib), ("LIBPATH", libpath)])
			.env("VSLANG", "1033");
		command
	};
	fs::write(
		root.join("main.c"),
		"#include <stdio.h>\nint main(void) { return puts(\"hello\"); }\n",
	)
	.unwrap();
	let compiled = command(Path::new(cl))
		.args(["/nologo", "/MD", "/c", "main.c"])
		.output()
		.unwrap();
	assert!(compiled.status.success(), "{compiled:?}");
	let args = ["/nologo", "main.obj", "/out:main.exe", "/subsystem:console"];
	let traced = command(&linker).args(args).arg("/VERBOSE").output().unwrap();
	assert!(traced.status.success(), "{traced:?}");
	let report = root.join("report");
	let linked = command(Path::new(SHIM))
		.args(args)
		.env("VANGO_SHIM_TRAMPOLINE", SHIM)
		.env("VANGO_SHIM_LINKER", linker)
		.env("VANGO_SHIM_LINK_REPORT", &report)
		.env("VANGO_SHIM_TARGET", "x86_64-pc-windows-msvc")
		.output()
		.unwrap();
	assert!(linked.status.success(), "{linked:?}");
	let reports: BTreeMap<String, Vec<PathBuf>> = serde_json::from_slice(&fs::read(report).unwrap()).unwrap();
	let inputs = &reports["Inputs"];
	assert!(inputs.contains(&root.join("main.obj")), "{inputs:?}");
	let verbose = String::from_utf8(traced.stdout).unwrap();
	let libraries: Vec<_> = verbose
		.lines()
		.filter_map(|line| line.trim().strip_prefix("Searching ")?.strip_suffix(':'))
		.collect();
	assert!(!libraries.is_empty(), "{verbose}");
	for library in libraries {
		assert!(
			inputs.iter().any(|path| path == Path::new(library)),
			"{library} missing from {inputs:?}"
		);
	}
}
