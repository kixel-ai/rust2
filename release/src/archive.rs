//! Each published crate's baseline: its `.crate` archive, read by Cargo itself.

use std::collections::{BTreeMap, BTreeSet};
use std::io::Read;
use std::path::{Component, Path, PathBuf};

use anyhow::{Context, Result, bail, ensure};

use crate::index::{self, Entry, Index};
use crate::workspace::{self, Crate};

/// The most one baseline may unpack to, so a hostile archive cannot fill the disk.
const UNPACKED_LIMIT: u64 = 512 << 20;

/// Files Cargo writes into every archive rather than copying from the crate.
pub fn generated(path: &str) -> bool {
	matches!(
		path,
		"Cargo.toml" | "Cargo.toml.orig" | ".cargo_vcs_info.json" | "Cargo.lock"
	)
}

/// A published version as it shipped.
pub struct Baseline {
	/// Its normalized manifest, as `cargo metadata` reads it.
	pub krate: Crate,
	/// Every file the archive holds, relative to the crate.
	pub files: BTreeSet<String>,
	/// Where the archive is unpacked.
	pub dir: PathBuf,
	/// The archive's verified SHA-256, in hex.
	pub cksum: String,
}

/// The unpacked baselines, which live as long as this does.
pub struct Baselines {
	scratch: tempfile::TempDir,
	pub crates: BTreeMap<String, Baseline>,
}

impl Baselines {
	/// The synthetic workspace holding every unpacked archive.
	pub fn root(&self) -> &Path {
		self.scratch.path()
	}
}

/// Fetch, verify, and unpack each `(name, entry)` under one synthetic workspace, and read
/// every normalized manifest with one offline `cargo metadata`.
pub fn load(index: &Index, root: &Path, cache: &Path, published: &[(String, Entry)]) -> Result<Baselines> {
	let scratch = tempfile::tempdir().context("creating a scratch directory")?;
	if published.is_empty() {
		return Ok(Baselines {
			scratch,
			crates: BTreeMap::new(),
		});
	}
	std::fs::create_dir_all(cache).with_context(|| format!("creating {}", cache.display()))?;
	let unpacked: Vec<Result<(String, BTreeSet<String>)>> = std::thread::scope(|scope| {
		let handles: Vec<_> = published
			.iter()
			.map(|(name, entry)| {
				let scratch = scratch.path();
				scope.spawn(move || -> Result<_> {
					let bytes = fetch(index, cache, name, entry)?;
					let dir = format!("{name}-{}", entry.vers);
					let files = unpack(&bytes, &dir, &scratch.join(&dir))
						.with_context(|| format!("unpacking {name} {}", entry.vers))?;
					Ok((dir, files))
				})
			})
			.collect();
		handles
			.into_iter()
			.map(|h| h.join().expect("an unpacking thread panicked"))
			.collect()
	});
	let mut members = Vec::new();
	let mut files = BTreeMap::new();
	for ((name, _), result) in published.iter().zip(unpacked) {
		let (dir, listed) = result?;
		members.push(format!("{dir:?}"));
		files.insert(name.clone(), (dir, listed));
	}
	let manifest = scratch.path().join("Cargo.toml");
	std::fs::write(
		&manifest,
		format!("[workspace]\nmembers = [{}]\nresolver = \"3\"\n", members.join(", ")),
	)?;
	// From the workspace's root, so its toolchain reads the scratch manifest.
	let (crates, ..) = workspace::metadata(
		root,
		&["--offline".as_ref(), "--manifest-path".as_ref(), manifest.as_os_str()],
	)
	.context("reading the published manifests")?;
	let mut baselines = BTreeMap::new();
	for krate in crates {
		let (dir, listed) = files
			.remove(&krate.name)
			.context("cargo metadata named a crate no archive holds")?;
		let cksum = published
			.iter()
			.find(|(name, _)| *name == krate.name)
			.map(|(_, entry)| entry.cksum.clone())
			.expect("every baseline was published");
		baselines.insert(
			krate.name.clone(),
			Baseline {
				krate,
				files: listed,
				dir: scratch.path().join(dir),
				cksum,
			},
		);
	}
	ensure!(
		files.is_empty(),
		"cargo metadata skipped the archives of {:?}",
		files.keys().collect::<Vec<_>>()
	);
	Ok(Baselines {
		scratch,
		crates: baselines,
	})
}

/// The archive from the cache, or from the index into the cache, verified either way.
pub fn fetch(index: &Index, cache: &Path, name: &str, entry: &Entry) -> Result<Vec<u8>> {
	let path = cache.join(format!("{name}-{}-{}.crate", entry.vers, entry.cksum));
	if let Ok(bytes) = std::fs::read(&path)
		&& index::verify(&bytes, &entry.cksum).is_ok()
	{
		return Ok(bytes);
	}
	let bytes = index.download(name, entry)?;
	// Written aside and renamed, so a concurrent plan never reads half an archive.
	let partial = path.with_extension(format!("{}.partial", std::process::id()));
	std::fs::write(&partial, &bytes).with_context(|| format!("writing {}", partial.display()))?;
	std::fs::rename(&partial, &path).with_context(|| format!("writing {}", path.display()))?;
	Ok(bytes)
}

/// Unpack a `.crate` whose entries all sit under `prefix/` into `dest`, refusing any entry
/// that is not a plain file or directory or that would land outside `dest`.
pub fn unpack(bytes: &[u8], prefix: &str, dest: &Path) -> Result<BTreeSet<String>> {
	let mut archive = tar::Archive::new(flate2::read::GzDecoder::new(bytes));
	let mut files = BTreeSet::new();
	let mut total = 0u64;
	for entry in archive.entries()? {
		let mut entry = entry?;
		let path = entry.path()?.into_owned();
		let mut parts = path.components();
		ensure!(
			parts.next() == Some(Component::Normal(prefix.as_ref())),
			"entry {} is outside {prefix}/",
			path.display()
		);
		let inner: PathBuf = parts.as_path().to_path_buf();
		if !inner.components().all(|c| matches!(c, Component::Normal(_))) {
			bail!("entry {} escapes the archive", path.display());
		}
		match entry.header().entry_type() {
			tar::EntryType::Directory => {
				std::fs::create_dir_all(dest.join(&inner))?;
			}
			tar::EntryType::Regular => {
				total += entry.size();
				ensure!(total <= UNPACKED_LIMIT, "unpacks to more than {UNPACKED_LIMIT} bytes");
				let mut contents = Vec::new();
				entry.read_to_end(&mut contents)?;
				let target = dest.join(&inner);
				std::fs::create_dir_all(target.parent().expect("a file has a directory"))?;
				std::fs::write(&target, contents)?;
				// A build script may run a script it ships directly.
				#[cfg(unix)]
				if entry.header().mode()? & 0o111 != 0 {
					use std::os::unix::fs::PermissionsExt;
					std::fs::set_permissions(&target, std::fs::Permissions::from_mode(0o755))?;
				}
				let name = inner
					.to_str()
					.with_context(|| format!("entry {} is not UTF-8", path.display()))?;
				files.insert(name.replace('\\', "/"));
			}
			other => bail!("entry {} is a {other:?}, not a file", path.display()),
		}
	}
	Ok(files)
}

#[cfg(test)]
mod tests {
	use super::*;

	fn archive(entries: &[(&str, tar::EntryType)]) -> Vec<u8> {
		let mut builder = tar::Builder::new(flate2::write::GzEncoder::new(Vec::new(), flate2::Compression::fast()));
		for (path, kind) in entries {
			let mut header = tar::Header::new_gnu();
			header.set_entry_type(*kind);
			header.set_size(if *kind == tar::EntryType::Regular { 2 } else { 0 });
			header.set_mode(0o644);
			// Raw names, so the test can write the escaping ones a well-behaved builder refuses.
			header.as_old_mut().name[..path.len()].copy_from_slice(path.as_bytes());
			header.set_cksum();
			let data: &[u8] = if *kind == tar::EntryType::Regular { b"x\n" } else { b"" };
			builder.append(&header, data).unwrap();
		}
		builder.into_inner().unwrap().finish().unwrap()
	}

	fn refused(entries: &[(&str, tar::EntryType)]) -> String {
		let dest = tempfile::tempdir().unwrap();
		format!("{:#}", unpack(&archive(entries), "a-0.1.0", dest.path()).unwrap_err())
	}

	#[test]
	fn unpacks_files_under_the_prefix() {
		let dest = tempfile::tempdir().unwrap();
		let bytes = archive(&[
			("a-0.1.0/src/lib.rs", tar::EntryType::Regular),
			("a-0.1.0/Cargo.toml", tar::EntryType::Regular),
		]);
		let files = unpack(&bytes, "a-0.1.0", dest.path()).unwrap();
		assert_eq!(
			files,
			BTreeSet::from(["Cargo.toml".to_string(), "src/lib.rs".to_string()])
		);
		assert_eq!(std::fs::read(dest.path().join("src/lib.rs")).unwrap(), b"x\n");
	}

	#[test]
	fn refuses_escaping_and_special_entries() {
		assert!(refused(&[("b-0.1.0/src/lib.rs", tar::EntryType::Regular)]).contains("outside a-0.1.0/"));
		assert!(refused(&[("a-0.1.0/../evil", tar::EntryType::Regular)]).contains("escapes"));
		assert!(refused(&[("a-0.1.0/link", tar::EntryType::Symlink)]).contains("not a file"));
		assert!(refused(&[("a-0.1.0/hard", tar::EntryType::Link)]).contains("not a file"));
	}
}
