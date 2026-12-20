//! Run unit tests in a safe MIR interpreter on the pinned compiler.

#![feature(rustc_private, formatting_options)]
#![forbid(unsafe_code)]

extern crate rustc_abi;
extern crate rustc_attr_ir;
extern crate rustc_driver;
extern crate rustc_hir;
extern crate rustc_infer;
extern crate rustc_interface;
extern crate rustc_middle;
extern crate rustc_session;
extern crate rustc_span;
extern crate rustc_trait_selection;

mod arena;
mod cache;
mod compiler;
mod tracing;
mod vm;

use std::env;
use std::path::PathBuf;
use std::process::{Command, ExitCode};

use rust2_driver::{launch, rustc};
use rustc_session::config::host_tuple;

const USAGE: &str = "rust2-vm test [<substr>]... [--skip <substr>]... [--json]\nrust2-vm check [--json]\nCargo capture selects the package’s library unit tests.";

/// Whether to execute the validated tests.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Mode {
	/// Validate all tests without executing them.
	Check,
	/// Execute after full Rust analysis.
	Test,
}

/// Run a single test crate with rustc arguments, including argv[0].
pub fn run(args: &[String], mode: Mode, filter: &str, json: bool) -> ExitCode {
	compiler::run(
		args,
		mode,
		&Selection {
			include: vec![filter],
			..Selection::default()
		},
		json,
	)
}

/// Run the CLI, Cargo wrapper, or vango version probe.
pub fn main() -> ExitCode {
	let args: Vec<_> = env::args().collect();
	if args.get(1).is_some_and(|a| a == "-vV") {
		return rustc_driver::catch_with_exit_code(|| {
			rustc_driver::compiler_entrypoint(&args, &mut rustc_driver::TimePassesCallbacks::default())
		});
	}
	let result = if let Some(invocation) = rustc::Invocation::detect(&args) {
		if matches!(
			invocation,
			rustc::Invocation::Workspace { .. } | rustc::Invocation::Wrapper
		) && env::var_os("CARGO_PRIMARY_PACKAGE").is_some()
			&& env::var_os("RUST2_VM_ARGS").is_some()
		{
			let expanded = rustc_driver::args::arg_expand_all(
				&rustc_session::EarlyDiagCtxt::new(rustc_session::config::ErrorOutputType::default()),
				&args[2..],
			);
			if expanded.iter().any(|a| a == "--test") {
				capture([vec![args[1].clone()], expanded].concat())
			} else {
				return invocation.run("rust2-vm", args, |_, _| Ok(None));
			}
		} else {
			return invocation.run("rust2-vm", args, |_, _| Ok(None));
		}
	} else {
		cli(&args[1..])
	};
	result.unwrap_or_else(|err| {
		eprintln!("rust2-vm: {err}");
		ExitCode::FAILURE
	})
}

type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;

#[derive(Default, serde::Serialize)]
struct Selection<'a> {
	include: Vec<&'a str>,
	exclude: Vec<&'a str>,
	#[serde(skip)]
	vango: Option<(&'a str, &'a str)>,
}

#[derive(serde::Serialize)]
struct VmToolchain {
	protocol: u32,
	rustc: PathBuf,
	sysroot: PathBuf,
	rustc_version: String,
}
impl Selection<'_> {
	fn matches(&self, name: &str) -> bool {
		(self.include.is_empty() || self.include.iter().any(|s| name.contains(s)))
			&& !self.exclude.iter().any(|s| name.contains(s))
	}
}

fn cli(args: &[String]) -> Result<ExitCode> {
	let mut args = args.iter().map(String::as_str);
	let mut filter = Selection::default();
	let mut command = args.next();
	if command == Some("--vango") {
		filter.vango = Some((args.next().ok_or(USAGE)?, args.next().ok_or(USAGE)?));
		command = args.next();
	}
	let mode = match command {
		Some("--print-mir-toolchain") if args.len() == 0 => {
			let rustc = launch::Toolchain::resolve("rust2-vm")?.bin("rustc");
			let version = Command::new(&rustc).arg("-vV").output()?;
			if !version.status.success() {
				return Err("rustc -vV failed".into());
			}
			let linked = Command::new(env::current_exe()?).arg("-vV").output()?;
			if !linked.status.success() || linked.stdout != version.stdout {
				return Err("rust2-vm is linked to a different rustc than its RUST2_TOOLCHAIN".into());
			}
			let root = launch::sysroot::test_sysroot("rust2-vm", host_tuple())?;
			println!(
				"{}",
				serde_json::to_string(&VmToolchain {
					protocol: 1,
					rustc,
					sysroot: root,
					rustc_version: String::from_utf8(version.stdout)?,
				})?
			);
			return Ok(ExitCode::SUCCESS);
		}
		Some("test") => Mode::Test,
		Some("check") => Mode::Check,
		Some("--help" | "-h") => {
			println!("{USAGE}");
			return Ok(ExitCode::SUCCESS);
		}
		_ => return Err(USAGE.into()),
	};
	let mut json = false;

	while let Some(arg) = args.next() {
		match arg {
			"--json" => json = true,
			_ if mode != Mode::Check && !arg.starts_with('-') => filter.include.push(arg),
			"--skip" if mode != Mode::Check => filter.exclude.push(args.next().ok_or(USAGE)?),
			"--" => {
				let mut direct = vec!["rustc".to_owned()];
				direct.extend(args.map(String::from));
				return Ok(compiler::run(&direct, mode, &filter, json));
			}
			_ => return Err(USAGE.into()),
		}
	}
	if filter.vango.is_some() {
		return Err(USAGE.into());
	}
	let (dir, argv, vars) = prepare()?;
	if argv.is_empty() {
		return Err("empty rustc invocation".into());
	}
	if !vars.is_empty() || dir != env::current_dir()? {
		let mut child = Command::new(env::current_exe()?);
		child
			.current_dir(dir)
			.envs(vars)
			.arg(if mode == Mode::Check { "check" } else { "test" });
		if json {
			child.arg("--json");
		}
		child.args(filter.include);
		for item in filter.exclude {
			child.args(["--skip", item]);
		}
		return Ok(if child.arg("--").args(&argv[1..]).status()?.success() {
			ExitCode::SUCCESS
		} else {
			ExitCode::FAILURE
		});
	}
	Ok(compiler::run(&argv, mode, &filter, json))
}

// Cargo can reuse a checked dependency. It must never consider the intercepted
// crate fresh, so the driver writes its own metadata outside Cargo's output.
type Captured = (PathBuf, Vec<String>, std::collections::BTreeMap<String, String>);

fn prepare() -> Result<Captured> {
	let tools = launch::Toolchain::resolve("rust2-vm")?;
	let host = host_tuple();
	let sysroot = launch::sysroot::test_sysroot("rust2-vm", host)?;
	let target = env::current_dir()?.join("target/rust2-vm");
	let output = target.join("replay");
	std::fs::create_dir_all(&output)?;
	let path = target.join(format!("args-{}.json", std::process::id()));
	let environment = tools.env();
	let cargo = environment.iter().find(|(k, _)| *k == "CARGO").ok_or("missing Cargo")?;
	let mut command = Command::new(&cargo.1);
	command
		.envs(environment.iter().cloned())
		.args([
			"check",
			"--lib",
			"--profile",
			"test",
			"--quiet",
			"--message-format=json-render-diagnostics",
			"--target",
			host,
			"--target-dir",
		])
		.arg(&target)
		.env_remove("CARGO_BUILD_WARNINGS")
		.env_remove("OUT_DIR")
		.env("RUST2_VM_ARGS", &path)
		// Profile flags compose with Cargo's configured target flags. Host
		// tools (build scripts and proc macros) still link against native std.
		.env("CARGO_UNSTABLE_PROFILE_RUSTFLAGS", "true")
		.args(["--config", "profile.test.build-override.rustflags=[]", "--config"])
		.arg(format!(
			r#"profile.test.rustflags=["--sysroot", {}, "-Zalways-encode-mir", "-Zmir-opt-level=0"]"#,
			serde_json::to_string(&sysroot)?
		));
	rust2_driver::cargo::Wrap::Workspace.apply(&mut command, &launch::exe()?);
	let messages = command.stderr(std::process::Stdio::inherit()).output()?;
	let data = std::fs::read(&path);
	if data.is_ok() {
		std::fs::remove_file(&path)?
	}
	if !messages.status.success() {
		return Err("Cargo failed to prepare the test crate".into());
	}
	let (dir, mut args, mut vars): Captured = serde_json::from_slice(&data.map_err(|_| "expected one test crate")?)?;
	// Match Cargo's build-script output to this exact compilation unit.
	// This also works for fresh build scripts and keeps dependency envs separate.
	if let Some(out) = vars.get("OUT_DIR") {
		let mut found = None;
		for line in std::str::from_utf8(&messages.stdout)?.lines() {
			let mut message: serde_json::Value = serde_json::from_str(line)?;
			if message["reason"] == "build-script-executed" && message["out_dir"].as_str() == Some(out) {
				found = Some(serde_json::from_value::<Vec<(String, String)>>(message["env"].take())?);
			}
		}
		vars.extend(found.ok_or("missing build-script output for the test crate")?);
	}
	let index = args
		.iter()
		.position(|s| s == "--out-dir")
		.ok_or("missing Cargo output directory")?;
	args[index + 1] = output.to_str().ok_or("non-UTF-8 output directory")?.to_owned();
	// Cargo consumes rustc's JSON stream. Replays report their own diagnostics.
	args.retain(|a| !a.starts_with("--error-format=") && !a.starts_with("--json="));
	Ok((dir, args, vars))
}

fn capture(args: Vec<String>) -> Result<ExitCode> {
	use std::io::Write;
	let path = env::var_os("RUST2_VM_ARGS").ok_or("missing capture path")?;
	let mut out = std::fs::File::create_new(path).map_err(|e| match e.kind() {
		std::io::ErrorKind::AlreadyExists => "expected one test crate, found multiple test targets".to_owned(),
		_ => e.to_string(),
	})?;
	// Keep the package's compile-time env! inputs without serializing the
	// caller's process environment or Cargo registry credentials.
	let mut vars = std::collections::BTreeMap::new();
	for (key, value) in env::vars_os() {
		let Some(key) = key.to_str() else { continue };
		if key.starts_with("CARGO_PKG_")
			|| matches!(
				key,
				"CARGO_MANIFEST_DIR" | "CARGO_MANIFEST_PATH" | "CARGO_CRATE_NAME" | "CARGO_BIN_NAME" | "OUT_DIR"
			) {
			vars.insert(
				key.to_owned(),
				value.into_string().map_err(|_| format!("non-UTF-8 value for {key}"))?,
			);
		}
	}
	out.write_all(&serde_json::to_vec(&(env::current_dir()?, args, vars))?)?;
	Ok(ExitCode::SUCCESS)
}
