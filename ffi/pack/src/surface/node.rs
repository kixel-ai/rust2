//! Check the declarations consumers receive, including their NodeNext imports.
use anyhow::{Result, ensure};
use serde_json::json;
use std::{fs, path::Path, process::Command};

pub fn render(export: &Path, std: &Path) -> Result<String> {
	let root = super::real(&export.join("node"))?;
	let sources = super::files(&root, "ts")?;
	ensure!(
		sources.iter().all(|p| p.to_string_lossy().ends_with(".d.ts")),
		"unexpected TypeScript implementation in {}",
		root.display()
	);
	let tmp = tempfile::tempdir_in(export)?;
	let config = tmp.path().join("tsconfig.json");
	fs::write(
		&config,
		serde_json::to_vec(&json!({
			"compilerOptions": {
				"noEmit": true, "strict": true, "target": "es2024",
				"lib": ["es2024", "esnext.disposable", "dom"],
				"module": "NodeNext", "moduleResolution": "NodeNext", "types": [],
				"paths": {"@rust2/std": [super::real(&std.join("web/std.d.ts"))?]}
			},
			"files": sources
		}))?,
	)?;
	let result = Command::new("tsc").arg("--project").arg(config).output()?;
	ensure!(
		result.status.success(),
		"tsc: {}{}",
		String::from_utf8_lossy(&result.stdout),
		String::from_utf8_lossy(&result.stderr)
	);
	super::joined(
		sources,
		|p| format!("// {}", super::relative(&root, p)),
		|text| {
			// The generated JSDoc and header occupy whole lines. Snapshot only declarations.
			let mut docs = false;
			let mut body = String::new();
			for line in text.lines() {
				let trimmed = line.trim();
				if trimmed.starts_with("/**") {
					docs = true
				}
				if docs {
					docs = !trimmed.ends_with("*/");
					continue;
				}
				if !trimmed.is_empty() && !trimmed.starts_with("//") {
					body.push_str(line.trim_end());
					body.push('\n')
				}
			}
			Ok(body)
		},
	)
}
