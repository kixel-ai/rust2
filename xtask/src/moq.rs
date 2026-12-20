//! Detached checkouts sharing one object store, and the exporter's generated moq facades.

use std::fs::{self, File};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use serde::Deserialize;

use crate::project::output;
use crate::toolchain::{Repo, Toolchain};
use crate::{Error, Result, run};

#[cfg(test)]
mod test;

const ORIGIN: &str = "https://github.com/moq-dev/moq";

#[derive(Clone, Copy)]
pub enum Consumer {
	Ffi,
	Ts,
}

impl Consumer {
	pub fn pin(self, repo: &Repo) -> Result<PathBuf> {
		let name = match self {
			Self::Ffi => "ffi",
			Self::Ts => "ts",
		};
		self.named_pin(repo, name)
	}
	pub fn named_pin(self, repo: &Repo, name: &str) -> Result<PathBuf> {
		let (file, keys): (_, &[&str]) = match self {
			Self::Ffi => ("moq.toml", &["moq_rev"]),
			Self::Ts => (
				"nightly/ts/fixtures/model/Cargo.toml",
				&["dependencies", "moq-net", "rev"],
			),
		};
		let manifest = read(&repo.root().join(file))?;
		let rev = keys
			.iter()
			.try_fold(&manifest, |table, key| table.get(key))
			.and_then(toml::Value::as_str)
			.filter(|rev| rev.len() == 40 && rev.bytes().all(|b| b.is_ascii_hexdigit()))
			.ok_or_else(|| Error::msg(format!("{file}: expected a full git revision in {}", keys.join("."))))?;
		checkout(repo, name, rev, ORIGIN)
	}
}

fn read(path: &Path) -> Result<toml::Value> {
	toml::from_str(&fs::read_to_string(path)?).map_err(|err| Error::msg(format!("{}: {err}", path.display())))
}

fn git(repo: &Repo, dir: &Path) -> Result<Command> {
	let mut git = repo.command(Toolchain::Stable, "git")?;
	git.current_dir(dir);
	Ok(git)
}

fn checkout(repo: &Repo, name: &str, rev: &str, origin: &str) -> Result<PathBuf> {
	let cache = repo.root().join(".work/moq");
	fs::create_dir_all(&cache)?;
	// Parallel ffi and ts lanes can both initialize the cache or change the shallow boundary.
	let lock = File::options()
		.create(true)
		.truncate(false)
		.read(true)
		.write(true)
		.open(cache.join("lock"))?;
	lock.lock()?;
	let store = cache.join("repo.git");
	let tree = cache.join(name);
	if !store.join("HEAD").try_exists()? {
		run(git(repo, &cache)?.args(["init", "--quiet", "--bare", "repo.git"]))?;
	}
	let object = format!("{rev}^{{commit}}");
	if !git(repo, &store)?
		.args(["cat-file", "-e", &object])
		.stderr(Stdio::null())
		.status()?
		.success()
	{
		run(git(repo, &store)?.args(["fetch", "--quiet", "--depth=1", "--no-tags", origin, rev]))?;
	}
	if tree.join(".git").try_exists()? {
		run(git(repo, &tree)?.args(["checkout", "--quiet", "--detach", rev]))?;
	} else {
		run(git(repo, &store)?
			.args(["worktree", "add", "--quiet", "--detach", "--force"])
			.arg(&tree)
			.arg(rev))?;
	}
	Ok(tree)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Facade {
	Benchmark,
	Native,
	Web,
	Check,
	CheckWeb,
	Generation,
}

impl Facade {
	pub fn dir(self, repo: &Repo) -> PathBuf {
		repo.root().join(match self {
			Self::Native | Self::Benchmark => "ffi/.work/moq-ffi",
			Self::Web => "ffi/.work/moq-ffi-web",
			Self::Check => "ffi/.work/check/moq-ffi",
			Self::CheckWeb => "ffi/.work/check/moq-ffi-web",
			Self::Generation => "ffi/.work/generation/moq-ffi",
		})
	}

	pub fn write(self, repo: &Repo, checkout: Option<&Path>) -> Result<PathBuf> {
		// Preserve the path through symlinks: cargo hashes it, and mbx's backing store moves.
		let src = match checkout {
			Some(path) => repo.root().join("ffi").join(path),
			None if matches!(self, Self::Check | Self::CheckWeb) => Consumer::Ffi.named_pin(repo, "ffi-check")?,
			None => Consumer::Ffi.pin(repo)?,
		};
		let dir = self.dir(repo);
		fs::create_dir_all(dir.join("src"))?;
		let bytes = output(repo.cargo(Toolchain::Nightly)?.current_dir(&src).args([
			"metadata",
			"--format-version",
			"1",
			"--no-deps",
		]))?;
		let metadata: Metadata =
			serde_json::from_slice(&bytes).map_err(|err| Error::msg(format!("moq metadata: {err}")))?;
		let ffi = metadata
			.packages
			.into_iter()
			.find(|p| p.name == "moq-ffi")
			.ok_or_else(|| Error::msg(format!("{} has no moq-ffi package", src.display())))?;
		let manifest = self.manifest(&src, ffi)?;
		update(&dir.join("Cargo.toml"), manifest.as_bytes())?;
		let mut lib = include_str!("moq/common.rs.in").replace("\r\n", "\n");
		if !matches!(self, Self::Web | Self::CheckWeb) {
			lib.push_str(&include_str!("moq/tokio.rs.in").replace("\r\n", "\n"));
		}
		if self == Self::Benchmark {
			// Exercise generated record conversions without the slice copy in Frame::new.
			lib.push_str("\npub fn bench_read_back(value: frame::Frame) -> frame::Frame { value }\n");
		}
		update(&dir.join("src/lib.rs"), lib.as_bytes())?;
		update(&dir.join("Cargo.lock"), &fs::read(src.join("Cargo.lock"))?)?;
		let stamp = dir.join("source");
		match source(repo, &src, &dir)? {
			Some(hash) => update(&stamp, &hash)?,
			None if stamp.try_exists()? => fs::remove_file(stamp)?,
			None => {}
		}
		Ok(src)
	}

	fn manifest(self, src: &Path, ffi: Package) -> Result<String> {
		let mut package = toml::Table::new();
		for (field, value) in [
			("description", ffi.description),
			("license", ffi.license),
			("repository", ffi.repository),
		] {
			if let Some(value) = value {
				package.insert(field.into(), value.into());
			}
		}
		if !ffi.authors.is_empty() {
			package.insert("authors".into(), ffi.authors.into());
		}
		package.insert("name".into(), "moq-ffi".into());
		package.insert("version".into(), "0.0.0".into());
		package.insert("edition".into(), "2024".into());
		package.insert("publish".into(), false.into());
		let mut deps = toml::Table::new();
		for name in ["hang", "kio", "moq-mux", "moq-net", "moq-tokio"] {
			// moq-tokio's rustls-native-certs has no wasm32 platform.
			if name == "moq-tokio" && matches!(self, Self::Web | Self::CheckWeb) {
				continue;
			}
			let dep = ffi
				.dependencies
				.iter()
				.find(|d| d.kind.is_none() && d.name == name)
				.ok_or_else(|| Error::msg(format!("moq-ffi has no {name} dependency")))?;
			let path = src.join("rs").join(name);
			let path = path
				.to_str()
				.ok_or_else(|| Error::msg(format!("non-UTF-8 path: {path:?}")))?;
			deps.insert(
				name.into(),
				toml::Value::Table(toml::Table::from_iter([
					("path".to_owned(), path.into()),
					("features".to_owned(), dep.features.clone().into()),
				])),
			);
		}
		let mut manifest = toml::toml! {
			[lib]
			name = "moq"
			[workspace]
		};
		manifest.insert("package".into(), package.into());
		manifest.insert("dependencies".into(), deps.into());
		if let Some(mut profiles) = read(&src.join("Cargo.toml"))?.get("profile").cloned() {
			// moq's dev overrides name test-only crates this facade doesn't resolve.
			if let Some(table) = profiles.as_table_mut() {
				table.remove("dev");
			}
			manifest.insert("profile".into(), profiles);
		}
		toml::to_string(&manifest).map_err(|err| Error::msg(format!("facade: {err}")))
	}
}

#[derive(Deserialize)]
struct Metadata {
	packages: Vec<Package>,
}

#[derive(Deserialize)]
struct Package {
	name: String,
	dependencies: Vec<Dependency>,
	description: Option<String>,
	license: Option<String>,
	repository: Option<String>,
	authors: Vec<String>,
}

#[derive(Deserialize)]
struct Dependency {
	name: String,
	kind: Option<String>,
	features: Vec<String>,
}

/// Keep a warm export fresh, even if another invocation also generates its inputs.
fn update(path: &Path, bytes: &[u8]) -> Result<()> {
	if path.try_exists()? && fs::read(path)? == bytes {
		return Ok(());
	}
	let mut file = tempfile::NamedTempFile::new_in(path.parent().unwrap())?;
	std::io::Write::write_all(&mut file, bytes)?;
	file.persist(path).map_err(|err| err.error)?;
	Ok(())
}

/// The tree, including unstaged and untracked files, plus the facade's re-exports.
/// A scratch index preserves the caller's staged edits.
pub fn source(repo: &Repo, src: &Path, dir: &Path) -> Result<Option<Vec<u8>>> {
	if !git(repo, src)?
		.args(["rev-parse", "--verify", "--quiet", "HEAD"])
		.stdout(Stdio::null())
		.status()?
		.success()
	{
		return Ok(None);
	}
	let scratch = tempfile::tempdir()?;
	let index = scratch.path().join("index");
	let actual = output(git(repo, src)?.args(["rev-parse", "--git-path", "index"]))?;
	let actual = String::from_utf8(actual).map_err(|err| Error::msg(format!("git index path: {err}")))?;
	let actual = src.join(actual.trim_end());
	if actual.try_exists()? {
		fs::copy(actual, &index)?;
	}
	run(git(repo, src)?.env("GIT_INDEX_FILE", &index).args(["add", "-A"]))?;
	let mut hash = output(git(repo, src)?.env("GIT_INDEX_FILE", &index).arg("write-tree"))?;
	hash.extend(output(git(repo, dir)?.args(["hash-object", "src/lib.rs"]))?);
	Ok(Some(hash))
}
