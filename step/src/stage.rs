//! Cargo publishes final artifacts here while it still owns the build directory.
use std::fs::{self, File, TryLockError};
use std::hash::{DefaultHasher, Hasher};
use std::io::{self, Error};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

/// An immutable executable and its siblings, held through the last child.
pub struct Staged {
	path: PathBuf,
	_hold: File,
}

impl Staged {
	/// The executable with its original filename.
	pub fn path(&self) -> &Path {
		&self.path
	}

	fn open(path: PathBuf) -> io::Result<Self> {
		let hold = File::open(path.with_file_name("hold"))?;
		hold.lock_shared()?;
		Ok(Self { path, _hold: hold })
	}

	/// Keep intermediate files in Cargo's build cache. Cargo puts the final
	/// links outside it before releasing its lock, even when everything is fresh.
	pub fn build(base: &Path, cmd: &mut Command, name: &str) -> io::Result<Self> {
		Self::build_retaining(base, cmd, name, &[])
	}

	fn build_retaining(base: &Path, cmd: &mut Command, name: &str, pins: &[PathBuf]) -> io::Result<Self> {
		let cache = base.join(name);
		let _writer = writer(&cache)?;
		let output = cache.join("output");
		cmd.env("CARGO_BUILD_BUILD_DIR", build_dir(cmd)?)
			.arg("--target-dir")
			.arg(&output);
		let result = cmd.stderr(Stdio::inherit()).output()?;
		if !result.status.success() {
			return Err(Error::other(format!("{cmd:?} failed with {}", result.status)));
		}
		let paths = artifacts(&result.stdout, name)?;
		let staged = publish(&cache, &paths, name, pins)?;
		fs::remove_dir_all(output)?;
		Ok(staged)
	}

	/// Keep the benchmark runner available across subsequent Cargo invocations.
	pub fn current(base: &Path) -> io::Result<Self> {
		let cache = base.join("xtask");
		let _writer = writer(&cache)?;
		publish(&cache, &[std::env::current_exe()?], "xtask", &[])
	}
}

// Resolve Cargo's effective build directory before overriding the final output.
// A driver can be launched from another checkout with its own .cargo/config.toml.
fn build_dir(build: &Command) -> io::Result<PathBuf> {
	let mut cmd = Command::new(build.get_program());
	cmd.args(["metadata", "--locked", "--no-deps", "--format-version", "1"]);
	if let Some(dir) = build.get_current_dir() {
		cmd.current_dir(dir);
	}
	for (key, value) in build.get_envs() {
		if let Some(value) = value {
			cmd.env(key, value);
		} else {
			cmd.env_remove(key);
		}
	}
	let mut args = build.get_args();
	if args.any(|a| a == "--manifest-path") {
		cmd.arg("--manifest-path")
			.arg(args.next().ok_or_else(|| Error::other("missing manifest path"))?);
	}
	let output = cmd.stderr(Stdio::inherit()).output()?;
	if !output.status.success() {
		return Err(Error::other(format!("{cmd:?} failed with {}", output.status)));
	}
	let metadata: serde_json::Value = serde_json::from_slice(&output.stdout)?;
	metadata["build_directory"]
		.as_str()
		.map(PathBuf::from)
		.ok_or_else(|| Error::other("cargo metadata did not report a build directory"))
}

fn writer(cache: &Path) -> io::Result<File> {
	fs::create_dir_all(cache)?;
	let file = File::options()
		.create(true)
		.truncate(false)
		.write(true)
		.open(cache.join("writer"))?;
	file.lock()?;
	Ok(file)
}

const SLOT: &str = "RUST2_FIXTURE_SLOT";

/// Keep a handoff slot for the entire recipe, including gaps between nextest processes.
/// Slots are reused after normal exit or a crash and never affect executable paths.
pub fn fixture_run(root: &Path, cmd: &mut Command) -> io::Result<File> {
	let slots = root.join(".work/stage/fixtures/runs");
	fs::create_dir_all(&slots)?;
	for id in 0_u64.. {
		let file = File::options()
			.create(true)
			.truncate(false)
			.write(true)
			.open(slots.join(id.to_string()))?;
		match file.try_lock() {
			Ok(()) => {
				cmd.env(SLOT, id.to_string());
				return Ok(file);
			}
			Err(TryLockError::WouldBlock) => continue,
			Err(TryLockError::Error(e)) => return Err(e),
		}
	}
	unreachable!()
}

type Pair = (PathBuf, PathBuf);

fn live_pairs(base: &Path, cache: &Path, own: &Path) -> io::Result<Vec<PathBuf>> {
	let mut pins = vec![];
	let slots = base.join("runs");
	if slots.try_exists()? {
		for entry in fs::read_dir(slots)? {
			let entry = entry?;
			if cache.join(entry.file_name()) == own {
				continue;
			}
			let guard = File::options().write(true).open(entry.path())?;
			match guard.try_lock() {
				Ok(()) => continue,
				Err(TryLockError::WouldBlock) => {}
				Err(TryLockError::Error(e)) => return Err(e),
			}
			let saved = cache.join(entry.file_name()).join("ffi-pair.json");
			if saved.try_exists()? {
				let (_, pair): super::Saved<Pair> = serde_json::from_slice(&fs::read(saved)?)?;
				if let Ok((ffi, extract)) = pair {
					pins.extend([ffi, extract]);
				}
			}
		}
	}
	Ok(pins)
}

pub(super) fn fixtures(tests: &super::Tests, root: &Path) -> (Staged, Staged) {
	let base = root.join(".work/stage/fixtures");
	let mut cache = base.join(tests.driver).join(super::PROFILE);
	let locks = if let Ok(id) = std::env::var(SLOT) {
		cache.join(id.parse::<u64>().unwrap().to_string())
	} else {
		cache.push("direct");
		cache.clone()
	};
	let _handoff = writer(&cache).unwrap();
	let saved = std::sync::OnceLock::new();
	let (ffi, extract) = super::Tests::once_in(&saved, &locks, "ffi-pair", || {
		let pins = live_pairs(&base, &cache, &locks).unwrap();
		let build = |cmd: Command, name: &str, dir: &Path| {
			let mut cmd = super::build_command(cmd, name, dir);
			Staged::build_retaining(&cache, &mut cmd, name, &pins)
				.unwrap_or_else(|e| panic!("building {name}: {e}"))
				.path
		};
		let mut stable = Command::new("cargo");
		stable
			.env_remove("RUSTUP_TOOLCHAIN")
			.env_remove("CARGO")
			.env_remove("RUSTC");
		if let Some(path) = std::env::var_os("RUST2_STABLE_PATH") {
			stable.env("PATH", &path);
			if std::env::var_os("RUSTC_WORKSPACE_WRAPPER").is_some() {
				let clippy = std::env::split_paths(&path)
					.map(|dir| dir.join(format!("clippy-driver{}", std::env::consts::EXE_SUFFIX)))
					.find(|p| p.is_file())
					.expect("stable clippy-driver");
				stable.env("RUSTC_WORKSPACE_WRAPPER", clippy);
			}
		}
		let ffi = build(stable, "rust2-ffi", root);
		let nightly = root.join("nightly");
		let mut cargo = Command::new("cargo");
		super::nightly_env(&mut cargo, &nightly);
		// In nightly/ rustup must read the manifest, including rustc-dev,
		// rust-src and the targets. A channel override only selects a version.
		cargo.env_remove("RUSTUP_TOOLCHAIN");
		let extract = build(cargo, "rust2-extract", &nightly);
		(ffi, extract)
	});
	(
		Staged::open(ffi.clone()).unwrap(),
		Staged::open(extract.clone()).unwrap(),
	)
}

fn artifacts(stdout: &[u8], name: &str) -> io::Result<Vec<PathBuf>> {
	let mut paths = Vec::new();
	for line in stdout.split(|byte| *byte == b'\n').filter(|line| !line.is_empty()) {
		let msg: serde_json::Value = serde_json::from_slice(line)?;
		if let Some(path) = msg["executable"].as_str() {
			paths.push(PathBuf::from(path));
		}
	}
	if !paths.iter().any(|p| p.file_stem() == Some(name.as_ref())) {
		return Err(Error::other(format!("cargo built no {name} executable")));
	}
	Ok(paths)
}

// The writer owns the final links until publication. Hash them under their
// staged names so a warm build need not copy anything.
fn publish(cache: &Path, paths: &[PathBuf], name: &str, pins: &[PathBuf]) -> io::Result<Staged> {
	let tmp = cache.join("partial");
	if tmp.try_exists()? {
		fs::remove_dir_all(&tmp)?;
	}
	let mut files = paths
		.iter()
		.map(|path| {
			let filename = path
				.file_name()
				.ok_or_else(|| Error::other("artifact has no filename"))?;
			Ok((filename, path))
		})
		.collect::<io::Result<Vec<_>>>()?;
	files.sort_unstable();
	let mut hash = DefaultHasher::new();
	for (filename, path) in &files {
		super::walk(path, Path::new(filename), &mut hash);
	}
	let dir = cache.join(format!("{:016x}", hash.finish()));
	if !dir.try_exists()? {
		fs::create_dir(&tmp)?;
		for (filename, path) in files {
			fs::copy(path, tmp.join(filename))?;
		}
		File::create(tmp.join("hold"))?;
		fs::rename(&tmp, &dir)?;
	}
	let stage = Staged::open(dir.join(format!("{name}{}", std::env::consts::EXE_SUFFIX)))?;
	// Zero readers between two nextest processes does not end the run.
	for entry in fs::read_dir(cache)? {
		let path = entry?.path();
		if path == dir || pins.iter().any(|exe| exe.parent() == Some(&path)) || !path.join("hold").is_file() {
			continue;
		}
		let hold = File::options().write(true).open(path.join("hold"))?;
		match hold.try_lock() {
			Ok(()) => {
				drop(hold);
				// An interruption can only leave a partial tree, never a reusable digest.
				fs::rename(path, &tmp)?;
				fs::remove_dir_all(&tmp)?;
			}
			Err(TryLockError::WouldBlock) => {}
			Err(TryLockError::Error(e)) => return Err(e),
		}
	}
	Ok(stage)
}

#[cfg(test)]
mod test;
