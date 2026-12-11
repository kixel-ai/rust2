//! What a sparse index says each crate published, and the `.crate` archives it serves.

use std::collections::BTreeMap;
use std::path::PathBuf;

use anyhow::{Context, Result, bail, ensure};
use semver::{Version, VersionReq};
use serde::Deserialize;
use sha2::{Digest, Sha256};

/// crates.io's sparse index.
pub const CRATES_IO: &str = "https://index.crates.io/";

/// The most an index file or `.crate` archive may be, far above crates.io's own 10 MiB cap,
/// so a hostile server cannot exhaust memory.
const LIMIT: u64 = 64 << 20;

/// A sparse index: crates.io's, a mirror's URL, or a directory laid out the same way.
pub struct Index {
	source: Source,
	/// The `dl` template from the index's `config.json`.
	dl: String,
	/// The registry's web API, from `config.json`, which `publish` exchanges tokens with.
	pub api: Option<String>,
	agent: ureq::Agent,
}

enum Source {
	Http(String),
	Dir(PathBuf),
}

/// One published version, as its index line records it.
#[derive(Clone, Debug, Deserialize)]
pub struct Entry {
	pub vers: Version,
	#[serde(default)]
	pub yanked: bool,
	/// The archive's SHA-256, in hex.
	pub cksum: String,
	#[serde(default)]
	pub deps: Vec<Dependency>,
	#[serde(default)]
	pub features: BTreeMap<String, Vec<String>>,
	#[serde(default)]
	pub features2: BTreeMap<String, Vec<String>>,
}

/// A published dependency as Cargo's sparse index records it.
#[derive(Clone, Debug, Deserialize)]
pub struct Dependency {
	pub name: String,
	pub package: Option<String>,
	pub req: String,
	pub kind: Option<String>,
	pub registry: Option<String>,
	#[serde(default)]
	pub features: Vec<String>,
	#[serde(default)]
	pub optional: bool,
}

impl Entry {
	/// Whether a dependent can request these feature names.
	pub fn supports(&self, requested: &[String]) -> bool {
		requested.iter().all(|name| {
			self.features.contains_key(name)
				|| self.features2.contains_key(name)
				|| self.deps.iter().any(|dep| dep.optional && dep.name == *name)
					&& !self
						.features
						.values()
						.chain(self.features2.values())
						.flatten()
						.any(|item| item.strip_prefix("dep:") == Some(name))
		})
	}
}

#[derive(Deserialize)]
struct Config {
	dl: String,
	api: Option<String>,
}

impl Index {
	/// An `http(s)://` URL or a directory, with its `config.json`.
	pub fn new(location: &str) -> Result<Self> {
		let agent: ureq::Agent = ureq::Agent::config_builder().http_status_as_error(false).build().into();
		let source = if location.starts_with("https://") || location.starts_with("http://") {
			let base = if location.ends_with('/') {
				location.to_string()
			} else {
				format!("{location}/")
			};
			Source::Http(base)
		} else {
			let dir = PathBuf::from(location);
			if !dir.is_dir() {
				bail!("index {location} is neither an http(s) URL nor a directory");
			}
			Source::Dir(dir)
		};
		let mut index = Index {
			source,
			dl: String::new(),
			api: None,
			agent,
		};
		let config = index
			.read("config.json")?
			.with_context(|| format!("index {location} has no config.json"))?;
		let config: Config =
			serde_json::from_slice(&config).with_context(|| format!("parsing {location}'s config.json"))?;
		index.dl = config.dl;
		index.api = config.api.map(|api| api.trim_end_matches('/').to_string());
		Ok(index)
	}

	/// The index's URL, unless it is a directory.
	pub fn url(&self) -> Option<&str> {
		match &self.source {
			Source::Http(base) => Some(base),
			Source::Dir(_) => None,
		}
	}

	/// A file of the index, or none where the index says it does not exist.
	fn read(&self, path: &str) -> Result<Option<Vec<u8>>> {
		match &self.source {
			Source::Dir(dir) => {
				let file = dir.join(path);
				match std::fs::read(&file) {
					Ok(bytes) => Ok(Some(bytes)),
					Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
					Err(e) => Err(e).with_context(|| format!("reading {}", file.display())),
				}
			}
			Source::Http(base) => self.fetch(&format!("{base}{path}")),
		}
	}

	/// An http(s) or file URL; none for the statuses Cargo reads as a name never published.
	fn fetch(&self, url: &str) -> Result<Option<Vec<u8>>> {
		if let Some(path) = url.strip_prefix("file://") {
			// `file:///C:/dir` names `C:/dir` on Windows.
			let path = match path.strip_prefix('/') {
				Some(drive) if cfg!(windows) && drive.as_bytes().get(1) == Some(&b':') => drive,
				_ => path,
			};
			return match std::fs::read(path) {
				Ok(bytes) => Ok(Some(bytes)),
				Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
				Err(e) => Err(e).with_context(|| format!("reading {path}")),
			};
		}
		ensure!(
			url.starts_with("https://") || url.starts_with("http://"),
			"unsupported URL {url}"
		);
		let mut response = self.agent.get(url).call().with_context(|| format!("fetching {url}"))?;
		match response.status().as_u16() {
			200 => Ok(Some(
				response
					.body_mut()
					.with_config()
					.limit(LIMIT)
					.read_to_vec()
					.with_context(|| format!("reading {url}"))?,
			)),
			// Any other status, a 403 from a mirror's access policy included, is an error
			// rather than a first release.
			404 | 410 | 451 => Ok(None),
			status => bail!("fetching {url}: HTTP {status}"),
		}
	}

	/// Every version of `name` ever published, or none if it never was.
	pub fn versions(&self, name: &str) -> Result<Vec<Entry>> {
		let Some(bytes) = self.read(&path(name))? else {
			return Ok(Vec::new());
		};
		let text = String::from_utf8(bytes).with_context(|| format!("the index entry for {name} is not UTF-8"))?;
		text.lines()
			.filter(|line| !line.trim().is_empty())
			.map(|line| {
				serde_json::from_str(line).with_context(|| format!("parsing the index entry for {name}: {line}"))
			})
			.collect()
	}

	/// The `.crate` archive of `name` at `entry`, verified against its checksum.
	pub fn download(&self, name: &str, entry: &Entry) -> Result<Vec<u8>> {
		let url = dl(&self.dl, name, entry);
		let bytes = self.fetch(&url)?.with_context(|| format!("{url} is missing"))?;
		verify(&bytes, &entry.cksum).with_context(|| format!("{name} {} from {url}", entry.vers))?;
		Ok(bytes)
	}
}

/// Check that `bytes` hash to `cksum`.
pub fn verify(bytes: &[u8], cksum: &str) -> Result<()> {
	let actual: String = Sha256::digest(bytes).iter().map(|b| format!("{b:02x}")).collect();
	ensure!(
		actual.eq_ignore_ascii_case(cksum),
		"checksum {actual} does not match the index's {cksum}"
	);
	Ok(())
}

/// A download URL from the index's `dl` template, as Cargo expands it.
fn dl(template: &str, name: &str, entry: &Entry) -> String {
	let markers = ["{crate}", "{version}", "{prefix}", "{lowerprefix}", "{sha256-checksum}"];
	if !markers.iter().any(|m| template.contains(m)) {
		return format!("{}/{name}/{}/download", template.trim_end_matches('/'), entry.vers);
	}
	// The index's own paths are lowercase; `{prefix}` keeps the name's case and
	// `{lowerprefix}` does not, as Cargo expands them.
	template
		.replace("{crate}", name)
		.replace("{version}", &entry.vers.to_string())
		.replace("{prefix}", &prefix(name))
		.replace("{lowerprefix}", &prefix(&name.to_ascii_lowercase()))
		.replace("{sha256-checksum}", &entry.cksum)
}

/// The latest version that is neither yanked nor a prerelease.
pub fn latest(entries: &[Entry]) -> Option<&Entry> {
	entries
		.iter()
		.filter(|e| !e.yanked && e.vers.pre.is_empty())
		.max_by(|a, b| a.vers.cmp(&b.vers))
}

/// The newest usable published version that a packaged requirement accepts.
pub fn matching<'a>(entries: &'a [Entry], req: &VersionReq, features: &[String]) -> Option<&'a Entry> {
	entries
		.iter()
		.filter(|e| !e.yanked && req.matches(&e.vers) && e.supports(features))
		.max_by(|a, b| a.vers.cmp(&b.vers))
}

/// A crate's file in the sparse index layout, lowercased as the index stores it.
fn path(name: &str) -> String {
	let lower = name.to_ascii_lowercase();
	format!("{}/{lower}", prefix(&lower))
}

/// The sparse index's directory for a name, keeping its case.
fn prefix(name: &str) -> String {
	match name.len() {
		1 => "1".to_string(),
		2 => "2".to_string(),
		3 => format!("3/{}", &name[..1]),
		_ => format!("{}/{}", &name[..2], &name[2..4]),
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
	fn download_urls() {
		let entry = Entry {
			vers: Version::new(0, 17, 19),
			yanked: false,
			cksum: "ab".into(),
			deps: Vec::new(),
			features: BTreeMap::new(),
			features2: BTreeMap::new(),
		};
		assert_eq!(
			dl("https://static.crates.io/crates", "moq-relay", &entry),
			"https://static.crates.io/crates/moq-relay/0.17.19/download"
		);
		assert_eq!(
			dl(
				"https://m/{prefix}/{lowerprefix}/{crate}-{version}.crate?{sha256-checksum}",
				"Moq-Relay",
				&entry
			),
			"https://m/Mo/q-/mo/q-/Moq-Relay-0.17.19.crate?ab"
		);
	}

	#[test]
	fn latest_skips_yanked_and_prereleases() {
		let entry = |v: &str, yanked| Entry {
			vers: Version::parse(v).unwrap(),
			yanked,
			cksum: String::new(),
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
