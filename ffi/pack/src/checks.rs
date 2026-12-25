//! The checks `bindings.yml` runs on a release's version, API and packages, whatever their target.

use std::process::Command;

use anyhow::{Context, Result, ensure};

pub mod changes;
pub mod facts;
pub mod pin;
pub mod previous;
pub mod same;
pub mod sizes;

/// A tool's standard output, or its standard error as the failure.
fn output(command: &mut Command) -> Result<Vec<u8>> {
	let program = command.get_program().to_string_lossy().into_owned();
	let output = command.output().with_context(|| format!("running {program}"))?;
	ensure!(
		output.status.success(),
		"{program} failed with {}: {}",
		output.status,
		String::from_utf8_lossy(&output.stderr).trim()
	);
	Ok(output.stdout)
}
