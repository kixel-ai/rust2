//! `rust2-pack`: package and check rust2-ffi bindings and standard runtimes.

use anyhow::{Context, Result, bail};
use rust2_pack::{Repo, archive, checks, freeze, web, web_pack};

const USAGE: &str = "usage: rust2-pack std crate|web --release REF
       rust2-pack std crate --json

  crate  refuse a rollback, changed package files under REF's version, a changed abi.txt within
         its ABI number or a newer patch that breaks its Rust API on any cfg class. With --json,
         rust2-release's check hook: the bump the checkout needs over the newest rust2-std-v* tag
  web    the web std package's record under the version REF holds, and its declarations' callers
         on that version's ABI line, by deno check";

mod package;
mod surface;

fn main() -> Result<()> {
	let args: Vec<String> = std::env::args().skip(1).collect();
	if let [command, rest @ ..] = args.as_slice() {
		if command == "surface" {
			return surface::run(rest);
		}
		if command == "package" {
			return package::run(rest);
		}
		if command == "facts" {
			let manifest = value(rest, "--manifest-path")?;
			return checks::facts(std::path::Path::new(manifest), option(rest, "--tag"));
		}
		if command == "same" {
			let [first, second] = rest else {
				bail!("usage: rust2-pack same FIRST SECOND")
			};
			return checks::same(std::path::Path::new(first), std::path::Path::new(second));
		}
		if command == "sizes" {
			let title = value(rest, "--title")?;
			let registry = option(rest, "--registry");
			let percent = option(rest, "--size-limit-percent").unwrap_or("100").parse()?;
			let paths = rest
				.iter()
				.enumerate()
				.filter(|(i, arg)| {
					!arg.starts_with("--")
						&& !(*i > 0 && rest[*i - 1].starts_with("--"))
						&& arg.as_str() != title
						&& Some(arg.as_str()) != registry
				})
				.map(|(_, arg)| std::path::PathBuf::from(arg))
				.collect::<Vec<_>>();
			return checks::sizes(title, registry, percent, &paths);
		}
		if command == "changes" {
			let new = value(rest, "--new")?;
			return checks::changes(
				option(rest, "--old").map(std::path::Path::new),
				std::path::Path::new(new),
				option(rest, "--since").unwrap_or(""),
			);
		}
		if command == "release-pin" {
			let sha = value(rest, "--sha")?;
			return checks::release_pin(
				option(rest, "--repo").unwrap_or("https://github.com/kixel-ai/rust2"),
				sha,
			);
		}
		if command == "previous" {
			return checks::previous(
				std::path::Path::new(value(rest, "--manifest-path")?),
				value(rest, "--repo")?,
				std::path::Path::new(value(rest, "--out")?),
			);
		}
		if command == "consume-web" {
			return checks::consume_web(
				std::path::Path::new(value(rest, "--dist")?),
				option(rest, "--check").map(std::path::Path::new),
				option(rest, "--native").map(std::path::Path::new),
				option(rest, "--chrome"),
			);
		}
		if command == "pack" {
			let root = value(rest, "--root")?;
			let output = value(rest, "--out")?;
			let stamp: i64 = value(rest, "--stamp")?.parse()?;
			let executable = rest
				.windows(2)
				.filter(|pair| pair[0] == "--executable")
				.map(|pair| std::path::PathBuf::from(&pair[1]))
				.collect::<Vec<_>>();
			return archive::pack(
				std::path::Path::new(root),
				std::path::Path::new(output),
				stamp,
				&executable,
			);
		}
		if command == "web" {
			return web_pack::run(rest);
		}
		if command == "web-family" {
			return web_pack::family(rest);
		}
		if command != "std" {
			bail!("usage: rust2-pack std crate|web --release REF | surface ... | package ...");
		}
		let args = rest.to_vec();
		return run_std(&args);
	}
	bail!("usage: rust2-pack std crate|web --release REF | surface ... | package ...")
}

fn option<'a>(args: &'a [String], name: &str) -> Option<&'a str> {
	args.iter()
		.find_map(|arg| arg.strip_prefix(&format!("{name}=")))
		.or_else(|| {
			args.windows(2)
				.find(|pair| pair[0] == name)
				.map(|pair| pair[1].as_str())
		})
}
fn value<'a>(args: &'a [String], name: &str) -> Result<&'a str> {
	option(args, name).with_context(|| format!("usage: missing {name}"))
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
