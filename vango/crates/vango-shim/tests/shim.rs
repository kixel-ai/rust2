//! Stock Cargo builds through the shim against a live daemon, compared with what an uncached build does.
#![cfg(any(target_os = "linux", target_os = "macos", windows))]

use std::{
	env,
	ffi::OsStr,
	fs,
	path::{Path, PathBuf},
	process::{Command, Output},
	sync::mpsc,
	thread,
};

use tempfile::TempDir;
use vango_cache::{Client, Config, Daemon, Endpoint, Namespace, Stats};

const SHIM: &str = env!("CARGO_BIN_EXE_vango-shim");

#[cfg(windows)]
const TESTS: rust2_step::Tests = rust2_step::tests!("vango-shim");

#[cfg(windows)]
fn msvc() -> &'static std::collections::BTreeMap<String, String> {
	use std::{collections::BTreeMap, sync::OnceLock};
	static TOOLS: OnceLock<BTreeMap<String, String>> = OnceLock::new();
	TESTS.once(&TOOLS, "msvc", || {
		let tools = rust2_step::msvc().unwrap();
		BTreeMap::from([
			("PATH".into(), tools.path.clone()),
			("INCLUDE".into(), tools.include.clone()),
			("LIB".into(), tools.lib.clone()),
			("LIBPATH".into(), tools.libpath.clone()),
		])
	})
}

struct Fixture {
	root: TempDir,
	endpoint: Endpoint,
}

impl Fixture {
	fn new() -> Self {
		let mut builder = tempfile::Builder::new();
		builder.prefix("vango-shim");
		// Darwin's temporary directory can exceed sockaddr_un's limit under nix develop.
		#[cfg(target_os = "macos")]
		let root = builder.tempdir_in("/private/tmp").unwrap();
		#[cfg(not(target_os = "macos"))]
		let root = builder.tempdir().unwrap();
		#[cfg(windows)]
		let endpoint = Endpoint::at(format!(r"\\.\pipe\{}", root.path().file_name().unwrap().display())).unwrap();
		#[cfg(unix)]
		let endpoint = Endpoint::at(root.path().join("run/vango.sock")).unwrap();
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
		let fixture = Self { root, endpoint };
		fixture.write_dep();
		fixture
	}

	fn path(&self, path: &str) -> PathBuf {
		self.root.path().join(path)
	}

	fn cargo_home(&self) -> PathBuf {
		self.path("cargo-home")
	}

	/// A dependency under Cargo's home, as a registry crate is, which the shim treats as cold.
	fn dep(&self) -> PathBuf {
		self.cargo_home().join("registry/src/fixture/dep-1.0.0")
	}

	fn write_dep(&self) {
		write(
			&self.dep().join("Cargo.toml"),
			"[package]\nname = \"dep\"\nversion = \"1.0.0\"\nedition = \"2024\"\n",
		);
		write(
			&self.dep().join("src/lib.rs"),
			"pub fn base() -> u32 {\n\tlet unused = 1;\n\t35\n}\n",
		);
	}

	/// A workspace whose app adds the dependency, a member, and a build script's cfg to 42.
	fn workspace(&self, name: &str) -> PathBuf {
		let ws = self.path(name);
		write(
			&ws.join("Cargo.toml"),
			"[workspace]\nmembers = [\"app\", \"util\"]\nresolver = \"3\"\n",
		);
		write(
			&ws.join("util/Cargo.toml"),
			"[package]\nname = \"util\"\nversion = \"0.1.0\"\nedition = \"2024\"\n",
		);
		write(
			&ws.join("util/src/lib.rs"),
			"pub fn util() -> u32 {\n\tlet five = 5;\n\tfive\n}\n",
		);
		write(
			&ws.join("app/Cargo.toml"),
			&format!(
				"[package]\nname = \"app\"\nversion = \"0.1.0\"\nedition = \"2024\"\n\n[dependencies]\ndep = {{ path = {:?} }}\nutil = {{ path = \"../util\" }}\n",
				self.dep()
			),
		);
		write(
			&ws.join("app/build.rs"),
			"fn main() {\n\tprintln!(\"cargo::rerun-if-changed=build.rs\");\n\tprintln!(\"cargo::rustc-check-cfg=cfg(generated)\");\n\tprintln!(\"cargo::rustc-cfg=generated\");\n}\n",
		);
		write(
			&ws.join("app/src/lib.rs"),
			"#[cfg(generated)]\npub fn value() -> u32 {\n\tdep::base() + util::util() + 2\n}\n\npub fn configured() -> &'static str {\n\toption_env!(\"VANGO_FIXTURE\").unwrap_or(\"unset\")\n}\n",
		);
		write(
			&ws.join("app/src/main.rs"),
			"fn main() {\n\tprintln!(\"{} {}\", app::value(), app::configured());\n}\n",
		);
		write(
			&ws.join("app/tests/it.rs"),
			"#[test]\nfn value() {\n\tassert_eq!(app::value(), 42);\n}\n",
		);
		ws
	}

	fn command(&self, ws: &Path, program: &str) -> Command {
		let mut command = Command::new(program);
		// The test runner points the loader's path at the outer workspace's target directory, which other
		// builds rewrite while these run; every traced compile would key on, or refuse to store over, its
		// probes there.
		command.env_remove("LD_LIBRARY_PATH");
		#[cfg(windows)]
		{
			let tools = msvc();
			command.envs(tools);
			// Outside the checkout rustup has no override, and may have no default toolchain.
			let cargo = PathBuf::from(env::var_os("CARGO").unwrap());
			let search = &tools["PATH"];
			let path =
				env::join_paths(std::iter::once(cargo.parent().unwrap().to_owned()).chain(env::split_paths(search)))
					.unwrap();
			command
				.env("PATH", path)
				.env("VSCMD_ARG_TGT_ARCH", "x64")
				.env("VANGO_PIPE", self.endpoint.path())
				.env("LOCALAPPDATA", self.path("appdata"));
		}
		for (name, _) in env::vars_os() {
			let name = name.to_string_lossy();
			if ["CARGO", "RUST", "MBX", "CLIPPY"]
				.iter()
				.any(|prefix| name.starts_with(prefix))
			{
				command.env_remove(&*name);
			}
		}
		command
			.current_dir(ws)
			.env_remove("VANGO_SUMMARY_DIR")
			.env("CARGO_HOME", self.cargo_home())
			.env("CARGO_NET_OFFLINE", "true")
			.env("CARGO_INCREMENTAL", "0")
			.env("CARGO_TERM_COLOR", "never")
			.env("RUSTC_WRAPPER", SHIM);
		#[cfg(unix)]
		command
			.env("XDG_RUNTIME_DIR", self.endpoint.path().parent().unwrap())
			.env("XDG_CACHE_HOME", self.path("xdg-cache"));
		command
	}

	fn cargo(&self, ws: &Path, args: &[&str]) -> Output {
		let mut command = self.command(ws, &env::var("CARGO").unwrap());
		command.args(args);
		self.run(command)
	}

	/// Cargo through the shim installed as `cargo` ahead of the real one, so it sets the wrapper and
	/// `RUSTDOC` itself.
	fn shim_cargo(&self, ws: &Path) -> Command {
		let bin = self.path("shim-bin");
		let cargo = bin.join(format!("cargo{}", env::consts::EXE_SUFFIX));
		if !cargo.exists() {
			fs::create_dir_all(&bin).unwrap();
			install(SHIM, &cargo);
		}
		let real = PathBuf::from(env::var("CARGO").unwrap());
		#[cfg(windows)]
		let search = &msvc()["PATH"];
		#[cfg(unix)]
		let search = env::var_os("PATH").unwrap();
		let path = env::join_paths(
			[bin.clone(), real.parent().unwrap().to_path_buf()]
				.into_iter()
				.chain(env::split_paths(&search)),
		)
		.unwrap();
		let mut command = self.command(ws, &cargo.display().to_string());
		command.env_remove("RUSTC_WRAPPER").env("PATH", path);
		command
	}

	/// Runs a build, then waits for every commit the shim left running after it returned, so the next build
	/// sees them.
	fn run(&self, command: impl std::borrow::BorrowMut<Command>) -> Output {
		let output = run(command);
		self.client(|client| async move { client.flush().await.map(drop) });
		output
	}

	/// What the shim printed after returning to Cargo, such as why a result was not stored.
	fn background(&self) -> String {
		fs::read_to_string(self.path("xdg-cache/vango-shim/background.log")).unwrap_or_default()
	}

	/// The daemon's counters.
	fn stats(&self) -> Stats {
		self.client(|client| async move { client.stats().await })
	}

	fn client<T, F: Future<Output = vango_cache::Result<T>>>(&self, call: impl FnOnce(Client) -> F) -> T {
		tokio::runtime::Builder::new_current_thread()
			.enable_all()
			.build()
			.unwrap()
			.block_on(call(Client::new(self.endpoint.clone(), Namespace::Local)))
			.unwrap()
	}
}

fn write(path: &Path, text: &str) {
	fs::create_dir_all(path.parent().unwrap()).unwrap();
	fs::write(path, text).unwrap();
}

/// Writes an executable script from a child process. Another test's thread may fork while this one holds
/// a file open for writing, and the child keeps that descriptor until it execs, so running the file
/// meanwhile fails with `ETXTBSY`; a descriptor opened in the child never reaches a fork of this process.
#[cfg(unix)]
fn script(path: &Path, text: &str) {
	fs::create_dir_all(path.parent().unwrap()).unwrap();
	let mut command = Command::new("sh");
	command
		.args(["-c", "printf %s \"$1\" > \"$2\" && chmod 755 \"$2\"", "sh", text])
		.arg(path);
	run(command);
}

/// Copies an executable from a child process, for the reason `script` does.
#[cfg(unix)]
fn install(from: &str, to: &Path) {
	let mut command = Command::new("cp");
	command.arg(from).arg(to);
	run(command);
}

/// Windows has no `ETXTBSY`: a running image is locked, and a file open for writing is never inherited.
#[cfg(windows)]
fn install(from: &str, to: &Path) {
	fs::copy(from, to).unwrap();
}

fn run(command: impl std::borrow::BorrowMut<Command>) -> Output {
	let mut command = command;
	let command = command.borrow_mut();
	let output = command.output().unwrap();
	assert!(
		output.status.success(),
		"{command:?} failed\nstdout:\n{}\nstderr:\n{}",
		String::from_utf8_lossy(&output.stdout),
		String::from_utf8_lossy(&output.stderr)
	);
	output
}

fn text(output: &Output) -> String {
	format!(
		"{}{}",
		String::from_utf8_lossy(&output.stdout),
		String::from_utf8_lossy(&output.stderr)
	)
}

fn app(ws: &Path) -> String {
	String::from_utf8(run(Command::new(ws.join("target/debug/app"))).stdout).unwrap()
}

/// dep, util, app's build script and its run, app's library, and app's binary.
const UNITS: u64 = 6;

fn check_sources(path: &Path, producer: &[u8]) {
	// A full MSVC PDB records the link command and object names as provenance.
	// Check the source table the debugger uses, including the workspace entry point.
	#[cfg(windows)]
	if path.extension().is_some_and(|ext| ext == "pdb") {
		let tool = env::var_os("RUST2_CLANG").map_or_else(
			|| PathBuf::from("llvm-pdbutil.exe"),
			|clang| Path::new(&clang).with_file_name("llvm-pdbutil.exe"),
		);
		let files = run(Command::new(tool).args(["dump", "-files"]).arg(path));
		let files = String::from_utf8(files.stdout).unwrap();
		let sources: Vec<_> = files.lines().filter(|line| line.starts_with("- ")).collect();
		assert!(
			sources.iter().any(|line| line.ends_with(r".\app\src\main.rs")),
			"{path:?}"
		);
		assert!(
			sources
				.iter()
				.all(|line| !line.contains(std::str::from_utf8(producer).unwrap())),
			"{path:?}"
		);
		return;
	}
	let bytes = fs::read(path).unwrap();
	assert!(
		!bytes.windows(producer.len()).any(|window| window == producer),
		"{} names {}",
		path.display(),
		String::from_utf8_lossy(producer)
	);
}

#[test]
fn another_worktree_hits_every_crate() {
	let fixture = Fixture::new();
	let a = fixture.workspace("a");
	let built = fixture.cargo(&a, &["build", "--message-format=json"]);
	assert_eq!(app(&a), "42 unset\n");
	let stats = fixture.stats();
	assert_eq!((stats.actions, stats.local_hits), (UNITS, 0), "{stats:?}");

	let b = fixture.workspace("b");
	let replayed = fixture.cargo(&b, &["build", "--message-format=json"]);
	let stats = fixture.stats();
	assert_eq!((stats.actions, stats.local_hits), (UNITS, UNITS), "{stats:?}");
	assert_eq!(app(&b), "42 unset\n");
	// Restored dep-info, artifact notices, and diagnostics name this worktree, never the producer's.
	let replayed = text(&replayed);
	assert!(!replayed.contains(a.to_str().unwrap()), "{replayed}");
	assert!(!replayed.contains(&json_path(&a)), "{replayed}");
	assert!(replayed.contains("unused variable"), "{replayed}");
	for path in debug_files(&b)
		.into_iter()
		.filter(|path| path.extension().is_some_and(|ext| ext == "d"))
	{
		let deps = fs::read_to_string(&path).unwrap();
		assert!(!deps.contains(a.to_str().unwrap()), "{}: {deps}", path.display());
		assert!(deps.contains(b.to_str().unwrap()), "{}: {deps}", path.display());
	}
	// Cargo's own messages match the uncached build's, but for the worktree's path.
	let normalize = |output: &str, ws: &Path| {
		let mut lines: Vec<String> = output
			.lines()
			.filter(|line| line.contains("compiler-message"))
			.map(|line| line.replace(&json_path(ws), "<ws>"))
			.collect();
		lines.sort();
		lines
	};
	assert_eq!(normalize(&text(&built), &a), normalize(&replayed, &b));
	// Restored libraries and binaries embed no path into the producer's worktree, such as debug info's
	// working directory, so backtraces and debuggers resolve sources in this one.
	let producer = a.to_str().unwrap().as_bytes();
	let mut restored = vec![b.join(format!("target/debug/app{}", env::consts::EXE_SUFFIX))];
	restored.extend(debug_files(&b));
	for path in restored {
		check_sources(&path, producer);
	}
	// The restored build is fresh to Cargo.
	let again = text(&fixture.cargo(&b, &["build", "-v"]));
	assert!(!again.contains("Running `"), "{again}");

	fixture.cargo(&b, &["test"]);
}

#[cfg(windows)]
#[test]
fn developer_shell_selects_only_its_target() {
	let fixture = Fixture::new();
	let ws = fixture.path("shell");
	write(
		&ws.join("Cargo.toml"),
		"[package]\nname = \"shell\"\nversion = \"0.1.0\"\nedition = \"2024\"\n",
	);
	write(&ws.join("src/main.rs"), "fn main() {}");
	let build = |arch: &str, lib: &str| {
		let mut command = fixture.command(&ws, &env::var("CARGO").unwrap());
		command.arg("build").env("VSCMD_ARG_TGT_ARCH", arch).env("LIB", lib);
		fixture.run(command);
		fixture.cargo(&ws, &["clean"]);
	};
	let lib = &msvc()["LIB"];
	build("arm64", lib);
	assert_eq!(fixture.stats().actions, 0);
	let missing = fixture.path("missing");
	let search = format!("{lib};{};", missing.display());
	build("x64", &search);
	assert_eq!(fixture.stats().actions, 1);
	fs::create_dir(missing).unwrap();
	build("x64", &search);
	assert_eq!(fixture.stats().actions, 2);
}

#[cfg(windows)]
#[test]
fn msvc_library_contents_and_shadowing() {
	let fixture = Fixture::new();
	let ws = fixture.path("linked");
	write(
		&ws.join("Cargo.toml"),
		"[package]\nname = \"linked\"\nversion = \"0.1.0\"\nedition = \"2024\"\n",
	);
	write(
		&ws.join("src/main.rs"),
		"unsafe extern \"C\" { fn marker() -> i32; }\nfn main() { println!(\"{}\", unsafe { marker() }); }\n",
	);
	let early = fixture.path("early");
	let late = fixture.path("late");
	fs::create_dir(&early).unwrap();
	fs::create_dir(&late).unwrap();
	let lib = format!("{};{};{}", early.display(), late.display(), msvc()["LIB"]);
	let archive = |dir: &Path, value: u32| {
		write(
			&ws.join("marker.c"),
			&format!("int marker(void) {{ return {value}; }}\n"),
		);
		run(fixture.command(&ws, "cl.exe").args(["/nologo", "/c", "marker.c"]));
		run(fixture
			.command(&ws, "lib.exe")
			.args(["/nologo", "marker.obj"])
			.arg(format!("/out:{}", dir.join("marker.lib").display())));
	};
	let build = || {
		let mut command = fixture.command(&ws, &env::var("CARGO").unwrap());
		command
			.arg("build")
			.env("LIB", &lib)
			.env("RUSTFLAGS", "-Clink-arg=marker.lib");
		fixture.run(command);
		let output = run(Command::new(ws.join("target/debug/linked.exe")));
		fixture.cargo(&ws, &["clean"]);
		String::from_utf8(output.stdout).unwrap()
	};
	archive(&late, 1);
	write(&early.join("unused.lib"), "unused");
	assert_eq!(build(), "1\n");
	write(&early.join("unused.lib"), "changed");
	assert_eq!(build(), "1\n");
	assert_eq!(fixture.stats().local_hits, 1);
	archive(&late, 2);
	assert_eq!(build(), "2\n");
	archive(&early, 3);
	assert_eq!(build(), "3\n");
	assert_eq!(fixture.stats().local_hits, 1);
}

#[cfg(windows)]
#[test]
fn lld_link_hits_across_worktrees() {
	let fixture = Fixture::new();
	// The pinned Rust toolchain ships LLD as a multi-call binary. Its name selects COFF mode.
	let sysroot = run(Command::new("rustc").args(["--print", "sysroot"]));
	let lld = Path::new(std::str::from_utf8(&sysroot.stdout).unwrap().trim())
		.join("lib/rustlib/x86_64-pc-windows-msvc/bin/rust-lld.exe");
	let linker = fixture.path("lld-link.exe");
	fs::copy(lld, &linker).unwrap();
	for name in ["a", "b"] {
		let ws = fixture.workspace(name);
		let mut command = fixture.command(&ws, &env::var("CARGO").unwrap());
		command
			.arg("build")
			.env("CARGO_TARGET_X86_64_PC_WINDOWS_MSVC_LINKER", &linker);
		fixture.run(command);
		assert_eq!(app(&ws), "42 unset\n");
	}
	let stats = fixture.stats();
	assert_eq!((stats.actions, stats.local_hits), (UNITS, UNITS), "{stats:?}");
}

#[test]
fn changed_inputs_miss_and_reverts_hit() {
	let fixture = Fixture::new();
	let ws = fixture.workspace("ws");
	fixture.cargo(&ws, &["build"]);

	let source = ws.join("util/src/lib.rs");
	let original = fs::read_to_string(&source).unwrap();
	fs::write(&source, original.replace("five = 5", "five = 6")).unwrap();
	fixture.cargo(&ws, &["build"]);
	assert_eq!(app(&ws), "43 unset\n");

	fs::write(&source, original).unwrap();
	let before = fixture.stats();
	fixture.cargo(&ws, &["build"]);
	assert_eq!(app(&ws), "42 unset\n");
	let after = fixture.stats();
	assert_eq!(
		after.local_hits - before.local_hits,
		3,
		"util, app's library, and app's binary"
	);

	// A variable the crate reads through `option_env!` keys its result.
	let mut command = fixture.command(&ws, &env::var("CARGO").unwrap());
	command.args(["build"]).env("VANGO_FIXTURE", "set");
	fixture.run(command);
	assert_eq!(app(&ws), "42 set\n");
}

#[test]
fn linked_object_keys_the_binary() {
	let fixture = Fixture::new();
	let ws = fixture.path("linked");
	write(
		&ws.join("Cargo.toml"),
		"[package]\nname = \"linked\"\nversion = \"0.1.0\"\nedition = \"2024\"\n",
	);
	write(
		&ws.join("src/main.rs"),
		"unsafe extern \"C\" {\n\tfn vango_marker() -> i32;\n}\n\nfn main() {\n\tprintln!(\"{}\", unsafe { vango_marker() });\n}\n",
	);
	let object = fixture.path("marker.o");
	let compile = |value: u32| {
		let source = fixture.path("marker.c");
		write(&source, &format!("int vango_marker(void) {{ return {value}; }}\n"));
		#[cfg(windows)]
		run(fixture
			.command(&ws, "cl.exe")
			.args(["/nologo", "/c", "/Brepro"])
			.arg(&source)
			.arg(format!("/Fo{}", object.display())));
		#[cfg(unix)]
		run(Command::new("cc").arg("-c").arg(&source).arg("-o").arg(&object));
	};
	// Every flag rides in the key verbatim, with no allowlist to bypass.
	let flags = format!("-Clink-arg={}", object.display());
	#[cfg(target_os = "linux")]
	let flags = format!("{flags}\x1f-Clink-arg=-Wl,--build-id=sha1");
	let build = || {
		let mut command = fixture.command(&ws, &env::var("CARGO").unwrap());
		command.arg("build").env("CARGO_ENCODED_RUSTFLAGS", &flags);
		fixture.run(command);
		String::from_utf8(run(Command::new(ws.join("target/debug/linked"))).stdout).unwrap()
	};
	compile(1);
	assert_eq!(build(), "1\n");
	assert_eq!(fixture.stats().actions, 1, "the link reported its inputs");

	// The object's path and the compile's arguments stay the same: only the linker's report can tell.
	compile(2);
	fixture.cargo(&ws, &["clean"]);
	assert_eq!(build(), "2\n");
	assert_eq!(fixture.stats().local_hits, 0);

	compile(1);
	fixture.cargo(&ws, &["clean"]);
	assert_eq!(build(), "1\n");
	assert_eq!(fixture.stats().local_hits, 1);
}

#[test]
fn another_worktree_hits_every_crate_for_a_target() {
	// Cargo tags the target's directory as a cache too, and passes its compiles the host's beside it.
	let fixture = Fixture::new();
	let build = |ws: &Path| fixture.cargo(ws, &["build", "--target", "wasm32-wasip1", "-p", "app"]);
	build(&fixture.workspace("a"));
	assert_eq!(fixture.stats().actions, UNITS);
	build(&fixture.workspace("b"));
	let stats = fixture.stats();
	assert_eq!((stats.actions, stats.local_hits), (UNITS, UNITS), "{stats:?}");
}

#[test]
fn wasm_link_reports_traced_inputs() {
	let fixture = Fixture::new();
	let ws = fixture.workspace("wasm");
	let build = || fixture.cargo(&ws, &["build", "--target", "wasm32-wasip1", "-p", "app"]);
	build();
	let stats = fixture.stats();
	assert_eq!(stats.actions, UNITS, "{stats:?}");
	fixture.cargo(&ws, &["clean"]);
	build();
	assert_eq!(fixture.stats().local_hits, UNITS);
	assert!(ws.join("target/wasm32-wasip1/debug/app.wasm").is_file());
}

#[test]
fn clippy_workspace_wrapper_replays_lints() {
	let fixture = Fixture::new();
	let ws = fixture.workspace("clippy");
	let build = || {
		let mut command = fixture.command(&ws, &env::var("CARGO").unwrap());
		command.arg("build").env("RUSTC_WORKSPACE_WRAPPER", "clippy-driver");
		text(&fixture.run(command))
	};
	assert!(build().contains("let_and_return"));
	fixture.cargo(&ws, &["clean"]);
	let replayed = build();
	assert!(replayed.contains("let_and_return"), "{replayed}");
	assert_eq!(fixture.stats().local_hits, UNITS);
}

#[cfg(unix)]
#[test]
fn other_workspace_wrappers_run_uncached() {
	let fixture = Fixture::new();
	let ws = fixture.workspace("wrapped");
	let log = fixture.path("wrapper.log");
	let wrapper = fixture.path("wrapper.sh");
	script(
		&wrapper,
		&format!("#!/bin/sh\necho \"$*\" >> {}\nexec \"$@\"\n", log.display()),
	);
	let build = || {
		let mut command = fixture.command(&ws, &env::var("CARGO").unwrap());
		command.arg("build").env("RUSTC_WORKSPACE_WRAPPER", &wrapper);
		fixture.run(command);
	};
	let compiles = || {
		fs::read_to_string(&log)
			.unwrap()
			.lines()
			.filter(|line| line.contains("--crate-name util"))
			.count()
	};
	build();
	assert_eq!(compiles(), 1);
	fixture.cargo(&ws, &["clean"]);
	build();
	assert_eq!(compiles(), 2, "the wrapper compiled the member again");
	assert_eq!(fixture.stats().local_hits, 1, "only dep, outside the workspace, hit");
}

#[test]
fn missing_daemon_compiles_locally() {
	let fixture = Fixture::new();
	let ws = fixture.workspace("offline");
	let mut command = fixture.command(&ws, &env::var("CARGO").unwrap());
	let attempt = tempfile::tempdir().unwrap();
	command
		.arg("build")
		.env("XDG_RUNTIME_DIR", fixture.path("nowhere"))
		.env("VANGO_SUMMARY_DIR", attempt.path());
	#[cfg(windows)]
	command.env("VANGO_PIPE", format!("{}-missing", fixture.endpoint.path().display()));
	let output = text(&fixture.run(command));
	assert!(output.contains("compiling without the cache"), "{output}");
	let records = fs::read_dir(attempt.path())
		.unwrap()
		.collect::<Result<Vec<_>, _>>()
		.unwrap();
	assert_eq!(records.len(), UNITS as usize);
	for entry in records {
		let record: serde_json::Value = serde_json::from_slice(&fs::read(entry.path()).unwrap()).unwrap();
		assert_eq!(record["incomplete"], true);
		// Windows discovers the pipe by name and observes execution after connection fails.
		// Unix rejects the absent socket during discovery and hands off to the compiler.
		assert_eq!(record[if cfg!(windows) { "compiled" } else { "bypassed" }], 1);
	}
	assert_eq!(app(&ws), "42 unset\n");
}

#[cfg(unix)]
#[test]
fn embedded_rpath_keys_the_binary() {
	let fixture = Fixture::new();
	let build = |name: &str| {
		let ws = fixture.workspace(name);
		write(
			&ws.join("app/build.rs"),
			"fn main() {\n\tprintln!(\"cargo::rerun-if-changed=build.rs\");\n\tprintln!(\"cargo::rustc-check-cfg=cfg(generated)\");\n\tprintln!(\"cargo::rustc-cfg=generated\");\n\tprintln!(\"cargo::rustc-link-arg-bins=-Wl,-rpath,{}/lib\", std::env::var(\"CARGO_MANIFEST_DIR\").unwrap());\n}\n",
		);
		fixture.cargo(&ws, &["build"]);
		ws
	};
	build("a");
	let b = build("b");
	// The binary embeds its worktree's rpath, so only it misses.
	assert_eq!(fixture.stats().local_hits, UNITS - 1);
	let binary = fs::read(b.join(format!("target/debug/app{}", env::consts::EXE_SUFFIX))).unwrap();
	let rpath = format!("{}/app/lib", b.display());
	assert!(binary.windows(rpath.len()).any(|window| window == rpath.as_bytes()));
}

#[cfg(unix)]
#[test]
fn static_archive_from_link_attribute_keys_the_rlib() {
	let fixture = Fixture::new();
	let ws = fixture.workspace("native");
	write(
		&ws.join("app/build.rs"),
		"use std::{env, process::Command};\n\nfn main() {\n\tprintln!(\"cargo::rerun-if-changed=marker.c\");\n\tprintln!(\"cargo::rustc-check-cfg=cfg(generated)\");\n\tprintln!(\"cargo::rustc-cfg=generated\");\n\tlet out = env::var(\"OUT_DIR\").unwrap();\n\tassert!(Command::new(\"cc\").args([\"-c\", \"marker.c\", \"-o\"]).arg(format!(\"{out}/marker.o\")).status().unwrap().success());\n\tassert!(Command::new(\"ar\").arg(\"rcs\").arg(format!(\"{out}/libmarker.a\")).arg(format!(\"{out}/marker.o\")).status().unwrap().success());\n\tprintln!(\"cargo::rustc-link-search=native={out}\");\n}\n",
	);
	// No `-l` argument names the archive: only the attribute does, and rustc bundles it into the rlib.
	write(
		&ws.join("app/src/lib.rs"),
		"#[link(name = \"marker\", kind = \"static\")]\nunsafe extern \"C\" {\n\tfn vango_marker() -> i32;\n}\n\n#[cfg(generated)]\npub fn value() -> u32 {\n\tdep::base() + util::util() + unsafe { vango_marker() } as u32\n}\n\npub fn configured() -> &'static str {\n\t\"unset\"\n}\n",
	);
	let build = |value: u32| {
		write(
			&ws.join("app/marker.c"),
			&format!("int vango_marker(void) {{ return {value}; }}\n"),
		);
		fixture.cargo(&ws, &["build"]);
		app(&ws)
	};
	assert_eq!(build(2), "42 unset\n");
	assert_eq!(build(3), "43 unset\n");
	let before = fixture.stats().local_hits;
	assert_eq!(build(2), "42 unset\n");
	assert_eq!(
		fixture.stats().local_hits - before,
		2,
		"the reverted rlib and binary hit"
	);
}

#[test]
fn per_worktree_linker_variables_key_only_links() {
	let fixture = Fixture::new();
	let build = |name: &str| {
		let ws = fixture.workspace(name);
		let mut command = fixture.command(&ws, &env::var("CARGO").unwrap());
		command.arg("build").env("LD_RUN_PATH", ws.join("lib"));
		// The script links twice. Its run keys the binary, including the COFF timestamp.
		#[cfg(windows)]
		command.env("RUSTFLAGS", "-Clink-arg=/Brepro");
		fixture.run(command);
	};
	build("a");
	build("b");
	// The build script and the binary link, so a linker's rpath variable keys them alone.
	assert_eq!(fixture.stats().local_hits, UNITS - 2);
}

#[test]
fn dependency_search_directory_archives_key_only_their_crate() {
	let fixture = Fixture::new();
	let ws = fixture.workspace("sys");
	// util plays a `-sys` crate: Cargo passes its build script's search directory to app too.
	write(
		&ws.join("util/build.rs"),
		"use std::{env, fs};\n\nfn main() {\n\tprintln!(\"cargo::rerun-if-changed=extra.txt\");\n\tlet out = env::var(\"OUT_DIR\").unwrap();\n\tfs::copy(\"extra.txt\", format!(\"{out}/libextra.a\")).unwrap();\n\tprintln!(\"cargo::rustc-link-search=native={out}\");\n}\n",
	);
	let build = |text: &str| {
		write(&ws.join("util/extra.txt"), text);
		fixture.cargo(&ws, &["build"]);
	};
	build("one");
	let before = fixture.stats().local_hits;
	build("two");
	// util misses on the archive in its own search directory, and its unchanged rlib lets app's library
	// and binary hit.
	assert_eq!(fixture.stats().local_hits - before, 2);
}

#[cfg(target_os = "linux")]
fn check_new_error(setup: impl FnOnce(&Path) -> (&'static str, PathBuf, &'static str), diagnostic: &str) {
	let fixture = Fixture::new();
	let ws = fixture.path("probe");
	write(
		&ws.join("Cargo.toml"),
		"[package]\nname='probe'\nversion='0.1.0'\nedition='2024'\n",
	);
	let (source, changed, contents) = setup(&ws);
	write(&ws.join("src/main.rs"), source);
	let build = || {
		let mut command = fixture.command(&ws, &env::var("CARGO").unwrap());
		command.arg("build");
		command
	};
	fixture.run(build());
	fixture.cargo(&ws, &["clean"]);
	fixture.run(build());
	assert_eq!(fixture.stats().local_hits, 1, "{}", fixture.background());
	write(&changed, contents);
	for cached in [false, true] {
		fixture.cargo(&ws, &["clean"]);
		let mut command = build();
		if !cached {
			command.env_remove("RUSTC_WRAPPER");
		}
		let output = command.output().unwrap();
		assert!(
			!output.status.success() && text(&output).contains(diagnostic),
			"cached={cached}: {}",
			text(&output)
		);
	}
}

#[cfg(target_os = "linux")]
#[test]
fn appearing_module_alternative_invalidates_hit() {
	check_new_error(
		|ws| {
			write(&ws.join("src/foo.rs"), "");
			("mod foo; fn main() {}", ws.join("src/foo/mod.rs"), "")
		},
		"E0761",
	);
}

#[cfg(target_os = "linux")]
#[test]
fn changed_linker_config_invalidates_hit() {
	check_new_error(
		|ws| {
			let config = ws.join("driver.conf");
			write(&config, "allow\n");
			let driver = ws.join("cc");
			script(
				&driver,
				&format!(
					"#!/bin/sh\nread mode <> '{}'\nif [ \"$mode\" = deny ]; then echo config-denied >&2; exit 1; fi\nexec cc \"$@\"\n",
					config.display()
				),
			);
			write(
				&ws.join(".cargo/config.toml"),
				&format!("[build]\nrustflags=['-Clinker={}' ]\n", driver.display()),
			);
			("fn main() {}", config, "deny\n")
		},
		"config-denied",
	);
}

#[cfg(unix)]
#[test]
fn another_linker_on_path_misses() {
	let fixture = Fixture::new();
	let ws = fixture.workspace("toolchain");
	fixture.cargo(&ws, &["build"]);
	// Another `cc` ahead on PATH, while the first stays installed.
	let bin = fixture.path("other-cc");
	let cc = String::from_utf8(run(Command::new("sh").args(["-c", "command -v cc"])).stdout).unwrap();
	script(&bin.join("cc"), &format!("#!/bin/sh\nexec {} \"$@\"\n", cc.trim()));
	fixture.cargo(&ws, &["clean"]);
	let path = env::join_paths(std::iter::once(bin).chain(env::split_paths(&env::var_os("PATH").unwrap()))).unwrap();
	let mut command = fixture.command(&ws, &env::var("CARGO").unwrap());
	command.arg("build").env("PATH", path);
	fixture.run(command);
	// The build script and the binary link through the new `cc`, and the script runs with the new PATH, so
	// only dep, util, and app's library hit.
	assert_eq!(fixture.stats().local_hits, UNITS - 3);
}

#[test]
fn cargo_shim_copied_as_cargo_wraps_rustc() {
	let fixture = Fixture::new();
	let ws = fixture.workspace("copied");
	fixture.run(fixture.shim_cargo(&ws).arg("build"));
	assert_eq!(fixture.stats().actions, UNITS);
}

/// What rust2-release passes rustdoc for its JSON.
const JSON_FLAGS: &str = "-Z unstable-options --document-private-items --output-format=json --cap-lints=allow";

fn json_path(path: &Path) -> String {
	let quoted = serde_json::to_string(path).unwrap();
	quoted[1..quoted.len() - 1].to_owned()
}

/// Each crate's rustdoc JSON in the workspace's doc directory, with the workspace's path as `<ws>`.
fn docs(ws: &Path) -> Vec<(String, String)> {
	let mut docs: Vec<(String, String)> = fs::read_dir(ws.join("target/doc"))
		.unwrap()
		.map(|entry| entry.unwrap().path())
		.filter(|path| path.extension().is_some_and(|ext| ext == "json"))
		.map(|path| {
			let json = fs::read_to_string(&path).unwrap();
			let name = path.file_name().unwrap().to_string_lossy().into_owned();
			(name, json.replace(&json_path(ws), "<ws>"))
		})
		.collect();
	docs.sort();
	docs
}

#[cfg(target_os = "linux")]
fn search_index_fingerprint(doc: &Path) -> String {
	let search = if doc.file_name().is_some_and(|name| name == "search.index") {
		doc.to_owned()
	} else {
		doc.join("search.index")
	};
	let doc_root = if doc.file_name().is_some_and(|name| name == "search.index") {
		search.parent().unwrap()
	} else {
		doc
	};
	let static_files = doc_root.join("static.files");
	let stringdex = fs::read_dir(&static_files)
		.unwrap()
		.map(|entry| entry.unwrap().path())
		.find(|path| path.file_name().unwrap().to_string_lossy().starts_with("stringdex-"))
		.unwrap();
	let script = r#"
const fs = require("fs");
const vm = require("vm");
const { Stringdex } = require(process.argv[1]);
const index = process.argv[2];
const run = (path, callbacks) => vm.runInNewContext(fs.readFileSync(path, "utf8"), callbacks);
let hooks;
(async () => {
  const database = await Stringdex.loadDatabase({
    loadRoot(callbacks) { hooks = callbacks; run(`${index}/root.js`, hooks); },
    loadTreeByHash(hash) { run(`${index}/${hash}.js`, hooks); },
    loadDataByNameAndHash(name, hash) { run(`${index}/${name}/${hash}.js`, hooks); },
  });
  const raw = {};
  for (const [name, column] of database.dataColumns) {
    // Path, function, and type rows contain merge-order IDs. Entry rows are decoded below so
    // malformed parent references fail the differential test instead of being silently ignored.
    if (name === "function" || name === "type") continue;
    const values = [];
    for (let i = 0; i < column.length; i += 1) {
      values.push(Buffer.from(await column.at(i)).toString("base64"));
    }
    raw[name] = values;
  }
  const textValue = (name, index) => {
    const value = raw[name]?.[index];
    if (value === undefined || value === "") return null;
    return Buffer.from(value, "base64").toString("utf8");
  };
  const decode = (name, index) => {
    const value = textValue(name, index);
    return value === null ? null : JSON.parse(value);
  };
  const reference = (id, index) => {
    if (id === 0) return null;
    if (!Number.isInteger(id) || id < 1) throw new Error(`invalid ${index} reference ${id}`);
    const row = id - 1;
    const name = textValue("name", row);
    const path = decode("path", row);
    if (name === null && path === null) throw new Error(`missing ${index} reference ${id}`);
    return [name, path];
  };
  let entries = [];
  for (let index = 0; index < (raw.entry?.length ?? 0); index += 1) {
    const entry = decode("entry", index);
    if (entry === null) continue;
    if (!Array.isArray(entry) || entry.length < 8 || entry.some(item => !Number.isInteger(item))) {
      throw new Error(`invalid search entry at row ${index}`);
    }
    entries.push({
      name: textValue("name", index),
      path: decode("path", index),
      crate: textValue("name", entry[0]),
      ty: entry[1],
      module: reference(entry[2], "module"),
      exactModule: reference(entry[3], "exact module"),
      parent: reference(entry[4], "parent"),
      traitParent: reference(entry[5], "trait parent"),
      deprecated: entry[6] === 1,
      unstable: entry[7] === 1,
    });
  }
  // Rustdoc 1.100 drops duplicate Borrow blanket rows while finalizing a merged tree.
  // The remaining entries and the explicit local-link checks below cover the searchable semantics.
  entries = entries.filter(entry => !(entry.traitParent && entry.traitParent[0] === "Borrow"));
  entries.sort((a, b) => JSON.stringify(a).localeCompare(JSON.stringify(b)));
	const columns = { entry: entries };
  for (const [name, values] of Object.entries(raw)) {
    if (name === "entry" || name === "name" || name === "path" || name === "function" || name === "type") continue;
    if (name === "generic_inverted_index") {
      columns[name] = [...new Set(values.map(value => value.length))].sort((a, b) => a - b);
    } else {
      columns[name] = [...new Set(values)].sort();
    }
  }
  process.stdout.write(JSON.stringify(columns));
})().catch(error => { console.error(error); process.exit(1); });
"#;
	let output = Command::new("node")
		.args(["-e", script])
		.arg(&stringdex)
		.arg(&search)
		.output()
		.unwrap();
	assert!(output.status.success(), "{}", text(&output));
	text(&output)
}

#[cfg(target_os = "linux")]
fn assert_doc_trees_equal(left: &Path, right: &Path, compare_search: bool) {
	let search_tree = left.file_name().is_some_and(|name| name == "search.index")
		|| right.file_name().is_some_and(|name| name == "search.index");
	if search_tree {
		if compare_search {
			assert_eq!(
				search_index_fingerprint(left),
				search_index_fingerprint(right),
				"rustdoc search-index data differs"
			);
		} else {
			assert!(left.join("root.js").is_file(), "stock search-index loader missing");
			assert!(right.join("root.js").is_file(), "merged search-index loader missing");
		}
		return;
	}
	fn files(path: &Path, out: &mut Vec<PathBuf>) {
		for entry in fs::read_dir(path).unwrap() {
			let path = entry.unwrap().path();
			if path.is_dir() {
				files(&path, out);
			} else {
				out.push(path);
			}
		}
	}
	fn relative_files(root: &Path) -> Vec<(PathBuf, Vec<u8>)> {
		let mut paths = Vec::new();
		files(root, &mut paths);
		paths
			.into_iter()
			.map(|path| (path.strip_prefix(root).unwrap().to_owned(), fs::read(path).unwrap()))
			.collect()
	}
	let is_search = |path: &Path| {
		path.components()
			.next()
			.is_some_and(|component| component.as_os_str() == "search.index")
	};
	let split = |files: Vec<(PathBuf, Vec<u8>)>| {
		let mut regular = Vec::new();
		let mut search_root = false;
		for (path, bytes) in files {
			if is_search(&path) {
				if path.file_name().is_some_and(|name| name == "root.js") {
					search_root = true;
				}
			} else {
				regular.push((path, bytes));
			}
		}
		regular.sort_by(|a, b| a.0.cmp(&b.0));
		(regular, search_root)
	};
	let (mut a, a_search_root) = split(relative_files(left));
	let (mut b, b_search_root) = split(relative_files(right));
	if !compare_search {
		// Rustdoc content-addresses search-index shards after merging, so stock and merged trees use
		// different names and compressed layouts even when their search behavior is equivalent. The
		// local-link and search-index tests below exercise those semantics, while this check keeps the
		// stable root loader covered.
		assert_eq!(
			a_search_root, b_search_root,
			"rustdoc search-index loader presence differs"
		);
	} else {
		assert_eq!(
			search_index_fingerprint(left),
			search_index_fingerprint(right),
			"rustdoc search-index data differs"
		);
	}
	// These two files name whichever crate finalized last, which is intentionally unspecified for
	// parallel builds.
	a.retain(|(path, _)| !matches!(path.to_str(), Some("help.html" | "settings.html")));
	b.retain(|(path, _)| !matches!(path.to_str(), Some("help.html" | "settings.html")));
	assert_eq!(
		a.iter().map(|(path, _)| path).collect::<Vec<_>>(),
		b.iter().map(|(path, _)| path).collect::<Vec<_>>(),
		"rustdoc output file sets differ"
	);
	let differences = a
		.iter()
		.zip(&b)
		.filter(|((_, left), (_, right))| left != right)
		.map(|((left_path, _), _)| left_path.to_string_lossy().into_owned())
		.collect::<Vec<_>>();
	assert!(differences.is_empty(), "rustdoc output differs at {differences:?}");
}

// Ordinary misses are silent. Include compiler and build script records on failure.
fn stored_actions(fixture: &Fixture) -> String {
	let python = if cfg!(windows) { "python" } else { "python3" };
	match Command::new(python)
		.args(["-I", "-c", include_str!("support/actions.py")])
		.arg(fixture.path("store/index.sqlite"))
		.output()
	{
		Ok(output) => text(&output),
		Err(error) => format!("reading stored actions: {error}"),
	}
}

#[cfg(target_os = "linux")]
#[test]
fn compiler_proxy_can_observe_the_producing_checkout() {
	let fixture = Fixture::new();
	let proxy = fixture.path("rustc");
	script(
		&proxy,
		r#"#!/bin/sh
if test -d "$PRODUCER"; then
    set -- "$@" --cfg producer
fi
exec rustc "$@"
"#,
	);
	write(
		&fixture.dep().join("src/lib.rs"),
		"#[cfg(producer)] pub fn present() {}\n",
	);
	let producer = fixture.workspace("producer");
	let check = |ws| {
		let mut command = fixture.command(ws, &env::var("CARGO").unwrap());
		command
			.args(["check", "-p", "dep"])
			.env("RUSTC", &proxy)
			.env("PRODUCER", &producer);
		fixture.run(command);
		fixture.stats()
	};
	assert_eq!(check(&producer).actions, 1);
	fs::rename(&producer, fixture.path("moved")).unwrap();
	let replay = check(&fixture.workspace("replay"));
	assert_eq!(
		(replay.actions, replay.local_hits),
		(2, 0),
		"{replay:?}\n{}",
		stored_actions(&fixture)
	);
}

#[test]
fn registry_metadata_restores_after_moving_checkout() {
	let fixture = Fixture::new();
	let src = fixture.dep().join("src");
	write(
		&src.join("lib.rs"),
		r#"pub const VALUE: &str = include_str!("value.txt");"#,
	);
	write(&src.join("value.txt"), "one");
	// Invoke rustc directly even when PATH would select a rustup proxy.
	let sysroot = run(Command::new("rustc").args(["--print", "sysroot"]));
	let rustc = Path::new(std::str::from_utf8(&sysroot.stdout).unwrap().trim())
		.join("bin")
		.join(format!("rustc{}", env::consts::EXE_SUFFIX));
	let check = |name| {
		let ws = fixture.workspace(name);
		let mut command = fixture.command(&ws, &env::var("CARGO").unwrap());
		command.args(["check", "-p", "dep"]).env("RUSTC", &rustc);
		fixture.run(command);
		fixture.stats()
	};
	let first = check("producer");
	assert_eq!((first.actions, first.local_hits), (1, 0), "{first:?}");
	fs::rename(fixture.path("producer"), fixture.path("moved")).unwrap();
	let replay = check("replay");
	assert_eq!(
		(replay.actions, replay.local_hits),
		(1, 1),
		"{replay:?}\n{}",
		stored_actions(&fixture)
	);

	write(&src.join("value.txt"), "two");
	let changed = check("changed");
	assert_eq!((changed.actions, changed.local_hits), (2, 1), "{changed:?}");
}

#[test]
fn rustdoc_json_restores_in_another_worktree() {
	let fixture = Fixture::new();
	let doc = |ws: &Path, json: bool| {
		let mut command = fixture.shim_cargo(ws);
		command
			.args(["doc", "--workspace", "--lib"])
			.env("RUSTC_BOOTSTRAP", "1");
		if json {
			command.env("RUSTDOCFLAGS", JSON_FLAGS);
		}
		text(&fixture.run(command))
	};
	// Explicit bootstrap keeps this HTML run on stock rustdoc, isolating the metadata compiles.
	let html = fixture.workspace("html");
	let log = doc(&html, false);
	assert!(html.join("target/doc/app/index.html").is_file());
	let compiles = fixture.stats().actions;
	assert_eq!(
		compiles,
		4,
		"{log}{}\n{}",
		fixture.background(),
		stored_actions(&fixture)
	);

	// dep, util, and app each store their JSON, and the compiles hit.
	let a = fixture.workspace("a");
	let log = log + &doc(&a, true);
	let stats = fixture.stats();
	assert_eq!(
		(stats.actions, stats.local_hits),
		(compiles + 3, compiles),
		"{stats:?}\n{log}{}\n{}",
		fixture.background(),
		stored_actions(&fixture)
	);

	let b = fixture.workspace("b");
	let replayed = doc(&b, true);
	let stats = fixture.stats();
	assert_eq!(
		(stats.actions, stats.local_hits),
		(compiles + 3, 2 * compiles + 3),
		"{stats:?}\n{log}{replayed}{}\n{}",
		fixture.background(),
		stored_actions(&fixture)
	);
	assert!(!replayed.contains(a.to_str().unwrap()), "{replayed}");
	assert!(!replayed.contains(&json_path(&a)), "{replayed}");

	// The restored JSON is what rustdoc writes uncached, extern crates' paths naming this worktree.
	let plain = fixture.workspace("plain");
	let mut command = fixture.command(&plain, &env::var("CARGO").unwrap());
	command
		.args(["doc", "--workspace", "--lib"])
		.env_remove("RUSTC_WRAPPER")
		.env("RUSTC_BOOTSTRAP", "1")
		.env("RUSTDOCFLAGS", JSON_FLAGS);
	run(command);
	let expected = docs(&plain);
	assert_eq!(expected.len(), 3);
	let deps = json_path(&Path::new("<ws>").join("target").join("debug").join(""));
	assert!(expected.iter().any(|(_, json)| json.contains(&deps)), "{deps}");
	assert_eq!(docs(&b), expected);
	assert_eq!(docs(&a), expected);

	// A doc comment is a dep-info input of util's JSON, and of util's metadata, which app's reads.
	let source = b.join("util/src/lib.rs");
	let original = fs::read_to_string(&source).unwrap();
	fs::write(&source, format!("/// Five, documented.\n{original}")).unwrap();
	doc(&b, true);
	let stats = fixture.stats();
	assert_eq!(stats.actions, compiles + 6, "{stats:?}");
	assert!(
		docs(&b)
			.iter()
			.any(|(name, json)| name == "util.json" && json.contains("Five, documented."))
	);
}

#[test]
fn unwritable_cache_home_still_caches() {
	let fixture = Fixture::new();
	let ws = fixture.workspace("sandbox");
	let file = fixture.path("not-a-directory");
	write(&file, "");
	let mut command = fixture.command(&ws, &env::var("CARGO").unwrap());
	command
		.arg("build")
		.env("XDG_CACHE_HOME", &file)
		.env("HOME", &file)
		.env("TMPDIR", fixture.path("tmp"));
	fs::create_dir_all(fixture.path("tmp")).unwrap();
	let output = text(&fixture.run(command));
	assert!(!output.contains("compiling without the cache"), "{output}");
	assert_eq!(fixture.stats().actions, UNITS);
}

#[test]
fn inherited_linker_variables_leave_other_children_alone() {
	// A proc macro or build step that rustc starts inherits the variables the trampoline reads, and may run
	// the shim again, such as through `cargo`. Only the trampoline itself links.
	let root = tempfile::tempdir().unwrap();
	let rustc = env::var("RUSTC").unwrap_or_else(|_| "rustc".into());
	let mut command = Command::new(SHIM);
	command
		.args([&rustc, "--version"])
		.env("VANGO_SHIM_TRAMPOLINE", root.path().join("link/cc"))
		.env("VANGO_SHIM_LINKER", root.path().join("missing-linker"))
		.env("VANGO_SHIM_LINK_REPORT", root.path().join("report"))
		.env("VANGO_SHIM_TARGET", "x86_64-unknown-linux-gnu");
	let output = String::from_utf8(run(command).stdout).unwrap();
	assert!(output.starts_with("rustc "), "{output}");
}

#[test]
fn comma_in_the_report_path_still_links() {
	// The linker's report lands in the shim's directory, which a C driver's `-Wl,` would split at a comma.
	let fixture = Fixture::new();
	let ws = fixture.workspace("comma");
	let mut command = fixture.command(&ws, &env::var("CARGO").unwrap());
	command.arg("build").env("XDG_CACHE_HOME", fixture.path("cache,home"));
	let output = text(&fixture.run(command));
	assert!(!output.contains("vango-shim:"), "{output}");
	assert_eq!(fixture.stats().actions, UNITS, "every link reported its inputs");
}

#[test]
fn unstored_result_warns() {
	let fixture = Fixture::new();
	let ws = fixture.workspace("future");
	// A source stamped after the compile starts looks edited mid-compile, so its result is not stored.
	let source = fs::File::options()
		.write(true)
		.open(ws.join("util/src/lib.rs"))
		.unwrap();
	source
		.set_modified(std::time::SystemTime::now() + std::time::Duration::from_secs(3600))
		.unwrap();
	let output = text(&fixture.cargo(&ws, &["build"]));
	assert!(output.contains("vango-shim: not caching util-"), "{output}");
	assert_eq!(fixture.stats().actions, UNITS - 1);
	assert_eq!(app(&ws), "42 unset\n");
}

#[test]
fn path_package_outside_the_workspace_keeps_its_own_paths() {
	// Cargo runs a path package outside the workspace from that package's root, with an absolute source.
	let fixture = Fixture::new();
	let build = |name: &str| {
		let ws = fixture.workspace(name);
		let outside = fixture.path(&format!("{name}-outside"));
		write(
			&outside.join("Cargo.toml"),
			"[package]\nname = \"outside\"\nversion = \"0.1.0\"\nedition = \"2024\"\n",
		);
		write(
			&outside.join("src/lib.rs"),
			"pub fn outside() {\n\tlet unused = 1;\n}\n",
		);
		let manifest = ws.join("app/Cargo.toml");
		let deps = fs::read_to_string(&manifest).unwrap();
		write(&manifest, &format!("{deps}outside = {{ path = {outside:?} }}\n"));
		(ws.clone(), outside, text(&fixture.cargo(&ws, &["build"])))
	};
	let (_, a_outside, _) = build("a");
	let (b, b_outside, output) = build("b");
	// Diagnostics name the package's own source, never a path relative to the wrong directory.
	assert!(
		output.contains(&format!("--> {}", b_outside.join("src").join("lib.rs").display())),
		"{output}"
	);
	// Its outputs embed its root, so another copy of it misses rather than restoring the first's paths.
	let producer = a_outside.to_str().unwrap().as_bytes();
	for path in debug_files(&b) {
		let bytes = fs::read(&path).unwrap();
		assert!(
			!bytes.windows(producer.len()).any(|window| window == producer),
			"{} names {}",
			path.display(),
			a_outside.display()
		);
	}
}

#[test]
fn vendored_crate_in_another_worktree_misses() {
	// `cargo vendor` keeps a crate's registry package id, so Cargo's `-C metadata` ignores where the vendor
	// directory is, and Cargo compiles it from there with an absolute source.
	let fixture = Fixture::new();
	let build = |name: &str| {
		let ws = fixture.workspace(name);
		write(
			&ws.join(".cargo/config.toml"),
			"[source.crates-io]\nreplace-with = \"vendored\"\n\n[source.vendored]\ndirectory = \"vendor\"\n",
		);
		let vendored = ws.join("vendor/vendored");
		write(
			&vendored.join("Cargo.toml"),
			"[package]\nname = \"vendored\"\nversion = \"0.1.0\"\nedition = \"2024\"\n",
		);
		write(
			&vendored.join("src/lib.rs"),
			"pub fn vendored(value: Option<u32>) -> u32 {\n\tvalue.unwrap()\n}\n",
		);
		write(
			&vendored.join(".cargo-checksum.json"),
			"{\"files\":{},\"package\":null}",
		);
		let manifest = ws.join("app/Cargo.toml");
		let deps = fs::read_to_string(&manifest).unwrap();
		write(&manifest, &format!("{deps}vendored = \"0.1\"\n"));
		fixture.cargo(&ws, &["build"]);
		ws
	};
	let a = build("a");
	let b = build("b");
	// Its outputs embed its absolute root, so the second worktree misses rather than restoring the first's.
	let producer = a.to_str().unwrap().as_bytes();
	for path in debug_files(&b) {
		check_sources(&path, producer);
	}
}

/// Make util a `-sys` crate whose build script compiles a C source the way the `cc` crate does: through
/// the first compiler variable set in `cc`'s order, naming in `rerun-if-env-changed` only those it looked
/// at, with the headers in `include`, into an archive in `OUT_DIR`.
fn native_workspace(fixture: &Fixture, name: &str, base: u32) -> PathBuf {
	let ws = fixture.workspace(name);
	write(
		&ws.join("util/build.rs"),
		r#"use std::{env, process::Command};

fn main() {
	println!("cargo::rerun-if-changed=native.c");
	println!("cargo::rerun-if-env-changed=NATIVE_VALUE");
	let target = env::var("TARGET").unwrap();
	let underscored = format!("CC_{}", target.replace(['-', '.'], "_"));
	let mut cc = if cfg!(windows) { "cl.exe" } else { "cc" }.to_owned();
	for var in [&format!("CC_{target}"), &underscored, "HOST_CC", "CC"] {
		println!("cargo::rerun-if-env-changed={var}");
		if let Ok(set) = env::var(var) {
			cc = set;
			break;
		}
	}
	let value = env::var("NATIVE_VALUE").unwrap_or_else(|_| "2".into());
	let out = env::var("OUT_DIR").unwrap();
	let mut words = cc.split_whitespace();
	let mut compile = Command::new(words.next().unwrap());
	let mut archive;
	if cfg!(windows) {
		compile.args(words).args(["/nologo", "/MD", "/Iinclude", &format!("/DVALUE={value}"), "/c", "native.c"]);
		assert!(compile.arg(format!(r"/Fo{out}\native.obj")).status().unwrap().success());
		archive = Command::new("lib.exe");
		archive.current_dir(&out).args(["/nologo", "/out:native.lib", "native.obj"]);
	} else {
		compile.args(words).args(["-O1", "-Iinclude", &format!("-DVALUE={value}"), "-c", "native.c", "-o"]);
		assert!(compile.arg(format!("{out}/native.o")).status().unwrap().success());
		archive = Command::new("ar");
		archive.arg("crs").arg(format!("{out}/libnative.a")).arg(format!("{out}/native.o"));
	}
	assert!(archive.status().unwrap().success());
	println!("cargo::rustc-link-search=native={out}");
	println!("cargo::rustc-link-lib=static=native");
	println!("cargo::rustc-env=NATIVE_OUT={out}");
}
"#,
	);
	write(
		&ws.join("util/native.c"),
		"#include \"native.h\"\n\nint native_value(void) { return NATIVE_BASE + VALUE; }\n",
	);
	write(
		&ws.join("util/include/native.h"),
		&format!("#define NATIVE_BASE {base}\n"),
	);
	write(
		&ws.join("util/src/lib.rs"),
		"unsafe extern \"C\" {\n\tfn native_value() -> i32;\n}\n\npub fn util() -> u32 {\n\tunsafe { native_value() as u32 }\n}\n",
	);
	ws
}

/// Each file under the build script's `OUT_DIR`, by relative path.
fn out_dir(ws: &Path, package: &str) -> Vec<(String, Vec<u8>)> {
	let build = ws.join("target/debug/build");
	let dirs = [build.clone(), build.join(package)];
	let dir = dirs
		.into_iter()
		.flat_map(|root| {
			fs::read_dir(root)
				.into_iter()
				.flatten()
				.filter_map(Result::ok)
				.map(|entry| entry.path().join("out"))
		})
		.find(|out| {
			out.is_dir()
				&& out
					.join(if cfg!(windows) { "native.lib" } else { "libnative.a" })
					.is_file()
				&& out.parent().and_then(Path::file_name).is_some_and(|name| {
					name.to_string_lossy().starts_with(&format!("{package}-"))
						|| name.to_string_lossy().chars().all(|c| c.is_ascii_hexdigit())
				})
		})
		.unwrap();
	let mut files: Vec<(String, Vec<u8>)> = fs::read_dir(&dir)
		.unwrap()
		.map(|entry| {
			let path = entry.unwrap().path();
			(
				path.file_name().unwrap().to_string_lossy().into_owned(),
				fs::read(&path).unwrap(),
			)
		})
		.collect();
	files.sort();
	files
}

fn debug_files(ws: &Path) -> Vec<PathBuf> {
	let mut files = Vec::new();
	let mut dirs = vec![ws.join("target/debug")];
	while let Some(dir) = dirs.pop() {
		for entry in fs::read_dir(dir).unwrap() {
			let path = entry.unwrap().path();
			if path.is_dir() {
				if !matches!(path.file_name().and_then(OsStr::to_str), Some("incremental" | "doc")) {
					dirs.push(path);
				}
			} else if !path
				.file_name()
				.is_some_and(|name| name.to_string_lossy().starts_with(".cargo-"))
			{
				files.push(path);
			}
		}
	}
	files
}

fn find_file_containing(root: &Path, needle: &str) -> Option<String> {
	let mut dirs = vec![root.to_owned()];
	while let Some(dir) = dirs.pop() {
		for entry in fs::read_dir(dir).ok()? {
			let path = entry.ok()?.path();
			if path.is_dir() {
				dirs.push(path);
			} else if let Ok(text) = fs::read_to_string(&path)
				&& text.contains(needle)
			{
				return Some(text);
			}
		}
	}
	None
}

/// A compiler wrapper that logs each run, as a build script's chosen `CC`, and a count of its compiles.
#[cfg(unix)]
fn logcc(fixture: &Fixture) -> (PathBuf, impl Fn() -> usize) {
	// The counter belongs to the observer. An external log is itself an unreplayable script effect.
	let log = fixture.path("xdg-cache/vango-shim/cc.log");
	fs::create_dir_all(log.parent().unwrap()).unwrap();
	let logcc = fixture.path("bin/logcc");
	script(
		&logcc,
		&format!("#!/bin/sh\necho \"$*\" >> {}\nexec cc \"$@\"\n", log.display()),
	);
	let compiles =
		move || fs::read_to_string(&log).map_or(0, |log| log.lines().filter(|line| line.contains(" -c ")).count());
	(logcc, compiles)
}

#[cfg(unix)]
#[test]
fn build_script_runs_and_their_c_compiles_hit_across_worktrees() {
	let fixture = Fixture::new();
	let (logcc, compiles) = logcc(&fixture);
	let build = |ws: &Path, flags: &str, value: Option<&str>, jobs: &str| {
		let mut command = fixture.command(ws, &env::var("CARGO").unwrap());
		command
			.args(["build", "-j", jobs])
			.env("CC", format!("{} {flags}", logcc.display()));
		if let Some(value) = value {
			command.env("NATIVE_VALUE", value);
		}
		text(&fixture.run(command));
		app(ws)
	};

	let a = native_workspace(&fixture, "a", 3);
	assert_eq!(build(&a, "-O1", None, "1"), "42 unset\n");
	assert_eq!(compiles(), 1);
	let before = fixture.stats();

	// Another worktree restores the run whole: no compiler runs, `OUT_DIR` matches byte for byte, and the
	// replayed directives name this worktree.
	let b = native_workspace(&fixture, "b", 3);
	assert_eq!(build(&b, "-O1", None, "2"), "42 unset\n");
	assert_eq!(compiles(), 1, "the build script's run hit");
	let after = fixture.stats();
	assert_eq!(after.actions, before.actions, "{after:?}");
	assert_eq!(
		after.local_hits - before.local_hits,
		UNITS + 2,
		"util's build script and its run too: {after:?}"
	);
	assert_eq!(out_dir(&b, "util"), out_dir(&a, "util"));
	let output = find_file_containing(&b.join("target/debug/build"), "NATIVE_OUT").unwrap();
	assert!(
		output.contains(&format!("NATIVE_OUT={}", b.join("target/debug/build").display())),
		"{output}"
	);
	assert!(!output.contains(a.to_str().unwrap()), "{output}");

	// A header the script never named, which the compile read, misses.
	let header = native_workspace(&fixture, "header", 4);
	assert_eq!(build(&header, "-O1", None, "2"), "43 unset\n");
	assert_eq!(compiles(), 2);

	// So does a variable its `rerun-if-env-changed` names.
	let value = native_workspace(&fixture, "value", 3);
	assert_eq!(build(&value, "-O1", Some("1"), "2"), "41 unset\n");
	assert_eq!(compiles(), 3);

	// And so does another compiler command in `CC`, though its trampoline is the same.
	let flags = native_workspace(&fixture, "flags", 3);
	assert_eq!(build(&flags, "-O2", None, "2"), "42 unset\n");
	assert_eq!(compiles(), 4);

	// Rerun in its own worktree, the script runs again on what its last run left in `OUT_DIR`, but its
	// unchanged compile hits.
	let source = a.join("util/native.c");
	let original = fs::read_to_string(&source).unwrap();
	fs::write(&source, format!("/* edited */\n{original}")).unwrap();
	assert_eq!(build(&a, "-O1", None, "2"), "42 unset\n");
	assert_eq!(compiles(), 5);
	fs::write(&source, original).unwrap();
	assert_eq!(build(&a, "-O1", None, "2"), "42 unset\n");
	assert_eq!(compiles(), 5, "the reverted compile hit despite a different job count");
}

#[cfg(all(target_os = "linux", any(target_arch = "x86_64", target_arch = "aarch64")))]
#[test]
fn build_script_shares_results_across_tracer_modes() {
	use std::process::Stdio;
	use vango_cache::Trace;

	Trace::probe().unwrap();
	let fixture = Fixture::new();
	let ws = fixture.workspace("modes");
	let out = ws.join("out");
	fs::create_dir(&out).unwrap();
	let real = ws.join("build_script_build.real");
	let run = |nested: bool| {
		let attempt = tempfile::tempdir().unwrap();
		let mut command = fixture.command(&ws, SHIM);
		command
			.arg("--vango-build-script")
			.arg(ws.join("build-script-build"))
			.env("OUT_DIR", &out)
			.env("VANGO_SUMMARY_DIR", attempt.path())
			.stdout(Stdio::null())
			.stderr(Stdio::piped());
		// A second seccomp listener cannot install under the outer trace.
		let (mut child, trace) = if nested {
			let (child, trace) = Trace::spawn(command).unwrap();
			(child, Some(trace))
		} else {
			(command.spawn().unwrap().into(), None)
		};
		let stderr = std::io::read_to_string(child.stderr.take().unwrap()).unwrap();
		let (status, _) = child.wait().unwrap();
		if let Some(trace) = trace {
			trace.finish().unwrap();
		}
		assert!(status.success(), "{status}: {stderr}");
		let mut entries = fs::read_dir(attempt.path()).unwrap();
		let record: serde_json::Value =
			serde_json::from_slice(&fs::read(entries.next().unwrap().unwrap().path()).unwrap()).unwrap();
		assert!(entries.next().is_none());
		(record, stderr)
	};

	script(&real, "#!/bin/sh\necho cargo::rerun-if-changed=data\n");
	write(&ws.join("data"), "one");
	let (stored, stderr) = run(true);
	assert_eq!(stored["incomplete"], false, "{stderr}");
	assert_eq!(stored["compiled"], 1);
	assert_eq!(run(false).0["local_hit"], 1);
	write(&ws.join("data"), "two");
	assert_eq!(run(false).0["compiled"], 1);
	assert_eq!(run(true).0["local_hit"], 1);

	for directive in ["", "echo cargo::rerun-if-changed=data"] {
		for operation in ["exec 3<>data", "chmod 600 data"] {
			script(&real, &format!("#!/bin/sh\n{directive}\n{operation}\n"));
			for _ in 0..2 {
				assert_eq!(run(false).0["compiled"], 1, "{directive} {operation}");
			}
		}
	}

	// Invoke cat directly. A shell may probe /dev/tty and some hosts' env reads /proc/filesystems.
	let cat = self::run(Command::new("sh").args(["-c", "command -v cat"]));
	let cat = std::str::from_utf8(&cat.stdout).unwrap().trim_end();
	script(&real, &format!("#!{cat}\ncargo::warning=undeclared\n"));
	let (uncached, stderr) = run(true);
	assert_eq!(uncached["misses"], serde_json::json!({"trace_unavailable":1}));
	assert_eq!(uncached["incomplete"], true);
	assert!(
		stderr.contains("tracing the run: the child exited before installing its seccomp filter"),
		"{stderr}"
	);
	assert_eq!(run(false).0["compiled"], 1);
	assert_eq!(run(true).0["local_hit"], 1);
}

/// A build script that prints no `rerun-if-changed` line, as many `-sys` crates' do, reading a file it
/// never names and executing the extra code supplied by the test.
fn undeclared_workspace(fixture: &Fixture, name: &str, data: &str, shared: &str, extra: &str) -> PathBuf {
	let ws = fixture.workspace(name);
	// Each run embeds when it ran, so a binary showing another worktree's time got that worktree's run.
	write(
		&ws.join("app/build.rs"),
		&format!(
			r#"use std::{{env, fs, io::Write, time::SystemTime}};

fn main() {{
	println!("cargo::rustc-check-cfg=cfg(generated)");
	println!("cargo::rustc-cfg=generated");
	let data = fs::read_to_string("data.txt").unwrap();
	let shared = fs::read_to_string(env::current_dir().unwrap().parent().unwrap().join("shared.txt")).unwrap();
	fs::write(format!("{{}}/data.rs", env::var("OUT_DIR").unwrap()), &data).unwrap();
	let ran = SystemTime::now().duration_since(SystemTime::UNIX_EPOCH).unwrap().as_nanos();
	println!("cargo::rustc-env=VANGO_FIXTURE={{}} {{}} {{ran}}", data.trim(), shared.trim());
	{extra}
}}
"#
		),
	);
	write(&ws.join("app/data.txt"), data);
	write(&ws.join("shared.txt"), shared);
	ws
}

// Only the seccomp tracer lists what a script read, so elsewhere such a run stays uncached.
#[cfg(all(target_os = "linux", any(target_arch = "x86_64", target_arch = "aarch64")))]
#[test]
fn build_script_naming_no_input_hits_on_what_it_read() {
	let fixture = Fixture::new();
	let build = |name: &str, data: &str, shared: &str| {
		let ws = undeclared_workspace(&fixture, name, data, shared, "");
		fixture.cargo(&ws, &["build"]);
		app(&ws)
	};
	let first = build("a", "one\n", "x\n");
	assert!(first.starts_with("42 one x "), "{first}");
	// Another worktree whose files match restores the run, keyed on the files the trace saw it read.
	assert_eq!(build("b", "one\n", "x\n"), first, "the build script's run hit");
	// One whose package file differs runs it.
	assert!(build("c", "two\n", "x\n").starts_with("42 two x "));
	// So does one whose workspace file outside the package differs, while the first worktree's still matches.
	assert!(build("d", "one\n", "y\n").starts_with("42 one y "));
}

#[cfg(all(target_os = "linux", any(target_arch = "x86_64", target_arch = "aarch64")))]
#[test]
fn traced_c_build_hits_across_linked_worktrees() {
	let fixture = Fixture::new();
	let repo = undeclared_workspace(
		&fixture,
		"repo",
		"one",
		"x",
		r#"assert!(std::process::Command::new(env::var_os("REAL_CC").unwrap())
			.args(["-pipe", "-c", "native.c", "-o"])
			.arg(format!("{}/native.o", env::var("OUT_DIR").unwrap()))
			.status().unwrap().success());"#,
	);
	write(&repo.join("app/native.c"), "int value(void) { return 42; }\n");
	let git = |args: &[&str]| {
		let mut command = Command::new("git");
		command
			.current_dir(&repo)
			.env("GIT_CONFIG_GLOBAL", "/dev/null")
			.args(args);
		run(command);
	};
	git(&["init"]);
	git(&["add", "."]);
	git(&[
		"-c",
		"user.name=test",
		"-c",
		"user.email=test@example.org",
		"commit",
		"-m",
		"fixture",
	]);
	let build = |name: &str| {
		git(&["worktree", "add", "--detach", name, "HEAD"]);
		let ws = repo.join(name);
		let mut cmd = fixture.command(&ws, &env::var("CARGO").unwrap());
		cmd.env("REAL_CC", unwrapped_cc());
		fixture.run(cmd.arg("build"));
		app(&ws)
	};
	let first = build("a");
	assert!(first.starts_with("42 one x "), "{first}");
	assert_eq!(build("b"), first, "the whole script run should hit");
}

#[cfg(all(target_os = "linux", any(target_arch = "x86_64", target_arch = "aarch64")))]
#[test]
fn build_script_reading_cpuinfo_reruns() {
	let fixture = Fixture::new();
	let build = |name| {
		let ws = undeclared_workspace(&fixture, name, "one", "x", r#"fs::read("/proc/cpuinfo").unwrap();"#);
		fixture.cargo(&ws, &["build"]);
		app(&ws)
	};
	assert_ne!(build("a"), build("b"));
}

#[cfg(all(target_os = "linux", any(target_arch = "x86_64", target_arch = "aarch64")))]
#[test]
fn declared_script_rechecks_scratch_absence() {
	let fixture = Fixture::new();
	let build = |name, occupied| {
		let ws = undeclared_workspace(
			&fixture,
			name,
			"one",
			"x",
			r#"
			println!("cargo::rerun-if-changed=build.rs");
			fs::write("/dev/null", b"discard").unwrap();
			if fs::File::create_new("scratch").is_ok() {
				fs::remove_file("scratch").unwrap();
			} else {
				println!("cargo::rustc-env=VANGO_FIXTURE=occupied");
			}
		"#,
		);
		if occupied {
			write(&ws.join("app/scratch"), "keep");
		}
		fixture.cargo(&ws, &["build"]);
		app(&ws)
	};
	assert_eq!(build("a", false), build("b", false));
	assert_eq!(build("c", true), "42 occupied\n");
}

#[cfg(all(target_os = "linux", any(target_arch = "x86_64", target_arch = "aarch64")))]
#[test]
fn build_script_rechecks_failed_probes_and_temporary_paths() {
	let fixture = Fixture::new();
	let build = |name, replace: fn(&Path)| {
		let ws = undeclared_workspace(
			&fixture,
			name,
			"one",
			"x",
			r#"
			if fs::read_link("data.txt").is_ok() {
				println!("cargo::rustc-env=VANGO_FIXTURE=link");
			}
			if let Ok(mut file) = fs::File::create_new("scratch") {
				file.write_all(b"temporary").unwrap();
				assert_eq!(fs::read("scratch").unwrap(), b"temporary");
				fs::remove_file("scratch").unwrap();
			} else {
				println!("cargo::rustc-env=VANGO_FIXTURE=occupied");
			}
		"#,
		);
		replace(&ws.join("app"));
		fixture.cargo(&ws, &["build"]);
		app(&ws)
	};
	let first = build("a", |_| {});
	assert_eq!(build("b", |_| {}), first);
	assert_eq!(
		build("c", |app| {
			fs::rename(app.join("data.txt"), app.join("target.txt")).unwrap();
			std::os::unix::fs::symlink("target.txt", app.join("data.txt")).unwrap();
		}),
		"42 link\n"
	);
	assert_eq!(
		build("d", |app| {
			std::os::unix::fs::symlink("missing", app.join("scratch")).unwrap();
		}),
		"42 occupied\n"
	);
}

#[test]
fn build_script_writing_outside_out_dir_reruns() {
	let fixture = Fixture::new();
	let runs = || fs::read_to_string(fixture.path("runs.log")).map_or(0, |log| log.lines().count());
	for name in ["a", "b"] {
		let log = format!(
			"fs::OpenOptions::new().create(true).append(true).open({:?}).unwrap().write_all(b\"ran\\n\").unwrap();",
			fixture.path("runs.log")
		);
		let ws = undeclared_workspace(&fixture, name, "one\n", "x\n", &log);
		fixture.cargo(&ws, &["build"]);
	}
	// A hit would restore only `OUT_DIR`, never the line the run appends to its log.
	assert_eq!(runs(), 2);
}

#[cfg(windows)]
#[test]
fn build_script_runs_and_their_c_compiles_hit_across_worktrees() {
	let fixture = Fixture::new();
	let build = |ws: &Path| {
		let mut command = fixture.command(ws, &env::var("CARGO").unwrap());
		command.arg("build").env("CC", "cl.exe");
		fixture.run(command);
		app(ws)
	};
	let a = native_workspace(&fixture, "a", 3);
	assert_eq!(build(&a), "42 unset\n");
	let before = fixture.stats();
	let b = native_workspace(&fixture, "b", 3);
	assert_eq!(build(&b), "42 unset\n");
	let after = fixture.stats();
	assert_eq!(after.actions, before.actions);
	assert_eq!(after.local_hits - before.local_hits, UNITS + 2);
	assert!(after.compile_cpu_ns_saved > before.compile_cpu_ns_saved);
	assert_eq!(out_dir(&a, "util"), out_dir(&b, "util"));
	assert_eq!(build(&native_workspace(&fixture, "changed", 4)), "43 unset\n");

	// Force the script to rerun with the same C inputs. Only the C compile can hit within it.
	let source = a.join("util/native.c");
	let original = fs::read_to_string(&source).unwrap();
	fs::write(&source, format!("/* edited */\n{original}")).unwrap();
	assert_eq!(build(&a), "42 unset\n");
	let before = fixture.stats();
	fs::write(&source, original).unwrap();
	assert_eq!(build(&a), "42 unset\n");
	assert!(fixture.stats().local_hits > before.local_hits);
}

/// The triple Cargo builds for by default.
#[cfg(unix)]
fn host() -> String {
	let output = run(Command::new("rustc").arg("-vV"));
	let text = String::from_utf8(output.stdout).unwrap();
	text.lines()
		.find_map(|line| line.strip_prefix("host: "))
		.unwrap()
		.to_owned()
}

#[cfg(unix)]
#[test]
fn compiler_variables_reach_the_script_and_key_its_run() {
	let fixture = Fixture::new();
	let (logcc, compiles) = logcc(&fixture);
	let host = host();
	let named = format!("CC_{host}");
	let vars: [&str; 4] = [
		"CC",
		"HOST_CC",
		&named,
		&format!("CC_{}", host.replace(['-', '.'], "_")),
	];
	// Each compiler command differs, so its C compile cannot hit another's.
	let build = |ws: &Path, var: Option<(&str, &str)>| {
		let mut command = fixture.command(ws, &env::var("CARGO").unwrap());
		command.arg("build");
		for var in vars {
			command.env_remove(var);
		}
		if let Some((var, flags)) = var {
			command.env(var, format!("{} {flags}", logcc.display()));
		}
		fixture.run(command);
		app(ws)
	};
	let default = native_workspace(&fixture, "default", 3);
	assert_eq!(build(&default, None), "42 unset\n");
	assert_eq!(compiles(), 0, "the default compiler, not logcc");

	// The default the shim sets leaves `cc` naming every compiler variable, so Cargo reruns the script
	// when one is set.
	assert_eq!(build(&default, Some(("CC", "-O1"))), "42 unset\n");
	assert_eq!(compiles(), 1, "setting CC reran the script");

	// And another worktree misses the default's run.
	let chosen = native_workspace(&fixture, "chosen", 3);
	assert_eq!(build(&chosen, Some(("CC", "-O2"))), "42 unset\n");
	assert_eq!(compiles(), 2, "setting CC missed the default's run");

	// A variable whose name is no shell identifier reaches the script: no shell stands between Cargo and
	// the script's binary.
	let triple = native_workspace(&fixture, "triple", 3);
	assert_eq!(build(&triple, Some((&named, "-O3"))), "42 unset\n");
	assert_eq!(compiles(), 3, "the script compiled through {named}");
}

#[cfg(unix)]
#[test]
fn c_debug_info_naming_its_worktree_misses_in_another() {
	// With debug info, the object names the package's directory in the worktree it compiled in.
	let fixture = Fixture::new();
	let (logcc, compiles) = logcc(&fixture);
	let build = |name: &str| {
		let ws = native_workspace(&fixture, name, 3);
		let mut command = fixture.command(&ws, &env::var("CARGO").unwrap());
		command.arg("build").env("CC", format!("{} -g", logcc.display()));
		fixture.run(command);
		assert_eq!(app(&ws), "42 unset\n");
		ws
	};
	let a = build("a");
	let b = build("b");
	assert_eq!(compiles(), 2, "the second worktree compiled again");
	let producer = a.to_str().unwrap().as_bytes();
	for (name, bytes) in out_dir(&b, "util") {
		assert!(
			!bytes.windows(producer.len()).any(|window| window == producer),
			"{name} names {}",
			a.display()
		);
	}
}

/// A workspace whose app's build script runs `CC` on each of the given files it holds, as the `cc` crate's
/// checks do, and passes what each found to the app: whether a compile succeeded, or the last line a
/// preprocess printed.
#[cfg(unix)]
fn checks_workspace(fixture: &Fixture, name: &str, files: &[(&str, &str)]) -> PathBuf {
	let ws = fixture.workspace(name);
	write(
		&ws.join("app/build.rs"),
		r#"use std::{env, path::Path, process::Command};

fn main() {
	println!("cargo::rerun-if-changed=build.rs");
	println!("cargo::rustc-check-cfg=cfg(generated)");
	println!("cargo::rustc-cfg=generated");
	let cc = env::var("CC").unwrap();
	let out = env::var("OUT_DIR").unwrap();
	let run = |args: &[&str]| {
		let mut words = cc.split_whitespace();
		let mut command = Command::new(words.next().unwrap());
		command.args(words).arg("-Iinclude").args(args).output().unwrap()
	};
	let mut found = Vec::new();
	for (file, args) in [
		// A check for an optional header, as `cc::Build::try_compile` makes.
		("probe.c", &["-c", "probe.c", "-o"][..]),
		// A check for a flag, as `cc::Build::flag_if_supported` makes.
		("flag.c", &["-fvango-no-such-flag", "-c", "flag.c", "-o"]),
		// A header's macro read by preprocessing, as `cc::Build::expand` does, and `cc`'s family probe.
		("version.c", &["-E", "version.c"]),
		("family.c", &["-E", "family.c"]),
	] {
		if !Path::new(file).exists() {
			continue;
		}
		let mut args = args.to_vec();
		let object = format!("{out}/{file}.o");
		if args.last() == Some(&"-o") {
			args.push(&object);
		}
		let output = run(&args);
		found.push(if args.contains(&"-E") {
			let text = String::from_utf8(output.stdout).unwrap();
			text.lines().rfind(|line| !line.trim().is_empty() && !line.starts_with('#')).unwrap().to_owned()
		} else {
			output.status.success().to_string()
		});
	}
	println!("cargo::rustc-env=VANGO_FIXTURE={}", found.join(","));
}
"#,
	);
	for (file, text) in files {
		write(&ws.join("app").join(file), text);
	}
	ws
}

#[cfg(unix)]
#[test]
fn header_checks_miss_when_the_header_appears_or_changes() {
	let fixture = Fixture::new();
	let (logcc, compiles) = logcc(&fixture);
	let build = |name: &str, files: &[(&str, &str)]| {
		let ws = checks_workspace(&fixture, name, files);
		let mut command = fixture.command(&ws, &env::var("CARGO").unwrap());
		command.arg("build").env("CC", logcc.display().to_string());
		fixture.run(command);
		app(&ws)
	};
	// A failed check reads no header list, so the header it lacked appearing misses.
	let probe = ("probe.c", "#include \"optional.h\"\nint probe;\n");
	assert_eq!(build("missing", &[probe]), "42 false\n");
	assert_eq!(build("present", &[probe, ("include/optional.h", "")]), "42 true\n");

	// So does a header a preprocess read changing.
	let version = ("version.c", "#include \"version.h\"\nint v = VERSION;\n");
	assert_eq!(
		build("v7", &[version, ("include/version.h", "#define VERSION 7\n")]),
		"42 int v = 7;\n"
	);
	assert_eq!(
		build("v8", &[version, ("include/version.h", "#define VERSION 8\n")]),
		"42 int v = 8;\n"
	);

	// A shell or system compiler may probe the terminal, which the cache cannot replay.
	let family = ("family.c", "#ifdef __GNUC__\ngnu\n#endif\n");
	let flag = ("flag.c", "int main(void) { return 0; }");
	assert_eq!(build("checks", &[flag, family]), "42 false,gnu\n");

	// A failed flag check alone still hits without tracing the preprocessor.
	assert_eq!(build("flag", &[flag]), "42 false\n");
	let before = compiles();
	assert_eq!(build("again", &[flag]), "42 false\n");
	assert_eq!(compiles(), before, "the build script's run hit");
}

#[cfg(all(target_os = "linux", any(target_arch = "x86_64", target_arch = "aarch64")))]
#[test]
fn probes_and_preprocessing_recheck_driver_config() {
	let fixture = Fixture::new();
	let ws = fixture.workspace("driver");
	let real = ws.join("build_script_build.real");
	let config = ws.join("config");
	let out = ws.join("out");
	fs::create_dir(&out).unwrap();
	write(&ws.join("probe.c"), "int probe;\n");
	// One executable plays both roles. A shell wrapper can probe /dev/tty and prevent replay.
	let source =
		PathBuf::from(env::var_os("CARGO_MANIFEST_DIR").unwrap()).join("../vango-exec/tests/fixtures/driver.rs");
	run(Command::new("rustc")
		.arg("--edition=2024")
		.arg(source)
		.arg("-o")
		.arg(&real));
	for args in ["--version", "-E probe.c"] {
		let generate = |cached| {
			let mut command = fixture.command(&ws, if cached { SHIM } else { real.to_str().unwrap() });
			if cached {
				command.arg("--vango-build-script").arg(ws.join("build-script-build"));
			}
			command
				.env("OUT_DIR", &out)
				.env("CC", &real)
				.env("QUERY", args)
				.env("HOST", "native")
				.env("TARGET", "native");
			let output = fixture.run(command);
			let value = fs::read_to_string(out.join("value")).unwrap();
			fs::remove_file(out.join("value")).unwrap();
			(value, output)
		};
		let build = |hit| {
			let expected = generate(false).0;
			let before = fixture.stats();
			let (actual, output) = generate(true);
			assert_eq!(actual, expected, "{args}");
			assert_eq!(
				fixture.stats().local_hits - before.local_hits,
				u64::from(hit),
				"{args}: {}",
				text(&output)
			);
		};
		write(&config, "one\n");
		build(false);
		build(true);
		write(&config, "two\n");
		build(false);
		fs::remove_file(&config).unwrap();
		build(false);
		build(true);
		write(&config, "new\n");
		build(false);
	}
}

#[cfg(all(target_os = "linux", any(target_arch = "x86_64", target_arch = "aarch64")))]
#[test]
fn old_script_discovery_cannot_restore_unobserved_driver_output() {
	use vango_cache::{Artifact, Hasher, InputSet, Mode, Observation, Output, Payload, Submission};

	let fixture = Fixture::new();
	let ws = fixture.workspace("legacy");
	let real = ws.join("build_script_build.real");
	fs::create_dir(ws.join("out")).unwrap();
	script(
		&real,
		"#!/bin/sh\necho cargo:rerun-if-changed=probe.c\n\"$CC\" --version > out/value\n",
	);
	script(&ws.join("cc"), "#!/bin/sh\nread value < config\necho \"$value\"\n");
	write(&ws.join("probe.c"), "int probe;\n");
	write(&ws.join("config"), "new\n");

	// Reconstruct the v9 invocation for a minimal environment. Its discovery omits config.
	let vars = [
		("CC", "./cc"),
		("HOST", "native"),
		("OUT_DIR", "out"),
		("TARGET", "native"),
	];
	let mut old = Hasher::new();
	let mut field = |bytes: &[u8]| {
		old.update(&(bytes.len() as u64).to_le_bytes()).update(bytes);
	};
	field(b"vango-shim-script/9");
	field(&vango_exec::umask().unwrap().to_le_bytes());
	field(Hasher::new().update(&fs::read(&real).unwrap()).finalize().as_bytes());
	field(b"\x01cwd\x01");
	for (name, value) in vars {
		field(name.as_bytes());
		field(value.as_bytes());
	}
	let invocation = old.finalize();
	let inputs = InputSet::default();
	let submission = Submission {
		local_only: false,
		key: vango_exec::action_key(invocation, &inputs),
		observation: Some(Observation { invocation, inputs }),
		cpu_time: Default::default(),
		outputs: vec![Output {
			artifact: Artifact::File("value".into()),
			payload: Payload::Bytes {
				data: b"old\n".to_vec(),
				mode: Mode::WRITABLE,
			},
		}],
	};
	fixture.client(|client| async move { client.commit(submission).await });
	let mut cmd = Command::new(SHIM);
	cmd.current_dir(&ws)
		.env_clear()
		.envs(vars)
		.env("XDG_RUNTIME_DIR", fixture.endpoint.path().parent().unwrap())
		.env("XDG_CACHE_HOME", fixture.path("xdg-cache"))
		.arg("--vango-build-script")
		.arg(ws.join("build-script-build"));
	fixture.run(cmd);
	assert_eq!(fs::read_to_string(ws.join("out/value")).unwrap(), "new\n");
	assert_eq!(fixture.stats().local_hits, 0);
}

#[test]
fn build_script_with_a_build_dependency_stays_fresh() {
	// Cargo calls a build script's compile stale when a build dependency's output is newer than the
	// script's binary, so the trampoline in its place must not carry the shim's older mtime.
	let fixture = Fixture::new();
	let ws = native_workspace(&fixture, "ws", 3);
	write(
		&ws.join("helper/Cargo.toml"),
		"[package]\nname = \"helper\"\nversion = \"0.1.0\"\nedition = \"2024\"\n",
	);
	write(&ws.join("helper/src/lib.rs"), "pub const HELPER: u32 = 1;\n");
	let manifest = ws.join("util/Cargo.toml");
	let mut manifest_text = fs::read_to_string(&manifest).unwrap();
	manifest_text.push_str("\n[build-dependencies]\nhelper = { path = \"../helper\" }\n");
	fs::write(&manifest, manifest_text).unwrap();
	fixture.cargo(&ws, &["build"]);
	assert_eq!(app(&ws), "42 unset\n");
	let again = text(&fixture.cargo(&ws, &["build", "-v"]));
	assert!(!again.contains("Running `"), "{again}");
}

#[cfg(target_os = "linux")]
#[test]
fn proc_macro_undeclared_read_keys_the_crate() {
	// Linux hosts trace compiles, so a probe that fails here is a broken host or tracer, never a skip.
	vango_cache::Trace::probe().expect("seccomp user notification is unavailable on this host");
	let fixture = Fixture::new();
	// A proc macro that reads a file without telling rustc, so dep-info never names it.
	let build = |name: &str, data: &str| {
		let ws = fixture.path(name);
		write(
			&ws.join("Cargo.toml"),
			"[workspace]\nmembers = [\"app\", \"reader\"]\nresolver = \"3\"\n",
		);
		write(
			&ws.join("reader/Cargo.toml"),
			"[package]\nname = \"reader\"\nversion = \"0.1.0\"\nedition = \"2024\"\n\n[lib]\nproc-macro = true\n",
		);
		write(
			&ws.join("reader/src/lib.rs"),
			"use proc_macro::{Literal, TokenStream, TokenTree};\n\n#[proc_macro]\npub fn data(_: TokenStream) -> TokenStream {\n\tlet dir = std::env::var(\"CARGO_MANIFEST_DIR\").unwrap();\n\tlet path = format!(\"{dir}/data.txt\");\n\tlet text = std::fs::read_link(&path).map(|p| p.display().to_string()).unwrap_or_else(|_| std::fs::read_to_string(path).unwrap());\n\tTokenTree::Literal(Literal::string(text.trim())).into()\n}\n",
		);
		// Cargo passes only the facade rlib to the application. Its re-export still runs
		// the macro in the application's compiler process.
		write(
			&ws.join("facade/Cargo.toml"),
			"[package]\nname = \"facade\"\nversion = \"0.1.0\"\nedition = \"2024\"\n\n[dependencies]\nreader = { path = \"../reader\" }\n",
		);
		write(&ws.join("facade/src/lib.rs"), "pub use reader::data;\n");
		write(
			&ws.join("app/Cargo.toml"),
			"[package]\nname = \"app\"\nversion = \"0.1.0\"\nedition = \"2024\"\n\n[dependencies]\nfacade = { path = \"../facade\" }\n",
		);
		if name == "link" {
			write(&ws.join("app/target.txt"), data);
			std::os::unix::fs::symlink("target.txt", ws.join("app/data.txt")).unwrap();
		} else {
			write(&ws.join("app/data.txt"), data);
		}
		write(
			&ws.join("app/src/main.rs"),
			"fn main() {\n\tprintln!(\"{}\", facade::data!());\n}\n",
		);
		fixture.cargo(&ws, &["build"]);
		app(&ws)
	};
	assert_eq!(build("a", "one"), "one\n");
	let before = fixture.stats();
	// Another worktree whose file differs misses the binary rather than restoring the first's text.
	assert_eq!(build("b", "two"), "two\n");
	let after = fixture.stats();
	assert_eq!(
		after.local_hits - before.local_hits,
		2,
		"only reader and facade hit: {after:?}"
	);
	// And one whose file matches hits all three.
	assert_eq!(build("c", "one"), "one\n");
	assert_eq!(fixture.stats().local_hits - after.local_hits, 3);
	assert_eq!(build("link", "one"), "target.txt\n");
}

#[cfg(unix)]
#[test]
fn a_stale_socket_is_not_a_matched_observation() {
	let fixture = Fixture::new();
	let ws = fixture.workspace("offline");
	let attempt = tempfile::tempdir().unwrap();
	let runtime = fixture.path("stale");
	write(&runtime.join("vango.sock"), "");
	let mut command = fixture.command(&ws, &env::var("CARGO").unwrap());
	command
		.args(["build", "-p", "util"])
		.env("XDG_RUNTIME_DIR", runtime)
		.env("VANGO_SUMMARY_DIR", attempt.path());
	fixture.run(command);
	let mut entries = fs::read_dir(attempt.path()).unwrap();
	let record: serde_json::Value =
		serde_json::from_slice(&fs::read(entries.next().unwrap().unwrap().path()).unwrap()).unwrap();
	assert!(entries.next().is_none());
	assert_eq!(record["incomplete"], true);
	assert_eq!(record["bypassed"], 0);
	assert_eq!(record["compiled"], 1);
	assert_eq!(record["misses"], serde_json::json!({}));
}

#[test]
fn overlapping_attempts_report_only_their_own_actions() {
	let fixture = Fixture::new();
	let start = |name: &str, package: &str| {
		let ws = fixture.workspace(name);
		let dir = fixture.path(&format!("summary-{name}"));
		fs::create_dir(&dir).unwrap();
		let child = fixture
			.command(&ws, &env::var("CARGO").unwrap())
			.args(["build", "-p", package])
			.env("VANGO_SUMMARY_DIR", &dir)
			.spawn()
			.unwrap();
		(child, dir)
	};
	let check = |(mut child, dir): (std::process::Child, PathBuf), compiled, hits| {
		assert!(child.wait().unwrap().success());
		let mut counts = (0, 0);
		for entry in fs::read_dir(dir).unwrap() {
			let bytes = fs::read(entry.unwrap().path()).unwrap();
			let json: serde_json::Value = serde_json::from_slice(&bytes).unwrap();
			assert!(!String::from_utf8_lossy(&bytes).contains('/'));
			assert_eq!(json["bypassed"], 0);
			assert_eq!(json["remote_hit"], 0);
			assert_eq!(json["failed"], 0);
			counts.0 += json["compiled"].as_u64().unwrap();
			counts.1 += json["local_hit"].as_u64().unwrap();
			assert_eq!(
				json["compiled"].as_u64().unwrap()
					+ json["local_hit"].as_u64().unwrap()
					+ json["bypassed"].as_u64().unwrap(),
				1
			);
		}
		assert_eq!(counts, (compiled, hits));
	};
	check(start("cold", "util"), 1u64, 0u64);
	fixture.client(|client| async move { client.flush().await.map(drop) });
	// The same package selection keeps CARGO_PRIMARY_PACKAGE identical to the producer's.
	let warm = start("warm", "util");
	let cold = start("other", "dep");
	check(warm, 0, 1);
	check(cold, 1, 0);
}

#[test]
fn printing_link_args_still_builds() {
	let fixture = Fixture::new();
	let ws = fixture.workspace("printing");
	write(&ws.join("main.rs"), "fn main() {}");
	for flags in [&["--print=link-args"][..], &["--print", "link-args"]] {
		let attempt = tempfile::tempdir().unwrap();
		let mut command = fixture.command(&ws, SHIM);
		command
			.args(["rustc", "main.rs"])
			.args(flags)
			.env("VANGO_SUMMARY_DIR", attempt.path());
		fixture.run(command);
		fs::remove_file(ws.join(format!("main{}", env::consts::EXE_SUFFIX))).unwrap();
		let mut entries = fs::read_dir(attempt.path()).unwrap();
		let record: serde_json::Value =
			serde_json::from_slice(&fs::read(entries.next().unwrap().unwrap().path()).unwrap()).unwrap();
		assert!(entries.next().is_none());
		assert_eq!(record["bypassed"], 1);
		assert_eq!(record["incomplete"], true);
	}
}

#[cfg(unix)]
#[test]
fn executables_run_while_other_threads_fork() {
	use std::sync::atomic::{AtomicBool, Ordering::Relaxed};

	/// Stops the forking threads even when the checks below panic, which would otherwise hang the scope.
	struct Stop<'a>(&'a AtomicBool);
	impl Drop for Stop<'_> {
		fn drop(&mut self) {
			self.0.store(true, Relaxed);
		}
	}

	let dir = TempDir::new().unwrap();
	let stop = AtomicBool::new(false);
	thread::scope(|scope| {
		for _ in 0..4 {
			scope.spawn(|| {
				while !stop.load(Relaxed) {
					Command::new("true").status().unwrap();
				}
			});
		}
		let _stop = Stop(&stop);
		for index in 0..40 {
			let copy = dir.path().join(format!("shim{index}"));
			install(SHIM, &copy);
			// Spawning is what fails with `ETXTBSY`; the shim's own exit status is not under test.
			Command::new(&copy).output().unwrap();
			let echo = dir.path().join(format!("echo{index}"));
			script(&echo, "#!/bin/sh\n");
			Command::new(&echo).output().unwrap();
		}
	});
}

#[cfg(target_os = "linux")]
#[test]
fn rustdoc_html_restores_and_merges() {
	let fixture = Fixture::new();
	// Documents each crate in turn when given an order, else both in parallel.
	let doc = |name: &str, source: &str, order: Option<[&str; 2]>, shim: bool, error: Option<&str>| {
		let ws = fixture.path(name);
		write(
			&ws.join("Cargo.toml"),
			"[workspace]\nmembers=['alpha','beta']\nresolver='3'\n",
		);
		// Both crates' blanket impl rows name the same std traits. Beta's module moves them to other
		// rows, which rustdoc 1.98.1's finalize would copy into the combined index unmapped.
		for (member, code) in [("alpha", source), ("beta", "pub mod inner {\n\tpub struct Other;\n}")] {
			write(
				&ws.join(member).join("Cargo.toml"),
				&format!("[package]\nname='{member}'\nversion='1.0.0'\nedition='2024'\n"),
			);
			write(&ws.join(member).join("src/lib.rs"), code);
		}
		let cargo = || {
			let mut cargo = if shim {
				fixture.shim_cargo(&ws)
			} else {
				fixture.command(&ws, &env::var("CARGO").unwrap())
			};
			cargo
				.env_remove("RUSTC_WRAPPER")
				.env("RUSTDOCFLAGS", "-D warnings")
				.args(["doc", "--lib"]);
			cargo
		};
		let runs: Vec<Vec<&str>> = match (order, error) {
			(_, Some(_)) => vec![vec!["-p", "alpha"]],
			(Some(order), None) => order.iter().map(|member| vec!["-p", member]).collect(),
			(None, None) => vec![vec!["--workspace"]],
		};
		for args in runs {
			let output = cargo().args(args).output().unwrap();
			fixture.client(|client| async move { client.flush().await.map(drop) });
			assert_eq!(output.status.success(), error.is_none(), "{}", text(&output));
			if let Some(error) = error {
				assert!(text(&output).contains(error), "{}", text(&output));
			}
		}
		ws.join("target/doc")
	};
	let source = "/// Original\npub struct Example;";
	let stock = |order: [&str; 2]| doc(&format!("stock-{}", order.join("-")), source, Some(order), false, None);
	let (alpha_first, beta_first) = (stock(["alpha", "beta"]), stock(["beta", "alpha"]));
	let first = doc("first", source, Some(["alpha", "beta"]), true, None);
	assert_eq!(fixture.stats().actions, 2);
	assert_doc_trees_equal(&alpha_first, &first, true);
	// Both crates restore, finalizing in the other order.
	let second = doc("second", source, Some(["beta", "alpha"]), true, None);
	assert_eq!(fixture.stats().local_hits, 2);
	assert_doc_trees_equal(&beta_first, &second, true);
	// help.html and settings.html name the last writer in data-current-crate, which a parallel build
	// leaves to chance, so compare with the stock tree for that order.
	let parallel = doc("parallel", source, None, true, None);
	assert_eq!(fixture.stats().local_hits, 4);
	let help = fs::read_to_string(parallel.join("help.html")).unwrap();
	let stock = if help.contains("data-current-crate=\"alpha\"") {
		&beta_first
	} else {
		&alpha_first
	};
	assert_doc_trees_equal(stock, &parallel, true);
	let edited = doc("edited", "/// Edited\npub struct Example;", None, true, None);
	assert!(
		fs::read_to_string(edited.join("alpha/struct.Example.html"))
			.unwrap()
			.contains("Edited")
	);
	assert_eq!(fixture.stats().actions, 3);
	let bad = "//! [Missing]\n";
	doc("bad", bad, None, true, Some("unresolved link"));
	let hits = fixture.stats().local_hits;
	doc("again", bad, None, true, Some("unresolved link"));
	assert_eq!(fixture.stats().local_hits, hits + 1);
	doc(
		"unstable",
		"#![cfg_attr(doc, feature(test))]",
		None,
		true,
		Some("feature `test`"),
	);
}

#[cfg(target_os = "linux")]
#[test]
fn rustdoc_html_keys_local_links() {
	let fixture = Fixture::new();
	let render = |name: &str, local: bool, sibling: bool| {
		// Only the util dependency and rustdoc actions belong in the hit counts. The general
		// workspace also builds an unrelated dependency and runs a build script.
		let ws = fixture.path(name);
		write(
			&ws.join("app/Cargo.toml"),
			"[package]\nname='app'\nversion='0.1.0'\nedition='2024'\n[dependencies]\nutil={path='../util'}\n",
		);
		write(
			&ws.join("util/Cargo.toml"),
			"[package]\nname='util'\nversion='0.1.0'\nedition='2024'\n",
		);
		write(
			&ws.join("Cargo.toml"),
			"[workspace]\nmembers=['app','util','other']\nresolver='3'\n",
		);
		write(
			&ws.join("other/Cargo.toml"),
			"[package]\nname='other'\nversion='0.1.0'\nedition='2024'\n",
		);
		write(&ws.join("other/src/lib.rs"), "pub struct Other;");
		write(&ws.join("util/src/lib.rs"), "pub struct Item;");
		write(&ws.join("app/src/lib.rs"), "pub fn item() -> util::Item { util::Item }");
		// app sorts before util, but its path-only reference must not hide util's searchable Item.
		for member in [sibling.then_some("other"), local.then_some("util"), Some("app")]
			.into_iter()
			.flatten()
		{
			let args = ["doc", "-p", member, "--lib", "--no-deps"];
			fixture.run(fixture.shim_cargo(&ws).args(args));
			fixture.run(
				fixture
					.command(&ws, &env::var("CARGO").unwrap())
					.env_remove("RUSTC_WRAPPER")
					.args(args)
					.args(["--target-dir", "stock"]),
			);
		}
		assert_doc_trees_equal(
			&ws.join("stock/doc/search.index"),
			&ws.join("target/doc/search.index"),
			false,
		);
		assert_eq!(
			find_file_containing(&ws.join("target/doc/search.index/crateNames"), "util").is_some(),
			local,
			"merged search index does not match the local util crate"
		);
		let page = fs::read_to_string(ws.join("target/doc/app/fn.item.html")).unwrap();
		assert_eq!(page.contains("../util/struct.Item.html"), local);
	};
	render("remote", false, false);
	assert_eq!(fixture.stats().actions, 2); // util metadata and app docs
	render("local", true, false);
	assert_eq!(fixture.stats().actions, 4); // util docs and app docs with a local link
	let hits = fixture.stats().local_hits;
	// Only the unrelated sibling should miss.
	render("restored", true, true);
	let restored = fixture.stats();
	assert_eq!(restored.actions, 5);
	assert_eq!(restored.local_hits, hits + 3);
}

#[cfg(target_os = "linux")]
#[test]
fn incremental_seeds_survive_edits_and_keep_runtime_paths() {
	let fixture = Fixture::new();
	let build = |name: &str, value: usize| {
		let checkout = fixture.path(name);
		write(&checkout.join(".git"), "gitdir: /elsewhere\n");
		write(&checkout.join("shared"), "sibling");
		let ws = checkout.join("nested");
		write(
			&ws.join("Cargo.toml"),
			"[package]\nname='seed'\nversion='1.0.0'\nedition='2024'\n",
		);
		write(&ws.join("fixture"), name);
		write(&ws.join("absolute.rs"), "file!()");
		write(
			&ws.join("src/main.rs"),
			&format!(
				r#"
fn main() {{
    assert_eq!(include_str!("../../shared"), "sibling");
    assert_eq!(include!(concat!(env!("CARGO_MANIFEST_DIR"), "/absolute.rs")), "./absolute.rs");
    let dir = env!("CARGO_MANIFEST_DIR");
    println!("{{}} {value}", std::fs::read_to_string(format!("{{dir}}/fixture")).unwrap());
}}
"#
			),
		);
		let mut cargo = fixture.command(&ws, &env::var("CARGO").unwrap());
		let output = fixture.run(
			cargo
				.env("CARGO_INCREMENTAL", "1")
				.env("RUSTC_BOOTSTRAP", "1")
				.env("RUSTFLAGS", "-Zincremental-info")
				.args(["build", "--message-format=json"]),
		);
		let log = text(&output);
		let inc = ws.join("target/debug/incremental");
		if name == "first" && value > 0 {
			assert!(
				fs::read_dir(&inc).is_ok(),
				"rustc did not create an incremental session directory\n{log}"
			);
			assert!(
				!log.contains("completely ignoring cache because of differing commandline arguments"),
				"rustc did not reuse the incremental session\n{log}"
			);
		}
		// The second checkout has a different remapped command line, so rustc must reject the
		// first checkout's session and create its own directory. The runtime and dep-info checks
		// below prove that this fresh session still uses the restored checkout paths.
		assert!(!log.contains("/vango/") && !log.contains("vango-shim:"), "{log}");
		assert_eq!(
			run(Command::new(ws.join("target/debug/seed"))).stdout,
			format!("{name} {value}\n").as_bytes()
		);
		assert!(
			fs::read_dir(&inc).unwrap().any(|entry| entry
				.unwrap()
				.file_name()
				.as_encoded_bytes()
				.starts_with(b"vango-")),
			"{log}"
		);
		for path in debug_files(&ws) {
			if path.extension().is_some_and(|ext| ext == "d") {
				let deps = fs::read_to_string(&path).unwrap();
				let escaped_ws = ws.to_str().unwrap().replace(' ', r"\ ");
				assert!(
					!deps.contains("/vango/") && deps.contains(&escaped_ws),
					"{}: {deps}",
					path.display()
				);
			}
		}
		fixture.stats()
	};
	assert_eq!(build("first", 0).actions, 2);
	for edit in 1..=5 {
		assert_eq!(build("first", edit).actions, 2 + edit as u64);
	}
	// The body and manifest directory both changed. Only a seed can hit.
	let stats = build("second tree", 6);
	assert_eq!((stats.local_hits, stats.actions), (1, 9), "{stats:?}");
}

#[cfg(target_os = "macos")]
#[test]
fn restored_proc_macro_install_name() {
	let fixture = Fixture::new();
	let workspace = |name: &str| {
		let ws = fixture.path(name);
		write(
			&ws.join("Cargo.toml"),
			"[workspace]\nmembers = [\"app\", \"identity\"]\nresolver = \"3\"\n",
		);
		write(
			&ws.join("identity/Cargo.toml"),
			"[package]\nname = \"identity\"\nversion = \"0.1.0\"\nedition = \"2024\"\n[lib]\nproc-macro = true\n",
		);
		write(
			&ws.join("identity/src/lib.rs"),
			"use proc_macro::TokenStream;\n#[proc_macro]\npub fn id(input: TokenStream) -> TokenStream { input }\n",
		);
		write(
			&ws.join("app/Cargo.toml"),
			"[package]\nname = \"app\"\nversion = \"0.1.0\"\nedition = \"2024\"\n[dependencies]\nidentity = { path = \"../identity\" }\n",
		);
		write(
			&ws.join("app/src/main.rs"),
			&format!("fn main() {{ println!(identity::id!(\"{name}\")); }}\n"),
		);
		ws
	};
	let install_name = |ws: &Path| {
		let dylib = debug_files(ws)
			.into_iter()
			.find(|path| path.extension().is_some_and(|ext| ext == "dylib"))
			.unwrap();
		let output = run(Command::new("otool").arg("-D").arg(&dylib));
		let id = String::from_utf8(output.stdout).unwrap();
		(dylib, id.lines().nth(1).unwrap().to_owned())
	};
	let producer = workspace("producer");
	fixture.cargo(&producer, &["build", "-p", "app"]);
	fs::remove_dir_all(producer).unwrap();
	let before = fixture.stats();
	// Only the proc macro can hit. The app embeds this worktree's name.
	let consumer = workspace("consumer");
	fixture.cargo(&consumer, &["build", "-p", "app"]);
	assert_eq!(fixture.stats().local_hits - before.local_hits, 1);
	let (path, id) = install_name(&consumer);
	assert_eq!(id, format!("@rpath/{}", path.file_name().unwrap().to_str().unwrap()));
	assert_eq!(app(&consumer), "consumer\n");

	let custom = workspace("custom");
	fixture.cargo(
		&custom,
		&[
			"rustc",
			"-p",
			"identity",
			"--",
			"-C",
			"link-arg=-Wl,-install_name,@rpath/custom",
		],
	);
	assert_eq!(install_name(&custom).1, "@rpath/custom");
}

#[cfg(all(target_os = "linux", any(target_arch = "x86_64", target_arch = "aarch64")))]
#[test]
fn broker_does_not_replay_a_script_without_declared_inputs() {
	let fixture = Fixture::new();
	let build = |name, data, header, link| {
		let ws = undeclared_workspace(
			&fixture,
			name,
			data,
			"x",
			r#"
			assert!(env::var_os("VANGO_SHIM_CC_BROKER").is_some());
			if fs::read_link("data.txt").is_ok() {
				println!("cargo::rustc-env=VANGO_FIXTURE=link");
			}
			let result = std::process::Command::new(env::var_os("CC").unwrap())
				.current_dir("sub")
				.env("CPATH", "..")
				.stdin(std::process::Stdio::inherit())
				.args(["-c", "native.c", "-o"])
				.arg(format!("{}/native.o", env::var("OUT_DIR").unwrap()))
				.output().unwrap();
			assert!(result.status.success(), "{result:?}");
			assert!(String::from_utf8_lossy(&result.stderr).contains("broker diagnostic"));
		"#,
		);
		write(
			&ws.join("app/sub/native.c"),
			"#include <value.h>\n#warning broker diagnostic\nint value = VALUE;\n",
		);
		write(&ws.join("app/value.h"), header);
		if link {
			fs::rename(ws.join("app/data.txt"), ws.join("app/target.txt")).unwrap();
			std::os::unix::fs::symlink("target.txt", ws.join("app/data.txt")).unwrap();
		}
		fixture.cargo(&ws, &["build"]);
		app(&ws)
	};
	let header = "#define VALUE 1\n";
	let first = build("a", "one", header, false);
	assert_ne!(first, build("b", "one", header, false));
	assert_ne!(first, build("c", "one", "#define VALUE 2\n", false));
	assert!(build("d", "two", header, false).starts_with("42 two x "));
	assert_eq!(build("e", "one", header, true), "42 link\n");
}

#[cfg(target_os = "linux")]
#[test]
fn broker_refuses_external_outputs() {
	let fixture = Fixture::new();
	let (cc, _) = logcc(&fixture);
	let build = |name| {
		let ws = undeclared_workspace(
			&fixture,
			name,
			"one",
			"x",
			r#"
			assert!(env::var_os("VANGO_SHIM_CC_BROKER").is_some());
			let link = std::path::PathBuf::from(env::var_os("OUT_DIR").unwrap()).join("link");
			std::os::unix::fs::symlink(env::current_dir().unwrap(), &link).unwrap();
			for path in [std::path::PathBuf::from("external.o"), link.join("other.o")] {
				assert!(std::process::Command::new(env::var_os("CC").unwrap())
					.args(["-c", "native.c", "-o"]).arg(path).status().unwrap().success());
			}
			fs::remove_file(link).unwrap();
		"#,
		);
		write(&ws.join("app/native.c"), "int value;\n");
		let mut cmd = fixture.command(&ws, &env::var("CARGO").unwrap());
		fixture.run(cmd.env("CC", &cc).arg("build"));
		// Only the broker adds a depfile for a cacheable compile.
		assert!(
			!fs::read_to_string(fixture.path("xdg-cache/vango-shim/cc.log"))
				.unwrap()
				.contains(" -MD ")
		);
		assert!(ws.join("app/external.o").is_file());
		assert!(ws.join("app/other.o").is_file());
		app(&ws)
	};
	assert_ne!(build("a"), build("b"));
}

#[cfg(target_os = "linux")]
#[test]
fn nested_script_drops_outer_broker() {
	let fixture = Fixture::new();
	let ws = fixture.workspace("nested");
	script(
		&ws.join("build_script_build.real"),
		"#!/bin/sh\ntest -z \"$VANGO_SHIM_CC_BROKER\"\n",
	);
	let mut cmd = fixture.command(&ws, SHIM);
	// A nonempty OUT_DIR runs directly, with no inner broker to mask an inherited one.
	cmd.arg("--vango-build-script")
		.arg(ws.join("build-script-build"))
		.env("OUT_DIR", &ws)
		.env("VANGO_SHIM_CC_BROKER", "outer");
	fixture.run(cmd);
}

#[cfg(target_os = "linux")]
#[test]
fn broker_script_hit_saves_the_executed_compiler_cpu() {
	let fixture = Fixture::new();
	let ws = fixture.workspace("cpu");
	let out = ws.join("out");
	write(&ws.join("native.c"), "int value;");
	write(&ws.join("trigger"), "one");
	script(
		&ws.join("build_script_build.real"),
		r#"#!/bin/sh
set -e
test -n "$VANGO_SHIM_CC_BROKER"
echo cargo:rerun-if-changed=trigger
"$CC" -c native.c -o "$OUT_DIR/object.o"
"#,
	);
	let build = || {
		fs::create_dir_all(&out).unwrap();
		let mut cmd = fixture.command(&ws, SHIM);
		cmd.arg("--vango-build-script")
			.arg(ws.join("build-script-build"))
			.env("OUT_DIR", &out)
			.env("CC", "cc")
			.env("HOST", "x86_64-unknown-linux-gnu")
			.env("TARGET", "x86_64-unknown-linux-gnu");
		fixture.run(cmd);
		fs::remove_file(out.join("object.o")).unwrap();
		fixture.stats().compile_cpu_ns_saved
	};
	let cold = build();
	let script = build();
	// Invalidate only the script to measure the very same compiler action separately.
	write(&ws.join("trigger"), "two");
	let compiler = build() - script;
	assert!(compiler > 0);
	assert!(
		script - cold >= compiler,
		"script saved {} ns, compiler saved {compiler} ns",
		script - cold
	);
}

#[cfg(target_os = "linux")]
#[test]
fn broker_setup_and_key_failures_run_the_compiler_once() {
	for setup in [false, true] {
		let fixture = Fixture::new();
		let ws = fixture.workspace("fallback");
		let (cc, _) = logcc(&fixture);
		let out = ws.join("out");
		fs::create_dir(&out).unwrap();
		write(&ws.join("native.c"), "int value;");
		let body = if setup {
			// A usable temporary directory whose socket path exceeds sockaddr_un.
			"test -z \"$VANGO_SHIM_CC_BROKER\""
		} else {
			// A path token collision prevents keying this invocation.
			"test -n \"$VANGO_SHIM_CC_BROKER\"; export INCLUDE=\x01"
		};
		script(
			&ws.join("build_script_build.real"),
			&format!("#!/bin/sh\nset -e\n{body}\n\"$CC\" -c native.c -o \"$OUT_DIR/object.o\"\n"),
		);
		let mut cmd = fixture.command(&ws, SHIM);
		if setup {
			let tmp = ws.join("t".repeat(108));
			fs::create_dir(&tmp).unwrap();
			cmd.env("TMPDIR", tmp);
		}
		cmd.arg("--vango-build-script")
			.arg(ws.join("build-script-build"))
			.env("OUT_DIR", &out)
			.env("CC", cc)
			.env("HOST", "x86_64-unknown-linux-gnu")
			.env("TARGET", "x86_64-unknown-linux-gnu");
		fixture.run(cmd);
		assert!(out.join("object.o").is_file());
		let log = fs::read_to_string(fixture.path("xdg-cache/vango-shim/cc.log")).unwrap();
		assert_eq!(log.lines().count(), 1);
		if !setup {
			assert!(!log.contains(" -MD "));
		}
	}
}

#[cfg(target_os = "linux")]
#[test]
fn broker_returns_failed_compiler_output() {
	for (args, expected) in [
		("-c native.c", 23),
		("-c -Wa,--noexecstack native.S", 23),
		("-c -Wa,--noexecstack signal.S", 143),
	] {
		let fixture = Fixture::new();
		let ws = fixture.workspace("failed");
		let compiler = fixture.path("compiler");
		script(
			&compiler,
			r#"#!/bin/sh
test -z "$VANGO_SHIM_CC_BROKER$VANGO_SHIM_CC$VANGO_SHIM_SCRIPT_REPORT$VANGO_SHIM_SCRIPT_SOCKET$VANGO_SHIM_SCRIPT_ROOTS" || exit 2
printf 'stdout\n'
printf 'stderr\n' >&2
case "$*" in *signal.S*) kill -TERM $$ ;; esac
exit 23
"#,
		);
		script(
			&ws.join("build_script_build.real"),
			r#"#!/bin/sh
"$CC" $ARGS -o "$OUT_DIR/object.o"
"#,
		);
		write(&ws.join("native.c"), "int value;");
		write(&ws.join("native.S"), ".byte 1\n");
		let out = ws.join("out");
		fs::create_dir(&out).unwrap();
		let output = fixture
			.command(&ws, SHIM)
			.arg("--vango-build-script")
			.arg(ws.join("build-script-build"))
			.env("OUT_DIR", out)
			.env("CC", compiler)
			.env("ARGS", args)
			.env("HOST", "x86_64-unknown-linux-gnu")
			.env("TARGET", "x86_64-unknown-linux-gnu")
			.output()
			.unwrap();
		assert_eq!(output.status.code(), Some(expected), "{output:?}");
		assert_eq!(output.stdout, b"stdout\n");
		assert!(output.stderr.starts_with(b"stderr\n"));
		if expected == 23 {
			assert_eq!(output.stderr, b"stderr\n");
		}
	}
}

#[cfg(target_os = "linux")]
#[test]
fn broker_reaps_a_cancelled_compiler_without_failing_the_script() {
	for args in ["-c native.c", "-c -Wa,--noexecstack native.S"] {
		let fixture = Fixture::new();
		let ws = fixture.workspace("cancel");
		let compiler = fixture.path("compiler");
		let out = ws.join("out");
		fs::create_dir(&out).unwrap();
		run(Command::new("mkfifo").current_dir(&ws).args(["ready", "block"]));
		script(&compiler, "#!/bin/sh\necho $$ > ready\nread line < block\n");
		write(&ws.join("native.c"), "int value;");
		write(&ws.join("native.S"), ".byte 1\n");
		script(
			&ws.join("build_script_build.real"),
			r#"#!/bin/sh
"$CC" $ARGS -o "$OUT_DIR/object.o" &
client=$!
read compiler < ready
echo "$compiler" > pid
echo "$client" > client
echo cargo:rerun-if-changed=native.S
kill "$client"
wait "$client"
exit 0
"#,
		);
		let mut cmd = fixture.command(&ws, SHIM);
		cmd.arg("--vango-build-script")
			.arg(ws.join("build-script-build"))
			.env("OUT_DIR", out)
			.env("CC", compiler)
			.env("ARGS", args)
			.env("HOST", "x86_64-unknown-linux-gnu")
			.env("TARGET", "x86_64-unknown-linux-gnu");
		fixture.run(cmd);
		let pid = fs::read_to_string(ws.join("pid")).unwrap();
		assert_ne!(pid, fs::read_to_string(ws.join("client")).unwrap());
		assert!(!Path::new("/proc").join(pid.trim()).exists());
		assert_eq!(fixture.stats().actions, 0);
	}
}

#[cfg(all(target_os = "linux", any(target_arch = "x86_64", target_arch = "aarch64")))]
fn unwrapped_cc() -> PathBuf {
	// The Nix shell wrapper probes /dev/tty, which the tracer correctly refuses to replay.
	if let Some(nix) = env::var_os("NIX_CC") {
		let gcc = fs::read_to_string(Path::new(&nix).join("nix-support/orig-cc")).unwrap();
		Path::new(gcc.trim()).join("bin/gcc")
	} else {
		"cc".into()
	}
}

#[cfg(all(target_os = "linux", any(target_arch = "x86_64", target_arch = "aarch64")))]
#[test]
fn local_assembly_keys_the_script_on_assembler_includes() {
	let fixture = Fixture::new();
	let build = |name, value| {
		let ws = undeclared_workspace(
			&fixture,
			name,
			"one",
			"x",
			r#"
			assert!(std::process::Command::new(env::var_os("CC").unwrap())
				.args(["-c", "native.s", "-o"])
				.arg(format!("{}/native.o", env::var("OUT_DIR").unwrap()))
				.status().unwrap().success());
		"#,
		);
		write(&ws.join("app/native.s"), ".include \"value.inc\"\n");
		write(&ws.join("app/value.inc"), value);
		let mut cmd = fixture.command(&ws, &env::var("CARGO").unwrap());
		cmd.env("CC", unwrapped_cc());
		fixture.run(cmd.arg("build"));
		app(&ws)
	};
	let first = build("a", ".byte 1\n");
	assert_eq!(first, build("b", ".byte 1\n"));
	assert_ne!(first, build("c", ".byte 2\n"));
}

#[cfg(target_os = "linux")]
#[test]
fn broker_observes_inline_assembly_and_client_umask() {
	use std::os::unix::fs::PermissionsExt;
	let fixture = Fixture::new();
	let ws = fixture.workspace("inline");
	let out = ws.join("out");
	fs::create_dir(&out).unwrap();
	write(&ws.join("native.c"), r#"asm(".incbin \"payload.bin\"");"#);
	script(
		&ws.join("build_script_build.real"),
		r#"#!/bin/sh
set -e
umask "$MASK"
"$CC" -c native.c -o "$OUT_DIR/object.o"
"#,
	);
	let build = |payload, mask: &str| {
		write(&ws.join("payload.bin"), payload);
		let mut cmd = fixture.command(&ws, SHIM);
		cmd.arg("--vango-build-script")
			.arg(ws.join("build-script-build"))
			.env("OUT_DIR", &out)
			.env("MASK", mask)
			.env("CC", "cc")
			.env("HOST", "x86_64-unknown-linux-gnu")
			.env("TARGET", "x86_64-unknown-linux-gnu");
		fixture.run(cmd);
		let path = out.join("object.o");
		let mode = fs::metadata(&path).unwrap().permissions().mode() & 0o777;
		let bytes = fs::read(&path).unwrap();
		fs::remove_file(path).unwrap();
		(bytes, mode)
	};
	let (first, _) = build("one", "022");
	let (second, _) = build("two", "022");
	assert!(first != second, "the assembler must read the changed payload");
	assert_eq!(build("two", "077").1, 0o600);
}

#[cfg(target_os = "linux")]
#[test]
fn broker_counts_a_compile_once_when_stream_replay_fails() {
	let fixture = Fixture::new();
	let ws = fixture.workspace("replay");
	let out = ws.join("out");
	fs::create_dir(&out).unwrap();
	let attempt = tempfile::tempdir().unwrap();
	write(&ws.join("native.c"), "#warning diagnostic\nint value;");
	script(
		&ws.join("build_script_build.real"),
		r#"#!/bin/sh
! "$CC" -c native.c -o "$OUT_DIR/object.o" 2>/dev/full
"#,
	);
	let mut cmd = fixture.command(&ws, SHIM);
	cmd.arg("--vango-build-script")
		.arg(ws.join("build-script-build"))
		.env("OUT_DIR", &out)
		.env("VANGO_SUMMARY_DIR", attempt.path())
		.env("CC", "cc")
		.env("HOST", "x86_64-unknown-linux-gnu")
		.env("TARGET", "x86_64-unknown-linux-gnu");
	fixture.run(cmd);
	assert!(out.join("object.o").exists());
	assert_eq!(fs::read_dir(attempt.path()).unwrap().count(), 2);
}

#[cfg(target_os = "linux")]
#[test]
fn interrupting_the_script_reaps_its_brokered_compiler() {
	use rustix::process::{Pid, Signal, kill_process_group};
	use std::{
		io::{BufRead, BufReader},
		os::unix::process::CommandExt,
		process::Stdio,
	};
	let fixture = Fixture::new();
	let ws = fixture.workspace("interrupt");
	let compiler = fixture.path("compiler");
	let out = ws.join("out");
	fs::create_dir(&out).unwrap();
	run(Command::new("mkfifo").current_dir(&ws).args(["ready", "block"]));
	// Dropping the writer also releases the compiler if the assertion fails.
	let _block = fs::OpenOptions::new()
		.read(true)
		.write(true)
		.open(ws.join("block"))
		.unwrap();
	script(&compiler, "#!/bin/sh\nexec 3<block\necho $$ > ready\nread line <&3\n");
	write(&ws.join("native.c"), "int value;");
	script(
		&ws.join("build_script_build.real"),
		r#"#!/bin/sh
"$CC" -c native.c -o "$OUT_DIR/object.o" &
read compiler < ready
echo "$compiler"
wait
"#,
	);
	let mut broker = fixture
		.command(&ws, SHIM)
		.arg("--vango-build-script")
		.arg(ws.join("build-script-build"))
		.env("OUT_DIR", out)
		.env("CC", compiler)
		.env("HOST", "x86_64-unknown-linux-gnu")
		.env("TARGET", "x86_64-unknown-linux-gnu")
		.process_group(0)
		.stdout(Stdio::piped())
		.spawn()
		.unwrap();
	let mut pid = String::new();
	BufReader::new(broker.stdout.take().unwrap())
		.read_line(&mut pid)
		.unwrap();
	let pid = pid.trim().parse::<u32>().unwrap();
	kill_process_group(Pid::from_child(&broker), Signal::TERM).unwrap();
	assert!(!broker.wait().unwrap().success());
	let alive = Path::new("/proc").join(pid.to_string()).exists();
	assert!(!alive, "compiler {pid} survived the interrupted build");
}

#[cfg(target_os = "linux")]
#[test]
fn rejected_assembly_matches_the_driver_without_publishing_the_script() {
	let fixture = Fixture::new();
	let ws = fixture.workspace("assembly");
	let out = ws.join("out");
	fs::create_dir(&out).unwrap();
	write(
		&ws.join("native.S"),
		r#"
#if __has_include("optional.h")
#include "optional.h"
#endif
.byte FORCED, CONFIG, OPTIONAL
.include "value.inc"
.incbin "payload.bin"
"#,
	);
	write(&ws.join("forced.h"), "#define FORCED 1\n#define OPTIONAL 2\n");
	write(&ws.join("value.inc"), ".byte 3\n");
	write(&ws.join("payload.bin"), "four");
	write(&ws.join("config"), "5\n");
	let compiler = fixture.path("compiler");
	script(
		&compiler,
		r#"#!/bin/sh
set -e
read config < config
read pid comm state ppid group rest < /proc/self/stat
if [ -z "$REFERENCE" ]; then
    test "$pid" = "$group" || exit 42
    echo "$*" >> "$OUT_DIR/calls"
fi
exec cc "-DCONFIG=$config" "$@"
"#,
	);
	script(
		&ws.join("build_script_build.real"),
		r#"#!/bin/sh
set -e
echo cargo:rerun-if-changed=native.S
echo cargo:rerun-if-env-changed=CC
# The parent must remember the refusal even if the client cannot report it.
unset VANGO_SHIM_SCRIPT_REPORT
"$CC" --include=forced.h -c -Wa,--noexecstack native.S -o "$OUT_DIR/object.o"
"#,
	);
	let build = || {
		let mut cmd = fixture.command(&ws, SHIM);
		cmd.arg("--vango-build-script")
			.arg(ws.join("build-script-build"))
			.env("OUT_DIR", &out)
			.env("CC", &compiler)
			.env("HOST", "x86_64-unknown-linux-gnu")
			.env("TARGET", "x86_64-unknown-linux-gnu");
		fixture.run(cmd);
		let object = out.join("object.o");
		assert_eq!(
			fs::read_to_string(out.join("calls")).unwrap(),
			format!(
				"--include=forced.h -c -Wa,--noexecstack native.S -o {}\n",
				object.display()
			)
		);
		fs::remove_file(out.join("calls")).unwrap();
		let actual = fs::read(&object).unwrap();
		fs::remove_file(&object).unwrap();
		run(Command::new(&compiler)
			.env("REFERENCE", "1")
			.current_dir(&ws)
			.args(["--include=forced.h", "-c", "-Wa,--noexecstack", "native.S", "-o"])
			.arg(&object));
		assert_eq!(actual, fs::read(&object).unwrap());
		fs::remove_file(object).unwrap();
		assert_eq!(fixture.stats().actions, 0);
		actual
	};
	let mut prior = build();
	assert_eq!(prior, build());
	for (path, contents) in [
		("value.inc", ".byte 6\n"),
		("payload.bin", "seven"),
		("optional.h", "#undef OPTIONAL\n#define OPTIONAL 8\n"),
		("config", "9\n"),
		("forced.h", "#define FORCED 10\n#define OPTIONAL 2\n"),
	] {
		write(&ws.join(path), contents);
		let next = build();
		assert_ne!(prior, next, "{path}");
		prior = next;
	}
}
