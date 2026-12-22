//! Build and run the stand-in's C caller, reusing a link only while all its inputs still match.

use std::fs::{self, File};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::process::Command;

use super::both;
use super::native::CXXFLAGS;
use crate::project::output;
use crate::toolchain::{Repo, Toolchain::Nightly, exe, find};
use crate::{Error, Result, run, show, status};
use sha2::{Digest, Sha256};

#[cfg(test)]
mod test;

pub fn test(repo: &Repo) -> Result<()> {
	both(|| cpp_floor(repo), || caller(repo))
}

/// `moq.cpp` compiles with GCC 13, the oldest GCC the C++ header supports, which the Linux dev
/// shell's `RUST2_GCC13` names. Optimized, as some of its warnings need.
fn cpp_floor(repo: &Repo) -> Result<()> {
	if !cfg!(target_os = "linux") {
		return Ok(());
	}
	let gcc = std::env::var_os("RUST2_GCC13")
		.ok_or_else(|| Error::msg("RUST2_GCC13 is unset: run this in the dev shell".into()))?;
	run(repo
		.command(Nightly, gcc)?
		.current_dir(repo.root().join("ffi"))
		.args(CXXFLAGS)
		.args(["-O2", "-I", "target/check/moq/include", "-c", "moq/moq.cpp"])
		.args(["-o", "target/moq-cpp-gcc13.o"]))
}

fn caller(repo: &Repo) -> Result<()> {
	let dir = repo.root().join("ffi");
	// Exercise Kotlin glue, with c keeping the functions Kotlin leaves out.
	let mut build = repo.cargo(Nightly)?;
	build
		.current_dir(&dir)
		.env("CARGO_TARGET_DIR", dir.join("target/check/moq/target"))
		.env("RUSTFLAGS", RUSTFLAGS)
		.args([
			"rustc",
			"--color=never",
			"--locked",
			"--quiet",
			"--manifest-path",
			"target/check/moq/Cargo.toml",
			"--lib",
			"--crate-type",
			"staticlib",
			"--features",
			"kotlin,c",
		]);
	let native = native(&mut build, None)?;
	let (cc, lib) = if cfg!(windows) {
		let clang = std::env::var_os("RUST2_CLANG")
			.ok_or_else(|| Error::msg("RUST2_CLANG is unset: run within mise.windows.toml".into()))?;
		(
			PathBuf::from(clang).with_file_name("clang.exe"),
			"target/check/moq/target/debug/moq.lib",
		)
	} else {
		(
			find("cc", std::env::var_os("PATH").as_deref())?,
			"target/check/moq/target/debug/libmoq.a",
		)
	};
	let program = dir.join("target").join(exe("moq-c-test"));
	let mut link = repo.command(Nightly, &cc)?;
	link.current_dir(&dir)
		.args(cfg!(windows).then_some("-fms-runtime-lib=dll"))
		.args([
			"-std=c11",
			"-pedantic",
			"-Wall",
			"-Wextra",
			"-Werror",
			"-I",
			"target/check/moq/include",
			"moq/moq.c",
			lib,
		]);
	for arg in native.split_whitespace() {
		if cfg!(windows) {
			link.arg(format!("-Wl,{arg}"));
		} else {
			link.arg(arg);
		}
	}
	link.arg("-o").arg(&program);
	let stamp = dir.join("target/moq-c-test.stamp");
	let version = output(repo.command(Nightly, cc)?.arg("--version"))?;
	let key = link_key(&dir, &link, &version, lib)?;
	let fingerprint = || {
		let mut digest = key.clone();
		hash(&mut digest, &program)?;
		Ok::<_, Error>(digest.finalize().to_vec())
	};
	if !program.try_exists()? || !stamp.try_exists()? || fs::read(&stamp)? != fingerprint()? {
		if stamp.try_exists()? {
			fs::remove_file(&stamp)?;
		}
		run(&mut link)?;
		fs::write(stamp, fingerprint()?)?;
	}
	run(repo.command(Nightly, program)?.current_dir(dir))
}

fn link_key(dir: &Path, link: &Command, version: &[u8], lib: &str) -> Result<Sha256> {
	let mut digest = Sha256::new();
	digest.update(version);
	digest.update(show(link));
	let mut dirs = vec![dir.join("target/check/moq/include")];
	while let Some(dir) = dirs.pop() {
		let mut files = fs::read_dir(dir)?.collect::<std::io::Result<Vec<_>>>()?;
		files.sort_by_key(|file| file.file_name());
		for file in files {
			if file.file_type()?.is_dir() {
				dirs.push(file.path());
			} else {
				hash(&mut digest, &file.path())?;
			}
		}
	}
	for file in ["moq/moq.c", "tests/thread.h", lib] {
		hash(&mut digest, &dir.join(file))?;
	}
	Ok(digest)
}

fn hash(digest: &mut Sha256, path: &Path) -> Result<()> {
	digest.update(path.as_os_str().as_encoded_bytes());
	let mut file = File::open(path)?;
	digest.update(file.metadata()?.len().to_le_bytes());
	let mut buf = [0; 65536];
	loop {
		let n = file.read(&mut buf)?;
		if n == 0 {
			return Ok(());
		}
		digest.update(&buf[..n]);
	}
}

/// Flags every crate of a stand-in build takes. A `--print` here would bypass mbx for each dependency.
pub const RUSTFLAGS: &str = "-D recursion_depth_exceeding_limit";

/// Run a `cargo rustc --lib` build and capture its linker arguments, including from a fresh Cargo replay.
pub fn native(build: &mut Command, save: Option<&Path>) -> Result<String> {
	build.args(["--", "--print=native-static-libs"]);
	eprintln!("{}", show(build));
	let result = build.output()?;
	std::io::stderr().write_all(&result.stderr)?;
	std::io::stdout().write_all(&result.stdout)?;
	status(build, result.status)?;
	let log = [result.stderr, result.stdout].concat();
	let log = String::from_utf8_lossy(&log);
	let native = log
		.lines()
		.find_map(|line| line.strip_prefix("note: native-static-libs: "))
		.ok_or_else(|| Error::msg("rustc reported no native-static-libs".into()))?;
	if let Some(dir) = save {
		fs::write(dir.join("moq-build.log"), log.as_bytes())?;
		fs::write(dir.join("moq-native"), format!("{native}\n"))?;
	}
	Ok(native.to_owned())
}
