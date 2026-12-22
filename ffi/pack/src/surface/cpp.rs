//! C++ declarations visible to callers, including unqualified friend functions.
use super::{
	files, joined,
	outline::{Language, assignment, finish, mask, squash, top},
	relative,
};
use anyhow::{Result, bail, ensure};
use regex::Regex;
use std::{fs, path::Path, sync::LazyLock};

/// Read the public declarations from the rendered export.
pub fn render(export: &Path) -> Result<String> {
	let root = export.join("include");
	let runtime = root.join("rust2");
	let mut paths = Vec::new();
	for entry in fs::read_dir(&root)? {
		let entry = entry?;
		if entry.file_type()?.is_dir() && entry.path() != runtime {
			paths.extend(files(&entry.path(), "hpp")?);
		}
	}
	ensure!(!paths.is_empty(), "no generated C++ headers");
	paths.sort_by_cached_key(|p| relative(&root, p));
	paths.extend(files(&runtime, "hpp")?);
	joined(
		paths,
		|p| {
			format!(
				"// {}",
				if p.parent() == Some(&runtime) {
					relative(&root, p)
				} else {
					p.file_name().unwrap().to_string_lossy().into_owned()
				}
			)
		},
		outline,
	)
}

fn outline(source: &str) -> Result<String> {
	let (code, masked) = mask(source, Language::C)?;
	let mut out = Vec::new();
	scope(&code, &masked, "file", "", &mut out)?;
	Ok(finish(out))
}

fn scope(code: &str, masked: &str, kind: &str, pad: &str, out: &mut Vec<String>) -> Result<()> {
	let mut public = kind != "class";
	let mut start = 0;
	let mut tokens = top(masked);
	while let Some((i, c)) = tokens.next() {
		if i < start || !matches!(c, b'#' | b':' | b';' | b'{') {
			continue;
		}
		let head = &masked[start..i];
		match c {
			b'#' if head.trim().is_empty() => {
				let mut end = i;
				loop {
					end = code[end..].find('\n').map_or(code.len(), |n| end + n);
					if end == code.len() || !code[..end].trim_end().ends_with('\\') {
						break;
					}
					end += 1;
				}
				out.push(format!("{pad}{}", squash(&code[i..end].replace("\\\n", " "))));
				start = end;
			}
			b':' if matches!(head.trim(), "private" | "protected" | "public") && !masked[i..].starts_with("::") => {
				public = head.trim() == "public";
				start = i + 1;
			}
			b';' | b'{' => {
				let header = &code[start..i];
				let rest = after_template(head)?;
				let cut = assignment(rest).map(|k| head.len() - rest.len() + k);
				if c == b'{' {
					let Some((end, b'}')) = tokens.next() else {
						bail!("unclosed body at byte {i}")
					};
					// A requires-expression is part of the signature, including its braces.
					if cut.is_some() || head.trim_end().ends_with("requires") {
						continue;
					}
					start = end + 1;
					if let Some(nested) = nested(rest) {
						let name = squash(header);
						if !public || (nested == "namespace" && (name == "namespace" || name.ends_with(" detail"))) {
							continue;
						}
						out.push(format!("{pad}{name} {{"));
						let inner = &code[i + 1..end];
						let hidden = &masked[i + 1..end];
						let indent = format!("{pad}\t");
						if nested == "enum" {
							let mut from = 0;
							for to in top(hidden)
								.filter_map(|(k, c)| (c == b',').then_some(k))
								.chain([inner.len()])
							{
								let item = squash(&inner[from..to]);
								if !item.is_empty() {
									out.push(format!("{indent}{item},"));
								}
								from = to + 1;
							}
						} else {
							scope(inner, hidden, nested, &indent, out)?;
						}
						out.push(format!("{pad}}}{}", if nested == "namespace" { "" } else { ";" }));
						continue;
					}
				} else {
					start = i + 1;
				}
				if head.trim().is_empty() || rest.starts_with("static_assert") {
					continue;
				}
				let paren = top(head).find_map(|(k, c)| (c == b'(').then_some(k));
				if let Some(friend) = rest.strip_prefix("friend ") {
					if ["class ", "struct ", "union "].iter().any(|p| friend.starts_with(p))
						|| paren.is_none_or(|k| {
							head[..k]
								.split_whitespace()
								.last()
								.is_none_or(|name| name.contains("::"))
						}) {
						continue;
					}
				} else if !public {
					continue;
				}
				if kind == "namespace" && paren.is_some_and(|k| qualified(&head[..k])) {
					continue;
				}
				let mut end = header.len();
				if let Some(k) = cut {
					if !(head.contains("constexpr") && paren.is_none()
						|| rest.starts_with("using ")
						|| matches!(head[k + 1..].trim(), "default" | "delete" | "0"))
					{
						end = k;
					}
				} else if let Some(last) = head.find(')')
					&& let Some((k, _)) = top(head).find(|&(k, c)| {
						k > last && c == b':' && !head[..k].ends_with(':') && !head[k..].starts_with("::")
					}) {
					end = k;
				}
				out.push(format!("{pad}{};", squash(&header[..end])));
			}
			_ => {}
		}
	}
	ensure!(
		masked[start..].trim().is_empty(),
		"unfinished declaration at byte {start}"
	);
	Ok(())
}

fn after_template(head: &str) -> Result<&str> {
	let head = head.trim_start();
	let Some(params) = head
		.strip_prefix("template")
		.map(str::trim_start)
		.filter(|s| s.starts_with('<'))
	else {
		return Ok(head);
	};
	let mut depth = 0;
	for (i, c) in params.bytes().enumerate() {
		match c {
			b'<' => depth += 1,
			b'>' => depth -= 1,
			_ => {}
		}
		if depth == 0 {
			return Ok(params[i + 1..].trim_start());
		}
	}
	bail!("unclosed template parameter list")
}

fn nested(head: &str) -> Option<&str> {
	static ATTRIBUTE: LazyLock<Regex> =
		LazyLock::new(|| Regex::new(r"\[\[.*?\]\]|\b[A-Z][A-Z0-9_]*\([^()]*\)").unwrap());
	if head.starts_with("extern \"") {
		return Some("namespace");
	}
	let kind = head.split_whitespace().next()?;
	match kind {
		"namespace" => Some(kind),
		"class" | "struct" | "union" | "enum" if !top(&ATTRIBUTE.replace_all(head, " ")).any(|(_, c)| c == b'(') => {
			Some(kind)
		}
		_ => None,
	}
}

fn qualified(before: &str) -> bool {
	static NAME: LazyLock<Regex> =
		LazyLock::new(|| Regex::new(r"([\w:~]+(?:<[^<>]*>)?(?:::[\w~]+)*|operator\s*\S+)$").unwrap());
	NAME.find(before.trim_end())
		.is_some_and(|m| !m.as_str().starts_with("operator") && m.as_str().trim_start_matches(':').contains("::"))
}

#[cfg(test)]
mod test;
