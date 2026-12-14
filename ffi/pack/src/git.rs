//! Reading a crate as a git ref holds it, without touching the checkout.

use std::collections::BTreeMap;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use anyhow::{Context, Result, bail, ensure};

#[cfg(test)]
mod test;

/// What cargo writes into a package beside the crate's own files: a normalized manifest, whose
/// text depends on cargo's version, a lockfile, which depends on when it resolved, and the commit
/// it packaged. `Cargo.toml.orig` is the manifest as written.
pub const GENERATED: [&str; 3] = ["Cargo.toml", "Cargo.lock", ".cargo_vcs_info.json"];

/// A git repository, by its root.
#[derive(Clone, Debug)]
pub struct Repo {
	root: PathBuf,
}

impl Repo {
	/// The repository whose root is `root`.
	pub fn new(root: impl Into<PathBuf>) -> Self {
		Self { root: root.into() }
	}

	/// The repository holding the working directory.
	pub fn discover() -> Result<Self> {
		let top = run(Path::new("."), &["rev-parse", "--show-toplevel"]).context("not in a git repository")?;
		let top = String::from_utf8(top).context("git printed a non-UTF-8 root")?;
		Ok(Self::new(top.trim_end_matches(['\n', '\r'])))
	}

	pub fn root(&self) -> &Path {
		&self.root
	}

	/// Fail unless `rev` names a commit: a missing release ref would pass every version as unreleased.
	pub fn commit(&self, rev: &str) -> Result<()> {
		let status = Command::new("git")
			.arg("-C")
			.arg(&self.root)
			.args(["rev-parse", "--verify", "--quiet", &format!("{rev}^{{commit}}")])
			.output()
			.context("running git")?
			.status;
		ensure!(status.success(), "{rev} names no commit");
		Ok(())
	}

	/// The bytes of `path` at `rev`, or `None` if `rev` lacks it.
	pub fn show(&self, rev: &str, path: &str) -> Result<Option<Vec<u8>>> {
		if self.git(&["ls-tree", rev, "--", path])?.is_empty() {
			return Ok(None);
		}
		self.git(&["show", &format!("{rev}:{path}")]).map(Some)
	}

	/// The directory of the crate whose package is `name` at `rev`: `dir`, where the checkout holds
	/// it, or wherever `rev` held it before a move; `None` if `rev` holds it nowhere.
	pub fn locate(&self, rev: &str, dir: &str, name: &str) -> Result<Option<String>> {
		let path = format!("{dir}/Cargo.toml");
		if let Some(manifest) = self.show(rev, &path)?
			&& package_name(&manifest, &path)?.as_deref() == Some(name)
		{
			return Ok(Some(dir.to_string()));
		}
		// Attributes from `rev` too, so the lookup reads nothing of the checkout.
		let output = Command::new("git")
			.arg("-C")
			.arg(&self.root)
			.arg(format!("--attr-source={rev}"))
			// Narrow the search by literal, then let TOML handle whitespace, quoting and CRLF.
			.args(["grep", "-lzF", "-e", name, rev, "--", "*Cargo.toml"])
			.output()
			.context("running git grep")?;
		// 1 is no match.
		if !matches!(output.status.code(), Some(0 | 1)) {
			bail!("git grep: {}", String::from_utf8_lossy(&output.stderr).trim());
		}
		let prefix = format!("{rev}:");
		let mut held = Vec::new();
		for line in String::from_utf8(output.stdout)
			.context("git grep printed a non-UTF-8 path")?
			.split_terminator('\0')
		{
			let path = line
				.strip_prefix(&prefix)
				.context("git grep printed a path outside the ref")?;
			let manifest = self.git(&["show", line])?;
			if package_name(&manifest, path)?.as_deref() == Some(name) {
				held.push(path.to_string());
			}
		}
		ensure!(held.len() <= 1, "{rev} holds {name} at {}", held.join(", "));
		Ok(held.pop().map(|manifest| match manifest.rsplit_once('/') {
			Some((dir, _)) => dir.to_string(),
			None => String::new(),
		}))
	}

	/// Each file under `dir` at `rev`, by its path relative to `dir`, with its bytes: a symlink's
	/// are its target, as git holds it.
	pub fn files(&self, rev: &str, dir: &str) -> Result<BTreeMap<String, Vec<u8>>> {
		self.read_files(rev, dir, |object| self.git(&["show", object]))
	}

	/// Cargo ships a link's contents, even when its target is outside the crate. Resolve it
	/// inside the release tree, never through a link into the host filesystem.
	pub(crate) fn package_files(&self, rev: &str, dir: &str) -> Result<BTreeMap<String, Vec<u8>>> {
		self.read_files(rev, dir, |object| {
			let mut child = Command::new("git")
				.current_dir(&self.root)
				.args(["cat-file", "--batch=%(objecttype)", "--follow-symlinks", "-Z"])
				.stdin(Stdio::piped())
				.stdout(Stdio::piped())
				.spawn()?;
			write!(child.stdin.take().expect("piped stdin"), "{object}\0")?;
			let out = child.wait_with_output()?;
			ensure!(out.status.success(), "git cat-file failed for {object}");
			// One NUL-delimited record. A dangling, cyclic or escaping link is not a blob.
			let bytes = out
				.stdout
				.strip_prefix(b"blob\0")
				.and_then(|b| b.strip_suffix(b"\0"))
				.with_context(|| format!("{object} does not resolve to a file in the release tree"))?;
			Ok(bytes.to_vec())
		})
	}

	fn read_files(
		&self,
		rev: &str,
		dir: &str,
		read: impl Fn(&str) -> Result<Vec<u8>>,
	) -> Result<BTreeMap<String, Vec<u8>>> {
		let prefix = format!("{dir}/");
		let listing = self.git(&["ls-tree", "-r", "-z", "--name-only", rev, "--", &prefix])?;
		let mut files = BTreeMap::new();
		for path in listing.split(|&b| b == 0).filter(|path| !path.is_empty()) {
			let path = std::str::from_utf8(path).context("git listed a non-UTF-8 path")?;
			let name = path
				.strip_prefix(&prefix)
				.context("git listed a path outside the directory")?;
			files.insert(name.to_string(), read(&format!("{rev}:{path}"))?);
		}
		Ok(files)
	}

	pub(crate) fn git(&self, args: &[&str]) -> Result<Vec<u8>> {
		run(&self.root, args)
	}
}

/// git's stdout, run in `dir`, failing with its error.
fn run(dir: &Path, args: &[&str]) -> Result<Vec<u8>> {
	let output = Command::new("git")
		.arg("-C")
		.arg(dir)
		.args(args)
		.output()
		.context("running git")?;
	ensure!(
		output.status.success(),
		"git {}: {}",
		args.join(" "),
		String::from_utf8_lossy(&output.stderr).trim()
	);
	Ok(output.stdout)
}

/// The package name a manifest's bytes declare, if any.
pub fn package_name(manifest: &[u8], what: &str) -> Result<Option<String>> {
	let manifest = parse(manifest, what)?;
	Ok(manifest
		.get("package")
		.and_then(|package| package.get("name"))
		.and_then(toml::Value::as_str)
		.map(str::to_string))
}

/// A TOML document's bytes, read as a table.
pub fn parse(manifest: &[u8], what: &str) -> Result<toml::Table> {
	let text = std::str::from_utf8(manifest).with_context(|| format!("{what} is not UTF-8"))?;
	text.parse().with_context(|| format!("{what} is not TOML"))
}
