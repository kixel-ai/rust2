//! Where Cargo unpacks registry and git packages under `CARGO_HOME`, computed as Cargo names
//! those directories, so vango reads the exact tree Cargo would build.

use std::{
	collections::HashMap,
	fs,
	hash::{Hash, Hasher},
	path::{Path, PathBuf},
};

use anyhow::{Context, Result, bail};
use rustc_stable_hash::StableSipHasher128;
use url::Url;

/// The source Cargo writes in `Cargo.lock` for crates.io, whichever protocol fetched it.
pub const CRATES_IO: &str = "registry+https://github.com/rust-lang/crates.io-index";

/// crates.io's index over the sparse protocol, which Cargo uses unless configured otherwise.
const CRATES_IO_SPARSE: &str = "sparse+https://index.crates.io/";

/// `SourceKind::SparseRegistry`'s discriminant, which Cargo hashes into the directory name.
const SPARSE_REGISTRY: isize = 3;

/// A lock package's source.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum LockSource {
	CratesIo,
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
		if source == CRATES_IO {
			return Ok(Self::CratesIo);
		}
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
		if source.starts_with("registry+") || source.starts_with("sparse+") {
			bail!("vango reads only crates.io packages, not `{source}`");
		}
		bail!("unknown package source `{source}`")
	}
}

/// Cargo's canonical form of a git URL, which names its checkout directory: GitHub lowercased,
/// a trailing slash and `.git` dropped.
pub fn canonical_git_url(url: &Url) -> Result<Url> {
	let mut url = url.clone();
	if url.cannot_be_a_base() {
		bail!("git URL `{url}` cannot be a base");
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

/// `$CARGO_HOME/registry/src/<dir>`, where Cargo unpacks crates.io packages.
pub fn crates_io_dir(cargo_home: &Path) -> PathBuf {
	let url = Url::parse(CRATES_IO_SPARSE).expect("valid");
	// The sparse URL's scheme is not special, so stripping its trailing slash empties the path.
	let mut canonical = url.clone();
	canonical.path_segments_mut().expect("has a path").pop_if_empty();
	let hash = short_hash((SPARSE_REGISTRY, canonical.as_str()));
	cargo_home
		.join("registry/src")
		.join(format!("{}-{hash}", url.host_str().expect("has a host")))
}

/// The directory name Cargo gives a git repository under `git/db` and `git/checkouts`.
pub fn git_ident(url: &Url) -> Result<String> {
	let canonical = canonical_git_url(url)?;
	let name = canonical
		.path_segments()
		.and_then(|mut s| s.next_back())
		.filter(|s| !s.is_empty())
		.unwrap_or("_empty");
	Ok(format!("{name}-{}", short_hash(canonical.as_str())))
}

/// The checkout of `source`'s locked commit, which Cargo names by an abbreviation of it.
pub fn git_checkout(cargo_home: &Path, source: &GitSource) -> Result<PathBuf> {
	let dir = cargo_home.join("git/checkouts").join(git_ident(&source.url)?);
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
		[] | [_] => bail!(
			"{} at {} is not checked out under {}; run `cargo fetch --locked`",
			source.url,
			source.commit,
			dir.display()
		),
		_ => bail!("several checkouts in {} abbreviate {}", dir.display(), source.commit),
	}
}

/// Every `[package]` manifest in a git checkout, by package name, in the order Cargo walks the
/// checkout: sorted, depth first, skipping hidden directories, submodules, and target directories.
pub fn git_packages(checkout: &Path) -> Result<HashMap<String, Vec<PathBuf>>> {
	let mut found: HashMap<String, Vec<PathBuf>> = HashMap::new();
	walk(checkout, checkout, &mut found)?;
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
