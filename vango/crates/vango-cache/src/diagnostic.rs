use std::io::BufRead;

use serde::Deserialize;

use crate::Result;

/// The caller's policy applied after compilation to raw rustc JSON lines.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum DiagnosticPolicy {
	Warn,
	DenyWarnings,
}

/// The outcome of evaluating the original diagnostic stream.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum DiagnosticOutcome {
	Accepted,
	DeniedWarnings,
}

impl DiagnosticPolicy {
	/// Evaluate a raw rustc JSON stream without rewriting its bytes. Lines that are not JSON objects, such
	/// as a proc macro's own stderr output, pass through as Cargo treats them.
	pub fn evaluate(self, reader: impl BufRead) -> Result<DiagnosticOutcome> {
		#[derive(Deserialize)]
		struct Message<'a> {
			#[serde(rename = "$message_type")]
			kind: Option<&'a str>,
			level: Option<&'a str>,
		}

		let mut warning = false;
		for line in reader.lines() {
			let line = line?;
			if !line.trim_start().starts_with('{') {
				continue;
			}
			let message: Message = serde_json::from_str(&line)?;
			warning |= matches!(message.kind, None | Some("diagnostic")) && message.level == Some("warning");
		}
		Ok(if warning && self == Self::DenyWarnings {
			DiagnosticOutcome::DeniedWarnings
		} else {
			DiagnosticOutcome::Accepted
		})
	}
}
