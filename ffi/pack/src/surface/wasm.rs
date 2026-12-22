//! Declarations of the web binding or the standalone std package.
use std::path::Path;

/// Read the public declarations from the rendered export.
pub fn render(export: &Path, std: Option<&Path>) -> anyhow::Result<String> {
	super::typescript(&export.join("web"), std)
}
