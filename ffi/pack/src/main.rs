//! `rust2-pack`: package and check rust2-ffi bindings and standard runtimes.

use anyhow::{Result, bail};
use rust2_pack::{Repo, freeze, web};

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
		if command != "std" {
			bail!("usage: rust2-pack std crate|web --release REF | surface ... | package ...");
		}
		let args = rest.to_vec();
		return run_std(&args);
	}
	bail!("usage: rust2-pack std crate|web --release REF | surface ... | package ...")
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
