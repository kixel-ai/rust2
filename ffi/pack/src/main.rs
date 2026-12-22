//! `rust2-pack`: package and check rust2-ffi bindings and standard runtimes.

use std::path::{Path, PathBuf};

use anyhow::{Context, Result, bail, ensure};
use flags::Flags;
use rust2_pack::checks::{changes, facts::Facts, pin, previous, same, sizes};
use rust2_pack::{Repo, freeze, web};

const COMMANDS: &str = "usage: rust2-pack facts|previous|changes|same|sizes|release-pin|std|surface|package ...";

/// The package's Cargo facts as GitHub outputs, requiring a release tag to name its version.
const FACTS: &str = "facts --manifest-path PATH [--tag TAG]";
/// The api.json of the release this version follows, and of the one whose API it must not break.
const PREVIOUS: &str = "previous --manifest-path PATH --repo OWNER/REPO --out DIR";
/// The API changelog of one api.json against another's, or of a first release.
const CHANGES: &str = "changes --new API.JSON [--old API.JSON --since VERSION]";
/// Fail unless two builds made the same packages.
const SAME: &str = "same FIRST SECOND";
/// Tables of packages' sizes, failing past a percentage of a registry's limit.
const SIZES: &str = "sizes --title TITLE [--registry github|go|npm|pypi] [--size-limit-percent PERCENT] PATH...";
/// Fail unless a rust2 commit is a cut on its release branch.
const PIN: &str = "release-pin --sha SHA [--repo URL]";

const USAGE: &str = "usage: rust2-pack std crate|web --release REF
       rust2-pack std crate --json

  crate  refuse a rollback, changed package files under REF's version, a changed abi.txt within
         its ABI number or a newer patch that breaks its Rust API on any cfg class. With --json,
         rust2-release's check hook: the bump the checkout needs over the newest rust2-std-v* tag
  web    the web std package's record under the version REF holds, and its declarations' callers
         on that version's ABI line, by deno check";

mod flags;
mod package;
mod surface;

fn main() -> Result<()> {
	let args: Vec<String> = std::env::args().skip(1).collect();
	let Some((command, args)) = args.split_first() else {
		bail!(COMMANDS)
	};
	match command.as_str() {
		"facts" => {
			let flags = Flags::parse(FACTS, args)?.only()?;
			let facts = Facts::read(Path::new(flags.need("--manifest-path")?))?;
			print!("{}", facts.outputs(flags.get("--tag").unwrap_or_default())?);
			Ok(())
		}
		"previous" => {
			let flags = Flags::parse(PREVIOUS, args)?.only()?;
			let manifest = Path::new(flags.need("--manifest-path")?);
			print!(
				"{}",
				previous::fetch(manifest, flags.need("--repo")?, Path::new(flags.need("--out")?))?
			);
			Ok(())
		}
		"changes" => {
			let flags = Flags::parse(CHANGES, args)?.only()?;
			let read = |path: &str| -> Result<serde_json::Value> {
				let text = std::fs::read(path).with_context(|| format!("reading {path}"))?;
				serde_json::from_slice(&text).with_context(|| format!("reading {path}"))
			};
			let old = flags.get("--old").map(read).transpose()?;
			let since = flags.get("--since").unwrap_or_default();
			print!(
				"{}",
				changes::changelog(old.as_ref(), &read(flags.need("--new")?)?, since)?
			);
			Ok(())
		}
		"same" => {
			let flags = Flags::parse(SAME, args)?;
			let [first, second] = flags.rest[..] else {
				bail!("usage: rust2-pack {SAME}")
			};
			let count = same::check(Path::new(first), Path::new(second))?;
			println!("{count} files rebuilt byte for byte");
			Ok(())
		}
		"sizes" => {
			let flags = Flags::parse(SIZES, args)?;
			let registry = flags.get("--registry").map(str::parse).transpose()?;
			let percent = flags.get("--size-limit-percent").unwrap_or("100");
			let percent = percent.parse().with_context(|| format!("{percent} is no percentage"))?;
			let paths: Vec<_> = flags.rest.iter().map(PathBuf::from).collect();
			let report = sizes::report(flags.need("--title")?, registry, percent, &paths)?;
			// Before any failure, so a run's summary shows what is over.
			print!("{}", report.table);
			ensure!(report.over.is_empty(), "{}", report.over.join("\n"));
			Ok(())
		}
		"release-pin" => {
			let flags = Flags::parse(PIN, args)?.only()?;
			let repo = flags.get("--repo").unwrap_or("https://github.com/kixel-ai/rust2");
			pin::check(repo, flags.need("--sha")?)
		}
		"std" => run_std(args),
		"surface" => surface::run(args),
		"package" => package::run(args),
		_ => bail!(COMMANDS),
	}
}

fn run_std(args: &[String]) -> Result<()> {
	if let [check, flag] = args
		&& check == "crate"
		&& flag == "--json"
	{
		let repo = Repo::discover()?;
		println!("{}", freeze::report(&repo)?);
		return Ok(());
	}
	let [check, flag, release] = args else {
		bail!("{USAGE}");
	};
	if flag != "--release" {
		bail!("{USAGE}");
	}
	let repo = Repo::discover()?;
	if check == "crate" {
		freeze::check(&repo, release)
	} else if check == "web" {
		web::check(&repo, release)
	} else {
		bail!("{USAGE}")
	}
}
