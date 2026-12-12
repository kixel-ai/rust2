//! Input lists written by rustc and linkers.

/// What a Makefile-style depfile, as rustc's dep-info and lld's `--dependency-file` write, names.
#[derive(Debug, Default, Eq, PartialEq)]
pub struct Make {
	/// Every prerequisite of every rule, first spelling first.
	pub inputs: Vec<String>,
	/// The variables rustc's `# env-dep:` comments name.
	pub env: Vec<String>,
}

impl Make {
	pub fn parse(text: &str) -> Self {
		let mut make = Self::default();
		let joined = text.replace("\\\r\n", " ").replace("\\\n", " ");
		for line in joined.lines() {
			if let Some(comment) = line.strip_prefix('#') {
				if let Some(var) = comment.trim_start().strip_prefix("env-dep:") {
					let name = var.split_once('=').map_or(var, |(name, _)| name);
					if !make.env.iter().any(|seen| seen == name) {
						make.env.push(name.to_owned());
					}
				}
				continue;
			}
			// The first unescaped ": " ends the targets; a Windows drive's colon has no space after it.
			let Some(prerequisites) = split_rule(line) else {
				continue;
			};
			for input in words(prerequisites) {
				if !make.inputs.contains(&input) {
					make.inputs.push(input);
				}
			}
		}
		make
	}
}

fn split_rule(line: &str) -> Option<&str> {
	let bytes = line.as_bytes();
	(0..bytes.len()).find_map(|i| {
		let separator = bytes[i] == b':'
			&& (i == 0 || bytes[i - 1] != b'\\')
			&& bytes.get(i + 1).is_none_or(|next| next.is_ascii_whitespace());
		separator.then(|| &line[i + 1..])
	})
}

/// Split prerequisites on unescaped whitespace, undoing `\ `, `\#`, `\:`, and `$$`.
fn words(text: &str) -> Vec<String> {
	let mut words = Vec::new();
	let mut word = String::new();
	let mut chars = text.chars().peekable();
	while let Some(c) = chars.next() {
		match c {
			'\\' if chars.peek().is_some_and(|next| matches!(next, ' ' | '#' | ':' | '\\')) => {
				word.push(chars.next().expect("peeked"));
			}
			'$' if chars.peek() == Some(&'$') => {
				chars.next();
				word.push('$');
			}
			c if c.is_whitespace() => {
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

/// The input files in Apple ld64's `-dependency_info` file: opcode bytes, each followed by a NUL-terminated
/// path. A path the linker looked for and missed (`0x11`) is not an input.
pub fn dependency_info(bytes: &[u8]) -> Result<Vec<String>, &'static str> {
	const INPUT: u8 = 0x10;
	let mut inputs = Vec::new();
	let mut rest = bytes;
	while let [opcode, tail @ ..] = rest {
		let end = tail
			.iter()
			.position(|&b| b == 0)
			.ok_or("unterminated dependency_info record")?;
		if *opcode == INPUT {
			let path = std::str::from_utf8(&tail[..end]).map_err(|_| "dependency_info path is not UTF-8")?;
			if !inputs.iter().any(|seen| seen == path) {
				inputs.push(path.to_owned());
			}
		}
		rest = &tail[end + 1..];
	}
	Ok(inputs)
}

#[cfg(test)]
mod test;
