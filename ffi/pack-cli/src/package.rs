//! Check the Web fixture after npm installation, independently of its example imports.
use crate::surface;
use anyhow::{Context, Result, bail, ensure};
use declaration::canonical;
use indexmap::IndexMap;
use serde::Deserialize;
use std::{
	collections::{BTreeMap, BTreeSet},
	fs,
	path::Path,
	process::Command,
};

mod declaration;

#[cfg(test)]
mod test;

#[derive(Deserialize)]
struct Manifest {
	name: String,
	exports: BTreeMap<String, Target>,
}

#[derive(Deserialize)]
#[serde(untagged)]
enum Target {
	// Read condition order directly, without changing serde_json's workspace map order.
	Typed(IndexMap<String, String>),
	Asset(String),
}

struct Package<'a> {
	name: &'a str,
	root: &'a str,
	modules: BTreeMap<String, String>,
}

pub(super) fn run(args: &[String]) -> Result<()> {
	let [consumer, name, web, std] = args else {
		bail!("usage: rust2-pack package CONSUMER NAME WEB STD")
	};
	let consumer = surface::real(Path::new(consumer))?;
	let std = Path::new(std);
	let packages = [
		Package {
			name,
			root: "index",
			modules: surface::declarations(Path::new(web), Some(std))?.into_iter().collect(),
		},
		Package {
			name: "@rust2/std",
			root: "std",
			modules: surface::declarations(&std.join("web"), None)?.into_iter().collect(),
		},
	];
	verify(&consumer, &packages)
}

// The layout check needs only expected module names. Native Node can supply its own inventory.
fn installed(dir: &Path, root: &str, modules: &BTreeSet<String>) -> Result<Vec<String>> {
	let manifest: Manifest = serde_json::from_slice(&fs::read(dir.join("package.json"))?)?;
	let name = manifest.name;
	ensure!(
		modules.contains(root),
		"{name} .: missing ./{root}.d.ts in expected modules"
	);
	ensure!(dir.ends_with(&name), "unexpected package name {name}");
	let mut entries = vec![name.clone()];
	let mut required = BTreeMap::from([(".", format!("./{root}.d.ts"))]);
	if modules.len() > 1 {
		required.insert("./*", "./*.d.ts".into());
		entries.extend(modules.iter().map(|m| format!("{name}/{m}")));
	}
	for (key, target) in manifest.exports {
		match target {
			Target::Asset(path) => ensure!(
				(path.ends_with(".wasm") || path.ends_with(".node")) && key == path,
				"{key}: unexpected asset {path}"
			),
			Target::Typed(map) => {
				let expected = required
					.remove(key.as_str())
					.with_context(|| format!("unexpected entry {key}"))?;
				ensure!(
					map.keys().map(String::as_str).eq(["types", "default"]),
					"{key}: expected types before default, got {map:?}"
				);
				ensure!(
					map["types"] == expected,
					"{key}: types {} expected {expected}",
					map["types"]
				);
			}
		}
	}
	ensure!(required.is_empty(), "missing typed entries {required:?}");
	let mut todo = vec![dir.to_owned()];
	let mut files = BTreeSet::new();
	while let Some(folder) = todo.pop() {
		for entry in fs::read_dir(folder)? {
			let entry = entry?;
			let path = entry.path();
			let kind = entry.file_type()?;
			if kind.is_dir() {
				todo.push(path);
			} else if let Some(module) = surface::relative(dir, &path).strip_suffix(".d.ts") {
				ensure!(kind.is_file(), "{} is not a declaration file", path.display());
				files.insert(module.to_owned());
			}
		}
	}
	if let Some(m) = modules.difference(&files).next() {
		bail!("{name}/{m}: missing {m}.d.ts")
	}
	if let Some(m) = files.difference(modules).next() {
		bail!("{name}/{m}: extra {m}.d.ts")
	}
	Ok(entries)
}

fn verify(consumer: &Path, packages: &[Package<'_>]) -> Result<()> {
	let mut imports = String::new();
	for package in packages {
		let dir = consumer.join("node_modules").join(package.name);
		let modules = package.modules.keys().cloned().collect();
		for entry in installed(&dir, package.root, &modules).context(package.name.to_owned())? {
			imports.push_str(&format!("import type {{}} from {};\n", serde_json::to_string(&entry)?));
		}
		compare(&dir, package)?;
	}
	check_imports(consumer, &imports)
}

fn compare(dir: &Path, package: &Package<'_>) -> Result<()> {
	for (module, text) in &package.modules {
		let path = dir.join(format!("{module}.d.ts"));
		let expected = canonical(text).with_context(|| format!("strict {module}.d.ts"))?;
		let actual = canonical(&fs::read_to_string(&path)?).with_context(|| path.display().to_string())?;
		if actual != expected {
			bail!(
				"{}/{module} ({}) declaration differs\n{}",
				package.name,
				path.display(),
				similar::TextDiff::from_lines(&expected, &actual).unified_diff()
			);
		}
	}
	Ok(())
}

fn check_imports(consumer: &Path, imports: &str) -> Result<()> {
	let tmp = tempfile::tempdir_in(consumer)?;
	fs::write(tmp.path().join("imports.mts"), imports)?;
	let result = Command::new("tsc")
		.current_dir(tmp.path())
		.args([
			"--ignoreConfig",
			"--strict",
			"--noEmit",
			"--skipLibCheck",
			"false",
			"--target",
			"es2024",
			"--lib",
			"es2024,esnext.disposable,dom",
			"--module",
			"nodenext",
			"--moduleResolution",
			"nodenext",
			"imports.mts",
		])
		.output()?;
	ensure!(
		result.status.success(),
		"installed imports: {}{}",
		String::from_utf8_lossy(&result.stdout),
		String::from_utf8_lossy(&result.stderr)
	);
	Ok(())
}
