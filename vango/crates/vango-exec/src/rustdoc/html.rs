//! Each invocation owns its staging directory. Only publication into Cargo's doc tree is serialized.
use std::{
	collections::{BTreeMap, HashMap, HashSet},
	ffi::OsStr,
	fs, io,
	path::Path,
	process::Command,
};

use serde_json::Value;

use crate::{
	compile::write_atomic,
	rustc::{Call, Unit},
};

/// Rustdoc releases whose private merge-part format and finalize behavior `repair` matches.
const RELEASES: &[&str] = &["1.98.1", "1.100.1"];

pub struct Html(pub tempfile::TempDir, &'static str);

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
		if !version.status.success() || !release.is_some_and(|release| RELEASES.contains(&release)) {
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
		let emit = if release == Some("1.98.1") {
			"invocation-specific"
		} else {
			"html-static-files,html-non-static-files"
		};
		Ok(Some(Self(stage, emit)))
	}

	pub fn emit(&self) -> &'static str {
		self.1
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
		let mut crates = BTreeMap::new();
		for entry in fs::read_dir(&parts)? {
			let path = entry?.path();
			if path.extension().is_some_and(|ext| ext == "json")
				&& let Some(stem) = path.file_stem()
			{
				if dest.join(stem).join("index.html").is_file() {
					crates.insert(stem.to_owned(), fs::read(&path)?);
				} else {
					fs::remove_file(path)?;
				}
			}
		}
		let stage = self.0.path();
		let part = fs::read(stage.join(".parts").join(format!("{}.json", unit.stem)))?;
		crates.insert(unit.stem.as_str().into(), part);
		let repaired = crates
			.iter()
			.map(|(name, bytes)| Some((name.to_str()?, serde_json::from_slice(bytes).ok()?)))
			.collect::<Option<BTreeMap<_, _>>>()
			.and_then(order)
			.and_then(|mut parts| repair(parts.iter_mut().map(|(_, part)| part)).map(|()| parts));
		let Some(repaired) = repaired else {
			eprintln!("vango-shim: using stock rustdoc for documentation parts that cannot be safely merged");
			return Ok(false);
		};
		for name in [&unit.stem, "help.html", "settings.html"] {
			copy(&stage.join(name), &dest.join(name))?;
		}
		if stage.join("src").exists() {
			copy(&stage.join("src"), &dest.join("src"))?;
		}
		write_atomic(
			&parts.join(format!("{}.json", unit.stem)),
			&crates[OsStr::new(&unit.stem)],
		)?;
		// Finalize unions parts in argument order. Give each its own directory to preserve repair's order.
		let finalize = tempfile::tempdir()?;
		let mut command = Command::new(call.compiler());
		command
			.env("RUSTC_BOOTSTRAP", "1")
			.args(["-Zunstable-options", "--merge=finalize"]);
		for (name, part) in repaired {
			let dir = finalize.path().join(name);
			fs::create_dir(&dir)?;
			fs::write(dir.join(name).with_extension("json"), serde_json::to_vec(&part)?)?;
			command.arg("--include-parts-dir").arg(dir);
		}
		let status = command.arg("-o").arg(dest).status()?;
		if !status.success() {
			return Err(io::Error::other(format!("rustdoc finalize: {status}")));
		}
		Ok(true)
	}
}

/// A dependency's searchable item must precede references to it, since union keeps the first row.
fn order(mut parts: BTreeMap<&str, Value>) -> Option<Vec<(&str, Value)>> {
	let mut pending = BTreeMap::new();
	for (&name, part) in &parts {
		let mut deps = HashSet::new();
		for path in part["search_index"]["path_data"].as_array()? {
			if !path.is_null() {
				let root = path.get(1)?.as_str()?.split("::").next()?;
				if root != name
					&& let Some((&dep, _)) = parts.get_key_value(root)
				{
					deps.insert(dep);
				}
			}
		}
		pending.insert(name, deps);
	}
	let mut ordered = Vec::with_capacity(parts.len());
	while !pending.is_empty() {
		let (&name, _) = pending.iter().find(|(_, deps)| deps.is_empty())?;
		pending.remove(name);
		for deps in pending.values_mut() {
			deps.remove(name);
		}
		ordered.push((name, parts.remove(name)?));
	}
	Some(ordered)
}

/// Rustdoc 1.98.1's finalize maps each part's path IDs into the combined index but copies `trait_parent`
/// unchanged ([`SerializedSearchIndex::union`]), so this rewrites each to the combined ID the union
/// assigns. A part in any other shape returns `None`.
///
/// [`SerializedSearchIndex::union`]: https://github.com/rust-lang/rust/blob/1.98.1/src/librustdoc/html/render/search_index.rs#L449-L464
fn repair<'a>(parts: impl IntoIterator<Item = &'a mut Value>) -> Option<()> {
	// The union deduplicates paths by item type and full path, keeping the first row.
	let mut paths = HashMap::<(u64, String, String), usize>::new();
	let mut offset = 0;
	for part in parts {
		if part.get("version")? != "V2" {
			return None;
		}
		let index = part.get_mut("search_index")?.as_object_mut()?;
		let names = index.get("names")?.as_array()?;
		let path_data = index.get("path_data")?.as_array()?;
		if path_data.len() != names.len() {
			return None;
		}
		let mut combined = Vec::with_capacity(names.len());
		for (id, (name, path)) in names.iter().zip(path_data).enumerate() {
			combined.push(match path {
				Value::Null => None,
				Value::Array(path) if (2..=3).contains(&path.len()) => {
					let key = (
						path[0].as_u64()?,
						path[1].as_str()?.to_owned(),
						name.as_str()?.to_owned(),
					);
					Some(*paths.entry(key).or_insert(offset + id))
				}
				_ => return None,
			});
		}
		let entries = index.get_mut("entry_data")?.as_array_mut()?;
		if entries.len() != combined.len() {
			return None;
		}
		for entry in entries.iter_mut() {
			let fields = match entry {
				Value::Null => continue,
				Value::Array(fields) if (8..=9).contains(&fields.len()) => fields,
				_ => return None,
			};
			// Union merges type data on duplicate paths, but drops the later search entry.
			// Rows serialize an optional ID as ID + 1, with 0 for none. Rustdoc 1.100
			if let Some(local) = fields[5].as_u64()?.checked_sub(1) {
				let global = (*combined.get(usize::try_from(local).ok()?)?)?;
				fields[5] = Value::from(global + 1);
			}
		}
		offset += combined.len();
	}
	Some(())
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

#[cfg(test)]
mod test;
