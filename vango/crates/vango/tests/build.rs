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
		let mut builder = tempfile::Builder::new();
		#[cfg(unix)]
		{
			use std::os::unix::fs::PermissionsExt;
			builder.permissions(fs::Permissions::from_mode(0o700));
		}
		let dir = builder.prefix("vango").tempdir().unwrap();
		let root = fixture::write(&dir.path().join("ws"));
		let socket = dir.path().join("vango.sock");
		let config = Config::local(dir.path().join("cache"), budget, Endpoint::at(&socket).unwrap());
		let (ready, bound) = std::sync::mpsc::channel();
		std::thread::spawn(move || {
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

	harness.vango(&["build", "--workspace", "--target", &host]);
	let line = run(&harness.root.join(format!("target/vango/{host}/debug/app")));
	assert!(line.contains(&format!("target={host} host={host} arch=")), "{line}");
	let output = harness.vango(&["test", "--workspace", "--target", &host]);
	assert_eq!(
		results(&output.stdout),
		cargo_results(&harness.root, &["--workspace", "--target", &host])
	);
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
