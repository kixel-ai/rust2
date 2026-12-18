//! Swift dependencies shared by the fixture tests and the stand-in's callers.

use std::fs::{self, File};
use std::io::{self, Error};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

const MODULES: [&str; 3] = ["InternalCollectionsUtilities", "SpanPreview", "BasicContainers"];

/// Set the deployment target on Apple hosts, leaving other toolchains at their default.
pub fn swift_target(cmd: &mut Command, macos: u8) {
	if cfg!(target_os = "macos") {
		let arch = match std::env::consts::ARCH {
			"aarch64" => "arm64",
			arch => arch,
		};
		cmd.arg("-target").arg(format!("{arch}-apple-macos{macos}"));
	}
}

/// Build the pinned modules once per compiler and source and return their static libraries.
pub fn swift_libs(ffi: &Path) -> io::Result<Vec<PathBuf>> {
	let target = ffi.join("target");
	fs::create_dir_all(&target)?;
	// Nextest's own per-run lock cannot serialize a concurrent xtask build.
	let lock = File::options()
		.create(true)
		.write(true)
		.truncate(false)
		.open(target.join("swift.lock"))?;
	lock.lock()?;
	let version = Command::new("swiftc").arg("--version").output()?;
	if !version.status.success() {
		return Err(Error::other(format!(
			"swiftc --version: {}",
			String::from_utf8_lossy(&version.stderr)
		)));
	}
	let compiler = [version.stdout, version.stderr].concat();
	let pins: toml::Table = toml::from_str(&fs::read_to_string(ffi.join("../moq.toml"))?).map_err(Error::other)?;
	let rev = pins
		.get("swift_collections_rev")
		.and_then(toml::Value::as_str)
		.filter(|rev| rev.len() == 40 && rev.bytes().all(|b| b.is_ascii_hexdigit()))
		.ok_or_else(|| Error::other("moq.toml: expected a full swift_collections_rev"))?;
	let collections = target.join("swift-collections");
	let build = collections.join("build");
	let mut key = compiler.clone();
	key.extend_from_slice(rev.as_bytes());
	if !fresh(&build, &key, &MODULES)? {
		let src = collections.join("src");
		checkout(&src, rev)?;
		build_collections(ffi, &src, &build)?;
		fs::write(build.join("stamp"), key)?;
	}

	let std = target.join("swift-std");
	// Keep this module map out of swift-std's subdirectories: clang would import it
	// twice when a consumer also searches the export's include/rust2.
	let c = target.join("swift-std-c");
	let src = ffi.join("swift/runtime/std.swift");
	let header = ffi.join("c/runtime/std.h");
	let map = ffi.join("swift/runtime/module.modulemap");
	let mut key = compiler;
	for path in [&src, &header, &map] {
		let bytes = fs::read(path)?;
		key.extend_from_slice(&bytes.len().to_le_bytes());
		key.extend(bytes);
	}
	if !fresh(&std, &key, &["Rust2Std"])? || !c.join("module.modulemap").is_file() || !c.join("std.h").is_file() {
		reset(&std)?;
		reset(&c)?;
		fs::copy(header, c.join("std.h"))?;
		fs::copy(map, c.join("module.modulemap"))?;
		let mut cmd = module("Rust2Std", &std);
		cmd.args(["-warnings-as-errors", "-I"]).arg(&c).arg(&src);
		compile(ffi, &mut cmd, &[&src, &c], &std)?;
		fs::write(std.join("stamp"), key)?;
	}
	Ok(["BasicContainers", "InternalCollectionsUtilities", "SpanPreview"]
		.iter()
		.map(|name| build.join(format!("lib{name}.a")))
		.chain([std.join("libRust2Std.a")])
		.collect())
}

fn fresh(out: &Path, key: &[u8], modules: &[&str]) -> io::Result<bool> {
	let stamp = out.join("stamp");
	Ok(stamp.try_exists()?
		&& fs::read(stamp)? == key
		&& modules.iter().all(|name| {
			out.join(format!("lib{name}.a")).is_file() && out.join(format!("{name}.swiftmodule")).is_file()
		}))
}

fn reset(out: &Path) -> io::Result<()> {
	if out.try_exists()? {
		fs::remove_dir_all(out)?;
	}
	fs::create_dir_all(out)
}

fn run(cmd: &mut Command) -> io::Result<()> {
	let status = cmd
		.status()
		.map_err(|e| Error::new(e.kind(), format!("{cmd:?}: {e}")))?;
	if !status.success() {
		return Err(Error::other(format!("{cmd:?}: {status}")));
	}
	Ok(())
}

fn compile(ffi: &Path, cmd: &mut Command, inputs: &[&Path], out: &Path) -> io::Result<()> {
	if let Some(mut wrapped) = super::foreign(cmd, ffi.parent().unwrap_or(ffi), inputs, &[out]) {
		run(&mut wrapped)
	} else {
		run(cmd)
	}
}

fn module(name: &str, out: &Path) -> Command {
	let mut cmd = Command::new("swiftc");
	swift_target(&mut cmd, 13);
	cmd.args([
		"-swift-version",
		"6",
		"-O",
		"-parse-as-library",
		"-module-name",
		name,
		// Source info embeds the original checkout and is not consumed by these builds.
		"-avoid-emit-module-source-info",
		"-emit-module",
		"-emit-module-path",
	])
	.arg(out.join(format!("{name}.swiftmodule")))
	.args(["-emit-library", "-static", "-o"])
	.arg(out.join(format!("lib{name}.a")));
	cmd
}

fn checkout(src: &Path, rev: &str) -> io::Result<()> {
	if !src.join(".git").try_exists()? {
		run(Command::new("git").args(["init", "--quiet"]).arg(src))?;
	}
	let git = || {
		let mut cmd = Command::new("git");
		cmd.current_dir(src);
		cmd
	};
	if !git()
		.env("GIT_NO_LAZY_FETCH", "1")
		.args(["cat-file", "-e", &format!("{rev}^{{commit}}")])
		.stderr(Stdio::null())
		.status()?
		.success()
	{
		run(git().args([
			"fetch",
			"--quiet",
			"--depth=1",
			"--no-tags",
			"https://github.com/apple/swift-collections",
			rev,
		]))?;
	}
	run(git().args(["checkout", "--quiet", "--detach", rev]))
}

fn build_collections(ffi: &Path, src: &Path, out: &Path) -> io::Result<()> {
	reset(out)?;
	let manifest = fs::read_to_string(src.join("Package@swift-6.2.swift"))?;
	let macros = manifest
		.lines()
		.filter_map(|line| {
			let line = line.trim().trim_end_matches(',').strip_prefix("\"SwiftStdlib ")?;
			let (version, value) = line.split_once("\":")?;
			let value = value.trim().strip_prefix('"')?.strip_suffix('"')?;
			Some(format!("AvailabilityMacro=SwiftStdlib {version}: {value}"))
		})
		.collect::<Vec<_>>();
	if macros.is_empty() {
		return Err(Error::other(
			"swift-collections: missing SwiftStdlib availability macros",
		));
	}
	for name in MODULES {
		// Each module owns a fresh tree. The preceding modules stay read-only on -I.
		let stage = out.with_file_name("module");
		reset(&stage)?;
		let mut cmd = module(name, &stage);
		cmd.args(["-package-name", "swift_collections", "-I"])
			.arg(out)
			.args(["-enable-upcoming-feature", "MemberImportVisibility"]);
		for feature in [
			"BuiltinModule",
			"Lifetimes",
			"InoutLifetimeDependence",
			"AddressableParameters",
			"AddressableTypes",
		]
		.into_iter()
		.chain(macros.iter().map(String::as_str))
		{
			cmd.args(["-enable-experimental-feature", feature]);
		}
		let mut files = Vec::new();
		sources(&src.join("Sources").join(name), &mut files)?;
		files.sort();
		cmd.args(&files);
		compile(ffi, &mut cmd, &[&src.join("Sources").join(name), out], &stage)?;
		for entry in fs::read_dir(&stage)? {
			let entry = entry?;
			fs::rename(entry.path(), out.join(entry.file_name()))?;
		}
	}
	Ok(())
}

fn sources(dir: &Path, files: &mut Vec<PathBuf>) -> io::Result<()> {
	for entry in fs::read_dir(dir)? {
		let entry = entry?;
		if entry.file_type()?.is_dir() {
			sources(&entry.path(), files)?;
		} else if entry.path().extension().is_some_and(|ext| ext == "swift") {
			files.push(entry.path());
		}
	}
	Ok(())
}
