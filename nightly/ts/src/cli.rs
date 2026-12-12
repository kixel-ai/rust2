//! The command line: run cargo on the configured package with this binary as rustc.

use std::process::ExitCode;

use rust2_driver::cargo::{Args, Check, Output, Wrap};
use rust2_driver::launch::sysroot;

use crate::browser;
use crate::config::{self, Config};
pub(crate) use crate::launch::TARGET;

const USAGE: &str = "usage: rust2-ts --config <ts.toml> (--out <dir> | --census <file>) [--manifest-path <Cargo.toml>] [-- <cargo args>]

Translates the library of the package that ts.toml names to TypeScript in <dir>. The
package's Cargo.toml is beside ts.toml unless --manifest-path says where. Cargo args,
such as --features, are passed to `cargo check`, which checks with the dev profile, and
picks getrandom's and uuid's browser randomness for wasm32 as a binary would.

--census writes a Markdown report of every construct translation refuses in the library,
reached from each of its items as if each were a root, instead of translating it.";

pub(crate) fn run(args: &[String]) -> ExitCode {
	match try_run(args) {
		Ok(code) => code,
		Err(err) => {
			eprintln!("rust2-ts: {err}");
			ExitCode::FAILURE
		}
	}
}

fn try_run(args: &[String]) -> Result<ExitCode, String> {
	let Some(args) = Args::parse(args, USAGE)? else {
		return Ok(ExitCode::SUCCESS);
	};
	let config = Config::load(&args.config)?;
	let output = match &args.output {
		Output::Dir(out) => (config::env::OUT, out.as_os_str()),
		Output::Census(census) => (config::env::CENSUS, census.as_os_str()),
	};
	let sysroot = sysroot::resolve(crate::launch::DRIVER.tool, TARGET)?;
	// `cargo clean` reads the profiles too. The sysroot is absolute for the wrapper, which
	// cargo runs elsewhere. The wrapper's version names it, so cargo must not cache that
	// version by the executables alone, and must hash all of it into `-C metadata`, which on
	// a nightly it does only with `-Zseparate-nightlies`.
	let flate = flate()?;
	let mut env = vec![
		(config::env::CONFIG, args.config.as_os_str()),
		output,
		("CARGO_UNSTABLE_PROFILE_RUSTFLAGS", "true".as_ref()),
		(sysroot::VAR, sysroot.as_os_str()),
		(config::env::FLATE, flate.as_os_str()),
		("CARGO_CACHE_RUSTC_INFO", "0".as_ref()),
		("CARGO_UNSTABLE_SEPARATE_NIGHTLIES", "true".as_ref()),
	];
	env.extend(rust2_driver::cargo::incremental());
	let target_dir = rust2_driver::cargo::target_dir("rust2-ts", Some(&args.manifest))?;
	let root = browser::root(&args.manifest, &config.package, &target_dir, &args.cargo)?;
	let workspace = root.as_ref().map(|root| root.workspace.as_os_str());
	env.push((config::env::WORKSPACE, workspace.unwrap_or_default()));
	let mut cargo = profile_args();
	// The profile [`sysroot::PROFILE`] sets, which cargo refuses to combine with one the cargo args
	// pick.
	cargo.extend(["--profile".into(), "dev".into()]);
	cargo.extend(root.as_ref().map_or(args.cargo, |root| root.cargo.clone()));
	Check {
		tool: "rust2-ts",
		manifest: &args.manifest,
		package: &config.package,
		root: root.as_ref().map(|root| root.manifest.as_path()),
		target: Some(TARGET),
		args: &cargo,
		env: &env,
		target_dir: None,
		dir: None,
		wrap: Wrap::All,
	}
	.run()
}

/// Cargo args that set the profile every crate compiles with, the MIR sysroot's.
fn profile_args() -> Vec<String> {
	(sysroot::PROFILE.lines())
		.filter(|line| !line.is_empty() && !line.starts_with('#'))
		.flat_map(|line| ["--config".to_string(), line.to_string()])
		.collect()
}

/// The directory [`config::env::FLATE`] names, absolute for the wrapper, which cargo runs
/// elsewhere, or empty for none.
fn flate() -> Result<std::path::PathBuf, String> {
	match std::env::var_os(config::env::FLATE) {
		Some(dir) if !dir.is_empty() => {
			std::path::absolute(dir).map_err(|err| format!("resolving {}: {err}", config::env::FLATE))
		}
		_ => Ok(Default::default()),
	}
}
