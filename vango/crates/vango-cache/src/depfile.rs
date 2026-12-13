//! Input lists written by rustc, C compilers, and linkers.

/// Who wrote a Makefile-style depfile, which decides how its paths are escaped.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Escaping {
	/// rustc's dep-info escapes only spaces, so a Windows path's backslashes, including a verbatim
	/// `\\?\` prefix, stay literal.
	Rustc,
	/// GCC, Clang, lld, GNU ld, and mold escape `\ `, `\#`, `\:`, and `\\`, double `$`, and continue
	/// long lines with a trailing `\`.
	Make,
}

/// A depfile the parser cannot read.
#[derive(Debug, thiserror::Error)]
pub enum DepfileError {
	#[error("malformed depfile line `{0}`")]
	Malformed(String),
	#[error("unterminated dependency_info record")]
	Unterminated,
	#[error("dependency_info path is not UTF-8")]
	NotUtf8,
}

/// The inputs a depfile names.
#[derive(Debug, Default, Eq, PartialEq)]
pub struct Depfile {
	/// Every prerequisite of every rule, first spelling first.
	pub inputs: Vec<String>,
	/// The variables rustc's `# env-dep:` comments name.
	pub env: Vec<String>,
}

impl Depfile {
	/// Parse a Makefile-style depfile, as rustc's dep-info, a C compiler's `-MD`, and a linker's
	/// `--dependency-file` write.
	pub fn parse(text: &str, escaping: Escaping) -> Result<Self, DepfileError> {
		let mut depfile = Self::default();
		let mut seen = std::collections::HashSet::new();
		let joined;
		let text = match escaping {
			Escaping::Rustc => text,
			Escaping::Make => {
				joined = text.replace("\\\r\n", " ").replace("\\\n", " ");
				&joined
			}
		};
		for line in text.lines() {
			if let Some(comment) = line.strip_prefix('#') {
				if let Some(var) = comment.trim_start().strip_prefix("env-dep:") {
					let name = var.split_once('=').map_or(var, |(name, _)| name);
					if !depfile.env.iter().any(|seen| seen == name) {
						depfile.env.push(name.to_owned());
					}
				}
				continue;
			}
			if line.trim().is_empty() {
				continue;
			}
			let prerequisites = split_rule(line, escaping).ok_or_else(|| DepfileError::Malformed(line.to_owned()))?;
			for input in words(prerequisites, escaping) {
				if seen.insert(input.clone()) {
					depfile.inputs.push(input);
				}
			}
		}
		Ok(depfile)
	}

	/// The input files in Apple ld64's `-dependency_info` file: opcode bytes, each followed by a
	/// NUL-terminated path. A path the linker looked for and missed (`0x11`) is not an input.
	pub fn ld64(bytes: &[u8]) -> Result<Self, DepfileError> {
		const INPUT: u8 = 0x10;
		let mut depfile = Self::default();
		let mut rest = bytes;
		while let [opcode, tail @ ..] = rest {
			let end = tail.iter().position(|&b| b == 0).ok_or(DepfileError::Unterminated)?;
			if *opcode == INPUT {
				let path = std::str::from_utf8(&tail[..end]).map_err(|_| DepfileError::NotUtf8)?;
				if !depfile.inputs.iter().any(|seen| seen == path) {
					depfile.inputs.push(path.to_owned());
				}
			}
			rest = &tail[end + 1..];
		}
		Ok(depfile)
	}
}

/// The prerequisites after a rule's first unescaped `:` followed by whitespace or the line's end; a
/// Windows drive's colon has no space after it. rustc never escapes a colon, so there a backslash before
/// the separator ends a directory path.
fn split_rule(line: &str, escaping: Escaping) -> Option<&str> {
	let bytes = line.as_bytes();
	(0..bytes.len()).find_map(|i| {
		let separator = bytes[i] == b':'
			&& (escaping == Escaping::Rustc || i == 0 || bytes[i - 1] != b'\\')
			&& bytes.get(i + 1).is_none_or(|next| next.is_ascii_whitespace());
		separator.then(|| &line[i + 1..])
	})
}

/// Split prerequisites on unescaped whitespace, undoing the escapes `escaping` names.
fn words(text: &str, escaping: Escaping) -> Vec<String> {
	let mut words = Vec::new();
	let mut word = String::new();
	let mut chars = text.chars().peekable();
	while let Some(c) = chars.next() {
		let escaped = |next: &char| match escaping {
			Escaping::Rustc => *next == ' ',
			Escaping::Make => matches!(next, ' ' | '#' | ':' | '\\'),
		};
		match c {
			'\\' if chars.peek().is_some_and(escaped) => {
				word.push(chars.next().expect("peeked"));
			}
			'$' if escaping == Escaping::Make && chars.peek() == Some(&'$') => {
				chars.next();
				word.push('$');
			}
			// rustc separates with single spaces and leaves any other whitespace in a path as is.
			c if c == ' ' || (escaping == Escaping::Make && c.is_whitespace()) => {
				if !word.is_empty() {
					words.push(std::mem::take(&mut word));
				}
			}
			c => word.push(c),
		}
	}
	if !word.is_empty() {
		words.push(word);
	}
	words
}

#[cfg(test)]
mod test;
