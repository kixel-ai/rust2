//! `rust2-pack-std`: check what a release ref freezes of rust2-ffi's std packages, from git alone.

use anyhow::{Result, bail};
use rust2_pack::{Repo, freeze, web};

const USAGE: &str = "usage: rust2-pack-std crate|web --release REF

  crate  rust2-std's abi.txt within the ABI number REF's version holds, and a newer patch's Rust
         API against REF's crate on every cfg class, by cargo-semver-checks
  web    the web std package's record under the version REF holds, and its declarations' callers
         on that version's ABI line, by deno check";

fn main() -> Result<()> {
	let args: Vec<String> = std::env::args().skip(1).collect();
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
