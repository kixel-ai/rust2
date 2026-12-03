//! What crates.io's sparse index says each crate published.

use std::collections::BTreeMap;
use std::path::PathBuf;

use anyhow::{Context, Result, bail};
use semver::Version;
use serde::Deserialize;

/// crates.io's sparse index.
pub const CRATES_IO: &str = "https://index.crates.io/";

/// A sparse index: crates.io's, a mirror's URL, or a directory laid out the same way.
pub enum Index {
	Http { base: String, agent: ureq::Agent },
	Dir(PathBuf),
}

/// One published version, as its index line records it.
#[derive(Clone, Debug, Deserialize)]
pub struct Entry {
	pub vers: Version,
	#[serde(default)]
	pub yanked: bool,
	#[serde(default)]
	pub deps: Vec<IndexDep>,
	#[serde(default)]
	pub features: BTreeMap<String, Vec<String>>,
	/// Features using `dep:` or `?` syntax, which older Cargo cannot read from `features`.
	#[serde(default)]
	pub features2: BTreeMap<String, Vec<String>>,
}

#[derive(Clone, Debug, Deserialize)]
pub struct IndexDep {
	/// The key the dependency is renamed to, or its package name.
	pub name: String,
	pub req: String,
	#[serde(default)]
	pub features: Vec<String>,
	#[serde(default)]
	pub optional: bool,
	#[serde(default = "yes")]
	pub default_features: bool,
	pub target: Option<String>,
	pub kind: Option<String>,
	/// The package name, when `name` is a rename.
	pub package: Option<String>,
}

fn yes() -> bool {
	true
}

impl Index {
	/// An `http(s)://` URL or a directory.
	pub fn new(location: &str) -> Result<Self> {
		if location.starts_with("https://") || location.starts_with("http://") {
			let base = if location.ends_with('/') {
				location.to_string()
			} else {
				format!("{location}/")
			};
			let agent = ureq::Agent::config_builder().http_status_as_error(false).build().into();
			Ok(Index::Http { base, agent })
		} else {
			let dir = PathBuf::from(location);
			if !dir.is_dir() {
				bail!("index {location} is neither an http(s) URL nor a directory");
			}
			Ok(Index::Dir(dir))
		}
	}

	/// Every version of `name` ever published, or none if it never was.
	pub fn versions(&self, name: &str) -> Result<Vec<Entry>> {
		let path = path(name);
		let text = match self {
			Index::Dir(dir) => match std::fs::read_to_string(dir.join(&path)) {
				Ok(text) => text,
				Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(Vec::new()),
				Err(e) => return Err(e).with_context(|| format!("reading {}", dir.join(&path).display())),
			},
			Index::Http { base, agent } => {
				let url = format!("{base}{path}");
				let mut response = agent.get(&url).call().with_context(|| format!("fetching {url}"))?;
				match response.status().as_u16() {
					200 => response
						.body_mut()
						.read_to_string()
						.with_context(|| format!("reading {url}"))?,
					// The statuses Cargo reads as a name never published; any other, a 403 from a
					// mirror's access policy included, is an error rather than a first release.
					404 | 410 | 451 => return Ok(Vec::new()),
					status => bail!("fetching {url}: HTTP {status}"),
				}
			}
		};
		text.lines()
			.filter(|line| !line.trim().is_empty())
			.map(|line| {
				serde_json::from_str(line).with_context(|| format!("parsing the index entry for {name}: {line}"))
			})
			.collect()
	}
}

/// The latest version that is neither yanked nor a prerelease.
pub fn latest(entries: &[Entry]) -> Option<&Entry> {
	entries
		.iter()
		.filter(|e| !e.yanked && e.vers.pre.is_empty())
		.max_by(|a, b| a.vers.cmp(&b.vers))
}

/// A crate's file in the sparse index layout.
fn path(name: &str) -> String {
	let name = name.to_ascii_lowercase();
	match name.len() {
		1 => format!("1/{name}"),
		2 => format!("2/{name}"),
		3 => format!("3/{}/{name}", &name[..1]),
		_ => format!("{}/{}/{name}", &name[..2], &name[2..4]),
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn index_paths() {
		assert_eq!(path("a"), "1/a");
		assert_eq!(path("io"), "2/io");
		assert_eq!(path("kio"), "3/k/kio");
		assert_eq!(path("Moq-Relay"), "mo/q-/moq-relay");
	}

	#[test]
	fn latest_skips_yanked_and_prereleases() {
		let entry = |v: &str, yanked| Entry {
			vers: Version::parse(v).unwrap(),
			yanked,
			deps: Vec::new(),
			features: BTreeMap::new(),
			features2: BTreeMap::new(),
		};
		let entries = [
			entry("0.1.0", false),
			entry("0.1.2", true),
			entry("0.2.0-rc.1", false),
			entry("0.1.1", false),
		];
		assert_eq!(latest(&entries).unwrap().vers, Version::new(0, 1, 1));
		assert!(latest(&[entry("1.0.0", true)]).is_none());
	}
}
