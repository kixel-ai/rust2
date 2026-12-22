//! Deterministic archives used by the binding packagers.

use anyhow::{Context, Result, ensure};
use flate2::Compression;
use std::{
	fs,
	io::Write,
	path::{Path, PathBuf},
};
use zip::{DateTime, ZipWriter, write::SimpleFileOptions};

/// Pack `root` into a reproducible ZIP or gzip-compressed tar archive.
pub fn pack(root: &Path, output: &Path, stamp: i64, executable: &[PathBuf]) -> Result<()> {
	ensure!(root.is_dir(), "{} is not a directory", root.display());
	let mut entries = Vec::new();
	collect(root, &mut entries)?;
	entries.sort_by_key(|path| path.strip_prefix(root).unwrap_or(path).to_owned());
	let executable = executable
		.iter()
		.map(|p| p.to_string_lossy().replace('\\', "/"))
		.collect::<std::collections::BTreeSet<_>>();
	let files = entries
		.iter()
		.filter(|p| fs::symlink_metadata(p).is_ok_and(|m| m.file_type().is_file()))
		.map(|p| p.strip_prefix(root).unwrap().to_string_lossy().replace('\\', "/"))
		.collect::<std::collections::BTreeSet<_>>();
	for path in &executable {
		ensure!(
			files.contains(path),
			"{} holds no file {path} to mark executable",
			root.display()
		);
	}
	if output.extension().is_some_and(|ext| ext == "zip") {
		ensure!(
			entries.iter().all(|p| !p.is_symlink()),
			"ZIP archives cannot contain symlinks"
		);
		write_zip(root, output, stamp, &entries, &executable)
	} else {
		write_tar(root, output, stamp, &entries, &executable)
	}
}

fn collect(root: &Path, entries: &mut Vec<PathBuf>) -> Result<()> {
	for entry in fs::read_dir(root).with_context(|| format!("reading {}", root.display()))? {
		let path = entry?.path();
		let symlink = fs::symlink_metadata(&path)?.file_type().is_symlink();
		entries.push(path.clone());
		if !symlink && path.is_dir() {
			collect(&path, entries)?;
		}
	}
	Ok(())
}

fn zip_time(stamp: i64) -> Result<DateTime> {
	let days = stamp.div_euclid(86_400);
	let seconds = stamp.rem_euclid(86_400);
	let z = days + 719_468;
	let era = (if z >= 0 { z } else { z - 146_096 }) / 146_097;
	let doe = z - era * 146_097;
	let yoe = (doe - doe / 1_460 + doe / 36_524 - doe / 146_096) / 365;
	let mut year = yoe + era * 400;
	let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
	let mp = (5 * doy + 2) / 153;
	let day = doy - (153 * mp + 2) / 5 + 1;
	let month = mp + if mp < 10 { 3 } else { -9 };
	year += i64::from(month <= 2);
	ensure!(
		(1980..=2107).contains(&year),
		"ZIP timestamp {stamp} is outside 1980..=2107"
	);
	Ok(DateTime::from_date_and_time(
		year as u16,
		month as u8,
		day as u8,
		(seconds / 3_600) as u8,
		(seconds / 60 % 60) as u8,
		(seconds % 60 / 2) as u8,
	)?)
}

fn write_zip(
	root: &Path,
	output: &Path,
	stamp: i64,
	entries: &[PathBuf],
	executable: &std::collections::BTreeSet<String>,
) -> Result<()> {
	let file = fs::File::create(output)?;
	let mut zip = ZipWriter::new(file);
	let time = zip_time(stamp)?;
	let root_name = root.file_name().context("archive root has no name")?.to_string_lossy();
	let mut all = vec![root.to_owned()];
	all.extend_from_slice(entries);
	for path in all {
		let relative = path.strip_prefix(root).unwrap_or(Path::new(""));
		let mut name = if relative.as_os_str().is_empty() {
			root_name.to_string()
		} else {
			format!("{root_name}/{}", relative.to_string_lossy().replace('\\', "/"))
		};
		let directory = path.is_dir();
		if directory {
			name.push('/');
		}
		let mode = if directory || executable.contains(relative.to_string_lossy().as_ref()) {
			0o755
		} else {
			0o644
		};
		let options = SimpleFileOptions::default()
			.compression_method(if directory {
				zip::CompressionMethod::Stored
			} else {
				zip::CompressionMethod::Deflated
			})
			.last_modified_time(time)
			.unix_permissions(if directory { 0o040000 | mode } else { 0o100000 | mode });
		if directory {
			zip.add_directory(name, options)?;
		} else {
			zip.start_file(name, options)?;
			zip.write_all(&fs::read(&path).with_context(|| format!("reading {}", path.display()))?)?;
		}
	}
	zip.finish()?.sync_all()?;
	Ok(())
}

fn write_tar(
	root: &Path,
	output: &Path,
	stamp: i64,
	entries: &[PathBuf],
	executable: &std::collections::BTreeSet<String>,
) -> Result<()> {
	let file = fs::File::create(output)?;
	let encoder = flate2::GzBuilder::new().mtime(0).write(file, Compression::best());
	let mut archive = tar::Builder::new(encoder);
	let root_name = root.file_name().context("archive root has no name")?.to_string_lossy();
	let mut all = vec![root.to_owned()];
	all.extend_from_slice(entries);
	for path in all {
		let relative = path.strip_prefix(root).unwrap_or(Path::new(""));
		let name = if relative.as_os_str().is_empty() {
			root_name.to_string()
		} else {
			format!("{root_name}/{}", relative.to_string_lossy().replace('\\', "/"))
		};
		let metadata = fs::symlink_metadata(&path)?;
		let directory = metadata.file_type().is_dir();
		let symlink = metadata.file_type().is_symlink();
		let mut header = tar::Header::new_gnu();
		header.set_mtime(stamp.max(0) as u64);
		header.set_uid(0);
		header.set_gid(0);
		header.set_username("")?;
		header.set_groupname("")?;
		if directory {
			header.set_entry_type(tar::EntryType::Directory);
			header.set_mode(0o755);
			header.set_size(0);
			archive.append_data(&mut header, format!("{name}/"), std::io::empty())?;
		} else if symlink {
			header.set_entry_type(tar::EntryType::Symlink);
			header.set_link_name(fs::read_link(&path)?)?;
			header.set_mode(0o777);
			header.set_size(0);
			archive.append_data(&mut header, name, std::io::empty())?;
		} else {
			let data = fs::read(&path).with_context(|| format!("reading {}", path.display()))?;
			let mode = if executable.contains(relative.to_string_lossy().as_ref()) {
				0o755
			} else {
				0o644
			};
			header.set_mode(mode);
			header.set_size(data.len() as u64);
			archive.append_data(&mut header, name, data.as_slice())?;
		}
	}
	archive.into_inner()?.finish()?;
	Ok(())
}

#[cfg(test)]
mod test;
