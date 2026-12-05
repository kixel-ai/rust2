//! `rust2-release`: plan, bump, and publish a Rust workspace's next release.

mod api;
mod archive;
mod bump;
mod detect;
mod external;
mod git;
mod index;
mod plan;
mod publish;
mod rustdoc;
mod solve;
mod workspace;

use std::path::PathBuf;
use std::process::ExitCode;

use anyhow::{Context, Result, bail};

const USAGE: &str = "usage: rust2-release plan [--json] [--manifest-path PATH] [--index URL|DIR]
       rust2-release bump [--json] [--manifest-path PATH] [--index URL|DIR]
       rust2-release publish [--commit REV] [--notes FILE] [--manifest-path PATH] [--index URL] [NAME@VERSION...]

plan     plan each publishable crate's next version from its changes since its latest crates.io release
bump     apply the plan to the manifests and Cargo.lock, run post-bump, and package each crate to publish
publish  upload, tag, and release each crate of the release commit not yet released, in dependency order

  --json                print the plan as JSON
  --manifest-path PATH  the workspace's Cargo.toml (default: the one around the current directory)
  --index URL|DIR       a sparse index to read published versions from (default: crates.io's)
  --commit REV          the release commit to publish (default: HEAD)
  --notes FILE          text each new GitHub Release opens with, before GitHub's generated notes
  NAME@VERSION          a recorded batch to publish, each member's version at the commit (default:
                        each crate at the commit not yet released from it)";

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
	let command = match args.next().as_deref() {
		Some(command @ ("plan" | "bump" | "publish")) => command.to_string(),
		Some("-h" | "--help") => {
			println!("{USAGE}");
			return Ok(());
		}
		_ => bail!("{USAGE}"),
	};
	let (mut json, mut manifest, mut index) = (false, None, index::CRATES_IO.to_string());
	let (mut commit, mut notes, mut batch) = (None, None, Vec::new());
	while let Some(arg) = args.next() {
		match (command.as_str(), arg.as_str()) {
			("plan" | "bump", "--json") => json = true,
			(_, "--manifest-path") => {
				manifest = Some(PathBuf::from(args.next().context("--manifest-path takes a path")?))
			}
			(_, "--index") => index = args.next().context("--index takes a URL or directory")?,
			("publish", "--commit") => commit = Some(args.next().context("--commit takes a revision")?),
			("publish", "--notes") => notes = Some(PathBuf::from(args.next().context("--notes takes a path")?)),
			("publish", member) if !member.starts_with('-') => batch.push(member.to_string()),
			(_, other) => bail!("unknown argument {other} to {command}\n{USAGE}"),
		}
	}
	let index = index::Index::new(&index)?;
	let plan = match command.as_str() {
		"plan" => plan::plan(manifest.as_deref(), &index)?,
		"bump" => bump::bump(manifest.as_deref(), &index)?,
		_ => {
			return publish::publish(publish::Options {
				manifest: manifest.as_deref(),
				index: &index,
				commit: commit.as_deref(),
				notes: notes.as_deref(),
				batch: &batch,
			});
		}
	};
	if json {
		println!("{}", serde_json::to_string_pretty(&plan)?);
	} else {
		print!("{}", plan.summary());
	}
	Ok(())
}
