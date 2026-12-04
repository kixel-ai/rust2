//! API checks on each changed library against its published baseline: `cargo-semver-checks`
//! lints, Cargo feature compatibility, and the dependencies its public API exposes.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::process::Command;

use anyhow::{Context, Result, bail};
use semver::VersionReq;
use serde::Serialize;

use crate::archive::{Baseline, Baselines};
use crate::rustdoc::{self, Graph, Request};
use crate::workspace::{Crate, Workspace};

/// One reason a crate's next release breaks its callers.
#[derive(Clone, Debug, Serialize)]
pub struct Break {
	pub source: Source,
	/// The lint's id, for `cargo-semver-checks`.
	pub id: Option<String>,
	pub message: String,
	/// Where it broke, such as `function alpha::f, previously in file src/lib.rs:1`.
	pub items: Vec<String>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum Source {
	CargoSemverChecks,
	Feature,
	PublicDependency,
	External,
	/// The crate no longer ships a library.
	Library,
}

/// One crate's verdict.
#[derive(Debug, Default)]
pub struct Report {
	pub breaks: Vec<Break>,
	/// Workspace dependencies the published or current public API exposes, with the published
	/// requirement on each, for the solver to hold against their next versions.
	pub exposes: Vec<(String, VersionReq)>,
}

/// Check each of `crates` against its baseline: one shared rustdoc build per side, then
/// `cargo-semver-checks` on every crate, as many at once as the host has cores.
pub fn check(workspace: &Workspace, baselines: &Baselines, crates: &[&Crate]) -> Result<BTreeMap<String, Report>> {
	let base: Vec<&Baseline> = crates
		.iter()
		.map(|k| {
			baselines
				.crates
				.get(&k.name)
				.with_context(|| format!("{} has no baseline", k.name))
		})
		.collect::<Result<_>>()?;
	let current_requests = crates.iter().map(|k| request(k, None)).collect::<Result<Vec<_>>>()?;
	let base_requests = base
		.iter()
		.map(|b| request(&b.krate, Some(&b.cksum)))
		.collect::<Result<Vec<_>>>()?;
	let (toolchain, host) = rustdoc::toolchain(&workspace.root)?;
	let cache = workspace.target_dir.join("rust2-release");
	let dirs: BTreeMap<String, PathBuf> = baselines
		.crates
		.iter()
		.map(|(name, b)| (name.clone(), b.dir.clone()))
		.collect();
	let current_side = rustdoc::Side {
		root: &workspace.root,
		manifest: workspace.root.join("Cargo.toml"),
		target: workspace.target_dir.clone(),
		locked: true,
		host: &host,
	};
	let base_side = rustdoc::Side {
		root: &workspace.root,
		manifest: baselines.root().join("Cargo.toml"),
		target: cache.join("baseline-target"),
		locked: false,
		host: &host,
	};

	// Each side builds into its own target directory, so the two run at once.
	let (current, published) = std::thread::scope(|scope| {
		let published = scope.spawn(|| {
			rustdoc::baselines(
				&base_side,
				baselines.root(),
				&dirs,
				&cache.join("rustdoc"),
				&toolchain,
				&base_requests,
			)
		});
		let current = rustdoc::build(&current_side, &current_requests);
		(current, published.join().expect("the baseline build panicked"))
	});
	let (current, published) = (
		current.context("documenting the workspace")?,
		published.context("documenting the published baselines")?,
	);

	let one = |krate: &Crate, base: &Baseline| -> Result<Report> {
		let (current, published) = (&current[&krate.name], &published[&krate.name]);
		let mut breaks = semver_checks(&published.json, &current.json)
			.with_context(|| format!("running cargo-semver-checks on {}", krate.name))?;
		// Spans name files from each side's workspace root; make them crate-relative.
		let prefixes = [
			base.dir.strip_prefix(baselines.root()).ok(),
			krate.dir.strip_prefix(&workspace.root).ok(),
		];
		for item in breaks.iter_mut().flat_map(|b| &mut b.items) {
			for prefix in prefixes.iter().flatten().filter(|p| !p.as_os_str().is_empty()) {
				*item = item.replace(&format!(" {}/", prefix.display()), " ");
			}
		}
		breaks.extend(
			features(&base.krate.features, &krate.features)
				.into_iter()
				.map(|message| Break {
					source: Source::Feature,
					id: None,
					message,
					items: Vec::new(),
				}),
		);
		let mut names = read_exposed(&published.json)?;
		names.extend(read_exposed(&current.json)?);
		let mut report = dependencies(workspace, &names, &published.graph, &current.graph);
		breaks.append(&mut report.breaks);
		report.breaks = breaks;
		Ok(report)
	};
	// Each check holds two whole rustdoc JSON files, so at most one per core runs at once.
	let width = std::thread::available_parallelism().map_or(1, |n| n.get());
	let mut reports = BTreeMap::new();
	for chunk in crates.iter().zip(&base).collect::<Vec<_>>().chunks(width) {
		let done: Vec<Result<Report>> = std::thread::scope(|scope| {
			let handles: Vec<_> = chunk
				.iter()
				.map(|(krate, base)| scope.spawn(|| one(krate, base)))
				.collect();
			handles
				.into_iter()
				.map(|h| h.join().expect("a check thread panicked"))
				.collect()
		});
		for ((krate, _), report) in chunk.iter().zip(done) {
			reports.insert(krate.name.clone(), report?);
		}
	}
	Ok(reports)
}

fn request<'a>(krate: &'a Crate, cksum: Option<&'a str>) -> Result<Request<'a>> {
	let target = krate
		.targets
		.iter()
		.find(|t| has_api(&t.kind))
		.with_context(|| format!("{} has no library", krate.name))?;
	Ok(Request {
		name: &krate.name,
		version: &krate.version,
		lib: target.name.replace('-', "_"),
		features: &krate.features,
		cksum,
	})
}

/// Whether a target of these kinds has a Rust API callers link against.
pub fn has_api(kind: &[String]) -> bool {
	kind.iter()
		.any(|k| matches!(k.as_str(), "lib" | "rlib" | "dylib" | "proc-macro"))
}

fn read_exposed(path: &Path) -> Result<BTreeSet<String>> {
	let text = std::fs::read(path).with_context(|| format!("reading {}", path.display()))?;
	let doc: serde_json::Value =
		serde_json::from_slice(&text).with_context(|| format!("parsing {}", path.display()))?;
	rustdoc::exposed(&doc).with_context(|| format!("walking {}", path.display()))
}

/// Run `cargo-semver-checks` on two rustdoc JSON files, reading each failed lint it prints.
/// A compatible release is assumed, so only lints needing an incompatible one fail.
fn semver_checks(baseline: &Path, current: &Path) -> Result<Vec<Break>> {
	let output = Command::new("cargo-semver-checks")
		.args([
			"semver-checks",
			"check-release",
			"--release-type",
			"minor",
			"--color",
			"never",
		])
		.arg("--baseline-rustdoc")
		.arg(baseline)
		.arg("--current-rustdoc")
		.arg(current)
		// It reads no manifest when given both files, so it runs where none is.
		.current_dir(baseline.parent().expect("a file has a directory"))
		.output()
		.context("running cargo-semver-checks (is it installed? `nix develop` provides it)")?;
	let stdout = String::from_utf8_lossy(&output.stdout);
	match output.status.code() {
		Some(0) => Ok(Vec::new()),
		// Its exit code for failed lints.
		Some(100) => {
			let breaks = parse(&stdout);
			if breaks.is_empty() {
				bail!(
					"cargo-semver-checks failed lints but printed none:\n{stdout}{}",
					String::from_utf8_lossy(&output.stderr)
				);
			}
			Ok(breaks)
		}
		_ => bail!(
			"cargo-semver-checks failed ({}):\n{}",
			output.status,
			String::from_utf8_lossy(&output.stderr)
		),
	}
}

/// Each `--- failure <id>: <name> ---` block and the items under its `Failed in:`.
fn parse(stdout: &str) -> Vec<Break> {
	let mut breaks: Vec<Break> = Vec::new();
	// The failure whose `Failed in:` lines are being read, if any.
	let mut open = false;
	let mut items = false;
	for line in stdout.lines() {
		if let Some(header) = line.strip_prefix("--- ").and_then(|l| l.strip_suffix(" ---")) {
			(open, items) = (false, false);
			if let Some((id, name)) = header.strip_prefix("failure ").and_then(|h| h.split_once(": ")) {
				open = true;
				breaks.push(Break {
					source: Source::CargoSemverChecks,
					id: Some(id.to_string()),
					message: name.to_string(),
					items: Vec::new(),
				});
			}
		} else if line == "Failed in:" {
			items = open;
		} else if items && let Some(item) = line.strip_prefix("  ") {
			breaks
				.last_mut()
				.expect("an open failure")
				.items
				.push(item.trim().to_string());
		} else {
			items = false;
		}
	}
	breaks
}

/// What enabling a feature turns on, transitively: features, dependencies (`dep:x`), and
/// dependency features (`x?/f`, active once `x` is). `x/f` is both `dep:x` and `x?/f`, so each
/// spelling of one activation compares equal.
fn closure(features: &BTreeMap<String, Vec<String>>, start: &str) -> BTreeSet<String> {
	let mut out = BTreeSet::new();
	let mut stack = vec![start.to_string()];
	while let Some(atom) = stack.pop() {
		if let Some((dep, feature)) = atom.split_once('/') {
			if let Some(dep) = dep.strip_suffix('?') {
				out.insert(format!("{dep}?/{feature}"));
			} else {
				out.insert(format!("{dep}?/{feature}"));
				out.insert(format!("dep:{dep}"));
				// It also turns on a feature named for the dependency, implicit or not.
				if features.contains_key(dep) {
					stack.push(dep.to_string());
				}
			}
			continue;
		}
		if !out.insert(atom.clone()) {
			continue;
		}
		if let Some(implied) = features.get(&atom) {
			stack.extend(implied.iter().cloned());
		}
	}
	out
}

/// Each way `current`'s features break a caller of `baseline`'s: a public feature removed, or
/// one (`default` included) that no longer turns on something it did.
fn features(baseline: &BTreeMap<String, Vec<String>>, current: &BTreeMap<String, Vec<String>>) -> Vec<String> {
	let mut breaks = Vec::new();
	for feature in baseline.keys().filter(|f| !rustdoc::private(f)) {
		if feature != "default" && !current.contains_key(feature) {
			breaks.push(format!("feature `{feature}` removed"));
			continue;
		}
		let now = if current.contains_key(feature) {
			closure(current, feature)
		} else {
			BTreeSet::new()
		};
		let then = closure(baseline, feature);
		let lost: Vec<&String> = then
			.difference(&now)
			.filter(|atom| *atom != feature && !rustdoc::private(atom))
			.collect();
		if !lost.is_empty() {
			let lost: Vec<String> = lost.iter().map(|a| format!("`{a}`")).collect();
			breaks.push(format!("feature `{feature}` no longer enables {}", lost.join(", ")));
		}
	}
	breaks
}

/// Hold each package defining an exposed library to its published line: a publishable
/// workspace member goes to the solver, which breaks the crate once the member's next version
/// leaves it; any other breaks the crate now when its resolved version moved to an incompatible one.
fn dependencies(workspace: &Workspace, names: &BTreeSet<String>, before: &Graph, after: &Graph) -> Report {
	let mut report = Report::default();
	for name in names {
		let (Some(then), Some(now)) = (before.get(name), after.get(name)) else {
			continue;
		};
		for (package, published) in then {
			if workspace.get(package).is_some_and(|k| k.publish) {
				let req = VersionReq::parse(&format!("^{published}")).expect("a version is a requirement");
				report.exposes.push((package.clone(), req));
			} else if let Some(current) = now.get(package)
				&& crate::solve::incompatible(published, current)
			{
				report.breaks.push(Break {
					source: Source::PublicDependency,
					id: None,
					message: format!("public API exposes {package}, which moved from {published} to {current}"),
					items: Vec::new(),
				});
			}
		}
	}
	report
}

#[cfg(test)]
mod tests {
	use super::*;

	fn features_of(pairs: &[(&str, &[&str])]) -> BTreeMap<String, Vec<String>> {
		pairs
			.iter()
			.map(|(k, v)| (k.to_string(), v.iter().map(|s| s.to_string()).collect()))
			.collect()
	}

	#[test]
	fn feature_breaks_follow_what_each_feature_enables() {
		let base = features_of(&[
			("default", &["client", "server"]),
			("client", &["dep:reqwest"]),
			("server", &["_internal"]),
			("_internal", &["dep:hyper"]),
			("full", &["tokio/full"]),
			("serve", &["dep:tokio", "tokio/net"]),
			("gone", &[]),
			("_scratch", &[]),
		]);
		// Refactored without loss: `server` reaches hyper directly, `serve` spells tokio once, and
		// `_scratch` may go.
		let same = features_of(&[
			("default", &["client", "server"]),
			("client", &["dep:reqwest"]),
			("server", &["dep:hyper"]),
			("full", &["tokio/full", "tokio/extra"]),
			("serve", &["tokio/net"]),
			("gone", &[]),
		]);
		assert_eq!(features(&base, &same), Vec::<String>::new());
		let broken = features_of(&[
			("default", &["server"]),
			("client", &["dep:reqwest"]),
			("server", &["_internal"]),
			("_internal", &[]),
			("full", &["tokio?/full"]),
			("serve", &["tokio?/net"]),
		]);
		assert_eq!(
			features(&base, &broken),
			[
				"feature `default` no longer enables `client`, `dep:hyper`, `dep:reqwest`",
				"feature `full` no longer enables `dep:tokio`",
				"feature `gone` removed",
				"feature `serve` no longer enables `dep:tokio`",
				"feature `server` no longer enables `dep:hyper`",
			]
		);
	}

	#[test]
	fn parses_failed_lints() {
		let out = "
--- failure function_missing: pub fn removed or renamed ---

Description:
A publicly-visible function cannot be imported by its prior path.
        ref: https://doc.rust-lang.org/cargo/reference/semver.html#item-remove

Failed in:
  function x::g, previously in file src/lib.rs:1
  function x::h, previously in file src/lib.rs:2

--- warning function_marked_deprecated: function #[deprecated] added ---

Failed in:
  function x::k in src/lib.rs:3
";
		let breaks = parse(out);
		assert_eq!(breaks.len(), 1);
		assert_eq!(breaks[0].id.as_deref(), Some("function_missing"));
		assert_eq!(breaks[0].message, "pub fn removed or renamed");
		assert_eq!(
			breaks[0].items,
			[
				"function x::g, previously in file src/lib.rs:1",
				"function x::h, previously in file src/lib.rs:2"
			]
		);
	}
}
