//! The command line: check the workspace with this binary as rustc, which lints the
//! selected packages' crates as it compiles them.

use std::collections::{BTreeMap, HashSet};
use std::hash::{DefaultHasher, Hash, Hasher};
use std::io::{BufRead, BufReader, IsTerminal};
use std::path::PathBuf;
use std::process::{ExitCode, Stdio};

use serde_json::Value;

use rust2_driver::cargo::Wrap;

use crate::job::{KEY, Mode};
use crate::profile::{Crate, NOTE, Report};

const USAGE: &str =
	"usage: rust2-lite [--deny-async | --profile [--json]] [--manifest-path <Cargo.toml>] [-- <cargo args>]

Checks the selected packages' crates against rust-lite's compile-CPU rules, as rustc
lints, each a `rust_lite::` lint at deny level with a source span. Test targets are not
linted. Cargo args select what to check, as for `cargo check`, --workspace by default;
cargo's own workspace dependencies of a selected package compile unlinted.

A violation prints as a warning, so every dependent crate still checks, and then on stdout
as `<file>:<line>:<column>: <lint>`; the run fails on any.

--deny-async also denies async code in the selected crates: `async fn`, `async {}`,
`async ||`, and a hand-written `-> impl Future`, for a poll-first core crate.

--profile lints nothing: it reports what the selected crates monomorphize, as rustc
collects it for codegen, ranked by MIR statements (a proxy for LLVM IR and its optimizing
CPU): the profiled crates, the crates defining their generic code, and the top generic
functions and async state machines, each with its definition, the crates instantiating it,
its call sites, and the `rust_lite` lint whose fix removes it, if one applies. --json prints
every row as JSON instead.

A crate allows a lint where it is justified, as stock rustc reads it too:

    #[cfg_attr(rust_lite_lint, allow(rust_lite::generic_boundary, reason = \"...\"))]

with `rust_lite_lint` declared in its Cargo.toml:

    [lints.rust]
    unexpected_cfgs = { level = \"warn\", check-cfg = [\"cfg(rust_lite_lint)\"] }";

pub(crate) fn run(args: &[String]) -> ExitCode {
	match try_run(args) {
		Ok(code) => code,
		Err(err) => {
			eprintln!("rust2-lite: {err}");
			ExitCode::FAILURE
		}
	}
}

struct Args {
	mode: Mode,
	json: bool,
	manifest: Option<PathBuf>,
	cargo: Vec<String>,
}

fn parse(args: &[String]) -> Result<Option<Args>, String> {
	let mut mode = None;
	let mut json = false;
	let mut manifest = None;
	let mut cargo = None;
	let mut rest = args;
	while let [arg, tail @ ..] = rest {
		rest = tail;
		match arg.as_str() {
			"--deny-async" | "--profile" => {
				if mode.is_some() {
					return Err(format!("pass one of --deny-async and --profile, once\n\n{USAGE}"));
				}
				mode = Some(match arg.as_str() {
					"--profile" => Mode::Profile,
					_ => Mode::DenyAsync,
				});
			}
			"--json" => json = true,
			"--manifest-path" => {
				let [value, tail @ ..] = rest else {
					return Err(format!("{arg} needs a value\n\n{USAGE}"));
				};
				rest = tail;
				if manifest.is_some() {
					return Err(format!("{arg} is given twice\n\n{USAGE}"));
				}
				manifest = Some(std::path::absolute(value).map_err(|err| format!("resolving {value}: {err}"))?);
			}
			"--" => {
				cargo = Some(rest.to_vec());
				break;
			}
			"-h" | "--help" => {
				println!("{USAGE}");
				return Ok(None);
			}
			_ => return Err(format!("unexpected argument {arg}\n\n{USAGE}")),
		}
	}
	let mode = mode.unwrap_or(Mode::Boundary);
	if json && mode != Mode::Profile {
		return Err(format!("--json needs --profile\n\n{USAGE}"));
	}
	let mut cargo = cargo.unwrap_or_default();
	// Cargo takes `--exclude` only with `--workspace`, which it then still needs.
	let selects = |a: &String| {
		matches!(a.as_str(), "-p" | "--package" | "--workspace" | "--all")
			|| a.starts_with("--package=")
			|| (a.starts_with("-p") && !a.starts_with("--"))
	};
	if !cargo.iter().any(selects) {
		cargo.insert(0, "--workspace".into());
	}
	if cargo.iter().any(|a| a.starts_with("--message-format")) {
		return Err(format!("rust2-lite sets cargo's --message-format itself\n\n{USAGE}"));
	}
	// Its own target directory is found from the manifest, which cargo alone would not see.
	if cargo
		.iter()
		.any(|a| a == "--manifest-path" || a.starts_with("--manifest-path="))
	{
		return Err(format!("pass --manifest-path before --, to rust2-lite\n\n{USAGE}"));
	}
	Ok(Some(Args {
		mode,
		json,
		manifest,
		cargo,
	}))
}

fn try_run(args: &[String]) -> Result<ExitCode, String> {
	let Some(args) = parse(args)? else {
		return Ok(ExitCode::SUCCESS);
	};
	let exe = std::env::current_exe().map_err(|err| format!("finding this executable: {err}"))?;
	// A profile compiles every crate through the driver, with more MIR than a check's, in a
	// target directory of its own.
	let (tool, wrap) = match args.mode {
		Mode::Profile => ("rust2-lite-profile", Wrap::All),
		Mode::Boundary | Mode::DenyAsync => ("rust2-lite", Wrap::Workspace),
	};
	let target_dir = rust2_driver::cargo::target_dir(tool, args.manifest.as_deref())?;
	let mut cmd = rust2_driver::cargo::command();
	wrap.apply(&mut cmd, &exe);
	// Cargo reruns a crate's lint when the key changes, as the wrapper declares it rustc read
	// it: a new mode, a new build of this binary, whose rules may differ, or a new selection,
	// which decides whether a member is linted at all.
	let mut selection = DefaultHasher::new();
	(&args.manifest, &args.cargo).hash(&mut selection);
	cmd.env(
		KEY,
		format!(
			"{}:{:016x}:{:016x}",
			args.mode.name(),
			identity(&exe)?,
			selection.finish()
		),
	)
	.arg("check")
	.arg("--target-dir")
	.arg(&target_dir)
	// One crate's compile error stops no other crate's lint.
	.arg("--keep-going");
	if let Some(manifest) = &args.manifest {
		cmd.arg("--manifest-path").arg(manifest);
	}
	let color = std::io::stderr().is_terminal();
	let mut child = cmd
		.arg(match color {
			true => "--message-format=json-diagnostic-rendered-ansi",
			false => "--message-format=json",
		})
		.args(&args.cargo)
		.stdout(Stdio::piped())
		.spawn()
		.map_err(|err| format!("running cargo: {err}"))?;
	let stdout = child.stdout.take().expect("piped");
	let mut violations = Vec::new();
	// Each compiled unit's profile, the last it reported.
	let mut profiles = BTreeMap::new();
	// rust2_driver compiles a crate again when rustc would reuse metadata naming stale
	// sources, after the stopped session has reported, so cargo passes on, and then replays,
	// each of that crate's messages twice. A repeat is that, since rustc reports each once.
	let mut seen = HashSet::new();
	for line in BufReader::new(stdout).lines() {
		let line = line.map_err(|err| format!("reading cargo's output: {err}"))?;
		let Ok(message) = serde_json::from_str::<Value>(&line) else {
			continue;
		};
		if message["reason"] != "compiler-message" || !seen.insert(line.clone()) {
			continue;
		}
		let diagnostic = &message["message"];
		if let Some(profile) = diagnostic["message"].as_str().and_then(|m| m.strip_prefix(NOTE)) {
			let profile: Crate =
				serde_json::from_str(profile).map_err(|err| format!("reading a crate's profile: {err}: {line}"))?;
			let unit = (
				message["package_id"].to_string(),
				message["target"]["name"].to_string(),
				message["target"]["kind"].to_string(),
			);
			profiles.insert(unit, profile);
			continue;
		}
		if let Some(rendered) = diagnostic["rendered"].as_str() {
			eprint!("{rendered}");
		}
		let Some(lint) = diagnostic["code"]["code"]
			.as_str()
			.filter(|c| c.starts_with("rust_lite::"))
		else {
			continue;
		};
		let spans = diagnostic["spans"].as_array().into_iter().flatten();
		for span in spans.filter(|s| s["is_primary"] == true) {
			let file = span["file_name"]
				.as_str()
				.ok_or_else(|| format!("cargo reported a span without a file: {line}"))?;
			violations.push(format!(
				"{file}:{}:{}: {lint}",
				span["line_start"], span["column_start"]
			));
		}
	}
	let status = child.wait().map_err(|err| format!("running cargo: {err}"))?;
	if args.mode == Mode::Profile {
		let crates: Vec<Crate> = profiles.into_values().collect();
		let report = Report::new(&crates);
		match args.json {
			true => println!(
				"{}",
				serde_json::to_string_pretty(&report).map_err(|err| format!("printing the profile: {err}"))?
			),
			false => print!("{}", report.text()),
		}
		return match status.success() {
			true => Ok(ExitCode::SUCCESS),
			false => {
				eprintln!("rust2-lite: cargo failed");
				Ok(ExitCode::FAILURE)
			}
		};
	}
	for violation in &violations {
		println!("{violation}");
	}
	match (status.success(), violations.len()) {
		(true, 0) => Ok(ExitCode::SUCCESS),
		(true, n) => {
			eprintln!("rust2-lite: {n} violations");
			Ok(ExitCode::FAILURE)
		}
		(false, n) => {
			eprintln!("rust2-lite: cargo failed, after {n} violations");
			Ok(ExitCode::FAILURE)
		}
	}
}

/// A hash of this binary's bytes, which changes with its rules.
fn identity(exe: &std::path::Path) -> Result<u64, String> {
	let bytes = std::fs::read(exe).map_err(|err| format!("reading {}: {err}", exe.display()))?;
	let mut hasher = DefaultHasher::new();
	bytes.hash(&mut hasher);
	Ok(hasher.finish())
}
