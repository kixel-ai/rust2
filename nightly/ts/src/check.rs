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

#[cfg(test)]
mod test;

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
	let mut files: Vec<_> = written.iter().map(|(file, _)| real.join(file)).collect();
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
			files.push(path.clone());
			Some(printed)
		}
	};
	let diagnostics = tsrs_typecheck(&real, &files);
	if checks.is_some() {
		_ = std::fs::remove_file(&path);
	}
	let diagnostics = match diagnostics {
		Ok(diagnostics) => diagnostics,
		Err(err) => return failed(err),
	};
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
	let prefix = format!("{}/", slashed(&real));
	for diagnostic in diagnostics {
		let mut message = format!("error TS{}: {}", diagnostic.code, diagnostic.text);
		diagnostic.append_chain(&mut message, 2);
		let message = message.replace(&prefix, "");
		let Some(file) = diagnostic.file_name.as_deref().map(Path::new) else {
			if seen.insert((None, message.clone())) {
				bound.push((None, format!("tsrs: {}", message)));
			}
			continue;
		};
		let file = if file.is_absolute() {
			file.to_path_buf()
		} else {
			real.join(file)
		};
		let relative = slashed(file.strip_prefix(&real).unwrap_or(&file));
		let located = || match &diagnostic.start_position {
			Some(p) => format!("tsrs: {relative}:{}:{}: {message}", p.line + 1, p.character + 1),
			None => format!("tsrs: {relative}: {message}"),
		};
		let Some((printed, position)) = modules.get(&file).zip(diagnostic.start_position.as_ref()) else {
			let message = located();
			if seen.insert((None, message.clone())) {
				bound.push((None, message));
			}
			continue;
		};
		let (line, col) = (position.line, position.character);
		let item = printed.items.iter().rev().find(|&&(start, _)| start <= line).copied();
		if file == path {
			let check = item.and_then(|(_, sym)| by_sym.get(&sym));
			if let Some(check) = check {
				if seen.insert((Some(check.span), message.clone())) {
					bound.push((
						Some(check.span),
						format!("{} doesn't type-check: {message}", check.what),
					));
				}
			} else {
				let error = (None, located());
				if seen.insert(error.clone()) {
					bound.push(error);
				}
			}
			continue;
		}
		let span = item.and_then(|(start, sym)| {
			position
				.source(&printed.tokens, start)
				.map(|loc| span(program, loc))
				.or_else(|| Some(program.syms[sym].span).filter(|span| !span.is_dummy()))
		});
		if seen.insert((span, message.clone())) {
			translated.push((
				span,
				format!(
					"{relative}:{}:{} doesn't type-check, which is a bug in rust2-ts: {}",
					line + 1,
					col + 1,
					message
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
	code: u32,
	text: String,
	#[serde(default, rename = "messageChain")]
	chain: Vec<Diagnostic>,
}

impl Diagnostic {
	fn append_chain(&self, message: &mut String, indent: usize) {
		for child in &self.chain {
			write!(message, "\n{:indent$}{}", "", child.text).unwrap();
			child.append_chain(message, indent + 2);
		}
	}
}

#[derive(serde::Deserialize)]
struct Position {
	line: u32,
	character: u32,
}

impl Position {
	fn source(&self, tokens: &[(u32, u32, Loc)], start: u32) -> Option<Loc> {
		let at = tokens.partition_point(|&(l, c, _)| (l, c) <= (self.line, self.character));
		let (line, _, loc) = tokens[at.checked_sub(1)?];
		(line >= start).then_some(loc)
	}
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

/// Check just the written modules, with the runtime's settings except unused names and ambient types.
fn tsrs_typecheck(root: &Path, files: &[PathBuf]) -> Result<Vec<Diagnostic>, String> {
	let fs = tsrs_vfs::bundled::wrap_fs(tsrs_vfs::osvfs::fs());
	let session = tsrs_api::Session::new(tsrs_api::SessionOptions::new(
		root.to_string_lossy().into_owned(),
		tsrs_vfs::bundled::default_lib_path(),
		Arc::new(fs),
		false,
	));
	let files: Vec<_> = files
		.iter()
		.map(|file| {
			file.to_str()
				.ok_or_else(|| format!("non-UTF-8 module path: {}", file.display()))
		})
		.collect::<Result<_, _>>()?;
	let params = serde_json::json!({
		"createPrograms": [{
			"rootFiles": files,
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
	// The semantic pass filters binder errors for skipLibCheck and suppression directives.
	for method in [
		"getProgramDiagnostics",
		"getSyntacticDiagnostics",
		"getGlobalDiagnostics",
		"getSemanticDiagnostics",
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
		let diagnostics: Vec<Diagnostic> =
			serde_json::from_str(&response).map_err(|err| format!("tsrs returned invalid diagnostics JSON: {err}"))?;
		if !diagnostics.is_empty() {
			return Ok(diagnostics);
		}
	}
	Ok(Vec::new())
}
