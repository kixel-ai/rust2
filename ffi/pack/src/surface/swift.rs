//! Swift access control, conformances and computed property accessors.
use super::{
	files, joined,
	outline::{Indented, Language, Line, indent, indented, squash, unannotated},
};
use anyhow::Result;
use regex::Regex;
use std::{path::Path, sync::LazyLock};

/// Read the public declarations from the rendered export.
pub fn render(export: &Path, ffi: &Path) -> Result<String> {
	let mut paths = files(&export.join("swift"), "swift")?;
	let runtime = ffi.join("swift/runtime/std.swift");
	paths.push(runtime.clone());
	joined(
		paths,
		|p| {
			if p == runtime {
				"// Rust2Std/std.swift".into()
			} else {
				format!("// {}", p.file_name().unwrap().to_string_lossy())
			}
		},
		outline,
	)
}

fn outline(source: &str) -> Result<String> {
	indented::<Swift>(source)
}

struct Swift;
impl Indented for Swift {
	const LANGUAGE: Language = Language::Swift;
	fn visible(head: &str, parent: &str) -> bool {
		let head = unannotated(head);
		if Self::nested(head).is_some_and(|s| s.ends_with("extension")) {
			return true;
		}
		if parent == "enum" && head.starts_with("case ") {
			return true;
		}
		for word in head.split_whitespace() {
			match word.split('(').next().unwrap() {
				"public" | "open" => return true,
				"private" | "fileprivate" | "internal" if !word.ends_with("(set)") => return false,
				"deinit" => return false,
				"func" | "var" | "let" | "init" | "subscript" | "case" | "struct" | "enum" | "protocol" | "actor"
				| "typealias" | "associatedtype" => break,
				_ => {}
			}
		}
		matches!(parent, "protocol" | "public extension")
	}
	fn nested(head: &str) -> Option<&'static str> {
		let head = unannotated(head);
		for word in head.split('(').next()?.split_whitespace() {
			match word {
				"class" | "struct" | "actor" => return Some("type"),
				"protocol" => return Some("protocol"),
				"enum" => return Some("enum"),
				"extension" => {
					return Some(if head.starts_with("public ") {
						"public extension"
					} else {
						"extension"
					});
				}
				"func" | "let" | "var" | "subscript" | "case" | "typealias" => return None,
				_ => {}
			}
		}
		None
	}
	fn signature(lines: &[Line], masked: &str, parent: &str, end: &mut usize) -> Option<&'static str> {
		static PROPERTY: LazyLock<Regex> =
			LazyLock::new(|| Regex::new(r"^(?:\w+(?:\(\w+\))? )*(var|subscript)\b").unwrap());
		static SETTER: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^(?:\w+ )*(set|_modify)\b").unwrap());
		if masked[*end..].starts_with('{') {
			if parent == "protocol"
				&& masked[*end + 1..]
					.trim_end()
					.trim_end_matches('}')
					.split_whitespace()
					.all(|s| matches!(s, "get" | "set" | "async" | "throws"))
			{
				*end = masked.len();
			} else if PROPERTY.is_match(unannotated(&squash(&masked[..*end]))) {
				let base = indent(lines[0].0);
				let sets = lines[1..]
					.iter()
					.any(|(code, m)| indent(code) == base + 1 && SETTER.is_match(m.trim()));
				return Some(if sets { " { get set }" } else { " { get }" });
			}
		}
		Some("")
	}
}

#[cfg(test)]
mod test;
