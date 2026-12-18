//! The rendered C headers, without comments.
use super::{
	files, joined,
	outline::{Language, mask},
	relative,
};
use anyhow::Result;
use std::path::Path;

/// Read the public declarations from the rendered export.
pub fn render(export: &Path) -> Result<String> {
	let root = export.join("include");
	let mut paths = files(&root, "h")?;
	paths.extend(files(&root.join("rust2"), "h")?);
	joined(paths, |path| format!("/* {} */", relative(&root, path)), header)
}

fn header(source: &str) -> Result<String> {
	let (code, _) = mask(source, Language::C)?;
	Ok(code
		.lines()
		.map(str::trim_end)
		.filter(|s| !s.is_empty())
		.map(|s| format!("{s}\n"))
		.collect())
}

#[cfg(test)]
mod test;
