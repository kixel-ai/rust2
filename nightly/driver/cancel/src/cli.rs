//! Build once, then isolate each libtest discovery and each teardown in a new process.
use std::error::Error;
use std::fs;
use std::hash::{DefaultHasher, Hash, Hasher};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use rust2_driver::cargo::{self, Wrap};
use serde_json::Value;

type Result<T> = std::result::Result<T, Box<dyn Error>>;

const USAGE: &str = "rust2-cancel [--manifest-path PATH] [--filter SUBSTRING] [--exhaustive] [--max-boundaries N] [-- CARGO_TEST_ARGS...]
Replay the first pending poll per span chain, or every pending poll with --exhaustive.";

#[derive(Default)]
struct Sweep<'a> {
	filter: Option<&'a str>,
	exhaustive: bool,
	max: Option<usize>,
}

pub fn run(args: &[String]) -> Result<()> {
	let mut args = args.iter().map(String::as_str);
	let mut sweep = Sweep::default();
	let mut manifest = None;
	while let Some(arg) = args.next() {
		match arg {
			"--manifest-path" => manifest = Some(Path::new(args.next().ok_or(USAGE)?)),
			"--filter" => sweep.filter = Some(args.next().ok_or(USAGE)?),
			"--exhaustive" => sweep.exhaustive = true,
			"--max-boundaries" => sweep.max = Some(args.next().ok_or(USAGE)?.parse::<std::num::NonZeroUsize>()?.get()),
			"--" => break,
			"--help" | "-h" => {
				println!("{USAGE}");
				return Ok(());
			}
			_ => return Err(format!("unexpected {arg}\n{USAGE}").into()),
		}
	}
	for arg in args.clone() {
		if matches!(
			arg.split('=').next(),
			Some("--target" | "--target-dir" | "--message-format" | "--manifest-path" | "--")
		) {
			return Err(format!("unsupported cargo argument {arg}\n{USAGE}").into());
		}
	}
	let dir = match std::env::var_os("CARGO_TARGET_DIR") {
		Some(path) => std::path::absolute(path)?,
		None => cargo::workspace_root(manifest)?.join("target"),
	}
	.join("rust2-cancel");
	let exe = std::env::current_exe()?;
	let runtime = build_runtime(&dir, &exe)?;
	let mut cmd = cargo::command();
	Wrap::Workspace.apply(&mut cmd, &exe);
	cmd.env(super::instrument::KEY, runtime)
		.args([
			"test",
			"--no-run",
			"--message-format=json-render-diagnostics",
			"--target",
			"host-tuple",
			"--target-dir",
		])
		.arg(&dir);
	if let Some(path) = manifest {
		cmd.arg("--manifest-path").arg(path);
	}
	let built = cmd.args(args).stderr(Stdio::inherit()).output()?;
	if !built.status.success() {
		return Err(format!("cargo test --no-run failed ({})", built.status).into());
	}
	let trace = dir.join(format!("trace-{}", std::process::id()));
	fs::File::create_new(&trace)?;
	let result = sweep.tests(&built.stdout, &trace);
	fs::remove_file(trace)?;
	result
}

// Compile the exact helper this driver ships, independent of the consumer's
// manifest. The content key invalidates Cargo's dep-info after a driver edit.
fn build_runtime(dir: &Path, exe: &Path) -> Result<PathBuf> {
	let mut key = DefaultHasher::new();
	fs::read(exe)?.hash(&mut key);
	let dir = dir.join(format!("runtime-{:016x}", key.finish()));
	let lib = dir.join("librust2_cancel_runtime.rlib");
	if !lib.exists() {
		fs::create_dir_all(&dir)?;
		let tmp = dir.join(format!("tmp-{}.rlib", std::process::id()));
		let mut rustc = Command::new("rustc")
			.args([
				"--crate-type=rlib",
				"--crate-name=rust2_cancel_runtime",
				"--edition=2024",
				"-",
				"-o",
			])
			.arg(&tmp)
			.stdin(Stdio::piped())
			.spawn()?;
		rustc
			.stdin
			.take()
			.expect("piped")
			.write_all(include_bytes!("../../../../cancel/src/lib.rs"))?;
		if !rustc.wait()?.success() {
			return Err("building cancellation runtime failed".into());
		}
		fs::rename(tmp, &lib)?;
	}
	Ok(lib)
}

impl Sweep<'_> {
	fn tests(&self, messages: &[u8], trace: &Path) -> Result<()> {
		let mut ran = 0;
		let mut failures = 0;
		let mut replays = 0;
		for line in messages.split(|b| *b == b'\n').filter(|s| !s.is_empty()) {
			let msg: Value = serde_json::from_slice(line)?;
			let Some(exe) = msg["executable"].as_str() else {
				continue;
			};
			if msg["profile"]["test"] != true {
				continue;
			}
			let cwd = Path::new(msg["manifest_path"].as_str().ok_or("missing manifest path")?)
				.parent()
				.ok_or("package directory")?;
			let mut test = Command::new(exe);
			test.current_dir(cwd);
			let list = test.args(["--list", "-Zunstable-options", "--format=json"]).output()?;
			if !list.status.success() {
				return Err(format!("listing {exe}: {}", String::from_utf8_lossy(&list.stderr)).into());
			}
			for line in std::str::from_utf8(&list.stdout)?.lines() {
				let entry: Value = serde_json::from_str(line)?;
				if entry["type"] != "test" || entry["ignore"] == true {
					continue;
				}
				let name = entry["name"].as_str().ok_or("libtest omitted test name")?;
				if self.filter.is_some_and(|s| !name.contains(s)) {
					continue;
				}
				let mut test = Command::new(exe);
				test.current_dir(cwd)
					.args(["--exact", name, "--nocapture"])
					.env("RUST2_CANCEL_TRACE", trace)
					.env_remove("RUST2_CANCEL_TARGET")
					.env_remove("RUST2_CANCEL_EXHAUSTIVE")
					.env_remove("RUST2_CANCEL_LIMIT");
				if self.exhaustive {
					test.env("RUST2_CANCEL_EXHAUSTIVE", "1");
				}
				if let Some(max) = self.max {
					test.env("RUST2_CANCEL_LIMIT", max.to_string());
				}
				ran += 1;
				match self.sweep(&mut test, name, trace)? {
					Some(count) => replays += count,
					None => failures += 1,
				}
			}
		}
		if ran == 0 {
			return Err("no matching tests".into());
		}
		println!("{ran} tests, {failures} failed, {replays} successful teardown replays");
		if failures == 0 {
			Ok(())
		} else {
			Err("cancellation sweep failed".into())
		}
	}

	fn sweep(&self, test: &mut Command, name: &str, trace: &Path) -> Result<Option<usize>> {
		fs::write(trace, "")?;
		let discovered = test.output()?;
		if !discovered.status.success() {
			eprintln!(
				"{name} discovery failed ({}): {}{}",
				discovered.status,
				String::from_utf8_lossy(&discovered.stdout),
				String::from_utf8_lossy(&discovered.stderr)
			);
			return Ok(None);
		}
		let boundaries = fs::read_to_string(trace)?;
		let mut count = 0;
		let mut success = true;
		for line in boundaries.lines().take(self.max.unwrap_or(usize::MAX)) {
			let (key, _) = line.split_once(' ').ok_or("invalid boundary trace")?;
			println!("{name} boundary {line}");
			fs::write(trace, "")?;
			let replay = test.env("RUST2_CANCEL_TARGET", key).output()?;
			let actual = fs::read_to_string(trace)?;
			if !replay.status.success() || actual.trim_end() != line {
				let reason = if actual.is_empty() {
					"not reached"
				} else if actual.trim_end() != line {
					"changed"
				} else {
					"teardown failed"
				};
				eprintln!(
					"{name} boundary {line} {reason} ({}): {actual}{}{}",
					replay.status,
					String::from_utf8_lossy(&replay.stdout),
					String::from_utf8_lossy(&replay.stderr)
				);
				success = false;
			} else {
				count += 1;
			}
		}
		Ok(success.then_some(count))
	}
}
