//! Declarations of the Node binding against the local std package.
use std::path::Path;

/// Read the public declarations from the rendered export.
pub fn render(export: &Path, std: &Path) -> anyhow::Result<String> {
	super::typescript(&export.join("node"), Some(std))
}
