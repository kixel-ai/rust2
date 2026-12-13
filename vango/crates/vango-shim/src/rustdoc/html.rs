//! Each invocation owns its staging directory. Only publication into Cargo's doc tree is serialized.
use std::{fs, io, path::Path, process::Command};

use crate::{
	compile::write_atomic,
	rustc::{Call, Unit},
};

pub struct Html(pub tempfile::TempDir);

impl Html {
	/// Only lint errors followed by rustdoc's unnumbered summary are reproducible.
	/// In particular a rendering I/O failure can still pass a dep-info-only compile.
	pub fn denied_lint(stderr: &[u8]) -> bool {
		let mut lint = false;
		let mut summary = false;
		for line in stderr.split(|&b| b == b'\n').filter(|line| !line.is_empty()) {
			let Ok(message) = serde_json::from_slice::<serde_json::Value>(line) else {
				return false;
			};
			if message["level"] != "error" {
				continue;
			}
			if summary {
				return false;
			}
			match message["code"]["code"].as_str() {
				Some(code) if code.starts_with(|c: char| c.is_ascii_lowercase()) => lint = true,
				None if lint && message["spans"].as_array().is_some_and(Vec::is_empty) => summary = true,
				_ => return false,
			}
		}
		lint && summary
	}

	/// Probe the selected rustdoc, since the merge interface changes even between adjacent releases.
	pub fn prepare(call: &Call, unit: &Unit, state: &Path, mut key: impl FnMut(&[u8])) -> io::Result<Option<Self>> {
		// --emit separates its values with commas, with no escape syntax.
		if state.to_str().is_none_or(|path| path.contains(',')) {
			return Ok(None);
		}
		let version = Command::new(call.compiler()).arg("--version").output()?;
		let release = std::str::from_utf8(&version.stdout)
			.unwrap_or_default()
			.split_whitespace()
			.nth(1);
		if !version.status.success()
			|| !release.is_some_and(|v| v.split('.').count() == 3 && v.split('.').all(|n| n.parse::<u32>().is_ok()))
		{
			return Ok(None);
		}
		let help = Command::new(call.compiler()).arg("--help").output()?;
		let help = String::from_utf8_lossy(&help.stdout);
		if !["--merge none|shared|finalize", "--parts-out-dir", "--include-parts-dir"]
			.iter()
			.all(|flag| help.contains(flag))
		{
			return Ok(None);
		}
		let stage = tempfile::tempdir_in(state)?;
		let dest = &unit.out_dir;
		if dest.join("crates.js").is_file() {
			let lock = fs::File::create(dest.join(".lock"))?;
			lock.lock()?;
			let Some(crates) = current_parts(dest)? else {
				return Ok(None);
			};
			// Rustdoc checks for a local directory even for transitive dependencies.
			// With no externs, unrelated parallel workspace jobs cannot affect these links.
			if !unit.externs.is_empty() {
				for name in crates {
					if name != unit.stem.as_str() {
						fs::create_dir(stage.path().join(&name))?;
						key(name.as_encoded_bytes());
					}
				}
			}
		}
		Ok(Some(Self(stage)))
	}

	pub fn command(&self, call: &Call, unit: &Unit) -> Command {
		let mut command = Command::new(call.compiler());
		command
			.args(unit.args.iter().map(|(_, arg)| arg))
			.arg("-o")
			.arg(self.0.path())
			.env("RUSTC_BOOTSTRAP", "1")
			.args(["-Zunstable-options", "-Zallow-features="]);
		command
	}

	pub fn publish(&self, call: &Call, unit: &Unit) -> io::Result<bool> {
		let dest = &unit.out_dir;
		fs::create_dir_all(dest)?;
		let parts = dest.with_extension("vango-parts");
		let lock = fs::File::create(dest.join(".lock"))?;
		lock.lock()?;
		// An uncached sibling may have merged stock output since prepare.
		if current_parts(dest)?.is_none() {
			return Ok(false);
		}
		fs::create_dir_all(&parts)?;
		// cargo clean --doc removes the crate trees but leaves sibling directories.
		for entry in fs::read_dir(&parts)? {
			let path = entry?.path();
			if path.extension().is_some_and(|ext| ext == "json")
				&& let Some(stem) = path.file_stem()
				&& !dest.join(stem).join("index.html").is_file()
			{
				fs::remove_file(path)?;
			}
		}
		let stage = self.0.path();
		for name in [&unit.stem, "help.html", "settings.html"] {
			copy(&stage.join(name), &dest.join(name))?;
		}
		if stage.join("src").exists() {
			copy(&stage.join("src"), &dest.join("src"))?;
		}
		let name = format!("{}.json", unit.stem);
		write_atomic(&parts.join(&name), &fs::read(stage.join(".parts").join(name))?)?;
		let status = Command::new(call.compiler())
			.env("RUSTC_BOOTSTRAP", "1")
			.args(["-Zunstable-options", "--merge=finalize", "--include-parts-dir"])
			.arg(parts)
			.arg("-o")
			.arg(dest)
			.status()?;
		if !status.success() {
			return Err(io::Error::other(format!("rustdoc finalize: {status}")));
		}
		Ok(true)
	}
}

/// Stock rustdoc leaves no part. Finalizing without it would remove a fresh crate from search.
fn current_parts(dest: &Path) -> io::Result<Option<Vec<std::ffi::OsString>>> {
	let parts = dest.with_extension("vango-parts");
	let mut crates = Vec::new();
	for entry in fs::read_dir(dest)? {
		let entry = entry?;
		let index = entry.path().join("index.html");
		if index.is_file() {
			let part = parts.join(entry.file_name()).with_extension("json");
			if !part.is_file() || index.metadata()?.modified()? > part.metadata()?.modified()? {
				eprintln!(
					"vango-shim: using stock rustdoc for documentation without current parts, run cargo clean --doc to enable caching"
				);
				return Ok(None);
			}
			crates.push(entry.file_name());
		}
	}
	crates.sort();
	Ok(Some(crates))
}

fn copy(from: &Path, to: &Path) -> io::Result<()> {
	if from.is_dir() {
		fs::create_dir_all(to)?;
		for entry in fs::read_dir(from)? {
			let entry = entry?;
			copy(&entry.path(), &to.join(entry.file_name()))?;
		}
		Ok(())
	} else {
		write_atomic(to, &fs::read(from)?)
	}
}
