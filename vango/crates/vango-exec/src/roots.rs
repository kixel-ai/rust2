//! Machine-specific path prefixes rewritten to stable tokens, so keys and stored text match across worktrees.

use std::path::Path;

/// A token marks itself with bytes no path or diagnostic contains, so expanding never touches other text.
const MARK: u8 = 0x01;

/// One root's spellings, each with its own token: raw, JSON-escaped (which differs only for a path with
/// `\` or `"`), and dep-info-escaped (which differs only for a path with a space, as rustc writes `\ `).
/// The canonical path's spellings follow under the same tokens, since a traced path resolved through
/// `/proc` names the root with its symlinks resolved; expanding writes the raw spelling.
struct Root {
	/// The raw spelling's length, which orders nested roots.
	len: usize,
	spellings: Vec<(Vec<u8>, Vec<u8>)>,
}

/// The prefixes one invocation rewrites, longest first so a nested root wins over its parent.
pub struct Roots {
	roots: Vec<Root>,
}

/// Text that already holds a token, which a round trip could not restore.
#[derive(Debug)]
pub struct Collision;

impl Roots {
	/// Name each root once. A root that is missing or not UTF-8 rewrites nothing.
	pub fn new<'a>(roots: impl IntoIterator<Item = (&'static str, Option<&'a Path>)>) -> Self {
		let mut roots: Vec<Root> = roots
			.into_iter()
			.filter_map(|(name, path)| {
				let path = path?;
				let raw = path.to_str()?.trim_end_matches(['/', '\\']);
				if raw.is_empty() {
					return None;
				}
				let token = |kind: &str| [&[MARK], name.as_bytes(), kind.as_bytes(), &[MARK]].concat();
				// Every root has every token, so another invocation's spelling always expands. Equal spellings
				// normalize to the first.
				let spell = |text: &str| {
					let json = serde_json::to_string(text).expect("a string serializes");
					[
						(text.as_bytes().to_vec(), token("")),
						(json.as_bytes()[1..json.len() - 1].to_vec(), token("/json")),
						(text.replace(' ', "\\ ").into_bytes(), token("/dep")),
					]
				};
				let mut spellings = spell(raw).to_vec();
				if let Some(canonical) = path
					.canonicalize()
					.ok()
					.and_then(|path| path.to_str().map(str::to_owned))
					&& canonical != raw
				{
					spellings.extend(spell(&canonical));
				}
				Some(Root {
					len: raw.len(),
					spellings,
				})
			})
			.collect();
		roots.sort_by_key(|root| std::cmp::Reverse(root.len));
		Self { roots }
	}

	/// Replace each root at a path boundary with its token.
	pub fn normalize(&self, text: &[u8]) -> Result<Vec<u8>, Collision> {
		if text.contains(&MARK) {
			return Err(Collision);
		}
		let mut out = Vec::with_capacity(text.len());
		let mut i = 0;
		'scan: while i < text.len() {
			if i == 0 || !path_byte(text[i - 1]) {
				for root in &self.roots {
					for (spelling, token) in &root.spellings {
						let end = i + spelling.len();
						if text[i..].starts_with(spelling) && text.get(end).is_none_or(|&next| !name_byte(next)) {
							out.extend_from_slice(token);
							i = end;
							continue 'scan;
						}
					}
				}
			}
			out.push(text[i]);
			i += 1;
		}
		Ok(out)
	}

	/// A UTF-8 string's normalized form.
	pub fn normalize_str(&self, text: &str) -> Result<String, Collision> {
		Ok(String::from_utf8(self.normalize(text.as_bytes())?).expect("tokens are UTF-8"))
	}

	/// Replace each token with this invocation's spelling of its root. A token for a root this
	/// invocation lacks stays, which `Self::resolves` lets a caller refuse first.
	pub fn expand(&self, text: &[u8]) -> Vec<u8> {
		let mut out = Vec::with_capacity(text.len());
		let mut i = 0;
		'scan: while i < text.len() {
			if text[i] == MARK {
				for root in &self.roots {
					for (spelling, token) in &root.spellings {
						if text[i..].starts_with(token) {
							out.extend_from_slice(spelling);
							i += token.len();
							continue 'scan;
						}
					}
				}
			}
			out.push(text[i]);
			i += 1;
		}
		out
	}

	/// Whether every token in the text names a root this invocation has.
	pub fn resolves(&self, text: &[u8]) -> bool {
		!self.expand(text).contains(&MARK)
	}
}

/// A byte that continues a path component, so a root match must not end before it.
pub fn name_byte(byte: u8) -> bool {
	byte.is_ascii_alphanumeric() || matches!(byte, b'_' | b'-' | b'.' | b'+' | b'@' | b'~') || byte >= 0x80
}

/// A byte inside a path, so a root match must not start after it.
pub fn path_byte(byte: u8) -> bool {
	name_byte(byte) || matches!(byte, b'/' | b'\\')
}

#[cfg(test)]
mod test;
