//! Read rendered binding files and check one fixture's snapshots.
use anyhow::{Context, Result, bail, ensure};
use serde_json::json;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

mod c;
mod cpp;
mod go;
mod kt;
mod node;
mod outline;
mod py;
mod swift;
mod wasm;

#[cfg(test)]
mod test;

pub(super) fn run(args: &[String]) -> Result<()> {
	let (check, args) = match args {
		[flag, rest @ ..] if flag == "--check" => (true, rest),
		_ => (false, args),
	};
	let usage = "usage: rust2-pack surface [--check] std EXPORT | api|moq|moq-web EXPORT STD";
	let [fixture, export, extra @ ..] = args else {
		bail!(usage)
	};
	let export = Path::new(export);
	let ffi = Path::new(".");
	anyhow::ensure!(
		ffi.join("pack-cli/Cargo.toml").is_file() && ffi.join("pack/Cargo.toml").is_file(),
		"run surface from the checkout’s ffi directory"
	);

	let std = match (fixture.as_str(), extra) {
		("std", []) => None,
		("api" | "moq" | "moq-web", [std]) => Some(Path::new(std)),
		_ => bail!(usage),
	};
	// Join in fixture order and finish every render before touching snapshots.
	let rendered = std::thread::scope(|scope| {
		let mut jobs = Vec::new();
		if let Some(std) = std.filter(|_| fixture != "moq-web") {
			jobs.push(("c", "c.h", scope.spawn(|| c::render(export))));
			jobs.push(("cpp", "cpp.hpp", scope.spawn(|| cpp::render(export))));
			jobs.push(("kt", "kotlin.kt", scope.spawn(|| kt::render(export))));
			jobs.push(("swift", "swift.swift", scope.spawn(|| swift::render(export, ffi))));
			jobs.push(("py", "python.pyi", scope.spawn(|| py::render(export))));
			jobs.push(("go", "go.txt", scope.spawn(|| go::render(export, ffi))));
			jobs.push(("node", "node.d.ts", scope.spawn(move || node::render(export, std))));
		}
		if fixture != "moq" {
			jobs.push(("wasm", "web.d.ts", scope.spawn(|| wasm::render(export, std))));
		}
		jobs.into_iter()
			.map(|(target, name, job)| {
				let path = ffi.join(target).join("surface").join(fixture).join(name);
				let text = job.join().unwrap().with_context(|| format!("{fixture} {target}"))?;
				Ok((path, text))
			})
			.collect::<Result<Vec<_>>>()
	})?;
	snapshots(rendered, check)
}

/// Files in one source directory, in case-sensitive filename order.
pub fn files(dir: &Path, ext: &str) -> Result<Vec<PathBuf>> {
	let mut files = Vec::new();
	for entry in fs::read_dir(dir).with_context(|| dir.display().to_string())? {
		let path = entry?.path();
		if path.extension().is_some_and(|e| e == ext) {
			files.push(path);
		}
	}
	files.sort();
	ensure!(!files.is_empty(), "{} contains no .{ext} sources", dir.display());
	Ok(files)
}

/// Join outlines with the source labels a caller uses to find each module.
pub fn joined(
	paths: Vec<PathBuf>,
	label: impl Fn(&Path) -> String,
	outline: fn(&str) -> Result<String>,
) -> Result<String> {
	let mut parts = Vec::new();
	for path in paths {
		let text = fs::read_to_string(&path)
			.map(|s| s.replace("\r\n", "\n"))
			.with_context(|| path.display().to_string())?;
		let body = outline(&text).with_context(|| path.display().to_string())?;
		parts.push(format!("{}\n{body}", label(&path)));
	}
	Ok(parts.join("\n"))
}

/// Relative source label, including any runtime subdirectory.
pub fn relative(root: &Path, path: &Path) -> String {
	path.strip_prefix(root).unwrap().to_string_lossy().replace('\\', "/")
}

/// Resolve symlinks without passing Windows verbatim drive paths to Go or TypeScript.
pub fn real(path: &Path) -> Result<PathBuf> {
	let path = path.canonicalize().with_context(|| path.display().to_string())?;
	match path.to_str().and_then(|s| s.strip_prefix(r"\\?\")) {
		Some(drive) if !drive.starts_with(r"UNC\") => Ok(PathBuf::from(drive)),
		_ => Ok(path),
	}
}

/// Emit declarations together so imports are checked across the generated modules.
pub fn typescript(root: &Path, std: Option<&Path>) -> Result<String> {
	let mut parts = Vec::new();
	for (name, text) in declarations(root, std)? {
		parts.push(format!("// {name}.ts\n{}\n", text.trim_end()));
	}
	Ok(parts.join("\n"))
}

pub(super) fn declarations(root: &Path, std: Option<&Path>) -> Result<Vec<(String, String)>> {
	let root = real(root)?;
	let mut sources = files(&root, "ts")?;
	sources.retain(|p| !p.to_string_lossy().ends_with(".d.ts"));
	ensure!(!sources.is_empty(), "{} contains no TypeScript sources", root.display());
	let tmp = tempfile::tempdir_in(root.parent().unwrap())?;
	let mut options = json!({
		"declaration": true, "emitDeclarationOnly": true, "removeComments": true, "strict": true,
		"isolatedDeclarations": true, "erasableSyntaxOnly": true,
		"skipLibCheck": true, "target": "es2024", "lib": ["es2024", "esnext.disposable", "dom"],
		"module": "esnext", "moduleResolution": "bundler", "allowImportingTsExtensions": true,
		"types": [], "rootDir": root, "outDir": tmp.path()
	});
	if let Some(std) = std {
		let declarations = std.join("web/std.d.ts");
		ensure!(declarations.is_file(), "missing {}", declarations.display());
		options["paths"] = json!({"@rust2/std":[real(&declarations)?]});
	}
	let config = tmp.path().join("tsconfig.json");
	fs::write(
		&config,
		serde_json::to_vec(&json!({"compilerOptions":options,"files":sources}))?,
	)?;
	let result = Command::new("tsc").arg("--project").arg(config).output()?;
	ensure!(
		result.status.success(),
		"tsc: {}{}",
		String::from_utf8_lossy(&result.stdout),
		String::from_utf8_lossy(&result.stderr)
	);
	let mut parts = Vec::new();
	for source in sources {
		let name = relative(&root, &source);
		let text = fs::read_to_string(tmp.path().join(&name).with_extension("d.ts"))?;
		parts.push((name.strip_suffix(".ts").unwrap().to_owned(), text.replace("\r\n", "\n")));
	}
	Ok(parts)
}

/// Each target owns a separate directory for each fixture, even for single-file snapshots.
pub fn snapshots(rendered: Vec<(PathBuf, String)>, check: bool) -> Result<()> {
	let mut changed = false;
	for (path, text) in rendered {
		let dir = path.parent().unwrap();
		if dir.try_exists()? {
			for entry in fs::read_dir(dir)? {
				let stale = entry?.path();
				if stale != path {
					if check {
						eprintln!("{}: no binding renders it", stale.display());
						changed = true;
					} else {
						fs::remove_file(stale)?;
					}
				}
			}
		}
		if check {
			let old = if path.try_exists()? {
				fs::read_to_string(&path)?
			} else {
				String::new()
			};
			if old != text {
				changed = true;
				let label = path.display().to_string();
				eprint!(
					"{}",
					similar::TextDiff::from_lines(&old, &text)
						.unified_diff()
						.header(&label, &format!("{label} (rendered)"))
				);
			}
		} else {
			fs::create_dir_all(dir)?;
			fs::write(path, text)?;
		}
	}
	ensure!(
		!changed,
		"rendered API differs, run `just ffi surface` and commit the diff"
	);
	Ok(())
}
