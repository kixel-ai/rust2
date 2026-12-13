//! Run unit tests in a safe MIR interpreter on the pinned compiler.

#![feature(rustc_private, formatting_options)]
#![forbid(unsafe_code)]

extern crate rustc_abi;
extern crate rustc_attr_ir;
extern crate rustc_borrowck;
extern crate rustc_driver;
extern crate rustc_hir;
extern crate rustc_interface;
extern crate rustc_middle;
extern crate rustc_session;
extern crate rustc_span;

mod arena;
mod compiler;
mod tracing;
mod vm;

use std::env;
use std::path::PathBuf;
use std::process::{Command, ExitCode};

use rust2_driver::{launch, rustc};
use rustc_session::config::host_tuple;

const USAGE: &str = "rust2-vm test [--yolo [--prove]] [--filter <substr>] [--json] [--save-args <path> | --args-file <path>]\nrust2-vm check [--json]";

/// Which analysis must finish before reporting success.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Mode {
	/// Validate all tests without executing them.
	Check,
	/// Execute after full Rust analysis.
	Test,
	/// Execute only the selected call graph, skipping borrow checking where possible.
	Yolo,
	/// Run tests first and finish full analysis on the same compiler session on success.
	Prove,
}

/// Run a single test crate with rustc arguments, including argv[0].
pub fn run(args: &[String], mode: Mode, filter: &str, json: bool) -> ExitCode {
	compiler::run(args, mode, filter, json)
}

/// Run the CLI, Cargo wrapper, or vango version probe.
pub fn main() -> ExitCode {
	let args: Vec<_> = env::args().collect();
	if args.get(1).is_some_and(|a| a == "-vV") {
		return rustc_driver::catch_with_exit_code(|| {
			rustc_driver::compiler_entrypoint(&args, &mut rustc_driver::TimePassesCallbacks::default())
		});
	}
	let result = if let Some(rustc::Invocation::Wrapper) = rustc::Invocation::detect(&args) {
		capture(&args[1..])
	} else {
		cli(&args[1..])
	};
	result.unwrap_or_else(|err| {
		eprintln!("rust2-vm: {err}");
		ExitCode::FAILURE
	})
}

type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;

fn cli(args: &[String]) -> Result<ExitCode> {
	let mut args = args.iter().map(String::as_str);
	let mut mode = match args.next() {
		Some("test") => Mode::Test,
		Some("check") => Mode::Check,
		Some("--help" | "-h") => {
			println!("{USAGE}");
			return Ok(ExitCode::SUCCESS);
		}
		_ => return Err(USAGE.into()),
	};
	let mut filter = "";
	let mut json = false;
	let mut save = None;
	let mut replay = None;
	while let Some(arg) = args.next() {
		match arg {
			"--json" => json = true,
			"--yolo" if mode == Mode::Test => mode = Mode::Yolo,
			"--prove" if mode == Mode::Yolo => mode = Mode::Prove,
			"--filter" if mode != Mode::Check => filter = args.next().ok_or(USAGE)?,
			"--save-args" if replay.is_none() => save = Some(args.next().ok_or(USAGE)?),
			"--args-file" if save.is_none() => replay = Some(args.next().ok_or(USAGE)?),
			"--" if save.is_none() && replay.is_none() => {
				let mut direct = vec!["rustc".to_owned()];
				direct.extend(args.map(String::from));
				return Ok(run(&direct, mode, filter, json));
			}
			_ => return Err(USAGE.into()),
		}
	}
	let (dir, argv): (PathBuf, Vec<String>) = if let Some(path) = replay {
		serde_json::from_slice(&std::fs::read(path)?)?
	} else {
		let invocation = prepare()?;
		if let Some(path) = save {
			std::fs::write(path, serde_json::to_vec(&invocation)?)?;
		}
		invocation
	};
	if argv.is_empty() {
		return Err("empty rustc invocation".into());
	}
	if dir != env::current_dir()? {
		let mut child = Command::new(env::current_exe()?);
		child
			.current_dir(dir)
			.arg(if mode == Mode::Check { "check" } else { "test" });
		if matches!(mode, Mode::Yolo | Mode::Prove) {
			child.arg("--yolo");
		}
		if mode == Mode::Prove {
			child.arg("--prove");
		}
		if json {
			child.arg("--json");
		}
		if !filter.is_empty() {
			child.args(["--filter", filter]);
		}
		return Ok(if child.arg("--").args(&argv[1..]).status()?.success() {
			ExitCode::SUCCESS
		} else {
			ExitCode::FAILURE
		});
	}
	Ok(run(&argv, mode, filter, json))
}

fn prepare() -> Result<(PathBuf, Vec<String>)> {
	let tools = launch::Toolchain::resolve("rust2-vm")?;
	let host = host_tuple();
	let sysroot = launch::sysroot::test_sysroot("rust2-vm", host)?;
	let target = env::current_dir()?.join("target/rust2-vm");
	std::fs::create_dir_all(&target)?;
	let staging = env::temp_dir().join(format!("rust2-vm-{}", std::process::id()));
	std::fs::create_dir(&staging)?;
	let path = staging.join("args.json");
	let environment = tools.env();
	let cargo = environment.iter().find(|(k, _)| *k == "CARGO").ok_or("missing Cargo")?;
	let status = Command::new(&cargo.1)
		.envs(environment.iter().cloned())
		.args(["check", "--tests", "--quiet", "--target", host, "--target-dir"])
		.arg(&target)
		.env_remove("RUSTC_WORKSPACE_WRAPPER")
		.env_remove("CARGO_BUILD_WARNINGS")
		.env("RUSTC_WRAPPER", env::current_exe()?)
		.env("RUST2_VM_ARGS", &path)
		.env(
			"CARGO_ENCODED_RUSTFLAGS",
			format!(
				"--sysroot\x1f{}\x1f-Zalways-encode-mir\x1f-Zmir-opt-level=0",
				sysroot.display()
			),
		)
		.status();
	let data = std::fs::read(&path);
	if data.is_ok() {
		std::fs::remove_file(&path)?;
	}
	std::fs::remove_dir(staging)?;
	if !status?.success() {
		return Err("Cargo failed to prepare the test crate".into());
	}
	Ok(serde_json::from_slice(&data.map_err(|_| "expected one test crate")?)?)
}

fn capture(args: &[String]) -> Result<ExitCode> {
	if env::var_os("CARGO_PRIMARY_PACKAGE").is_some() && args.iter().any(|a| a == "--test") {
		use std::io::Write;
		let path = env::var_os("RUST2_VM_ARGS").ok_or("missing capture path")?;
		let mut out = std::fs::File::create_new(path)?;
		out.write_all(&serde_json::to_vec(&(env::current_dir()?, args))?)?;
		return Ok(ExitCode::SUCCESS);
	}
	Ok(if Command::new(&args[0]).args(&args[1..]).status()?.success() {
		ExitCode::SUCCESS
	} else {
		ExitCode::FAILURE
	})
}
