//! Canonical paths for incremental compiles. The host tree remains visible for environment values,
//! tools and absolute symlinks. This is a change of spelling, not a sandbox.

use std::{
	io,
	path::{Path, PathBuf},
	process::{Child, Command},
};

use crate::Trace;

#[cfg(target_os = "linux")]
mod linux;

/// A probed Linux user and mount namespace and its guest-to-host path table.
#[derive(Clone)]
pub struct Mounts {
	cwd: PathBuf,
	paths: Vec<(&'static str, PathBuf)>,
	#[cfg(target_os = "linux")]
	plan: std::sync::Arc<linux::Plan>,
}

impl Mounts {
	/// Prepare and test the complete namespace in a disposable child before choosing a cache key.
	#[cfg(target_os = "linux")]
	pub fn probe(workspace: &Path, output: &Path, incremental: &Path, target: Option<&Path>) -> io::Result<Self> {
		// A nested Cargo workspace may use ../ to include a sibling in the checkout. Mount the
		// whole checkout, including when .git is a worktree's file. Archives need no Git metadata.
		let checkout = workspace
			.ancestors()
			.find(|dir| dir.join(".git").exists())
			.unwrap_or(workspace);
		let mut cwd = PathBuf::from("/vango/ws");
		cwd.extend(workspace.strip_prefix(checkout).expect("ancestor").components());
		let mut paths = vec![
			("/vango/ws", checkout.to_owned()),
			("/vango/out", output.to_owned()),
			("/vango/inc", incremental.to_owned()),
		];
		if let Some(target) = target {
			paths.push(("/vango/target", target.to_owned()));
		}
		let plan = linux::Plan::new(&paths, &cwd)?;
		plan.probe()?;
		Ok(Self {
			cwd,
			paths,
			plan: plan.into(),
		})
	}

	/// Canonical mounts are unavailable on this platform.
	#[cfg(not(target_os = "linux"))]
	pub fn probe(_: &Path, _: &Path, _: &Path, _: Option<&Path>) -> io::Result<Self> {
		Err(io::ErrorKind::Unsupported.into())
	}

	/// Start the command in the workspace, installing the read tracer after the mounts if requested.
	#[cfg(target_os = "linux")]
	pub fn spawn(&self, mut command: Command, traced: bool) -> io::Result<(Child, Option<Trace>)> {
		self.plan.configure(&mut command);
		if traced {
			let (child, trace) = Trace::spawn_in(command, Some(self.clone()))?;
			Ok((child, Some(trace)))
		} else {
			Ok((command.spawn()?, None))
		}
	}

	/// Canonical mounts are unavailable on this platform.
	#[cfg(not(target_os = "linux"))]
	pub fn spawn(&self, _: Command, _: bool) -> io::Result<(Child, Option<Trace>)> {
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
}
