//! Deterministic archives used by the binding packagers.

use anyhow::{Context, Result, ensure};
use flate2::{Compression, write::DeflateEncoder};
use std::{
	fs,
	io::Write,
	path::{Path, PathBuf},
};

/// Pack `root` into a reproducible ZIP or gzip-compressed tar archive.
pub fn pack(root: &Path, output: &Path, stamp: i64, executable: &[PathBuf]) -> Result<()> {
	ensure!(root.is_dir(), "{} is not a directory", root.display());
	let mut entries = Vec::new();
	collect(root, &mut entries)?;
	entries.sort_by_key(|path| {
		path.strip_prefix(root.parent().unwrap_or(root))
			.unwrap_or(path)
			.to_owned()
	});
	let executable = executable
		.iter()
		.map(|p| p.to_string_lossy().replace('\\', "/"))
		.collect::<std::collections::BTreeSet<_>>();
	let files = entries
		.iter()
		.filter(|p| p.is_file())
		.map(|p| p.strip_prefix(root).unwrap().to_string_lossy().replace('\\', "/"))
		.collect::<std::collections::BTreeSet<_>>();
	for path in executable.iter() {
		ensure!(
			files.contains(path),
			"{} holds no file {path} to mark executable",
			root.display()
		);
	}
	if output.extension().is_some_and(|ext| ext == "zip") {
		write_zip(root, output, stamp, &entries, &executable)
	} else {
		write_tar(root, output, stamp, &entries, &executable)
	}
}

fn collect(root: &Path, entries: &mut Vec<PathBuf>) -> Result<()> {
	for entry in fs::read_dir(root).with_context(|| format!("reading {}", root.display()))? {
		let path = entry?.path();
		ensure!(
			!path.is_symlink(),
			"ZIP archives cannot contain symlink {}",
			path.display()
		);
		entries.push(path.clone());
		if path.is_dir() && !path.is_symlink() {
			collect(&path, entries)?;
		}
	}
	Ok(())
}

fn dos_time(stamp: i64) -> Result<(u16, u16)> {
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
	let hour = seconds / 3_600;
	let minute = seconds / 60 % 60;
	let second = seconds % 60 / 2;
	Ok((
		((year - 1980) as u16) << 9 | (month as u16) << 5 | day as u16,
		(hour as u16) << 11 | (minute as u16) << 5 | second as u16,
	))
}

fn write_zip(
	root: &Path,
	output: &Path,
	stamp: i64,
	entries: &[PathBuf],
	executable: &std::collections::BTreeSet<String>,
) -> Result<()> {
	let mut out = Vec::new();
	let (date, time) = dos_time(stamp)?;
	let mut central = Vec::new();
	let root_name = root.file_name().context("archive root has no name")?.to_string_lossy();
	let mut all = vec![(root.to_owned(), format!("{root_name}/"))];
	all.extend(entries.iter().map(|p| {
		let rel = p
			.strip_prefix(root)
			.expect("collected below root")
			.to_string_lossy()
			.replace('\\', "/");
		(
			p.clone(),
			format!("{root_name}/{rel}{}", if p.is_dir() { "/" } else { "" }),
		)
	}));
	for (path, name) in all {
		let directory = path.is_dir();
		let data = if directory {
			Vec::new()
		} else {
			fs::read(&path).with_context(|| format!("reading {}", path.display()))?
		};
		let compressed = if directory || name.ends_with(".xz") {
			data.clone()
		} else {
			let mut encoder = DeflateEncoder::new(Vec::new(), Compression::best());
			encoder.write_all(&data)?;
			encoder.finish()?
		};
		let method = if directory || name.ends_with(".xz") { 0u16 } else { 8u16 };
		let offset = out.len() as u32;
		let crc = crc32(&data);
		write_u32(&mut out, 0x04034b50);
		write_u16(&mut out, 20);
		write_u16(&mut out, 0);
		write_u16(&mut out, method);
		write_u16(&mut out, time);
		write_u16(&mut out, date);
		write_u32(&mut out, crc);
		write_u32(&mut out, compressed.len() as u32);
		write_u32(&mut out, data.len() as u32);
		write_u16(&mut out, name.len() as u16);
		write_u16(&mut out, 0);
		out.extend_from_slice(name.as_bytes());
		out.extend_from_slice(&compressed);
		let rel = name.strip_prefix(&format!("{root_name}/")).unwrap_or(&name);
		let mode = if directory || executable.contains(rel) {
			0o755
		} else {
			0o644
		};
		central.push((
			name,
			method,
			date,
			time,
			crc,
			compressed.len() as u32,
			data.len() as u32,
			offset,
			directory,
			mode,
		));
	}
	let central_offset = out.len() as u32;
	for (name, method, date, time, crc, compressed, size, offset, directory, mode) in &central {
		write_u32(&mut out, 0x02014b50);
		write_u16(&mut out, 20);
		write_u16(&mut out, (3 << 8) | 20);
		write_u16(&mut out, 0);
		write_u16(&mut out, *method);
		write_u16(&mut out, *time);
		write_u16(&mut out, *date);
		write_u32(&mut out, *crc);
		write_u32(&mut out, *compressed);
		write_u32(&mut out, *size);
		write_u16(&mut out, name.len() as u16);
		write_u16(&mut out, 0);
		write_u16(&mut out, 0);
		write_u16(&mut out, 0);
		write_u16(&mut out, 0);
		write_u32(
			&mut out,
			(((if *directory { 0o040000 } else { 0o100000 }) | *mode) as u32) << 16 | if *directory { 0x10 } else { 0 },
		);
		write_u32(&mut out, *offset);
		out.extend_from_slice(name.as_bytes());
	}
	let central_size = out.len() as u32 - central_offset;
	write_u32(&mut out, 0x06054b50);
	write_u16(&mut out, 0);
	write_u16(&mut out, 0);
	write_u16(&mut out, central.len() as u16);
	write_u16(&mut out, central.len() as u16);
	write_u32(&mut out, central_size);
	write_u32(&mut out, central_offset);
	write_u16(&mut out, 0);
	fs::write(output, out).with_context(|| format!("writing {}", output.display()))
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
	let root_name = root
		.file_name()
		.context("archive root has no name")?
		.to_string_lossy()
		.into_owned();
	let mut all = vec![root.to_owned()];
	all.extend_from_slice(entries);
	for path in all {
		let rel = if path == root {
			root_name.clone()
		} else {
			format!(
				"{root_name}/{}",
				path.strip_prefix(root).unwrap().to_string_lossy().replace('\\', "/")
			)
		};
		let mut header = tar::Header::new_gnu();
		header.set_mtime(stamp.max(0) as u64);
		header.set_uid(0);
		header.set_gid(0);
		header.set_username("")?;
		header.set_groupname("")?;
		let directory = path.is_dir();
		let relative = path
			.strip_prefix(root)
			.unwrap_or(Path::new(""))
			.to_string_lossy()
			.replace('\\', "/");
		let mode = if directory || executable.contains(&relative) {
			0o755
		} else {
			0o644
		};
		if directory {
			header.set_entry_type(tar::EntryType::Directory);
			header.set_size(0);
			header.set_mode(mode);
			archive.append_data(&mut header, rel, std::io::empty())?;
		} else if path.is_symlink() {
			header.set_entry_type(tar::EntryType::Symlink);
			header.set_link_name(fs::read_link(&path)?)?;
			header.set_mode(0o777);
			header.set_size(0);
			archive.append_data(&mut header, rel, std::io::empty())?;
		} else {
			let data = fs::read(&path).with_context(|| format!("reading {}", path.display()))?;
			header.set_size(data.len() as u64);
			header.set_mode(mode);
			archive.append_data(&mut header, rel, data.as_slice())?;
		}
	}
	archive.into_inner()?.finish()?;
	Ok(())
}

fn crc32(data: &[u8]) -> u32 {
	let mut crc = !0u32;
	for byte in data {
		crc ^= u32::from(*byte);
		for _ in 0..8 {
			crc = (crc >> 1) ^ (0xedb88320 & (!((crc & 1).wrapping_sub(1))));
		}
	}
	!crc
}
fn write_u16(out: &mut Vec<u8>, n: u16) {
	out.extend_from_slice(&n.to_le_bytes());
}
fn write_u32(out: &mut Vec<u8>, n: u32) {
	out.extend_from_slice(&n.to_le_bytes());
}

#[cfg(test)]
mod test;
