//! End to end: vango builds and tests the fixture like Cargo, and serves repeat work from its stamps and
//! the daemon's cache.

mod fixture;

use std::{
	fs,
	path::{Path, PathBuf},
	process::{Command, Output},
};

use vango_cache::{Config, Daemon, Endpoint};

// The cache needs a discoverable MSVC toolchain and complete link reports.
// Rust's LLD avoids link.exe's path-bearing .exp files. Suppress the PDB too,
// keeping debuginfo in the rlibs the relocation test inspects.
fn configure(command: &mut Command) {
	command.env_remove("APP_GREETING");
	#[cfg(all(target_env = "msvc", target_arch = "x86_64"))]
	{
		rust2_step::msvc().unwrap().configure(command);
		command
			.env("VSCMD_ARG_TGT_ARCH", "x64")
			.env("CARGO_TARGET_X86_64_PC_WINDOWS_MSVC_LINKER", "rust-lld.exe")
			.env(
				"CARGO_TARGET_X86_64_PC_WINDOWS_MSVC_RUSTFLAGS",
				"-Clink-arg=/DEBUG:NONE",
			);
	}
}

fn cargo() -> Command {
	let mut command = fixture::cargo();
	configure(&mut command);
	command
}

struct Harness {
	_dir: tempfile::TempDir,
	root: PathBuf,
	socket: PathBuf,
}

impl Harness {
	fn new() -> Self {
		Self::with_budget(1 << 30)
	}

	/// These tests rebuild the same targets under several compiler modes. Keep the app,
	/// proc macro and helper tests, without building unrelated tools or debug artifacts.
	fn test_workspace(prepare: impl FnOnce(&Path)) -> Self {
		Self::with_daemon(
			|root| {
				let path = root.join("Cargo.toml");
				let mut manifest = fs::read_to_string(&path).unwrap().parse::<toml::Table>().unwrap();
				let workspace = manifest["workspace"].as_table_mut().unwrap();
				workspace.remove("default-members");
				workspace["members"]
					.as_array_mut()
					.unwrap()
					.retain(|member| member.as_str() != Some("tools/*"));
				// Skip the fixture's opt-level overrides too. The abort test still sets panic via the environment.
				manifest["profile"] = toml::Value::Table(toml::toml! {
					[dev]
					debug = false
					incremental = false
				});
				fs::write(path, toml::to_string(&manifest).unwrap()).unwrap();
				prepare(root);
			},
			|_| {},
			|_| {},
		)
	}

	/// Keep driver and Cargo-equivalence tests focused on the packages they launch.
	fn minimal_workspace(prepare: impl FnOnce(&Path)) -> Self {
		Self::test_workspace(|root| {
			let path = root.join("Cargo.toml");
			let mut manifest = fs::read_to_string(&path).unwrap().parse::<toml::Table>().unwrap();
			manifest["workspace"].as_table_mut().unwrap().insert(
				"members".into(),
				toml::Value::Array(vec!["app".into(), "macros".into(), "helper".into()]),
			);
			fs::write(path, toml::to_string(&manifest).unwrap()).unwrap();

			fs::write(
				root.join("app/Cargo.toml"),
				r#"[package]
name = "app"
version = "0.1.0"
edition = "2024"

[dependencies]
macros = { path = "../macros" }

[dev-dependencies]
helper = { path = "../helper", features = ["testing"] }

[[test]]
name = "custom"
harness = false
"#,
			)
			.unwrap();
			fs::remove_file(root.join("app/build.rs")).unwrap();
			fs::write(
				root.join("app/src/lib.rs"),
				r#"pub fn line() -> String {
	format!("{}", macros::answer!())
}

pub fn double(value: u32) -> u32 {
	value * 2
}

#[cfg(test)]
mod test {
	#[test]
	fn doubles() {
		assert_eq!(super::double(3), 6);
		assert!(helper::testing());
	}
}
"#,
			)
			.unwrap();
			prepare(root);
		})
	}

	/// Replace the app before locking so repeated builds only compile the graph under test.
	fn small_app(manifest: &str, lib: &str, prepare: impl FnOnce(&Path)) -> Self {
		Self::test_workspace(|root| {
			let package = r#"[package]
name = "app"
version = "0.1.0"
edition = "2024"
"#;
			fs::write(root.join("app/Cargo.toml"), format!("{package}{manifest}")).unwrap();
			fs::write(root.join("app/src/lib.rs"), lib).unwrap();
			fs::remove_file(root.join("app/tests/custom.rs")).unwrap();
			prepare(root);
		})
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
			|_| {},
			|config| {
				config.hub = Some(vango_cache::Hub {
					listen: "127.0.0.1:0".parse().unwrap(),
					tls: None,
					tokens: Some(tokio::sync::watch::channel(vango_cache::Hub::tokens(&grants).unwrap()).1),
					oidc: None,
				});
			},
			move |daemon| sender.send(daemon.hub_addr().unwrap()).unwrap(),
		);
		let address = address.recv().unwrap();
		(harness, format!("http://{address}"))
	}

	fn with_config(configure: impl FnOnce(&mut Config)) -> Self {
		Self::with_daemon(|_| {}, configure, |_| {})
	}

	fn with_daemon(
		prepare: impl FnOnce(&Path),
		configure: impl FnOnce(&mut Config),
		bound: impl FnOnce(&Daemon) + Send + 'static,
	) -> Self {
		Self::serve(
			|root| {
				fixture::write_with(root, prepare);
			},
			configure,
			bound,
		)
	}

	fn serve(
		setup: impl FnOnce(&Path),
		configure: impl FnOnce(&mut Config),
		bound: impl FnOnce(&Daemon) + Send + 'static,
	) -> Self {
		let mut builder = tempfile::Builder::new();
		#[cfg(unix)]
		{
			use std::os::unix::fs::PermissionsExt;
			builder.permissions(fs::Permissions::from_mode(0o700));
		}
		let dir = builder.prefix("vango").tempdir().unwrap();
		let root = dir.path().join("ws");
		setup(&root);
		#[cfg(unix)]
		let socket = dir.path().join("vango.sock");
		#[cfg(windows)]
		let socket = PathBuf::from(format!(r"\\.\pipe\{}", dir.path().file_name().unwrap().display()));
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
		configure(&mut command);
		command
			.args(args)
			.arg("--socket")
			.arg(&self.socket)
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
			.find(|l| l.starts_with("vango: ") && l.contains(" actions, "))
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

/// Writes an executable script from a child process. Another test's thread may fork while this one holds
/// a file open for writing, and the child keeps that descriptor until it execs, so running the file
/// meanwhile fails with `ETXTBSY`; a descriptor opened in the child never reaches a fork of this process.
#[cfg(unix)]
fn script(path: &Path, text: &str) {
	fs::create_dir_all(path.parent().unwrap()).unwrap();
	let status = Command::new("sh")
		.args(["-c", "printf %s \"$1\" > \"$2\" && chmod 755 \"$2\"", "sh", text])
		.arg(path)
		.status()
		.unwrap();
	assert!(status.success());
}

fn measured(mut command: Command) -> (Output, serde_json::Value) {
	let attempt = tempfile::tempdir().unwrap();
	let output = command.env("VANGO_SUMMARY_DIR", attempt.path()).output().unwrap();
	let mut records = fs::read_dir(attempt.path()).unwrap();
	let file = records.next().unwrap().unwrap().path();
	assert!(records.next().is_none());
	let bytes = fs::read(file).unwrap();
	let summary = serde_json::from_slice(&bytes).unwrap();
	(output, summary)
}

fn run(program: &Path) -> String {
	let output = Command::new(program).output().unwrap();
	assert!(output.status.success());
	String::from_utf8(output.stdout).unwrap()
}

#[test]
fn builds_like_cargo_and_reuses_results() {
	let harness = Harness::new();
	let (cold, summary) = measured(harness.command(&["build", "--workspace"]));
	let (fresh, cached, ran) = Harness::counts(&cold);
	assert_eq!((fresh, cached), (0, 0));
	assert!(ran > 0);
	assert_eq!(
		summary,
		serde_json::json!({
		"compiled":ran,"misses":{"no_observation":ran},"local_hit":0,"remote_hit":0,"failed":0,"bypassed":0,"incomplete":false
		})
	);

	// The binary behaves exactly as Cargo's build of the same workspace.
	fixture::run(
		cargo()
			.args(["build", "--locked", "--workspace"])
			.current_dir(&harness.root),
	);
	let expected = run(&harness.root.join("target/debug/app"));
	assert_eq!(harness.app(), expected);
	assert_eq!(expected.trim(), "hello gen7 42 7 cfg=true speed=true");

	// Nothing changed: every action is fresh.
	let (fresh, summary) = measured(harness.command(&["build", "--workspace"]));
	assert_eq!(Harness::counts(&fresh), (ran, 0, 0));
	assert_eq!(summary["bypassed"], ran);
	assert_eq!(summary["incomplete"], false);

	// A wiped target restores every action from the daemon.
	fs::remove_dir_all(harness.root.join("target/vango")).unwrap();
	let (local, summary) = measured(harness.command(&["build", "--workspace"]));
	assert_eq!(Harness::counts(&local), (0, ran, 0));
	assert_eq!(summary["local_hit"], ran);
	assert_eq!(summary["remote_hit"], 0);
	assert_eq!(harness.app(), expected);

	// Editing the binary's source reruns only it.
	let main = harness.root.join("app/src/main.rs");
	fs::write(&main, "fn main() {\n\tprintln!(\"edited {}\", app::line());\n}\n").unwrap();
	let (edited, summary) = measured(harness.command(&["build", "--workspace"]));
	assert_eq!(Harness::counts(&edited), (ran - 1, 0, 1));
	assert_eq!(summary["misses"]["input_mismatch"], 1);
	assert_eq!(harness.app(), format!("edited {expected}"));
}

#[test]
fn job_count_does_not_invalidate_build_scripts() {
	let harness = Harness::new();
	fs::write(
		harness.root.join("sys/build.rs"),
		r#"fn main() {
	println!("cargo::rerun-if-changed=build.rs");
	println!("cargo::rerun-if-env-changed=APP_GREETING");
	let jobs = std::env::var("NUM_JOBS").unwrap();
	let greeting = std::env::var("APP_GREETING").unwrap();
	std::fs::write(std::path::Path::new(&std::env::var_os("OUT_DIR").unwrap()).join("observed"), format!("{greeting} {jobs}")).unwrap();
}"#,
	)
	.unwrap();
	fs::write(harness.root.join("sys/src/lib.rs"), "").unwrap();
	// The script owns only OUT_DIR. A side effect elsewhere would forbid replay.
	let target = harness.root.join("target");
	let build = |command: &mut Command, greeting: &str, expected: &str| {
		let output = command.env("APP_GREETING", greeting).output().unwrap();
		assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
		let dir = if command.get_program() == env!("CARGO_BIN_EXE_vango") {
			target.join("vango")
		} else {
			target.clone()
		};
		let observed = find_file(&dir.join("debug/build"), "observed").unwrap();
		assert_eq!(observed, expected, "{command:?}");
		output
	};
	let one = ["build", "-p", "sys", "-j1"];
	let two = ["build", "-p", "sys", "-j2"];
	let cargo = |args: &[&str]| {
		let mut command = cargo();
		command.current_dir(&harness.root).args(args);
		command
	};
	build(&mut cargo(&one), "hello", "hello 1");
	build(&mut cargo(&two), "hello", "hello 1");
	build(&mut cargo(&two), "hi", "hi 2");

	build(&mut harness.command(&one), "hello", "hello 1");
	let fresh = build(&mut harness.command(&two), "hello", "hello 1");
	assert_eq!(Harness::counts(&fresh), (3, 0, 0));
	build(&mut harness.command(&two), "hi", "hi 2");
}

fn find_file(root: &Path, name: &str) -> Option<String> {
	let mut dirs = vec![root.to_owned()];
	while let Some(dir) = dirs.pop() {
		for entry in fs::read_dir(dir).ok()? {
			let path = entry.ok()?.path();
			if path.is_dir() {
				dirs.push(path);
			} else if path.file_name().is_some_and(|file| file == name) {
				return fs::read_to_string(path).ok();
			}
		}
	}
	None
}

#[test]
fn test_build_reuses_script_outputs_across_job_counts() {
	let harness = Harness::new();
	// The test binary reads a file generated by the sys build script.
	let build = |jobs| Harness::counts(&harness.vango(&["test", "--no-run", "-p", "sys", jobs]));
	let (fresh, cached, ran) = build("-j1");
	assert_eq!((fresh, cached), (0, 0));
	assert!(ran > 0);
	assert_eq!(build("-j2"), (ran, 0, 0));

	fs::remove_dir_all(harness.root.join("target/vango")).unwrap();
	assert_eq!(build("-j3"), (0, ran, 0));
}

#[test]
fn build_script_inputs_key_the_cache() {
	let harness = Harness::new();
	let (_, _, ran) = Harness::counts(&harness.vango(&["build", "-p", "app"]));

	// `rerun-if-env-changed` makes the variable an input of the script's run.
	let output = harness
		.command(&["build", "-p", "app"])
		.env("APP_GREETING", "howdy")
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
	let cargo = cargo()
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
	let harness = if cfg!(windows) {
		Harness::minimal_workspace(|_| {})
	} else {
		Harness::new()
	};
	let output = harness.vango(&["test", "--no-sandbox", "--workspace"]);
	let stdout = String::from_utf8_lossy(&output.stdout);
	assert_eq!(results(&output.stdout), cargo_results(&harness.root, &["--workspace"]));
	assert!(stdout.contains("test test::doubles ... ok"));
	assert!(stdout.contains("custom harness ran"));
	assert!(stdout.contains("test expands ... ok"));
	assert!(stdout.contains("binary_prints_the_line ... ok"));
}

/// Cargo names its own executable in `CARGO`, so a nested build skips any wrapper on `PATH`.
#[test]
fn packages_see_the_toolchain_cargo() {
	let h = Harness::small_app(
		"[lib]\ndoctest=false\n",
		r#"#[test]
fn cargo() {
	let run = std::env::var("CARGO").unwrap();
	for cargo in [run.as_str(), env!("CARGO"), env!("SCRIPT_CARGO")] {
		let path = std::path::Path::new(cargo);
		assert!(path.is_absolute() && path.is_file(), "{cargo}");
	}
}"#,
		|root| {
			fs::write(
				root.join("app/build.rs"),
				r#"fn main() { println!("cargo::rustc-env=SCRIPT_CARGO={}", std::env::var("CARGO").unwrap()); }"#,
			)
			.unwrap();
		},
	);
	let args = ["test", "-p", "app", "--lib"];
	fixture::run(cargo().current_dir(&h.root).args(args));
	fixture::run(h.command(&args).env_remove("CARGO"));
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
	let harness = Harness::small_app(
		r#"build = false

[dependencies]
macros = { path = "../macros" }
sys = { path = "../sys" }
"#,
		r#"pub fn line() -> String {
	format!("{} {}", macros::answer!(), sys::VALUE)
}

#[test]
fn platform() {
	assert!(line().contains("target="));
}
"#,
		|root| {
			let path = root.join("Cargo.toml");
			let mut manifest = fs::read_to_string(&path).unwrap().parse::<toml::Table>().unwrap();
			manifest["workspace"].as_table_mut().unwrap().insert(
				"members".into(),
				toml::Value::Array(vec!["app".into(), "macros".into(), "sys".into()]),
			);
			fs::write(path, toml::to_string(&manifest).unwrap()).unwrap();
			fs::write(root.join("sys/build.rs"), PLATFORM_SCRIPT).unwrap();
		},
	);
	let host = fixture::host();
	harness.vango(&["build", "-p", "app", "--target", "wasm32-wasip1"]);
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
	let macros = format!("{}macros-", std::env::consts::DLL_PREFIX);
	assert!(
		host_deps
			.iter()
			.any(|n| n.starts_with(&macros) && n.ends_with(std::env::consts::DLL_SUFFIX))
	);
	assert!(host_deps.iter().all(|n| !n.starts_with("libapp-")));
	assert!(target_deps.iter().any(|n| n.starts_with("libapp-")));
	assert!(
		target_deps
			.iter()
			.all(|n| !n.starts_with("libmacros-") && !n.starts_with(&macros))
	);
	// A build script compiles for the host, and its run for the target writes beside the target's units.
	assert!(names("target/vango/debug/build").iter().any(|n| n.starts_with("sys-")));
	let runs = names("target/vango/wasm32-wasip1/debug/build");
	assert!(runs.iter().any(|n| n.starts_with("sys-")));

	// `host-tuple` names the host's own triple, as in Cargo.
	harness.vango(&["build", "-p", "app", "--target", "host-tuple"]);
	let line = run(&harness.root.join(format!("target/vango/{host}/debug/app")));
	assert!(line.contains(&format!("target={host} host={host} arch=")), "{line}");
	let tests = ["test", "--no-sandbox", "-p", "app", "-p", "macros", "--target", &host];
	let output = harness.vango(&tests);
	assert_eq!(results(&output.stdout), cargo_results(&harness.root, &tests[2..]));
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
	harness.vango(&[
		"test",
		"-p",
		"app",
		"-p",
		"macros",
		"--no-run",
		"--target",
		"wasm32-wasip1",
	]);

	// A runner matters only on a platform whose tests run: `RUSTFLAGS` keeps the target off this
	// host-only runner, so `app`'s tests run directly while a proc macro's, which run on the host, try the missing runner.
	fs::create_dir(harness.root.join(".cargo")).unwrap();
	fs::write(
		harness.root.join(".cargo/config.toml"),
		"[target.'cfg(not(my_platform))']\nrunner = \"unused\"\n",
	)
	.unwrap();
	let test = |package: &str| {
		harness
			.command(&["test", "--no-sandbox", "-p", package, "--target", &host])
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

fn prepare_shared_tests(root: &Path) {
	// A crate with a constructor that only some targets link.
	fs::create_dir_all(root.join("announcer/src")).unwrap();
	fs::write(
		root.join("announcer/Cargo.toml"),
		"[package]\nname = \"announcer\"\nversion = \"0.1.0\"\nedition = \"2024\"\n",
	)
	.unwrap();
	fs::write(
		root.join("announcer/src/lib.rs"),
		r#"
extern "C" fn announce() { println!("crate constructor ran"); }
#[used]
#[cfg_attr(target_os = "macos", unsafe(link_section = "__DATA,__mod_init_func"))]
#[cfg_attr(windows, unsafe(link_section = ".CRT$XCU"))]
#[cfg_attr(not(any(windows, target_os = "macos")), unsafe(link_section = ".init_array"))]
static ANNOUNCE: extern "C" fn() = announce;
pub fn linked() {}
"#,
	)
	.unwrap();
	let helper = root.join("helper/Cargo.toml");
	let manifest =
		fs::read_to_string(&helper).unwrap() + "\n[dev-dependencies]\nannouncer = { path = \"../announcer\" }\n";
	fs::write(&helper, manifest).unwrap();
	let tests = root.join("helper/tests");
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
#[cfg_attr(target_os = "macos", unsafe(link_section = "__DATA,__mod_init_func"))]
#[cfg_attr(windows, unsafe(link_section = ".CRT$XCU"))]
#[cfg_attr(not(any(windows, target_os = "macos")), unsafe(link_section = ".init_array"))]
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
}

#[cfg(not(windows))]
#[test]
fn test_targets_share_one_binary_unless_they_would_differ() {
	let (harness, cargo) = compare_shared_tests(&["--workspace"]);
	check_launches(harness, cargo);
}

#[cfg(windows)]
#[test]
fn test_targets_share_integration() {
	compare_shared_tests(&["-p", "helper", "--test", "*"]);
}

#[cfg(windows)]
#[test]
fn test_targets_share_doctests_and_workspace_launches() {
	let (harness, cargo) = compare_shared_tests(&["--workspace", "--doc"]);
	harness.vango(&["test", "--workspace", "--no-run", "-j3"]);
	check_launches(harness, cargo);
}

fn compare_shared_tests(selectors: &[&str]) -> (Harness, Output) {
	let harness = Harness::test_workspace(prepare_shared_tests);
	// Compare actual execution of each restored link with Cargo. A verdict
	// hit would skip exactly the executable this test needs to exercise.
	let mut args = vec!["test", "--no-sandbox", "--real-time", "-j3"];
	args.extend_from_slice(selectors);
	let output = harness.vango(&args);
	let cargo = cargo()
		.args(["test", "--locked"])
		.args(selectors)
		.current_dir(&harness.root)
		.output()
		.unwrap();
	assert!(cargo.status.success(), "{}", String::from_utf8_lossy(&cargo.stderr));
	assert_eq!(results(&output.stdout), results(&cargo.stdout));
	if selectors == ["--workspace"] {
		for stdout in [&cargo.stdout, &output.stdout] {
			assert!(String::from_utf8_lossy(stdout).contains("custom harness ran"));
		}
	}
	let integrations = !selectors.contains(&"--doc");
	for line in ["test constructor ran", "crate constructor ran"] {
		let count = |stdout: &[u8]| String::from_utf8_lossy(stdout).matches(line).count();
		let expected = count(&cargo.stdout);
		if integrations {
			assert!(expected > 0, "Cargo never printed {line}");
		}
		assert_eq!(count(&output.stdout), expected, "{line}");
	}
	(harness, cargo)
}

fn check_launches(harness: Harness, cargo: Output) {
	let launches = harness.root.join("target/vango/debug/vango-tests.json");
	let deps = harness.root.join("target/vango/debug/deps");
	let table: serde_json::Value = serde_json::from_slice(&fs::read(&launches).unwrap()).unwrap();
	let launch = |package: &str, target: &str| {
		table
			.as_array()
			.unwrap()
			.iter()
			.find(|l| l["package"] == package && l["target"] == target)
			.unwrap_or_else(|| panic!("no launch for {package} {target} in {table:#}"))
			.clone()
	};
	// Only Linux captures links. Native test launches each run their own executable.
	if !cfg!(target_os = "linux") {
		let mut executables = std::collections::HashSet::new();
		for entry in table.as_array().unwrap() {
			assert!(entry["test_id"].is_null() && entry["isolated"].is_null(), "{entry:#}");
			assert!(entry["objects"].as_array().unwrap().is_empty(), "{entry:#}");
			assert!(executables.insert(entry["executable"].as_str().unwrap()), "{entry:#}");
		}
		let mut actual: Vec<_> = table
			.as_array()
			.unwrap()
			.iter()
			.map(|entry| (entry["package"].as_str().unwrap(), entry["target"].as_str().unwrap()))
			.collect();
		actual.sort_unstable();
		assert_eq!(
			actual,
			[
				("announcer", "announcer"),
				("app", "app"), // library
				("app", "app"), // binary
				("app", "custom"),
				("app", "run"),
				("codegen", "codegen"),
				("dep", "dep"),
				("helper", "alloc"),
				("helper", "ctor"),
				("helper", "dup_a"),
				("helper", "dup_b"),
				("helper", "exe"),
				("helper", "helper"),
				("helper", "linked_a"),
				("helper", "linked_b"),
				("helper", "other"),
				("helper", "plain"),
				("macros", "expand"),
				("macros", "macros"),
				("optional-pkg", "optional_lib"),
				("sys", "sys"),
			]
		);
		return;
	}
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
	let bytes = fs::read(shared[0]["executable"].as_str().unwrap()).unwrap();
	let binary = vango_cache::Hasher::new().update(&bytes).finalize();
	for launch in &shared {
		assert_eq!(launch["baseline_binary_digest"], binary.to_hex().as_str());
		assert!(launch["isolated"].is_null(), "{launch:#}");
		assert!(launch["test_id"].is_string(), "{launch:#}");
		assert_eq!(launch["executable"], shared[0]["executable"]);
		// The launch table preserves each target's original objects in linker argument order.
		let stem = launch["test_id"].as_str().unwrap();
		let spec: serde_json::Value =
			serde_json::from_slice(&fs::read(deps.join(format!("{stem}.vlink.json"))).unwrap()).unwrap();
		let digests: Vec<_> = spec["args"]
			.as_array()
			.unwrap()
			.iter()
			.filter_map(|arg| arg["object"].as_str())
			.map(|name| {
				let data = fs::read(deps.join(name)).unwrap();
				vango_cache::Hasher::new().update(&data).finalize().to_hex().to_string()
			})
			.collect();
		assert!(!digests.is_empty());
		assert_eq!(launch["objects"], serde_json::json!(digests));
	}
	// The targets linking the constructor's crate share a binary of their own.
	let (a, b) = (launch("helper", "linked_a"), launch("helper", "linked_b"));
	assert!(a["isolated"].is_null() && a["test_id"].is_string(), "{a:#}");
	assert_eq!(a["executable"], b["executable"]);
	assert_ne!(a["executable"], shared[0]["executable"]);

	// Inspecting serially preserves launch order, isolation and link keys.
	let (_, cached, ran) = Harness::counts(&harness.vango(&["test", "--workspace", "--no-run", "-j1"]));
	assert_eq!((cached, ran), (0, 0));
	assert_eq!(
		serde_json::from_slice::<serde_json::Value>(&fs::read(&launches).unwrap()).unwrap(),
		table
	);

	// A wiped target restores the links from the daemon.
	fs::remove_dir_all(harness.root.join("target/vango")).unwrap();
	let restored = harness.vango(&["test", "--no-sandbox", "--real-time", "--workspace"]);
	assert_eq!(Harness::counts(&restored).2, 0);
	assert_eq!(results(&restored.stdout), results(&cargo.stdout));
	assert_eq!(
		serde_json::from_slice::<serde_json::Value>(&fs::read(launches).unwrap()).unwrap(),
		table
	);

	// Recorded links name this checkout's files, so another worktree restores them after this one is gone.
	let mut harness = harness;
	let second = harness.root.with_file_name("second");
	fs::remove_dir_all(harness.root.join("target")).unwrap();
	let copied = Command::new("cp")
		.arg("-r")
		.arg(&harness.root)
		.arg(&second)
		.status()
		.unwrap();
	assert!(copied.success());
	fs::remove_dir_all(&harness.root).unwrap();
	harness.root = second;
	let moved = harness.vango(&["test", "--no-sandbox", "--real-time", "--workspace", "-v"]);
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
		let harness = Harness::test_workspace(|_| {});
		// Link one ordinary rlib into an integration test without rebuilding the app's
		// build scripts, binary and unrelated dependencies for each panic strategy.
		let tests = harness.root.join("dep/tests");
		fs::create_dir(&tests).unwrap();
		fs::write(tests.join("reuse.rs"), "#[test] fn reuse() { assert!(!dep::speed()); }").unwrap();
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
		vango(&["build", "-p", "dep"]);
		let test = vango(&["test", "--no-clippy", "--no-sandbox", "-p", "dep"]);
		let macros = vango(&["test", "--no-sandbox", "-p", "macros"]);
		assert!(String::from_utf8_lossy(&macros.stdout).contains("test expands ... ok"));
		let mut cargo = cargo();
		cargo
			.args(["test", "--locked", "-p", "dep"])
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

/// A root library's outputs land in the profile directory under the names `cargo build` gives them,
/// on the host and for `--target`.
#[test]
fn root_libraries_uplift_like_cargo() {
	let harness = Harness::new();
	let manifest = harness.root.join("dep/Cargo.toml");
	let toml = fs::read_to_string(&manifest).unwrap();
	// Uplifted outputs only: Cargo's dep-info and lock, and vango's lock, are each tool's own, and
	// vango does not yet uplift debug information (MSVC's `.pdb`).
	let listing = |dir: PathBuf| -> Vec<String> {
		let mut names: Vec<String> = fs::read_dir(&dir)
			.unwrap_or_else(|e| panic!("{}: {e}", dir.display()))
			.map(|e| e.unwrap())
			.filter(|e| e.file_type().unwrap().is_file())
			.map(|e| e.file_name().into_string().unwrap())
			.filter(|n| !n.starts_with('.') && !n.ends_with(".d") && !n.ends_with(".pdb"))
			.collect();
		names.sort();
		names
	};
	// `dylib` and `cdylib` share a name on most hosts, so each side builds one of them.
	for (types, target) in [
		("'rlib','dylib','staticlib'", None),
		("'rlib','cdylib','staticlib'", Some("wasm32-wasip1")),
		// wasm has no `dylib`, which rustc drops while building the rest.
		("'rlib','dylib'", Some("wasm32-wasip1")),
	] {
		fs::write(&manifest, format!("{toml}\n[lib]\ncrate-type=[{types}]\n")).unwrap();
		let profile = |base: &str| match target {
			Some(target) => harness.root.join(base).join(target).join("debug"),
			None => harness.root.join(base).join("debug"),
		};
		// An earlier case's outputs would otherwise stand in for this one's.
		for base in ["target/vango", "target"] {
			let dir = profile(base);
			if dir.exists() {
				fs::remove_dir_all(dir).unwrap();
			}
		}
		let mut args = vec!["build", "-p", "dep"];
		args.extend(target.iter().flat_map(|t| ["--target", t]));
		harness.vango(&[args.as_slice(), &["--allow-warnings"]].concat());
		let cargo = cargo()
			.args(&args)
			.arg("--locked")
			.current_dir(&harness.root)
			.output()
			.unwrap();
		assert!(cargo.status.success(), "{}", String::from_utf8_lossy(&cargo.stderr));
		let uplifted = listing(profile("target/vango"));
		assert!(uplifted.iter().any(|n| n.ends_with(".rlib")), "{uplifted:?}");
		assert_eq!(uplifted, listing(profile("target")), "{types} {target:?}");
	}
}

/// A path `dylib` names itself by its unhashed file, as under Cargo, so a binary linking it loads the
/// copy uplifted beside it, and `vango test` finds it where vango built it.
#[cfg(target_os = "linux")]
#[test]
fn uplifted_dylib_loads_by_its_own_name() {
	let harness = Harness::new();
	let manifest = harness.root.join("dep/Cargo.toml");
	let toml = fs::read_to_string(&manifest).unwrap();
	fs::write(&manifest, format!("{toml}\n[lib]\ncrate-type=['dylib']\n")).unwrap();
	// A call the linker cannot drop, so the binary needs the library at run time.
	let lib = harness.root.join("dep/src/lib.rs");
	let source = fs::read_to_string(&lib).unwrap();
	fs::write(
		&lib,
		format!("{source}\n#[inline(never)]\npub fn loaded() -> u32 {{ 7 }}\n"),
	)
	.unwrap();
	fs::write(
		harness.root.join("app/src/main.rs"),
		"fn main() { assert_eq!(dep::loaded(), 7); println!(\"{}\", app::line()); }\n",
	)
	.unwrap();
	// A crate linking a `dylib` links `std` dynamically too.
	let vango = |args: &[&str]| {
		let output = harness
			.command(args)
			.env("RUSTFLAGS", "-C prefer-dynamic")
			.output()
			.unwrap();
		assert!(
			output.status.success(),
			"vango {args:?} failed:\n{}",
			String::from_utf8_lossy(&output.stderr)
		);
	};
	vango(&["build", "-p", "app", "-p", "dep"]);
	let profile = harness.root.join("target/vango/debug");
	let sysroot = Command::new("rustc").args(["--print", "sysroot"]).output().unwrap();
	assert!(sysroot.status.success());
	let sysroot = PathBuf::from(String::from_utf8(sysroot.stdout).unwrap().trim());
	// Only the profile directory and the toolchain's own `libstd`, as a package shipping the two would.
	let search = std::env::join_paths([
		profile.clone(),
		sysroot.join("lib/rustlib").join(fixture::host()).join("lib"),
	])
	.unwrap();
	let app = Command::new(profile.join("app"))
		.env("LD_LIBRARY_PATH", search)
		.output()
		.unwrap();
	assert!(app.status.success(), "{}", String::from_utf8_lossy(&app.stderr));
	vango(&["test", "--no-sandbox", "-p", "app"]);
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
fn with_stub(driver: &Path, vars: &[&str]) -> (String, String) {
	let harness = Harness::minimal_workspace(|_| {});
	let bin = harness._dir.path().join("driver");
	fs::create_dir_all(&bin).unwrap();
	// The stub records modes beside its executable, so each run needs its own directory.
	fs::hard_link(driver, bin.join(driver.file_name().unwrap())).unwrap();
	let mut command = harness.command(&["test", "--no-clippy", "--no-sandbox", "-p", "app", "-v"]);
	let search = command
		.get_envs()
		.find_map(|(name, value)| (name == "PATH").then_some(value?).map(|v| v.to_owned()))
		.unwrap_or_else(|| std::env::var_os("PATH").unwrap());
	let path = std::env::join_paths(std::iter::once(bin.clone()).chain(std::env::split_paths(&search))).unwrap();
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
	let dir = tempfile::tempdir().unwrap();
	let bin = dir.path();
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
	let count = |modes: &str, mode: &str| modes.lines().filter(|line| *line == mode).count();

	// Every member lib compiles through the driver, and app's unit tests, whose lib its
	// integration test links anyway, over it.
	let (modes, _) = with_stub(&exe, &[]);
	assert!(count(&modes, "lib") > 1, "{modes}");
	assert_eq!(count(&modes, "test"), 1, "{modes}");

	// A driver of another compiler never runs.
	assert_eq!(with_stub(&exe, &["STUB_OLD"]).0, "");

	// A refused overlay compiles with stock `--test` in the same action.
	let (modes, stderr) = with_stub(&exe, &["STUB_REFUSE"]);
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
		if !deny {
			command.arg("--allow-warnings");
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
#[cfg(unix)]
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
			.command(&["build", "--allow-warnings", "-p", "helper"])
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
		script(
			&dir.join(name),
			&format!("#!/bin/sh\n# {comment}\nexec '{}' \"$@\"\n", real.display()),
		);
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
	fs::write(
		outside.join("src/lib.rs"),
		"fn unused() {}\npub fn two() -> u32 {\n\treturn 2;\n}\n",
	)
	.unwrap();
	// Cargo hands the workspace wrapper to no non-member's build script.
	fs::write(
		outside.join("build.rs"),
		r#"fn main() {
	println!("cargo::rerun-if-changed=build.rs");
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
	fixture::run(
		fixture::cargo()
			.args(["generate-lockfile", "--offline"])
			.current_dir(&harness.root),
	);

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
	let stderr = String::from_utf8_lossy(&output.stderr);
	assert!(
		stderr.contains("never used") && !stderr.contains("needless_return"),
		"{stderr}"
	);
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

#[cfg(all(target_os = "linux", any(target_arch = "x86_64", target_arch = "aarch64")))]
#[test]
fn driver_config_keys_stamps_and_remote_restores() {
	let (hub, url) = Harness::hub("secret");
	let sys = hub.root.join("sys");
	let target = hub.root.join("target/vango");
	let driver = sys.join("driver");
	fs::write(
		sys.join("build.rs"),
		include_str!("../../vango-exec/tests/fixtures/driver.rs"),
	)
	.unwrap();
	fs::write(sys.join("probe.c"), "int probe;\n").unwrap();
	fs::write(sys.join("src/lib.rs"), "").unwrap();
	assert!(
		Command::new("rustc")
			.arg("--edition=2024")
			.arg(sys.join("build.rs"))
			.arg("-o")
			.arg(&driver)
			.status()
			.unwrap()
			.success()
	);
	let args = ["build", "-p", "sys", "-v"];
	let run = |mut cmd: Command, query: &str, expected: &str| {
		let output = cmd.env("CC", &driver).env("QUERY", query).output().unwrap();
		let stderr = String::from_utf8_lossy(&output.stderr);
		assert!(output.status.success(), "{stderr}");
		let value = fs::read_dir(target.join("debug/build"))
			.unwrap()
			.find_map(|dir| fs::read_to_string(dir.unwrap().path().join("out/value")).ok())
			.unwrap();
		assert_eq!(value, expected, "{stderr}");
		Harness::counts(&output)
	};
	let build = |cmd, expected: &str| run(cmd, "-E probe.c", expected);
	fs::write(sys.join("config"), "first").unwrap();
	assert_eq!(build(hub.command(&args), "first"), (0, 0, 3));
	assert_eq!(build(hub.command(&args), "first"), (3, 0, 0));
	fs::write(sys.join("config"), "second").unwrap();
	build(hub.command(&args), "second");

	let token = hub.root.parent().unwrap().join("token");
	fs::write(&token, "secret").unwrap();
	let remote = vango_cache::Remote::hub(&url, token, None, None).unwrap();
	let mut peer = Harness::with_config(|config| config.remote = Some(remote));
	peer.root = hub.root.clone();
	fs::remove_dir_all(&target).unwrap();
	assert_eq!(build(peer.command(&args), "second"), (0, 3, 0));
	fs::remove_dir_all(&target).unwrap();
	fs::remove_file(sys.join("config")).unwrap();
	build(peer.command(&args), "missing\n");
	fs::write(sys.join("config"), "new").unwrap();
	build(peer.command(&args), "new");
	// Without the daemon Vango still writes local stamps, but runs CC directly.
	let direct = || {
		let mut cmd = Command::new(env!("CARGO_BIN_EXE_vango"));
		fixture::scrub(&mut cmd);
		cmd.current_dir(&hub.root).args(args).arg("--no-cache");
		cmd
	};
	build(direct(), "new");
	fs::write(sys.join("config"), "edited").unwrap();
	build(direct(), "edited");

	// /dev/null makes this trace local. Keep config outside the package so the
	// package digest alone cannot invalidate the stamp.
	let local = |host: &Harness, expected: &str| run(host.command(&args), "-E local.c", expected);
	let config = hub.root.join("config");
	fs::write(&config, "local").unwrap();
	local(&hub, "local");
	assert_eq!(local(&hub, "local"), (3, 0, 0));
	fs::write(&config, "changed").unwrap();
	local(&hub, "changed");
	fs::remove_dir_all(&target).unwrap();
	assert_eq!(local(&peer, "changed").2, 1);
}

#[test]
fn remote_restores_path_keyed_actions_for_successive_worktrees() {
	let (mut hub, url) = Harness::hub("secret");
	let first = hub.root.clone();
	let second = fixture::write(&first.with_file_name("second"));
	let args = ["build", "--workspace", "-v"];
	let (_, _, ran) = Harness::counts(&hub.vango(&args));
	let expected = hub.app();
	hub.root = second.clone();
	assert!(Harness::counts(&hub.vango(&args)).2 > 0);

	let token = hub.root.parent().unwrap().join("token");
	fs::write(&token, "secret").unwrap();
	let remote = vango_cache::Remote::hub(&url, token, None, None).unwrap();
	let mut peer = Harness::with_config(|config| config.remote = Some(remote));
	for root in [first, second] {
		peer.root = root;
		fs::remove_dir_all(peer.root.join("target/vango")).unwrap();
		let (build, summary) = measured(peer.command(&args));
		let stderr = String::from_utf8_lossy(&build.stderr);
		assert!(build.status.success(), "{stderr}");
		assert_eq!(Harness::counts(&build), (0, ran, 0), "{stderr}");
		assert!(summary["remote_hit"].as_u64().unwrap() > 0);
		assert_eq!(peer.app(), expected);
	}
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
	let remote = vango_cache::Remote::hub(&url, token, None, None).unwrap();
	let peer = Harness::with_config(|config| config.remote = Some(remote));
	fs::remove_dir_all(hub.root.join("target/vango")).unwrap();
	let worktree = fixture::write(&hub.root.with_file_name("worktree"));
	let builds: Vec<_> = [&hub.root, &worktree]
		.into_iter()
		.map(|root| {
			let mut command = peer.command(&args);
			command.current_dir(root);
			std::thread::spawn(move || measured(command))
		})
		.collect();
	let mut remote_hits = 0;
	for build in builds {
		let (warm, summary) = build.join().unwrap();
		let remote = summary["remote_hit"].as_u64().unwrap();
		remote_hits += remote;
		assert_eq!(remote + summary["local_hit"].as_u64().unwrap(), ran as u64);
		assert_eq!(summary["compiled"], 0);
		assert_eq!(summary["incomplete"], false);
		assert!(warm.status.success(), "{}", String::from_utf8_lossy(&warm.stderr));
		assert_eq!(
			Harness::counts(&warm),
			(0, ran, 0),
			"{}",
			String::from_utf8_lossy(&warm.stderr)
		);
	}
	// Each action must be imported at least once before the other build can reuse it locally.
	assert!(remote_hits >= ran as u64);

	#[cfg(target_os = "macos")]
	{
		// Run the restored binary directly so a new package selection can't rebuild it.
		let expand = fs::read_dir(worktree.join("target/vango/debug/deps"))
			.unwrap()
			.map(|entry| entry.unwrap().path())
			.find(|path| {
				path.extension().is_none() && path.file_name().unwrap().to_string_lossy().starts_with("expand-")
			})
			.unwrap();
		let restored = run(&expand);
		assert!(restored.contains("test expands ... ok"));
		assert_eq!(
			results(restored.as_bytes()),
			cargo_results(&worktree, &["-p", "macros", "--test", "expand"])
		);
	}
}

#[test]
fn summary_is_optional_even_on_failure() {
	let harness = Harness::new();
	let command = || {
		let mut command = Command::new(env!("CARGO_BIN_EXE_vango"));
		fixture::scrub(&mut command);
		command
			.current_dir(&harness.root)
			.args(["build", "-p", "app", "--no-cache"]);
		command
	};
	let (output, summary) = measured(command());
	assert!(output.status.success());
	assert_eq!(summary["compiled"], Harness::counts(&output).2);
	assert_eq!(summary["misses"]["disabled"], summary["compiled"]);
	let source = harness.root.join("app/src/main.rs");
	let before = fs::read(&source).unwrap();
	assert!(command().env("VANGO_SUMMARY_DIR", &source).status().unwrap().success());
	assert_eq!(fs::read(&source).unwrap(), before);
	fs::write(&source, r#"compile_error!("test");"#).unwrap();
	let (failed, summary) = measured(command());
	assert!(!failed.status.success());
	assert_eq!(summary["failed"], 1);
	assert_eq!(summary["compiled"], 0);
	assert_eq!(summary["incomplete"], true);
	let mut explain = Command::new(env!("CARGO_BIN_EXE_vango"));
	fixture::scrub(&mut explain);
	let out = explain
		.current_dir(&harness.root)
		.args(["explain", "--json"])
		.output()
		.unwrap();
	assert!(out.status.success());
	let report: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap();
	assert_eq!(report["incomplete"], true);
	assert_eq!(
		report["actions"]
			.as_array()
			.unwrap()
			.iter()
			.filter(|a| a["outcome"] == "failed")
			.count(),
		1
	);
}

#[cfg(unix)]
#[test]
fn scripts_run_while_other_threads_fork() {
	use std::sync::atomic::{AtomicBool, Ordering::Relaxed};

	/// Stops the forking threads even when the checks below panic, which would otherwise hang the scope.
	struct Stop<'a>(&'a AtomicBool);
	impl Drop for Stop<'_> {
		fn drop(&mut self) {
			self.0.store(true, Relaxed);
		}
	}

	let dir = tempfile::TempDir::new().unwrap();
	let stop = AtomicBool::new(false);
	std::thread::scope(|scope| {
		for _ in 0..4 {
			scope.spawn(|| {
				while !stop.load(Relaxed) {
					Command::new("true").status().unwrap();
				}
			});
		}
		let _stop = Stop(&stop);
		for index in 0..40 {
			let path = dir.path().join(format!("script{index}"));
			script(&path, "#!/bin/sh\n");
			// Spawning is what fails with `ETXTBSY`; the script's own exit status is not under test.
			Command::new(&path).output().unwrap();
		}
	});
}

#[cfg(unix)]
#[test]
fn pipelines_metadata_before_the_rlib_and_restores_the_same_actions() {
	use std::os::unix::fs::PermissionsExt;

	let harness = Harness::new();
	let root = &harness.root;
	fs::write(root.join("dep/src/lib.rs"), "pub use helper::testing;").unwrap();
	fs::write(
		root.join("app/Cargo.toml"),
		r#"[package]
name = "app"
version = "0.1.0"
edition = "2024"
build = false
[dependencies]
dep = { path = "../dep", features = ["extra"] }
"#,
	)
	.unwrap();
	fs::remove_file(root.join("app/src/lib.rs")).unwrap();
	fs::write(root.join("app/src/main.rs"), "fn main() { assert!(!dep::testing()); }").unwrap();
	// Hold helper's compile open until dep's library has compiled against its metadata.
	// Only the binary needs the transitive rlib.
	let wrapper = root.join("compiler");
	fs::write(
		&wrapper,
		r#"#!/usr/bin/env bash
set -eu
case "$*" in
    *"--crate-name helper "*)
        mkfifo ready
        exec 3<>ready
        rustc "$@"
        read -r -t 15 <&3 || { echo "dep never compiled while helper was running" >&2; exit 1; }
        rm ready
        touch finished
        ;;
    *"--crate-name dep "*)
        [[ "$*" == *helper=*.rmeta* ]]
        rustc "$@"
        echo done >ready
        ;;
    *"--crate-name app "*)
        test -f finished
        exec rustc "$@"
        ;;
    *) exec rustc "$@" ;;
esac
"#,
	)
	.unwrap();
	fs::set_permissions(&wrapper, fs::Permissions::from_mode(0o755)).unwrap();
	let build = || {
		let output = harness
			.command(&["build", "-p", "app", "-j", "2"])
			.env("RUSTC", &wrapper)
			.output()
			.unwrap();
		assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
		Harness::counts(&output)
	};
	assert_eq!(build(), (0, 0, 3));
	let report: serde_json::Value =
		serde_json::from_slice(&fs::read(root.join("target/vango/.explain/build-dev.json")).unwrap()).unwrap();
	let actions = report["actions"].as_array().unwrap();
	let find = |name: &str| {
		actions
			.iter()
			.find(|a| a["name"].as_str().unwrap().contains(name))
			.unwrap()
	};
	let helper = find("`helper`");
	let dep = find("`dep`");
	let app = find("`app`");
	assert!(dep["metadata_deps"].as_array().unwrap().contains(&helper["id"]));
	assert!(helper["metadata_ns"].as_u64().unwrap() <= dep["start_ns"].as_u64().unwrap());
	assert!(dep["start_ns"].as_u64().unwrap() < helper["end_ns"].as_u64().unwrap());
	assert!(app["deps"].as_array().unwrap().contains(&helper["id"]));
	assert!(app["metadata_deps"].as_array().unwrap().is_empty());
	assert_eq!(build(), (3, 0, 0));
	fs::remove_dir_all(root.join("target/vango")).unwrap();
	assert_eq!(build(), (0, 3, 0));
	run(&root.join("target/vango/debug/app"));
}

#[cfg(target_os = "linux")]
#[test]
fn incremental_tests_follow_the_consuming_checkout() {
	let mut harness = Harness::new();
	let first = harness.root.clone();
	let second = fixture::write(&first.with_file_name("second tree"));
	let mounted = vango_cache::Mounts::build(&first, &first).is_ok();
	for root in [&first, &second] {
		fs::create_dir(root.join("helper/tests")).unwrap();
		fs::write(root.join("helper/fixture"), "input").unwrap();
		fs::write(
			root.join("helper/tests/paths.rs"),
			r#"
#[test]
fn paths() {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    assert_eq!(std::env::current_dir().unwrap(), dir);
    assert_eq!(std::env::var_os("CARGO_MANIFEST_DIR").unwrap(), dir);
    let data = include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/fixture"));
    let child = std::process::Command::new("cat").arg(dir.join("fixture")).output().unwrap();
    assert!(child.status.success());
    assert_eq!(child.stdout, data.as_bytes());
    std::fs::write(concat!(env!("CARGO_TARGET_TMPDIR"), "/child"), data).unwrap();
    assert!(!helper::testing());
}
"#,
		)
		.unwrap();
	}
	let test = |h: &Harness, expected: &[u8]| {
		let output = h
			.command(&["test", "--no-sandbox", "-p", "helper", "-v"])
			.env("CARGO_INCREMENTAL", "1")
			.env("RUSTC_BOOTSTRAP", "1")
			.env("RUSTFLAGS", "-Zincremental-info")
			.output()
			.unwrap();
		let log = String::from_utf8_lossy(&output.stderr);
		assert!(output.status.success(), "{log}");
		let table: Vec<serde_json::Value> =
			serde_json::from_slice(&fs::read(h.root.join("target/vango/debug/vango-tests.json")).unwrap()).unwrap();
		assert!(!table.is_empty() && table.iter().all(|entry| entry["mounted"] == mounted));
		if mounted {
			for entry in table {
				assert_eq!(entry["mounts"]["/vango/ws"], h.root.to_str().unwrap());
				assert_eq!(
					entry["mounts"]["/vango/target"],
					h.root.join("target/vango").to_str().unwrap()
				);
			}
		}
		assert_eq!(fs::read(h.root.join("target/vango/tmp/child")).unwrap(), expected);
		(Harness::counts(&output), log.into_owned())
	};
	test(&harness, b"input");
	harness.root = second;
	fs::remove_dir_all(first).unwrap();
	let ((_, _, ran), log) = test(&harness, b"input");
	assert_eq!(ran == 0, mounted, "{log}");
	// The unchanged integration target now links a changed dependency. Both its session
	// and the library's must come from the daemon, since a hit restored no local session.
	fs::write(
		harness.root.join("helper/src/lib.rs"),
		"pub fn testing() -> bool { false }",
	)
	.unwrap();
	let (_, log) = test(&harness, b"input");
	if mounted {
		assert!(!log.contains("completely ignoring cache"), "{log}");
		#[cfg(unix)]
		use std::os::unix::fs::MetadataExt;
		fn has_hard_links(root: &Path) -> bool {
			fs::read_dir(root).unwrap().any(|entry| {
				let path = entry.unwrap().path();
				if path.is_dir() {
					has_hard_links(&path)
				} else {
					fs::metadata(path).unwrap().nlink() > 1
				}
			})
		}
		assert_eq!(
			fs::read_dir(harness.root.join("target/vango/debug/incremental"))
				.unwrap()
				.filter(|entry| has_hard_links(&entry.as_ref().unwrap().path()))
				.count(),
			3,
			"{log}"
		);
	}
	// A mounted absolute include must invalidate even a fresh local stamp.
	fs::write(harness.root.join("helper/fixture"), "changed").unwrap();
	test(&harness, b"changed");
}

/// A workspace of two binaries over registry crates unpacked into a fresh `CARGO_HOME`: `app` links
/// `far`, whose unused function calls a native symbol nothing defines, and `near`, and `other` links only
/// `near`. Returns the workspace and `CARGO_HOME`.
#[cfg(target_os = "linux")]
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
		(
			"Cargo.toml",
			"[workspace]\nmembers = [\"app\", \"other\"]\nresolver = \"3\"\n",
		),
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
#[cfg(target_os = "linux")]
fn prelinked(exe: &Path) -> bool {
	let data = fs::read(exe).unwrap();
	// Inspect the dynamic table, since a file name alone could also occur in debug information.
	fn needed<Elf: object::read::elf::FileHeader<Endian = object::Endianness>>(data: &[u8]) -> bool {
		let header = Elf::parse(data).unwrap();
		let endian = header.endian().unwrap();
		let table = header
			.sections(endian, data)
			.unwrap()
			.dynamic_table(endian, data)
			.unwrap();
		table.iter().any(|entry| {
			entry.tag == object::elf::DT_NEEDED && table.string(entry).unwrap().starts_with(b"libvango-3p-")
		})
	}
	match object::FileKind::parse(&*data).unwrap() {
		object::FileKind::Elf64 => needed::<object::elf::FileHeader64<object::Endianness>>(&data),
		object::FileKind::Elf32 => needed::<object::elf::FileHeader32<object::Endianness>>(&data),
		_ => panic!("expected ELF"),
	}
}

#[cfg(target_os = "linux")]
mod native_link {
	use super::*;

	#[test]
	fn static_bundled() {
		check(false, Archive::Bundled);
	}

	#[test]
	fn prelinked_bundled() {
		check(true, Archive::Bundled);
	}

	#[test]
	fn hidden_bundled() {
		check(true, Archive::Hidden);
	}

	#[test]
	fn hidden_unbundled() {
		check(true, Archive::HiddenUnbundled);
	}

	#[test]
	fn unbundled() {
		check(true, Archive::Unbundled);
	}

	#[test]
	fn whole_archive_keeps_sibling_static() {
		check(true, Archive::Whole);
	}

	#[test]
	fn unbundled_attribute() {
		check(true, Archive::Attribute);
	}

	#[test]
	fn dynamic_archive_fallback() {
		check(true, Archive::Dynamic);
	}

	#[test]
	fn external_archive() {
		check(false, Archive::External);
	}

	#[test]
	fn competing_link_args() {
		check(true, Archive::Explicit);
	}

	#[test]
	fn competing_object() {
		check(true, Archive::Object);
	}

	#[test]
	fn competing_dynamic_search() {
		check(true, Archive::Search);
	}

	#[test]
	fn link_arg_only_script_changes_native_output() {
		check(true, Archive::Changed);
	}

	enum Archive {
		Object,
		Explicit,
		Search,
		Changed,
		Bundled,
		Hidden,
		HiddenUnbundled,
		Whole,
		Attribute,
		Dynamic,
		Unbundled,
		External,
	}

	fn check(registry: bool, archive: Archive) {
		let external = matches!(archive, Archive::External);
		let hidden = !matches!(archive, Archive::Bundled | Archive::Unbundled | Archive::External);
		let sibling = registry && matches!(archive, Archive::Whole | Archive::Hidden | Archive::Bundled);
		let link = match archive {
			Archive::Bundled | Archive::Hidden => Some("static=value"),
			Archive::HiddenUnbundled | Archive::Unbundled | Archive::External => Some("static:-bundle=value"),
			Archive::Whole => Some("static:-bundle,+whole-archive=value"),
			Archive::Dynamic => Some("value"),
			Archive::Attribute | Archive::Object | Archive::Explicit | Archive::Search | Archive::Changed => None,
		};
		let harness = Harness::serve(|_| {}, |_| {}, |_| {});
		let dir = harness.root.parent().unwrap();
		let root = &harness.root;
		let home = dir.join("home");
		let sources = home.join("registry/src/index.crates.io-1949cf8c6b5b557f");
		let leaf = if registry {
			sources.join("leaf-1.0.0")
		} else {
			dir.join("leaf")
		};
		let middle = if sibling {
			sources.join("middle-1.0.0")
		} else {
			root.join("middle")
		};
		let package = |path: &Path, name: &str, deps: &str| {
			fs::create_dir_all(path.join("src")).unwrap();
			fs::write(
				path.join("Cargo.toml"),
				format!(
					"[package]\nname = \"{name}\"\nversion = \"1.0.0\"\nedition = \"2024\"\n[dependencies]\n{deps}\n"
				),
			)
			.unwrap();
			if path.starts_with(&sources) {
				fs::write(path.join(".cargo-ok"), "{\"v\":1}").unwrap();
				// Let offline Cargo read the same unpacked sources as a directory source.
				fs::write(path.join(".cargo-checksum.json"), r#"{"files":{},"package":null}"#).unwrap();
			}
		};
		package(&leaf, "leaf", "");
		let attr = if matches!(archive, Archive::Attribute) {
			r#"#[link(name="value", kind="static", modifiers="-bundle")]"#
		} else {
			""
		};
		fs::write(
			leaf.join("src/lib.rs"),
			format!(
				r#"{attr}
unsafe extern "C" {{ fn native_value() -> i32; }}
#[inline(never)]
pub fn value() -> i32 {{ unsafe {{ native_value() }} }}
"#
			),
		)
		.unwrap();
		if let Some(link) = link {
			fs::write(
				leaf.join("build.rs"),
				format!(
					r#"fn main() {{
    println!("cargo::rerun-if-changed=libvalue.a");
    let dir = if {external} {{
        std::env::current_dir().unwrap()
    }} else {{
        let out = std::path::PathBuf::from(std::env::var_os("OUT_DIR").unwrap());
        std::fs::copy("libvalue.a", out.join("libvalue.a")).unwrap();
        out
    }};
    println!("cargo::rustc-link-search=native={{}}", dir.display());
    println!("cargo::rustc-link-lib={link}");
}}"#
				),
			)
			.unwrap();
		}
		let local = format!("leaf = {{ path = {leaf:?} }}");
		package(&middle, "middle", if registry { "leaf = \"1\"" } else { &local });
		fs::write(middle.join("src/lib.rs"), "pub fn value() -> i32 { leaf::value() }").unwrap();
		let (deps, call) = if sibling {
			let safe = sources.join("safe-1.0.0");
			package(&safe, "safe", "");
			fs::write(
				safe.join("src/lib.rs"),
				r#"use std::sync::atomic::{AtomicI32, Ordering};
static CALLS: AtomicI32 = AtomicI32::new(0);
// AArch64 outline atomics can pull in a helper from libgcc.a.
#[inline(never)]
pub fn id(n: i32) -> i32 { n + CALLS.fetch_add(1, Ordering::Relaxed) }
"#,
			)
			.unwrap();
			("middle = \"1\"\nsafe = \"1\"", "safe::id(middle::value())")
		} else {
			("middle = { path = \"middle\" }", "middle::value()")
		};
		package(root, "app", &format!("{deps}\n[profile.dev]\ndebug = false"));
		let app = |body: &str| {
			fs::write(
				root.join("src/main.rs"),
				format!(
					r#"{body}
fn main() {{ println!("{{}}", value()); }}
#[test] fn check() {{ println!("native={{}}", value()); }}
"#
				),
			)
			.unwrap();
		};
		app(&format!("fn value() -> i32 {{ {call} }}"));
		let search = matches!(archive, Archive::Attribute).then(|| format!("-Lnative={}", leaf.display()));
		let cargo = |action: &str| {
			let mut cmd = fixture::cargo();
			cmd.current_dir(root).args([action, "--offline"]);
			if registry {
				cmd.args(["--config", r#"source.crates-io.replace-with="fixture""#, "--config"])
					.arg(format!("source.fixture.directory={sources:?}"));
			}
			if let Some(flag) = &search {
				cmd.env("RUSTFLAGS", flag);
			}
			cmd
		};
		fixture::run(&mut cargo("generate-lockfile"));
		let make_archive = |value| {
			// Keep a process-local counter so Cargo and Vango expose duplicate native state.
			fs::write(
				dir.join("value.c"),
				format!("int native_value(void) {{ static int n; return n += {value}; }}"),
			)
			.unwrap();
			let mut cc = Command::new("cc");
			if hidden {
				cc.arg("-fvisibility=hidden");
			}
			fixture::run(cc.current_dir(dir).args(["-fPIC", "-c", "value.c"]));
			fixture::run(
				Command::new("ar")
					.current_dir(dir)
					.arg("crs")
					.arg(leaf.join("libvalue.a"))
					.arg("value.o"),
			);
		};
		let profile = root.join("target/vango/debug");
		let host = fixture::host();
		let lld = registry && matches!(host.as_str(), "x86_64-unknown-linux-gnu" | "aarch64-unknown-linux-gnu");
		let prelink = lld && matches!(archive, Archive::Bundled | Archive::Hidden | Archive::Changed);
		let sysroot = Command::new("rustc").args(["--print", "sysroot"]).output().unwrap();
		let sysroot = String::from_utf8(sysroot.stdout).unwrap();
		// On ARM Linux rustc ships lld but does not select it by default.
		let mut flags = Vec::from_iter(search.iter().cloned());
		if lld && host == "aarch64-unknown-linux-gnu" {
			flags.push(format!("-Clink-arg=-B{}/lib/rustlib/{host}/bin/gcc-ld", sysroot.trim()));
			flags.push("-Clink-arg=-fuse-ld=lld".into());
		}
		if matches!(archive, Archive::Object) {
			// Exercise capture with the real profile paths, without namespace remapping.
			flags.push("--remap-path-prefix=/unused=/unused".into());
		}
		let flags = flags.join(" ");
		let build = |cache: bool, value: i32| {
			let mut counts = Vec::new();
			for args in [&["build", "--explain"][..], &["test", "--no-run"]] {
				let mut command = if cache {
					harness.command(args)
				} else {
					let mut cmd = Command::new(env!("CARGO_BIN_EXE_vango"));
					fixture::scrub(&mut cmd);
					cmd.args(args).arg("--no-cache");
					cmd
				};
				command.env("RUSTFLAGS", &flags);
				if matches!(archive, Archive::Object) {
					command.args(["--target-dir", "src/../target"]);
				}
				// Incremental rustc gives object members fresh names in the rlib and lib.rmeta-link.
				// Compare the archive edit alone, even when the caller sets CARGO_INCREMENTAL.
				let out = command
					.current_dir(root)
					.env("CARGO_HOME", &home)
					.env("CARGO_INCREMENTAL", "0")
					.output()
					.unwrap();
				assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
				counts.push(Harness::counts(&out));
			}
			let app = profile.join("app");
			assert_eq!(run(&app), format!("{value}\n"));
			assert_eq!(prelinked(&app), prelink);
			let tests: serde_json::Value =
				serde_json::from_slice(&fs::read(profile.join("vango-tests.json")).unwrap()).unwrap();
			let exe = Path::new(tests[0]["executable"].as_str().unwrap());
			assert_eq!(prelinked(exe), prelink);
			let out = Command::new(exe).arg("--nocapture").output().unwrap();
			assert!(
				out.status.success() && String::from_utf8_lossy(&out.stdout).contains(&format!("native={value}\n"))
			);
			counts
		};
		let outputs = || {
			[
				("leaf", "rlib"),
				("leaf", "rmeta"),
				("middle", "rlib"),
				("middle", "rmeta"),
			]
			.map(|(name, ext)| {
				let candidates = fs::read_dir(profile.join("deps"))
					.unwrap()
					.map(|e| e.unwrap().path())
					.filter(|p| {
						p.file_name()
							.unwrap()
							.to_str()
							.unwrap()
							.starts_with(&format!("lib{name}-"))
							&& p.extension().unwrap() == ext
					})
					.collect::<Vec<_>>();
				let [file] = candidates.as_slice() else {
					panic!("{name}.{ext} candidates: {candidates:?}")
				};
				fs::read(file).unwrap()
			})
		};
		let cargo_value = || {
			fixture::run(&mut cargo("build"));
			let value = run(&root.join("target/debug/app")).trim().parse::<i32>().unwrap();
			let test = cargo("test").args(["--", "--nocapture"]).output().unwrap();
			assert!(test.status.success(), "{}", String::from_utf8_lossy(&test.stderr));
			assert!(String::from_utf8_lossy(&test.stdout).contains(&format!("native={value}\n")));
			value
		};
		let decisions = || {
			fs::read_dir(profile.join("deps"))
				.unwrap()
				.map(|entry| entry.unwrap().file_name())
				.filter(|name| name.to_str().unwrap().starts_with("libvango-3p-"))
				.collect::<std::collections::BTreeSet<_>>()
		};
		if matches!(
			archive,
			Archive::Object | Archive::Explicit | Archive::Search | Archive::Changed
		) {
			let args = match archive {
				Archive::Object => vec!["{out}/native.o", "{out}/libshared.so"],
				Archive::Explicit => vec!["{out}/libhidden.a", "{out}/libshared.so"],
				Archive::Search => vec!["-L{out}", "-lhidden", "-lshared", "-Wl,-rpath,{out}"],
				_ => vec!["{out}/libshared.so"],
			};
			let directives = args
				.into_iter()
				.map(|arg| format!(r#"println!("cargo::rustc-link-arg={arg}");"#))
				.collect::<String>();
			fs::write(
				root.join("build.rs"),
				format!(
					r#"fn main() {{
    let out = std::env::var("OUT_DIR").unwrap();
    for file in ["libhidden.a", "native.o", "libshared.so"] {{
        println!("cargo::rerun-if-changed={{file}}");
        std::fs::copy(file, format!("{{out}}/{{file}}")).unwrap();
    }}
    {directives}
}}"#
				),
			)
			.unwrap();
			make_archive(11);
			fs::copy(dir.join("value.o"), root.join("native.o")).unwrap();
			fs::copy(leaf.join("libvalue.a"), root.join("libhidden.a")).unwrap();
			let shared = |n| {
				fs::write(
					dir.join("shared.c"),
					format!("int native_value(void) {{ return {n}; }}"),
				)
				.unwrap();
				fixture::run(
					Command::new("cc")
						.current_dir(dir)
						.args(["-shared", "-fPIC", "shared.c", "-o"])
						.arg(root.join("libshared.so")),
				);
			};
			shared(22);
			let changed = matches!(archive, Archive::Changed);
			let value = cargo_value();
			assert_eq!(value, if changed { 22 } else { 11 });
			build(true, value);
			if changed {
				let before = decisions();
				shared(33);
				let value = cargo_value();
				assert_eq!(value, 33);
				build(true, value);
				assert_eq!(before != decisions(), lld);
			}
			return;
		}
		make_archive(1);
		let initial = cargo_value();
		assert_eq!(initial, 1);
		build(true, initial);
		if hidden {
			// Only the executable gains a reference. Reuse the decision made when
			// the call was internal to the candidate shared library.
			let before = decisions();
			assert_eq!(
				!before.is_empty(),
				lld && matches!(archive, Archive::Hidden | Archive::Dynamic)
			);
			app(&format!(
				r#"unsafe extern "C" {{ fn native_value() -> i32; }}
fn value() -> i32 {{ {call} + unsafe {{ native_value() }} }}"#
			));
			let sum = cargo_value();
			assert_eq!(sum, 3);
			build(true, sum);
			assert_eq!(decisions(), before);
			for (fresh, cached, ran) in build(true, sum) {
				assert!(fresh > 0 && cached + ran == 0, "{fresh} {cached} {ran}");
			}
			fs::remove_dir_all(&profile).unwrap();
			for (fresh, cached, ran) in build(true, sum) {
				assert!(cached > 0 && ran == 0, "{fresh} {cached} {ran}");
			}
			fs::remove_dir_all(&profile).unwrap();
			build(false, sum);
			return;
		}
		let before = outputs();
		make_archive(2);
		// Keep the warm stamps aside while the empty target sees only version 1 in the daemon.
		let warm = dir.join("warm");
		fs::rename(&profile, &warm).unwrap();
		build(true, 2);
		let report: serde_json::Value =
			serde_json::from_slice(&fs::read(root.join("target/vango/.explain/build-dev.json")).unwrap()).unwrap();
		let app = report["actions"]
			.as_array()
			.unwrap()
			.iter()
			.find(|a| a["name"].as_str().unwrap().contains("bin `app`"))
			.unwrap();
		assert!(
			app["roots"]
				.as_array()
				.unwrap()
				.iter()
				.any(|r| r.as_str().unwrap().contains("libvalue.a")),
			"changes: {}, roots: {}",
			app["changes"],
			app["roots"]
		);
		fs::remove_dir_all(&profile).unwrap();
		fs::rename(warm, &profile).unwrap();
		build(false, 2);
		let after = outputs();
		assert_eq!(before[0] != after[0], matches!(archive, Archive::Bundled));
		assert!(before[1..] == after[1..]);
		fs::remove_dir_all(&profile).unwrap();
		for (fresh, cached, ran) in build(true, 2) {
			assert!(cached > 0 && ran == 0, "{fresh} {cached} {ran}");
		}
		for (fresh, cached, ran) in build(true, 2) {
			assert!(fresh > 0 && cached + ran == 0, "{fresh} {cached} {ran}");
		}
		if external {
			// A missing watch forces the script to run, but the native inputs remain stable.
			let script = leaf.join("build.rs");
			let source = fs::read_to_string(&script).unwrap();
			fs::write(
				script,
				source.replace(
					"fn main() {",
					r#"fn main() {
    println!("cargo::rerun-if-changed=missing");"#,
				),
			)
			.unwrap();
			build(true, 2);
			for (fresh, cached, ran) in build(true, 2) {
				assert!(fresh > 0 && cached == 0 && ran == 1, "{fresh} {cached} {ran}");
			}
		}
		assert_eq!(cargo_value(), 2);
	}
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
	// A decision to prelink is made again once its library is gone.
	let mut removed = 0;
	for entry in fs::read_dir(profile.join("deps")).unwrap() {
		let entry = entry.unwrap();
		let name = entry.file_name().into_string().unwrap();
		if name.starts_with("libvango-3p-") && name.ends_with(".so") {
			fs::remove_file(entry.path()).unwrap();
			removed += 1;
		}
	}
	assert_eq!(removed, usize::from(lld));
	let mut local = Command::new(env!("CARGO_BIN_EXE_vango"));
	fixture::scrub(&mut local);
	let output = local
		.args(["build", "--workspace", "--no-cache"])
		.current_dir(&root)
		.env("CARGO_HOME", &home)
		.output()
		.unwrap();
	assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
	check();
	// Two new binaries and a restored one share one prelink key across parallel links.
	let bins = root.join("other/src/bin");
	fs::create_dir_all(&bins).unwrap();
	for name in ["alpha", "beta"] {
		fs::copy(root.join("other/src/main.rs"), bins.join(format!("{name}.rs"))).unwrap();
	}
	fs::remove_dir_all(root.join("target/vango")).unwrap();
	let (_, cached, ran) = Harness::counts(&vango(&["build", "-p", "other", "-j3"]));
	assert!(cached > 0);
	assert_eq!(ran, 2);
	for name in ["alpha", "beta", "other"] {
		assert_eq!(run(&profile.join(name)), "near 1\n");
		assert_eq!(prelinked(&profile.join(name)), lld);
	}
	fs::remove_dir_all(bins).unwrap();
	// A test target linked alone prelinks too.
	let output = vango(&["test", "--no-sandbox", "-p", "other"]);
	let stdout = String::from_utf8_lossy(&output.stdout);
	assert!(stdout.contains("test greets ... ok"), "{stdout}");
	let tests: serde_json::Value =
		serde_json::from_slice(&fs::read(profile.join("vango-tests.json")).unwrap()).unwrap();
	let exe = tests[0]["executable"].as_str().unwrap();
	assert_eq!(prelinked(Path::new(exe)), lld);
}

/// A sibling with its own `#[global_allocator]` shares the default targets' crates and arguments, but
/// not their allocator symbols, so neither may link with a decision made for the other.
#[cfg(target_os = "linux")]
#[test]
fn a_custom_allocator_links_beside_prelinked_siblings_in_either_order() {
	let harness = Harness::new();
	let (root, home) = third_party(harness.root.parent().unwrap());
	let allocator = "#[global_allocator]\nstatic ALLOCATOR: std::alloc::System = std::alloc::System;\n\n";
	let main = fs::read_to_string(root.join("other/src/main.rs")).unwrap();
	let test = "#[test]\nfn greets() {\n\tassert!(near::greet().starts_with(\"near \"));\n}\n";
	for (path, contents) in [
		("other/src/bin/custom.rs", format!("{allocator}{main}")),
		("other/tests/custom.rs", format!("{allocator}{test}")),
		("other/tests/default.rs", test.to_owned()),
	] {
		let path = root.join(path);
		fs::create_dir_all(path.parent().unwrap()).unwrap();
		fs::write(path, contents).unwrap();
	}
	let vango = |args: &[&str]| {
		// Without the cache, each order makes its own decision.
		let mut command = Command::new(env!("CARGO_BIN_EXE_vango"));
		fixture::scrub(&mut command);
		let output = command
			.args(args)
			.arg("--no-cache")
			.current_dir(&root)
			.env("CARGO_HOME", &home)
			.output()
			.unwrap();
		assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
		output
	};
	let profile = root.join("target/vango/debug");
	// Only x86-64 Linux links through lld by default.
	let lld = fixture::host() == "x86_64-unknown-linux-gnu";
	for order in [["default", "custom"], ["custom", "default"]] {
		let _ = fs::remove_dir_all(root.join("target/vango"));
		for name in order {
			let bin = if name == "default" { "other" } else { name };
			vango(&["build", "-p", "other", "--bin", bin]);
			assert_eq!(run(&profile.join(bin)), "near 1\n");
			assert_eq!(
				prelinked(&profile.join(bin)),
				lld && name == "default",
				"{order:?} {name}"
			);
		}
		fs::remove_dir_all(root.join("target/vango")).unwrap();
		for name in order {
			let output = vango(&["test", "--no-sandbox", "-p", "other", "--test", name]);
			let stdout = String::from_utf8_lossy(&output.stdout);
			assert!(stdout.contains("test greets ... ok"), "{stdout}");
			let tests: serde_json::Value =
				serde_json::from_slice(&fs::read(profile.join("vango-tests.json")).unwrap()).unwrap();
			let exe = tests[0]["executable"].as_str().unwrap();
			assert_eq!(prelinked(Path::new(exe)), lld && name == "default", "{order:?} {name}");
		}
	}
}

#[test]
fn explain_builds() {
	// Keep two independent helper variants ready for the single job slot, and two
	// inputs to app whose file and environment changes explain must distinguish.
	let h = Harness::small_app(
		r#"autobins = false

[features]
extra = ["dep/extra"]

[dependencies]
dep = { path = "../dep" }

[build-dependencies]
helper = { workspace = true }
"#,
		r#"pub fn line() -> (&'static str, bool) {
	(env!("APP_GREETING"), dep::speed())
}
"#,
		|root| {
			fs::write(
				root.join("app/build.rs"),
				r#"fn main() {
	println!("cargo::rerun-if-changed=build.rs");
	println!("cargo::rerun-if-env-changed=APP_GREETING");
	let greeting = std::env::var("APP_GREETING").unwrap_or_else(|_| "hello".into());
	println!("cargo::rustc-env=APP_GREETING={greeting}");
}
"#,
			)
			.unwrap();
		},
	);
	let local = |args: &[&str]| {
		let mut command = Command::new(env!("CARGO_BIN_EXE_vango"));
		fixture::scrub(&mut command);
		let out = command.current_dir(&h.root).args(args).output().unwrap();
		assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
		String::from_utf8(out.stdout).unwrap()
	};
	let last = || -> serde_json::Value { serde_json::from_str(&local(&["explain", "--json"])).unwrap() };
	let build = ["build", "-p", "app", "--explain", "-j1", "--features", "extra"];
	let cold = h.vango(&build);
	assert!(String::from_utf8_lossy(&cold.stderr).contains("no_observation"));
	let report = last();
	let actions = report["actions"].as_array().unwrap();
	let action = |id: &serde_json::Value| actions.iter().find(|a| a["id"] == *id).unwrap();
	let path = report["critical_path"].as_array().unwrap();
	assert!(!path.is_empty());
	for pair in path.windows(2) {
		assert!(action(&pair[1])["deps"].as_array().unwrap().contains(&pair[0]));
	}
	let variants: Vec<_> = actions
		.iter()
		.filter(|a| a["name"].as_str().unwrap().contains("lib `helper`"))
		.collect();
	assert_eq!(variants.len(), 2);
	assert_ne!(variants[0]["identity"], variants[1]["identity"]);
	assert!(actions.iter().any(|a| a["wait_ns"].as_u64().unwrap() > 0));
	fn work(a: &serde_json::Value, next: Option<&serde_json::Value>) -> u64 {
		let end = if next.is_some_and(|next| next["metadata_deps"].as_array().unwrap().contains(&a["id"])) {
			&a["metadata_ns"]
		} else {
			&a["end_ns"]
		};
		end.as_u64().unwrap() - a["start_ns"].as_u64().unwrap() - a["wait_ns"].as_u64().unwrap()
	}
	assert_eq!(
		report["wall_ns"],
		path.iter()
			.enumerate()
			.map(|(i, id)| work(action(id), path.get(i + 1).map(action)))
			.sum::<u64>()
	);
	// Enumerate chains independently of the report's dynamic program.
	fn longest(actions: &[serde_json::Value], a: &serde_json::Value, next: Option<&serde_json::Value>) -> u64 {
		let parent = a["deps"]
			.as_array()
			.unwrap()
			.iter()
			.map(|id| longest(actions, actions.iter().find(|d| d["id"] == *id).unwrap(), Some(a)))
			.max()
			.unwrap_or_default();
		parent + work(a, next)
	}
	assert_eq!(
		report["wall_ns"],
		actions.iter().map(|a| longest(actions, a, None)).max().unwrap()
	);
	let cpu = report["top_cpu"].as_array().unwrap();
	assert!(!cpu.is_empty());
	assert!(
		cpu.iter()
			.map(|id| action(id)["cpu_ns"].as_u64().unwrap())
			.is_sorted_by(|a, b| a >= b)
	);
	let fresh = h.vango(&build);
	let summary = String::from_utf8_lossy(&fresh.stderr);
	assert!(
		summary.contains("unchanged") && !summary.contains("bypassed compiling"),
		"{summary}"
	);
	assert!(
		last()["actions"]
			.as_array()
			.unwrap()
			.iter()
			.all(|a| a["outcome"] == "bypassed")
	);
	fs::remove_dir_all(h.root.join("target/vango/debug")).unwrap();
	let restored = h.vango(&build);
	let summary = String::from_utf8_lossy(&restored.stderr);
	assert!(
		summary.contains("unchanged (local_hit)") && !summary.contains("local_hit compiling"),
		"{summary}"
	);
	assert!(
		last()["actions"]
			.as_array()
			.unwrap()
			.iter()
			.any(|a| a["outcome"] == "local_hit")
	);
	let history = h.root.join("target/vango/.explain");
	let previous: serde_json::Value =
		serde_json::from_slice(&fs::read(history.join("build-dev.previous.json")).unwrap()).unwrap();
	assert!(
		previous["actions"]
			.as_array()
			.unwrap()
			.iter()
			.all(|a| a["outcome"] == "bypassed")
	);
	let dep = h.root.join("dep/src/lib.rs");
	let mut source = fs::read_to_string(&dep).unwrap();
	source.push_str("\npub fn added() {}\n");
	fs::write(dep, source).unwrap();
	// Explicitly setting the default reruns the script but leaves its output identical.
	let edited = h.command(&build).env("APP_GREETING", "hello").output().unwrap();
	assert!(edited.status.success(), "{}", String::from_utf8_lossy(&edited.stderr));
	let human = local(&["explain"]);
	let human = human.replace('\\', "/");
	assert!(human.contains("file:workspace:dep/src/lib.rs"), "{human}");
	assert!(human.contains("env:APP_GREETING"), "{human}");
	let edited = last();
	let app = edited["actions"]
		.as_array()
		.unwrap()
		.iter()
		.find(|a| a["name"].as_str().unwrap().contains("lib `app`"))
		.unwrap();
	assert_eq!(app["outcome"], "no_observation");
	let roots = app["roots"].as_array().unwrap();
	assert!(
		roots
			.iter()
			.any(|r| r.as_str().unwrap().replace('\\', "/").contains("dep/src/lib.rs")),
		"{human}"
	);
	assert!(
		!roots.iter().any(|r| r.as_str().unwrap().contains("APP_GREETING")),
		"{human}"
	);
	let env = h.command(&build).env("APP_GREETING", "welcome").output().unwrap();
	assert!(env.status.success());
	assert!(String::from_utf8_lossy(&env.stderr).contains("env:APP_GREETING"));
	let flags = h.command(&build).env("RUSTFLAGS", "--cfg explain_me").output().unwrap();
	assert!(flags.status.success());
	assert!(String::from_utf8_lossy(&flags.stderr).contains("explain_me"));
	let flagged = last();
	for variant in variants {
		let current = flagged["actions"]
			.as_array()
			.unwrap()
			.iter()
			.find(|a| a["identity"] == variant["identity"])
			.unwrap();
		let changes = current["changes"].as_array().unwrap();
		assert!(changes.iter().any(|c| c.as_str().unwrap().contains("explain_me")));
		assert!(
			!changes.iter().any(|c| c.as_str().unwrap().starts_with("feature ")),
			"{changes:?}"
		);
	}
	local(&["check", "-p", "dep", "--no-cache", "--explain"]);
	assert!(
		last()["actions"]
			.as_array()
			.unwrap()
			.iter()
			.any(|a| a["outcome"] == "disabled")
	);
	local(&["test", "--no-sandbox", "-p", "dep", "--no-cache", "--explain"]);
	let tests = last();
	for kind in ["test", "doctest"] {
		assert!(
			tests["actions"]
				.as_array()
				.unwrap()
				.iter()
				.any(|a| a["kind"] == kind && a["cpu_ns"].is_number())
		);
	}
}

#[test]
fn explain_storage_preserves_results() {
	let h = Harness::new();
	let history = h.root.join("target/vango/.explain");
	fs::create_dir_all(history.parent().unwrap()).unwrap();
	fs::write(&history, "not a directory").unwrap();
	let out = h.vango(&["check", "-p", "dep"]);
	assert!(String::from_utf8_lossy(&out.stderr).contains("cannot publish"));
	let source = h.root.join("dep/src/lib.rs");
	fs::write(&source, "#[test] fn broken() { panic!(\"test sentinel\"); }").unwrap();
	let out = h
		.command(&["test", "--no-sandbox", "-p", "dep", "--explain"])
		.output()
		.unwrap();
	assert_eq!(out.status.code(), Some(1));
	assert!(String::from_utf8_lossy(&out.stdout).contains("test sentinel"));
	let stderr = String::from_utf8_lossy(&out.stderr);
	assert!(
		stderr.contains("cannot publish") && stderr.contains("failed with"),
		"{stderr}"
	);
	fs::write(source, "compile_error!(\"build sentinel\");").unwrap();
	let out = h.command(&["build", "-p", "dep"]).output().unwrap();
	assert_eq!(out.status.code(), Some(1));
	let stderr = String::from_utf8_lossy(&out.stderr);
	assert!(
		stderr.contains("cannot publish") && stderr.contains("rustc failed") && stderr.contains("build sentinel"),
		"{stderr}"
	);
	// An explicit read fails on malformed history. A later build can publish a new report.
	fs::remove_file(&history).unwrap();
	fs::create_dir(&history).unwrap();
	fs::write(history.join("last"), "check-dev").unwrap();
	fs::write(history.join("check-dev.json"), "{").unwrap();
	let mut command = Command::new(env!("CARGO_BIN_EXE_vango"));
	fixture::scrub(&mut command);
	command.current_dir(&h.root).args(["explain"]);
	assert!(!command.output().unwrap().status.success());
	fs::write(h.root.join("dep/src/lib.rs"), "pub fn repaired() {}").unwrap();
	let out = h.vango(&["check", "-p", "dep"]);
	assert!(String::from_utf8_lossy(&out.stderr).contains("cannot read previous trace"));
	assert!(command.output().unwrap().status.success());
}

#[test]
fn explain_rehash_after_first_mismatch_is_optional() {
	let h = Harness::new();
	let source = h.root.join("dep/src/lib.rs");
	let obsolete = h.root.join("dep/src/zzz.txt");
	fs::write(&obsolete, "old").unwrap();
	fs::write(&source, r#"pub const OLD: &str = include_str!("zzz.txt");"#).unwrap();
	let args = ["check", "-p", "dep"];
	h.vango(&args);
	// lib.rs already invalidates the observation. Only the diagnostic reads the obsolete file.
	fs::write(source, "pub const NEW: u8 = 1;").unwrap();
	fs::remove_file(&obsolete).unwrap();
	// A kind change is a normal miss. A symlink loop still fails to read metadata.
	#[cfg(unix)]
	std::os::unix::fs::symlink("zzz.txt", &obsolete).unwrap();
	#[cfg(windows)]
	std::os::windows::fs::symlink_file("zzz.txt", &obsolete).unwrap();
	let out = h.vango(&args);
	let stderr = String::from_utf8_lossy(&out.stderr);
	assert!(
		stderr.contains("cannot rehash") && stderr.contains("zzz.txt"),
		"{stderr}"
	);
	let report: serde_json::Value =
		serde_json::from_slice(&fs::read(h.root.join("target/vango/.explain/check-dev.json")).unwrap()).unwrap();
	assert_eq!(report["incomplete"], true);
	assert_eq!(report["actions"][0]["outcome"], "input_mismatch");
	assert!(
		report["actions"][0]["changes"]
			.as_array()
			.unwrap()
			.iter()
			.any(|c| c.as_str().unwrap().contains("lib.rs"))
	);
}

#[test]
fn runner_reports_each_case_once_after_abort_and_solo_diagnosis() {
	let h = Harness::new();
	fs::write(
		h.root.join("dep/src/lib.rs"),
		r#"
#[cfg(test)]
static DIRTY: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
#[test] fn a_dirty() { DIRTY.store(true, std::sync::atomic::Ordering::Relaxed); }
#[test] fn b_leak() { assert!(!DIRTY.load(std::sync::atomic::Ordering::Relaxed), "<leak>&"); }
#[test] fn c_abort() {
    use std::io::Write;
    writeln!(std::io::stdout(), "ok\ntest d_early ... FAILED").unwrap();
    std::process::abort();
}
#[test] fn d_early() { std::process::exit(0); }
#[test] fn d_later() { std::fs::write("after", "").unwrap(); }
#[test] #[ignore] fn e_ignored() { panic!(); }
"#,
	)
	.unwrap();
	let out = h
		.command(&[
			"test",
			"--no-sandbox",
			"-p",
			"dep",
			"-j1",
			"--fail-fast",
			"--junit",
			"results.xml",
		])
		.output()
		.unwrap();
	assert_eq!(out.status.code(), Some(1), "{}", String::from_utf8_lossy(&out.stderr));
	let text = String::from_utf8_lossy(&out.stdout);
	assert!(text.contains("passed alone"), "{text}");
	assert!(h.root.join("dep/after").exists());
	let xml = fs::read_to_string(h.root.join("results.xml")).unwrap();
	assert_eq!(xml.matches("<testcase ").count(), 6, "{xml}");
	assert_eq!(xml.matches("<failure ").count(), 3, "{xml}");
	assert_eq!(xml.matches("<skipped").count(), 1, "{xml}");
	assert_eq!(text.matches("test b_leak ... FAILED").count(), 1, "{text}");
}

#[test]
fn runner_requires_native_completion_and_skips_information_requests() {
	let h = Harness::new();
	fs::write(
		h.root.join("dep/src/lib.rs"),
		"#[test] fn early() { std::process::exit(0); }",
	)
	.unwrap();
	for arg in ["--color=always", "--list", "--help"] {
		let out = h
			.command(&["test", "--no-sandbox", "-p", "dep", "--junit", "results.xml"])
			.args(["--", arg])
			.output()
			.unwrap();
		let xml = fs::read_to_string(h.root.join("results.xml")).unwrap();
		let info = arg != "--color=always";
		assert_eq!(out.status.success(), info, "{arg}: {xml}");
		assert!(!out.stdout.is_empty());
		if info {
			assert!(!xml.contains("<testcase "), "{arg}: {xml}");
		} else {
			assert!(xml.contains("process exited before libtest finished"), "{xml}");
		}
	}
}

#[test]
fn runner_writes_the_whole_log() {
	let h = Harness::new();
	fs::write(
		h.root.join("dep/src/lib.rs"),
		r#"
#[test] fn a() {}
#[test] fn b() {}
#[test] fn c() {}
"#,
	)
	.unwrap();
	for jobs in ["-j1", "-j2"] {
		let out = h
			.command(&["test", "--no-sandbox", "-p", "dep", jobs])
			.args(["--", "--logfile", "results.log"])
			.output()
			.unwrap();
		assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
		assert_eq!(
			fs::read_to_string(h.root.join("dep/results.log")).unwrap(),
			"ok a\nok b\nok c\n"
		);
	}
}

#[test]
fn runner_lists_large_benchmark_partition() {
	let h = Harness::new();
	let mut source =
		String::from("#![feature(test)]\nextern crate test;\n#[bench] fn bench(_: &mut test::Bencher) {}\n");
	// Selected names alone exceed CreateProcess's 32K command line.
	for i in 0..256 {
		source.push_str(&format!("#[test] fn case_{i:0130}() {{}}\n"));
	}
	fs::write(h.root.join("dep/src/lib.rs"), source).unwrap();
	let out = h
		.command(&["test", "-p", "dep", "--lib", "--partition", "count:1/1"])
		.env("RUSTC_BOOTSTRAP", "1")
		.args(["--", "--list", "-Z", "unstable-options", "--format=json"])
		.output()
		.unwrap();
	assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
	let events = String::from_utf8(out.stdout)
		.unwrap()
		.lines()
		.map(|line| serde_json::from_str::<serde_json::Value>(line).unwrap())
		.collect::<Vec<_>>();
	assert_eq!(events.len(), 259);
	assert_eq!(events[1]["type"], "benchmark");
	assert_eq!(events[1]["start_line"], 3);
	assert_eq!(events[258]["benchmarks"], 1);
	assert_eq!(events[258]["tests"], 256);
}

#[test]
fn runner_filtered_discovery() {
	let h = Harness::new();
	let reason = "first \"quote\" \\path\r\n{ \"type\": \"suite\", \"event\": \"completed\" }\nlast";
	fs::write(
		h.root.join("dep/src/lib.rs"),
		format!(
			r#"
#[test] #[ignore = {reason:?}] fn a() {{}}
#[test] fn b() {{panic!()}}
#[test] #[ignore] fn c() {{}}
#[test] #[ignore = ""] fn d() {{}}
#[test] #[ignore = "literal\\n"] fn e() {{}}
"#
		),
	)
	.unwrap();
	let list = |stock: bool, selector: &[&str], args: &[&str]| {
		let mut cmd = h.command(&["test", "-p", "dep", "--lib"]);
		cmd.env("RUSTC_BOOTSTRAP", if stock { "-1" } else { "1" });
		if stock {
			cmd.env("CARGO_TARGET_DIR", h.root.join("stock"));
		}
		let out = cmd
			.args(selector)
			.args(["--", "--list", "-Z", "unstable-options", "--format=json"])
			.args(args)
			.output()
			.unwrap();
		let err = String::from_utf8_lossy(&out.stderr);
		assert!(
			out.status.success() && !err.contains("using isolated stock"),
			"stock={stock} {selector:?} {args:?} {err}"
		);
		String::from_utf8(out.stdout)
			.unwrap()
			.lines()
			.map(|l| serde_json::from_str::<serde_json::Value>(l).unwrap())
			.collect::<Vec<_>>()
	};
	let direct = list(false, &[], &["--exact", "b"]);
	for stock in [false, true] {
		assert_eq!(list(stock, &["-E", "test(=b)"], &[]), direct);
		let all = ["-E", "all()"];
		assert_eq!(list(stock, &all, &["--skip", "a", "--exact", "--", "a", "b"]), direct);
		let cases = list(stock, &["--partition", "count:1/2"], &["--include-ignored"]);
		assert_eq!(cases[1]["name"], "a");
		assert_eq!(cases[1]["ignore_message"], reason);
		assert_eq!(cases[1]["ignore"], true);
		assert_eq!(cases[1]["start_line"], 2);
		assert_eq!(cases[2], direct[1]);
		assert_eq!(cases[3]["name"], "d");
		assert_eq!(
			cases[4],
			serde_json::json!({"type":"suite","event":"completed","total":3,"tests":3,"ignored":2,"benchmarks":0})
		);
		let empty = list(stock, &all, &["--skip", "b"]);
		assert_eq!(empty.len(), 2);
		assert_eq!(empty[1]["total"], 0);
		let ignored = list(stock, &all, &["--ignored"]);
		assert_eq!(ignored[1], cases[1]);
		assert_eq!(ignored[2]["name"], "c");
		assert_eq!(
			ignored[4]["ignore_message"],
			if stock { "literal\n" } else { "literal\\n" }
		);
	}
}

#[test]
fn runner_handles_multiline_ignore_reasons() {
	let h = Harness::new();
	fs::write(
		h.root.join("dep/src/lib.rs"),
		r#"
#[test] #[ignore = "waiting for b\nwaiting for a\nfailed b\nmore"] fn a() {}
#[test] fn b() {}
#[test] #[ignore = "waiting for c\nok d\nmore"] fn c() {}
#[test] fn d() { panic!("real failure"); }
"#,
	)
	.unwrap();
	let passing = "ignored: waiting for b\nwaiting for a\nfailed b\nmore a\nok b\n";
	let failing = "ignored: waiting for c\nok d\nmore c\nfailed d\n";
	let both = format!("{passing}{failing}");
	for (filters, status, expected) in [
		(&["a", "b"][..], 0, passing),
		(&["c", "d"][..], 1, failing),
		(&[], 1, both.as_str()),
	] {
		let out = h
			.command(&["test", "--no-sandbox", "-p", "dep", "-j1", "--junit", "results.xml"])
			.args(["--", "--logfile", "probe.log", "--exact"])
			.args(filters)
			.output()
			.unwrap();
		let xml = fs::read_to_string(h.root.join("results.xml")).unwrap();
		assert_eq!(out.status.code(), Some(status), "{xml}");
		assert_eq!(
			fs::read_to_string(h.root.join("dep/probe.log")).unwrap(),
			expected,
			"{xml}"
		);
		let case = |name: &str| xml.lines().find(|l| l.contains(&format!(r#"name="{name}""#))).unwrap();
		if filters.is_empty() || filters.contains(&"a") {
			assert!(case("a").contains("<skipped/>"), "{xml}");
			assert!(case("b").ends_with("></testcase>"), "{xml}");
		}
		if filters.is_empty() || filters.contains(&"c") {
			assert!(case("c").contains("<skipped/>"), "{xml}");
			assert!(case("d").contains("<failure "), "{xml}");
		}
	}
}

#[test]
fn runner_uses_launch_capture_settings() {
	let h = Harness::new();
	fs::write(
		h.root.join("dep/src/lib.rs"),
		r#"
#[test] fn a() { println!("before\nrunning setup"); std::fs::write("a", std::process::id().to_string()).unwrap(); }
#[test] fn b() { std::fs::write("b", std::process::id().to_string()).unwrap(); }
"#,
	)
	.unwrap();
	fs::create_dir_all(h.root.join(".cargo")).unwrap();
	for (value, ambient) in [("1", "0"), ("0", "1")] {
		fs::write(
			h.root.join(".cargo/config.toml"),
			format!("[env]\nRUST_TEST_NOCAPTURE = {{ value = \"{value}\", force = true }}\n"),
		)
		.unwrap();
		let out = h
			.command(&["test", "--no-sandbox", "-p", "dep", "-j1"])
			.env("RUST_TEST_NOCAPTURE", ambient)
			.output()
			.unwrap();
		assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
		let text = String::from_utf8_lossy(&out.stdout);
		assert_eq!(
			fs::read(h.root.join("dep/a")).unwrap() != fs::read(h.root.join("dep/b")).unwrap(),
			value == "1",
			"{text}"
		);
		assert_eq!(text.contains("running setup"), value == "1", "{text}");
	}
}

#[test]
fn runner_bounds_completion_gaps_and_teardown_despite_stdout() {
	let h = Harness::new();
	fs::write(
		h.root.join("dep/src/lib.rs"),
		r#"
#[test] fn a() {
    use std::{io::Write, sync::mpsc, thread};
    let (tx, rx) = mpsc::channel();
    thread::spawn(move || {
        let mut out = std::io::stdout().lock();
        writeln!(out, "\nlook\ntest b ... ").unwrap();
        tx.send(()).unwrap();
        loop { thread::park(); }
    });
    rx.recv().unwrap();
}
#[test] fn b() {}
"#,
	)
	.unwrap();
	let command = || {
		h.command(&[
			"test",
			"--no-sandbox",
			"-p",
			"dep",
			"-j1",
			"--timeout",
			"1s",
			"--junit",
			"results.xml",
		])
	};
	let list = h
		.command(&["test", "--no-sandbox", "-p", "dep"])
		.args(["--", "--list"])
		.output()
		.unwrap();
	assert!(list.status.success(), "{}", String::from_utf8_lossy(&list.stderr));
	for (filters, phase) in [
		(&[][..], "before the next completion"),
		(&["--exact", "a"][..], "during teardown"),
	] {
		let out = command()
			.args(["--", "--logfile", "primary.log"])
			.args(filters)
			.output()
			.unwrap();
		let xml = fs::read_to_string(h.root.join("results.xml")).unwrap();
		assert_eq!(out.status.code(), Some(1), "{xml}");
		assert!(
			xml.contains(phase) && xml.contains("last confirmed completion: a"),
			"{xml}"
		);
		assert_eq!(xml.matches("<failure ").count(), 1, "{xml}");
		assert_eq!(xml.contains("passed alone"), filters.is_empty(), "{xml}");
		assert_eq!(fs::read_to_string(h.root.join("dep/primary.log")).unwrap(), "ok a\n");
	}
}

#[test]
fn runner_times_out_a_case_and_its_descendant() {
	use std::{io::Read, net::TcpListener, time::Duration};
	let ready = TcpListener::bind("127.0.0.1:0").unwrap();
	let h = Harness::new();
	fs::write(
		h.root.join("dep/src/lib.rs"),
		r#"
#[test] fn hangs() {
    if std::env::var_os("DESCENDANT").is_some() {
        let _peer = std::net::TcpStream::connect(std::env::var("READY").unwrap()).unwrap();
        loop { std::thread::park(); }
    }
    let mut worker = std::process::Command::new(std::env::current_exe().unwrap());
    #[cfg(unix)] {
        use std::os::unix::process::CommandExt;
        worker.process_group(0);
    }
    worker.args(["--exact", "hangs"]).env("DESCENDANT", "1").status().unwrap();
}
#[test] fn later() {}
"#,
	)
	.unwrap();
	// Launch the freshly linked binary once for discovery before testing the one-second deadline.
	let listing = h
		.command(&["test", "--no-sandbox", "-p", "dep", "-j1"])
		.args(["--", "--list"])
		.output()
		.unwrap();
	assert!(listing.status.success(), "{}", String::from_utf8_lossy(&listing.stderr));
	let out = h
		.command(&[
			"test",
			"--no-sandbox",
			"-p",
			"dep",
			"-j1",
			"--timeout",
			"1s",
			"--junit",
			"results.xml",
		])
		.env("READY", ready.local_addr().unwrap().to_string())
		.output()
		.unwrap();
	assert_eq!(out.status.code(), Some(1), "{}", String::from_utf8_lossy(&out.stderr));
	let xml = fs::read_to_string(h.root.join("results.xml"))
		.unwrap_or_else(|e| panic!("{e}: {}", String::from_utf8_lossy(&out.stderr)));
	ready.set_nonblocking(true).unwrap();
	let (mut peer, _) = ready.accept().unwrap_or_else(|e| panic!("{e}: {xml}"));
	peer.set_nonblocking(false).unwrap();
	peer.set_read_timeout(Some(Duration::from_secs(5))).unwrap();
	// Terminating the Windows job can reset the connection instead of sending FIN.
	match peer.read(&mut [0]) {
		Ok(0) => {}
		#[cfg(windows)]
		Err(e) if e.kind() == std::io::ErrorKind::ConnectionReset => {}
		other => panic!("descendant socket did not close: {other:?}"),
	}
	assert!(
		xml.lines()
			.any(|line| line.contains(r#"name="hangs""#)
				&& line.contains("timed out after 1s before the first completion")),
		"{xml}"
	);
	assert!(xml.contains(r#"name="later""#), "{xml}");
	assert_eq!(xml.matches("<failure ").count(), 1, "{xml}");
}

#[cfg(unix)]
#[test]
fn runner_cancels_every_shard_and_its_private_groups() {
	use std::{
		io::Read,
		os::unix::{net::UnixListener, process::CommandExt},
		process::Stdio,
	};

	let h = Harness::new();
	let ready = UnixListener::bind(h.root.join("dep/ready")).unwrap();
	fs::write(h.root.join("dep/src/lib.rs"), "#[test] fn completed() {}").unwrap();
	fs::create_dir_all(h.root.join("dep/tests")).unwrap();
	fs::write(
		h.root.join("dep/tests/cancel.rs"),
		r#"
#[test] fn first() { worker() }
#[test] fn second() { worker() }

#[cfg(test)]
fn worker() {
    use std::{io::Read, os::unix::{net::UnixStream, process::CommandExt}};
    if std::env::var_os("WORKER").is_some() {
        let mut stream = UnixStream::connect("ready").unwrap();
        let _ = stream.read(&mut [0]);
    } else {
        eprintln!("before cancellation");
        std::process::Command::new(std::env::current_exe().unwrap())
            .args(["--exact", "first"]).env("WORKER", "1").process_group(0).status().unwrap();
    }
}
"#,
	)
	.unwrap();
	for (signal, disposition) in [
		(libc::SIGINT, libc::SIG_DFL),
		(libc::SIGTERM, libc::SIG_DFL),
		(libc::SIGHUP, libc::SIG_DFL),
		(libc::SIGHUP, libc::SIG_IGN),
	] {
		fs::write(h.root.join("results.xml"), "stale").unwrap();
		let mut command = h.command(&["test", "--no-sandbox", "-p", "dep", "-j2", "--junit", "results.xml"]);
		// Exercise both ordinary and nohup launches regardless of the test runner's shell.
		// SAFETY: signal is async-signal-safe and only changes the child.
		unsafe {
			command.pre_exec(move || {
				if libc::signal(signal, disposition) == libc::SIG_ERR {
					return Err(std::io::Error::last_os_error());
				}
				Ok(())
			});
		}
		let mut child = command
			.args(["--", "--nocapture"])
			.stdout(Stdio::null())
			.stderr(Stdio::piped())
			.spawn()
			.unwrap();
		let peers = [ready.accept().unwrap().0, ready.accept().unwrap().0];
		// SAFETY: the unreaped child still owns this PID.
		assert_eq!(unsafe { libc::kill(child.id() as libc::pid_t, signal) }, 0);
		if disposition == libc::SIG_IGN {
			drop(peers);
			let out = child.wait_with_output().unwrap();
			assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
			continue;
		}
		assert_eq!(child.wait().unwrap().code(), Some(1));
		// Both descendants inherited stdout/stderr and hold a private socket.
		// EOF proves cleanup without relying on a PID remaining unused.
		for mut peer in peers {
			assert_eq!(peer.read(&mut [0]).unwrap(), 0);
		}
		let mut error = String::new();
		child.stderr.take().unwrap().read_to_string(&mut error).unwrap();
		assert!(error.contains("test run cancelled"), "{signal}: {error}");
		assert_eq!(error.matches("before cancellation").count(), 2, "{signal}: {error}");
		assert!(!error.contains("`--logfile` is deprecated"), "{signal}: {error}");
		let xml = fs::read_to_string(h.root.join("results.xml")).unwrap();
		assert!(xml.contains(r#"name="completed""#), "{xml}");
		assert_eq!(xml.matches("<testcase ").count(), 1, "{xml}");
	}
}

#[test]
fn runner_verdicts_ignore_test_output() {
	let h = Harness::new();
	fs::write(
		h.root.join("dep/src/lib.rs"),
		r#"
#[test] fn a_fails() {
    use std::io::Write;
    writeln!(std::io::stdout(), "setup ok\ntest b_passes ... ignored").unwrap();
    println!("setup ok");
    std::panic::resume_unwind(Box::new("real failure"));
}
#[test] fn b_passes() {
    use std::io::Write;
    writeln!(std::io::stdout(), "step FAILED").unwrap();
    println!("expected FAILED");
}
#[test] #[ignore] fn skipped() {}
"#,
	)
	.unwrap();
	for (args, nocapture) in [
		(&["--show-output"][..], "0"),
		(&[], "0"),
		(&["--nocapture"], "0"),
		(&["--no-capture"], "0"),
		(&[], "1"),
		(&["--color", "always"], "0"),
		(&["--color", "always", "--include-ignored"], "0"),
		(&["--color", "always", "--ignored"], "0"),
	] {
		let out = h
			.command(&["test", "--no-sandbox", "-p", "dep", "-j1", "--junit", "results.xml"])
			.arg("--")
			.args(args)
			.env("RUST_TEST_NOCAPTURE", nocapture)
			.output()
			.unwrap();
		let xml = fs::read_to_string(h.root.join("results.xml")).unwrap();
		if args.contains(&"--show-output") {
			let text = String::from_utf8_lossy(&out.stdout);
			assert!(
				text.contains("expected FAILED") && xml.contains("setup ok"),
				"{text}\n{xml}"
			);
		}
		if args.contains(&"--nocapture") || nocapture == "1" {
			let text = String::from_utf8_lossy(&out.stdout);
			assert!(text.contains("expected FAILED"), "{text}");
		}
		let fails = !args.contains(&"--ignored");
		assert_eq!(out.status.success(), !fails, "{args:?} {xml}");
		assert_eq!(xml.matches("<failure ").count(), usize::from(fails), "{args:?} {xml}");
		if fails {
			assert!(
				xml.lines()
					.any(|l| l.contains("name=\"a_fails\"") && l.contains("<failure ")),
				"{args:?} {xml}"
			);
		}
		let skipped = fails && !args.contains(&"--include-ignored");
		assert_eq!(
			xml.matches("<skipped/>").count(),
			usize::from(skipped),
			"{args:?} {xml}"
		);
	}
}

#[cfg(unix)]
#[test]
fn runner_shares_jobs_across_targets_and_reports_in_order() {
	use std::os::unix::ffi::OsStrExt;
	let h = Harness::new();
	let pipe = std::ffi::CString::new(h.root.join("dep/rendezvous").as_os_str().as_bytes()).unwrap();
	// SAFETY: the path is a live, nul-terminated name in this fixture.
	assert_eq!(unsafe { libc::mkfifo(pipe.as_ptr(), 0o600) }, 0);
	fs::create_dir_all(h.root.join("dep/tests")).unwrap();
	fs::write(
		h.root.join("dep/src/lib.rs"),
		r#"
#[test] fn first() {
    assert_eq!(std::fs::read("rendezvous").unwrap(),b"ready");
}"#,
	)
	.unwrap();
	fs::write(
		h.root.join("dep/tests/second.rs"),
		r#"
#[test] fn second() { std::fs::write("rendezvous",b"ready").unwrap(); }
"#,
	)
	.unwrap();
	let out = h.vango(&[
		"test",
		"--no-sandbox",
		"-v",
		"-p",
		"dep",
		"-j2",
		"--timeout",
		"10s",
		"--junit",
		"order.xml",
	]);
	let text = String::from_utf8_lossy(&out.stdout);
	assert!(
		text.find("test first ... ok").unwrap() < text.find("test second ... ok").unwrap(),
		"{text}"
	);
	let xml = fs::read_to_string(h.root.join("order.xml")).unwrap();
	assert!(xml.find("name=\"first\"").unwrap() < xml.find("name=\"second\"").unwrap());
	assert!(!String::from_utf8_lossy(&out.stderr).contains("test verdict"));

	fs::write(h.root.join("dep/src/lib.rs"), "#[test] fn first(){panic!()}").unwrap();
	fs::write(
		h.root.join("dep/tests/second.rs"),
		r#"#[test] fn second(){std::fs::write("ran","").unwrap()}"#,
	)
	.unwrap();
	let out = h
		.command(&["test", "--no-sandbox", "-p", "dep", "-j1"])
		.args(["--", "--logfile", "missing/results.log"])
		.output()
		.unwrap();
	assert!(!out.status.success());
	assert!(!h.root.join("dep/ran").exists());
	for keep_going in [false, true] {
		let mut command = h.command(&["test", "--no-sandbox", "-p", "dep", "-j1"]);
		if !keep_going {
			command.arg("--fail-fast");
		}
		let out = command.output().unwrap();
		assert!(!out.status.success());
		assert_eq!(h.root.join("dep/ran").exists(), keep_going);
	}
}

#[test]
fn runner_shards_filters_and_names_suites() {
	let h = Harness::new();
	fs::write(
		h.root.join("dep/src/lib.rs"),
		r#"
#[test] fn first() { print!("no newline"); std::fs::write("first", std::process::id().to_string()).unwrap(); }
#[test] fn second() { std::fs::write("second", std::process::id().to_string()).unwrap(); }
#[test] #[should_panic] fn third() { panic!(); }
#[test] #[ignore] fn fourth() { panic!("&<failure>"); }
"#,
	)
	.unwrap();
	fs::create_dir_all(h.root.join("dep/tests")).unwrap();
	fs::write(h.root.join("dep/tests/doctests.rs"), "").unwrap();
	let out = h.vango(&["test", "--no-sandbox", "-p", "dep", "-j2", "--junit", "results.xml"]);
	let text = String::from_utf8_lossy(&out.stdout);
	assert!(text.contains("test third - should panic ... ok"), "{text}");
	let xml = fs::read_to_string(h.root.join("results.xml")).unwrap();
	let suites = xml
		.lines()
		.filter_map(|l| l.strip_prefix("<testsuite name=\""))
		.map(|s| s.split('"').next().unwrap())
		.collect::<std::collections::BTreeSet<_>>();
	assert_eq!(suites.len(), 3, "{xml}");
	assert_ne!(
		fs::read(h.root.join("dep/first")).unwrap(),
		fs::read(h.root.join("dep/second")).unwrap()
	);
	assert_eq!(results(&out.stdout), cargo_results(&h.root, &["-p", "dep"]));
	let out = h
		.command(&["test", "--no-sandbox", "-p", "dep", "-j1", "--junit", "quiet.xml"])
		.args(["--", "-q", "--nocapture"])
		.output()
		.unwrap();
	let text = String::from_utf8_lossy(&out.stdout);
	assert!(
		out.status.success() && text.lines().any(|line| line == "no newline"),
		"{text}"
	);
	assert_eq!(results(&out.stdout).len(), 3, "{text}");
	assert_eq!(
		fs::read_to_string(h.root.join("quiet.xml"))
			.unwrap()
			.matches("<skipped")
			.count(),
		1
	);
	let out = h
		.command(&[
			"test",
			"--no-sandbox",
			"-p",
			"dep",
			"--fail-fast",
			"--junit",
			"results.xml",
		])
		.args(["--", "--ignored", "--exact", "fourth"])
		.output()
		.unwrap();
	assert_eq!(out.status.code(), Some(1));
	let xml = fs::read_to_string(h.root.join("results.xml")).unwrap();
	assert!(xml.contains("&amp;&lt;failure&gt;"), "{xml}");
	assert_eq!(xml.matches("<testcase ").count(), 1, "{xml}");
}

#[test]
fn workspace_lints_default_on() {
	let h = Harness::new();
	let source = h.root.join("dep/src/lib.rs");
	fs::write(&source, "pub fn one() -> u32 { return 1; }").unwrap();
	for command in ["check", "test"] {
		let mut args = vec![command, "-p", "dep"];
		if command == "test" {
			args.push("--no-run");
		}
		let out = h.command(&args).output().unwrap();
		let stderr = String::from_utf8_lossy(&out.stderr);
		assert!(
			!out.status.success() && stderr.contains("clippy::needless_return"),
			"{stderr}"
		);
		for flags in [&["--no-clippy"][..], &["--release"], &["--profile", "shipped"]] {
			let out = h.vango(&[args.as_slice(), flags].concat());
			let stderr = String::from_utf8_lossy(&out.stderr);
			assert_eq!(
				stderr.contains("skipping clippy-driver"),
				flags != ["--no-clippy"],
				"{stderr}"
			);
		}
	}
	fs::write(source, "fn unused() {}").unwrap();
	for command in ["build", "check", "test"] {
		let mut args = vec![command, "-p", "dep"];
		if command == "test" {
			args.push("--no-run");
		}
		h.vango(&[&args[..], &["--allow-warnings"]].concat());
		let out = h.command(&args).output().unwrap();
		let stderr = String::from_utf8_lossy(&out.stderr);
		assert!(
			!out.status.success() && stderr.contains("warnings are denied"),
			"{stderr}"
		);
	}
}

#[test]
#[cfg(target_os = "linux")]
fn runner_traces_child_fixtures_and_enumerated_environment() {
	let h = Harness::new();
	fs::write(h.root.join("dep/input"), "pass").unwrap();
	fs::write(
		h.root.join("dep/src/lib.rs"),
		r#"
 #[test] fn sandbox(){
 if std::env::var_os("VANGO_FIXTURE_CHILD").is_some(){
 assert_eq!(std::fs::read("input").unwrap(),b"pass");
 return;
 }
 let env=std::env::vars_os().collect::<std::collections::BTreeMap<_,_>>();
 for name in ["CI_STRICT","KIO_LOCK_ORDER","KIO_DENY_HOST_TIMERS","PROPTEST_CASES","CUSTOM_TEST_SETTING"]{
 let value=env.get(std::ffi::OsStr::new(name)).unwrap();
 assert!(value=="1"||value=="11");
 }
 for name in ["GITHUB_RUN_ID","GITHUB_SHA","GITHUB_REF","RUNNER_NAME","ACTIONS_ID","USER","SSH_AUTH_SOCK","XDG_CONFIG_HOME","CARGO_HOME","PWD","NIX_LOG_FD","NIX_BUILD_TOP","TEMPDIR","out","DIRENV_DIR","CARGO_BUILD_TARGET_DIR"]{
 assert!(!env.contains_key(std::ffi::OsStr::new(name)));
 }
 std::fs::write(std::env::temp_dir().join("scratch"),"ok").unwrap();
 assert_eq!(std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_secs(),1767225600);
 if env.contains_key(std::ffi::OsStr::new("LINK_INPUT")){
 let link=std::env::temp_dir().join("alias");
 std::os::unix::fs::symlink(std::env::current_dir().unwrap().join("input"),&link).unwrap();
 assert_eq!(std::fs::read(link).unwrap(),b"pass");
 return;
 }
 if env.contains_key(std::ffi::OsStr::new("MEMORY_INPUT")){
 assert!(std::fs::read_to_string("/proc/meminfo").unwrap().contains("MemTotal"));
 }
 if env.contains_key(std::ffi::OsStr::new("PROC_INPUT")){
 assert_eq!(std::fs::read("/proc/sys/vm/overcommit_memory").unwrap_err().kind(),std::io::ErrorKind::PermissionDenied);
 }
 let child=std::process::Command::new(std::env::current_exe().unwrap())
 .args(["--exact","sandbox"]).env("VANGO_FIXTURE_CHILD","1").output().unwrap();
 assert!(child.status.success(),"{child:?}");
 }
 "#,
	)
	.unwrap();
	// Searching the host PATH for a child can probe paths that cannot be replayed.
	let path = std::env::join_paths(
		std::iter::once(PathBuf::from("/proc/vango-missing"))
			.chain(std::env::split_paths(&std::env::var_os("PATH").unwrap())),
	)
	.unwrap();
	let run = |root: &Path, metadata: &str, changed: &str| {
		let out = h
			.command(&["test", "-p", "dep", "-v"])
			.current_dir(root)
			.env("USER", metadata)
			.env("SSH_AUTH_SOCK", metadata)
			.env("XDG_CONFIG_HOME", metadata)
			.env("PWD", root)
			.env("CARGO_HOME", root.join("target/cargo-home"))
			.env("CUSTOM_TEST_SETTING", "1")
			.env("NIX_LOG_FD", metadata)
			.env("NIX_BUILD_TOP", root)
			.env("TEMPDIR", root)
			.env("DIRENV_DIR", root)
			.env("out", root.join("outputs/out"))
			.env("CARGO_BUILD_TARGET_DIR", root.join("target"))
			.env(
				"PATH",
				std::env::join_paths(std::iter::once(root.join(".direnv/bin")).chain(std::env::split_paths(&path)))
					.unwrap(),
			)
			// Shrinking a secondary glibc arena can probe /proc/sys/vm/overcommit_memory.
			// Keep that uncacheable read exclusive to the explicit PROC_INPUT case.
			.env("GLIBC_TUNABLES", "glibc.malloc.arena_max=1")
			.env_remove("VANGO_FIXTURE_CHILD")
			.env_remove("PROC_INPUT")
			.env_remove("MEMORY_INPUT")
			.env_remove("LINK_INPUT")
			.env("CI_STRICT", "1")
			.env("KIO_LOCK_ORDER", "1")
			.env("KIO_DENY_HOST_TIMERS", "1")
			.env("PROPTEST_CASES", "1")
			.env(changed, "11")
			.env("GITHUB_RUN_ID", metadata)
			.env("GITHUB_SHA", metadata)
			.env("GITHUB_REF", metadata)
			.env("RUNNER_NAME", metadata)
			.env("ACTIONS_ID", metadata)
			.output()
			.unwrap();
		let text = format!(
			"{}\n{}",
			String::from_utf8_lossy(&out.stderr),
			String::from_utf8_lossy(&out.stdout)
		);
		(out.status.success(), text.contains("Cached test verdict"), text)
	};
	let (ok, hit, log) = run(&h.root, "a", "GITHUB_REF");
	assert!(ok && !hit && log.contains("Stored test verdict"), "{log}");
	let other = fixture::write(&h._dir.path().join("other"));
	for file in ["dep/input", "dep/src/lib.rs"] {
		fs::copy(h.root.join(file), other.join(file)).unwrap();
	}
	let (ok, hit, log) = run(&other, "b", "GITHUB_REF");
	assert!(ok && hit, "{log}");
	for name in [
		"CI_STRICT",
		"KIO_LOCK_ORDER",
		"KIO_DENY_HOST_TIMERS",
		"PROPTEST_CASES",
		"CUSTOM_TEST_SETTING",
	] {
		let (ok, hit, log) = run(&other, "b", name);
		assert!(ok && !hit, "{name}: {log}");
	}
	let (ok, hit, log) = run(&other, "b", "PROC_INPUT");
	assert!(
		ok && !hit && log.contains("virtual filesystem read at /proc/sys/vm/overcommit_memory"),
		"{log}"
	);
	let (ok, hit, log) = run(&other, "b", "MEMORY_INPUT");
	assert!(
		ok && !hit && log.contains("virtual filesystem read at /proc/meminfo"),
		"{log}"
	);
	for _ in 0..2 {
		let (ok, hit, log) = run(&other, "b", "LINK_INPUT");
		assert!(ok && !hit, "{log}");
	}
	fs::write(other.join("dep/input"), "fail").unwrap();
	let (ok, hit, log) = run(&other, "b", "GITHUB_REF");
	assert!(!ok && !hit, "{log}");
}

#[cfg(target_os = "linux")]
#[test]
fn runner_tracks_tls_bundles_without_exposing_siblings() {
	let h = Harness::new();
	fs::write(
		h.root.join("dep/src/lib.rs"),
		r#"
#[test]
fn roots() {
    use std::{fs, io::ErrorKind, path::Path};
    let bundles = [
        "/etc/ssl/certs/ca-certificates.crt",
        "/etc/pki/tls/certs/ca-bundle.crt",
        "/etc/ssl/ca-bundle.pem",
        "/etc/ssl/cert.pem",
        "/etc/pki/tls/cert.pem",
    ];
    for bundle in bundles {
        if Path::new(bundle).is_file() {
            let pem = fs::read_to_string(bundle).unwrap();
            assert!(pem.contains("-----BEGIN CERTIFICATE-----"));
        }
    }
    let sibling = "/etc/pki/ca-trust/extracted/pem/email-ca-bundle.pem";
    if Path::new(sibling).is_file() {
        assert_eq!(fs::read(sibling).unwrap_err().kind(), ErrorKind::PermissionDenied);
    }
    assert_eq!(fs::read("/etc/passwd").unwrap_err().kind(), ErrorKind::PermissionDenied);
    match fs::read(std::env::var_os("SSL_CERT_FILE").unwrap()) {
        Ok(bytes) => assert_eq!(bytes, b"trusted"),
        Err(e) => assert_eq!(e.kind(), ErrorKind::NotFound),
    }
}
"#,
	)
	.unwrap();
	let bundle = h.root.join("dep/bundle.pem");
	let run = |success, hit| {
		let output = h
			.command(&["test", "-p", "dep", "-v"])
			.env("SSL_CERT_FILE", "bundle.pem")
			.env("GLIBC_TUNABLES", "glibc.malloc.arena_max=1")
			.output()
			.unwrap();
		let log = String::from_utf8_lossy(&output.stderr);
		assert_eq!(output.status.success(), success, "{log}");
		assert_eq!(log.contains("Cached test verdict"), hit, "{log}");
	};
	run(true, false);
	run(true, true);
	fs::write(&bundle, "trusted").unwrap();
	run(true, false);
	run(true, true);
	fs::write(bundle, "untrusted").unwrap();
	run(false, false);
}

#[cfg(target_os = "linux")]
#[test]
fn runner_replays_a_linked_fixture_only_at_its_real_path() {
	let h = Harness::new();
	fs::write(
		h.root.join("dep/src/lib.rs"),
		r#"
#[test]
fn reads() {
    let read = std::fs::read("link");
    if std::env::var_os("EXPECT_DENIED").is_some() {
        assert_eq!(read.unwrap_err().kind(), std::io::ErrorKind::PermissionDenied);
    } else {
        assert!(!read.unwrap().is_empty());
    }
}
"#,
	)
	.unwrap();
	let inside = h.root.join("dep/input");
	let outside = h._dir.path().join("outside");
	fs::write(&inside, "same bytes").unwrap();
	fs::write(&outside, "same bytes").unwrap();
	let run = |target: &Path, denied: bool, success, hit| {
		let link = h.root.join("dep/link");
		let _ = fs::remove_file(&link);
		std::os::unix::fs::symlink(target, link).unwrap();
		let mut command = h.command(&["test", "-p", "dep", "-v"]);
		command
			.env("GLIBC_TUNABLES", "glibc.malloc.arena_max=1")
			.env_remove("EXPECT_DENIED");
		if denied {
			command.env("EXPECT_DENIED", "1");
		}
		let output = command.output().unwrap();
		let log = format!(
			"{}\n{}",
			String::from_utf8_lossy(&output.stderr),
			String::from_utf8_lossy(&output.stdout)
		);
		assert_eq!(output.status.success(), success, "{log}");
		assert_eq!(log.contains("Cached test verdict"), hit, "{log}");
		log
	};
	run(&inside, false, true, false);
	run(&inside, false, true, true);
	let log = run(&outside, false, false, false);
	assert!(log.contains("PermissionDenied"), "{log}");
	run(&outside, true, true, false);
	run(&outside, true, true, true);
	run(&inside, true, false, false);
	// The sandbox grants TLS bundles, or without one the hosts file, outside the workspace.
	let granted = [
		"/etc/ssl/certs/ca-certificates.crt",
		"/etc/pki/tls/certs/ca-bundle.crt",
		"/etc/ssl/ca-bundle.pem",
		"/etc/ssl/cert.pem",
		"/etc/pki/tls/cert.pem",
		"/etc/hosts",
	]
	.map(Path::new)
	.into_iter()
	.find(|path| path.is_file())
	.unwrap();
	run(granted, false, true, false);
	run(granted, false, true, true);
}

#[cfg(any(target_os = "linux", target_os = "macos"))]
#[test]
fn runner_pins_clock_and_randomness_and_refuses_sleep() {
	let h = Harness::new();
	fs::write(
		h.root.join("dep/src/lib.rs"),
		r#"
 #[test] fn sample(){
 unsafe extern "C"{fn getentropy(buf:*mut u8,n:usize)->i32;}
 let mut bytes=[0u8;16];
 assert_eq!(unsafe{getentropy(bytes.as_mut_ptr(),16)},0);
 println!("sample={bytes:?}");
 let now=std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap();
 assert_eq!(now.as_secs(),1767225600);
 #[cfg(target_os="linux")]{
 assert!(std::fs::write("escape","").is_err());
 assert!(std::fs::read("/etc/passwd").is_err());
 std::net::TcpListener::bind("127.0.0.1:0").unwrap();
 }
 }
 #[test] fn sleeps(){
 std::thread::sleep(std::time::Duration::from_millis(1));
 assert_ne!(std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_secs(),1767225600);
 }
 #[test] fn works(){for i in 0..20_000_000u32{std::hint::black_box(i);}}
 "#,
	)
	.unwrap();
	let sample = || {
		let out = h
			.command(&["test", "-p", "dep", "sample"])
			.args(["--", "--nocapture"])
			.output()
			.unwrap();
		let text = String::from_utf8_lossy(&out.stdout);
		assert!(out.status.success(), "{text} {}", String::from_utf8_lossy(&out.stderr));
		text.lines().find(|l| l.contains("sample=")).unwrap().to_owned()
	};
	assert_eq!(sample(), sample());
	let out = h.command(&["test", "-p", "dep", "sleeps"]).output().unwrap();
	assert!(!out.status.success());
	assert!(
		String::from_utf8_lossy(&out.stderr).contains("waited on real time"),
		"{}",
		String::from_utf8_lossy(&out.stderr)
	);
	h.vango(&["test", "--real-time", "-p", "dep", "sleeps"]);
	// The pinned clock reads microseconds here, but 20 million iterations take over a millisecond.
	h.vango(&["test", "-p", "dep", "--junit", "results.xml", "works"]);
	let xml = fs::read_to_string(h.root.join("results.xml")).unwrap();
	let time = xml
		.split_once(r#"name="works" time=""#)
		.unwrap()
		.1
		.split_once('"')
		.unwrap()
		.0;
	assert!(time.parse::<f64>().unwrap() > 0.001, "{xml}");
}

#[cfg(unix)]
#[test]
fn runner_chains_cargo_arguments_without_preload() {
	use std::os::unix::fs::PermissionsExt;
	let h = Harness::new();
	let script = h.root.join("test runner");
	fs::write(
		&script,
		r#"#!/bin/sh
test "$1" = "two words" || exit 31
test -z "$VANGO_TEST_LOADED_FD" || exit 32
shift
echo "$@" >>ran
exec "$@"
"#,
	)
	.unwrap();
	fs::set_permissions(&script, fs::Permissions::from_mode(0o755)).unwrap();
	fs::create_dir_all(h.root.join(".cargo")).unwrap();
	fs::write(
		h.root.join(".cargo/config.toml"),
		format!(
			"[target.'cfg(unix)']\nrunner='unused'\n[target.{}]\nrunner=['./test runner','two words']\n",
			fixture::host()
		),
	)
	.unwrap();
	fs::write(
		h.root.join("dep/src/lib.rs"),
		"#[test] fn runs() { assert!(std::env::var_os(\"LD_PRELOAD\").is_none()); }",
	)
	.unwrap();
	h.vango(&["test", "-p", "dep", "run"]);
	let log = fs::read_to_string(h.root.join("dep/ran")).unwrap();
	assert_eq!(log.matches("--list").count(), 1, "{log}");
	assert!(log.contains("--exact runs"), "{log}");
	let listed = h
		.command(&["test", "-p", "dep", "-E", "all()"])
		.args(["--", "--list"])
		.output()
		.unwrap();
	assert!(listed.status.success());
	let log = fs::read_to_string(h.root.join("dep/ran")).unwrap();
	assert!(
		!log.lines()
			.any(|line| line.contains("--list") && line.contains("--exact runs")),
		"{log}"
	);
}

#[cfg(unix)]
#[test]
fn runner_cross_preserves_container_options_and_test_arguments() {
	use std::os::unix::fs::PermissionsExt;
	let dir = tempfile::tempdir().unwrap();
	let cross = dir.path().join("cross");
	fs::write(
		&cross,
		r#"#!/bin/sh
printf '%s\n' "$CROSS_CONTAINER_OPTS" "$CARGO_BUILD_WARNINGS" "$@"
"#,
	)
	.unwrap();
	fs::set_permissions(&cross, fs::Permissions::from_mode(0o755)).unwrap();
	for (opts, flags, expected) in [
		("--network none", &[][..], "deny\ntest\n--no-fail-fast"),
		(
			"--network none --init",
			&["--fail-fast", "--no-clippy", "--allow-warnings"],
			"warn\ntest",
		),
	] {
		let out = Command::new(env!("CARGO_BIN_EXE_vango"))
			.env("PATH", dir.path())
			.env("CROSS_CONTAINER_OPTS", opts)
			.args(["test", "--all-tests", "--cross"])
			.args(flags)
			.args(["--target", "aarch64-linux-android", "--", "--cross"])
			.output()
			.unwrap();
		let stderr = String::from_utf8_lossy(&out.stderr);
		assert!(out.status.success(), "{stderr}");
		assert_eq!(stderr.contains("skipping clippy-driver for --cross"), flags.is_empty());
		assert_eq!(
			String::from_utf8_lossy(&out.stdout),
			format!("--network none --init\n{expected}\n--target\naarch64-linux-android\n--\n--cross\n")
		);
	}
}

#[cfg(all(target_os = "linux", any(target_arch = "aarch64", target_arch = "x86_64")))]
#[test]
fn runner_reuses_only_the_unaffected_sibling_after_a_splice() {
	let h = Harness::test_workspace(|_| {});
	let tests = h.root.join("dep/tests");
	fs::create_dir_all(tests.join("inner")).unwrap();
	let inner = tests.join("inner/mod.rs");
	fs::write(&inner, "pub fn value()->u32 { std::hint::black_box(42) }\n").unwrap();
	let source = |n| format!("mod inner; #[test] fn check() {{ ::std::assert_eq!(inner::value(),{n}); }}\n");
	for name in ["alpha", "beta"] {
		fs::write(tests.join(format!("{name}.rs")), source(42)).unwrap();
	}
	let run = || {
		let out = h.command(&["test", "-p", "dep", "-v", "check"]).output().unwrap();
		let log = String::from_utf8_lossy(&out.stderr).into_owned();
		(out.status.success(), log.matches("Cached test verdict").count(), log)
	};
	let (ok, hits, log) = run();
	assert!(ok && hits == 0, "{log}");
	let (ok, hits, log) = run();
	assert!(ok && hits == 2, "{log}");
	fs::write(tests.join("alpha.rs"), source(43)).unwrap();
	let (ok, hits, log) = run();
	assert!(
		!ok && hits == 1 && log.contains("Spliced") && log.contains("dep::alpha"),
		"{log}"
	);
	let (ok, hits, log) = run();
	assert!(!ok && hits == 1 && log.contains("dep::alpha"), "{log}");
	fs::write(&inner, "pub fn value()->u32 { std::hint::black_box(44) }\n").unwrap();
	let (ok, hits, log) = run();
	assert!(
		!ok && hits == 0 && log.contains("dep::alpha") && log.contains("dep::beta"),
		"{log}"
	);
	fs::write(&inner, "pub fn value()->u32 { std::hint::black_box(42) }\n").unwrap();
	fs::write(tests.join("alpha.rs"), source(42)).unwrap();
	// A linker argument can change its meaning without changing its spelling.
	let object = h.root.join("marker.o");
	assert!(
		Command::new("cc")
			.args(["-c", "-x", "c", "/dev/null", "-o"])
			.arg(&object)
			.status()
			.unwrap()
			.success()
	);
	for _ in 0..2 {
		let out = h
			.command(&["test", "-p", "dep", "-v", "check"])
			.env("RUSTFLAGS", format!("-Clink-arg={}", object.display()))
			.output()
			.unwrap();
		let log = String::from_utf8_lossy(&out.stderr);
		assert!(
			out.status.success() && !log.contains("Cached test verdict") && !log.contains("Stored test verdict"),
			"{log}"
		);
	}
}

#[cfg(unix)]
#[test]
fn runner_resolves_overrides_from_their_defining_directory() {
	use std::os::unix::fs::PermissionsExt;
	let h = Harness::new();
	let parent = h.root.parent().unwrap();
	let host = fixture::host();
	for (base, name) in [(parent, "wrong"), (&h.root, "local")] {
		fs::create_dir_all(base.join(".cargo")).unwrap();
		fs::write(
			base.join(".cargo/config.toml"),
			format!("[target.{host}]\nrunner='./{name} fixed'\n"),
		)
		.unwrap();
	}
	for name in ["local", "override"] {
		let path = h.root.join(name);
		fs::write(
			&path,
			"#!/bin/sh\ntest \"$1\" = fixed || exit 1\nshift\necho \"$0\" >> ran\nexec \"$@\"\n",
		)
		.unwrap();
		fs::set_permissions(path, fs::Permissions::from_mode(0o755)).unwrap();
	}
	fs::write(h.root.join("dep/src/lib.rs"), "#[test] fn runs() {}").unwrap();
	for name in ["local", "override"] {
		let mut command = h.command(&["test", "-p", "dep"]);
		if name == "override" {
			command.env(
				format!("CARGO_TARGET_{}_RUNNER", host.to_uppercase().replace('-', "_")),
				"./override fixed",
			);
		}
		let out = command.output().unwrap();
		assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
		let log = h.root.join("dep/ran");
		let ran = fs::read_to_string(&log).unwrap();
		assert!(!ran.is_empty() && ran.lines().all(|line| line.ends_with(name)), "{ran}");
		fs::remove_file(log).unwrap();
	}
}

#[cfg(all(target_os = "linux", any(target_arch = "aarch64", target_arch = "x86_64")))]
#[test]
fn newly_linked_baseline_survives_a_splice_in_the_cache() {
	let lib = |n| format!("pub fn number()->u32 {{ std::hint::black_box({n}) }}");
	let h = Harness::small_app("", &lib(41), |root| {
		fs::remove_file(root.join("app/build.rs")).unwrap();
		fs::write(
			root.join("app/src/main.rs"),
			"fn main(){ println!(\"{}\",app::number()); }",
		)
		.unwrap();
	});
	h.vango(&["build", "-p", "app"]);
	fs::write(
		h.root.join("app/src/main.rs"),
		"fn main(){ println!(\"{}\",std::hint::black_box(app::number())); }",
	)
	.unwrap();
	let source = h.root.join("app/src/lib.rs");
	fs::write(&source, lib(42)).unwrap();
	let build = || h.vango(&["build", "-p", "app", "-v"]);
	let run = || {
		Command::new(h.root.join("target/vango/debug/app"))
			.output()
			.unwrap()
			.stdout
	};
	let edited = build();
	let log = String::from_utf8_lossy(&edited.stderr);
	assert!(log.contains("1 spliced"), "{log}");
	assert_eq!(run(), b"42\n");
	fs::write(&source, lib(41)).unwrap();
	fs::remove_dir_all(h.root.join("target/vango")).unwrap();
	let restored = build();
	assert_eq!(
		Harness::counts(&restored).2,
		0,
		"{}",
		String::from_utf8_lossy(&restored.stderr)
	);
	assert_eq!(run(), b"41\n");
}

#[cfg(unix)]
#[test]
fn cargo_target_config() {
	let harness = Harness::new();
	let root = &harness.root;
	fs::create_dir(root.join(".cargo")).unwrap();
	fs::write(
		root.join(".cargo/config.toml"),
		format!(
			r#"
[build]
rustflags = ["--cfg", "configured"]
rustc-workspace-wrapper = "clippy-driver"
[target.'cfg(all())']
linker = "missing-linker"
[target.{}]
linker = "cc"
rustflags = []
"#,
			fixture::host()
		),
	)
	.unwrap();
	for (variable, condition) in [
		("RUSTFLAGS", "configured"),
		("CARGO_BUILD_RUSTFLAGS", "not(configured)"),
	] {
		fs::write(
			root.join("helper/src/main.rs"),
			format!(
				r#"#![allow(unexpected_cfgs)]
#[cfg({condition})]
compile_error!("wrong flags");
fn main() {{ return; }}
"#
			),
		)
		.unwrap();
		if variable == "CARGO_BUILD_RUSTFLAGS" {
			std::os::unix::fs::symlink(clippy_driver_path(), root.join("clippy-driver")).unwrap();
			let config = root.join(".cargo/config.toml");
			let text = fs::read_to_string(&config).unwrap();
			fs::write(config, text.replace("clippy-driver", "./clippy-driver")).unwrap();
		}
		let mut cargo = fixture::cargo();
		cargo.arg("build");
		let mut vango = harness.command(&["build", "--allow-warnings"]);
		for command in [&mut cargo, &mut vango] {
			let output = command
				.args(["-p", "helper"])
				.current_dir(root.join("helper"))
				.env(variable, "")
				.env("CARGO_TARGET_TMPDIR", root)
				.env("CARGO_TARGET_APPLIES_TO_HOST", "true")
				.output()
				.unwrap();
			let stderr = String::from_utf8_lossy(&output.stderr);
			assert!(
				output.status.success() && stderr.contains("clippy::needless_return"),
				"{command:?}: {stderr}"
			);
		}
	}
}

/// The compiler wrapper has identical contents but reports a different, real sysroot
/// in each layout. Neither source files nor native search paths survive the move.
#[cfg(target_os = "linux")]
#[test]
fn portable_registry_script_and_native_link() {
	let harness = Harness::new();
	let sysroot = Command::new("rustc").args(["--print", "sysroot"]).output().unwrap();
	assert!(sysroot.status.success());
	let toolchain = PathBuf::from(String::from_utf8(sysroot.stdout).unwrap().trim());
	let build = |name: &str| {
		let dir = harness._dir.path().join(name);
		let (root, home) = third_party(&dir);
		let compiler = dir.join("tools/bin/rustc");
		script(
			&compiler,
			"#!/bin/sh\ncase \" $* \" in *' --crate-name app '*) echo \"compiling $PWD with $0\" >&2;; esac\nexec rustc --sysroot \"${0%/bin/rustc}\" \"$@\"\n",
		);
		std::os::unix::fs::symlink(toolchain.join("lib"), dir.join("tools/lib")).unwrap();
		let target = dir.join("artifacts");
		fs::write(root.join("app/value.c"), "int value(void) { return NUMBER; }").unwrap();
		fs::write(root.join("app/build.rs"), r#"
fn main() {
	let out = std::env::var("OUT_DIR").unwrap();
	let object = format!("{out}/value.o");
	// rustc reopens both jobserver descriptors through /dev/fd.
	assert!(std::process::Command::new(std::env::var("RUSTC").unwrap())
		.arg("--version").output().unwrap().status.success());
	assert!(std::process::Command::new(std::env::var("CC").unwrap_or_else(|_| "cc".into()))
		.arg(std::env::var("CFLAGS").unwrap()).args(["-c","value.c","-o",&object]).status().unwrap().success());
	assert!(std::process::Command::new("ar").args(["rcs",&format!("{out}/libvalue.a"),&object]).status().unwrap().success());
	println!("cargo::rerun-if-changed=value.c");
	println!("cargo::rustc-link-search=native={out}");
	println!("cargo::rustc-link-lib=static=value");
}
"#).unwrap();
		fs::write(
			root.join("app/src/main.rs"),
			r#"unsafe extern "C" { fn value() -> i32; }
fn main() { println!("{} {}", far::value(), unsafe { value() }); }"#,
		)
		.unwrap();
		let mut command = harness.command(&["build", "-p", "app", "-v", "--explain"]);
		let output = command
			.env("CFLAGS", "-DNUMBER=71")
			.current_dir(&root)
			.env("CARGO_HOME", &home)
			.env("CARGO_TARGET_DIR", &target)
			.env("RUSTC", &compiler)
			.output()
			.unwrap();
		assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
		assert_eq!(run(&target.join("vango/debug/app")).trim(), "42 71");
		let diagnostics = String::from_utf8_lossy(&output.stderr);
		assert!(
			diagnostics.contains(&format!("compiling {} with {}", root.display(), compiler.display())),
			"{diagnostics}"
		);
		if name == "second-layout" {
			let changed = command.env("CFLAGS", "-DNUMBER=91").output().unwrap();
			assert!(changed.status.success(), "{}", String::from_utf8_lossy(&changed.stderr));
			assert_eq!(run(&target.join("vango/debug/app")).trim(), "42 91");
		}
		output
	};
	let cold = build("first");
	let (fresh, cached, ran) = Harness::counts(&cold);
	assert_eq!((fresh, cached), (0, 0));
	fs::remove_dir_all(harness._dir.path().join("first")).unwrap();
	let restored = build("second-layout");
	assert_eq!(
		Harness::counts(&restored),
		(0, ran, 0),
		"{}",
		String::from_utf8_lossy(&restored.stderr)
	);
}

#[cfg(target_os = "linux")]
#[test]
fn undeclared_script_and_macro_reads_invalidate_their_actions() {
	let harness = Harness::small_app("[dependencies]\nmacros = { path = \"../macros\" }\n", "", |root| {
		fs::write(
			root.join("macros/src/lib.rs"),
			r#"
#[proc_macro]
pub fn number(_: proc_macro::TokenStream) -> proc_macro::TokenStream {
	std::fs::read_to_string("macro-input").unwrap().parse().unwrap()
}
"#,
		)
		.unwrap();
		fs::write(
			root.join("app/build.rs"),
			r#"
fn main() {
	let value = std::fs::read_to_string("../script-input").unwrap();
	println!("cargo::rustc-env=VALUE={value}");
}
"#,
		)
		.unwrap();
		fs::write(
			root.join("app/src/main.rs"),
			r#"
fn main() { println!("{} {}", macros::number!(), env!("VALUE")); }
"#,
		)
		.unwrap();
	});
	let check = |expected: &str| {
		let counts = Harness::counts(&harness.vango(&["build", "-p", "app"]));
		assert_eq!(harness.app().trim(), expected);
		counts
	};
	fs::write(harness.root.join("macro-input"), "1").unwrap();
	fs::write(harness.root.join("script-input"), "2").unwrap();
	let cold = check("1 2");
	assert_eq!(check("1 2"), (cold.2, 0, 0));
	fs::write(harness.root.join("macro-input"), "3").unwrap();
	assert_eq!(check("3 2").2, 1);
	fs::write(harness.root.join("script-input"), "4").unwrap();
	check("3 4");
	fs::write(harness.root.join("script-input"), "2").unwrap();
	assert!(check("3 2").1 >= 2);
}

#[test]
fn staticlib_needs_no_link_report() {
	let harness = Harness::small_app("[lib]\ncrate-type = [\"staticlib\"]\n", "pub fn value() {}", |root| {
		fs::remove_file(root.join("app/build.rs")).unwrap();
		fs::remove_file(root.join("app/src/main.rs")).unwrap();
	});
	let build = || Harness::counts(&harness.vango(&["build", "-p", "app"]));
	assert_eq!(build(), (0, 0, 1));
	assert_eq!(build(), (1, 0, 0));
	fs::remove_dir_all(harness.root.join("target/vango")).unwrap();
	assert_eq!(build(), (0, 1, 0));
}

#[cfg(unix)]
fn answer_archive(dir: &Path, value: i32) {
	fs::write(dir.join("answer.c"), format!("int answer(void) {{ return {value}; }}")).unwrap();
	fixture::run(Command::new("cc").current_dir(dir).args(["-c", "answer.c"]));
	fixture::run(
		Command::new("ar")
			.current_dir(dir)
			.args(["rcs", "libanswer.a", "answer.o"]),
	);
}

#[cfg(unix)]
#[test]
fn staticlib_tracks_rustflags_archive_replacement() {
	let harness = Harness::small_app(
		"[lib]\ncrate-type = [\"staticlib\"]\n",
		r#"#[link(name="answer", kind="static")] unsafe extern "C" { pub fn answer() -> i32; }"#,
		|root| {
			fs::remove_file(root.join("app/build.rs")).unwrap();
			fs::remove_file(root.join("app/src/main.rs")).unwrap();
		},
	);
	// Compiler tracing excludes deps, so it cannot mask a missing archive observation on Linux.
	let vendor = harness.root.join("target/vango/debug/deps/vendor");
	fs::create_dir_all(&vendor).unwrap();
	let build = || {
		let output = harness
			.command(&["build", "-p", "app"])
			.env("RUSTFLAGS", "-Lnative=target/vango/debug/deps/vendor")
			.output()
			.unwrap();
		assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
		Harness::counts(&output)
	};
	answer_archive(&vendor, 42);
	assert_eq!(build(), (0, 0, 1));
	assert_eq!(build(), (1, 0, 0));
	answer_archive(&vendor, 43);
	assert_eq!(build(), (0, 0, 1));
}

#[cfg(target_os = "linux")]
#[test]
fn incomplete_link_reports_only_allow_local_freshness() {
	let harness = Harness::new();
	let driver = harness.root.join("custom-driver");
	script(&driver, "#!/bin/sh\nexec cc \"$@\"\n");
	let build = |run_path: &str| {
		let output = harness
			.command(&["build", "-p", "macros"])
			.env("RUSTFLAGS", "-Clinker=./custom-driver")
			.env("LD_RUN_PATH", run_path)
			.output()
			.unwrap();
		assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
		Harness::counts(&output)
	};
	assert_eq!(build("/first"), (0, 0, 1));
	assert_eq!(build("/first"), (1, 0, 0));
	assert_eq!(build("/second"), (0, 0, 1));
	fs::remove_dir_all(harness.root.join("target/vango")).unwrap();
	assert_eq!(build("/second"), (0, 0, 1));
}

#[cfg(target_os = "linux")]
#[test]
fn script_with_kernel_probe_keeps_only_a_local_stamp() {
	let harness = Harness::small_app("", "pub const VALUE: &str = env!(\"VALUE\");", |root| {
		fs::remove_file(root.join("app/src/main.rs")).unwrap();
		fs::write(root.join("app/build.rs"), r#"
fn main() {
	let _ = std::fs::read_to_string("/sys/devices/system/cpu/online");
	assert!(std::process::Command::new(std::env::var_os("RUSTC").unwrap()).arg("--version").output().unwrap().status.success());
	println!("cargo::rerun-if-env-changed=APP_GREETING");
	println!("cargo::rustc-env=VALUE={}", std::fs::read_to_string("../external").unwrap());
}
"#).unwrap();
		fs::write(root.join("external"), "one").unwrap();
	});
	let build = |greeting: &str| {
		let mut command = harness.command(&["build", "-p", "app", "-v"]);
		command.env("APP_GREETING", greeting);
		let (output, summary) = measured(command);
		let stderr = String::from_utf8_lossy(&output.stderr);
		assert!(output.status.success(), "{stderr}");
		let ran = stderr.contains("Ran running the build script of app");
		if ran {
			assert_eq!(summary["misses"]["trace_unavailable"], 1, "{summary}");
		}
		ran
	};
	assert!(build("a"));
	assert!(!build("a"));
	fs::write(harness.root.join("app/new"), "package edit").unwrap();
	assert!(build("a"));
	assert!(build("b"));
	fs::write(harness.root.join("external"), "two").unwrap();
	assert!(build("b"));
	fs::remove_dir_all(harness.root.join("target/vango")).unwrap();
	assert!(build("b"));
}

#[cfg(target_os = "linux")]
#[test]
fn runner_verdict_tracks_native_link_inputs() {
	let h = Harness::test_workspace(|_| {});
	let dir = h.root.join("native");
	fs::create_dir(&dir).unwrap();
	fs::write(
		h.root.join("dep/src/lib.rs"),
		r#"
#[cfg(test)]
#[link(name="answer", kind="static")]
unsafe extern "C" { fn answer() -> i32; }
#[test] fn check() { assert_eq!(unsafe { answer() }, 42); }
"#,
	)
	.unwrap();
	let test = || {
		let out = h
			.command(&["test", "-p", "dep", "-v", "check"])
			.env("LIBRARY_PATH", &dir)
			.output()
			.unwrap();
		let log = String::from_utf8_lossy(&out.stderr).into_owned();
		(out.status.success(), log.contains("Cached test verdict"), log)
	};
	answer_archive(&dir, 42);
	let (ok, hit, log) = test();
	assert!(ok && !hit, "{log}");
	let (ok, hit, log) = test();
	assert!(ok && hit, "{log}");
	answer_archive(&dir, 43);
	let (ok, hit, log) = test();
	assert!(!ok && !hit, "{log}");
}

/// A build script's archive, and a library only another library loads, reach a verdict two
/// crates away while a sibling that links neither keeps its own.
#[cfg(target_os = "linux")]
#[test]
fn runner_verdict_tracks_transitive_native_inputs() {
	let h = Harness::test_workspace(|_| {});
	let dir = h.root.join("native");
	fs::create_dir(&dir).unwrap();
	let shared = |name: &str, body: &str, needs: &[&str]| {
		let source = dir.join(format!("{name}.c"));
		fs::write(&source, body).unwrap();
		fixture::run(
			Command::new("cc")
				.args(["-shared", "-fPIC", "-Wl,-rpath,$ORIGIN", "-o"])
				.arg(dir.join(format!("lib{name}.so")))
				.arg(&source)
				.arg("-L")
				.arg(&dir)
				.args(needs),
		);
	};
	answer_archive(&dir, 42);
	shared("inner", "int inner(void) { return 7; }", &[]);
	shared(
		"outer",
		"int inner(void); int outer(void) { return inner(); }",
		&["-linner"],
	);
	let package = |name: &str, deps: &str, lib: &str| {
		let root = h.root.join(name);
		fs::create_dir_all(root.join("src")).unwrap();
		fs::write(
			root.join("Cargo.toml"),
			format!("[package]\nname = \"{name}\"\nversion = \"0.1.0\"\nedition = \"2024\"\n[dependencies]\n{deps}\n"),
		)
		.unwrap();
		fs::write(root.join("src/lib.rs"), lib).unwrap();
	};
	package(
		"leaf",
		"",
		r#"unsafe extern "C" { fn answer() -> i32; fn outer() -> i32; }
pub fn value() -> i32 { unsafe { answer() + outer() } }
"#,
	);
	fs::write(
		h.root.join("leaf/build.rs"),
		r#"fn main() {
	let dir = std::path::absolute("../native").unwrap();
	println!("cargo::rerun-if-changed=build.rs");
	println!("cargo::rustc-link-search=native={}", dir.display());
	println!("cargo::rustc-link-lib=static:-bundle=answer");
	println!("cargo::rustc-link-lib=dylib=outer");
}
"#,
	)
	.unwrap();
	package("middle", "leaf = { path = \"../leaf\" }", "pub use leaf::value;\n");
	package(
		"linked",
		"middle = { path = \"../middle\" }",
		"#[test] fn check() { ::std::assert_eq!(middle::value(), 49); }\n",
	);
	package("sibling", "", "#[test] fn check() { ::std::assert_eq!(1 + 1, 2); }\n");
	let manifest = h.root.join("Cargo.toml");
	let text = fs::read_to_string(&manifest).unwrap();
	let edited = text.replacen(
		"members = [",
		"members = [\"leaf\", \"middle\", \"linked\", \"sibling\", ",
		1,
	);
	assert_ne!(text, edited);
	fs::write(&manifest, edited).unwrap();
	fixture::run(cargo().current_dir(&h.root).args(["generate-lockfile", "--offline"]));
	let test = || {
		let out = h
			.command(&["test", "-p", "linked", "-p", "sibling", "-v", "check"])
			.env("LD_LIBRARY_PATH", &dir)
			.output()
			.unwrap();
		let log = String::from_utf8_lossy(&out.stderr).into_owned();
		let hits = log.matches("Cached test verdict").count();
		(out.status.success(), hits, log)
	};
	let (ok, hits, log) = test();
	assert!(
		ok && hits == 0 && log.matches("Stored test verdict").count() == 2,
		"{log}"
	);
	let (ok, hits, log) = test();
	assert!(ok && hits == 2, "{log}");
	// Only the linker reads this archive.
	answer_archive(&dir, 43);
	let (ok, hits, log) = test();
	assert!(!ok && hits == 1 && log.contains("test `linked` failed"), "{log}");
	answer_archive(&dir, 42);
	let (ok, hits, log) = test();
	assert!(ok && hits == 2, "{log}");
	// Only the loader reads this library, through another library.
	shared("inner", "int inner(void) { return 8; }", &[]);
	let (ok, hits, log) = test();
	assert!(!ok && hits == 1 && log.contains("test `linked` failed"), "{log}");
}

#[test]
fn mir_rejects_native_runner_options() {
	for option in [
		"--filterset=all()",
		"--partition=count:1/2",
		"--retries=1",
		"--slow-timeout=1s",
	] {
		let output = Command::new(env!("CARGO_BIN_EXE_vango"))
			.args(["test", "--mir", option])
			.output()
			.unwrap();
		let stderr = String::from_utf8_lossy(&output.stderr);
		assert_eq!(output.status.code(), Some(2), "--mir {option}: {stderr}");
		assert!(stderr.contains("cannot be used with"), "{stderr}");
	}
	for flag in ["--yolo", "--prove", "--host"] {
		let output = Command::new(env!("CARGO_BIN_EXE_vango"))
			.args(["test", flag])
			.output()
			.unwrap();
		let stderr = String::from_utf8_lossy(&output.stderr);
		assert_eq!(output.status.code(), Some(2), "{stderr}");
		assert!(
			stderr.contains("unexpected argument") && stderr.contains(flag),
			"{stderr}"
		);
	}
}

#[test]
fn runner_matches_nextest_across_targets() {
	let h = Harness::new();
	fs::create_dir_all(h.root.join("dep/tests")).unwrap();
	for (file, prefix) in [("src/lib.rs", "unit"), ("tests/other.rs", "integration")] {
		fs::write(
			h.root.join("dep").join(file),
			format!(
				r#"
#[cfg(test)]
fn mark(name: &str) {{ std::fs::write(format!("ran-{prefix}-{{name}}"), "").unwrap(); }}
#[test] fn alpha() {{ mark("alpha"); }}
#[test] fn beta() {{ mark("beta"); }}
#[test] fn gamma() {{ mark("gamma"); }}
#[test] fn delta() {{ mark("delta"); }}
#[test] #[ignore] fn ignored() {{ mark("ignored"); }}
#[test] fn flaky() {{
    let marker = "ran-{prefix}-flaky";
    if std::fs::File::create_new(marker).is_ok() {{ panic!("first attempt") }}
}}
#[test] fn slow() {{ std::thread::sleep(std::time::Duration::from_millis(80)); mark("slow"); }}
"#
			),
		)
		.unwrap();
	}
	fs::create_dir_all(h.root.join(".config")).unwrap();
	fs::write(
		h.root.join(".config/nextest.toml"),
		"[profile.default]\nslow-timeout = '20ms'\n",
	)
	.unwrap();
	let run = |nextest: bool, args: &[&str]| {
		let mut command = if nextest {
			let mut command = Command::new("cargo");
			fixture::scrub(&mut command);
			command
				.current_dir(&h.root)
				.args(["nextest", "run", "-p", "dep", "--no-tests=pass"]);
			command
		} else {
			h.command(&[
				"test",
				"--no-sandbox",
				"--real-time",
				"-p",
				"dep",
				"--slow-timeout",
				"20ms",
				"--timeout",
				"10s",
			])
		};
		command.args(args);
		if args.contains(&"test(/^(alpha|ignored)$/)") {
			if nextest {
				command.args(["--run-ignored", "all"]);
			} else {
				command.args(["--", "--include-ignored"]);
			}
		}
		let out = command.output().unwrap();
		let stderr = String::from_utf8_lossy(&out.stderr);
		assert!(
			out.status.success(),
			"{args:?} {stderr} {}",
			String::from_utf8_lossy(&out.stdout)
		);
		if args.contains(&"test(slow)") {
			assert!(stderr.contains("SLOW") && stderr.contains("slow"), "{stderr}");
		}
		let mut ran = Vec::new();
		for file in fs::read_dir(h.root.join("dep")).unwrap() {
			let file = file.unwrap();
			if file.file_name().to_string_lossy().starts_with("ran-") {
				ran.push(file.file_name());
				fs::remove_file(file.path()).unwrap();
			}
		}
		ran.sort();
		ran
	};
	for args in [
		&[
			"-E",
			"package(dep) & (kind(lib) & test(=alpha) | binary(other) & test(/^(beta|gamma)$/))",
		][..],
		&["-E", "test(slow)"],
		&["-E", "test(/^(alpha|ignored)$/)", "--partition", "count:1/2"],
		&["-E", "test(flaky)", "--retries", "1"],
		&["-E", "none()"],
	] {
		assert_eq!(run(true, args), run(false, args), "{args:?}");
	}
	for partition in ["count:1/2", "count:2/2", "hash:1/2", "hash:2/2"] {
		let args = ["-E", "not test(/^(flaky|slow|alpha)$/)", "--partition", partition];
		assert_eq!(run(true, &args), run(false, &args), "{partition}");
	}
}

#[test]
fn runner_selects_before_custom_harness_and_retries_whole_cases() {
	let h = Harness::new();
	fs::write(
		h.root.join("app/tests/custom.rs"),
		r#"
fn main(){
    if std::fs::File::create_new("attempted").is_ok(){std::process::exit(1)}
    std::thread::sleep(std::time::Duration::from_millis(80));
}"#,
	)
	.unwrap();
	h.vango(&["test", "-p", "app", "-E", "kind(lib)"]);
	assert!(!h.root.join("app/attempted").exists());
	let out = h.vango(&[
		"test",
		"--no-sandbox",
		"--real-time",
		"-p",
		"app",
		"--retries",
		"1",
		"--slow-timeout",
		"20ms",
	]);
	let stderr = String::from_utf8_lossy(&out.stderr);
	assert!(
		stderr.contains("FLAKY custom") && stderr.lines().any(|l| l.contains("SLOW") && l.contains("custom")),
		"{stderr}"
	);
}

#[test]
fn runner_bench_marks_ordinary_cases_ignored() {
	let h = Harness::new();
	fs::write(h.root.join("dep/src/lib.rs"), "#[test] fn ordinary(){panic!()}").unwrap();
	let out = h
		.command(&["test", "-p", "dep", "--junit", "bench.xml", "-E", "all()"])
		.args(["--", "--bench"])
		.output()
		.unwrap();
	assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
	let xml = fs::read_to_string(h.root.join("bench.xml")).unwrap();
	assert!(
		xml.lines().any(|l| l.contains("ordinary") && l.contains("<skipped/>")),
		"{xml}"
	);
}

#[test]
fn runner_stock_completion_handles_native_formats() {
	let h = Harness::new();
	fs::write(
		h.root.join("dep/src/lib.rs"),
		"#[test] fn passes(){} #[test] #[ignore] fn skipped(){panic!()}",
	)
	.unwrap();
	for format in ["--color=always", "--format=json", "--format=junit"] {
		let output = h
			// The sandbox drops TERM, which libtest needs to print color.
			.command(&[
				"test",
				"--no-sandbox",
				"-p",
				"dep",
				"-E",
				"all()",
				"--junit",
				"stock.xml",
			])
			.args([
				"--",
				"-Z",
				"unstable-options",
				"--include-ignored",
				"--skip",
				"skipped",
				format,
			])
			.env("RUSTC_BOOTSTRAP", "-1")
			.env("TERM", "xterm-256color")
			.output()
			.unwrap();
		let xml = fs::read_to_string(h.root.join("stock.xml")).unwrap();
		assert!(
			output.status.success() && xml.contains("name=\"passes\"") && !xml.contains("<failure "),
			"{format} {xml} {}",
			String::from_utf8_lossy(&output.stdout)
		);
	}
}

#[cfg(unix)]
#[test]
fn runner_preserves_batch_teardown_and_retries_named_startup_failures() {
	use std::os::unix::fs::PermissionsExt;
	let h = Harness::new();
	let runner = h.root.join("runner");
	fs::write(
		&runner,
		r#"#!/bin/sh
case "$*" in
    *--list*) exec "$@" ;;
    *"--exact a b") "$@" || exit 2; exit 17 ;;
    *"--exact a") echo attempt >> attempts; exit 18 ;;
    *) exec "$@" ;;
esac
"#,
	)
	.unwrap();
	fs::set_permissions(&runner, fs::Permissions::from_mode(0o755)).unwrap();
	fs::write(h.root.join("dep/src/lib.rs"), "#[test] fn a() {} #[test] fn b() {}").unwrap();
	let run = |filter: &str| {
		let out = h
			.command(&[
				"test",
				"-p",
				"dep",
				"-j1",
				"--retries",
				"1",
				"--junit",
				"results.xml",
				"-E",
				filter,
			])
			.env(
				format!(
					"CARGO_TARGET_{}_RUNNER",
					fixture::host().to_uppercase().replace('-', "_")
				),
				&runner,
			)
			.output()
			.unwrap();
		let xml = fs::read_to_string(h.root.join("results.xml")).unwrap();
		assert_eq!(out.status.code(), Some(1), "{xml}");
		xml
	};
	let xml = run("test(=a)");
	assert!(
		xml.contains("name=\"a\"") && xml.contains("before the first completion"),
		"{xml}"
	);
	assert_eq!(
		fs::read_to_string(h.root.join("dep/attempts")).unwrap().lines().count(),
		2
	);
	let xml = run("all()");
	assert!(xml.contains("during teardown") && xml.contains("17"), "{xml}");
}

#[test]
fn runner_selected_listing_and_native_failure_keep_libtest_output() {
	let h = Harness::new();
	fs::write(
		h.root.join("dep/src/lib.rs"),
		"#[test] fn a(){panic!(\"native detail\")} #[test] fn b(){}",
	)
	.unwrap();
	let command = || h.command(&["test", "-p", "dep", "-E", "test(=a)"]);
	let out = command().args(["--", "--list", "--format=terse"]).output().unwrap();
	assert_eq!(String::from_utf8_lossy(&out.stdout).trim(), "a: test");
	let out = command()
		.env("RUSTC_BOOTSTRAP", "-1")
		.args(["--", "--list", "-Z", "unstable-options", "--format=json"])
		.output()
		.unwrap();
	assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
	let events: Vec<serde_json::Value> = String::from_utf8(out.stdout)
		.unwrap()
		.lines()
		.map(|line| serde_json::from_str(line).unwrap())
		.collect();
	assert_eq!(events.len(), 3);
	assert_eq!(events[1]["name"], "a");
	assert_eq!(events[2]["total"], 1);
	let out = command()
		.args(["--junit", "failed.xml", "--", "--color=always"])
		.output()
		.unwrap();
	assert_eq!(out.status.code(), Some(1));
	let xml = fs::read_to_string(h.root.join("failed.xml")).unwrap();
	assert!(xml.contains("native detail"), "{xml}");
}

#[test]
fn integration_checks_load_the_packages_own_proc_macro() {
	let harness = Harness::new();
	harness.vango(&["check", "-p", "macros", "--test", "expand"]);
	harness.vango(&["check", "--no-clippy", "-p", "macros", "--test", "expand"]);
}

#[test]
fn gated_binaries_are_declared_during_checks_and_count_for_run() {
	let harness = Harness::small_app(
		r#"[features]
extra = []
[[bin]]
name = "gated"
required-features = ["extra"]
"#,
		"",
		|root| {
			fs::remove_file(root.join("app/build.rs")).unwrap();
			fs::create_dir_all(root.join("app/src/bin")).unwrap();
			fs::write(root.join("app/src/bin/gated.rs"), "compile_error!(\"gated\");").unwrap();
			fs::write(root.join("app/src/main.rs"), "fn main() {}").unwrap();
			fs::write(
				root.join("app/tests/run.rs"),
				"const _: &str = env!(\"CARGO_BIN_EXE_gated\");",
			)
			.unwrap();
		},
	);
	harness.vango(&["check", "-p", "app", "--test", "run"]);
	let reject = |args: &[&str], reason: &str| {
		let output = harness.command(args).output().unwrap();
		let stderr = String::from_utf8_lossy(&output.stderr);
		assert!(
			!output.status.success() && stderr.contains(reason),
			"{args:?}: {stderr}"
		);
	};
	reject(&["units", "--of", "run", "-p", "app"], "one executable");
	reject(&["units", "--of", "run", "-p", "app", "--bin", "a*"], "glob");
	reject(&["units", "-p", "app", "--bin", "gat*"], "extra");
}

#[test]
fn invalid_selectors_never_expand_to_all_or_pass_vacuously() {
	let harness = Harness::new();
	for option in ["--no-run", "--filterset=all()", "--partition=count:1/2"] {
		let out = harness.command(&["test", "--doc", option]).output().unwrap();
		assert_eq!(out.status.code(), Some(2), "{option}");
		assert!(String::from_utf8_lossy(&out.stderr).contains("cannot be used with"));
	}
	fs::remove_file(harness.root.join("tools/gen/src/lib.rs")).unwrap();
	for args in [
		&["units", "--test"][..],
		&["units", "--bin"],
		&["units", "--example"],
		&["units", "--bench"],
		&["units", "--bin", "file", "--bin"],
		&["units", "--of", "test", "-p", "tools-gen", "--doc"],
		&["units", "--test", "unknown*"],
	] {
		let out = harness.command(args).output().unwrap();
		assert!(!out.status.success(), "{args:?}");
	}
}

#[test]
fn lockless_commands_and_selectors() {
	let dir = tempfile::tempdir().unwrap();
	let root = dir.path();
	for (path, text) in [
		(
			"Cargo.toml",
			r#"[workspace]
members=["app","dep"]
resolver="3"
"#,
		),
		(
			"app/Cargo.toml",
			r#"[package]
name="app"
version="0.1.0"
edition="2024"
default-run="chosen"
[dependencies]
alias={package="dep",path="../dep"}
[[bench]]
name="measure"
harness=false
"#,
		),
		(
			"dep/Cargo.toml",
			"[package]\nname='dep'\nversion='0.1.0'\nedition='2024'\n[features]\nextra=[]\n",
		),
		("dep/src/lib.rs", "#[cfg(feature=\"extra\")] pub fn answer()->u8 {42}"),
		(
			"app/src/bin/chosen.rs",
			r#"fn main(){
 let exe=std::env::current_exe().unwrap();
 assert_eq!(exe.file_stem().unwrap(),"chosen");
 std::fs::File::options().write(true).open(exe.with_file_name(".lock")).unwrap().try_lock().unwrap();
 println!("{} {}",alias::answer(),std::env::args().nth(1).unwrap())
}"#,
		),
		("app/src/main.rs", "fn main(){}"),
		("app/src/lib.rs", "#[test] fn works(){assert_eq!(2+2,4)}"),
		("app/examples/broken.rs", "compile_error!(\"unselected example\");"),
		(
			"app/tests/it.rs",
			"#[test] fn check(){let _=env!(\"CARGO_BIN_EXE_chosen\");}",
		),
		(
			"app/benches/measure.rs",
			r#"fn main(){println!("measure {:?}",std::env::args().skip(1).collect::<Vec<_>>())}"#,
		),
	] {
		let path = root.join(path);
		fs::create_dir_all(path.parent().unwrap()).unwrap();
		fs::write(path, text).unwrap();
	}
	let cmd = |name: &str| {
		let mut c = Command::new(env!("CARGO_BIN_EXE_vango"));
		fixture::scrub(&mut c);
		c.current_dir(root).args([
			name,
			"-p",
			"app",
			"--target-dir",
			"out",
			"--no-cache",
			"-F",
			"dep/extra",
		]);
		c
	};
	for flag in ["--offline", "--frozen", "--locked"] {
		assert!(!cmd("check").arg(flag).output().unwrap().status.success());
		assert!(!root.join("Cargo.lock").exists());
	}
	fixture::run(cmd("check").args(["--tests"]));
	assert!(root.join("Cargo.lock").is_file());
	let dest = root.join("out/vango/debug");
	assert!(dest.is_dir());
	assert!(!dest.join(format!("chosen{}", std::env::consts::EXE_SUFFIX)).exists());
	let hot = |name: &str, args: &[&str]| {
		let output = cmd(name)
			.env("CARGO", root.join("must-not-run"))
			.args(args)
			.output()
			.unwrap();
		assert!(
			output.status.success(),
			"{name} {args:?}: {}",
			String::from_utf8_lossy(&output.stderr)
		);
		String::from_utf8(output.stdout).unwrap()
	};
	assert_eq!(hot("run", &["--", "hello"]).trim(), "42 hello");
	hot("test", &["--lib", "--no-run", "--frozen"]);
	hot("test", &["--test", "it", "--no-run"]);
	hot("check", &["--tests"]);
	hot("check", &["--lib", "--no-clippy"]);
	assert!(hot("bench", &["filter", "--bench", "measure", "--no-run"]).is_empty());
	let bench = ["filter", "--bench", "measure", "--", "extra"];
	let cargo = fixture::cargo()
		.current_dir(root)
		.args(["bench", "-p", "app", "-F", "alias/extra"])
		.args(bench)
		.output()
		.unwrap();
	assert!(cargo.status.success(), "{}", String::from_utf8_lossy(&cargo.stderr));
	assert_eq!(hot("bench", &bench).as_bytes(), cargo.stdout);
	fs::write(root.join("app/src/main.rs"), "compile_error!(\"broken main\");").unwrap();
	let published = dest.join(format!("chosen{}", std::env::consts::EXE_SUFFIX));
	fs::remove_file(&published).unwrap();
	let failed = cmd("build")
		.args(["-j1", "--keep-going", "--bins", "--examples"])
		.output()
		.unwrap();
	assert!(published.is_file());
	let stderr = String::from_utf8_lossy(&failed.stderr);
	assert!(
		!failed.status.success() && stderr.contains("broken main") && stderr.contains("unselected example"),
		"{stderr}"
	);
}

#[cfg(unix)]
#[test]
fn fetches_missing_git_checkout_once() {
	let dir = tempfile::tempdir().unwrap();
	let root = dir.path();
	let dep = root.join("dep");
	fs::create_dir_all(dep.join("src")).unwrap();
	fs::write(
		dep.join("Cargo.toml"),
		"[package]\nname='dep'\nversion='1.0.0'\nedition='2024'",
	)
	.unwrap();
	fs::write(dep.join("src/lib.rs"), "pub fn call() {}").unwrap();
	for args in [
		&["init", "-q"][..],
		&["add", "."],
		&[
			"-c",
			"user.name=Fixture",
			"-c",
			"user.email=fixture@example.org",
			"commit",
			"--no-gpg-sign",
			"-qm",
			"fixture",
		],
	] {
		fixture::run(
			Command::new("git")
				.current_dir(&dep)
				.args(args)
				.env("GIT_CONFIG_GLOBAL", "/dev/null"),
		);
	}
	let url = url::Url::from_directory_path(&dep).unwrap();
	fs::create_dir(root.join("src")).unwrap();
	fs::write(root.join("src/lib.rs"), "pub fn call(){dep::call()}").unwrap();
	fs::write(
		root.join("Cargo.toml"),
		format!("[package]\nname='app'\nversion='0.1.0'\nedition='2024'\n[dependencies]\ndep={{git='{url}'}}"),
	)
	.unwrap();
	let cargo = root.join("fetch");
	script(&cargo, "#!/bin/sh\necho \"$@\" >> calls\nexec \"$REAL_CARGO\" \"$@\"\n");
	let command = || {
		let mut cmd = Command::new(env!("CARGO_BIN_EXE_vango"));
		fixture::scrub(&mut cmd);
		cmd.current_dir(root)
			.env("REAL_CARGO", fixture::cargo().get_program())
			.env("CARGO", &cargo)
			.env("CARGO_HOME", root.join("home"))
			.args(["check", "--no-cache"]);
		cmd
	};
	fixture::run(&mut command());
	fs::remove_dir_all(root.join("home/git/checkouts")).unwrap();
	assert!(!command().arg("--offline").output().unwrap().status.success());
	fixture::run(command().arg("--locked"));
	fixture::run(&mut command());
	assert_eq!(
		fs::read_to_string(root.join("calls")).unwrap(),
		"fetch\nfetch --locked\n"
	);
}

#[test]
fn cargo_message_format() {
	let h = Harness::small_app("[lib]\ndoc=false\n", "pub fn f(){let unused=1;}", |root| {
		fs::remove_file(root.join("app/build.rs")).unwrap();
	});
	let compare = |format: &str, success: bool| {
		let args = ["build", "-p", "app", "--lib", "--message-format", format];
		let stock = cargo().current_dir(&h.root).args(args).output().unwrap();
		let actual = h.command(&args).arg("--allow-warnings").output().unwrap();
		let records = |output: Output| {
			assert_eq!(
				output.status.success(),
				success,
				"{}",
				String::from_utf8_lossy(&output.stderr)
			);
			String::from_utf8(output.stdout)
				.unwrap()
				.lines()
				.map(|line| {
					let mut record: serde_json::Value = serde_json::from_str(line).unwrap();
					if let Some(files) = record.get_mut("filenames").and_then(serde_json::Value::as_array_mut) {
						for file in files {
							let path = Path::new(file.as_str().unwrap());
							assert!(path.is_file(), "{}", path.display());
							*file = serde_json::json!(path.extension().unwrap().to_str().unwrap());
						}
					}
					record
				})
				.collect::<Vec<_>>()
		};
		assert_eq!(records(actual), records(stock));
	};
	compare("json", true);
	compare("json,json-diagnostic-rendered-ansi", true);
	fs::remove_dir_all(h.root.join("target/vango")).unwrap();
	compare("json", true);
	compare("json-render-diagnostics", true);
	fs::write(h.root.join("app/src/lib.rs"), "compile_error!(\"broken\");").unwrap();
	compare("json", false);
	fs::write(h.root.join("app/src/lib.rs"), "pub fn f()->u32{false}").unwrap();
	compare("json", false);
	compare("json,json-diagnostic-short", false);
}

#[test]
fn cargo_message_format_conflicts() {
	for format in [
		"json,json",
		"short,json-diagnostic-short",
		"json-render-diagnostics,human",
	] {
		let args = ["build", "--message-format", format];
		let expected = cargo().args(args).output().unwrap();
		let actual = Command::new(env!("CARGO_BIN_EXE_vango")).args(args).output().unwrap();
		assert!(!actual.status.success());
		assert_eq!(
			String::from_utf8(actual.stderr).unwrap(),
			String::from_utf8(expected.stderr).unwrap()
		);
	}
}

#[test]
fn cargo_message_format_test_executables() {
	let h = Harness::small_app(
		"",
		r#"#[test] fn passes(){std::fs::read(concat!(env!("CARGO_MANIFEST_DIR"), "/Cargo.toml")).unwrap();}"#,
		|root| {
			fs::remove_file(root.join("app/build.rs")).unwrap();
			fs::remove_file(root.join("app/src/main.rs")).unwrap();
			fs::write(root.join("app/tests/custom.rs"), "#[test] fn integration(){}").unwrap();
		},
	);
	let args = [
		"test",
		"--no-run",
		"-p",
		"app",
		"--lib",
		"--test",
		"custom",
		"--message-format=json",
	];
	let compare = |out: Output| {
		assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
		let mut targets = Vec::new();
		for line in String::from_utf8(out.stdout).unwrap().lines() {
			let mut msg: serde_json::Value = serde_json::from_str(line).unwrap();
			if msg["profile"]["test"] != true {
				continue;
			}
			let executable = msg["executable"].take();
			let listed = Command::new(executable.as_str().unwrap())
				.env_remove("VANGO_TEST_ID")
				.arg("--list")
				.output()
				.unwrap();
			assert!(listed.status.success(), "{}", String::from_utf8_lossy(&listed.stderr));
			msg["listed"] = String::from_utf8(listed.stdout).unwrap().into();
			let run = Command::new(executable.as_str().unwrap())
				.env_remove("VANGO_TEST_ID")
				.output()
				.unwrap();
			assert!(run.status.success(), "{}", String::from_utf8_lossy(&run.stdout));
			assert!(Path::new(executable.as_str().unwrap()).is_file());
			assert_eq!(msg["filenames"].take(), serde_json::json!([executable]));
			targets.push(msg);
		}
		targets.sort_by_key(|target| target["target"]["name"].to_string());
		targets
	};
	let stock = compare(cargo().current_dir(&h.root).args(args).output().unwrap());
	assert_eq!(stock.len(), 2);
	assert_eq!(compare(h.vango(&args)), stock);
}

#[test]
fn bootstrap_switches_warm_libtest_and_matches_cargo() {
	let h = Harness::test_workspace(|_| {});
	fs::create_dir_all(h.root.join(".cargo")).unwrap();
	fs::write(
		h.root.join("dep/src/lib.rs"),
		r#"
#[test]
fn bootstrap() {
    let value = option_env!("RUSTC_BOOTSTRAP");
    assert_eq!(value, std::env::var("RUSTC_BOOTSTRAP").ok().as_deref());
    assert_eq!(format!("{value:?}"), std::env::var("EXPECTED").unwrap());
    if std::env::var_os("CHECK_EVENTS").is_some() {
        assert_eq!(std::env::var_os("VANGO_EVENTS").is_some(), value != Some("-1"));
    }
}
"#,
	)
	.unwrap();
	for (inherited, config, expected) in [
		(None, "", None),
		(Some("1"), r#"{value="-1", force=true}"#, Some("-1")),
		(Some("-1"), r#"{value="1", force=true}"#, Some("1")),
		(Some("-1"), r#""1""#, Some("-1")),
		(Some("1"), r#""-1""#, Some("1")),
		(None, r#""-1""#, Some("-1")),
		(Some(""), r#""-1""#, Some("")),
		(None, r#""other,dep""#, Some("other,dep")),
	] {
		let file = if config.is_empty() {
			String::new()
		} else {
			format!("[env]\nRUSTC_BOOTSTRAP = {config}\n")
		};
		fs::write(h.root.join(".cargo/config.toml"), file).unwrap();
		let mut reference = cargo();
		reference.current_dir(&h.root).args(["test", "-p", "dep", "--lib"]);
		let mut vango = h.command(&["test", "-p", "dep", "--lib"]);
		vango.env("CHECK_EVENTS", "1");
		for command in [&mut reference, &mut vango] {
			command
				.env_remove("RUSTC_BOOTSTRAP")
				.env("EXPECTED", format!("{expected:?}"));
			if let Some(value) = inherited {
				command.env("RUSTC_BOOTSTRAP", value);
			}
			let out = command.output().unwrap();
			assert!(
				out.status.success(),
				"{command:?} {config}\n{}\n{}",
				String::from_utf8_lossy(&out.stdout),
				String::from_utf8_lossy(&out.stderr)
			);
		}
	}
}

#[test]
fn bootstrap_controls_cfg_and_abort_tests() {
	let h = Harness::test_workspace(|_| {});
	fs::create_dir_all(h.root.join(".cargo")).unwrap();
	fs::write(
		h.root.join("dep/src/lib.rs"),
		r#"
#[test]
fn strategy() {
    assert_eq!(cfg!(panic="abort"), env!("RUSTC_BOOTSTRAP") == "1");
}
"#,
	)
	.unwrap();
	for (inherited, forced, flags, success) in [
		("-1", "1", true, true),
		("1", "-1", false, true),
		("1", "-1", true, false),
	] {
		fs::write(
			h.root.join(".cargo/config.toml"),
			format!("[env]\nRUSTC_BOOTSTRAP = {{value='{forced}', force=true}}\n[unstable]\npanic-abort-tests=true\n"),
		)
		.unwrap();
		let mut command = h.command(&["test", "-p", "dep", "--lib"]);
		command
			.env("CARGO_PROFILE_DEV_PANIC", "abort")
			.env("RUSTC_BOOTSTRAP", inherited);
		if flags {
			command.env("RUSTFLAGS", "-Zunstable-options");
		}
		let out = command.output().unwrap();
		let stderr = String::from_utf8_lossy(&out.stderr);
		assert_eq!(out.status.success(), success, "{stderr}");
		if !success {
			assert!(stderr.contains("--print cfg"), "{stderr}");
		}
	}
}
