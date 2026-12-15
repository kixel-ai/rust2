#![cfg(target_os = "linux")]

use std::{
	fs,
	os::unix::fs::{PermissionsExt, symlink},
	process::Command,
};
use vango_cache::{Config, Daemon, Endpoint, Trace};

fn daemon() -> (tempfile::TempDir, tokio::task::JoinHandle<()>) {
	Trace::probe().unwrap();
	let runtime = tempfile::Builder::new()
		.permissions(fs::Permissions::from_mode(0o700))
		.tempdir()
		.unwrap();
	let dir = runtime.path();
	let daemon = Daemon::bind(Config::local(
		dir.join("cache"),
		1 << 24,
		Endpoint::at(dir.join("vango.sock")).unwrap(),
	))
	.unwrap();
	let server = tokio::spawn(async move { daemon.serve().await.unwrap() });
	(runtime, server)
}

#[tokio::test(flavor = "multi_thread")]
async fn generator_mode() {
	let (runtime, server) = daemon();
	let dir = runtime.path();
	fs::write(dir.join("source"), "ok").unwrap();
	let tool = dir.join("generator");
	fs::write(&tool, "#!/bin/sh\ncat source > result\n").unwrap();
	for command in [&["./generator"][..], &["sh", "-c", "./generator"]] {
		let run = || {
			Command::new(env!("CARGO_BIN_EXE_vango"))
				.current_dir(dir)
				.env("XDG_RUNTIME_DIR", dir)
				.args(["exec", "--verbose", "--inputs", "source", "--outputs", "result", "--"])
				.args(command)
				.output()
				.unwrap()
		};
		fs::set_permissions(&tool, fs::Permissions::from_mode(0o755)).unwrap();
		assert!(run().status.success());
		let replay = run();
		assert!(
			String::from_utf8_lossy(&replay.stderr).contains("hit cpu="),
			"{replay:?}"
		);
		fs::set_permissions(&tool, fs::Permissions::from_mode(0o644)).unwrap();
		assert!(!run().status.success());
	}
	server.abort();
}

#[tokio::test(flavor = "multi_thread")]
async fn escaping_read() {
	let (runtime, server) = daemon();
	let dir = runtime.path();
	fs::write(dir.join("source"), "").unwrap();
	for (output, path, script) in [
		("out", "out/result", "mkdir out && cat out/../header >out/result"),
		(
			"result",
			"result",
			"mkdir scratch && cat scratch/../header >result && rmdir scratch",
		),
	] {
		for header in ["first", "changed"] {
			fs::write(dir.join("header"), header).unwrap();
			let result = Command::new(env!("CARGO_BIN_EXE_vango"))
				.current_dir(dir)
				.env("XDG_RUNTIME_DIR", dir)
				.args([
					"exec",
					"--verbose",
					"--inputs",
					"source",
					"--outputs",
					output,
					"--",
					"sh",
					"-c",
					script,
				])
				.output()
				.unwrap();
			assert!(result.status.success(), "{result:?}");
			assert_eq!(fs::read_to_string(dir.join(path)).unwrap(), header);
		}
	}
	server.abort();
}

#[tokio::test(flavor = "multi_thread")]
async fn foreign_replay() {
	let (runtime, server) = daemon();
	let dir = runtime.path();
	let run = |tree: &str, declared: &str, implicit: &str, hit: bool| {
		let root = dir.join(tree);
		fs::create_dir_all(root.join("out")).unwrap();
		fs::write(root.join("out/stale"), "obsolete").unwrap();
		fs::write(root.join("source"), declared).unwrap();
		fs::write(root.join("header"), implicit).unwrap();
		let output = Command::new(env!("CARGO_BIN_EXE_vango"))
			.current_dir(&root)
			.env("XDG_RUNTIME_DIR", dir)
			.args([
				"exec",
				"--verbose",
				"--inputs",
				"source",
				"--outputs",
				"out",
				"--",
				"sh",
				"-c",
				"mkdir out && cat source header >out/result && echo ok && echo note >&2",
			])
			.output()
			.unwrap();
		let diagnostics = String::from_utf8(output.stderr).unwrap();
		assert!(output.status.success(), "{diagnostics}");
		assert_eq!(output.stdout, b"ok\n");
		assert!(diagnostics.contains("note"));
		assert_eq!(diagnostics.contains("hit"), hit, "{diagnostics}");
		assert!(!root.join("out/stale").exists());
		assert_eq!(
			fs::read_to_string(root.join("out/result")).unwrap(),
			format!("{declared}{implicit}")
		);
	};
	run("one", "a", "b", false);
	fs::remove_dir_all(dir.join("one")).unwrap();
	run("another-name", "a", "b", true);
	run("another-name", "c", "b", false);
	run("another-name", "c", "d", false);
	let client = vango_cache::Client::new(
		Endpoint::at(dir.join("vango.sock")).unwrap(),
		vango_cache::Namespace::Local,
	);
	let step = |name: &str, fresh: bool, offline: bool| {
		let root = dir.join(name);
		fs::create_dir_all(&root).unwrap();
		fs::write(root.join("moq.toml"), "").unwrap();
		fs::write(root.join("source"), "hello").unwrap();
		let bin = dir.join(format!("bin-{name}"));
		if name == "legacy" {
			fs::create_dir(&bin).unwrap();
			fs::write(bin.join("vango"), "#!/bin/sh\nexit 2\n").unwrap();
			fs::set_permissions(bin.join("vango"), fs::Permissions::from_mode(0o755)).unwrap();
		}
		if name == "linked" {
			symlink(dir, root.join("target")).unwrap();
		}
		let mut child = Command::new(std::env::current_exe().unwrap());
		child
			.current_dir(&root)
			.args(["--exact", "step_child"])
			.env("VANGO_STEP_TEST", name)
			.env("XDG_CACHE_HOME", dir.join(name))
			.env("HOME", &root)
			.env("USER", name)
			.env("TMPDIR", dir)
			.env("LD_LIBRARY_PATH", root.join("target/debug/deps"))
			.env("XDG_RUNTIME_DIR", if offline { &root } else { dir })
			.env(
				"PATH",
				std::env::join_paths(
					std::iter::once(bin)
						.chain(std::iter::once(
							std::path::Path::new(env!("CARGO_BIN_EXE_vango"))
								.parent()
								.unwrap()
								.to_owned(),
						))
						.chain(std::env::split_paths(&std::env::var_os("PATH").unwrap())),
				)
				.unwrap(),
			)
			.env_remove("RUST2_FRESH");
		if fresh {
			child.env("RUST2_FRESH", "1");
		}
		let result = child.output().unwrap();
		assert!(result.status.success(), "{result:?}");
		root
	};
	step("linked", false, false);
	step("legacy", false, false);
	let hits = client.stats().await.unwrap().local_hits;
	step("first", false, false);
	step("second", false, false);
	assert_eq!(client.stats().await.unwrap().local_hits, hits + 1);
	step("second", true, false);
	assert_eq!(client.stats().await.unwrap().local_hits, hits + 1);
	let offline = step("offline", false, true);
	fs::hard_link(offline.join("result"), offline.join("witness")).unwrap();
	step("offline", false, true);
	use std::os::unix::fs::MetadataExt;
	assert_eq!(
		fs::metadata(offline.join("result")).unwrap().ino(),
		fs::metadata(offline.join("witness")).unwrap().ino()
	);
	server.abort();
}

// Exercise the actual Step path in a subprocess so discovery sees this test's
// socket and PATH without changing the test runner's environment.
#[test]
fn step_child() {
	if std::env::var_os("VANGO_STEP_TEST").is_none() {
		return;
	}
	let root = std::env::current_dir().unwrap();
	let manifest = root.join("fixture").to_str().unwrap().to_owned().leak();
	let tests = rust2_step::Tests::new("fixture", manifest, "target/tmp");
	let source = root.join("source");
	let output = root.join(if root.join("target").is_symlink() {
		"target/result"
	} else {
		"result"
	});
	let step = rust2_step::Step {
		tests: &tests,
		stamp: &root.join("stamp"),
		reads: &[&source],
		writes: &[&output],
	};
	step.scheduled().compile(Command::new("cp").arg(&source).arg(&output));
	assert_eq!(fs::read(output).unwrap(), b"hello");
}
