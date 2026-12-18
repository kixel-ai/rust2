//! `rust2-release`: plan, bump, and publish a Rust workspace's next release.

mod api;
mod archive;
mod bump;
mod detect;
mod external;
mod git;
mod github;
mod index;
mod plan;
mod publish;
mod run;
mod rustdoc;
mod solve;
mod surface;
mod toolchain;
mod units;
mod workspace;

// The stub skips `cargo-semver-checks`, so no build a release ships can carry it.
#[cfg(all(feature = "test-stub", not(debug_assertions)))]
compile_error!("the test-stub feature is for `just release test` alone, never a build without debug assertions");

use std::path::PathBuf;
use std::process::ExitCode;

use anyhow::{Context, Result, bail};

const USAGE: &str = "usage: rust2-release plan [--json] [--no-check] [--max LEVEL] [--candidate REV] [--manifest-path PATH] [--index URL|DIR]
       rust2-release bump [--unit SLUG] [--json] [--manifest-path PATH] [--index URL|DIR]
       rust2-release publish [--archive FILE] [--commit REV] [--notes FILE] [--manifest-path PATH] [--index URL] [NAME@VERSION...]
       rust2-release run --bot LOGIN [--dry-run] [--json] [--manifest-path PATH] [--index URL]
       rust2-release verify [--manifest-path PATH] [--index URL|DIR]

plan     plan each publishable crate's next version from its changes since its latest crates.io release
bump     apply the plan to the manifests and Cargo.lock, run post-bump, and package each crate to publish
publish  upload, tag, and release each crate of the release commit not yet released, in dependency order
run      on the release branch: publish each merged release pull request's batch not yet released,
         then open or refresh one release pull request per ready unit and close obsolete ones
verify   in the merge queue: fail unless HEAD's release record and bump match a fresh release of
         its unit on HEAD's first parent

  --json                print the plan as JSON (run: nothing when HEAD is behind the branch)
  --no-check            ignore [workspace.metadata.release] policy ceilings (still enforce --max)
  --max LEVEL           fail if any crate's level exceeds LEVEL: fix, additive, or breaking
  --candidate REV       plan a trial merge of REV into HEAD, as promoting REV would leave it
  --unit SLUG           bump and verify one unblocked release unit from the plan
  --manifest-path PATH  the workspace's Cargo.toml (default: the one around the current directory)
  --index URL|DIR       a sparse index to read published versions from (default: crates.io's)
  --archive FILE        upload an already verified .crate for exactly one NAME@VERSION
  --commit REV          the release commit to publish (default: HEAD)
  --notes FILE          text each new GitHub Release opens with, before GitHub's generated notes
  --bot LOGIN           the release GitHub App's bot account, such as my-release[bot], which opens
                        release pull requests, and whose merged ones alone are trusted
  --dry-run             plan, bump, and commit in scratch worktrees, but push, publish, and change
                        nothing on GitHub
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
		Some(command @ ("plan" | "bump" | "publish" | "run" | "verify")) => command.to_string(),
		Some("-h" | "--help") => {
			println!("{USAGE}");
			return Ok(());
		}
		_ => bail!("{USAGE}"),
	};
	let (mut json, mut manifest, mut index) = (false, None, index::CRATES_IO.to_string());
	let (mut commit, mut notes, mut batch) = (None, None, Vec::new());
	let (mut bot, mut dry_run, mut candidate) = (None, false, None);
	let (mut check, mut max) = (command == "plan", None);
	let mut unit = None;
	let mut archive = None;
	while let Some(arg) = args.next() {
		match (command.as_str(), arg.as_str()) {
			("plan" | "bump" | "run", "--json") => json = true,
			("run", "--bot") => bot = Some(args.next().context("--bot takes a login")?),
			("run", "--dry-run") => dry_run = true,
			("bump", "--unit") => unit = Some(args.next().context("--unit takes a release unit slug")?),
			("plan", "--candidate") => candidate = Some(args.next().context("--candidate takes a revision")?),
			("plan", "--no-check") => check = false,
			("plan", "--max") => {
				max = Some(
					args.next()
						.context("--max takes a level")?
						.parse::<workspace::Ceiling>()
						.context("--max")?,
				)
			}
			(_, "--manifest-path") => {
				manifest = Some(PathBuf::from(args.next().context("--manifest-path takes a path")?))
			}
			(_, "--index") => index = args.next().context("--index takes a URL or directory")?,
			("publish", "--commit") => commit = Some(args.next().context("--commit takes a revision")?),
			("publish", "--archive") if archive.is_none() => {
				archive = Some(PathBuf::from(args.next().context("--archive takes a path")?))
			}
			("publish", "--notes") => notes = Some(PathBuf::from(args.next().context("--notes takes a path")?)),
			("publish", member) if !member.starts_with('-') => batch.push(member.to_string()),
			(_, other) => bail!("unknown argument {other} to {command}\n{USAGE}"),
		}
	}
	if archive.is_some() && batch.len() != 1 {
		bail!("--archive requires exactly one NAME@VERSION");
	}
	let location = index;
	let index = index::Index::new(&location)?;
	if command == "run" {
		let plan = run::run(&run::Options {
			manifest: manifest.as_deref(),
			index: &index,
			bot: &bot.context("run needs --bot LOGIN")?,
			dry_run,
		})?;
		if json && let Some(plan) = plan {
			println!("{}", plan.trim_end());
		}
		return Ok(());
	}
	if command == "verify" {
		return run::verify(manifest.as_deref(), &index, &location);
	}
	let plan = match command.as_str() {
		"plan" => match &candidate {
			Some(rev) => plan::candidate(manifest.as_deref(), &index, rev)?,
			None => plan::plan(manifest.as_deref(), &index)?,
		},
		"bump" => bump::bump(manifest.as_deref(), &index, unit.as_deref())?,
		_ => {
			return publish::publish(publish::Options {
				manifest: manifest.as_deref(),
				index: &index,
				commit: commit.as_deref(),
				notes: publish::Notes::Lead(notes.as_deref()),
				batch: &batch,
				archive: archive.as_deref(),
			});
		}
	};
	if json {
		println!("{}", serde_json::to_string_pretty(&plan)?);
	} else {
		print!("{}", plan.summary());
	}
	plan.check(check, max)
}
