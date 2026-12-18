//! The runtime's import contract, passed on every walk.
/// What the CLI hands the wrapper for the check of the generated crate: its package, and
/// the crates of the exported workspace's own packages, which a refusal points into.
pub mod env {
	/// Serialized host and mandatory runtime-specific WASI functions.
	pub const HOST: &str = "RUST2_FFI_HOST";
	/// The generated crate's package, whose library the wrapper walks.
	pub const PACKAGE: &str = "RUST2_FFI_WALK";
	/// The library crate names of every package of the export's own source, not a
	/// registry's or git's, comma-separated.
	pub const OWN: &str = "RUST2_FFI_OWN";
	/// The file the walk writes the host modules the module reaches into, one name a line,
	/// which the binding carries the code of.
	pub const REACHED: &str = "RUST2_FFI_REACHED";
}

/// The target, diagnostic name and imports implemented by its runtime.
#[derive(serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Host {
	pub target: String,
	pub name: String,
	pub wasi: Vec<String>,
	/// The host modules a crate imports typed Web APIs from, by name, each with its
	/// functions' names.
	pub modules: std::collections::BTreeMap<String, Vec<String>>,
}

impl Host {
	/// Reject incomplete metadata before inspecting any imports.
	pub fn parse(value: &str) -> Result<Self, String> {
		let host: Self = serde_json::from_str(value).map_err(|e| format!("invalid {}: {e}", env::HOST))?;
		let ident = |name: &String| !name.is_empty() && name.bytes().all(|c| c.is_ascii_alphanumeric() || c == b'_');
		if host.target.is_empty() || host.name.trim().is_empty() || host.wasi.is_empty() || !host.wasi.iter().all(ident)
		{
			return Err(format!("incomplete or malformed {} WASI allowlist", env::HOST));
		}
		// A module of none, or named as the WASI or glue module, would hide what the host lacks.
		let module = |(name, functions): (&String, &Vec<String>)| {
			!name.is_empty()
				&& name != "wasi_snapshot_preview1"
				&& name != "rust2"
				&& !functions.is_empty()
				&& functions.iter().all(ident)
		};
		if !host.modules.iter().all(module) {
			return Err(format!("malformed {} host modules", env::HOST));
		}
		Ok(host)
	}

	/// Whether the host implements `module`'s import `name`, as a host module's.
	pub fn implements(&self, module: &str, name: &str) -> bool {
		self.modules
			.get(module)
			.is_some_and(|functions| functions.iter().any(|f| f == name))
	}
}

#[cfg(test)]
mod test;
