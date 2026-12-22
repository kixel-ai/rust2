//! Lexical structure shared by generated headers, Kotlin and Swift.
use anyhow::{Context, Result, bail, ensure};
use regex::Regex;
use std::sync::LazyLock;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Language {
	C,
	Kotlin,
	Swift,
}

/// Comment-free source and a byte-aligned copy hiding string contents as well.
pub fn mask(text: &str, lang: Language) -> Result<(String, String)> {
	let mut scanner = Scanner {
		source: text.as_bytes(),
		code: text.as_bytes().to_vec(),
		masked: text.as_bytes().to_vec(),
		lang,
	};
	scanner.scan(0, None)?;
	Ok((String::from_utf8(scanner.code)?, String::from_utf8(scanner.masked)?))
}

struct Scanner<'a> {
	source: &'a [u8],
	code: Vec<u8>,
	masked: Vec<u8>,
	lang: Language,
}

fn blank(bytes: &mut [u8], fill: u8) {
	for b in bytes {
		if *b != b'\n' {
			*b = fill;
		}
	}
}

impl Scanner<'_> {
	fn scan(&mut self, mut i: usize, close: Option<u8>) -> Result<usize> {
		let s = self.source;
		let mut stack = Vec::new();
		while i < s.len() {
			let start = i;
			if s[i..].starts_with(b"//") {
				i += s[i..].iter().position(|&c| c == b'\n').unwrap_or(s.len() - i);
			} else if s[i..].starts_with(b"/*") {
				i += 2;
				let mut depth = 1;
				while depth > 0 {
					ensure!(i < s.len(), "unterminated comment at byte {start}");
					if s[i..].starts_with(b"*/") {
						depth -= 1;
						i += 2;
					} else if self.lang != Language::C && s[i..].starts_with(b"/*") {
						depth += 1;
						i += 2;
					} else {
						i += 1;
					}
				}
			} else {
				match s[i] {
					b'"' | b'\'' if s[i] == b'"' || self.lang != Language::Swift => {
						i = self.string(i)?;
						continue;
					}
					b'(' => stack.push(b')'),
					b'[' => stack.push(b']'),
					b'{' => stack.push(b'}'),
					c @ (b')' | b']' | b'}') => {
						if stack.is_empty() && close == Some(c) {
							return Ok(i + 1);
						}
						ensure!(stack.pop() == Some(c), "unbalanced delimiter at byte {i}");
					}
					_ => {}
				}
				i += 1;
				continue;
			}
			blank(&mut self.code[start..i], b' ');
			blank(&mut self.masked[start..i], b' ');
		}
		ensure!(stack.is_empty() && close.is_none(), "unclosed delimiter at byte {i}");
		Ok(i)
	}

	fn string(&mut self, at: usize) -> Result<usize> {
		let s = self.source;
		ensure!(
			self.lang != Language::C || at == 0 || s[at - 1] != b'R',
			"unsupported raw string at byte {at}"
		);
		let triple = self.lang != Language::C && s[at..].starts_with(&[s[at]; 3]);
		let width = if triple { 3 } else { 1 };
		let start = at + width;
		let mut i = start;
		while i < s.len() {
			if s[i..].starts_with(&s[at..start]) {
				blank(&mut self.masked[start..i], b'_');
				return Ok(i + width);
			}
			ensure!(triple || s[i] != b'\n', "string runs past line at byte {at}");
			if self.lang == Language::Swift && s[i..].starts_with(b"\\(") {
				i = self.scan(i + 2, Some(b')'))?;
			} else if self.lang == Language::Kotlin && s[i..].starts_with(b"${") {
				i = self.scan(i + 2, Some(b'}'))?;
			} else if s[i] == b'\\' && !(triple && self.lang == Language::Kotlin) {
				i += 2;
			} else {
				i += 1;
			}
		}
		bail!("unterminated string at byte {at}")
	}
}

/// Offsets outside bracketed expressions, including the outermost delimiters.
pub fn top(masked: &str) -> impl Iterator<Item = (usize, u8)> + '_ {
	let mut depth = 0;
	masked.bytes().enumerate().filter(move |&(_, c)| {
		let old = depth;
		depth += delta(c);
		old == 0 || depth == 0
	})
}

fn delta(c: u8) -> i32 {
	match c {
		b'(' | b'[' | b'{' => 1,
		b')' | b']' | b'}' => -1,
		_ => 0,
	}
}

/// The value or expression body, excluding comparisons and overloaded operators.
pub fn assignment(masked: &str) -> Option<usize> {
	static OPERATOR: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\boperator\s*\S*$").unwrap());
	let bytes = masked.as_bytes();
	top(masked).find_map(|(i, c)| {
		(c == b'='
			&& (i == 0 || !b"=!<>+-*/%&|^~?:.".contains(&bytes[i - 1]))
			&& !matches!(bytes.get(i + 1), Some(b'=' | b'>'))
			&& !OPERATOR.is_match(&masked[..i]))
		.then_some(i)
	})
}

/// Normalize multiline signatures, including trailing commas before a closing bracket.
pub fn squash(text: &str) -> String {
	text.split_whitespace()
		.collect::<Vec<_>>()
		.join(" ")
		.replace("( ", "(")
		.replace("[ ", "[")
		.replace(", )", ")")
		.replace(", ]", "]")
		.replace(" )", ")")
		.replace(" ]", "]")
}

/// Remove conditional compilation groups left empty by filtering private declarations.
pub fn finish(lines: Vec<String>) -> String {
	let mut out: Vec<String> = Vec::new();
	for line in lines {
		let directive = line.split_whitespace().next().unwrap_or_default();
		if matches!(directive, "#endif" | "#else" | "#elif" | "#elseif") {
			while out
				.last()
				.is_some_and(|s| matches!(s.split_whitespace().next(), Some("#else" | "#elif" | "#elseif")))
			{
				out.pop();
			}
			if directive == "#endif" && out.last().is_some_and(|s| s.split_whitespace().next() == Some("#if")) {
				out.pop();
				continue;
			}
		}
		out.push(line);
	}
	out.into_iter().map(|s| s + "\n").collect()
}

/// Strip leading attributes, including balanced type and value arguments.
pub fn unannotated(mut s: &str) -> &str {
	s = s.trim_start();
	while let Some(rest) = s.strip_prefix('@') {
		s = rest.trim_start_matches(|c: char| c.is_alphanumeric() || "_.:$".contains(c));
		for (open, close) in [('<', '>'), ('(', ')')] {
			if s.starts_with(open) {
				let mut depth = 0;
				for (i, c) in s.char_indices() {
					if c == open {
						depth += 1;
					} else if c == close {
						depth -= 1;
					}
					if depth == 0 {
						s = &s[i + 1..];
						break;
					}
				}
			}
		}
		s = s.trim_start();
	}
	s
}

/// A generated line and its lexical mask.
pub type Line<'a> = (&'a str, &'a str);

pub fn indent(line: &str) -> usize {
	line.len() - line.trim_start().len()
}

/// Language-specific visibility and signature rules for line-oriented declarations.
pub trait Indented {
	const LANGUAGE: Language;
	fn visible(head: &str, parent: &str) -> bool;
	fn nested(head: &str) -> Option<&'static str>;
	fn signature(lines: &[Line], head: &str, parent: &str, end: &mut usize) -> Option<&'static str>;
}

/// Group declarations by both indentation and delimiter depth.
pub fn indented<T: Indented>(source: &str) -> Result<String> {
	let (code, masked) = mask(source, T::LANGUAGE)?;
	let lines: Vec<_> = code
		.lines()
		.zip(masked.lines())
		.filter(|(c, _)| !c.trim().is_empty())
		.collect();
	let mut out = Vec::new();
	members::<T>(&lines, "file", "", &mut out)?;
	Ok(finish(out))
}

fn members<T: Indented>(lines: &[Line], parent: &str, pad: &str, out: &mut Vec<String>) -> Result<()> {
	static ANNOTATION: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^@[\w.:]+(?:\(.*\))?$").unwrap());
	let mut start = 0;
	let mut i = 0;
	while i < lines.len() {
		let base = indent(lines[i].0);
		let first = i;
		let mut depth = 0;
		loop {
			depth += lines[i].1.bytes().map(delta).sum::<i32>();
			i += 1;
			if i == lines.len() || (depth <= 0 && indent(lines[i].0) <= base) {
				break;
			}
		}
		ensure!(depth == 0, "unbalanced declaration on {}", lines[first].0);
		if i == first + 1 && ANNOTATION.is_match(lines[first].0.trim()) {
			continue;
		}
		member::<T>(&lines[start..i], parent, pad, out)?;
		start = i;
	}
	ensure!(start == lines.len(), "annotation without a declaration");
	Ok(())
}

fn member<T: Indented>(lines: &[Line], parent: &str, pad: &str, out: &mut Vec<String>) -> Result<()> {
	static INFERRED: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^(?:\w+ )*(?:val|var|let) [\w`]+$").unwrap());
	static ALIAS: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^(?:\w+ )*typealias\b").unwrap());
	let code = lines.iter().map(|l| l.0).collect::<Vec<_>>().join("\n");
	let masked = lines.iter().map(|l| l.1).collect::<Vec<_>>().join("\n");
	if masked.trim_start().starts_with('#') {
		out.push(format!("{pad}{}", squash(&code)));
		return Ok(());
	}
	let cut = assignment(&masked);
	let brace = top(&masked)
		.find_map(|(i, c)| (c == b'{').then_some(i))
		.filter(|&i| cut.is_none_or(|n| i < n));
	let head = squash(&masked[..brace.unwrap_or(masked.len())]);
	if head.starts_with("@file:") || !T::visible(&head, parent) {
		return Ok(());
	}
	if let Some(i) = brace
		&& let Some(kind) = T::nested(&head)
	{
		let line = masked[..i].matches('\n').count();
		let body = &lines[line + 1..];
		let start = out.len();
		out.push(format!("{pad}{} {{", squash(&code[..i])));
		let inner = format!("{pad}\t");
		if body.is_empty() {
			let close = masked.rfind('}').filter(|&k| k > i).context("missing closing brace")?;
			if !masked[i + 1..close].trim().is_empty() {
				members::<T>(&[(&code[i + 1..close], &masked[i + 1..close])], kind, &inner, out)?;
			}
		} else {
			ensure!(
				masked[i + 1..].lines().next().unwrap_or_default().trim().is_empty()
					&& body.last().unwrap().1.trim() == "}",
				"unexpected type body: {head}"
			);
			members::<T>(&body[..body.len() - 1], kind, &inner, out)?;
		}
		if out.len() == start + 1 {
			if kind.ends_with("extension") && !head.contains(':') {
				out.pop();
			} else {
				out[start].push('}');
			}
		} else {
			out.push(format!("{pad}}}"));
		}
		return Ok(());
	}
	let mut end = masked.len();
	if let Some(k) = cut
		&& !ALIAS.is_match(unannotated(&head))
		&& !INFERRED.is_match(unannotated(&squash(&masked[..k])))
	{
		end = k;
	}
	if let Some(i) = brace {
		end = i;
	}
	if let Some(suffix) = T::signature(lines, &masked, parent, &mut end) {
		out.push(format!("{pad}{}{suffix}", squash(&code[..end])));
	}
	Ok(())
}
