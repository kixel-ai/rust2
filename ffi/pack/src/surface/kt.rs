//! Kotlin's public signatures with generated import aliases expanded.
use super::{
	files, joined,
	outline::{Indented, Language, Line, indented, squash, top, unannotated},
	relative,
};
use anyhow::Result;
use regex::Regex;
use std::{collections::HashMap, path::Path, sync::LazyLock};

/// Read the public declarations from the rendered export.
pub fn render(export: &Path) -> Result<String> {
	let root = export.join("kotlin");
	let mut paths = files(&root, "kt")?;
	paths.extend(files(&root.join("rust2/std"), "kt")?);
	joined(paths, |p| format!("// {}", relative(&root, p)), outline)
}

fn outline(source: &str) -> Result<String> {
	static NAME: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\b\w+\b").unwrap());
	let aliases: HashMap<_, _> = source
		.lines()
		.filter_map(|line| {
			let (path, name) = line.strip_prefix("import ")?.split_once(" as ")?;
			Some((name.trim(), path))
		})
		.collect();
	let text = indented::<Kotlin>(source)?;
	let mut out = String::new();
	let mut start = 0;
	for name in NAME.find_iter(&text) {
		if !text[..name.start()].ends_with('.')
			&& let Some(path) = aliases.get(name.as_str())
		{
			out.push_str(&text[start..name.start()]);
			out.push_str(path);
			start = name.end();
		}
	}
	out.push_str(&text[start..]);
	Ok(out)
}

struct Kotlin;
impl Indented for Kotlin {
	const LANGUAGE: Language = Language::Kotlin;
	fn visible(head: &str, _: &str) -> bool {
		let head = unannotated(head);
		for word in head.split_whitespace() {
			match word.split('(').next().unwrap() {
				"import" | "private" | "internal" | "protected" => return false,
				"class" | "interface" | "object" | "fun" | "val" | "var" | "constructor" | "typealias" | "init" => {
					break;
				}
				_ => {}
			}
		}
		true
	}
	fn nested(head: &str) -> Option<&'static str> {
		let words = unannotated(head).split('(').next()?.split_whitespace();
		let mut function = false;
		for word in words {
			match word {
				"fun" => function = true,
				"val" | "var" => return None,
				"interface" => return Some("interface"),
				"class" | "object" if !function => return Some("type"),
				_ => {}
			}
		}
		None
	}
	fn signature(_: &[Line], masked: &str, _: &str, end: &mut usize) -> Option<&'static str> {
		static PROPERTY: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^(?:\w+ )*(val|var)\b").unwrap());
		static CONSTRUCTOR: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^(?:\w+ )*constructor\b").unwrap());
		let head = squash(&masked[..*end]);
		let head = unannotated(&head);
		if head == "init" {
			return None;
		}
		if PROPERTY.is_match(head) {
			if let Some((i, _)) = top(&masked[..*end]).find(|&(i, c)| {
				matches!(c, b'g' | b's')
					&& masked[i + 1..].starts_with("et(")
					&& masked[..i].ends_with(char::is_whitespace)
			}) {
				*end = i;
			}
		} else if CONSTRUCTOR.is_match(head)
			&& let Some((i, _)) =
				top(&masked[..*end]).find(|&(i, c)| c == b')' && masked[i + 1..].trim_start().starts_with(':'))
		{
			*end = i + 1;
		}
		Some("")
	}
}

#[cfg(test)]
mod test;
