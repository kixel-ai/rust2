//! The crates a target's sources name, found by walking its module tree from the target's root file
//! through `mod`, `#[path]`, and `include!`, as rustc loads them, so a file only some other
//! package mounts, or none does, never counts toward the wrong package.

use std::{
	collections::{BTreeSet, HashMap, HashSet},
	fs,
	path::{Path, PathBuf},
	rc::Rc,
	str::FromStr,
};

use anyhow::{Context, Result, bail};
use proc_macro2::{Delimiter, Spacing, TokenStream, TokenTree};

/// Keys of serde's attributes whose string value names a path: `#[serde(with = "humantime_serde")]`.
const SERDE_KEYS: [&str; 5] = ["with", "serialize_with", "deserialize_with", "crate", "remote"];

/// Keywords after which `::name` starts an absolute path rather than continuing one.
const PATH_STARTERS: [&str; 21] = [
	"use", "pub", "in", "return", "dyn", "impl", "mut", "const", "static", "let", "as", "match", "if", "while", "for",
	"else", "break", "move", "where", "type", "ref",
];

/// Parsed source files, shared by every target that reaches them.
#[derive(Default)]
pub struct Scanner {
	files: HashMap<PathBuf, Rc<Vec<TokenTree>>>,
}

/// A file to walk and the directory its `mod name;` declarations resolve in.
struct Module {
	file: PathBuf,
	dir: PathBuf,
}

impl Scanner {
	/// The first segment of every path the target rooted at `root` names, from its code, its
	/// attributes, its macros' arguments, and its doc tests.
	pub fn imports(&mut self, root: &Path) -> Result<BTreeSet<String>> {
		let mut imports = BTreeSet::new();
		let mut seen = HashSet::new();
		let dir = root
			.parent()
			.context("a target's root file has a directory")?
			.to_owned();
		let mut queue = vec![Module {
			file: root.to_owned(),
			dir,
		}];
		while let Some(module) = queue.pop() {
			if !seen.insert((module.file.clone(), module.dir.clone())) {
				continue;
			}
			let tokens = self.tokens(&module.file)?;
			names(&tokens, &mut imports);
			let mut walk = Walk {
				module: &module,
				children: Vec::new(),
				docs: String::new(),
				includes: Vec::new(),
			};
			walk.tokens(&tokens, &[])?;
			for snippet in doctests(&walk.docs) {
				// A doc test that does not lex is no Rust rustdoc would run either.
				if let Ok(stream) = TokenStream::from_str(&snippet) {
					let tokens: Vec<TokenTree> = stream.into_iter().collect();
					names(&tokens, &mut imports);
				}
			}
			let Walk { children, includes, .. } = walk;
			queue.extend(children);
			for include in includes {
				queue.push(Module {
					file: include,
					dir: module.dir.clone(),
				});
			}
		}
		Ok(imports)
	}

	fn tokens(&mut self, path: &Path) -> Result<Rc<Vec<TokenTree>>> {
		if let Some(tokens) = self.files.get(path) {
			return Ok(tokens.clone());
		}
		let text = fs::read_to_string(path).with_context(|| format!("reading {}", path.display()))?;
		let text = text.strip_prefix('\u{feff}').unwrap_or(&text);
		// A shebang line is no token; `#![` opens an inner attribute instead.
		let text = match text.strip_prefix("#!") {
			Some(rest) if !rest.trim_start().starts_with('[') => rest.find('\n').map_or("", |end| &rest[end..]),
			_ => text,
		};
		let stream = TokenStream::from_str(text).map_err(|err| anyhow::anyhow!("{}: {err}", path.display()))?;
		let tokens = Rc::new(stream.into_iter().collect::<Vec<_>>());
		self.files.insert(path.to_owned(), tokens.clone());
		Ok(tokens)
	}
}

/// One file's walk for the module files it loads and its doc comments.
struct Walk<'a> {
	module: &'a Module,
	children: Vec<Module>,
	/// Every doc comment, one per line, for its doc tests.
	docs: String,
	includes: Vec<PathBuf>,
}

impl Walk<'_> {
	/// Walk `tokens`, inside the inline modules `inline` names.
	fn tokens(&mut self, tokens: &[TokenTree], inline: &[String]) -> Result<()> {
		// `#[path]` values of the attributes before the next item.
		let mut paths: Vec<String> = Vec::new();
		let mut i = 0;
		while let Some(token) = tokens.get(i) {
			i += 1;
			match token {
				TokenTree::Punct(p) if p.as_char() == '#' => {
					let bang = matches!(tokens.get(i), Some(TokenTree::Punct(p)) if p.as_char() == '!');
					let at = if bang { i + 1 } else { i };
					if let Some(TokenTree::Group(group)) = tokens.get(at)
						&& group.delimiter() == Delimiter::Bracket
					{
						let inner: Vec<TokenTree> = group.stream().into_iter().collect();
						self.attribute(&inner, &mut paths);
						i = at + 1;
						continue;
					}
					paths.clear();
				}
				TokenTree::Ident(ident) if ident == "mod" => {
					let (Some(TokenTree::Ident(name)), next) = (tokens.get(i), tokens.get(i + 1)) else {
						paths.clear();
						continue;
					};
					let name = name.to_string();
					let name = name.strip_prefix("r#").unwrap_or(&name).to_owned();
					match next {
						Some(TokenTree::Punct(p)) if p.as_char() == ';' => {
							self.module(&name, inline, &paths)?;
							i += 2;
						}
						Some(TokenTree::Group(group)) if group.delimiter() == Delimiter::Brace => {
							let inner: Vec<TokenTree> = group.stream().into_iter().collect();
							let mut nested = inline.to_vec();
							nested.push(name);
							self.tokens(&inner, &nested)?;
							i += 2;
						}
						_ => {}
					}
					paths.clear();
				}
				TokenTree::Ident(ident) if ident == "include" => {
					if let (Some(TokenTree::Punct(bang)), Some(TokenTree::Group(group))) =
						(tokens.get(i), tokens.get(i + 1))
						&& bang.as_char() == '!'
					{
						let inner: Vec<TokenTree> = group.stream().into_iter().collect();
						// `include!(concat!(env!("OUT_DIR"), ...))` names a generated file no source holds.
						if let [TokenTree::Literal(literal)] = inner.as_slice()
							&& let Some(path) = string(&literal.to_string())
						{
							let file = self.base().join(path);
							if !file.is_file() {
								bail!(
									"{}: `include!` names {}, which does not exist",
									self.module.file.display(),
									file.display()
								);
							}
							self.includes.push(file);
						}
					}
					paths.clear();
				}
				TokenTree::Ident(ident) if ident == "pub" => {
					if let Some(TokenTree::Group(group)) = tokens.get(i)
						&& group.delimiter() == Delimiter::Parenthesis
					{
						i += 1;
					}
				}
				TokenTree::Group(group) => {
					let inner: Vec<TokenTree> = group.stream().into_iter().collect();
					self.tokens(&inner, inline)?;
					paths.clear();
				}
				_ => paths.clear(),
			}
		}
		Ok(())
	}

	/// An attribute's tokens, inside its brackets: a `#[path]`, possibly under `cfg_attr`, or a doc.
	fn attribute(&mut self, tokens: &[TokenTree], paths: &mut Vec<String>) {
		match tokens {
			[TokenTree::Ident(key), TokenTree::Punct(eq), TokenTree::Literal(literal)]
				if key == "doc" && eq.as_char() == '=' =>
			{
				if let Some(text) = string(&literal.to_string()) {
					self.docs.push_str(&text);
					self.docs.push('\n');
				}
			}
			[TokenTree::Ident(key), TokenTree::Group(group)] if key == "cfg_attr" => {
				let inner: Vec<TokenTree> = group.stream().into_iter().collect();
				paths.extend(path_values(&inner));
			}
			_ => paths.extend(path_values(tokens)),
		}
	}

	/// The directory `include!` and a top-level `#[path]` resolve against: the file's own.
	fn base(&self) -> &Path {
		self.module.file.parent().expect("a source file has a directory")
	}

	/// `mod name;`, inside the inline modules `inline`, with the `#[path]` values before it.
	fn module(&mut self, name: &str, inline: &[String], paths: &[String]) -> Result<()> {
		let mut dir = self.module.dir.clone();
		dir.extend(inline);
		if !paths.is_empty() {
			let base = if inline.is_empty() { self.base().to_owned() } else { dir };
			// Each `cfg_attr` alternative is a file some configuration compiles.
			for path in paths {
				let file = base.join(path);
				if !file.is_file() {
					bail!(
						"{}: `#[path]` of module `{name}` names {}, which does not exist",
						self.module.file.display(),
						file.display()
					);
				}
				// A file `#[path]` loads resolves its own modules beside it, as `mod.rs` does.
				let dir = file.parent().expect("a joined file path has a directory").to_owned();
				self.children.push(Module { file, dir });
			}
			return Ok(());
		}
		let flat = dir.join(format!("{name}.rs"));
		let nested = dir.join(name).join("mod.rs");
		let file = match (flat.is_file(), nested.is_file()) {
			(true, false) => flat,
			(false, true) => nested,
			(true, true) => bail!(
				"{}: module `{name}` is both {} and {}",
				self.module.file.display(),
				flat.display(),
				nested.display()
			),
			(false, false) => bail!(
				"{}: module `{name}` is neither {} nor {}",
				self.module.file.display(),
				flat.display(),
				nested.display()
			),
		};
		self.children.push(Module {
			file,
			dir: dir.join(name),
		});
		Ok(())
	}
}

/// Add the first segment of every path in `tokens` and its groups to `imports`: `name::...`,
/// `::name::...`, `use name;`, `extern crate name`, and serde's path-valued strings.
fn names(tokens: &[TokenTree], imports: &mut BTreeSet<String>) {
	for (i, token) in tokens.iter().enumerate() {
		match token {
			TokenTree::Group(group) => {
				let inner: Vec<TokenTree> = group.stream().into_iter().collect();
				names(&inner, imports);
			}
			TokenTree::Ident(ident) => {
				let name = ident.to_string();
				if is_path_sep(tokens, i + 1) && starts_path(tokens, i) {
					imports.insert(name);
				} else if name == "use" {
					use_tree(tokens.get(i + 1..).unwrap_or_default(), imports);
				} else if name == "extern"
					&& let (Some(TokenTree::Ident(krate)), Some(TokenTree::Ident(dep))) =
						(tokens.get(i + 1), tokens.get(i + 2))
					&& krate == "crate"
				{
					imports.insert(dep.to_string());
				} else if SERDE_KEYS.contains(&name.as_str())
					&& let (Some(TokenTree::Punct(eq)), Some(TokenTree::Literal(literal))) =
						(tokens.get(i + 1), tokens.get(i + 2))
					&& eq.as_char() == '='
					&& let Some(path) = string(&literal.to_string())
				{
					let first = path.trim_start_matches("::").split("::").next().unwrap_or_default();
					if !first.is_empty() && first.chars().all(|c| c == '_' || c.is_alphanumeric()) {
						imports.insert(first.to_owned());
					}
				}
			}
			_ => {}
		}
	}
}

/// The names a `use` declaration's tree starts with: `use name;`, `use name as other;`, and each
/// branch of `use {a, b::c};`. Paths with `::` are left to [`names`].
fn use_tree(tokens: &[TokenTree], imports: &mut BTreeSet<String>) {
	let tokens = match tokens {
		[TokenTree::Punct(a), TokenTree::Punct(b), rest @ ..] if a.as_char() == ':' && b.as_char() == ':' => rest,
		_ => tokens,
	};
	match tokens {
		[TokenTree::Ident(name), TokenTree::Punct(end), ..] if matches!(end.as_char(), ';' | ',') => {
			imports.insert(name.to_string());
		}
		[TokenTree::Ident(name), TokenTree::Ident(alias), ..] if alias == "as" => {
			imports.insert(name.to_string());
		}
		[TokenTree::Ident(name)] => {
			imports.insert(name.to_string());
		}
		[TokenTree::Group(group), ..] if group.delimiter() == Delimiter::Brace => {
			let inner: Vec<TokenTree> = group.stream().into_iter().collect();
			for branch in inner.split(|t| matches!(t, TokenTree::Punct(p) if p.as_char() == ',')) {
				use_tree(branch, imports);
			}
		}
		_ => {}
	}
}

/// Whether `tokens[i..]` opens with `::`.
fn is_path_sep(tokens: &[TokenTree], i: usize) -> bool {
	matches!(
		(tokens.get(i), tokens.get(i + 1)),
		(Some(TokenTree::Punct(a)), Some(TokenTree::Punct(b)))
			if a.as_char() == ':' && a.spacing() == Spacing::Joint && b.as_char() == ':'
	)
}

/// Whether the identifier at `i` is a path's first segment, not one after `a::` or `T>::`.
fn starts_path(tokens: &[TokenTree], i: usize) -> bool {
	if i < 2 || !is_path_sep(tokens, i - 2) {
		return true;
	}
	match i.checked_sub(3).and_then(|before| tokens.get(before)) {
		None => true,
		Some(TokenTree::Ident(ident)) => PATH_STARTERS.iter().any(|keyword| ident == keyword),
		Some(TokenTree::Punct(p)) => p.as_char() != '>',
		Some(TokenTree::Group(_) | TokenTree::Literal(_)) => false,
	}
}

/// Every `path = "..."` value at the top level of an attribute's tokens.
fn path_values(tokens: &[TokenTree]) -> Vec<String> {
	tokens
		.windows(3)
		.filter_map(|window| match window {
			[TokenTree::Ident(key), TokenTree::Punct(eq), TokenTree::Literal(literal)]
				if key == "path" && eq.as_char() == '=' =>
			{
				string(&literal.to_string())
			}
			_ => None,
		})
		.collect()
}

/// The value of a string literal as source spells it, plain or raw; `None` for any other literal.
fn string(literal: &str) -> Option<String> {
	if let Some(raw) = literal.strip_prefix('r') {
		let hashes = raw.len() - raw.trim_start_matches('#').len();
		let body = raw.get(hashes..raw.len().checked_sub(hashes)?)?;
		return Some(body.strip_prefix('"')?.strip_suffix('"')?.to_owned());
	}
	let body = literal.strip_prefix('"')?.strip_suffix('"')?;
	let mut out = String::with_capacity(body.len());
	let mut chars = body.chars().peekable();
	while let Some(c) = chars.next() {
		if c != '\\' {
			out.push(c);
			continue;
		}
		match chars.next()? {
			'n' => out.push('\n'),
			'r' => out.push('\r'),
			't' => out.push('\t'),
			'0' => out.push('\0'),
			'\\' => out.push('\\'),
			'\'' => out.push('\''),
			'"' => out.push('"'),
			'x' => {
				let hex: String = chars.by_ref().take(2).collect();
				out.push(char::from(u8::from_str_radix(&hex, 16).ok()?));
			}
			'u' => {
				let hex: String = chars.by_ref().take_while(|&c| c != '}').collect();
				out.push(char::from_u32(u32::from_str_radix(hex.strip_prefix('{')?, 16).ok()?)?);
			}
			// A line continuation skips the newline and the next line's leading whitespace.
			'\n' => while chars.next_if(|c| c.is_whitespace()).is_some() {},
			_ => return None,
		}
	}
	Some(out)
}

/// The Rust code blocks of a file's doc comments, as rustdoc runs them, hidden `# ` lines included.
fn doctests(docs: &str) -> Vec<String> {
	let mut out = Vec::new();
	// The open fence, and the code so far if the block is Rust.
	let mut open: Option<(&str, Option<String>)> = None;
	for line in docs.lines() {
		let trimmed = line.trim_start();
		let fence = ["```", "~~~"].into_iter().find(|fence| trimmed.starts_with(fence));
		match (&mut open, fence) {
			(None, Some(fence)) => {
				let info = trimmed.trim_start_matches(&fence[..1]);
				open = Some((fence, is_rust(info).then(String::new)));
			}
			(Some((current, code)), Some(fence)) if fence == *current => {
				out.extend(code.take());
				open = None;
			}
			(Some((_, Some(code))), _) => {
				let line = match trimmed.strip_prefix('#') {
					Some(rest) if rest.is_empty() || rest.starts_with(' ') => rest.strip_prefix(' ').unwrap_or(rest),
					_ => line,
				};
				code.push_str(line);
				code.push('\n');
			}
			_ => {}
		}
	}
	out
}

/// Whether a code fence's info string marks a block rustdoc compiles as Rust.
fn is_rust(info: &str) -> bool {
	info.split(|c: char| c == ',' || c.is_whitespace())
		.filter(|word| !word.is_empty())
		.all(|word| {
			matches!(
				word,
				"rust" | "ignore" | "should_panic" | "no_run" | "compile_fail" | "test_harness" | "standalone_crate"
			) || word.starts_with("edition")
				|| word.starts_with("ignore-")
				|| word.starts_with('{')
		})
}

#[cfg(test)]
mod test;
