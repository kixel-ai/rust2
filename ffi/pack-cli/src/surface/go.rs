//! Go's own public declarations, with the checkout's std module last.
use super::{real, relative};
use anyhow::{Result, ensure};
use std::{
	fs,
	path::{Path, PathBuf},
	process::Command,
};

fn packages(dir: &Path, out: &mut Vec<PathBuf>) -> Result<()> {
	let mut package = false;
	for entry in fs::read_dir(dir)? {
		let entry = entry?;
		if entry.file_type()?.is_dir() {
			packages(&entry.path(), out)?;
		} else if entry.path().extension().is_some_and(|ext| ext == "go") {
			package = true;
		}
	}
	if package {
		out.push(dir.to_owned());
	}
	Ok(())
}

/// Read the public declarations from the rendered export.
pub fn render(export: &Path, ffi: &Path) -> Result<String> {
	let root = real(&export.join("go"))?;
	let std = real(&ffi.join("runtime/go/std"))?;
	ensure!(root.join("go.mod").is_file(), "missing go.mod in {}", root.display());
	let mut dirs = Vec::new();
	packages(&root, &mut dirs)?;
	ensure!(!dirs.is_empty(), "no generated Go packages");
	dirs.sort_by_cached_key(|dir| relative(&root, dir));
	let tmp = tempfile::tempdir()?;
	let work = tmp.path().join("go.work");
	fs::write(
		&work,
		format!(
			"go 1.24\n\nuse (\n\t{}\n\t{}\n)\n",
			serde_json::to_string(&root)?,
			serde_json::to_string(&std)?
		),
	)?;
	let mut out = String::new();
	for (cwd, package) in dirs
		.iter()
		.map(|dir| (&root, format!("./{}", relative(&root, dir))))
		.chain([(&std, ".".into())])
	{
		let result = Command::new("go")
			.args(["doc", "-all", &package])
			.current_dir(cwd)
			.env("GOWORK", &work)
			.env("GOTOOLCHAIN", "local")
			.env("GOPROXY", "off")
			.output()?;
		ensure!(
			result.status.success(),
			"go doc {package}: {}",
			String::from_utf8_lossy(&result.stderr)
		);
		out.push_str(&undocumented(&String::from_utf8(result.stdout)?));
	}
	Ok(out)
}

fn undocumented(text: &str) -> String {
	let mut lines = text.lines();
	let mut out = vec![lines.next().unwrap_or_default()];
	let mut section = false;
	for line in lines {
		if matches!(line, "CONSTANTS" | "VARIABLES" | "FUNCTIONS" | "TYPES") {
			section = true;
			out.push("");
		}
		if section && !line.trim().is_empty() && !line.starts_with("    ") && !line.trim_start().starts_with("//") {
			out.push(line);
		}
	}
	out.join("\n") + "\n\n"
}
