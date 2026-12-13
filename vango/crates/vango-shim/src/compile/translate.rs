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
			rewrite(&mounts, &line, &mut kept, false);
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
			rewrite(mounts, line, &mut host, true);
		}
	}
	if host != text {
		write_atomic(path, &host)?;
	}
	Ok(())
}

fn rewrite(mounts: &Mounts, line: &[u8], output: &mut Vec<u8>, dep: bool) {
	let json = !dep && line.starts_with(b"{");
	let mut i = 0;
	while i < line.len() {
		if line[i..].starts_with(b"/vango/")
			&& (i == 0 || !crate::roots::path_byte(line[i - 1]))
			&& let Some((guest, host)) = mounts.paths().iter().find(|(guest, _)| {
				line[i..].starts_with(guest.as_bytes())
					&& line.get(i + guest.len()).is_none_or(|&c| !crate::roots::name_byte(c))
			}) {
			if json {
				let escaped = serde_json::to_string(&host.to_string_lossy()).expect("a string serializes");
				output.extend_from_slice(&escaped.as_bytes()[1..escaped.len() - 1]);
			} else if dep {
				output.extend_from_slice(host.to_string_lossy().replace(' ', "\\ ").as_bytes());
			} else {
				output.extend_from_slice(host.as_os_str().as_encoded_bytes());
			}
			i += guest.len();
		} else {
			output.push(line[i]);
			i += 1;
		}
	}
}
