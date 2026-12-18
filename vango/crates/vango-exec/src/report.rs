use std::{
	fs::OpenOptions,
	io::{self, Write},
	path::Path,
};

/// Hold a whole-file lock across every partial write, including the newline.
pub fn append(path: &Path, report: &impl serde::Serialize) -> io::Result<()> {
	let mut line = serde_json::to_vec(report)?;
	line.push(b'\n');
	// Windows cannot lock a handle opened only for append.
	let mut file = OpenOptions::new().read(true).append(true).create(true).open(path)?;
	file.lock()?;
	file.write_all(&line)
}

#[cfg(test)]
mod test;
