//! The check of a written translation: tsrs type-checks every translated module, and the
//! check module that holds each binding to what translated code takes it for. Translation
//! fails on any error, at the Rust span the source map names, and the output is removed.

use std::collections::{HashMap, HashSet};
use std::fmt::Write as _;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use rustc_middle::ty::TyCtxt;
use rustc_span::{BytePos, Span};

use crate::lower::check_module;
use crate::print::Printed;
use crate::program::{Program, item_sym, module_file, slashed};
use crate::ts::Loc;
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
	let diagnostics = match tsrs_typecheck(&real, path.parent().expect("check module has a parent"), &files) {
		Ok(diagnostics) => diagnostics,
		Err(err) => {
			_ = std::fs::remove_file(&path);
			_ = std::fs::remove_file(&project);
			return failed(err);
		}
	};
	_ = std::fs::remove_file(&path);
	_ = std::fs::remove_file(&project);
	if diagnostics.is_empty() {
		return;
	}
	let mut modules: HashMap<PathBuf, &Printed> = written
		.iter()
		.map(|(file, printed)| (real.join(file), printed))
		.collect();
	if let Some(checks) = checks.as_ref() {
		modules.insert(path.clone(), checks);
	}
	let by_sym: HashMap<_, _> = program
		.checks
		.iter()
		.map(|check| (item_sym(&check.item), check))
		.collect();
	let mut bound: Vec<(Option<Span>, String)> = Vec::new();
	let mut translated: Vec<(Option<Span>, String)> = Vec::new();
	let mut seen = HashSet::new();
	for diagnostic in diagnostics {
		let Some(file) = diagnostic.file_name.as_deref().map(Path::new) else {
			if seen.insert((None, diagnostic.text.clone())) {
				bound.push((None, format!("tsrs: {}", diagnostic.text)));
			}
			continue;
		};
		let file = if file.is_absolute() {
			file.to_path_buf()
		} else {
			real.join(file)
		};
		let Some(printed) = modules.get(&file) else {
			if seen.insert((None, diagnostic.text.clone())) {
				bound.push((None, format!("tsrs: {}", diagnostic.text)));
			}
			continue;
		};
		let Some(position) = diagnostic.start_position.as_ref() else {
			if seen.insert((None, diagnostic.text.clone())) {
				bound.push((None, format!("tsrs: {}", diagnostic.text)));
			}
			continue;
		};
		let (line, col) = (position.line, position.character);
		let item = printed.items.iter().rev().find(|&&(start, _)| start <= line).copied();
		if file == path {
			let check = item.and_then(|(_, sym)| by_sym.get(&sym));
			if seen.insert((check.map(|check| check.span), diagnostic.text.clone())) {
				bound.push(match check {
					Some(check) => (
						Some(check.span),
						format!("{} doesn't type-check: {}", check.what, diagnostic.text),
					),
					None => (None, format!("tsrs: {}", diagnostic.text)),
				});
			}
			continue;
		}
		let at = printed.tokens.partition_point(|&(l, c, _)| (l, c) <= (line, col));
		let span = match (at.checked_sub(1).map(|at| printed.tokens[at]), item) {
			(Some((l, _, loc)), Some((start, _))) if l >= start => Some(span(program, loc)),
			(_, Some((_, sym))) => Some(program.syms[sym].span).filter(|span| !span.is_dummy()),
			_ => None,
		};
		let file = slashed(file.strip_prefix(&real).unwrap_or(&file));
		if seen.insert((span, diagnostic.text.clone())) {
			translated.push((
				span,
				format!(
					"{file}:{}:{} doesn't type-check, which is a bug in rust2-ts: {}",
					line + 1,
					col + 1,
					diagnostic.text
				),
			));
		}
	}
	let errors = if bound.is_empty() { translated } else { bound };
	for (span, msg) in errors {
		match span {
			Some(span) => _ = tcx.dcx().span_err(span, format!("rust2-ts: {msg}")),
			None => _ = tcx.dcx().err(format!("rust2-ts: {msg}")),
		}
	}
	_ = crate::program::clean(out);
}

#[derive(serde::Deserialize)]
struct Diagnostic {
	#[serde(rename = "fileName")]
	file_name: Option<String>,
	#[serde(rename = "startPosition")]
	start_position: Option<Position>,
	text: String,
}

#[derive(serde::Deserialize)]
struct Position {
	line: u32,
	character: u32,
}

fn span(program: &Program, loc: Loc) -> Span {
	let source = &program.sources[loc.file as usize];
	let line: usize = source
		.text
		.split_inclusive('\n')
		.take(loc.line as usize)
		.map(str::len)
		.sum();
	let mut units = 0;
	let col: usize = source.text[line..]
		.chars()
		.take_while(|c| {
			units += c.len_utf16() as u32;
			units <= loc.col
		})
		.map(char::len_utf8)
		.sum();
	let lo = source.start + BytePos((line + col) as u32);
	Span::with_root_ctxt(lo, lo)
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
fn tsrs_typecheck(root: &Path, project_dir: &Path, files: &[String]) -> Result<Vec<Diagnostic>, String> {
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
			return items
				.iter()
				.cloned()
				.map(|item| {
					serde_json::from_value(item).map_err(|err| format!("tsrs returned invalid diagnostic: {err}"))
				})
				.collect();
		}
	}
	Ok(Vec::new())
}
