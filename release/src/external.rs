//! The workspace's own API checker, `[workspace.metadata.release] check`, for what rustdoc
//! cannot see: bindings, FFI, or a CLI.
//!
//! It runs once from the workspace root and exits `0` whenever it finished its analysis,
//! breaks found included, printing `[{"package", "bump", "breaks", "additions"}]` on stdout. Any other
//! exit, or output that is not that JSON, fails the plan.

use std::collections::BTreeMap;
use std::path::Path;
use std::process::{Command, Stdio};

use anyhow::{Context, Result, bail, ensure};
use serde::Deserialize;

/// How far one package's non-Rust API moved, in SemVer's terms.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Bump {
	None,
	Patch,
	/// A compatible addition.
	Minor,
	/// An incompatible change.
	Major,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Finding {
	pub package: String,
	pub bump: Bump,
	/// What broke, for release notes and `MIGRATE.md`.
	#[serde(default)]
	pub breaks: Vec<String>,
	/// What a `minor` added, for release notes.
	#[serde(default)]
	pub additions: Vec<String>,
}

/// Run `command` in `root`, building into `target_dir`, and read each package's finding.
pub fn run(command: &[String], root: &Path, target_dir: &Path) -> Result<BTreeMap<String, Finding>> {
	let (program, args) = command.split_first().context("check names no program")?;
	let mut check = Command::new(program);
	if std::env::var_os("CARGO_TARGET_DIR").is_none() {
		// A scratch checkout, as `plan --candidate` plans in, builds warm too.
		check.env("CARGO_TARGET_DIR", target_dir);
	}
	let output = check
		.args(args)
		.current_dir(root)
		.stdin(Stdio::null())
		.stderr(Stdio::inherit())
		.output()
		.with_context(|| format!("running the check command {command:?}"))?;
	ensure!(
		output.status.success(),
		"the check command {command:?} failed ({}); it must exit 0 and report breaks as JSON",
		output.status
	);
	parse(&output.stdout).with_context(|| format!("reading the check command {command:?}'s output"))
}

fn parse(stdout: &[u8]) -> Result<BTreeMap<String, Finding>> {
	let findings: Vec<Finding> = serde_json::from_slice(stdout)?;
	let mut out = BTreeMap::new();
	for finding in findings {
		if out.contains_key(&finding.package) {
			bail!("it names {} twice", finding.package);
		}
		if finding.bump != Bump::Major && !finding.breaks.is_empty() {
			bail!("it lists breaks for {} without a major bump", finding.package);
		}
		if finding.bump != Bump::Minor && !finding.additions.is_empty() {
			bail!("it lists additions for {} without a minor bump", finding.package);
		}
		out.insert(finding.package.clone(), finding);
	}
	Ok(out)
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn reads_findings_and_refuses_malformed_ones() {
		let ok = parse(br#"[{"package": "a", "bump": "major", "breaks": ["removed moq_session_close"]}, {"package": "b", "bump": "none"}]"#).unwrap();
		assert_eq!(ok["a"].bump, Bump::Major);
		assert_eq!(ok["b"].breaks, Vec::<String>::new());
		let refused = |s: &[u8]| format!("{:#}", parse(s).unwrap_err());
		assert!(refused(b"## API diff\n- removed").contains("expected value"));
		assert!(refused(br#"[{"package": "a", "bump": "huge"}]"#).contains("unknown variant"));
		assert!(refused(br#"[{"package": "a", "bump": "none", "extra": 1}]"#).contains("unknown field"));
		assert!(refused(br#"[{"package": "a", "bump": "none"}, {"package": "a", "bump": "major"}]"#).contains("twice"));
		assert!(refused(br#"[{"package": "a", "bump": "patch", "breaks": ["x"]}]"#).contains("without a major"));
		assert!(refused(br#"[{"package": "a", "bump": "major", "additions": ["x"]}]"#).contains("without a minor"));
		let minor = parse(br#"[{"package": "a", "bump": "minor", "additions": ["added moq_session_open"]}]"#).unwrap();
		assert_eq!(minor["a"].additions, ["added moq_session_open"]);
	}
}
