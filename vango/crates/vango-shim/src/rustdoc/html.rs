//! Each invocation owns its staging directory. Only publication into Cargo's doc tree is serialized.
use std::{fs, io, path::Path, process::Command};

use crate::{
	compile::write_atomic,
	rustc::{Call, Unit},
};

pub struct Html(pub tempfile::TempDir);

impl Html {
	/// A stock run leaves no parts. Keep using its incremental merge while that tree exists,
	/// since a finalize with an incomplete set would drop crates Cargo considers fresh.
	pub fn prepare(dest: &Path, state: &Path) -> io::Result<Option<Self>> {
		// --emit separates its values with commas, with no escape syntax.
		if state.to_str().is_none_or(|path| path.contains(',')) {
			return Ok(None);
		}
		if dest.join("crates.js").is_file() {
			let lock = fs::File::create(dest.join(".lock"))?;
			lock.lock()?;
			let parts = dest.with_extension("vango-parts");
			for entry in fs::read_dir(dest)? {
				let entry = entry?;
				let index = entry.path().join("index.html");
				if index.is_file() {
					let part = parts.join(entry.file_name()).with_extension("json");
					if !part.is_file() || index.metadata()?.modified()? > part.metadata()?.modified()? {
						return Ok(None);
					}
				}
			}
		}
		tempfile::tempdir_in(state).map(Self).map(Some)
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

	pub fn publish(&self, call: &Call, unit: &Unit) -> io::Result<()> {
		let dest = &unit.out_dir;
		fs::create_dir_all(dest)?;
		let parts = dest.with_extension("vango-parts");
		let lock = fs::File::create(dest.join(".lock"))?;
		lock.lock()?;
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
		Ok(())
	}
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
