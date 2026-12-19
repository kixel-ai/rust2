//! The check of a written translation: tsrs type-checks every translated module, and the
//! check module that holds each binding to what translated code takes it for. Translation
//! fails on any error, at the Rust span the source map names, and the output is removed.

use std::fmt::Write as _;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use rustc_middle::ty::TyCtxt;

use crate::lower::check_module;
use crate::print::Printed;
use crate::program::{module_file, Program};
use tsrs_api::Handler;

/// The check project tsrs checks the output in, beside the check module: the runtime's own
/// settings, as `runtime/tsconfig.json` has them, but for the unused names a binding may
/// leave, which are its author's to lint, and the ambient types a caller's `node_modules`
/// may hold. A project of its own, since the checker refuses to check a file it names where a
/// caller's `tsconfig.json` is above it, naming only the files translation writes, which
/// a caller may keep others beside.
fn tsconfig(files: &[String]) -> String {
	let files: Vec<String> = files.iter().map(|file| json(file)).collect();
	format!(
		r#"{{
	"compilerOptions": {{
		"strict": true,
		"noImplicitOverride": true,
		"noEmit": true,
		"pretty": false,
		"target": "es2022",
		"lib": ["es2022", "esnext.disposable", "dom"],
		"module": "esnext",
		"moduleResolution": "bundler",
		"allowImportingTsExtensions": true,
		"verbatimModuleSyntax": true,
		"erasableSyntaxOnly": true,
		"skipLibCheck": true,
		"types": []
	}},
	"files": [{}]
}}
"#,
		files.join(", ")
	)
}

/// Type-check the translation in `out`, whose modules `written` holds as printed,
/// reporting each error at the Rust it maps to, and then removing the translation.
pub(crate) fn typecheck(tcx: TyCtxt<'_>, program: &Program, out: &Path, written: &[(PathBuf, Printed)]) {
	if written.is_empty() && program.checks.is_empty() {
		return;
	}
	let failed = |msg: String| {
		tcx.dcx().err(format!("rust2-ts: {msg}"));
		_ = crate::program::clean(out);
	};
	// tsrs names each file from its working directory, which the OS resolves through any
	// symlink, so it's given the project by the real path too.
	let real = match crate::program::real(out) {
		Ok(real) => real,
		Err(err) => return failed(format!("resolving {}: {err}", out.display())),
	};
	let module = check_module();
	let check_file = module_file(&module);
	let path = real.join(&check_file);
	let mut files: Vec<String> = written
		.iter()
		.map(|(file, _)| format!("../{}", file.to_string_lossy()))
		.collect();
	let checks = match program.checks.is_empty() {
		true => None,
		false => {
			let items: Vec<_> = program.checks.iter().map(|check| &check.item).collect();
			let printed = match crate::print::module(program, &module, &items, &path) {
				Ok(printed) => printed,
				Err(err) => return failed(err),
			};
			if let Err(err) = crate::program::write_file(&path, &printed.code) {
				return failed(err);
			}
			files.push(path.file_name().expect("a file name").to_string_lossy().into_owned());
			Some(printed)
		}
	};
	let project = path.with_extension("json");
	if let Err(err) = crate::program::write_file(&project, tsconfig(&files)) {
		_ = std::fs::remove_file(&path);
		return failed(err);
	}
	if let Err(err) = tsrs_typecheck(&real, path.parent().expect("check module has a parent"), &files) {
		_ = std::fs::remove_file(&path);
		_ = std::fs::remove_file(&project);
		return failed(err);
	}
	_ = std::fs::remove_file(&path);
	_ = std::fs::remove_file(&project);
	return;
}
/// `text` as a JSON string.
fn json(text: &str) -> String {
	let mut out = String::from('"');
	for c in text.chars() {
		match c {
			'"' | '\\' => {
				out.push('\\');
				out.push(c);
			}
			c if c.is_control() => write!(out, "\\u{:04x}", c as u32).unwrap(),
			c => out.push(c),
		}
	}
	out.push('"');
	out
}

/// Check generated files through tsrs's Rust API, keeping the compiler in this process.
fn tsrs_typecheck(root: &Path, project_dir: &Path, files: &[String]) -> Result<(), String> {
	let fs = tsrs_vfs::bundled::wrap_fs(tsrs_vfs::osvfs::fs());
	let session = tsrs_api::Session::new(tsrs_api::SessionOptions::new(
		root.to_string_lossy().into_owned(),
		tsrs_vfs::bundled::default_lib_path(),
		Arc::new(fs),
		false,
	));
	let roots: Vec<_> = files
		.iter()
		.map(|file| project_dir.join(file).to_string_lossy().into_owned())
		.collect();
	let params = serde_json::json!({
		"createPrograms": [{
			"rootFiles": roots,
			"compilerOptions": {
				"strict": true,
				"noImplicitOverride": true,
				"noEmit": true,
				"target": 9,
				"lib": ["es2022", "esnext.disposable", "dom"],
				"module": 99,
				"moduleResolution": 100,
				"allowImportingTsExtensions": true,
				"verbatimModuleSyntax": true,
				"erasableSyntaxOnly": true,
				"skipLibCheck": true,
				"types": []
			}
		}]
	});
	let response = session
		.handle_request("createSnapshot", params.to_string().as_bytes())
		.map_err(|err| format!("tsrs failed to create a check program: {err}"))?;
	let response = match response {
		tsrs_api::Response::Json(text) => serde_json::from_str::<serde_json::Value>(&text)
			.map_err(|err| format!("tsrs returned invalid JSON: {err}"))?,
		tsrs_api::Response::Binary(_) => return Err("tsrs returned a binary response".into()),
	};
	let snapshot = response["snapshot"].as_u64().ok_or("tsrs returned no snapshot")?;
	let project = response["projects"][0]["handle"]
		.as_u64()
		.ok_or("tsrs returned no project")?;
	for method in [
		"getSyntacticDiagnostics",
		"getBindDiagnostics",
		"getSemanticDiagnostics",
		"getGlobalDiagnostics",
		"getProgramDiagnostics",
	] {
		let response = session
			.handle_request(
				method,
				serde_json::json!({"snapshot": snapshot, "project": project})
					.to_string()
					.as_bytes(),
			)
			.map_err(|err| format!("tsrs failed to check the output: {err}"))?;
		let response = match response {
			tsrs_api::Response::Json(text) => text,
			tsrs_api::Response::Binary(_) => return Err("tsrs returned binary diagnostics".into()),
		};
		let diagnostics: serde_json::Value =
			serde_json::from_str(&response).map_err(|err| format!("tsrs returned invalid diagnostics JSON: {err}"))?;
		let Some(items) = diagnostics.as_array() else {
			return Err(format!("tsrs returned an invalid diagnostics response: {diagnostics}"));
		};
		if !items.is_empty() {
			return Err(format!("tsrs rejected the generated TypeScript: {diagnostics}"));
		}
	}
	Ok(())
}
