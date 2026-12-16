//! Where Cargo unpacks registry and git packages under `CARGO_HOME`, computed as Cargo names
//! those directories, so vango reads the exact tree Cargo would build.

use std::{
	collections::{BTreeMap, HashMap, HashSet, VecDeque},
	fs,
	hash::{Hash, Hasher},
	path::{Path, PathBuf},
};

use anyhow::{Context, Result, anyhow, bail};
use rustc_stable_hash::StableSipHasher128;
use semver::Version;
use serde::Deserialize;
use url::Url;

/// The source Cargo writes in `Cargo.lock` for crates.io, whichever protocol fetched it.
pub const CRATES_IO: &str = "registry+https://github.com/rust-lang/crates.io-index";

/// crates.io's index over the sparse protocol, which Cargo uses unless configured otherwise.
const CRATES_IO_SPARSE: &str = "sparse+https://index.crates.io/";

/// The name Cargo's configuration gives crates.io.
const CRATES_IO_NAME: &str = "crates-io";

/// Cargo's `SourceKind`, whose discriminant Cargo hashes into a registry's directory name.
#[derive(Clone, Debug, Eq, PartialEq)]
enum Kind {
	/// A git repository, at a `?branch=`, `?tag=`, or `?rev=` reference.
	Git(Option<(String, String)>),
	Registry,
	SparseRegistry,
	LocalRegistry,
	Directory,
}

impl Kind {
	fn discriminant(&self) -> isize {
		match self {
			Self::Git(_) => 0,
			Self::Registry => 2,
			Self::SparseRegistry => 3,
			Self::LocalRegistry => 4,
			Self::Directory => 5,
		}
	}
}

/// A package source as Cargo identifies one: equal when the kinds and canonical URLs are.
#[derive(Clone, Debug)]
pub struct SourceId {
	kind: Kind,
	/// The URL as configured, which names the directory's host and renders in `Cargo.lock`.
	url: Url,
	canonical: Url,
}

impl PartialEq for SourceId {
	fn eq(&self, other: &Self) -> bool {
		self.kind == other.kind && self.canonical == other.canonical
	}
}

impl Eq for SourceId {}

impl SourceId {
	fn new(kind: Kind, url: Url) -> Result<Self> {
		let canonical = canonical_url(&url)?;
		Ok(Self { kind, url, canonical })
	}

	/// crates.io as `Cargo.lock` names it.
	pub fn crates_io() -> Self {
		Self::registry(CRATES_IO.strip_prefix("registry+").expect("prefixed")).expect("valid")
	}

	/// crates.io's sparse index, which Cargo fetches crates.io packages from.
	fn crates_io_sparse() -> Self {
		Self::registry(CRATES_IO_SPARSE).expect("valid")
	}

	/// A remote registry by its index URL: sparse when the URL says `sparse+`, else git.
	pub fn registry(index: &str) -> Result<Self> {
		let url = Url::parse(index).with_context(|| format!("`{index}` is not a registry index URL"))?;
		let kind = if index.starts_with("sparse+") {
			Kind::SparseRegistry
		} else {
			Kind::Registry
		};
		Self::new(kind, url)
	}

	fn local(kind: Kind, path: &Path) -> Result<Self> {
		let url = Url::from_file_path(path).map_err(|()| anyhow!("{} is not an absolute path", path.display()))?;
		Self::new(kind, url)
	}

	fn git(url: &Url, reference: Option<(String, String)>) -> Result<Self> {
		Self::new(Kind::Git(reference), url.clone())
	}

	/// The registry source a `Cargo.lock` source string names.
	fn from_lock(source: &str) -> Result<Self> {
		match source.strip_prefix("registry+") {
			Some(index) => Self::registry(index),
			None if source.starts_with("sparse+") => Self::registry(source),
			None => bail!("unknown package source `{source}`"),
		}
	}

	pub fn is_crates_io(&self) -> bool {
		*self == Self::crates_io()
	}

	/// The URL Cargo's `[patch]` matches a dependency's source by.
	pub fn canonical(&self) -> &Url {
		&self.canonical
	}

	/// The source as `Cargo.lock` and `cargo metadata` write it.
	pub fn lock_string(&self) -> String {
		match &self.kind {
			Kind::Registry => format!("registry+{}", self.url),
			// A sparse URL keeps its `sparse+` prefix.
			Kind::SparseRegistry => self.url.to_string(),
			Kind::LocalRegistry => format!("local-registry+{}", self.url),
			Kind::Directory => format!("directory+{}", self.url),
			Kind::Git(reference) => match reference {
				Some((key, value)) => format!("git+{}?{key}={value}", self.url),
				None => format!("git+{}", self.url),
			},
		}
	}

	/// `$CARGO_HOME/registry/src/<host>-<hash>`, where Cargo unpacks a registry's packages: the
	/// host of its URL and the stable hash of its kind and canonical URL.
	fn unpack_dir(&self, cargo_home: &Path) -> PathBuf {
		let hash = short_hash((self.kind.discriminant(), self.canonical.as_str()));
		let host = self.url.host_str().unwrap_or_default();
		cargo_home.join("registry").join("src").join(format!("{host}-{hash}"))
	}
}

/// A lock package's source.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum LockSource {
	Registry(SourceId),
	Git(GitSource),
}

/// A git lock source: the repository, the reference the manifest named, and the locked commit.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct GitSource {
	pub url: Url,
	/// The `?branch=`, `?tag=`, or `?rev=` query, decoded.
	pub reference: Option<(String, String)>,
	pub commit: String,
}

impl LockSource {
	/// Parse a `Cargo.lock` source string.
	pub fn parse(source: &str) -> Result<Self> {
		if let Some(git) = source.strip_prefix("git+") {
			let (url, commit) = git
				.split_once('#')
				.with_context(|| format!("git source `{source}` has no locked commit"))?;
			let mut url = Url::parse(url).with_context(|| format!("parsing git source `{source}`"))?;
			let mut pairs = url.query_pairs();
			let reference = pairs.next().map(|(k, v)| (k.into_owned(), v.into_owned()));
			if pairs.next().is_some()
				|| reference
					.as_ref()
					.is_some_and(|(k, _)| !matches!(k.as_str(), "branch" | "tag" | "rev"))
			{
				bail!("git source `{source}` has an unknown query");
			}
			url.set_query(None);
			if commit.len() < 7 || !commit.bytes().all(|b| b.is_ascii_hexdigit()) {
				bail!("git source `{source}` locks no commit hash");
			}
			return Ok(Self::Git(GitSource {
				url,
				reference,
				commit: commit.to_owned(),
			}));
		}
		SourceId::from_lock(source).map(Self::Registry)
	}
}

/// Where Cargo reads a registry or git package from once source replacement applies.
#[derive(Debug, Eq, PartialEq)]
pub enum Origin {
	/// A registry's unpack directory under `CARGO_HOME`, holding `<name>-<version>`.
	Unpacked(PathBuf),
	/// A `directory` source, whose subdirectories each hold a package.
	Directory(PathBuf),
	Git(GitSource),
}

/// One `[source.<name>]` table.
#[derive(Debug)]
struct SourceDef {
	id: SourceId,
	replace_with: Option<String>,
}

/// Cargo's registries and source replacement: `[registries.<name>] index` and `[source.<name>]`.
#[derive(Debug)]
pub struct Sources {
	/// `[registries.<name>] index`, by name.
	registries: BTreeMap<String, String>,
	/// `[source.<name>]` tables, by name.
	defs: BTreeMap<String, SourceDef>,
	/// The name each defined source goes by, which `replace-with` chains start from.
	names: Vec<(SourceId, String)>,
}

impl Default for Sources {
	fn default() -> Self {
		let mut sources = Self {
			registries: BTreeMap::new(),
			defs: BTreeMap::new(),
			names: Vec::new(),
		};
		// As Cargo does, crates.io's lock source points at the sparse index it fetches from.
		for id in [SourceId::crates_io(), SourceId::crates_io_sparse()] {
			sources
				.define(CRATES_IO_NAME, id, None)
				.expect("crates.io may be defined twice");
		}
		sources
	}
}

/// A `[source.<name>]` table's location key.
pub enum Location {
	Registry(String),
	LocalRegistry(PathBuf),
	Directory(PathBuf),
	Git {
		url: String,
		reference: Option<(String, String)>,
	},
}

impl Sources {
	/// Add `[registries.<name>] index`.
	pub fn add_registry(&mut self, name: String, index: String) {
		self.registries.insert(name, index);
	}

	/// Add `[source.<name>]`, which names crates.io when it sets no location.
	pub fn add_source(&mut self, name: &str, location: Option<Location>, replace_with: Option<String>) -> Result<()> {
		let id = match location {
			Some(Location::Registry(index)) => SourceId::registry(&index)?,
			Some(Location::LocalRegistry(path)) => SourceId::local(Kind::LocalRegistry, &path)?,
			Some(Location::Directory(path)) => SourceId::local(Kind::Directory, &path)?,
			Some(Location::Git { url, reference }) => {
				let url = Url::parse(&url).with_context(|| format!("`source.{name}.git` is not a URL"))?;
				SourceId::git(&url, reference)?
			}
			None if name == CRATES_IO_NAME => SourceId::crates_io_sparse(),
			None => bail!("`source.{name}` names no location; set `registry`, `local-registry`, `directory`, or `git`"),
		};
		self.define(name, id, replace_with)
	}

	fn define(&mut self, name: &str, id: SourceId, replace_with: Option<String>) -> Result<()> {
		match self.names.iter().position(|(known, _)| *known == id) {
			Some(index) if name == CRATES_IO_NAME => self.names[index].1 = name.to_owned(),
			Some(index) => bail!(
				"`source.{name}` defines {}, which `source.{}` already defines",
				id.lock_string(),
				self.names[index].1
			),
			None => self.names.push((id.clone(), name.to_owned())),
		}
		self.defs.insert(name.to_owned(), SourceDef { id, replace_with });
		Ok(())
	}

	/// The registry a manifest names, from `registries.<name>.index` or
	/// `CARGO_REGISTRIES_<NAME>_INDEX`, or `None` where neither configures it.
	pub fn registry(&self, name: &str) -> Result<Option<SourceId>> {
		if name == CRATES_IO_NAME {
			return Ok(Some(SourceId::crates_io()));
		}
		let var = format!("CARGO_REGISTRIES_{}_INDEX", name.to_uppercase().replace('-', "_"));
		std::env::var(&var)
			.ok()
			.filter(|value| !value.is_empty())
			.or_else(|| self.registries.get(name).cloned())
			.map(|index| SourceId::registry(&index).with_context(|| format!("in `registries.{name}.index`")))
			.transpose()
	}

	/// The source Cargo reads `id`'s packages from: the end of its `replace-with` chain, if any.
	fn replacement(&self, id: &SourceId) -> Result<Option<SourceId>> {
		let Some((_, start)) = self.names.iter().find(|(known, _)| known == id) else {
			return Ok(None);
		};
		let mut name = start.as_str();
		let mut seen = vec![name];
		loop {
			let Some(def) = self.defs.get(name) else {
				// A name no `[source]` table defines points at a registry.
				return self.registry(name)?.map(Some).with_context(|| {
					format!("`replace-with = \"{name}\"` names no `[source.{name}]` or `[registries.{name}]`")
				});
			};
			let Some(next) = &def.replace_with else {
				return Ok((def.id != *id).then(|| def.id.clone()));
			};
			if seen.contains(&next.as_str()) {
				bail!("`source.{name}.replace-with` closes a cycle of source replacements");
			}
			seen.push(next);
			name = next;
		}
	}

	/// Where Cargo reads packages of the `Cargo.lock` source `source` from.
	pub fn origin(&self, cargo_home: &Path, source: &str) -> Result<Origin> {
		let (id, git) = match LockSource::parse(source)? {
			LockSource::Registry(id) => (id, None),
			LockSource::Git(git) => (SourceId::git(&git.url, git.reference.clone())?, Some(git)),
		};
		let replaced = self.replacement(&id)?;
		let id = match (replaced, git) {
			(None, Some(git)) => return Ok(Origin::Git(git)),
			(Some(replaced), _) => replaced,
			(None, None) => id,
		};
		match &id.kind {
			Kind::Registry | Kind::SparseRegistry | Kind::LocalRegistry => {
				Ok(Origin::Unpacked(id.unpack_dir(cargo_home)))
			}
			Kind::Directory => Ok(Origin::Directory(
				id.url
					.to_file_path()
					.map_err(|()| anyhow!("{} is not a directory path", id.url))?,
			)),
			Kind::Git(_) => bail!(
				"vango does not read packages of `{source}` replaced by the git repository {}",
				id.url
			),
		}
	}
}

/// A `directory` source: each subdirectory not hidden that holds a `Cargo.toml` is one package,
/// as `cargo vendor` writes them, with its checksum in `.cargo-checksum.json`.
#[derive(Debug)]
pub struct Directory {
	root: PathBuf,
	packages: HashMap<(String, Version), (PathBuf, Option<String>)>,
}

#[derive(Deserialize)]
struct Checksum {
	package: Option<String>,
}

impl Directory {
	pub fn read(root: &Path) -> Result<Self> {
		let mut packages = HashMap::new();
		let entries = fs::read_dir(root).with_context(|| format!("reading directory source {}", root.display()))?;
		for entry in entries {
			let dir = entry?.path();
			let manifest = dir.join("Cargo.toml");
			if dir.file_name().is_some_and(|n| n.to_string_lossy().starts_with('.')) || !manifest.exists() {
				continue;
			}
			let text = fs::read_to_string(&manifest).with_context(|| format!("reading {}", manifest.display()))?;
			let table: toml::Table =
				toml::from_str(&text).with_context(|| format!("parsing {}", manifest.display()))?;
			let package = table
				.get("package")
				.with_context(|| format!("{} has no `[package]`", manifest.display()))?;
			let name = package
				.get("name")
				.and_then(toml::Value::as_str)
				.with_context(|| format!("{} names no package", manifest.display()))?;
			// `cargo vendor` writes normalized manifests, so the version is never inherited.
			let version = package
				.get("version")
				.and_then(toml::Value::as_str)
				.map_or(Ok(Version::new(0, 0, 0)), Version::parse)
				.with_context(|| format!("{} has an invalid version", manifest.display()))?;
			let file = dir.join(".cargo-checksum.json");
			let text = fs::read_to_string(&file).with_context(|| format!("reading {}", file.display()))?;
			let checksum: Checksum =
				serde_json::from_str(&text).with_context(|| format!("parsing {}", file.display()))?;
			let key = (name.to_owned(), version);
			if let Some((other, _)) = packages.insert(key.clone(), (manifest.clone(), checksum.package)) {
				bail!(
					"{} and {} are both {} v{}",
					other.display(),
					manifest.display(),
					key.0,
					key.1
				);
			}
		}
		Ok(Self {
			root: root.to_owned(),
			packages,
		})
	}

	/// The manifest of `name` at `version`, whose checksum must be the one the lock records.
	pub fn manifest(&self, name: &str, version: &Version, locked: Option<&str>) -> Result<PathBuf> {
		let (manifest, checksum) = self
			.packages
			.get(&(name.to_owned(), version.clone()))
			.with_context(|| format!("{name} v{version} is not in directory source {}", self.root.display()))?;
		if checksum.as_deref() != locked {
			bail!(
				"{name} v{version} in {} has checksum {}, but `Cargo.lock` records {}",
				self.root.display(),
				checksum.as_deref().unwrap_or("none"),
				locked.unwrap_or("none")
			);
		}
		Ok(manifest.clone())
	}
}

/// Cargo's canonical form of a source URL, which identifies the source and names its directory:
/// GitHub lowercased, a trailing slash and `.git` dropped.
pub fn canonical_url(url: &Url) -> Result<Url> {
	let mut url = url.clone();
	if url.cannot_be_a_base() {
		bail!("source URL `{url}` cannot be a base");
	}
	if url.path().ends_with('/') {
		url.path_segments_mut().expect("checked").pop_if_empty();
	}
	if url.host_str() == Some("github.com") {
		url = format!("https{}", &url[url::Position::AfterScheme..]).parse()?;
		let path = url.path().to_lowercase();
		url.set_path(&path);
	}
	if let Some(last) = url.path_segments().and_then(|mut s| s.next_back())
		&& let Some(stem) = last.strip_suffix(".git")
	{
		let stem = stem.to_owned();
		url.path_segments_mut().expect("checked").pop().push(&stem);
	}
	Ok(url)
}

/// Cargo's stable short hash: SipHash-1-3-128 with zero keys, truncated to 64 bits, little endian.
fn short_hash(value: impl Hash) -> String {
	let mut hasher = StableSipHasher128::new();
	value.hash(&mut hasher);
	Hasher::finish(&hasher)
		.to_le_bytes()
		.iter()
		.map(|b| format!("{b:02x}"))
		.collect()
}

/// The directory name Cargo gives a git repository under `git/db` and `git/checkouts`.
pub fn git_ident(url: &Url) -> Result<String> {
	let canonical = canonical_url(url)?;
	let name = canonical
		.path_segments()
		.and_then(|mut s| s.next_back())
		.filter(|s| !s.is_empty())
		.unwrap_or("_empty");
	Ok(format!("{name}-{}", short_hash(canonical.as_str())))
}

/// A missing input that Cargo can supply with a single fetch.
#[derive(Debug)]
pub enum Missing {
	Lock,
	Package,
}
impl std::fmt::Display for Missing {
	fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
		f.write_str(match self {
			Self::Lock => "missing Cargo.lock, run `cargo generate-lockfile` to create it",
			Self::Package => "missing package source",
		})
	}
}
impl std::error::Error for Missing {}

/// The checkout of `source`'s locked commit, which Cargo names by an abbreviation of it.
pub fn git_checkout(cargo_home: &Path, source: &GitSource) -> Result<PathBuf> {
	let dir = cargo_home.join("git").join("checkouts").join(git_ident(&source.url)?);
	let entries = fs::read_dir(&dir).ok().into_iter().flatten().flatten();
	let found: Vec<PathBuf> = entries
		.filter(|entry| {
			let name = entry.file_name();
			let name = name.to_string_lossy();
			name.len() >= 7 && source.commit.starts_with(name.as_ref())
		})
		.map(|entry| entry.path())
		.collect();
	match found.as_slice() {
		[one] if one.join(".cargo-ok").is_file() => Ok(one.clone()),
		[] | [_] => Err(Missing::Package).with_context(|| {
			format!(
				"{} at {} is not checked out under {}; run `cargo fetch --locked`",
				source.url,
				source.commit,
				dir.display()
			)
		}),
		_ => bail!("several checkouts in {} abbreviate {}", dir.display(), source.commit),
	}
}

/// Every `[package]` manifest in a git checkout, by package name, in the order Cargo walks the
/// checkout: sorted, depth first, skipping hidden directories, submodules, and target directories.
pub fn git_packages(checkout: &Path) -> Result<HashMap<String, Vec<PathBuf>>> {
	let mut found: HashMap<String, Vec<PathBuf>> = HashMap::new();
	walk(checkout, checkout, &mut found)?;
	// Cargo also follows declared paths, even into directories excluded from its walk.
	// Only visit the referenced manifest, never the rest of a submodule.
	let mut pending: VecDeque<_> = found.values().flatten().cloned().collect();
	pending.make_contiguous().sort();
	let mut seen: HashSet<_> = pending.iter().cloned().collect();
	let mut roots = crate::discover::Roots::default();
	let boundary = checkout.canonicalize()?;
	while let Some(path) = pending.pop_front() {
		let Ok(manifest) = roots.manifest(&path) else { continue };
		let workspace = roots
			.find(&path, Some(checkout))
			.ok()
			.flatten()
			.filter(|root| root.starts_with(checkout))
			.and_then(|root| roots.manifest(&root).ok());
		for dir in manifest.path_dependencies(workspace.as_deref(), true) {
			let path = dir.join("Cargo.toml");
			if !path.starts_with(checkout) || !seen.insert(path.clone()) || !path.is_file() {
				continue;
			}
			let canonical = path.canonicalize()?;
			if canonical != boundary.join(path.strip_prefix(checkout)?) {
				continue;
			}
			if let Ok(dep) = roots.manifest(&path)
				&& let Some(name) = dep.package_name()
			{
				found.entry(name.to_owned()).or_default().push(path.clone());
				pending.push_back(path);
			}
		}
	}
	Ok(found)
}

fn walk(root: &Path, dir: &Path, found: &mut HashMap<String, Vec<PathBuf>>) -> Result<()> {
	if dir != root {
		if dir.file_name().is_some_and(|n| n.to_string_lossy().starts_with('.')) || dir.join(".git").exists() {
			return Ok(());
		}
		if dir.file_name().is_some_and(|n| n == "target")
			&& dir.parent().is_some_and(|p| p.join("Cargo.toml").is_file())
		{
			return Ok(());
		}
	}
	let manifest = dir.join("Cargo.toml");
	if manifest.is_file() {
		let text = fs::read_to_string(&manifest).with_context(|| format!("reading {}", manifest.display()))?;
		// Cargo skips a manifest in a checkout that does not parse.
		if let Ok(table) = toml::from_str::<toml::Table>(&text)
			&& let Some(name) = table
				.get("package")
				.or_else(|| table.get("project"))
				.and_then(|p| p.get("name"))
				.and_then(toml::Value::as_str)
		{
			found.entry(name.to_owned()).or_default().push(manifest);
		}
	}
	let mut entries = fs::read_dir(dir)
		.with_context(|| format!("reading {}", dir.display()))?
		.collect::<std::io::Result<Vec<_>>>()?;
	entries.sort_by_key(fs::DirEntry::file_name);
	for entry in entries {
		if entry.file_type()?.is_dir() {
			walk(root, &entry.path(), found)?;
		}
	}
	Ok(())
}

#[cfg(test)]
mod test;
