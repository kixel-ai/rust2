//! Host spellings for rustc's live messages and dep-info.
use super::*;
use std::io::{BufRead, BufReader};
use vango_cache::Mounts;

pub(super) fn stream(
	from: impl Read + Send + 'static,
	mut to: impl Write + Send + 'static,
	mounts: Option<&Mounts>,
) -> thread::JoinHandle<io::Result<Vec<u8>>> {
	let Some(mounts) = mounts.cloned() else {
		return tee(from, to);
	};
	thread::spawn(move || {
		let mut from = BufReader::new(from);
		let mut kept = Vec::new();
		let mut line = Vec::new();
		// Cargo schedules dependents as soon as it sees a metadata artifact. A line is one
		// complete rustc message even when a pipe read splits a path.
		while from.read_until(b'\n', &mut line)? != 0 {
			let start = kept.len();
			mounts.rewrite(&line, &mut kept, false);
			to.write_all(&kept[start..])?;
			to.flush()?;
			line.clear();
		}
		Ok(kept)
	})
}

pub(super) fn dep_info(mounts: &Mounts, path: &Path) -> io::Result<()> {
	let text = match fs::read(path) {
		Ok(text) => text,
		Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(()),
		Err(error) => return Err(error),
	};
	let mut host = Vec::with_capacity(text.len());
	for line in text.split_inclusive(|&byte| byte == b'\n') {
		if line.starts_with(b"#") {
			host.extend_from_slice(line);
		} else {
			mounts.rewrite(line, &mut host, true);
		}
	}
	if host != text {
		write_atomic(path, &host)?;
	}
	Ok(())
}
