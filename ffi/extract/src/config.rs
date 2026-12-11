//! The facade package the CLI resolves, and the environment it hands the wrapper.

use std::path::PathBuf;

use rust2_ir::Package;

/// [`env::PACKAGE`]'s value for `package`.
pub fn line(package: &Package) -> String {
	format!(
		"{}\t{}\t{}\t{}",
		package.name,
		package.lib,
		package.version,
		package.dir.display()
	)
}

/// The package [`env::PACKAGE`] holds, without its features.
pub(crate) fn parse(line: &str) -> Result<Package, String> {
	match line.split('\t').collect::<Vec<_>>()[..] {
		[name, lib, version, dir] => Ok(Package {
			name: name.to_string(),
			lib: lib.to_string(),
			version: version.to_string(),
			dir: PathBuf::from(dir),
			features: Vec::new(),
		}),
		_ => Err(format!("{} is malformed: {line}", env::PACKAGE)),
	}
}

/// The workspace and Cargo roots passed to the compiler.
pub(crate) fn span_roots() -> Vec<PathBuf> {
	let roots = std::env::var_os(env::ROOTS).expect("the CLI sets RUST2_FFI_ROOTS for the wrapper");
	std::env::split_paths(&roots)
		.filter(|path| !path.as_os_str().is_empty())
		.collect()
}

/// Environment variables the CLI hands the wrapper.
pub mod env {
	/// The output directory, absolute.
	pub const OUT: &str = "RUST2_FFI_OUT";
	/// The directory to write the census into instead of exporting, absolute.
	pub const CENSUS: &str = "RUST2_FFI_CENSUS";
	/// The file to write the target's API into instead of exporting, absolute, for the
	/// export of several targets to merge.
	pub const API: &str = "RUST2_FFI_API";
	/// The API an earlier export wrote, absolute, which the export's must not break.
	pub const BASELINE: &str = "RUST2_FFI_BASELINE";
	/// The other targets' APIs the export merges with its own, as a list of paths.
	pub const MERGE: &str = "RUST2_FFI_MERGE";
	/// The directories a staged API's spans are relative to, as a list of paths: the
	/// workspace's root, first, and cargo's home, so an API staged on another host keeps them.
	pub const ROOTS: &str = "RUST2_FFI_ROOTS";
	/// The facade's [`Package`], as [`line`] writes it.
	pub const PACKAGE: &str = "RUST2_FFI_PACKAGE";
	/// The `[patch]` resolving the facade as cargo did, as TOML with each path absolute.
	pub const PATCH: &str = "RUST2_FFI_PATCH";
	/// The dependency the glue would name each crate the facade builds with by, as a TOML
	/// table from its library's crate name to its keys.
	pub const CRATES: &str = "RUST2_FFI_CRATES";
	/// The file an export records what it wrote in, for the next export into the same
	/// directory to reuse, absolute: in the check's target directory, which a clean empties.
	pub const REUSE: &str = "RUST2_FFI_REUSE";
	/// The `PROFILE` cargo gives a build script of the check: `release` or `debug`.
	pub const PROFILE: &str = "RUST2_FFI_PROFILE";
	/// The directory cargo builds the check's profile in, or empty where a build under
	/// another profile could share it.
	pub const PROFILE_DIR: &str = "RUST2_FFI_PROFILE_DIR";
	/// The `CARGO_PROFILE_*` variables that may change the check's profile, comma-separated.
	pub const PROFILE_VARS: &str = "RUST2_FFI_PROFILE_VARS";
	/// The file the wrapper writes the target's `cfg`s into, as cargo's rustc prints them
	/// under the check's `RUSTFLAGS`, absolute.
	pub const CFGS: &str = "RUST2_FFI_CFGS";
	/// The rustc cargo resolved, which a build script's probe runs, absolute or as cargo
	/// found it: set wherever cargo runs this binary as rustc.
	pub const RUSTC: &str = "RUST2_FFI_RUSTC";
	/// The rustflags the export adds after the consumer's, separated by `0x1f` as cargo's
	/// `CARGO_ENCODED_RUSTFLAGS` are.
	pub const ADDED: &str = "RUST2_FFI_ADDED";
	/// The directory to record what cargo passes each target's crates into, as
	/// [`crate::Recorded`], set for the `cargo metadata` that finds them.
	pub const RECORD: &str = "RUST2_FFI_RECORD";
}
