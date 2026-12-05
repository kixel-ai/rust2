//! What the extractor hands the generators of Cargo's resolution: the facade's package and
//! everything the glue's manifest and lockfile need to build it as the check did.

use std::collections::BTreeMap;
use std::path::PathBuf;

/// The facade: the package whose library's `pub` API is exported, as the CLI resolves it
/// for the wrapper.
#[derive(Clone, serde::Serialize, serde::Deserialize)]
pub struct Package {
	pub name: String,
	/// Its library's crate name, Cargo's `[lib] name`: the prefix of every C name.
	pub lib: String,
	/// Its Cargo version, which the web binding's `package.json` takes.
	pub version: String,
	pub dir: PathBuf,
	/// The features rustc compiles it with, which the generated crate enables in it.
	pub features: Vec<String>,
}

impl Package {
	/// The first segment of its items' paths in the IR, which the glue depends on it by:
	/// its crate's name, as Rust code spells its paths.
	pub fn root(&self) -> String {
		self.lib.clone()
	}
}

/// How the check resolved the facade, which the glue builds with.
#[derive(Clone, serde::Serialize, serde::Deserialize)]
pub struct Cargo {
	pub facade: Package,
	/// The `[patch]` resolving the facade as cargo did, as TOML with each path absolute.
	pub patch: String,
	/// The dependency the glue names each crate the facade builds with by, as a table from
	/// its library's crate name to its keys.
	pub crates: BTreeMap<String, String>,
	/// The facade's `rust-version`, as cargo gave rustc it, if it sets one.
	pub rust_version: Option<String>,
}
