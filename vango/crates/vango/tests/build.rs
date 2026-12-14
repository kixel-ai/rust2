//! End to end: vango builds and tests the fixture like Cargo, and serves repeat work from its stamps and
//! the daemon's cache.

mod fixture;

use std::{
	fs,
	path::{Path, PathBuf},
	process::{Command, Output},
};

use vango_cache::{Config, Daemon, Endpoint};

struct Harness {
	_dir: tempfile::TempDir,
	root: PathBuf,
	socket: PathBuf,
}

impl Harness {
	fn new() -> Self {
		Self::with_budget(1 << 30)
	}

	fn with_budget(budget: u64) -> Self {
		Self::with_config(|config| config.byte_budget = budget)
	}

	/// A harness whose daemon also serves its store as a hub, granting `token` the local namespace.
	fn hub(token: &str) -> (Self, String) {
		let digest = vango_cache::Hasher::new().update(token.as_bytes()).finalize();
		let grants = format!(r#"{{"{digest}": {{"read": ["local"], "write": ["local"]}}}}"#);
		let (sender, address) = std::sync::mpsc::channel();
		let harness = Self::with_daemon(
			|config| {
				config.hub = Some(vango_cache::Hub {
					listen: "127.0.0.1:0".parse().unwrap(),
					tokens: vango_cache::Hub::tokens(&grants).unwrap(),
					oidc: None,
				});
			},
			move |daemon| sender.send(daemon.hub_addr().unwrap()).unwrap(),
		);
		let address = address.recv().unwrap();
		(harness, format!("http://{address}"))
	}

	fn with_config(configure: impl FnOnce(&mut Config)) -> Self {
		Self::with_daemon(configure, |_| {})
	}

	fn with_daemon(configure: impl FnOnce(&mut Config), bound: impl FnOnce(&Daemon) + Send + 'static) -> Self {
		let mut builder = tempfile::Builder::new();
		#[cfg(unix)]
		{
			use std::os::unix::fs::PermissionsExt;
			builder.permissions(fs::Permissions::from_mode(0o700));
		}
		let dir = builder.prefix("vango").tempdir().unwrap();
		let root = fixture::write(&dir.path().join("ws"));
		let socket = dir.path().join("vango.sock");
		let mut config = Config::local(dir.path().join("cache"), 1 << 30, Endpoint::at(&socket).unwrap());
		configure(&mut config);
		let (ready, started) = std::sync::mpsc::channel();
		std::thread::spawn(move || {
			let runtime = tokio::runtime::Builder::new_current_thread()
				.enable_all()
				.build()
				.unwrap();
			runtime.block_on(async {
				let daemon = Daemon::bind(config).unwrap();
				bound(&daemon);
				ready.send(()).unwrap();
				daemon.serve().await.unwrap();
			});
		});
		started.recv().unwrap();
		Self {
			_dir: dir,
			root,
			socket,
		}
	}

	fn command(&self, args: &[&str]) -> Command {
		let mut command = Command::new(env!("CARGO_BIN_EXE_vango"));
		fixture::scrub(&mut command);
		command
			.args(args)
			.arg("--socket")
			.arg(&self.socket)
			.env_remove("APP_GREETING")
			.current_dir(&self.root);
		command
	}

	fn vango(&self, args: &[&str]) -> Output {
		let output = self.command(args).output().unwrap();
		assert!(
			output.status.success(),
			"vango {args:?} failed:\n{}",
			String::from_utf8_lossy(&output.stderr)
		);
		output
	}

	/// The `fresh`, `cached`, and `ran` counts from vango's summary line.
	fn counts(output: &Output) -> (usize, usize, usize) {
		let stderr = String::from_utf8_lossy(&output.stderr);
		let line = stderr
			.lines()
			.find(|l| l.starts_with("vango: "))
			.unwrap_or_else(|| panic!("no summary in:\n{stderr}"));
		let numbers: Vec<usize> = line
			.split(|c: char| !c.is_ascii_digit())
			.filter_map(|s| s.parse().ok())
			.collect();
		(numbers[1], numbers[2], numbers[3])
	}

	fn app(&self) -> String {
		run(&self.root.join("target/vango/debug/app"))
	}
}

fn run(program: &Path) -> String {
	let output = Command::new(program).output().unwrap();
	assert!(output.status.success());
	String::from_utf8(output.stdout).unwrap()
}

#[test]
fn builds_like_cargo_and_reuses_results() {
	let harness = Harness::new();
	let cold = harness.vango(&["build", "--workspace"]);
	let (fresh, cached, ran) = Harness::counts(&cold);
	assert_eq!((fresh, cached), (0, 0));
	assert!(ran > 0);

	// The binary behaves exactly as Cargo's build of the same workspace.
	let status = fixture::cargo()
		.args(["build", "--locked", "--workspace"])
		.current_dir(&harness.root)
		.status()
		.unwrap();
	assert!(status.success());
	let expected = run(&harness.root.join("target/debug/app"));
	assert_eq!(harness.app(), expected);
	assert_eq!(expected.trim(), "hello gen7 42 7 cfg=true speed=true");

	// Nothing changed: every action is fresh.
	assert_eq!(Harness::counts(&harness.vango(&["build", "--workspace"])), (ran, 0, 0));

	// A wiped target restores every action from the daemon.
	fs::remove_dir_all(harness.root.join("target/vango")).unwrap();
	assert_eq!(Harness::counts(&harness.vango(&["build", "--workspace"])), (0, ran, 0));
	assert_eq!(harness.app(), expected);

	// Editing the binary's source reruns only it.
	let main = harness.root.join("app/src/main.rs");
	fs::write(&main, "fn main() {\n\tprintln!(\"edited {}\", app::line());\n}\n").unwrap();
	assert_eq!(
		Harness::counts(&harness.vango(&["build", "--workspace"])),
		(ran - 1, 0, 1)
	);
	assert_eq!(harness.app(), format!("edited {expected}"));
}

#[test]
fn build_script_inputs_key_the_cache() {
	let harness = Harness::new();
	let (_, _, ran) = Harness::counts(&harness.vango(&["build", "-p", "app"]));

	// `rerun-if-env-changed` makes the variable an input of the script's run.
	let mut command = Command::new(env!("CARGO_BIN_EXE_vango"));
	fixture::scrub(&mut command);
	let output = command
		.args(["build", "-p", "app", "--socket"])
		.arg(&harness.socket)
		.env("APP_GREETING", "howdy")
		.current_dir(&harness.root)
		.output()
		.unwrap();
	assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
	// The run, and the lib and binary that read its `rustc-env`, rerun.
	assert_eq!(Harness::counts(&output), (ran - 3, 0, 3));
	assert!(harness.app().starts_with("howdy "));

	// Back to the original value: served from the cache.
	assert_eq!(
		Harness::counts(&harness.vango(&["build", "-p", "app"])),
		(ran - 3, 3, 0)
	);
	assert!(harness.app().starts_with("hello "));
}

/// Each test binary's `test result:` line without its timing, sorted.
fn results(stdout: &[u8]) -> Vec<String> {
	let mut results: Vec<String> = String::from_utf8_lossy(stdout)
		.lines()
		.filter(|l| l.starts_with("test result:"))
		.map(|l| l.split("; finished").next().unwrap().to_owned())
		.collect();
	results.sort();
	results
}

/// Run `cargo test` with `args` and return its results.
fn cargo_results(root: &Path, args: &[&str]) -> Vec<String> {
	let cargo = fixture::cargo()
		.args(["test", "--locked"])
		.args(args)
		.current_dir(root)
		.output()
		.unwrap();
	assert!(cargo.status.success(), "{}", String::from_utf8_lossy(&cargo.stderr));
	results(&cargo.stdout)
}

#[test]
fn tests_run_like_cargo() {
	let harness = Harness::new();
	let output = harness.vango(&["test", "--workspace"]);
	let stdout = String::from_utf8_lossy(&output.stdout);
	assert_eq!(results(&output.stdout), cargo_results(&harness.root, &["--workspace"]));
	assert!(stdout.contains("test test::doubles ... ok"));
	assert!(stdout.contains("custom harness ran"));
	assert!(stdout.contains("test expands ... ok"));
	assert!(stdout.contains("binary_prints_the_line ... ok"));
}

/// `sys`'s build script, reporting the platform it builds for through the value `app` prints.
const PLATFORM_SCRIPT: &str = r#"fn main() {
	println!("cargo::rerun-if-changed=build.rs");
	println!("cargo::metadata=value=7");
	let var = |name: &str| std::env::var(name).unwrap();
	let out = var("OUT_DIR");
	let value = format!("target={} host={} arch={}", var("TARGET"), var("HOST"), var("CARGO_CFG_TARGET_ARCH"));
	std::fs::create_dir_all(format!("{out}/nested")).unwrap();
	std::fs::write(format!("{out}/nested/value.txt"), value).unwrap();
}
"#;

/// With `--target`, target units compile for the target into their own directory while build scripts
/// and proc macros compile for the host, and a build script describes the platform of the crate it
/// builds for. The host's own triple builds the same way and its tests run like Cargo's.
#[test]
fn cross_compiles_target_units_only() {
	let harness = Harness::new();
	fs::write(harness.root.join("sys/build.rs"), PLATFORM_SCRIPT).unwrap();
	let host = fixture::host();
	harness.vango(&["build", "--workspace", "--target", "wasm32-wasip1"]);
	let wasm = fs::read(harness.root.join("target/vango/wasm32-wasip1/debug/app.wasm")).unwrap();
	assert!(wasm.starts_with(b"\0asm"));
	let reported = format!("target=wasm32-wasip1 host={host} arch=wasm32");
	assert!(wasm.windows(reported.len()).any(|w| w == reported.as_bytes()));
	let names = |dir: &str| -> Vec<String> {
		fs::read_dir(harness.root.join(dir))
			.unwrap()
			.map(|e| e.unwrap().file_name().into_string().unwrap())
			.collect()
	};
	let host_deps = names("target/vango/debug/deps");
	let target_deps = names("target/vango/wasm32-wasip1/debug/deps");
	assert!(host_deps.iter().any(|n| n.starts_with("libmacros-")));
	assert!(host_deps.iter().all(|n| !n.starts_with("libapp-")));
	assert!(target_deps.iter().any(|n| n.starts_with("libapp-")));
	assert!(target_deps.iter().all(|n| !n.starts_with("libmacros-")));
	// A build script compiles for the host, and its run for the target writes beside the target's units.
	assert!(names("target/vango/debug/build").iter().any(|n| n.starts_with("sys-")));
	let runs = names("target/vango/wasm32-wasip1/debug/build");
	assert!(runs.iter().any(|n| n.starts_with("sys-")));

	// `host-tuple` names the host's own triple, as in Cargo.
	harness.vango(&["build", "--workspace", "--target", "host-tuple"]);
	let line = run(&harness.root.join(format!("target/vango/{host}/debug/app")));
	assert!(line.contains(&format!("target={host} host={host} arch=")), "{line}");
	let output = harness.vango(&["test", "--workspace", "--target", &host]);
	assert_eq!(
		results(&output.stdout),
		cargo_results(&harness.root, &["--workspace", "--target", &host])
	);
	// Target tests link together in the target's directory, and the proc macro's host tests apart in
	// the host's, so no group mixes the two sides.
	if cfg!(target_os = "linux") {
		let table: serde_json::Value = serde_json::from_slice(
			&fs::read(harness.root.join(format!("target/vango/{host}/debug/vango-tests.json"))).unwrap(),
		)
		.unwrap();
		let launches = table.as_array().unwrap();
		let launch = |package: &str, target: &str| {
			launches
				.iter()
				.find(|l| l["package"] == package && l["target"] == target)
				.unwrap_or_else(|| panic!("no launch for {package} {target} in {table:#}"))
		};
		let executable = |launch: &serde_json::Value| PathBuf::from(launch["executable"].as_str().unwrap());
		let (app, run, expand) = (launch("app", "app"), launch("app", "run"), launch("macros", "expand"));
		for shared in [app, run, expand] {
			assert!(shared["test_id"].is_string(), "{shared:#}");
			assert_eq!(executable(shared), executable(app));
		}
		let target_deps = harness.root.join(format!("target/vango/{host}/debug/deps"));
		assert!(executable(app).starts_with(&target_deps), "{app:#}");
		// The proc macro's own tests are the only host test, so they link alone.
		let macros = launch("macros", "macros");
		assert_eq!(macros["isolated"], "alone", "{macros:#}");
		assert!(
			executable(macros).starts_with(harness.root.join("target/vango/debug/deps")),
			"{macros:#}"
		);
	}
	harness.vango(&["test", "--workspace", "--no-run", "--target", "wasm32-wasip1"]);

	// A runner matters only on a platform whose tests run: `RUSTFLAGS` keeps the target off this
	// host-only runner, so `app`'s tests run directly while a proc macro's, which run on the host, refuse.
	fs::create_dir(harness.root.join(".cargo")).unwrap();
	fs::write(
		harness.root.join(".cargo/config.toml"),
		"[target.'cfg(not(my_platform))']\nrunner = \"unused\"\n",
	)
	.unwrap();
	let test = |package: &str| {
		harness
			.command(&["test", "-p", package, "--target", &host])
			.env("RUSTFLAGS", "--cfg my_platform")
			.output()
			.unwrap()
	};
	let output = test("app");
	assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
	let output = test("macros");
	assert!(!output.status.success());
	let stderr = String::from_utf8_lossy(&output.stderr);
	assert!(stderr.contains("runner"), "{stderr}");
}

#[test]
fn test_targets_share_one_binary_unless_they_would_differ() {
	let harness = Harness::new();
	// A crate with a constructor that only some targets link.
	let workspace = harness.root.join("Cargo.toml");
	let manifest = fs::read_to_string(&workspace)
		.unwrap()
		.replace("\"optional\"]", "\"optional\", \"announcer\"]");
	fs::write(&workspace, manifest).unwrap();
	fs::create_dir_all(harness.root.join("announcer/src")).unwrap();
	fs::write(
		harness.root.join("announcer/Cargo.toml"),
		"[package]\nname = \"announcer\"\nversion = \"0.1.0\"\nedition = \"2024\"\n",
	)
	.unwrap();
	fs::write(
		harness.root.join("announcer/src/lib.rs"),
		r#"
extern "C" fn announce() { println!("crate constructor ran"); }
#[used]
#[unsafe(link_section = ".init_array")]
static ANNOUNCE: extern "C" fn() = announce;
pub fn linked() {}
"#,
	)
	.unwrap();
	let helper = harness.root.join("helper/Cargo.toml");
	let manifest =
		fs::read_to_string(&helper).unwrap() + "\n[dev-dependencies]\nannouncer = { path = \"../announcer\" }\n";
	fs::write(&helper, manifest).unwrap();
	let status = fixture::cargo()
		.args(["generate-lockfile", "--offline"])
		.current_dir(&harness.root)
		.status()
		.unwrap();
	assert!(status.success());
	let tests = harness.root.join("helper/tests");
	fs::create_dir_all(&tests).unwrap();
	for (name, source) in [
		("plain", "#[test] fn plain() { let _ = helper::testing(); }"),
		("other", "#[test] fn other() { assert_eq!(1 + 1, 2); }"),
		("linked_a", "#[test] fn a() { announcer::linked(); }"),
		("linked_b", "#[test] fn b() { announcer::linked(); }"),
		// Each check below fails if its target runs from the shared binary.
		(
			"alloc",
			r#"
use std::{alloc::{GlobalAlloc, Layout, System}, sync::atomic::{AtomicUsize, Ordering}};
static COUNT: AtomicUsize = AtomicUsize::new(0);
struct Counting;
unsafe impl GlobalAlloc for Counting {
	unsafe fn alloc(&self, layout: Layout) -> *mut u8 { COUNT.fetch_add(1, Ordering::Relaxed); unsafe { System.alloc(layout) } }
	unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) { unsafe { System.dealloc(ptr, layout) } }
}
#[global_allocator]
static GLOBAL: Counting = Counting;
#[test] fn counts() { let before = COUNT.load(Ordering::Relaxed); drop(vec![1u8; 9]); assert!(COUNT.load(Ordering::Relaxed) > before); }
"#,
		),
		(
			"exe",
			r#"#[test] fn names_itself() { let exe = std::env::current_exe().unwrap(); assert!(exe.file_name().unwrap().to_str().unwrap().starts_with("exe-")); }"#,
		),
		(
			"ctor",
			r#"
extern "C" fn announce() { println!("test constructor ran"); }
#[used]
#[unsafe(link_section = ".init_array")]
static ANNOUNCE: extern "C" fn() = announce;
#[test] fn constructed() {}
"#,
		),
		(
			"dup_a",
			"#[unsafe(no_mangle)] pub extern \"C\" fn vango_fixture_dup() -> u32 { 1 }\n#[test] fn a() { assert_eq!(vango_fixture_dup(), 1); }",
		),
		(
			"dup_b",
			"#[unsafe(no_mangle)] pub extern \"C\" fn vango_fixture_dup() -> u32 { 2 }\n#[test] fn b() { assert_eq!(vango_fixture_dup(), 2); }",
		),
	] {
		fs::write(tests.join(format!("{name}.rs")), source).unwrap();
	}
	let output = harness.vango(&["test", "--workspace"]);
	let cargo = fixture::cargo()
		.args(["test", "--locked", "--workspace"])
		.current_dir(&harness.root)
		.output()
		.unwrap();
	assert!(cargo.status.success(), "{}", String::from_utf8_lossy(&cargo.stderr));
	assert_eq!(results(&output.stdout), results(&cargo.stdout));
	for line in ["test constructor ran", "crate constructor ran"] {
		let count = |stdout: &[u8]| String::from_utf8_lossy(stdout).matches(line).count();
		assert_eq!(count(&output.stdout), count(&cargo.stdout), "{line}");
	}

	let table: serde_json::Value =
		serde_json::from_slice(&fs::read(harness.root.join("target/vango/debug/vango-tests.json")).unwrap()).unwrap();
	let launch = |package: &str, target: &str| {
		table
			.as_array()
			.unwrap()
			.iter()
			.find(|l| l["package"] == package && l["target"] == target)
			.unwrap_or_else(|| panic!("no launch for {package} {target} in {table:#}"))
			.clone()
	};
	for (target, reason) in [
		("alloc", "global-allocator"),
		("exe", "current-exe"),
		("ctor", "section"),
		("dup_a", "symbol"),
		("dup_b", "symbol"),
	] {
		let launch = launch("helper", target);
		assert_eq!(launch["isolated"], reason, "{launch:#}");
		assert!(launch["test_id"].is_null());
	}
	// Every other harness, the custom one and the proc macro's own tests included, shares one binary.
	let shared: Vec<_> = [
		("helper", "plain"),
		("helper", "other"),
		("app", "app"),
		("app", "run"),
		("app", "custom"),
		("macros", "macros"),
		("macros", "expand"),
	]
	.into_iter()
	.map(|(package, target)| launch(package, target))
	.collect();
	for launch in &shared {
		assert!(launch["isolated"].is_null(), "{launch:#}");
		assert!(launch["test_id"].is_string(), "{launch:#}");
		assert_eq!(launch["executable"], shared[0]["executable"]);
	}
	// The targets linking the constructor's crate share a binary of their own.
	let (a, b) = (launch("helper", "linked_a"), launch("helper", "linked_b"));
	assert!(a["isolated"].is_null() && a["test_id"].is_string(), "{a:#}");
	assert_eq!(a["executable"], b["executable"]);
	assert_ne!(a["executable"], shared[0]["executable"]);

	// Nothing changed: the links are fresh too. A wiped target restores them from the daemon.
	let (_, _, ran) = Harness::counts(&harness.vango(&["test", "--workspace", "--no-run"]));
	assert_eq!(ran, 0);
	fs::remove_dir_all(harness.root.join("target/vango")).unwrap();
	let restored = harness.vango(&["test", "--workspace"]);
	assert_eq!(Harness::counts(&restored).2, 0);
	assert_eq!(results(&restored.stdout), results(&cargo.stdout));

	// Recorded links name this checkout's files, so another worktree restores them after this one is gone.
	let mut harness = harness;
	let second = harness.root.with_file_name("second");
	let copied = Command::new("cp")
		.arg("-r")
		.arg(&harness.root)
		.arg(&second)
		.status()
		.unwrap();
	assert!(copied.success());
	fs::remove_dir_all(second.join("target")).unwrap();
	fs::remove_dir_all(&harness.root).unwrap();
	harness.root = second;
	let moved = harness.vango(&["test", "--workspace", "-v"]);
	let stderr = String::from_utf8_lossy(&moved.stderr);
	assert!(
		stderr.contains("Cached compiling test `linked_a` of helper"),
		"{stderr}"
	);
	// The constructor crate's group names its crate relative to the profile, so its link restores too.
	let linked = Path::new(a["executable"].as_str().unwrap())
		.file_name()
		.unwrap()
		.to_str()
		.unwrap()
		.to_owned();
	assert!(stderr.contains(&format!("Cached linking {linked}")), "{stderr}");
	assert_eq!(results(&moved.stdout), results(&cargo.stdout));

	// Relinking an edited target that links alone leaves its compile's outputs alone, so the next run
	// finds both fresh instead of trading the old and new executables through the cache, with one
	// job token to share between compiles and links.
	let exe = harness.root.join("helper/tests/exe.rs");
	fs::write(&exe, fs::read_to_string(&exe).unwrap() + "\n#[test] fn edited() {}\n").unwrap();
	let edited = harness.vango(&["test", "--workspace", "--no-run", "-j1"]);
	assert!(Harness::counts(&edited).2 > 0);
	let (_, cached, ran) = Harness::counts(&harness.vango(&["test", "--workspace", "--no-run", "-j1"]));
	assert_eq!((cached, ran), (0, 0));
}

/// A `panic = "abort"` profile under Cargo's `panic-abort-tests` switch runs the tests as Cargo's
/// `-Z panic-abort-tests` does, reusing the libraries `build` compiled; where rustc refuses unstable
/// flags, the tests rebuild those libraries to unwind. A proc macro's lib tests unwind like the macro, where Cargo's fail to link, and its integration
/// tests link the abort libraries.
#[test]
fn abort_tests_run_like_cargo_and_reuse_the_build() {
	let reused = |bootstrap: &str| {
		let harness = Harness::new();
		let vango = |args: &[&str]| {
			let output = harness
				.command(args)
				.env("CARGO_PROFILE_DEV_PANIC", "abort")
				.env("CARGO_UNSTABLE_PANIC_ABORT_TESTS", "true")
				.env("RUSTC_BOOTSTRAP", bootstrap)
				.output()
				.unwrap();
			assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
			output
		};
		vango(&["build", "-p", "app"]);
		let test = vango(&["test", "-p", "app"]);
		let macros = vango(&["test", "-p", "macros"]);
		assert!(String::from_utf8_lossy(&macros.stdout).contains("test expands ... ok"));
		let mut cargo = fixture::cargo();
		cargo
			.args(["test", "--locked", "-p", "app"])
			.env("CARGO_PROFILE_DEV_PANIC", "abort")
			.env("RUSTC_BOOTSTRAP", "1")
			.current_dir(&harness.root);
		if bootstrap == "1" {
			cargo.args(["-Z", "panic-abort-tests"]);
		}
		let cargo = cargo.output().unwrap();
		assert!(cargo.status.success(), "{}", String::from_utf8_lossy(&cargo.stderr));
		assert_eq!(
			results(&test.stdout),
			results(&cargo.stdout),
			"RUSTC_BOOTSTRAP={bootstrap}"
		);
		Harness::counts(&test).0
	};
	assert!(reused("1") > reused("-1"));
}

#[test]
fn worktrees_share_only_relocatable_actions() {
	let mut harness = Harness::new();
	let first = harness.root.clone();
	let second = fixture::write(&first.with_file_name("second"));
	for root in [&first, &second] {
		fs::create_dir(root.join(".cargo")).unwrap();
		fs::write(root.join(".cargo/config.toml"), "[profile.dev]\ndebug=2\n").unwrap();
		// Proc macros can read the path without going through rustc's env! tracking.
		let macros = root.join("macros/src/lib.rs");
		let source = fs::read_to_string(&macros).unwrap();
		fs::write(
			macros,
			source
				+ r#"
#[proc_macro]
pub fn manifest(_: TokenStream) -> TokenStream {
	format!("{:?}",std::env::var("CARGO_MANIFEST_DIR").unwrap()).parse().unwrap()
}
"#,
		)
		.unwrap();
		fs::write(
			root.join("macros/src/main.rs"),
			r#"fn main() { println!("{}", macros::manifest!()); }"#,
		)
		.unwrap();
		fs::write(
			root.join("app/build.rs"),
			r#"
fn main() {
	let out = std::env::var("OUT_DIR").unwrap();
	std::fs::write(format!("{out}/dir"), std::env::var("CARGO_MANIFEST_DIR").unwrap()).unwrap();
}
"#,
		)
		.unwrap();
		fs::write(
			root.join("app/src/lib.rs"),
			r#"pub const DIR: &str = include_str!(concat!(env!("OUT_DIR"), "/dir"));"#,
		)
		.unwrap();
		fs::write(
			root.join("app/src/main.rs"),
			r#"fn main() { assert_eq!(app::DIR, env!("CARGO_MANIFEST_DIR")); println!("{}",app::DIR); }"#,
		)
		.unwrap();
	}
	let args = ["build", "--workspace", "-v"];
	harness.vango(&args);
	harness.root = second;
	let producing_root = first.canonicalize().unwrap();
	fs::remove_dir_all(first).unwrap();
	let output = harness.vango(&args);
	let stderr = String::from_utf8_lossy(&output.stderr);
	assert!(stderr.contains("Cached compiling lib `dep`"), "{stderr}");
	assert!(stderr.contains("Cached running the build script of sys"), "{stderr}");
	let dep = fs::read_dir(harness.root.join("target/vango/debug/deps"))
		.unwrap()
		.map(|entry| entry.unwrap().path())
		.find(|p| {
			p.file_name().unwrap().to_string_lossy().starts_with("libdep-")
				&& p.extension().is_some_and(|e| e == "rlib")
		})
		.unwrap();
	assert!(
		memchr::memmem::find(&fs::read(dep).unwrap(), producing_root.as_os_str().as_encoded_bytes()).is_none(),
		"restored debug info references the deleted worktree"
	);
	assert_eq!(
		Path::new(harness.app().trim()).canonicalize().unwrap(),
		harness.root.join("app").canonicalize().unwrap()
	);

	let expanded = run(&harness.root.join("target/vango/debug/macros"));
	assert_eq!(
		Path::new(expanded.trim()).canonicalize().unwrap(),
		harness.root.join("macros").canonicalize().unwrap()
	);
	// This checkout's own source must be read, including after the old checkout disappears.
	fs::write(harness.root.join("dep/src/lib.rs"), "pub fn speed() -> bool { false }").unwrap();
	let output = harness.vango(&args);
	assert!(String::from_utf8_lossy(&output.stderr).contains("Ran compiling lib `dep`"));
}

#[test]
fn lto_with_proc_macro_and_mixed_outputs() {
	let harness = Harness::new();
	let manifest = harness.root.join("dep/Cargo.toml");
	let mut toml = fs::read_to_string(&manifest).unwrap();
	toml.push_str("\n[lib]\ncrate-type=['rlib','cdylib']\n");
	fs::write(manifest, toml).unwrap();
	harness.vango(&["build", "--release", "-p", "app"]);
	assert_eq!(
		run(&harness.root.join("target/vango/release/app")).trim(),
		"hello gen7 42 7 cfg=true speed=true"
	);
}

#[test]
fn a_watched_file_changed_during_a_script_is_never_stamped_or_published() {
	let harness = Harness::new();
	fs::write(harness.root.join("sys/watched"), "old").unwrap();
	fs::write(
		harness.root.join("sys/build.rs"),
		r#"
fn main() {
	println!("cargo::rerun-if-changed=watched");
	let text = std::fs::read_to_string("watched").unwrap();
	println!("cargo::rustc-env=VALUE={text}");
	if text == "old" {
		std::fs::write("watched","new").unwrap();
		// Use the process clock even on filesystems whose write timestamps round down.
		std::fs::File::options().write(true).open("watched").unwrap().set_modified(std::time::SystemTime::now()).unwrap();
	}
}
"#,
	)
	.unwrap();
	fs::write(
		harness.root.join("sys/src/lib.rs"),
		"pub const VALUE: &str = env!(\"VALUE\");",
	)
	.unwrap();
	let args = ["build", "-p", "sys", "-v"];
	harness.vango(&args);
	let second = harness.vango(&args);
	let stderr = String::from_utf8_lossy(&second.stderr);
	assert!(stderr.contains("Ran running the build script of sys"), "{stderr}");
}

#[test]
fn script_errors_are_not_replayed() {
	let harness = Harness::new();
	fs::write(
		harness.root.join("sys/build.rs"),
		r#"
fn main() {
	println!("cargo::rerun-if-changed=build.rs");
	if !std::path::Path::new("ready").exists() {
		println!("cargo::error=not ready");
		std::fs::write("ready","").unwrap();
	}
}
"#,
	)
	.unwrap();
	fs::write(harness.root.join("sys/src/lib.rs"), "").unwrap();
	let args = ["build", "-p", "sys"];
	let first = harness.command(&args).output().unwrap();
	assert!(!first.status.success());
	assert!(String::from_utf8_lossy(&first.stderr).contains("not ready"));
	harness.vango(&args);
}

#[cfg(unix)]
#[test]
fn script_symlinks_survive_a_rebuild() {
	let harness = Harness::new();
	fs::write(
		harness.root.join("sys/build.rs"),
		r#"
fn main() {
	let out = std::path::PathBuf::from(std::env::var_os("OUT_DIR").unwrap());
	std::fs::write(out.join("value"), "7").unwrap();
	std::os::unix::fs::symlink("value", out.join("link")).unwrap();
}
"#,
	)
	.unwrap();
	fs::write(
		harness.root.join("sys/src/lib.rs"),
		r#"pub const V:&str=include_str!(concat!(env!("OUT_DIR"),"/link"));"#,
	)
	.unwrap();
	harness.vango(&["build", "-p", "sys"]);
	fs::remove_dir_all(harness.root.join("target/vango")).unwrap();
	harness.vango(&["build", "-p", "sys"]);
}

#[test]
fn refused_commit_keeps_the_local_result() {
	let harness = Harness::with_budget(256 * 1024);
	fs::write(
		harness.root.join("helper/src/lib.rs"),
		"pub static DATA: [u8; 524288] = [1; 524288];",
	)
	.unwrap();
	let output = harness.vango(&["build", "-p", "helper"]);
	assert!(String::from_utf8_lossy(&output.stderr).contains("warning:"));
	assert_eq!(Harness::counts(&harness.vango(&["build", "-p", "helper"])), (1, 0, 0));
}

/// A `vango-driver` stand-in: it logs each mode it runs in and compiles as stock rustc would,
/// a `test` without the library, and refuses every overlay under `STUB_REFUSE`. Under
/// `STUB_OLD` it names another compiler.
const STUB: &str = r#"
use std::io::Write;
use std::process::{Command, exit};

fn main() {
	let mut args: Vec<String> = std::env::args().skip(1).collect();
	if args == ["-vV"] && std::env::var_os("STUB_OLD").is_some() {
		println!("rustc 0.0.0");
		return;
	}
	let log = |mode: &str| {
		let dir = std::env::current_exe().unwrap().parent().unwrap().to_owned();
		let mut file = std::fs::OpenOptions::new().create(true).append(true).open(dir.join("modes")).unwrap();
		writeln!(file, "{mode}").unwrap();
	};
	match args.first().map(String::as_str) {
		Some("lib") => {
			args.remove(0);
			log("lib");
		}
		Some("test") => {
			args.remove(0);
			if std::env::var_os("STUB_REFUSE").is_some() {
				eprintln!("vango-driver: refused: the stub refuses");
				exit(3);
			}
			log("test");
			let lib = args.iter().position(|arg| arg.starts_with("__vango_lib=")).unwrap();
			args.drain(lib - 1..=lib);
		}
		_ => {}
	}
	exit(Command::new("rustc").args(&args).status().unwrap().code().unwrap_or(1));
}
"#;

/// `vango test -p app` with the stub on `PATH` and `vars` set, on a fresh daemon: the modes the
/// stub ran in, and vango's stderr.
fn with_stub(vars: &[&str]) -> (String, String) {
	let harness = Harness::new();
	let bin = harness._dir.path().join("driver");
	fs::create_dir_all(&bin).unwrap();
	fs::write(bin.join("stub.rs"), STUB).unwrap();
	let exe = bin.join(format!("vango-driver{}", std::env::consts::EXE_SUFFIX));
	let status = Command::new("rustc")
		.arg("--edition=2024")
		.arg(bin.join("stub.rs"))
		.arg("-o")
		.arg(&exe)
		.status()
		.unwrap();
	assert!(status.success());
	let path = std::env::join_paths(
		std::iter::once(bin.clone()).chain(std::env::split_paths(&std::env::var_os("PATH").unwrap())),
	)
	.unwrap();
	let mut command = harness.command(&["test", "-p", "app", "-v"]);
	command.env("PATH", &path);
	for var in vars {
		command.env(var, "1");
	}
	let output = command.output().unwrap();
	let stderr = String::from_utf8_lossy(&output.stderr).into_owned();
	assert!(output.status.success(), "{stderr}");
	assert!(String::from_utf8_lossy(&output.stdout).contains("test test::doubles ... ok"));
	(fs::read_to_string(bin.join("modes")).unwrap_or_default(), stderr)
}

#[test]
fn a_matching_driver_compiles_unit_tests_over_the_lib() {
	let count = |modes: &str, mode: &str| modes.lines().filter(|line| *line == mode).count();

	// Every member lib compiles through the driver, and app's unit tests, whose lib its
	// integration test links anyway, over it.
	let (modes, _) = with_stub(&[]);
	assert!(count(&modes, "lib") > 1, "{modes}");
	assert_eq!(count(&modes, "test"), 1, "{modes}");

	// A driver of another compiler never runs.
	assert_eq!(with_stub(&["STUB_OLD"]).0, "");

	// A refused overlay compiles with stock `--test` in the same action.
	let (modes, stderr) = with_stub(&["STUB_REFUSE"]);
	assert_eq!(count(&modes, "test"), 0, "{modes}");
	assert!(
		stderr.contains("fell back to `--test`: vango-driver: refused: the stub refuses"),
		"{stderr}"
	);
}

/// The `clippy-driver` beside the toolchain running the tests.
fn clippy_driver() -> std::ffi::OsString {
	std::env::var_os("RUSTC_WORKSPACE_WRAPPER").unwrap_or_else(|| "clippy-driver".into())
}

#[test]
fn clippy_warnings_replay_from_the_cache_under_deny() {
	let harness = Harness::new();
	// `needless_return` is a clippy lint rustc never reports.
	fs::write(
		harness.root.join("helper/src/lib.rs"),
		"//! Lints only clippy reports.\n\n/// One.\npub fn one() -> u32 {\n\treturn 1;\n}\n",
	)
	.unwrap();
	let build = |deny: bool| {
		let mut command = harness.command(&["build", "-p", "helper"]);
		command.env("RUSTC_WORKSPACE_WRAPPER", clippy_driver());
		if deny {
			command.env("CARGO_BUILD_WARNINGS", "deny");
		}
		command.output().unwrap()
	};
	let warned = |output: &Output| String::from_utf8_lossy(&output.stderr).contains("clippy::needless_return");

	// An agent's warn run compiles once and reports the lint.
	let warn = build(false);
	assert!(warn.status.success(), "{}", String::from_utf8_lossy(&warn.stderr));
	assert!(warned(&warn));
	assert_eq!(Harness::counts(&warn), (0, 0, 1));

	// CI's deny run shares its key: the replayed lint fails it with nothing rebuilt.
	let deny = build(true);
	assert!(!deny.status.success());
	assert!(warned(&deny));
	assert_eq!(Harness::counts(&deny), (1, 0, 0));
	fs::remove_dir_all(harness.root.join("target/vango")).unwrap();
	let deny = build(true);
	assert!(!deny.status.success());
	assert!(warned(&deny));
	assert_eq!(Harness::counts(&deny), (0, 1, 0));

	// Plain rustc keys apart from clippy and reports nothing.
	let plain = harness.vango(&["build", "-p", "helper"]);
	assert!(!warned(&plain));
	assert_eq!(Harness::counts(&plain), (0, 0, 1));
}

/// `clippy_driver()` as an absolute path, found on `PATH` if bare.
fn clippy_driver_path() -> PathBuf {
	let driver = PathBuf::from(clippy_driver());
	if driver.is_absolute() {
		return driver;
	}
	std::env::split_paths(&std::env::var_os("PATH").unwrap())
		.map(|dir| dir.join(&driver))
		.find(|path| path.is_file())
		.expect("clippy-driver on PATH")
}

#[test]
fn clippy_results_key_on_the_config_clippy_selects() {
	let harness = Harness::new();
	let build = || {
		let output = harness
			.command(&["build", "-p", "helper"])
			.env("RUSTC_WORKSPACE_WRAPPER", clippy_driver())
			.output()
			.unwrap();
		assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
		Harness::counts(&output)
	};
	assert_eq!(build(), (0, 0, 1));
	assert_eq!(build(), (1, 0, 0));
	// A first config, then a nearer one that shadows it, each change what clippy reads, though its
	// dep-info never named the files it found absent.
	fs::write(harness.root.join("clippy.toml"), "too-many-arguments-threshold = 3\n").unwrap();
	assert_eq!(build(), (0, 0, 1));
	fs::write(
		harness.root.join("helper/.clippy.toml"),
		"too-many-arguments-threshold = 4\n",
	)
	.unwrap();
	assert_eq!(build(), (0, 0, 1));
	// Removing the nearer one selects the root config again, whose result the cache still holds.
	fs::remove_file(harness.root.join("helper/.clippy.toml")).unwrap();
	assert_eq!(build(), (0, 1, 0));

	// `[env]` points clippy elsewhere, where a shadowing config appears later.
	fs::create_dir_all(harness.root.join(".cargo")).unwrap();
	fs::write(
		harness.root.join(".cargo/config.toml"),
		"[env]\nCLIPPY_CONF_DIR = \"lint\"\n",
	)
	.unwrap();
	fs::create_dir_all(harness.root.join("lint")).unwrap();
	fs::write(
		harness.root.join("lint/clippy.toml"),
		"too-many-arguments-threshold = 5\n",
	)
	.unwrap();
	assert_eq!(build(), (0, 0, 1));
	fs::write(
		harness.root.join("lint/.clippy.toml"),
		"too-many-arguments-threshold = 6\n",
	)
	.unwrap();
	assert_eq!(build(), (0, 0, 1));
}

#[cfg(unix)]
#[test]
fn clippy_results_key_on_its_release_not_its_path() {
	let harness = Harness::new();
	let build = |driver: &Path| {
		let output = harness
			.command(&["build", "-p", "helper"])
			.env("RUSTC_WORKSPACE_WRAPPER", driver)
			.output()
			.unwrap();
		assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
		Harness::counts(&output)
	};
	let driver = clippy_driver_path();
	assert_eq!(build(&driver), (0, 0, 1));
	// The same release at another path, as another host installs it, restores the result.
	let elsewhere = harness.root.parent().unwrap().join("bin/clippy-driver");
	fs::create_dir_all(elsewhere.parent().unwrap()).unwrap();
	std::os::unix::fs::symlink(&driver, &elsewhere).unwrap();
	fs::remove_dir_all(harness.root.join("target/vango")).unwrap();
	assert_eq!(build(&elsewhere), (0, 1, 0));
}

#[cfg(unix)]
#[test]
fn links_key_the_linker_by_content_not_path() {
	let harness = Harness::new();
	let inherited = std::env::var_os("PATH").unwrap();
	let build_in = |cwd: &Path, dirs: &[&Path], rustflags: &str| {
		let path = std::env::join_paths(
			dirs.iter()
				.map(|d| d.to_path_buf())
				.chain(std::env::split_paths(&inherited)),
		);
		let output = harness
			.command(&["build", "-p", "macros"])
			.current_dir(cwd)
			.env("PATH", path.unwrap())
			.env("RUSTFLAGS", rustflags)
			.output()
			.unwrap();
		assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
		fs::remove_dir_all(harness.root.join("target/vango")).unwrap();
		Harness::counts(&output)
	};
	let build_with = |dirs: &[&Path], rustflags: &str| build_in(&harness.root, dirs, rustflags);
	let build = |dirs: &[&Path]| build_with(dirs, "");
	assert_eq!(build(&[]), (0, 0, 1));
	// Another checkout's dev shell puts its own directory first: the proc macro restores.
	let empty = harness.root.parent().unwrap().join("worktree-bin");
	fs::create_dir(&empty).unwrap();
	assert_eq!(build(&[&empty]), (0, 1, 0));
	// A `PATH` that selects a different `cc` links anew.
	let real = std::env::split_paths(&inherited)
		.map(|dir| dir.join("cc"))
		.find(|cc| cc.is_file())
		.unwrap();
	let wrapper = |dir: &str, name: &str, comment: &str| {
		let dir = harness.root.parent().unwrap().join(dir);
		fs::create_dir_all(&dir).unwrap();
		let path = dir.join(name);
		fs::write(
			&path,
			format!("#!/bin/sh\n# {comment}\nexec '{}' \"$@\"\n", real.display()),
		)
		.unwrap();
		let mut permissions = fs::metadata(&path).unwrap().permissions();
		std::os::unix::fs::PermissionsExt::set_mode(&mut permissions, 0o755);
		fs::set_permissions(&path, permissions).unwrap();
		dir
	};
	assert_eq!(build(&[&wrapper("other-bin", "cc", "other")]), (0, 0, 1));
	// A linker rustflags name is the one keyed, not the default `cc`.
	let flags = "-C linker=vango-test-cc";
	assert_eq!(build_with(&[&wrapper("one", "vango-test-cc", "one")], flags), (0, 0, 1));
	assert_eq!(build_with(&[&wrapper("two", "vango-test-cc", "two")], flags), (0, 0, 1));
	// A relative linker names a file from the workspace root, where rustc runs, whichever directory vango
	// runs from: from a member it links and keys that file, which a run from the root then restores.
	let flags = "-C linker=../relative/vango-test-cc";
	wrapper("relative", "vango-test-cc", "three");
	assert_eq!(build_in(&harness.root.join("macros"), &[], flags), (0, 0, 1));
	assert_eq!(build_with(&[], flags), (0, 1, 0));
	wrapper("relative", "vango-test-cc", "four");
	assert_eq!(build_in(&harness.root.join("macros"), &[], flags), (0, 0, 1));
}

#[test]
fn clippy_wraps_only_workspace_members() {
	let harness = Harness::new();
	// A path dependency outside the workspace directory is no member, so clippy never wraps it.
	let outside = harness.root.parent().unwrap().join("outside");
	fs::create_dir_all(outside.join("src")).unwrap();
	fs::write(
		outside.join("Cargo.toml"),
		"[package]\nname = \"outside\"\nversion = \"0.1.0\"\nedition = \"2024\"\n",
	)
	.unwrap();
	fs::write(outside.join("src/lib.rs"), "pub fn two() -> u32 {\n\treturn 2;\n}\n").unwrap();
	// Cargo hands the workspace wrapper to no non-member's build script.
	fs::write(
		outside.join("build.rs"),
		r#"fn main() {
	println!("cargo::rerun-if-env-changed=RUSTC_WORKSPACE_WRAPPER");
	assert!(std::env::var_os("RUSTC_WORKSPACE_WRAPPER").is_none());
}"#,
	)
	.unwrap();
	let manifest = harness.root.join("helper/Cargo.toml");
	let text = fs::read_to_string(&manifest).unwrap();
	fs::write(
		&manifest,
		format!("{text}\n[dependencies]\noutside = {{ path = \"../../outside\" }}\n"),
	)
	.unwrap();
	let status = fixture::cargo()
		.args(["generate-lockfile", "--offline"])
		.current_dir(&harness.root)
		.status()
		.unwrap();
	assert!(status.success());

	assert_eq!(Harness::counts(&harness.vango(&["build", "-p", "helper"])), (0, 0, 4));
	fs::remove_dir_all(harness.root.join("target/vango")).unwrap();
	let output = harness
		.command(&["build", "-p", "helper"])
		.env("RUSTC_WORKSPACE_WRAPPER", clippy_driver())
		.output()
		.unwrap();
	assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
	// The dependency and its build script restore from the plain build, and its `needless_return` is
	// never linted.
	assert_eq!(Harness::counts(&output), (0, 3, 1));
	assert!(!String::from_utf8_lossy(&output.stderr).contains("needless_return"));
}

/// A custom profile builds into its own directory, apart from `debug` and `release`, and the flag
/// refuses what Cargo refuses.
#[test]
fn custom_profile_builds_in_its_own_directory() {
	let harness = Harness::new();
	harness.vango(&["build", "-p", "helper", "--profile", "fast"]);
	let vango = harness.root.join("target/vango");
	assert!(vango.join("fast/deps").is_dir());
	assert!(!vango.join("debug").exists() && !vango.join("release").exists());
	harness.vango(&["build", "-p", "helper", "--profile", "shipped"]);
	assert!(vango.join("shipped/deps").is_dir());
	harness.vango(&["build", "-p", "helper", "--profile", "dev"]);
	assert!(vango.join("debug/deps").is_dir());
	for (args, message) in [
		(&["--profile", "fast", "--release"][..], "cannot be used with"),
		(&["--profile", "tmp"], "is reserved"),
		(&["--profile", "cargo-fast"], "is reserved"),
		(&["--profile", "a/b"], "invalid character"),
		(&["--profile", "missing"], "profile `missing` is not defined"),
	] {
		let output = harness
			.command(&[&["build", "-p", "helper"], args].concat())
			.output()
			.unwrap();
		assert!(!output.status.success(), "{args:?}");
		let stderr = String::from_utf8_lossy(&output.stderr);
		assert!(stderr.contains(message), "{args:?}: {stderr}");
	}
}

#[test]
fn only_clippy_wraps_and_never_in_release() {
	let harness = Harness::new();
	let release = harness
		.command(&["build", "-p", "helper", "--release"])
		.env("RUSTC_WORKSPACE_WRAPPER", clippy_driver())
		.output()
		.unwrap();
	assert!(!release.status.success());
	assert!(String::from_utf8_lossy(&release.stderr).contains("profile `release`"));
	// A custom profile that inherits `release` is refused the same way, and one that inherits `dev` is not.
	let shipped = harness
		.command(&["build", "-p", "helper", "--profile", "shipped"])
		.env("RUSTC_WORKSPACE_WRAPPER", clippy_driver())
		.output()
		.unwrap();
	assert!(!shipped.status.success());
	assert!(String::from_utf8_lossy(&shipped.stderr).contains("profile `shipped`"));
	let other = harness
		.command(&["build", "-p", "helper"])
		.env("RUSTC_WORKSPACE_WRAPPER", "/bin/true")
		.output()
		.unwrap();
	assert!(!other.status.success());
	assert!(String::from_utf8_lossy(&other.stderr).contains("only `clippy-driver`"));
}

#[test]
fn builds_sharing_a_cold_daemon_restore_the_whole_graph_from_its_remote() {
	// Packages whose actions all relocate, since some of `sys` and `app`'s are keyed by their checkout's
	// path.
	let args = ["test", "--no-run", "-v", "-p", "dep", "-p", "macros", "-p", "tools-gen"];
	let (hub, url) = Harness::hub("secret");
	let cold = hub.vango(&args);
	let (_, _, ran) = Harness::counts(&cold);
	assert!(ran > 0);

	// Another host's daemon, empty, with the hub as its remote, serves two worktrees' builds at once. Their
	// restores queue for the daemon's remote restore slots, and none compiles.
	let token = hub.root.parent().unwrap().join("token");
	fs::write(&token, "secret").unwrap();
	let remote = vango_cache::Remote::hub(&url, token).unwrap();
	let peer = Harness::with_config(|config| config.remote = Some(remote));
	fs::remove_dir_all(hub.root.join("target/vango")).unwrap();
	let worktree = fixture::write(&hub.root.with_file_name("worktree"));
	let builds: Vec<_> = [&hub.root, &worktree]
		.into_iter()
		.map(|root| {
			let mut command = peer.command(&args);
			command.current_dir(root);
			std::thread::spawn(move || command.output().unwrap())
		})
		.collect();
	for build in builds {
		let warm = build.join().unwrap();
		assert!(warm.status.success(), "{}", String::from_utf8_lossy(&warm.stderr));
		assert_eq!(
			Harness::counts(&warm),
			(0, ran, 0),
			"{}",
			String::from_utf8_lossy(&warm.stderr)
		);
	}
}

/// A workspace of two binaries over registry crates unpacked into a fresh `CARGO_HOME`: `app` links
/// `far`, whose unused function calls a native symbol nothing defines, and `near`, and `other` links only
/// `near`. Returns the workspace and `CARGO_HOME`.
fn third_party(dir: &Path) -> (PathBuf, PathBuf) {
	let home = dir.join("home");
	let registry = home.join("registry/src/index.crates.io-1949cf8c6b5b557f");
	let crates = [
		(
			"far",
			"pub fn value() -> u32 {\n\t42\n}\n\nunsafe extern \"C\" {\n\tfn optional_native();\n}\n\n/// A static link drops this, and with it the reference.\npub unsafe fn unused() {\n\tunsafe { optional_native() }\n}\n",
		),
		(
			"near",
			"pub fn greet() -> String {\n\tformat!(\"near {}\", std::env::args().count())\n}\n\npub fn unused() -> std::collections::BTreeMap<u8, u8> {\n\t[(1, 2)].into()\n}\n",
		),
	];
	for (name, source) in crates {
		let unpacked = registry.join(format!("{name}-1.0.0"));
		fs::create_dir_all(unpacked.join("src")).unwrap();
		fs::write(
			unpacked.join("Cargo.toml"),
			format!("[package]\nname = \"{name}\"\nversion = \"1.0.0\"\nedition = \"2024\"\n"),
		)
		.unwrap();
		fs::write(unpacked.join("src/lib.rs"), source).unwrap();
		fs::write(unpacked.join(".cargo-ok"), "{\"v\":1}").unwrap();
	}
	let root = dir.join("third-party");
	let files = [
		("Cargo.toml", "[workspace]\nmembers = [\"app\", \"other\"]\nresolver = \"3\"\n"),
		(
			"app/Cargo.toml",
			"[package]\nname = \"app\"\nversion = \"0.1.0\"\nedition = \"2024\"\n\n[dependencies]\nfar = \"1\"\nnear = \"1\"\n",
		),
		(
			"app/src/main.rs",
			"fn main() {\n\tprintln!(\"{} {}\", far::value(), near::greet());\n}\n",
		),
		(
			"other/Cargo.toml",
			"[package]\nname = \"other\"\nversion = \"0.1.0\"\nedition = \"2024\"\n\n[dependencies]\nnear = \"1\"\n",
		),
		(
			"other/src/main.rs",
			"fn main() {\n\tprintln!(\"{}\", near::greet());\n}\n\n#[test]\nfn greets() {\n\tassert!(near::greet().starts_with(\"near \"));\n}\n",
		),
	];
	for (path, contents) in files {
		let path = root.join(path);
		fs::create_dir_all(path.parent().unwrap()).unwrap();
		fs::write(path, contents).unwrap();
	}
	let registry = "registry+https://github.com/rust-lang/crates.io-index";
	let lock = format!(
		"version = 4\n\n[[package]]\nname = \"app\"\nversion = \"0.1.0\"\ndependencies = [\"far\", \"near\"]\n\n[[package]]\nname = \"far\"\nversion = \"1.0.0\"\nsource = \"{registry}\"\n\n[[package]]\nname = \"near\"\nversion = \"1.0.0\"\nsource = \"{registry}\"\n\n[[package]]\nname = \"other\"\nversion = \"0.1.0\"\ndependencies = [\"near\"]\n"
	);
	fs::write(root.join("Cargo.lock"), lock).unwrap();
	(root, home)
}

/// Whether an executable loads a prelinked shared library.
fn prelinked(exe: &Path) -> bool {
	let data = fs::read(exe).unwrap();
	data.windows(b"libvango-3p-".len()).any(|w| w == b"libvango-3p-")
}

#[cfg(target_os = "linux")]
#[test]
fn only_proven_safe_third_party_crates_prelink() {
	let harness = Harness::new();
	let (root, home) = third_party(harness.root.parent().unwrap());
	let vango = |args: &[&str]| {
		let output = harness
			.command(args)
			.current_dir(&root)
			.env("CARGO_HOME", &home)
			.output()
			.unwrap();
		assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
		output
	};
	let profile = root.join("target/vango/debug");
	// rustc links through lld only on x86-64 Linux by default, and only lld links prelink.
	let lld = fixture::host() == "x86_64-unknown-linux-gnu";
	let check = || {
		// `far`'s unused function leaves `app` static, as a static link of it succeeds.
		assert_eq!(run(&profile.join("app")), "42 near 1\n");
		assert!(!prelinked(&profile.join("app")));
		assert_eq!(run(&profile.join("other")), "near 1\n");
		assert_eq!(prelinked(&profile.join("other")), lld);
	};
	vango(&["build", "--workspace"]);
	check();
	if lld {
		let decisions: Vec<String> = fs::read_dir(profile.join("deps"))
			.unwrap()
			.filter_map(|e| {
				let name = e.unwrap().file_name().into_string().unwrap();
				(name.starts_with("libvango-3p-") && name.ends_with(".json"))
					.then(|| fs::read_to_string(profile.join("deps").join(name)).unwrap())
			})
			.collect();
		assert_eq!(decisions.len(), 2, "{decisions:?}");
		assert!(decisions.iter().any(|d| d.contains("\"crates\":[]")), "{decisions:?}");
		assert!(decisions.iter().any(|d| d.contains("libnear-")), "{decisions:?}");
	}
	// Restored from the daemon, each executable brings the shared library it loads.
	fs::remove_dir_all(root.join("target/vango")).unwrap();
	let output = vango(&["build", "--workspace"]);
	assert_eq!(Harness::counts(&output).2, 0);
	check();
	// A test target linked alone prelinks too.
	let output = vango(&["test", "-p", "other"]);
	let stdout = String::from_utf8_lossy(&output.stdout);
	assert!(stdout.contains("test greets ... ok"), "{stdout}");
	let tests: serde_json::Value = serde_json::from_slice(&fs::read(profile.join("vango-tests.json")).unwrap()).unwrap();
	let exe = tests[0]["executable"].as_str().unwrap();
	assert_eq!(prelinked(Path::new(exe)), lld);
}
