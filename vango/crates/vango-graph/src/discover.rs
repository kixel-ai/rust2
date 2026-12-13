//! Cargo's workspace discovery: the root manifest a package belongs to and the members a root
//! names, read from manifests alone.

use std::{
	collections::HashMap,
	path::{Path, PathBuf},
	rc::Rc,
};

use anyhow::{Context, Result, bail};

use crate::manifest::{Manifest, WorkspaceConfig, normalize};

/// The manifest a command starts from and the root manifest of its workspace.
pub struct Location {
	pub current: PathBuf,
	pub root: PathBuf,
}

impl Location {
	/// Find `--manifest-path`, or the nearest `Cargo.toml` above `cwd`, and its workspace root.
	pub fn find(roots: &mut Roots, manifest: Option<&Path>, cwd: &Path) -> Result<Self> {
		let current = match manifest {
			Some(path) => normalize(&cwd.join(path)),
			None => cwd
				.ancestors()
				.map(|dir| dir.join("Cargo.toml"))
				.find(|path| path.is_file())
				.with_context(|| format!("no `Cargo.toml` in {} or any parent directory", cwd.display()))?,
		};
		let root = roots.find(&current, None)?.unwrap_or_else(|| current.clone());
		Ok(Self { current, root })
	}

	/// The workspace root's directory.
	pub fn dir(&self) -> &Path {
		self.root.parent().expect("a manifest path has a directory")
	}
}

/// Manifests by path, and the workspace root each belongs to, as Cargo finds it.
#[derive(Default)]
pub struct Roots {
	manifests: HashMap<PathBuf, Rc<Manifest>>,
	roots: HashMap<PathBuf, Option<PathBuf>>,
}

impl Roots {
	pub fn manifest(&mut self, path: &Path) -> Result<Rc<Manifest>> {
		if let Some(manifest) = self.manifests.get(path) {
			return Ok(manifest.clone());
		}
		let manifest = Rc::new(Manifest::read(path)?);
		self.manifests.insert(path.to_owned(), manifest.clone());
		Ok(manifest)
	}

	/// The root manifest `manifest` belongs to, searching no higher than `ceiling`.
	pub fn find(&mut self, manifest: &Path, ceiling: Option<&Path>) -> Result<Option<PathBuf>> {
		if let Some(root) = self.roots.get(manifest) {
			return Ok(root.clone());
		}
		let own = self.manifest(manifest)?;
		let root = if own.workspace().is_some() {
			Some(manifest.to_owned())
		} else if let Some(pointer) = own.workspace_pointer() {
			Some(pointer)
		} else {
			let mut found = None;
			for dir in manifest.ancestors().skip(2) {
				if ceiling.is_some_and(|c| !dir.starts_with(c)) {
					break;
				}
				let candidate = dir.join("Cargo.toml");
				if !candidate.is_file() {
					continue;
				}
				let ancestor = self.manifest(&candidate)?;
				if let Some(config) = ancestor.workspace() {
					if !config.is_excluded(manifest) {
						found = Some(candidate);
						break;
					}
				} else if let Some(pointer) = ancestor.workspace_pointer() {
					found = Some(pointer);
					break;
				}
			}
			found
		};
		self.roots.insert(manifest.to_owned(), root.clone());
		Ok(root)
	}

	/// The manifests of the workspace `location` names, as Cargo lists its members: the `members`
	/// globs, the root itself, and the path dependencies of each inside the root. A root with no
	/// `[workspace]` is its own only member. A package the root does not list is an error.
	pub fn members(&mut self, location: &Location) -> Result<Vec<PathBuf>> {
		let root_manifest = self.manifest(&location.root)?;
		let mut members = Vec::new();
		match root_manifest.workspace() {
			Some(config) => {
				for path in expand(&config.root, &config.members)? {
					self.find_members(&path.join("Cargo.toml"), &location.root, &config, false, &mut members)
						.with_context(|| format!("loading workspace member {}", path.display()))?;
				}
				self.find_members(&location.root, &location.root, &config, false, &mut members)?;
			}
			None => members.push(location.current.clone()),
		}
		if !members.contains(&location.current) && self.manifest(&location.current)?.package_name().is_some() {
			bail!(
				"{} believes it is in the workspace at {}, which does not list it as a member",
				location.current.display(),
				location.root.display()
			);
		}
		Ok(members)
	}

	/// Cargo's `find_path_deps`: a member and, transitively, its path dependencies inside the root.
	/// A path dependency with no manifest is left to the package's own load to report.
	fn find_members(
		&mut self,
		manifest: &Path,
		root: &Path,
		config: &WorkspaceConfig,
		is_path_dep: bool,
		members: &mut Vec<PathBuf>,
	) -> Result<()> {
		let manifest = normalize(manifest);
		if members.contains(&manifest) || (is_path_dep && !manifest.is_file()) {
			return Ok(());
		}
		let inside = manifest.parent().is_some_and(|dir| dir.starts_with(&config.root));
		if is_path_dep && !inside && self.find(&manifest, None)?.as_deref() != Some(root) {
			return Ok(());
		}
		if config.is_excluded(&manifest) {
			return Ok(());
		}
		members.push(manifest.clone());
		let own = self.manifest(&manifest)?;
		if own.package_name().is_none() {
			return Ok(());
		}
		let root_manifest = self.manifest(root)?;
		for dep in own.path_dependencies(Some(&root_manifest), true) {
			self.find_members(&dep.join("Cargo.toml"), root, config, true, members)?;
		}
		Ok(())
	}
}

/// Expand `members`-style globs relative to `root` into directories, as Cargo does: a glob
/// matching nothing stands for itself.
pub fn expand(root: &Path, patterns: &[String]) -> Result<Vec<PathBuf>> {
	let mut out = Vec::new();
	for pattern in patterns {
		let path = root.join(pattern);
		let text = path
			.to_str()
			.with_context(|| format!("{} is not UTF-8", path.display()))?;
		let matches = glob::glob(text)
			.with_context(|| format!("invalid member pattern `{pattern}`"))?
			.collect::<Result<Vec<_>, _>>()?;
		if matches.is_empty() {
			out.push(normalize(&path));
		} else {
			out.extend(matches.into_iter().filter(|p| p.is_dir()).map(|p| normalize(&p)));
		}
	}
	Ok(out)
}
