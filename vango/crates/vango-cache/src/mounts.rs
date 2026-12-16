//! Canonical paths for incremental compiles. The host tree remains visible for environment values,
//! tools and absolute symlinks. This is a change of spelling, not a sandbox.

use std::{
	io,
	path::{Path, PathBuf},
	process::Command,
};

use crate::{Child, Trace};

#[cfg(target_os = "linux")]
mod linux;

/// A prepared Linux user and mount namespace and its guest-to-host path table.
#[derive(Clone)]
pub struct Mounts {
	cwd: PathBuf,
	paths: Vec<(&'static str, PathBuf)>,
	#[cfg(target_os = "linux")]
	plan: std::sync::Arc<linux::Plan>,
}

impl Mounts {
	/// Prepare the incremental layout. Spawn always enters the complete namespace.
	pub fn incremental(workspace: &Path, output: &Path, incremental: &Path, target: Option<&Path>) -> io::Result<Self> {
		let mut paths = vec![
			("/vango/out", output.to_owned()),
			("/vango/inc", incremental.to_owned()),
		];
		if let Some(target) = target {
			paths.push(("/vango/target", target.to_owned()));
		}
		Self::prepare(workspace, paths)
	}

	/// Mount the whole DAG layout so deps, native libraries and incremental objects stay siblings.
	pub fn build(workspace: &Path, target: &Path) -> io::Result<Self> {
		let mounts = Self::prepare(workspace, vec![("/vango/target", target.to_owned())])?;
		mounts.probe()?;
		Ok(mounts)
	}

	/// Test the complete namespace in a disposable child.
	pub fn probe(&self) -> io::Result<()> {
		#[cfg(target_os = "linux")]
		return self.plan.probe();
		#[cfg(not(target_os = "linux"))]
		Err(io::ErrorKind::Unsupported.into())
	}

	#[cfg(target_os = "linux")]
	fn prepare(workspace: &Path, mut paths: Vec<(&'static str, PathBuf)>) -> io::Result<Self> {
		// A nested Cargo workspace may use ../ to include a sibling in the checkout. Mount the
		// whole checkout, including when .git is a worktree's file. Archives need no Git metadata.
		let checkout = workspace
			.ancestors()
			.find(|dir| dir.join(".git").exists())
			.unwrap_or(workspace);
		let mut cwd = PathBuf::from("/vango/ws");
		cwd.extend(workspace.strip_prefix(checkout).expect("ancestor").components());
		paths.push(("/vango/ws", checkout.to_owned()));
		let plan = linux::Plan::new(&paths, &cwd)?;
		Ok(Self {
			cwd,
			paths,
			plan: plan.into(),
		})
	}

	/// Canonical mounts are unavailable on this platform.
	#[cfg(not(target_os = "linux"))]
	fn prepare(_: &Path, _: Vec<(&'static str, PathBuf)>) -> io::Result<Self> {
		Err(io::ErrorKind::Unsupported.into())
	}

	/// The prepared working directory is already a guest path.
	#[cfg(target_os = "linux")]
	pub(crate) fn configure_cwd(&self, command: &mut Command) -> io::Result<()> {
		self.plan.configure(command, &self.cwd)
	}

	/// Start the command in the workspace, installing the read tracer after the mounts if requested.
	#[cfg(target_os = "linux")]
	pub fn spawn(&self, mut command: Command, traced: bool) -> io::Result<(Child, Option<Trace>)> {
		self.configure_cwd(&mut command)?;
		if traced {
			let (child, trace) = Trace::spawn_in(command, Some(self.clone()))?;
			Ok((child, Some(trace)))
		} else {
			Ok((command.spawn()?.into(), None))
		}
	}

	/// Canonical mounts are unavailable on this platform.
	#[cfg(not(target_os = "linux"))]
	pub fn spawn(&self, _: Command, _: bool) -> io::Result<(Child, Option<Trace>)> {
		Err(io::ErrorKind::Unsupported.into())
	}

	/// Map a generated host path, preferring the target over its enclosing checkout.
	pub fn guest(&self, path: &Path) -> PathBuf {
		for (guest, host) in &self.paths {
			if let Ok(rest) = path.strip_prefix(host) {
				let mut mapped = PathBuf::from(guest);
				mapped.extend(rest.components());
				return mapped;
			}
		}
		path.to_owned()
	}

	#[cfg(target_os = "linux")]
	pub(crate) fn configure(&self, command: &mut Command, package: &Path) -> io::Result<()> {
		self.plan.configure(command, &self.guest(package))
	}

	#[cfg(not(target_os = "linux"))]
	pub(crate) fn configure(&self, _: &mut Command, _: &Path) -> io::Result<()> {
		Err(io::ErrorKind::Unsupported.into())
	}

	/// Translate a compiler path before the caller opens it or records an input.
	pub fn host(&self, path: PathBuf) -> PathBuf {
		for (guest, host) in &self.paths {
			if let Ok(rest) = path.strip_prefix(guest) {
				return if rest.as_os_str().is_empty() {
					host.clone()
				} else {
					host.join(rest)
				};
			}
		}
		path
	}

	/// Working directory of the mounted compiler, for source remapping.
	pub fn cwd(&self) -> &Path {
		&self.cwd
	}

	/// The guest roots and their host spellings, for diagnostics and dep-info.
	pub fn paths(&self) -> &[(&'static str, PathBuf)] {
		&self.paths
	}

	/// Translate a diagnostic or dep-info line, preserving JSON and makefile escaping.
	pub fn rewrite(&self, line: &[u8], output: &mut Vec<u8>, dep: bool) {
		let json = !dep && line.starts_with(b"{");
		let mut i = 0;
		while i < line.len() {
			if line[i..].starts_with(b"/vango/")
				&& (i == 0 || !path_byte(line[i - 1]))
				&& let Some((guest, host)) = self.paths().iter().find(|(guest, _)| {
					line[i..].starts_with(guest.as_bytes()) && line.get(i + guest.len()).is_none_or(|&c| !name_byte(c))
				}) {
				if json {
					let escaped = serde_json::to_string(&host.to_string_lossy()).expect("a string serializes");
					output.extend_from_slice(&escaped.as_bytes()[1..escaped.len() - 1]);
				} else if dep {
					output.extend_from_slice(host.to_string_lossy().replace(' ', "\\ ").as_bytes());
				} else {
					output.extend_from_slice(host.as_os_str().as_encoded_bytes());
				}
				i += guest.len();
			} else {
				output.push(line[i]);
				i += 1;
			}
		}
	}
}

fn name_byte(byte: u8) -> bool {
	byte.is_ascii_alphanumeric() || matches!(byte, b'_' | b'-' | b'.' | b'+' | b'@' | b'~') || byte >= 0x80
}

/// A byte inside a path, so a root match must not start after it.
fn path_byte(byte: u8) -> bool {
	name_byte(byte) || matches!(byte, b'/' | b'\\')
}
