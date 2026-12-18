//! Reuse of an earlier export's files when nothing they are generated from changed.
//!
//! Generating every language's binding of a large API takes seconds, and an edit inside a
//! function body changes no input of it but the spans, which no binding prints. So an
//! export keys what the bindings are generated from, and records the key, the names, and
//! a hash of each file it wrote beside its check's build. A later export with the same key,
//! whose files are all still as written, rewrites only its API, with that export's names.

use std::collections::HashSet;
use std::hash::Hasher;
use std::marker::PhantomData;
use std::path::{Path, PathBuf};

use rust2_ir::{Cargo, StableHasher, Target};

use crate::glue::{GoModule, Owned};
use crate::lock::Names;

/// What the bindings of an export are generated from, besides the exporter itself.
#[derive(serde::Serialize)]
pub(crate) struct Inputs<'a> {
	/// The API, its spans written as none.
	pub(crate) target: &'a Target,
	pub(crate) cargo: &'a Cargo,
	/// The output directory, as given and with its links resolved, which the glue's paths
	/// are relative to.
	pub(crate) out: &'a Path,
	pub(crate) resolved: PathBuf,
	pub(crate) go: &'a GoModule,
}

/// An earlier export's record, which the next export into the same directory reads.
#[derive(serde::Serialize, serde::Deserialize)]
struct Stamp {
	key: String,
	names: Names,
	/// Each file the export wrote, relative to its directory, with a hash of its content.
	files: Vec<(PathBuf, String)>,
}

/// Typestate: reuse stamp has been keyed, not yet checked against the output directory.
pub(crate) struct Unchecked;

/// Typestate: the earlier stamp has been invalidated, so new files may be written and
/// recorded once.
pub(crate) struct Forgotten;

/// Outcome of checking an earlier export's stamp against the output directory.
pub(crate) enum Checked {
	/// Every file matched the earlier export; its binding names may be reused as-is.
	Reused(Names),
	/// Inputs or files differed; the earlier stamp is forgotten and ready to record after writing.
	Stale(Reuse<Forgotten>),
}

/// The record of the export into one directory, parameterized by lifecycle state
/// ([`Unchecked`] -> [`Forgotten`]).
pub(crate) struct Reuse<S = Unchecked> {
	/// Where it is kept.
	path: PathBuf,
	key: String,
	_state: PhantomData<S>,
}

impl Reuse<Unchecked> {
	/// The record at `path` for an export of `inputs`.
	pub(crate) fn new(path: PathBuf, inputs: &Inputs<'_>, extract: &Path) -> Result<Self, String> {
		let exe = std::env::current_exe().map_err(|err| format!("finding this executable: {err}"))?;
		let mut hasher = Hashing(StableHasher::new());
		for binary in [exe.as_path(), extract] {
			let bytes = std::fs::read(binary).map_err(|err| format!("reading {}: {err}", binary.display()))?;
			hasher.0.write_usize(bytes.len());
			hasher.0.write(&bytes);
		}
		rust2_ir::span::blank(|| serde_json::to_writer(&mut hasher, inputs))
			.map_err(|err| format!("keying the export: {err}"))?;
		Ok(Self {
			path,
			key: format!("{:016x}", Hasher::finish(&hasher.0)),
			_state: PhantomData,
		})
	}

	/// Check whether the earlier export of the same inputs into `out` is still intact, pruning
	/// stale owned files on a hit. On a miss, forgets the earlier stamp before returning
	/// [`Checked::Stale`] so new files cannot be written beside a stale stamp.
	pub(crate) fn check(self, out: &Path, owned: &Owned) -> Result<Checked, String> {
		if let Some(names) = self.reused(out, owned)? {
			return Ok(Checked::Reused(names));
		}
		match std::fs::remove_file(&self.path) {
			Err(err) if err.kind() != std::io::ErrorKind::NotFound => {
				return Err(format!("removing {}: {err}", self.path.display()));
			}
			_ => {}
		}
		Ok(Checked::Stale(Reuse {
			path: self.path,
			key: self.key,
			_state: PhantomData,
		}))
	}

	fn reused(&self, out: &Path, owned: &Owned) -> Result<Option<Names>, String> {
		let Ok(json) = std::fs::read(&self.path) else {
			return Ok(None);
		};
		let Ok(stamp) = serde_json::from_slice::<Stamp>(&json) else {
			return Ok(None);
		};
		let files: Vec<PathBuf> = stamp.files.iter().map(|(path, _)| out.join(path)).collect();
		if stamp.key != self.key || owned.linked(&files) {
			return Ok(None);
		}
		let keep = files.iter().map(PathBuf::as_path).collect::<HashSet<_>>();
		let obsolete = owned.individual(&keep)?;
		for (path, hash) in &stamp.files {
			match std::fs::read(out.join(path)) {
				Ok(text) if hash_of(&text) == *hash => {}
				_ => return Ok(None),
			}
		}
		owned.prune(&keep, obsolete)?;
		Ok(Some(stamp.names))
	}
}

impl Reuse<Forgotten> {
	/// Record the export of `files`, as [`hashed`] hashed them, once each is written, with
	/// its `names`.
	pub(crate) fn record(self, files: Vec<(PathBuf, String)>, names: &Names) -> Result<(), String> {
		let stamp = Stamp {
			key: self.key,
			names: names.clone(),
			files,
		};
		let json = serde_json::to_string(&stamp).map_err(|err| format!("writing {}: {err}", self.path.display()))?;
		rust2_ir::write(&self.path, &json)
	}
}

/// Each of an export's `files` in `out`, relative to it, with a hash of its content.
pub(crate) fn hashed<'a>(
	out: &Path,
	files: impl Iterator<Item = (&'a Path, &'a str)>,
) -> Result<Vec<(PathBuf, String)>, String> {
	files
		.map(|(path, text)| {
			let relative =
				(path.strip_prefix(out)).map_err(|_| format!("{} is outside {}", path.display(), out.display()))?;
			Ok((relative.to_path_buf(), hash_of(text.as_bytes())))
		})
		.collect()
}

fn hash_of(bytes: &[u8]) -> String {
	let mut hasher = StableHasher::new();
	hasher.write(bytes);
	format!("{:016x}", Hasher::finish(&hasher))
}

/// A writer that hashes what is written to it.
struct Hashing(StableHasher);

impl std::io::Write for Hashing {
	fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
		self.0.write(bytes);
		Ok(bytes.len())
	}

	fn flush(&mut self) -> std::io::Result<()> {
		Ok(())
	}
}
