//! The MIR sysroot: std checked with [`PROFILE`] for a target, whose metadata holds every
//! function's MIR, which a driver hands rustc as `--sysroot` for the target's crates instead
//! of checking std with `-Zbuild-std` in every target directory.
//!
//! [`VAR`] names one, as Nix builds it; otherwise each is built once per toolchain, target, and
//! profile, offline from the toolchain's `rust-src`, into the user's cache directory.

use std::io::Read;
use std::path::{Path, PathBuf};
use std::process::Command;

use crate::Toolchain;

#[cfg(test)]
mod test;

/// The variable naming a sysroot to take instead of the cached one, absolute or relative to
/// the current directory, holding std for every target a driver checks.
pub const VAR: &str = "RUST2_SYSROOT";

/// The cargo config of the profile every crate a driver translates compiles with, std's
/// included, one `--config` per line.
pub const PROFILE: &str = include_str!("profile.toml");

/// Cargo arguments applying the MIR sysroot's profile to a check.
pub fn profile_args() -> impl Iterator<Item = &'static str> {
	config_args(PROFILE)
}

/// A stable identity for the metadata in a sysroot, independent of its path.
pub fn metadata(dir: &Path, target: &str) -> Result<String, String> {
	let library = lib(dir, target);
	let reading = |err| format!("reading {}: {err}", library.display());
	let mut files = Vec::new();
	for entry in std::fs::read_dir(&library).map_err(reading)? {
		let path = entry.map_err(reading)?.path();
		if path.extension().is_some_and(|ext| ext == "rmeta") {
			files.push(path);
		}
	}
	files.sort();
	if files.is_empty() {
		return Err(format!("{} holds no Rust metadata for {target}", library.display()));
	}
	let mut hash = Fnv::new();
	hash.part(target.as_bytes());
	for file in files {
		hash.part(file.file_name().unwrap_or_default().as_encoded_bytes());
		let mut input = std::fs::File::open(&file).map_err(|err| format!("reading {}: {err}", file.display()))?;
		let mut bytes = [0; 64 * 1024];
		let mut len = 0_u64;
		loop {
			let read = input
				.read(&mut bytes)
				.map_err(|err| format!("reading {}: {err}", file.display()))?;
			if read == 0 {
				break;
			}
			hash.bytes(&bytes[..read]);
			len += read as u64;
		}
		hash.bytes(&len.to_le_bytes());
	}
	Ok(format!("rust2-sysroot-{target}-{:016x}", hash.finish()))
}

fn config_args(profile: &str) -> impl Iterator<Item = &str> {
	profile
		.lines()
		.filter(|line| !line.is_empty() && !line.starts_with('#'))
		.flat_map(|line| ["--config", line])
}

/// A sysroot path as a rustc argument.
pub fn argument(dir: PathBuf) -> Result<String, String> {
	dir.into_os_string()
		.into_string()
		.map_err(|dir| format!("the sysroot {} is not UTF-8", dir.display()))
}

/// The std crates the sysroot holds.
const STD: &str = "-Zbuild-std=core,alloc,std,panic_abort";

/// The same tag cargo puts in a target directory, so backup tools skip the cache.
const CACHEDIR_TAG: &str = "Signature: 8a477f597d28d172789f06886806bc55
# This file is a cache directory tag created by rust2.
# For information about cache directory tags see https://bford.info/cachedir/
";

/// The sysroot [`VAR`] names, absolute, if set, which must hold std for `target`.
pub fn given(target: &str) -> Result<Option<PathBuf>, String> {
	let dir = match std::env::var_os(VAR).filter(|dir| !dir.is_empty()) {
		Some(dir) => std::path::absolute(&dir).map_err(|err| format!("resolving {VAR}: {err}"))?,
		None => return Ok(None),
	};
	let lib = lib(&dir, target);
	if !lib.is_dir() {
		return Err(format!(
			"{VAR} is {}, which holds no std for {target} in {}",
			dir.display(),
			lib.display()
		));
	}
	Ok(Some(dir))
}

/// The sysroot for `target`: [`given`]'s, or else the user cache's, which `tool` builds with
/// the pinned nightly's [`Toolchain`] if it is missing.
pub fn resolve(tool: &str, target: &str) -> Result<PathBuf, String> {
	if let Some(dir) = given(target)? {
		return Ok(dir);
	}
	let profile = if tool == "rust2-pure" {
		include_str!("pure.toml")
	} else {
		PROFILE
	};
	resolve_cached(tool, target, STD, profile)
}

/// The VM checks host tests, including their harness and unwind runtime. The translator's
/// prebuilt wasm sysroot has neither those crates nor the VM's MIR profile.
pub fn test_sysroot(tool: &str, target: &str) -> Result<PathBuf, String> {
	resolve_cached(
		tool,
		target,
		"-Zbuild-std=core,alloc,std,test,panic_unwind",
		r#"profile.dev.rustflags = ["-Zalways-encode-mir", "-Zmir-opt-level=0"]"#,
	)
}

fn resolve_cached(tool: &str, target: &str, crates: &str, profile: &str) -> Result<PathBuf, String> {
	let toolchain = Toolchain::resolve(tool)?;
	let rustc = toolchain.bin("rustc");
	let version = Command::new(&rustc)
		.arg("-vV")
		.output()
		.map_err(|err| format!("running {}: {err}", rustc.display()))?;
	if !version.status.success() {
		return Err(format!(
			"{} -vV failed: {}",
			rustc.display(),
			String::from_utf8_lossy(&version.stderr)
		));
	}
	let parts: [&[u8]; 4] = [
		&version.stdout,
		target.as_bytes(),
		crates.as_bytes(),
		profile.as_bytes(),
	];
	let key = format!("{target}-{:016x}", fnv(&parts));
	let cache = cache_dir()?;
	cached(&cache, &key, target, |staged| {
		eprintln!(
			"{tool}: checking std for {target} with its MIR, once for this toolchain, into {}",
			cache.join(&key).display()
		);
		build(&toolchain, target, staged, crates, profile)
	})
}

/// The directory of std's metadata for `target` in the sysroot `dir`.
fn lib(dir: &Path, target: &str) -> PathBuf {
	dir.join("lib/rustlib").join(target).join("lib")
}

/// The user's cache of sysroots: under `XDG_CACHE_HOME` or `~/.cache` on Linux and other
/// Unix, `~/Library/Caches` on macOS, and `%LOCALAPPDATA%` on Windows.
fn cache_dir() -> Result<PathBuf, String> {
	let var = |name: &str| {
		std::env::var_os(name)
			.filter(|value| !value.is_empty())
			.map(PathBuf::from)
	};
	let base = if cfg!(windows) {
		var("LOCALAPPDATA").ok_or("LOCALAPPDATA is unset, which names the cache directory")?
	} else if cfg!(target_os = "macos") {
		std::env::home_dir()
			.ok_or("no home directory holds the cache directory")?
			.join("Library/Caches")
	} else {
		match var("XDG_CACHE_HOME").filter(|dir| dir.is_absolute()) {
			Some(dir) => dir,
			None => std::env::home_dir()
				.ok_or("no home directory holds the cache directory")?
				.join(".cache"),
		}
	};
	Ok(base.join("rust2/sysroot"))
}

/// The sysroot `key` in `cache`, holding std for `target`, made by `build` into a staged
/// directory if missing. One process builds it while others wait on its lock, and it appears
/// whole or not at all: staged inside `cache`, on the same filesystem, and renamed into place.
fn cached(
	cache: &Path,
	key: &str,
	target: &str,
	build: impl FnOnce(&Path) -> Result<(), String>,
) -> Result<PathBuf, String> {
	let dir = cache.join(key);
	if lib(&dir, target).is_dir() {
		return Ok(dir);
	}
	std::fs::create_dir_all(cache).map_err(|err| format!("creating {}: {err}", cache.display()))?;
	let tag = cache.join("CACHEDIR.TAG");
	if !tag.is_file() {
		write(&tag, CACHEDIR_TAG)?;
	}
	let lock_path = cache.join(format!("{key}.lock"));
	// Not truncated: on Windows, another process may hold the lock this one waits for.
	let lock = std::fs::OpenOptions::new()
		.create(true)
		.write(true)
		.truncate(false)
		.open(&lock_path)
		.map_err(|err| format!("creating {}: {err}", lock_path.display()))?;
	// Released as `lock` drops, once the sysroot is in place or its build failed.
	lock.lock()
		.map_err(|err| format!("locking {}: {err}", lock_path.display()))?;
	if lib(&dir, target).is_dir() {
		return Ok(dir);
	}
	// What a build that died left, which only the lock's holder writes.
	let staging = cache.join(format!("{key}.staging"));
	remove(&staging)?;
	let staged = staging.join("sysroot");
	std::fs::create_dir_all(&staged).map_err(|err| format!("creating {}: {err}", staged.display()))?;
	let built = build(&staged).and_then(|()| match lib(&staged, target).is_dir() {
		true => std::fs::rename(&staged, &dir)
			.map_err(|err| format!("renaming {} to {}: {err}", staged.display(), dir.display())),
		false => Err(format!("the build of {key} wrote no std for {target}")),
	});
	remove(&staging)?;
	built.map(|()| dir)
}

/// Check std for `target` with `profile` and `toolchain`'s own cargo and rustc, offline from
/// its vendored sources, and put its metadata in the sysroot `staged`. Every setting of the
/// caller's that would change what rustc compiles is dropped: the environment's wrappers,
/// flags, and profiles, its cargo home and target directory, and every cargo config above the
/// cache, as cargo runs from the filesystem's root, so the key names all that went in.
fn build(toolchain: &Toolchain, target: &str, staged: &Path, crates: &str, profile: &str) -> Result<(), String> {
	let work = staged.with_file_name("work");
	let src = work.join("src");
	std::fs::create_dir_all(&src).map_err(|err| format!("creating {}: {err}", src.display()))?;
	write(
		&work.join("Cargo.toml"),
		// A workspace of its own, wherever the cache is.
		"[package]\nname = \"sysroot\"\nversion = \"0.0.0\"\nedition = \"2024\"\n\n[workspace]\n",
	)?;
	write(&src.join("lib.rs"), "")?;
	let vendor = toolchain.root().join("lib/rustlib/src/rust/library/vendor");
	let mut cmd = Command::new(toolchain.bin("cargo"));
	for (key, _) in std::env::vars_os() {
		let key = key.to_string_lossy();
		if key.starts_with("CARGO_")
			|| key.starts_with("RUSTC")
			|| key.contains("RUSTFLAGS")
			|| key == "RUSTUP_TOOLCHAIN"
		{
			cmd.env_remove(&*key);
		}
	}
	let root = work.ancestors().last().expect("an absolute path has a root");
	cmd.current_dir(root)
		.env("CARGO_HOME", work.join("cargo-home"))
		.env("CARGO_TARGET_DIR", work.join("target"))
		.env("RUSTC", toolchain.bin("rustc"))
		// Empty, which overrides a config's: cargo's flags are the profile's alone, and no
		// wrapper caches what compiles with another key.
		.env("CARGO_ENCODED_RUSTFLAGS", "")
		.env("RUSTC_WRAPPER", "")
		.env("RUSTC_WORKSPACE_WRAPPER", "")
		.env("CARGO_UNSTABLE_PROFILE_RUSTFLAGS", "true")
		.args(["check", "--quiet", "--offline", "--target", target, crates])
		.arg("--manifest-path")
		.arg(work.join("Cargo.toml"))
		.args(["--config", "source.crates-io.replace-with = 'vendored'"])
		.arg("--config")
		.arg(format!("source.vendored.directory = {}", toml_string(&vendor)?));
	cmd.args(config_args(profile));
	let output = cmd.output().map_err(|err| format!("running cargo: {err}"))?;
	if !output.status.success() {
		return Err(format!(
			"checking std for {target} failed ({}):\n{}",
			output.status,
			String::from_utf8_lossy(&output.stderr).trim()
		));
	}
	let lib = lib(staged, target);
	std::fs::create_dir_all(&lib).map_err(|err| format!("creating {}: {err}", lib.display()))?;
	// Wherever cargo's layout puts each crate's metadata under the target's directory.
	let mut dirs = vec![work.join("target").join(target)];
	let mut core = false;
	while let Some(dir) = dirs.pop() {
		for entry in std::fs::read_dir(&dir).map_err(|err| format!("reading {}: {err}", dir.display()))? {
			let entry = entry.map_err(|err| format!("reading {}: {err}", dir.display()))?;
			let path = entry.path();
			let name = entry.file_name().to_string_lossy().into_owned();
			if entry
				.file_type()
				.map_err(|err| format!("reading {}: {err}", path.display()))?
				.is_dir()
			{
				dirs.push(path);
			} else if name.starts_with("lib") && name.ends_with(".rmeta") && !name.starts_with("libsysroot-") {
				std::fs::copy(&path, lib.join(&name)).map_err(|err| format!("copying {}: {err}", path.display()))?;
				core |= name.starts_with("libcore-");
			}
		}
	}
	match core {
		true => Ok(()),
		false => Err(format!(
			"checking std for {target} wrote no core under {}",
			work.join("target").display()
		)),
	}
}

/// `path` as a TOML basic string, which cargo's `--config` reads, escaping what such a string
/// cannot hold as is: a Windows path's backslashes, quotes, and control characters.
fn toml_string(path: &Path) -> Result<String, String> {
	let text = path
		.to_str()
		.ok_or_else(|| format!("{} is not UTF-8", path.display()))?;
	let mut out = String::with_capacity(text.len() + 2);
	out.push('"');
	for ch in text.chars() {
		match ch {
			'"' => out.push_str("\\\""),
			'\\' => out.push_str("\\\\"),
			ch if ch.is_control() => out.push_str(&format!("\\u{:04X}", u32::from(ch))),
			ch => out.push(ch),
		}
	}
	out.push('"');
	Ok(out)
}

/// FNV-1a over `parts`, each ended by its length, which is the same on every host and build:
/// a key names the same sysroot to every launcher.
fn fnv(parts: &[&[u8]]) -> u64 {
	let mut hash = Fnv::new();
	for part in parts {
		hash.part(part);
	}
	hash.finish()
}

struct Fnv(u64);

impl Fnv {
	fn new() -> Self {
		Self(0xcbf2_9ce4_8422_2325)
	}

	fn bytes(&mut self, bytes: &[u8]) {
		for byte in bytes {
			self.0 ^= u64::from(*byte);
			self.0 = self.0.wrapping_mul(0x0000_0100_0000_01b3);
		}
	}

	fn part(&mut self, bytes: &[u8]) {
		self.bytes(bytes);
		self.bytes(&(bytes.len() as u64).to_le_bytes());
	}

	fn finish(self) -> u64 {
		self.0
	}
}

fn write(path: &Path, text: &str) -> Result<(), String> {
	std::fs::write(path, text).map_err(|err| format!("writing {}: {err}", path.display()))
}

fn remove(dir: &Path) -> Result<(), String> {
	match std::fs::remove_dir_all(dir) {
		Err(err) if err.kind() != std::io::ErrorKind::NotFound => Err(format!("removing {}: {err}", dir.display())),
		_ => Ok(()),
	}
}
