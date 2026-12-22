//! Deterministic archives of a package's directory.

use std::collections::BTreeSet;
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result, ensure};
use zip::ZipWriter;
use zip::write::SimpleFileOptions;

#[cfg(test)]
mod test;

/// Pack `root` under its own name as a ZIP, where `output` ends in `.zip`, or a gzipped tarball:
/// owned by no one, readable by all, stamped `stamp` in Unix seconds, and the same bytes whoever
/// packs it.
///
/// `executable` names the files, relative to `root` with `/` between, that take 0755; every other
/// takes 0644, whatever its host mode, which Windows reports for no DLL.
pub fn pack(root: &Path, output: &Path, stamp: i64, executable: &[&str]) -> Result<()> {
	let name = root.file_name().context("the archive's root has no name")?;
	let name = name.to_str().context("the archive's root is not UTF-8")?;
	let mut entries = vec![Entry {
		name: name.to_owned(),
		path: root.to_owned(),
		kind: Kind::Directory,
	}];
	collect(root, name, &mut entries)?;
	entries.sort_by(|a, b| a.name.cmp(&b.name));
	let mut executable: BTreeSet<_> = executable.iter().map(|file| format!("{name}/{file}")).collect();
	for entry in &mut entries {
		if matches!(entry.kind, Kind::File { .. }) && executable.remove(&entry.name) {
			entry.kind = Kind::File { executable: true };
		}
	}
	ensure!(
		executable.is_empty(),
		"{} holds no file {executable:?} to mark executable",
		root.display()
	);
	if output.extension().is_some_and(|extension| extension == "zip") {
		write_zip(&entries, output, stamp)
	} else {
		write_tar(&entries, output, stamp)
	}
}

struct Entry {
	/// Its path in the archive, the root's name first.
	name: String,
	path: PathBuf,
	kind: Kind,
}

enum Kind {
	Directory,
	File { executable: bool },
	Symlink,
}

impl Kind {
	fn mode(&self) -> u32 {
		match self {
			// A symlink too: macOS keeps the umask in a link's mode, which nothing reads.
			Self::Symlink => 0o777,
			Self::Directory | Self::File { executable: true } => 0o755,
			Self::File { executable: false } => 0o644,
		}
	}
}

fn collect(dir: &Path, prefix: &str, entries: &mut Vec<Entry>) -> Result<()> {
	for entry in fs::read_dir(dir).with_context(|| format!("reading {}", dir.display()))? {
		let entry = entry?;
		let file = entry.file_name();
		let file = file.to_str().with_context(|| format!("{file:?} is not UTF-8"))?;
		let (name, path, kind) = (format!("{prefix}/{file}"), entry.path(), entry.file_type()?);
		if kind.is_dir() {
			collect(&path, &name, entries)?;
		}
		let kind = if kind.is_dir() {
			Kind::Directory
		} else if kind.is_symlink() {
			Kind::Symlink
		} else {
			Kind::File { executable: false }
		};
		entries.push(Entry { name, path, kind });
	}
	Ok(())
}

fn read(path: &Path) -> Result<Vec<u8>> {
	fs::read(path).with_context(|| format!("reading {}", path.display()))
}

fn write_zip(entries: &[Entry], output: &Path, stamp: i64) -> Result<()> {
	let time = time::OffsetDateTime::from_unix_timestamp(stamp)?;
	let time = zip::DateTime::try_from(time::PrimitiveDateTime::new(time.date(), time.time()))
		.with_context(|| format!("{stamp} is no time a ZIP can carry"))?;
	let mut zip = ZipWriter::new(fs::File::create(output)?);
	for Entry { name, path, kind } in entries {
		let options = SimpleFileOptions::default()
			.last_modified_time(time)
			.unix_permissions(kind.mode());
		match kind {
			Kind::Directory => zip.add_directory(name.as_str(), options)?,
			Kind::File { .. } => {
				// An XZ stream is compressed already, so deflate would only cost its reader time.
				let options = if name.ends_with(".xz") {
					options.compression_method(zip::CompressionMethod::Stored)
				} else {
					options
						.compression_method(zip::CompressionMethod::Deflated)
						.compression_level(Some(9))
				};
				zip.start_file(name.as_str(), options)?;
				zip.write_all(&read(path)?)?;
			}
			Kind::Symlink => anyhow::bail!("{} is a symlink, which a ZIP can't hold", path.display()),
		}
	}
	zip.finish()?;
	Ok(())
}

fn write_tar(entries: &[Entry], output: &Path, stamp: i64) -> Result<()> {
	// No name or time in gzip's header.
	let encoder = flate2::write::GzEncoder::new(fs::File::create(output)?, flate2::Compression::best());
	let mut tar = tar::Builder::new(encoder);
	for Entry { name, path, kind } in entries {
		let mut header = tar::Header::new_gnu();
		header.set_mtime(stamp.try_into().context("a time before 1970")?);
		header.set_uid(0);
		header.set_gid(0);
		header.set_mode(kind.mode());
		header.set_size(0);
		match kind {
			Kind::Directory => {
				header.set_entry_type(tar::EntryType::Directory);
				tar.append_data(&mut header, format!("{name}/"), std::io::empty())?;
			}
			Kind::File { .. } => {
				let data = read(path)?;
				header.set_size(data.len().try_into()?);
				tar.append_data(&mut header, name, data.as_slice())?;
			}
			Kind::Symlink => {
				header.set_entry_type(tar::EntryType::Symlink);
				tar.append_link(&mut header, name, fs::read_link(path)?)?;
			}
		}
	}
	tar.into_inner()?.finish()?;
	Ok(())
}
