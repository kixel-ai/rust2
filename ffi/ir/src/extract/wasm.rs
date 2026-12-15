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
}

/// The target, diagnostic name and imports implemented by its runtime.
#[derive(serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Host {
	pub target: String,
	pub name: String,
	pub wasi: Vec<String>,
}

impl Host {
	/// Reject incomplete metadata before inspecting any imports.
	pub fn parse(value: &str) -> Result<Self, String> {
		let host: Self = serde_json::from_str(value).map_err(|e| format!("invalid {}: {e}", env::HOST))?;
		if host.target.is_empty()
			|| host.name.trim().is_empty()
			|| host.wasi.is_empty()
			|| host
				.wasi
				.iter()
				.any(|name| name.is_empty() || !name.bytes().all(|c| c.is_ascii_alphanumeric() || c == b'_'))
		{
			return Err(format!("incomplete or malformed {} WASI allowlist", env::HOST));
		}
		Ok(host)
	}
}

#[cfg(test)]
mod test;
