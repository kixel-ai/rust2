//! `rust2-release`: plan a Rust workspace's next release from git history and crates.io.

mod api;
mod archive;
mod detect;
mod external;
mod index;
mod plan;
mod rustdoc;
mod solve;
mod workspace;

use std::path::PathBuf;
use std::process::ExitCode;

use anyhow::{Context, Result, bail};

const USAGE: &str = "usage: rust2-release plan [--json] [--manifest-path PATH] [--index URL|DIR]

Plan each publishable crate's next version from its changes since its latest crates.io release.

  --json                print the plan as JSON
  --manifest-path PATH  the workspace's Cargo.toml (default: the one around the current directory)
  --index URL|DIR       a sparse index to read published versions from (default: crates.io's)";

fn main() -> ExitCode {
	if let Some(inner) = std::env::var_os(rustdoc::CAP_LINTS) {
		rustdoc::cap_lints(inner);
	}
	match run(std::env::args().skip(1).collect()) {
		Ok(()) => ExitCode::SUCCESS,
		Err(e) => {
			eprintln!("error: {e:#}");
			ExitCode::FAILURE
		}
	}
}

fn run(args: Vec<String>) -> Result<()> {
	let mut args = args.into_iter();
	match args.next().as_deref() {
		Some("plan") => {}
		Some("-h" | "--help") => {
			println!("{USAGE}");
			return Ok(());
		}
		_ => bail!("{USAGE}"),
	}
	let (mut json, mut manifest, mut index) = (false, None, index::CRATES_IO.to_string());
	while let Some(arg) = args.next() {
		match arg.as_str() {
			"--json" => json = true,
			"--manifest-path" => manifest = Some(PathBuf::from(args.next().context("--manifest-path takes a path")?)),
			"--index" => index = args.next().context("--index takes a URL or directory")?,
			other => bail!("unknown argument {other}\n{USAGE}"),
		}
	}
	let plan = plan::plan(manifest.as_deref(), &index::Index::new(&index)?)?;
	if json {
		println!("{}", serde_json::to_string_pretty(&plan)?);
	} else {
		print!("{}", plan.summary());
	}
	Ok(())
}
