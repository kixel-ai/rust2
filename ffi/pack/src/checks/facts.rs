//! What Cargo says about the package a release exports.

use std::path::{Path, PathBuf};
use std::process::Command;

use anyhow::{Context, Result, bail, ensure};
use serde::Deserialize;

use super::output;

/// 1980-01-01, the oldest time a ZIP entry can carry.
const ZIP_EPOCH: i64 = 315_532_800;

/// The kinds Cargo gives a library target by its crate types. A proc-macro is no library to export.
const LIBRARY_KINDS: [&str; 5] = ["lib", "rlib", "dylib", "cdylib", "staticlib"];

/// A package's Cargo facts.
#[derive(Debug)]
pub struct Facts {
	pub name: String,
	pub version: String,
	/// The library target's name, as Rust spells it.
	pub lib: String,
	/// The example targets, in the order Cargo lists them, by name.
	pub examples: Vec<String>,
	/// The build time every file of the release carries, in Unix seconds.
	pub epoch: i64,
}

#[derive(Deserialize)]
struct Metadata {
	packages: Vec<Package>,
}

#[derive(Deserialize)]
struct Package {
	name: String,
	version: String,
	manifest_path: PathBuf,
	targets: Vec<Target>,
}

#[derive(Deserialize)]
struct Target {
	name: String,
	kind: Vec<String>,
}

impl Facts {
	/// Read the package at `manifest`.
	pub fn read(manifest: &Path) -> Result<Self> {
		// From the caller's directory, whose toolchain file picks the cargo.
		let metadata = output(
			Command::new("cargo")
				.args(["metadata", "--format-version", "1", "--no-deps", "--manifest-path"])
				.arg(manifest),
		)?;
		let metadata: Metadata = serde_json::from_slice(&metadata).context("cargo metadata's JSON")?;
		let path = manifest
			.canonicalize()
			.with_context(|| format!("reading {}", manifest.display()))?;
		let Some(package) = (metadata.packages.into_iter())
			.find(|package| (package.manifest_path.canonicalize()).is_ok_and(|found| found == path))
		else {
			bail!(
				"{} is a virtual manifest: name the package to export",
				manifest.display()
			)
		};
		let targets = |kinds: &[&str]| {
			(package.targets.iter())
				.filter(|target| target.kind.iter().any(|kind| kinds.contains(&kind.as_str())))
				.map(|target| target.name.clone())
				.collect::<Vec<_>>()
		};
		let libraries = targets(&LIBRARY_KINDS);
		let [lib] = libraries.as_slice() else {
			bail!("{} has no library to export", package.name)
		};
		Ok(Self {
			lib: lib.replace('-', "_"),
			examples: targets(&["example"]),
			epoch: epoch(path.parent().context("a manifest has a directory")?)?,
			name: package.name,
			version: package.version,
		})
	}

	/// These facts as GitHub outputs, refusing a release `tag` other than this version's.
	pub fn outputs(&self, tag: &str) -> Result<String> {
		let Self { name, version, lib, .. } = self;
		let expected = format!("{name}-v{version}");
		ensure!(
			tag.is_empty() || tag == expected,
			"release tag '{tag}' does not match '{expected}': check Cargo.toml before tagging"
		);
		// The exporter's Swift module name for the library: `moq_ffi` is `MoqFfi`.
		let module: String = (lib.split('_'))
			.map(|part| {
				let mut letters = part.chars();
				let first = letters.next().map(|letter| letter.to_uppercase().to_string());
				first.unwrap_or_default() + letters.as_str()
			})
			.collect();
		let examples: Vec<_> = self.examples.iter().map(|name| format!("\"{name}\"")).collect();
		Ok(format!(
			"name={name}\nversion={version}\nlib={lib}\nmodule={module}\ntag={expected}\nexamples=[{}]\n",
			examples.join(", ")
		))
	}
}

/// `SOURCE_DATE_EPOCH`, else the time of the commit `directory` is at.
fn epoch(directory: &Path) -> Result<i64> {
	let raw = match std::env::var("SOURCE_DATE_EPOCH") {
		Ok(raw) if !raw.is_empty() => raw,
		_ => String::from_utf8(output(Command::new("git").arg("-C").arg(directory).args([
			"log",
			"-1",
			"--format=%ct",
		]))?)?,
	};
	let raw = raw.trim();
	(raw.parse().ok())
		.filter(|&time| time >= ZIP_EPOCH)
		.with_context(|| format!("SOURCE_DATE_EPOCH '{raw}' is no time since 1980: set it, or build from a commit"))
}
