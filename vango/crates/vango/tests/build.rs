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
		let mut builder = tempfile::Builder::new();
		#[cfg(unix)]
		{
			use std::os::unix::fs::PermissionsExt;
			builder.permissions(fs::Permissions::from_mode(0o700));
		}
		let dir = builder.prefix("vango").tempdir().unwrap();
		let root = fixture::write(&dir.path().join("ws"));
		let socket = dir.path().join("vango.sock");
		let config = Config::local(dir.path().join("cache"), 1 << 30, Endpoint::at(&socket).unwrap());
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

	fn vango(&self, args: &[&str]) -> Output {
		let mut command = Command::new(env!("CARGO_BIN_EXE_vango"));
		fixture::scrub(&mut command);
		command
			.args(args)
			.arg("--socket")
			.arg(&self.socket)
			.env_remove("APP_GREETING")
			.current_dir(&self.root);
		let output = command.output().unwrap();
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

#[test]
fn tests_run_like_cargo() {
	let harness = Harness::new();
	let output = harness.vango(&["test", "--workspace"]);
	let stdout = String::from_utf8_lossy(&output.stdout);
	let results: Vec<&str> = stdout.lines().filter(|l| l.starts_with("test result:")).collect();
	let cargo = fixture::cargo()
		.args(["test", "--locked", "--workspace"])
		.current_dir(&harness.root)
		.output()
		.unwrap();
	assert!(cargo.status.success(), "{}", String::from_utf8_lossy(&cargo.stderr));
	let cargo_stdout = String::from_utf8_lossy(&cargo.stdout);
	let expected: Vec<&str> = cargo_stdout.lines().filter(|l| l.starts_with("test result:")).collect();
	let counts = |lines: &[&str]| -> Vec<String> {
		let mut counts: Vec<String> = lines
			.iter()
			.map(|l| l.split("; finished").next().unwrap().to_owned())
			.collect();
		counts.sort();
		counts
	};
	assert_eq!(counts(&results), counts(&expected));
	assert!(stdout.contains("test test::doubles ... ok"));
	assert!(stdout.contains("binary_prints_the_line ... ok"));
}
