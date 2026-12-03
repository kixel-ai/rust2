//! Write a translation, or a census of what it refused.

use std::collections::BTreeMap;
use std::path::Path;

use rustc_middle::ty::TyCtxt;

use crate::lower::Extraction;

/// The runtime every translation imports.
const RUNTIME: &str = include_str!("../lean/Rust.lean");

/// The Lean module a crate translates to: its name in upper camel case.
pub fn module(krate: &str) -> String {
	krate
		.split('_')
		.map(|w| {
			let mut c = w.chars();
			c.next()
				.map(|f| f.to_uppercase().chain(c).collect::<String>())
				.unwrap_or_default()
		})
		.collect()
}

/// Write `Rust.lean` and each reached crate's module into `out`.
pub fn write(tcx: TyCtxt<'_>, extraction: &Extraction, out: &Path) -> Result<(), String> {
	let checks = if tcx.sess.overflow_checks() { "on" } else { "off" };
	let mut files = vec![("Rust.lean".to_string(), RUNTIME.to_string())];
	for m in &extraction.crates {
		let name = format!("{}.lean", module(&m.krate));
		if files.iter().any(|f| f.0 == name) {
			return Err(format!(
				"the translation reaches two crates whose module is {name}, such as two versions of `{}`",
				m.krate
			));
		}
		let krate = &m.krate;
		// A dependency's arithmetic is checked where its MIR checks it, as its build had it.
		let mut text = match m.local {
			true => format!("-- Translated from the `{krate}` crate by rust2-lean, with overflow checks {checks}.\n"),
			false => format!("-- Translated from the `{krate}` crate by rust2-lean, which a translated crate calls.\n"),
		};
		text += "import Rust\n";
		for import in &m.imports {
			text += &format!("import {}\n", module(import));
		}
		text += &format!(
			"\nset_option linter.unusedVariables false\n-- Rust's wide tuples need deeper instance searches than Lean's default.\nset_option synthInstance.maxSize 1024\n\nnamespace {krate}\n\n"
		);
		for item in m.types.iter().chain(&m.fns) {
			text += item;
			text += "\n";
		}
		text += &format!("end {krate}\n");
		files.push((name, text));
	}
	for (name, contents) in files {
		let path = out.join(&name);
		std::fs::write(&path, contents).map_err(|err| format!("writing {}: {err}", path.display()))?;
	}
	Ok(())
}

/// A span as rustc's diagnostics print it, with `/` between the file's path components so the
/// census reads the same on every platform. Only Windows separates with `\`, and no file
/// name there can contain one; elsewhere it is a legitimate filename character and stays.
fn span_text(tcx: TyCtxt<'_>, span: rustc_span::Span) -> String {
	let text = tcx.sess.source_map().span_to_diagnostic_string(span);
	if cfg!(windows) { text.replace('\\', "/") } else { text }
}

/// A refusal message with the paths of the spans rustc prints inside its types, such as
/// `{closure@src\lib.rs:1:2: 1:3}`, joined by `/` on Windows like `span_text`. Only those paths
/// change: the rest of a message may hold a `\` that is text, such as an escaped character.
fn message_text(msg: &str) -> String {
	if cfg!(windows) {
		slash_type_paths(msg)
	} else {
		msg.to_string()
	}
}

/// Replace `\` with `/` in each `@path:line` of `msg`, where `path` runs to the first `:` that
/// a digit follows (a drive's `C:\` is followed by a `\`).
fn slash_type_paths(msg: &str) -> String {
	let mut out = String::with_capacity(msg.len());
	let mut rest = msg;
	while let Some(at) = rest.find('@') {
		out += &rest[..=at];
		rest = &rest[at + 1..];
		let end = rest
			.match_indices(':')
			.find(|(i, _)| rest[i + 1..].starts_with(|c: char| c.is_ascii_digit()))
			.map_or(0, |(i, _)| i);
		out += &rest[..end].replace('\\', "/");
		rest = &rest[end..];
	}
	out + rest
}

/// Every refusal with its span, then how many reached functions translated.
pub fn census(tcx: TyCtxt<'_>, extraction: &Extraction) -> String {
	let mut out = String::new();
	let mut kinds: BTreeMap<String, usize> = BTreeMap::new();
	let mut refusals: Vec<_> = extraction.refusals.iter().collect();
	refusals.sort_by_key(|r| r.span.lo());
	for refusal in refusals {
		out += &format!("{}: {}\n", span_text(tcx, refusal.span), message_text(&refusal.msg));
		// Group by the message with its quoted parts dropped.
		let kind = refusal
			.msg
			.split('`')
			.enumerate()
			.map(|(i, part)| if i % 2 == 1 { "_" } else { part })
			.collect::<String>();
		*kinds.entry(kind).or_default() += 1;
	}
	out += &format!(
		"\n{} of {} reached functions translated; {} refusals\n",
		extraction.outcomes.iter().filter(|o| o.1).count(),
		extraction.reached,
		extraction.refusals.len()
	);
	let mut kinds: Vec<_> = kinds.into_iter().collect();
	kinds.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
	for (kind, n) in &kinds {
		out += &format!("{n:>5}  {kind}\n");
	}
	out += "\n";
	for (path, ok) in &extraction.outcomes {
		out += &format!("{} {path}\n", if *ok { "translated" } else { "refused   " });
	}
	out
}

#[cfg(test)]
mod tests {
	use super::slash_type_paths;

	#[test]
	fn type_paths_only() {
		assert_eq!(
			slash_type_paths(r"`Scan<Iter<'_, u8>, u8, {closure@src\lib.rs:1715:23: 1715:29}>` and '\n'"),
			r"`Scan<Iter<'_, u8>, u8, {closure@src/lib.rs:1715:23: 1715:29}>` and '\n'"
		);
		assert_eq!(
			slash_type_paths(r"{closure@C:\a\b.rs:1:2: 1:3} {closure@x\y.rs:4:5: 4:6}"),
			r"{closure@C:/a/b.rs:1:2: 1:3} {closure@x/y.rs:4:5: 4:6}"
		);
		assert_eq!(slash_type_paths(r"no span \ here @ end"), r"no span \ here @ end");
	}
}
