//! `@rust2/std`, the web std package `rust2-ffi --std` writes, against what a release ref holds.
//!
//! `ffi/release/std` records what it packs for npm, as the `api_web_package` fixture records it
//! from the checkout's build: its declarations whole, which old callers are type-checked against,
//! and the SHA-256 of each other file. The release ref's record stands in for its package, which
//! only that ref's own exporter could write again.

use std::path::Path;
use std::process::Command;

use anyhow::{Context, Result, bail, ensure};

use crate::Repo;
use crate::freeze::Version;

mod probes;
#[cfg(test)]
mod test;

pub use probes::probes;

/// Each std package's version, by language.
pub const VERSIONS: &str = "ffi/release/std.json";
/// The web std package's record.
pub const RECORD: &str = "ffi/release/std";
const FILES: [&str; 2] = ["web.d.ts", "web.json"];

/// Fail if the checkout's web std package changes what `release`, a git ref, holds of it: when
/// `release` holds a web version, the record under that version, or its declarations' callers
/// on its ABI's line in a newer patch.
pub fn check(repo: &Repo, release: &str) -> Result<()> {
	repo.commit(release)?;
	let Some(before) = repo.show(release, VERSIONS)? else {
		return Ok(());
	};
	let Some(previous) = web_version(&before, &format!("{release}'s {VERSIONS}"))? else {
		return Ok(());
	};
	let ours = std::fs::read(repo.root().join(VERSIONS)).with_context(|| format!("reading {VERSIONS}"))?;
	let version = web_version(&ours, VERSIONS)?.with_context(|| format!("{VERSIONS} holds no web version"))?;
	record(repo, release, &version, &previous)
}

/// The `web` version of a `std.json`'s bytes, which `what` names, if it has one.
fn web_version(json: &[u8], what: &str) -> Result<Option<String>> {
	let versions: serde_json::Map<String, serde_json::Value> =
		serde_json::from_slice(json).with_context(|| format!("{what} is not a JSON object"))?;
	versions
		.get("web")
		.map(|version| {
			version
				.as_str()
				.map(str::to_string)
				.with_context(|| format!("{what}'s web version is not a string"))
		})
		.transpose()
}

/// Fail if the checkout's web std package at `version` records other files than `release`'s
/// record of `previous`, its version there, under that version, or if its declarations break a
/// caller of `previous` on its ABI's line, which a new patch may not.
pub fn record(repo: &Repo, release: &str, version: &str, previous: &str) -> Result<()> {
	let mut ours = Vec::new();
	let mut theirs = Vec::new();
	for name in FILES {
		let path = format!("{RECORD}/{name}");
		ours.push(std::fs::read(repo.root().join(&path)).with_context(|| format!("reading {path}"))?);
		theirs.push(repo.show(release, &path)?.with_context(|| {
			format!("{release} names the web std package's version, {previous}, without its record {path}")
		})?);
	}
	if ours == theirs {
		return Ok(());
	}
	if version == previous {
		let changed: Vec<_> = FILES
			.iter()
			.zip(ours.iter().zip(&theirs))
			.filter(|(_, (a, b))| a != b)
			.map(|(name, _)| *name)
			.collect();
		bail!(
			"the web std package changes ({}) under {version}, the version {release} holds: bump its patch in {VERSIONS}",
			changed.join(", ")
		);
	}
	let parse = |v: &str| {
		v.parse::<Version>()
			.with_context(|| format!("the web std package's version, {v}"))
	};
	let (current, before) = (parse(version)?, parse(previous)?);
	// package.py refuses it too, but this check runs first and would report the older's breaks.
	ensure!(
		current >= before,
		"the web std package's version, {version}, is older than {previous}, which {release} holds"
	);
	if current.abi == before.abi && ours[0] != theirs[0] {
		let text = |bytes: &[u8], what: &str| {
			String::from_utf8(bytes.to_vec()).with_context(|| format!("{what}'s web.d.ts is not UTF-8"))
		};
		if let Err(errors) = compatible(&text(&theirs[0], release)?, &text(&ours[0], "the checkout")?)? {
			bail!(
				"the web std package {version} breaks the declarations of {previous}'s, which {release} holds, on its ABI's line:\n{errors}"
			);
		}
	}
	Ok(())
}

/// Whether each use of `previous`'s declarations that TypeScript accepted still type-checks
/// against `declarations`, or else `deno check`'s errors: [`probes`] writes those uses as checks
/// inside the new module, so a brand or private class keeps the identity a recompiled caller
/// would see. Failing to generate or run the checks is the outer error, never a break.
pub fn compatible(previous: &str, declarations: &str) -> Result<Result<(), String>> {
	let probes = probes(previous)?;
	let dir = tempfile::tempdir().context("creating the probe's directory")?;
	write(dir.path(), "candidate.ts", &format!("{declarations}\n{probes}"))?;
	write(
		dir.path(),
		"deno.json",
		r#"{"compilerOptions": {"strict": true, "exactOptionalPropertyTypes": true, "lib": ["esnext", "dom"]}}"#,
	)?;
	let output = Command::new("deno")
		.args(["check", "--config=deno.json", "--no-remote", "--no-npm", "candidate.ts"])
		.current_dir(dir.path())
		.output()
		.context("running deno (`nix develop` provides it)")?;
	if output.status.success() {
		return Ok(Ok(()));
	}
	Ok(Err(format!(
		"{}{}",
		String::from_utf8_lossy(&output.stdout),
		String::from_utf8_lossy(&output.stderr)
	)))
}

fn write(dir: &Path, name: &str, contents: &str) -> Result<()> {
	std::fs::write(dir.join(name), contents).with_context(|| format!("writing {name}"))
}
