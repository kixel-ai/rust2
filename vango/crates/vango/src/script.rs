//! Build-script directives (`cargo::` and legacy `cargo:` lines) and how they apply to later actions.

use anyhow::{Result, bail};

#[cfg(test)]
mod test;

/// Which targets a `rustc-link-arg*` directive applies to.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum LinkArgs {
	All,
	Bins,
	Bin(String),
	Tests,
	Examples,
	Benches,
	Cdylib,
}

/// Everything a build script told Cargo, in the order it printed it.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct Directives {
	pub link_libs: Vec<String>,
	pub link_search: Vec<String>,
	pub link_args: Vec<(LinkArgs, String)>,
	pub cfgs: Vec<String>,
	pub check_cfgs: Vec<String>,
	pub env: Vec<(String, String)>,
	/// `DEP_<links>_<key>` values for dependents' build scripts.
	pub metadata: Vec<(String, String)>,
	pub rerun_if_changed: Vec<String>,
	pub rerun_if_env_changed: Vec<String>,
	pub warnings: Vec<String>,
	pub errors: Vec<String>,
}

impl Directives {
	/// Parse a build script's stdout. Unknown `cargo::` keys are errors; unknown legacy `cargo:` keys are
	/// metadata, as Cargo reads them.
	pub fn parse(stdout: &str) -> Result<Self> {
		let mut out = Self::default();
		for line in stdout.lines() {
			let (new, rest) = if let Some(rest) = line.strip_prefix("cargo::") {
				(true, rest)
			} else if let Some(rest) = line.strip_prefix("cargo:") {
				(false, rest)
			} else {
				continue;
			};
			let Some((key, value)) = rest.split_once('=') else {
				bail!("malformed build-script directive `{line}`");
			};
			let value = value.trim_end_matches('\r');
			match key {
				"rustc-link-lib" => out.link_libs.push(value.into()),
				"rustc-link-search" => out.link_search.push(value.into()),
				"rustc-flags" => out.flags(value)?,
				"rustc-cfg" => out.cfgs.push(value.into()),
				"rustc-check-cfg" => out.check_cfgs.push(value.into()),
				"rustc-env" => {
					let Some((name, value)) = value.split_once('=') else {
						bail!("`rustc-env` needs NAME=VALUE: `{line}`");
					};
					out.env.push((name.into(), value.into()));
				}
				"rustc-link-arg" => out.link_args.push((LinkArgs::All, value.into())),
				"rustc-link-arg-bins" => out.link_args.push((LinkArgs::Bins, value.into())),
				"rustc-link-arg-bin" => {
					let Some((bin, arg)) = value.split_once('=') else {
						bail!("`rustc-link-arg-bin` needs BIN=ARG: `{line}`");
					};
					out.link_args.push((LinkArgs::Bin(bin.into()), arg.into()));
				}
				"rustc-link-arg-tests" => out.link_args.push((LinkArgs::Tests, value.into())),
				"rustc-link-arg-examples" => out.link_args.push((LinkArgs::Examples, value.into())),
				"rustc-link-arg-benches" => out.link_args.push((LinkArgs::Benches, value.into())),
				"rustc-link-arg-cdylib" | "rustc-cdylib-link-arg" => {
					out.link_args.push((LinkArgs::Cdylib, value.into()))
				}
				"rerun-if-changed" => out.rerun_if_changed.push(value.into()),
				"rerun-if-env-changed" => out.rerun_if_env_changed.push(value.into()),
				"warning" => out.warnings.push(value.into()),
				"error" if new => out.errors.push(value.into()),
				"metadata" if new => {
					let Some((name, value)) = value.split_once('=') else {
						bail!("`metadata` needs KEY=VALUE: `{line}`");
					};
					out.metadata.push((name.into(), value.into()));
				}
				key if new => bail!("unknown build-script directive `cargo::{key}`"),
				key => out.metadata.push((key.into(), value.into())),
			}
		}
		Ok(out)
	}

	fn flags(&mut self, value: &str) -> Result<()> {
		let mut words = value.split_whitespace();
		while let Some(word) = words.next() {
			let (flag, inline) = word.split_at(word.len().min(2));
			let arg = if inline.is_empty() {
				match words.next() {
					Some(arg) => arg,
					None => bail!("`rustc-flags` flag `{flag}` needs a value"),
				}
			} else {
				inline
			};
			match flag {
				"-l" => self.link_libs.push(arg.into()),
				"-L" => self.link_search.push(arg.into()),
				_ => bail!("`rustc-flags` only takes -l and -L, not `{word}`"),
			}
		}
		Ok(())
	}
}
