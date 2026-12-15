//! `rust2-std`, the runtime every export's glue depends on, against what a release ref holds.
//!
//! Its versions are `0.<ABI>.<patch>`, so Cargo's compatible line, the 0.x minor version, is the
//! ABI. Within the ABI number the release ref's version holds, `abi.txt` never changes, and a newer
//! patch's Rust API keeps the release's crate's, as `cargo-semver-checks` finds. A released version
//! freezes the files Cargo packages. Older versions are refused even across ABI lines.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

use anyhow::{Context, Result, bail, ensure};

use crate::Repo;
use crate::git::{GENERATED, parse};

#[cfg(test)]
mod test;
mod workspace;

/// The crate's directory, relative to the repository's root.
pub const CRATE: &str = "ffi/std";
pub const NAME: &str = "rust2-std";
/// A target of each class of `cfg` rust2-std's public items differ by, Unix (Linux, macOS,
/// Android), WASI, and neither (Windows), with each feature set an export's glue may build it
/// with there: `web` builds only for wasm32-wasip1, and `node` only for a 64-bit target.
pub const TARGETS: [Target; 5] = [
	Target::new("x86_64-unknown-linux-gnu", ""),
	Target::new("x86_64-unknown-linux-gnu", "node"),
	Target::new("x86_64-pc-windows-msvc", ""),
	Target::new("x86_64-pc-windows-msvc", "node"),
	Target::new("wasm32-wasip1", "web"),
];

/// The crate's files, by path relative to its directory, with their bytes.
pub type Files = BTreeMap<String, Vec<u8>>;

/// A crate as a release ref holds it: its directory there, relative to the repository's root,
/// where its manifest's relative paths resolve, and its files as written.
#[derive(Debug)]
pub struct Baseline {
	pub dir: String,
	pub files: Files,
}

/// A target triple and the comma-separated features rust2-std builds with there.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Target {
	pub triple: &'static str,
	pub features: &'static str,
}

impl Target {
	pub const fn new(triple: &'static str, features: &'static str) -> Self {
		Self { triple, features }
	}
}

/// A canonical `0.<ABI>.<patch>` version.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Version {
	pub abi: u64,
	pub patch: u64,
}

impl std::str::FromStr for Version {
	type Err = anyhow::Error;

	fn from_str(text: &str) -> Result<Self> {
		// Canonical unsigned decimal: ASCII digits, without a leading zero, within u64.
		let number = |part: &str| {
			let canonical =
				!part.is_empty() && part.bytes().all(|b| b.is_ascii_digit()) && (part == "0" || !part.starts_with('0'));
			canonical.then(|| part.parse::<u64>().ok()).flatten()
		};
		let mut parts = text.split('.');
		match (
			parts.next(),
			parts.next().and_then(number),
			parts.next().and_then(number),
			parts.next(),
		) {
			(Some("0"), Some(abi), Some(patch), None) => Ok(Self { abi, patch }),
			_ => bail!("{text} is not 0.<ABI>.<patch> with unsigned 64-bit components"),
		}
	}
}

impl fmt::Display for Version {
	fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
		write!(f, "0.{}.{}", self.abi, self.patch)
	}
}

/// What a release ref holds the checkout's rust2-std to.
#[derive(Debug)]
pub enum Freeze {
	/// The ref holds no rust2-std, or one on another ABI number, which changes freely.
	Free,
	/// The checkout packages the same files under the ref's version.
	Held,
	/// A newer patch on the ref's ABI number, whose Rust API must keep `baseline`'s, the ref's
	/// crate as written.
	Patch { baseline: Baseline },
}

/// How the checkout's Rust API breaks a baseline's, which Cargo takes as compatible.
#[derive(Debug, PartialEq, Eq)]
pub enum Break {
	/// The checkout drops features the baseline has, which `cargo-semver-checks` would refuse
	/// as a usage error rather than a lint.
	Features(Vec<String>),
	/// `cargo-semver-checks` failed lints on `target`, which its `output` names.
	Lints { target: Target, output: String },
}

/// Reject rollbacks, changed files under a released version and ABI drift within a line.
/// A newer patch still needs the API check in [`check`].
pub fn freeze(repo: &Repo, release: &str) -> Result<Freeze> {
	repo.commit(release)?;
	let dir = repo.locate(release, CRATE, NAME)?;
	let Some(dir) = dir else {
		return Ok(Freeze::Free);
	};
	let manifest = repo
		.show(release, &format!("{dir}/Cargo.toml"))?
		.context("located without a manifest")?;
	let before = version(&manifest, &format!("{release}'s {NAME} manifest"))?;
	let crate_dir = repo.root().join(CRATE);
	let current = version(&read(&crate_dir.join("Cargo.toml"))?, &format!("{CRATE}/Cargo.toml"))?;
	ensure!(
		current >= before,
		"{NAME} {current} is older than the {before} {release} holds"
	);
	if current.abi != before.abi {
		return Ok(Freeze::Free);
	}
	if repo.show(release, &format!("{dir}/abi.txt"))? != Some(read(&crate_dir.join("abi.txt"))?) {
		bail!(
			"{NAME} changes abi.txt from {before}'s, which {release} holds within ABI {}: bump ABI in lib.rs and the minor version in {CRATE}/Cargo.toml",
			current.abi
		);
	}
	if current == before {
		let scratch = tempfile::tempdir()?;
		let baseline = Baseline {
			files: repo.package_files(release, &dir)?,
			dir,
		};
		let released = package(&write_workspace(&baseline, scratch.path())?)?;
		let ours = package(&crate_dir)?;
		let changed: BTreeSet<_> = ours
			.keys()
			.chain(released.keys())
			.filter(|path| ours.get(*path) != released.get(*path))
			.map(String::as_str)
			.collect();
		ensure!(
			changed.is_empty(),
			"{CRATE} changes {} under {current}, the version {release} holds: bump its version in {CRATE}/Cargo.toml",
			changed.into_iter().collect::<Vec<_>>().join(", ")
		);

		return Ok(Freeze::Held);
	}
	let files = released(repo, release, &dir)?;
	Ok(Freeze::Patch {
		baseline: Baseline { dir, files },
	})
}

/// Cargo selects the package's files, including additions and deletions, on each side.
fn package(dir: &Path) -> Result<Files> {
	let output = Command::new("cargo")
		.args(["package", "--list", "--allow-dirty", "--locked", "--quiet"])
		.current_dir(dir)
		.output()
		.context("running cargo package --list")?;
	ensure!(
		output.status.success(),
		"cargo package --list in {}:\n{}",
		dir.display(),
		String::from_utf8_lossy(&output.stderr)
	);
	let mut files = Files::new();
	for line in std::str::from_utf8(&output.stdout)?.lines() {
		let path = line.replace(std::path::MAIN_SEPARATOR, "/");
		if GENERATED.contains(&path.as_str()) {
			continue;
		}
		let path = if path == "Cargo.toml.orig" {
			"Cargo.toml".to_owned()
		} else {
			path
		};
		let bytes = read(&dir.join(&path))?;
		files.insert(path, bytes);
	}
	Ok(files)
}

/// The files rust2-std packages as written at `release`, held in `dir` there.
fn released(repo: &Repo, release: &str, dir: &str) -> Result<Files> {
	let mut files = repo.files(release, dir)?;
	files.retain(|path, _| packaged(path));
	Ok(files)
}

/// Whether the crate's file at `path`, relative to its directory, is one cargo packages as written:
/// not hidden, not the lockfile cargo regenerates into the package, and not build output.
pub fn packaged(path: &str) -> bool {
	let name = path.rsplit('/').next().unwrap_or(path);
	!name.starts_with('.') && path != "Cargo.lock" && path.split('/').next() != Some("target")
}

/// The first way the crate at `root`'s [`CRATE`] breaks the Rust API of `baseline` on any of
/// `targets`, read in order; failing if `cargo-semver-checks` itself fails. `--release-type
/// minor` fails only the lints that need an incompatible release.
pub fn api(root: &Path, baseline: &Baseline, targets: &[Target]) -> Result<Option<Break>> {
	let root = root.canonicalize()?;
	let crate_dir = root.join(CRATE);
	let features = |manifest: &[u8], what: &str| -> Result<BTreeSet<String>> {
		let manifest = parse(manifest, what)?;
		Ok(manifest
			.get("features")
			.and_then(toml::Value::as_table)
			.map(|features| features.keys().cloned().collect())
			.unwrap_or_default())
	};
	let theirs = features(
		baseline
			.files
			.get("Cargo.toml")
			.context("the baseline has no Cargo.toml")?,
		"the baseline's Cargo.toml",
	)?;
	let ours = features(&read(&crate_dir.join("Cargo.toml"))?, "Cargo.toml")?;
	let dropped: Vec<_> = theirs.difference(&ours).cloned().collect();
	if !dropped.is_empty() {
		return Ok(Some(Break::Features(dropped)));
	}
	let flags = rustflags(
		std::env::var("CARGO_ENCODED_RUSTFLAGS").ok(),
		std::env::var("RUSTFLAGS").ok(),
	);
	let scratch = workspace::create(&root, "baseline").context("creating the baseline's directory")?;
	let baseline_root = materialize(baseline, &root, scratch.path())?;
	let check = |target: &Target| -> Result<Output> {
		// From the crate's directory, so rustup builds with its own toolchain's rustdoc.
		Command::new("cargo")
			.args(["semver-checks", "check-release", "--manifest-path"])
			.arg(crate_dir.join("Cargo.toml"))
			.arg("--baseline-root")
			.arg(&baseline_root)
			.args([
				"--release-type",
				"minor",
				"--only-explicit-features",
				"--features",
				target.features,
			])
			.args(["--target", target.triple, "--color", "never"])
			.env("CARGO_ENCODED_RUSTFLAGS", &flags)
			.current_dir(&crate_dir)
			.output()
			.context("running cargo-semver-checks (`nix develop` provides it)")
	};
	// Each target is its own pair of rustdoc builds, so they run at once.
	let outputs: Vec<Result<Output>> = std::thread::scope(|scope| {
		let running: Vec<_> = targets.iter().map(|target| scope.spawn(|| check(target))).collect();
		running
			.into_iter()
			.map(|thread| thread.join().expect("cargo-semver-checks' runner panicked"))
			.collect()
	});
	// A lint is a successful major-bump report only if every target finished its check.
	let mut first = None;
	for (target, output) in targets.iter().zip(outputs) {
		let output = output?;
		let text = format!(
			"{}{}",
			String::from_utf8_lossy(&output.stdout),
			String::from_utf8_lossy(&output.stderr)
		);
		match output.status.code() {
			Some(0) => {}
			// Its exit code for failed lints; anything else, such as a missing tool or target, is no break.
			Some(100) => {
				first.get_or_insert(Break::Lints {
					target: *target,
					output: text,
				});
			}
			_ => bail!(
				"cargo-semver-checks failed on {} with features [{}] (`nix develop` provides it and each target's std):\n{text}",
				target.triple,
				target.features
			),
		}
	}
	Ok(first)
}

/// The rustflags `cargo-semver-checks` builds with, encoded: the caller's, as cargo reads them (a
/// set `CARGO_ENCODED_RUSTFLAGS`, empty included, wins over `RUSTFLAGS`), then 0.52's own.
/// cargo-semver-checks before 0.52, as nixpkgs and mise pin, builds under `RUSTFLAGS` ending in
/// `--cap-lints=allow`, which hides the unsupported-crate-type warnings cargo's probe of a target
/// reads, so wasm32-wasip1, which lacks `dylib` and `proc-macro`, fails to build
/// (obi1kenobi/cargo-semver-checks#1068); cargo prefers `CARGO_ENCODED_RUSTFLAGS`, so these
/// replace them.
fn rustflags(encoded: Option<String>, plain: Option<String>) -> String {
	let caller = encoded.unwrap_or_else(|| {
		plain
			.unwrap_or_default()
			.split_whitespace()
			.collect::<Vec<_>>()
			.join("\x1f")
	});
	[caller.as_str(), "--cap-lints=warn", "-Awarnings"]
		.into_iter()
		.filter(|flag| !flag.is_empty())
		.collect::<Vec<_>>()
		.join("\x1f")
}

/// Write `baseline` at its place in a repository under `root`, beside a workspace of it alone
/// where the repository's stands, which a member's manifest may name, and `checkout`'s
/// `rust-toolchain.toml`, so rustdoc and the target libraries match; return the crate's directory.
pub fn materialize(baseline: &Baseline, checkout: &Path, root: &Path) -> Result<PathBuf> {
	std::fs::copy(checkout.join("rust-toolchain.toml"), root.join("rust-toolchain.toml"))
		.context("copying rust-toolchain.toml")?;
	write_workspace(baseline, root)
}

fn write_workspace(baseline: &Baseline, root: &Path) -> Result<PathBuf> {
	let crate_dir = root.join(&baseline.dir);
	for (path, body) in &baseline.files {
		let path = crate_dir.join(path);
		std::fs::create_dir_all(path.parent().expect("a file has a directory"))
			.with_context(|| format!("creating {}", path.display()))?;
		std::fs::write(&path, body).with_context(|| format!("writing {}", path.display()))?;
	}
	std::fs::write(
		root.join("Cargo.toml"),
		format!("[workspace]\nmembers = [\"{}\"]\nresolver = \"3\"\n", baseline.dir),
	)
	.context("writing the baseline's workspace")?;
	Ok(crate_dir)
}

/// The version a manifest's bytes name, which `what` describes.
fn version(manifest: &[u8], what: &str) -> Result<Version> {
	let manifest = parse(manifest, what)?;
	let version = manifest
		.get("package")
		.and_then(|package| package.get("version"))
		.and_then(toml::Value::as_str)
		.with_context(|| format!("{what} names no version"))?;
	version.parse().with_context(|| format!("{NAME}'s version in {what}"))
}

fn read(path: &Path) -> Result<Vec<u8>> {
	std::fs::read(path).with_context(|| format!("reading {}", path.display()))
}

/// Fail if the checkout's rust2-std breaks what `release` freezes, running `cargo-semver-checks`
/// on every one of [`TARGETS`] for a newer patch.
pub fn check(repo: &Repo, release: &str) -> Result<()> {
	let Freeze::Patch { baseline } = freeze(repo, release)? else {
		return Ok(());
	};
	let bump = format!("bump ABI in lib.rs and the minor version in {CRATE}/Cargo.toml");
	match api(repo.root(), &baseline, &TARGETS)? {
		None => Ok(()),
		Some(Break::Features(dropped)) => bail!(
			"{NAME} drops the features {} of the one {release} holds on its ABI line: {bump}",
			dropped.join(", ")
		),
		Some(Break::Lints { target, output }) => bail!(
			"{NAME}'s Rust API on {} with features [{}] breaks the one {release} holds on its ABI line: {bump}\n{output}",
			target.triple,
			target.features
		),
	}
}

/// What `rust2-release`'s `check` hook reports for rust2-std: the bump the checkout needs over
/// the crate at its newest `rust2-std-v<version>` tag, whatever the versions, which the planner
/// has yet to bump. A changed `abi.txt` or a broken Rust API is `major`; anything less is left to
/// the planner's own checks. `rust2-release` requires that tag for each published version, and
/// the author of a breaking change bumps `ABI` in lib.rs with the version, as [`check`] demands.
pub fn report(repo: &Repo) -> Result<serde_json::Value> {
	let none = || serde_json::json!([{"package": NAME, "bump": "none"}]);
	let Some(tag) = newest_tag(repo)? else {
		return Ok(none());
	};
	let dir = repo
		.locate(&tag, CRATE, NAME)?
		.with_context(|| format!("{tag} holds no {NAME}"))?;
	let crate_dir = repo.root().join(CRATE);
	let major = |message: String| serde_json::json!([{"package": NAME, "bump": "major", "breaks": [message]}]);
	// A new ABI needs no API check to be `major`.
	if repo.show(&tag, &format!("{dir}/abi.txt"))? != Some(read(&crate_dir.join("abi.txt"))?) {
		return Ok(major(format!("abi.txt changed since {tag}")));
	}
	let baseline = Baseline {
		files: released(repo, &tag, &dir)?,
		dir,
	};
	// The tag's crate as written needs no rustdoc builds to be `none`.
	if checkout_files(&crate_dir, "")? == baseline.files {
		return Ok(none());
	}
	Ok(match api(repo.root(), &baseline, &TARGETS)? {
		None => none(),
		Some(Break::Features(dropped)) => major(format!("dropped the features {} of {tag}", dropped.join(", "))),
		Some(Break::Lints { target, output }) => major(format!(
			"the Rust API on {} with features [{}] breaks {tag}'s:\n{output}",
			target.triple, target.features
		)),
	})
}

/// The newest `rust2-std-v<version>` tag, by version.
fn newest_tag(repo: &Repo) -> Result<Option<String>> {
	let prefix = format!("{NAME}-v");
	let listing = repo.git(&["tag", "--list", &format!("{prefix}*")])?;
	let mut newest: Option<(Version, String)> = None;
	for tag in String::from_utf8(listing)
		.context("git listed a non-UTF-8 tag")?
		.lines()
	{
		// rust2-release plans stable versions alone, so a prerelease tag is no baseline.
		let Ok(version) = tag[prefix.len()..].parse::<Version>() else {
			eprintln!("rust2-pack-std: skipping {tag}, which names no 0.<ABI>.<patch> version");
			continue;
		};
		if newest.as_ref().is_none_or(|(v, _)| version > *v) {
			newest = Some((version, tag.to_string()));
		}
	}
	Ok(newest.map(|(_, tag)| tag))
}

/// The files the checkout's crate in `dir` packages as written, by path under `prefix`.
fn checkout_files(dir: &Path, prefix: &str) -> Result<Files> {
	let mut files = Files::new();
	for entry in std::fs::read_dir(dir).with_context(|| format!("reading {}", dir.display()))? {
		let entry = entry.with_context(|| format!("reading {}", dir.display()))?;
		let name = entry
			.file_name()
			.into_string()
			.map_err(|name| anyhow::anyhow!("a non-UTF-8 path {name:?}"))?;
		let path = if prefix.is_empty() {
			name
		} else {
			format!("{prefix}/{name}")
		};
		if !packaged(&path) {
			continue;
		}
		let kind = entry.file_type()?;
		if kind.is_dir() {
			files.extend(checkout_files(&entry.path(), &path)?);
		} else if kind.is_symlink() {
			// Its target, as git holds a link and `Repo::files` reads it.
			let target = std::fs::read_link(entry.path()).with_context(|| format!("reading {path}"))?;
			files.insert(path, target.to_string_lossy().replace('\\', "/").into_bytes());
		} else {
			files.insert(path, read(&entry.path())?);
		}
	}
	Ok(files)
}
