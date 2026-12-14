//! `rust2-pack-std`: check what a release ref freezes of rust2-ffi's std packages, from git alone.

use anyhow::{Result, bail};
use rust2_pack::{Repo, freeze, web};

const USAGE: &str = "usage: rust2-pack-std crate|web --release REF
       rust2-pack-std crate --json

  crate  refuse a rollback, changed package files under REF's version, a changed abi.txt within
         its ABI number or a newer patch that breaks its Rust API on any cfg class. With --json,
         rust2-release's check hook: the bump the checkout needs over the newest rust2-std-v* tag
  web    the web std package's record under the version REF holds, and its declarations' callers
         on that version's ABI line, by deno check";

fn main() -> Result<()> {
	let args: Vec<String> = std::env::args().skip(1).collect();
	if let [check, flag] = args.as_slice()
		&& check == "crate"
		&& flag == "--json"
	{
		println!("{}", freeze::report(&Repo::discover()?)?);
		return Ok(());
	}
	let [check, flag, release] = args.as_slice() else {
		bail!("{USAGE}");
	};
	if flag != "--release" {
		bail!("{USAGE}");
	}
	let repo = Repo::discover()?;
	match check.as_str() {
		"crate" => freeze::check(&repo, release),
		"web" => web::check(&repo, release),
		_ => bail!("{USAGE}"),
	}
}
