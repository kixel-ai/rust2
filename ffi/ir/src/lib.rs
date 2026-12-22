//! rust2-ir: the API rust2-ffi's extractor collects and every generator reads, as `api.json`
//! holds it, with what the generators share of it, on stable Rust.

pub mod cargo;
pub mod doc;
pub mod extract;
pub mod facts;
pub mod help;
pub mod ir;
pub mod merge;
pub mod report;
pub mod span;

use std::path::Path;

pub use cargo::{Cargo, Package};
/// The hasher of every hash a binding names, rustc's own, so each is stable across releases.
pub use rustc_stable_hash::StableSipHasher128 as StableHasher;
pub use span::SourceSpan;

/// The file in the export that holds its API, which `--baseline` reads back.
pub const API_FILE: &str = "api.json";

/// Each language's public names, keyed by the item's kind and Rust path.
pub type Names = std::collections::BTreeMap<String, std::collections::BTreeMap<String, String>>;

/// A target's API, as a check writes it for the export of several targets, and the export's
/// own, merged, in `api.json`.
#[derive(serde::Serialize, serde::Deserialize)]
pub struct Target {
	/// Names are present only in a complete export, after all targets merge.
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub names: Option<Names>,
	/// The facade's package, which every target's must share.
	pub package: String,
	/// The facade features compiled on every target.
	pub features: Vec<String>,
	/// Additional facade features by target when platform limits differ.
	#[serde(default, skip_serializing_if = "std::collections::BTreeMap::is_empty")]
	pub target_features: std::collections::BTreeMap<String, Vec<String>>,
	/// The revision of the C ABI's rules the backend followed when it wrote `api.json`; 0 in
	/// a target's check, and in an `api.json` from before revisions were stamped.
	#[serde(default)]
	pub rules: u32,
	pub api: ir::Api,
	/// Why the target's check left each fact unproven, only in a staged API: `api.json` must
	/// not change when only a body does.
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub causes: Option<facts::Causes>,
}

impl Target {
	/// Write it to `path`, with each span as its file and offsets.
	pub fn write(&self, path: &Path) -> Result<(), String> {
		let json = serde_json::to_string(self).map_err(|err| format!("writing {}: {err}", path.display()))?;
		write(path, &json)
	}

	/// Read what [`Self::write`] wrote, each span at its location, whether or not its file
	/// is on this host as it was.
	pub fn read(path: &Path) -> Result<Self, String> {
		let json = std::fs::read_to_string(path).map_err(|err| format!("reading {}: {err}", path.display()))?;
		serde_json::from_str(&json).map_err(|err| format!("reading {}: {err}", path.display()))
	}
}

/// An error an export reports: at its span, or at none, with its notes and help in order.
#[derive(serde::Serialize, serde::Deserialize)]
pub struct Diagnostic {
	pub span: Option<SourceSpan>,
	pub message: String,
	pub children: Vec<Child>,
}

/// What a [`Diagnostic`] adds below its message.
#[derive(serde::Serialize, serde::Deserialize)]
pub enum Child {
	/// A note, at its span or at none.
	Note(Option<SourceSpan>, String),
	Help(String),
}

impl Diagnostic {
	/// The error `message`, at `span` if it has one.
	pub fn new(span: Option<SourceSpan>, message: impl Into<String>) -> Self {
		Self {
			span,
			message: message.into(),
			children: Vec::new(),
		}
	}

	/// It with a note, at `span` if it has one.
	pub fn note(mut self, span: Option<SourceSpan>, note: impl Into<String>) -> Self {
		self.children.push(Child::Note(span, note.into()));
		self
	}

	/// It with help.
	pub fn help(mut self, help: impl Into<String>) -> Self {
		self.children.push(Child::Help(help.into()));
		self
	}
}

/// `path` without Windows' verbatim prefix, `\\?\C:\...`, which `canonicalize` adds and
/// a path spelled otherwise lacks.
pub fn plain(path: &Path) -> std::path::PathBuf {
	let text = path.to_str().and_then(|p| p.strip_prefix(r"\\?\"));
	match text.filter(|p| p.as_bytes().get(1) == Some(&b':')) {
		Some(text) => std::path::PathBuf::from(text),
		None => path.to_path_buf(),
	}
}

#[test]
fn plain_paths_drop_the_verbatim_prefix() {
	assert_eq!(plain(Path::new(r"\\?\C:\w\export")), Path::new(r"C:\w\export"));
	assert_eq!(
		plain(Path::new(r"\\?\UNC\host\share")),
		Path::new(r"\\?\UNC\host\share")
	);
	assert_eq!(plain(Path::new("/w/export")), Path::new("/w/export"));
}

/// Write `text` to `path` unless it already holds it, so its mtime moves only on a change.
/// A changed file is written beside `path` and renamed over it, so a reader sees the old
/// content or the new, never neither or part, and a link at `path` goes and leaves what it
/// points to.
pub fn write(path: &Path, text: &str) -> Result<(), String> {
	if std::fs::read(path).is_ok_and(|old| old == text.as_bytes()) {
		return Ok(());
	}
	let (Some(dir), Some(name)) = (path.parent(), path.file_name()) else {
		return Err(format!("writing {}: not a file path", path.display()));
	};
	std::fs::create_dir_all(dir).map_err(|err| format!("creating {}: {err}", dir.display()))?;
	let mut temp = std::ffi::OsString::from(".");
	temp.push(name);
	temp.push(".rust2-ffi");
	let temp = dir.join(temp);
	// A link left at the temporary path goes first, so the write cannot follow it.
	match std::fs::remove_file(&temp) {
		Err(err) if err.kind() != std::io::ErrorKind::NotFound => {
			return Err(format!("removing {}: {err}", temp.display()));
		}
		_ => {}
	}
	std::fs::File::options()
		.write(true)
		.create_new(true)
		.open(&temp)
		.and_then(|mut file| std::io::Write::write_all(&mut file, text.as_bytes()))
		.map_err(|err| format!("writing {}: {err}", temp.display()))?;
	std::fs::rename(&temp, path).map_err(|err| {
		let _ = std::fs::remove_file(&temp);
		format!("writing {}: {err}", path.display())
	})
}
