//! Build once, then isolate each libtest discovery and each teardown in a new process.
use std::collections::BTreeMap;
use std::error::Error;
use std::fs;
use std::hash::{BuildHasher, DefaultHasher, Hash, Hasher};
use std::io::{Read, Write};
use std::num::NonZeroUsize;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitStatus, Stdio};

use rust2_driver::cargo::{self, Wrap};
use serde_json::Value;

type Result<T> = std::result::Result<T, Box<dyn Error>>;

const USAGE: &str = "rust2-cancel [--manifest-path PATH] [--filter SUBSTRING] [--first-only] [--max-boundaries N] [-- CARGO_TEST_ARGS...]
Replay every pending poll, or just the first per span chain with --first-only.
--max-boundaries N caps replays per test and per semantic check (default 64, minimum 1).";

struct Sweep<'a> {
	filter: Option<&'a str>,
	first_only: bool,
	max: NonZeroUsize,
}

pub fn run(args: &[String]) -> Result<()> {
	let mut args = args.iter().map(String::as_str);
	let mut sweep = Sweep {
		filter: None,
		first_only: false,
		max: NonZeroUsize::new(64).unwrap(),
	};
	let mut manifest = None;
	while let Some(arg) = args.next() {
		match arg {
			"--manifest-path" => manifest = Some(Path::new(args.next().ok_or(USAGE)?)),
			"--filter" => sweep.filter = Some(args.next().ok_or(USAGE)?),
			"--first-only" => sweep.first_only = true,
			"--max-boundaries" => sweep.max = args.next().ok_or(USAGE)?.parse()?,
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
		let mut compiler = Command::new(exe);
		Wrap::Workspace.apply(&mut compiler, exe);
		let mut rustc = compiler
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
		let messages = messages
			.split(|b| *b == b'\n')
			.filter(|line| line.starts_with(b"{"))
			.map(serde_json::from_slice::<Value>)
			.collect::<std::result::Result<Vec<_>, _>>()?;
		let library_path = if cfg!(windows) {
			"PATH"
		} else if cfg!(target_os = "macos") {
			"DYLD_FALLBACK_LIBRARY_PATH"
		} else {
			"LD_LIBRARY_PATH"
		};
		for msg in &messages {
			let Some(exe) = msg["executable"].as_str() else {
				continue;
			};
			if msg["profile"]["test"] != true {
				continue;
			}
			let cwd = Path::new(msg["manifest_path"].as_str().ok_or("missing manifest path")?)
				.parent()
				.ok_or("package directory")?;
			let env_path = Path::new(exe).with_extension("cancel-env");
			if !env_path.exists() {
				eprintln!("skipping non-libtest target {exe}");
				continue;
			}
			let mut sidecar: Value = serde_json::from_slice(&fs::read(env_path)?)?;
			let mut vars: BTreeMap<String, String> = serde_json::from_value(sidecar["vars"].take())?;
			let unguarded: BTreeMap<String, String> = serde_json::from_value(sidecar["unguarded"].take())?;
			let out = Path::new(exe).parent().ok_or("test directory")?;
			// Cargo can put test binaries under either deps/ or
			// build/<package>/<hash>/out/ with the per-unit layout.
			let profile = if out.ends_with("out") {
				out.ancestors().find(|p| p.ends_with("build")).and_then(Path::parent)
			} else {
				out.parent()
			}
			.ok_or("profile directory")?;
			let mut paths = vec![out.to_owned(), profile.to_owned()];
			for script in &messages {
				if script["reason"] != "build-script-executed" {
					continue;
				}
				// A package may also be built for the host as a build dependency.
				if script["package_id"] == msg["package_id"]
					&& Path::new(script["out_dir"].as_str().ok_or("missing script output directory")?)
						.starts_with(profile)
				{
					vars.extend(serde_json::from_value::<Vec<(String, String)>>(script["env"].clone())?);
				}
				if let Some(linked) = script["linked_paths"].as_array() {
					for path in linked.iter().filter_map(Value::as_str) {
						let path = Path::new(path.split_once('=').map_or(path, |(_, path)| path));
						if path.starts_with(profile) {
							paths.push(path.to_owned());
						}
					}
				}
			}
			if let Some(inherited) = std::env::var_os(library_path) {
				paths.extend(std::env::split_paths(&inherited));
			}
			let paths = std::env::join_paths(paths)?;
			let command = || {
				let mut cmd = Command::new(exe);
				cmd.current_dir(cwd).envs(&vars).env(library_path, &paths);
				cmd
			};
			let list = command()
				.args([
					"--list",
					"-Zunstable-options",
					"--exclude-should-panic",
					"--format=json",
				])
				.output()?;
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
				if let Some(site) = unguarded.get(name) {
					eprintln!(
						"{name} cannot guard the executor call at {site}. Use a single final executor call that takes ownership of the future and returns () or Result<(), E>"
					);
					ran += 1;
					failures += 1;
					continue;
				}
				let mut test = command();
				let seed = std::env::var("KIO_SIM_SEED").unwrap_or_else(|_| {
					std::collections::hash_map::RandomState::new()
						.hash_one(name)
						.to_string()
				});
				test.args(["--exact", name, "--nocapture"])
					.env("KIO_SIM_SEED", &seed)
					.env("RUST2_CANCEL_TRACE", trace)
					.env("RUST2_CANCEL_TEST", name)
					.env_remove("RUST2_CANCEL_TARGET")
					.env("RUST2_CANCEL_LIMIT", self.max.to_string());
				if self.first_only {
					test.env_remove("RUST2_CANCEL_EXHAUSTIVE");
				} else {
					test.env("RUST2_CANCEL_EXHAUSTIVE", "1");
				}
				ran += 1;
				match self.sweep(&mut test, name, trace, &seed)? {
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

	fn sweep(&self, test: &mut Command, name: &str, trace: &Path, seed: &str) -> Result<Option<usize>> {
		fs::write(trace, "")?;
		let (discovered, log) = run_test(test, trace)?;
		if !discovered.success() {
			eprintln!(
				"{name} discovery failed (seed {seed}) ({discovered}): {}",
				diagnostics(log)?
			);
			return Ok(None);
		}
		let boundaries = fs::read_to_string(trace)?;
		let mut count = 0;
		let mut success = true;
		for line in boundaries.lines().take(self.max.get()) {
			let (key, _) = line.split_once(' ').ok_or("invalid boundary trace")?;
			println!("{name} boundary {line} (seed {seed})");
			fs::write(trace, "")?;
			let (replay, log) = run_test(test.env("RUST2_CANCEL_TARGET", key), trace)?;
			let actual = fs::read_to_string(trace)?;
			if !replay.success() || actual.trim_end() != line {
				let reason = if actual.is_empty() {
					"not reached"
				} else if actual.trim_end() != line {
					"changed"
				} else {
					"teardown failed"
				};
				eprintln!(
					"{name} boundary {line} {reason} (seed {seed}) ({replay}): {actual}{}",
					diagnostics(log)?
				);
				success = false;
			} else {
				count += 1;
			}
		}
		Ok(success.then_some(count))
	}
}

// Descendants can inherit both streams and outlive libtest. A fresh unlinked
// file lets us wait for just libtest, without waiting for pipe EOF or mixing
// late writes into another replay. Read through an independent file offset.
fn run_test(test: &mut Command, trace: &Path) -> Result<(ExitStatus, fs::File)> {
	let path = trace.with_extension(format!(
		"log-{}",
		std::collections::hash_map::RandomState::new().hash_one(())
	));
	let writer = fs::File::create_new(&path)?;
	let reader = fs::File::open(&path)?;
	fs::remove_file(path)?;
	let status = test
		.stdin(Stdio::null())
		.stdout(writer.try_clone()?)
		.stderr(writer)
		.status()?;
	Ok((status, reader))
}

fn diagnostics(log: fs::File) -> Result<String> {
	let mut bytes = Vec::new();
	let len = log.metadata()?.len();
	log.take(len).read_to_end(&mut bytes)?;
	Ok(String::from_utf8_lossy(&bytes).into_owned())
}
