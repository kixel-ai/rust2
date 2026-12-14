//! Run tools from the workspace whose configuration and toolchain they need.

use std::path::Path;
use std::process::Command;

use anyhow::{Context, Result, ensure};

/// The nearest rustup file wins, including a legacy single-line channel.
pub fn channel(dir: &Path, mut read: impl FnMut(&Path) -> Result<Option<String>>) -> Result<Option<String>> {
	for parent in dir.ancestors() {
		for file in ["rust-toolchain", "rust-toolchain.toml"] {
			let path = parent.join(file);
			let Some(text) = read(&path)? else { continue };
			return match text.parse::<toml::Table>() {
				Ok(table) => Ok(table
					.get("toolchain")
					.and_then(|t| t.get("channel")?.as_str())
					.map(str::to_string)),
				Err(_) if file == "rust-toolchain" && !text.trim().is_empty() && !text.trim().contains('\n') => {
					Ok(Some(text.trim().to_string()))
				}
				Err(e) => Err(e).with_context(|| format!("parsing {}", path.display())),
			};
		}
	}
	Ok(None)
}

/// Read a toolchain file from disk, distinguishing absence from a read failure.
pub fn read(path: &Path) -> Result<Option<String>> {
	match std::fs::read_to_string(path) {
		Ok(text) => Ok(Some(text)),
		Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
		Err(e) => Err(e).with_context(|| format!("reading {}", path.display())),
	}
}

/// A rustup proxy exports its selected toolchain, often qualified by a host triple.
/// Without rustup (e.g. in a dev shell), compare against the caller's directory pin.
fn switch(dir: &Path) -> Result<bool> {
	let Some(target) = channel(dir, read)? else {
		return Ok(false);
	};
	if let Ok(active) = std::env::var("RUSTUP_TOOLCHAIN") {
		let Some(host) = active.strip_prefix(&target).and_then(|s| s.strip_prefix('-')) else {
			return Ok(active != target);
		};
		// A custom toolchain such as nightly-local can share the channel prefix.
		// Ask the caller's compiler for complete triples once per invocation.
		if !host.contains('-') {
			return Ok(true);
		}
		static TARGETS: std::sync::OnceLock<String> = std::sync::OnceLock::new();
		let targets = match TARGETS.get() {
			Some(targets) => targets,
			None => {
				let output = Command::new(std::env::var_os("RUSTC").unwrap_or_else(|| "rustc".into()))
					.args(["--print", "target-list"])
					.output()
					.context("running rustc --print target-list")?;
				ensure!(output.status.success(), "rustc --print target-list failed");
				let targets = String::from_utf8(output.stdout)?;
				TARGETS.get_or_init(|| targets)
			}
		};
		return Ok(!targets.lines().any(|triple| triple == host));
	}
	Ok(channel(&std::env::current_dir()?, read)?.as_ref() != Some(&target))
}

/// Cargo run supplies an absolute Cargo path that bypasses rustup's directory selection.
pub fn cargo(dir: &Path) -> Result<Command> {
	command(dir, "cargo")
}

/// Run a workspace tool or hook without forcing a different caller toolchain on its children.
pub fn command(dir: &Path, program: &str) -> Result<Command> {
	let switching = switch(dir)?;
	let path = match program {
		"cargo" if !switching => std::env::var_os("CARGO"),
		// Cargo honors an explicit compiler across channels, so its identity probe must too.
		"rustc" => std::env::var_os("RUSTC"),
		_ => None,
	};
	let mut command = Command::new(path.unwrap_or_else(|| program.into()));
	if switching {
		command.env_remove("CARGO").env_remove("RUSTUP_TOOLCHAIN");
	}
	command.current_dir(dir);
	Ok(command)
}
