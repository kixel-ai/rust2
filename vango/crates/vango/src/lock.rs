//! `Cargo.lock`, read as the resolved dependency graph vango builds against.

use std::{collections::HashMap, fs, ops::Range, path::Path};

use anyhow::{Context, Result, bail};
use semver::Version;
use serde::Deserialize;
use toml::Spanned;

use crate::manifest::span_error;

/// The lockfile formats this reader understands.
const VERSIONS: [u32; 2] = [3, 4];

/// One `[[package]]` entry.
#[derive(Debug)]
pub struct Entry {
	pub name: String,
	pub version: Version,
	/// The source string, `None` for a path package.
	pub source: Option<String>,
	/// The package's checksum, which a `directory` source must agree with.
	pub checksum: Option<String>,
	/// Indices of the entries this one depends on.
	pub dependencies: Vec<usize>,
}

/// One `[[patch.unused]]` entry. A path replacement has no source.
#[derive(Debug)]
pub struct Unused {
	pub name: String,
	pub version: Version,
	pub source: Option<String>,
}

/// A parsed `Cargo.lock`.
#[derive(Debug)]
pub struct Lock {
	pub entries: Vec<Entry>,
	/// `[[patch.unused]]`: each `[patch]` replacement no declaration accepted.
	pub unused_patches: Vec<Unused>,
	by_key: HashMap<(String, Version, Option<String>), usize>,
	by_name: HashMap<String, Vec<usize>>,
}

#[derive(Deserialize)]
#[serde(rename_all = "kebab-case")]
struct File {
	version: Option<Spanned<u32>>,
	#[serde(default)]
	package: Vec<Spanned<RawEntry>>,
	#[serde(default)]
	patch: Option<RawPatch>,
	#[serde(default)]
	metadata: Option<Spanned<toml::Table>>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawPatch {
	#[serde(default)]
	unused: Vec<RawUnused>,
}

#[derive(Deserialize)]
struct RawUnused {
	name: String,
	version: String,
	source: Option<String>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawEntry {
	name: String,
	version: String,
	source: Option<String>,
	#[serde(default)]
	checksum: Option<String>,
	#[serde(default)]
	dependencies: Vec<Spanned<String>>,
	#[serde(default)]
	replace: Option<String>,
}

impl Lock {
	pub fn read(path: &Path) -> Result<Self> {
		let text = fs::read_to_string(path)
			.with_context(|| format!("reading {}; run `cargo generate-lockfile` to create it", path.display()))?;
		let file: File = toml::from_str(&text).with_context(|| format!("parsing {}", path.display()))?;
		let error = |span: Range<usize>, message: String| span_error(path, &text, span, message);
		match &file.version {
			Some(version) if VERSIONS.contains(version.get_ref()) => {}
			Some(version) => {
				return Err(error(
					version.span(),
					format!("vango reads lockfile versions 3 and 4, not {}", version.get_ref()),
				));
			}
			None => bail!(
				"{} is in a lockfile format older than version 3; update it with a newer Cargo",
				path.display()
			),
		}
		if let Some(metadata) = &file.metadata {
			return Err(error(
				metadata.span(),
				"`[metadata]` belongs to lockfile versions before 3".into(),
			));
		}
		let unused_patches = file
			.patch
			.into_iter()
			.flat_map(|patch| patch.unused)
			.map(|unused| {
				let version = Version::parse(&unused.version).with_context(|| {
					format!(
						"{}: `[[patch.unused]]` {} has an invalid version",
						path.display(),
						unused.name
					)
				})?;
				Ok(Unused {
					name: unused.name,
					version,
					source: unused.source,
				})
			})
			.collect::<Result<_>>()?;
		let mut entries = Vec::with_capacity(file.package.len());
		let mut by_key = HashMap::new();
		let mut by_name = HashMap::new();
		let mut raw_deps = Vec::with_capacity(file.package.len());
		for raw in file.package {
			let span = raw.span();
			let raw = raw.into_inner();
			if raw.replace.is_some() {
				return Err(error(span, "vango does not support `[replace]`".into()));
			}
			let version =
				Version::parse(&raw.version).map_err(|e| error(span.clone(), format!("invalid version: {e}")))?;
			let key = (raw.name.clone(), version.clone(), raw.source.clone());
			by_name
				.entry(raw.name.clone())
				.or_insert_with(Vec::new)
				.push(entries.len());
			if by_key.insert(key, entries.len()).is_some() {
				return Err(error(span, format!("{} {} is locked twice", raw.name, raw.version)));
			}
			entries.push(Entry {
				name: raw.name,
				version,
				source: raw.source,
				checksum: raw.checksum,
				dependencies: Vec::new(),
			});
			raw_deps.push(raw.dependencies);
		}
		let mut lock = Self {
			entries,
			unused_patches,
			by_key,
			by_name,
		};
		for (index, deps) in raw_deps.into_iter().enumerate() {
			let deps = deps
				.into_iter()
				.map(|dep| {
					lock.find(dep.get_ref())
						.map_err(|e| error(dep.span(), format!("{e:#}")))
				})
				.collect::<Result<_>>()?;
			lock.entries[index].dependencies = deps;
		}
		Ok(lock)
	}

	/// The entry for exactly this package.
	pub fn get(&self, name: &str, version: &Version, source: Option<&str>) -> Option<usize> {
		self.by_key
			.get(&(name.to_owned(), version.clone(), source.map(str::to_owned)))
			.copied()
	}

	/// Resolve a dependency reference: `name`, `name version`, or `name version (source)`.
	fn find(&self, reference: &str) -> Result<usize> {
		let mut parts = reference.splitn(3, ' ');
		let name = parts.next().unwrap_or_default();
		let version = parts.next().map(Version::parse).transpose()?;
		let source = match parts.next() {
			Some(source) => Some(
				source
					.strip_prefix('(')
					.and_then(|s| s.strip_suffix(')'))
					.with_context(|| format!("malformed source in `{reference}`"))?,
			),
			None => None,
		};
		let found: Vec<usize> = self
			.by_name
			.get(name)
			.into_iter()
			.flatten()
			.copied()
			.filter(|&index| {
				let e = &self.entries[index];
				version.as_ref().is_none_or(|v| *v == e.version)
					&& source.is_none_or(|s| e.source.as_deref().is_some_and(|own| same_source(own, s)))
			})
			.collect();
		// A reference omits the source of a path package even when another source shares its version.
		let found = match found.as_slice() {
			[_, _, ..] if source.is_none() => found
				.iter()
				.copied()
				.filter(|&index| self.entries[index].source.is_none())
				.collect(),
			_ => found,
		};
		match found.as_slice() {
			[one] => Ok(*one),
			[] => bail!("`{reference}` names no locked package"),
			_ => bail!("`{reference}` names several locked packages"),
		}
	}
}

/// A dependency reference names a git source without its locked commit.
fn same_source(full: &str, reference: &str) -> bool {
	full == reference || full.split_once('#').is_some_and(|(base, _)| base == reference)
}
