//! Each release check's command, on the same inputs, against what the Python it replaced printed.
//!
//! `checks/*.txt` hold the exit status and output `ffi/release/package.py` gave at e8150066fe, the
//! last commit holding these commands there, so an intended change to one is an edit to its file.
//! `checks/api.json` is a real export, of `ffi/tests/fixtures.rs`' `lock` crate, of these languages.

use std::io::Write;
use std::path::Path;
use std::process::Command;

use serde_json::{Value, json};
use tempfile::TempDir;

/// A directory a case's inputs lie in and its command runs in, so no output names a path outside it.
struct Case {
	name: &'static str,
	dir: TempDir,
}

impl Case {
	fn new(name: &'static str) -> Self {
		let dir = tempfile::tempdir().unwrap();
		Self { name, dir }
	}

	fn path(&self) -> &Path {
		self.dir.path()
	}

	fn write(&self, path: &str, contents: impl AsRef<[u8]>) {
		let path = self.path().join(path);
		std::fs::create_dir_all(path.parent().unwrap()).unwrap();
		std::fs::write(path, contents).unwrap();
	}

	fn run(&self, args: &[&str]) {
		self.run_with(args, |_| {});
	}

	/// Run a command, with its environment as `setup` leaves it, and compare what it did.
	fn run_with(&self, args: &[&str], setup: impl FnOnce(&mut Command)) {
		let mut command = Command::new(env!("CARGO_BIN_EXE_rust2-pack"));
		command
			.args(args)
			.current_dir(self.path())
			.env("SOURCE_DATE_EPOCH", "1700000000");
		command.env_remove("RUST_BACKTRACE").env_remove("RUST_LIB_BACKTRACE");
		setup(&mut command);
		let output = command.output().unwrap();
		let text = |bytes: Vec<u8>| String::from_utf8(bytes).unwrap().replace("\r\n", "\n");
		// How anyhow opens an error, and Python's `SystemExit` doesn't.
		let stderr = text(output.stderr);
		let stderr = stderr.strip_prefix("Error: ").unwrap_or(&stderr);
		let actual = format!(
			"exit {}\n--- stdout\n{}--- stderr\n{stderr}",
			output.status.code().unwrap(),
			text(output.stdout)
		);
		let path = format!("tests/checks/{}.txt", self.name);
		let expected = std::fs::read_to_string(&path).unwrap_or_else(|error| panic!("{path}: {error}"));
		assert!(
			actual == expected,
			"{path} expects\n{expected}\nbut the command gave\n{actual}"
		);
	}
}

/// What the build `one` or `two` holds.
fn pick<T>(build: &str, one: T, two: T) -> T {
	if build == "one" { one } else { two }
}

/// Bytes no compressor shrinks, the same on every run.
fn noise(length: usize) -> Vec<u8> {
	let mut state = 0x9e37_79b9_7f4a_7c15_u64;
	std::iter::repeat_with(|| {
		state ^= state << 13;
		state ^= state >> 7;
		state ^= state << 17;
		state.to_le_bytes()
	})
	.flatten()
	.take(length)
	.collect()
}

/// A file in an archive: its name, bytes, permissions, and time.
#[derive(Clone, Copy)]
struct File<'a>(&'a str, &'a [u8], u32, u32);

fn zip(files: &[File]) -> Vec<u8> {
	let mut zip = zip::ZipWriter::new(std::io::Cursor::new(Vec::new()));
	for &File(name, data, mode, day) in files {
		let options = zip::write::SimpleFileOptions::default()
			.compression_method(zip::CompressionMethod::Stored)
			.last_modified_time(zip::DateTime::from_date_and_time(2023, 11, day as u8, 22, 13, 20).unwrap())
			.unix_permissions(mode);
		zip.start_file(name, options).unwrap();
		zip.write_all(data).unwrap();
	}
	zip.finish().unwrap().into_inner()
}

/// A gzipped tarball, a file of mode 0o777 being a symlink to its contents.
fn tgz(files: &[File]) -> Vec<u8> {
	let gzip = flate2::write::GzEncoder::new(Vec::new(), flate2::Compression::fast());
	let mut tar = tar::Builder::new(gzip);
	for &File(name, data, mode, day) in files {
		let mut header = tar::Header::new_gnu();
		header.set_mode(mode);
		header.set_mtime(1_700_000_000 + u64::from(day));
		header.set_uid(0);
		header.set_gid(0);
		header.set_username("root").unwrap();
		if mode == 0o777 {
			header.set_entry_type(tar::EntryType::Symlink);
			header.set_size(0);
			let target = std::str::from_utf8(data).unwrap();
			tar.append_link(&mut header, name, target).unwrap();
		} else {
			header.set_size(data.len() as u64);
			tar.append_data(&mut header, name, data).unwrap();
		}
	}
	tar.into_inner().unwrap().finish().unwrap()
}

/// An object archive of members, each its header's name field, bytes, and time.
fn ar(members: &[(&str, &[u8], u32)]) -> Vec<u8> {
	let mut out = b"!<arch>\n".to_vec();
	for (name, data, time) in members {
		writeln!(
			out,
			"{name:<16}{time:<12}{:<6}{:<6}{:<8}{:<10}`",
			0,
			0,
			100644,
			data.len()
		)
		.unwrap();
		out.extend_from_slice(data);
		out.extend(std::iter::repeat_n(b'\n', data.len() % 2));
	}
	out
}

/// GNU's long names, which end in a slash and newline: `/0` and `/30` name the two objects.
const GNU_NAMES: &[u8] = b"moq_net-0a1b2c3d.long.rcgu.o/\nmoq_mux-4e5f6a7b.long.rcgu.o/\n";

fn gnu(first: &[u8], second: &[u8]) -> Vec<u8> {
	ar(&[
		("/", b"\0\0\0\x01symbols", 0),
		("//", GNU_NAMES, 0),
		("/0", first, 0),
		("/30", second, 0),
		("short.o/", b"after the long names", 0),
	])
}

/// BSD's long names, each padded in the first bytes of its member's data.
fn bsd(first: &[u8], last: &[u8]) -> Vec<u8> {
	let named = |name: &[u8], data: &[u8]| [name, data].concat();
	ar(&[
		("#1/20", &named(b"__.SYMDEF SORTED\0\0\0\0", b"table"), 0),
		("#1/28", &named(b"moq_net-0a1b2c3d.rcgu.o\0\0\0\0\0", first), 0),
		("#1/28", &named(b"moq_net-0a1b2c3d.rcgu.o\0\0\0\0\0", last), 0),
		("short.o", b"after the long names", 0),
	])
}

/// COFF's long names, which end in NUL.
fn coff(data: &[u8]) -> Vec<u8> {
	ar(&[
		("//", b"api.long-object-name.obj\0other-long-name.obj\0", 0),
		("/0", data, 0),
		("/25", b"same", 0),
	])
}

/// Every kind of package a build writes, one at each path `same` compares.
const PACKAGES: [&str; 22] = [
	"wheels/moq-1.whl",
	"sdist/moq-1.tar.gz",
	"static/aarch64-apple-ios/libmoq.a",
	"go/libmoq_linux_amd64.a",
	"moq.dev/moq/@v/list",
	"moq.dev/moq/@v/v1.0.0.info",
	"moq.dev/moq/@v/v1.0.0.mod",
	"moq.dev/moq/@v/v1.0.0.zip",
	"c/moq-linux.tar.gz",
	"c/moq-windows.zip",
	"android/arm64-v8a/libmoq.so",
	"android-symbols/arm64-v8a/libmoq.so",
	"default/android/x86_64/libmoq.so",
	"default/android-symbols/x86_64/libmoq.so",
	"default/jvm/linux-x86-64/libmoq.so",
	"jvm/darwin-aarch64/libmoq",
	"symbols/moq.zip",
	"maven/dev/moq/moq/1.0.0/moq-1.0.0.aar",
	"maven/dev/moq/moq/1.0.0/moq-1.0.0.jar",
	"kixel-ai-moq-1.0.0.tgz",
	"std/rust2-std-1.0.0.tgz",
	"moq.cdx.json",
];

/// What a build writes that is no package, or lies where none does.
const OTHERS: [&str; 9] = [
	"static/libmoq.a",
	"wheels/moq.txt",
	"wheels/old/moq-1.whl",
	"std-maven/ai/kixel/rust2-std-1.0.0.jar",
	"maven/README",
	"check/check.ts",
	"check/other.tgz",
	"npm/package.json",
	"npm/moq.cdx.json",
];

#[test]
fn same_passes_equal_packages() {
	let case = Case::new("same-equal");
	for path in PACKAGES {
		case.write(&format!("one/{path}"), path);
		case.write(&format!("two/{path}"), path);
	}
	// Neither what differs outside the packages nor what one build alone holds there.
	for path in OTHERS {
		case.write(&format!("one/{path}"), "one");
	}
	case.write("two/static/libmoq.a", "two");
	case.run(&["same", "one", "two"]);
}

#[test]
fn same_names_each_differing_package() {
	let case = Case::new("same-names");
	for path in PACKAGES {
		// Contents no archive reader is asked about.
		let archive = [".whl", ".gz", ".a", ".zip", ".aar", ".jar", ".tgz"]
			.iter()
			.any(|end| path.ends_with(end));
		case.write(&format!("one/{path}"), "one");
		case.write(&format!("two/{path}"), if archive { "one" } else { "two" });
	}
	case.run(&["same", "one", "two"]);
}

#[test]
fn same_refuses_other_packages() {
	let case = Case::new("same-lacking");
	case.write("one/wheels/moq-1.whl", "");
	case.write("one/moq.tgz", "");
	case.write("two/moq.tgz", "");
	case.run(&["same", "one", "two"]);
}

#[test]
fn same_refuses_no_packages() {
	let case = Case::new("same-none");
	case.write("one/README", "");
	case.write("two/README", "");
	case.run(&["same", "one", "two"]);
}

#[test]
fn same_shows_what_differs_in_a_zip() {
	let case = Case::new("same-zip");
	let entries = |build: &str| {
		let mut files = vec![
			File("moq/same.py", b"same", 0o644, 14),
			// As many bytes, whose hash alone tells them apart.
			File("moq/content.py", pick(build, b"abc", b"abd"), 0o644, 14),
			File("moq/mode.py", b"mode", pick(build, 0o644, 0o755), 14),
			File("moq/time.py", b"time", 0o644, pick(build, 14, 15)),
		];
		files.push(File(pick(build, "moq/first.py", "moq/second.py"), b"alone", 0o644, 14));
		files
	};
	for build in ["one", "two"] {
		let files = entries(build);
		for path in [
			"wheels/moq-1.whl",
			"moq.dev/moq/@v/v1.0.0.zip",
			"symbols/moq.zip",
			"maven/dev/moq/moq/1.0.0/moq-1.0.0.aar",
			"maven/dev/moq/moq/1.0.0/moq-1.0.0.jar",
		] {
			case.write(&format!("{build}/{path}"), zip(&files));
		}
		let library = coff(pick(build, b"abc", b"abd"));
		let files = [File("moq/lib/moq.lib", &library, 0o644, 14)];
		case.write(&format!("{build}/c/moq-windows.zip"), zip(&files));
	}
	case.run(&["same", "one", "two"]);
}

#[test]
fn same_shows_what_differs_in_a_tarball() {
	let case = Case::new("same-tar");
	for build in ["one", "two"] {
		let library = gnu(pick(build, b"first object", b"first change"), b"second object");
		let long = format!("moq/{}/content.py", "directory/".repeat(12));
		let files = [
			File("moq/same.py", b"same", 0o644, 0),
			File(&long, pick(build, b"abc", b"abd"), 0o644, 0),
			File("moq/mode.py", b"mode", pick(build, 0o644, 0o755), 0),
			File("moq/time.py", b"time", 0o644, pick(build, 0, 1)),
			File("moq/link.so", pick(build, b"libmoq.so.1", b"libmoq.so.2"), 0o777, 0),
			File("moq/lib/libmoq.a", &library, 0o644, 0),
			File(pick(build, "moq/first.py", "moq/second.py"), b"alone", 0o644, 0),
		];
		for path in [
			"sdist/moq-1.tar.gz",
			"c/moq-linux.tar.gz",
			"moq.tgz",
			"std/rust2-std-1.0.0.tgz",
		] {
			case.write(&format!("{build}/{path}"), tgz(&files));
		}
	}
	case.run(&["same", "one", "two"]);
}

#[test]
fn same_shows_what_differs_in_a_static_library() {
	let case = Case::new("same-ar");
	let long = noise(200);
	let mut changed = long.clone();
	changed[100] ^= 1;
	// A member before, at, and after each long name.
	case.write("one/static/linux/libmoq.a", gnu(b"first object", &long));
	case.write("two/static/linux/libmoq.a", gnu(b"first object", &changed));
	case.write(
		"one/static/apple/libmoq.a",
		bsd(b"first object", b"a second of its name"),
	);
	case.write(
		"two/static/apple/libmoq.a",
		bsd(b"first object", b"a changed one, longer"),
	);
	case.write("one/static/mingw/libmoq.a", coff(b"abc"));
	case.write("two/static/mingw/libmoq.a", coff(b"abcd"));
	case.write(
		"one/go/libmoq_linux_amd64.a",
		ar(&[("a.o/", b"same", 0), ("b.o/", b"alone", 0), ("c.o/", b"time", 0)]),
	);
	case.write(
		"two/go/libmoq_linux_amd64.a",
		ar(&[("a.o/", b"same", 0), ("c.o/", b"time", 5), ("d.o/", b"alone", 0)]),
	);
	case.run(&["same", "one", "two"]);
}

#[test]
fn sizes_reports_each_package_and_library() {
	let case = Case::new("sizes-npm");
	let library = noise(1 << 20);
	case.write(
		"a.aar",
		zip(&[
			File("jni/x86_64/libmoq.so", &library, 0o644, 14),
			File("jni/x86_64/libmoq.so.xz", &library[..300_000], 0o644, 14),
			File("classes.jar", b"x", 0o644, 14),
		]),
	);
	let half = [&library[..], &vec![0; 1 << 20]].concat();
	case.write(
		"b.tgz",
		tgz(&[
			File("package/libs/android/x86/libmoq.a", &half, 0o644, 0),
			File("package/libs/link.so", b"libmoq.a", 0o777, 0),
			File("package/readme.md", &library[..500_000], 0o644, 0),
		]),
	);
	case.write("libmoq.so.1.2", &half);
	// A directory counts whole, with the libraries in its files and in the packages it holds.
	case.write("pkg/moq.dll", &library[..700_000]);
	case.write(
		"pkg/nested/c.whl",
		zip(&[File("moq/moq.pyd", &library[..400_000], 0o644, 14)]),
	);
	case.write("pkg/readme", b"hi");
	case.run(&[
		"sizes",
		"--title",
		"All",
		"--registry",
		"npm",
		"a.aar",
		"b.tgz",
		"libmoq.so.1.2",
		"pkg",
	]);
}

#[test]
fn sizes_reports_without_a_registry() {
	let case = Case::new("sizes-none");
	case.write(
		"moq-1.0.0.jar",
		zip(&[File("moq/Moq.class", &noise(300_000), 0o644, 14)]),
	);
	case.run(&["sizes", "--title", "Maven jars and AAR", "moq-1.0.0.jar"]);
}

#[test]
fn sizes_fails_past_the_threshold_after_the_table() {
	let case = Case::new("sizes-over");
	let threshold = 100 * (1 << 20) / 100;
	let zip = |length: usize| {
		let empty = zip(&[File("moq/data", b"", 0o644, 14)]).len();
		zip(&[File("moq/data", &noise(length - empty), 0o644, 14)])
	};
	// The threshold exactly, and a byte past it.
	case.write("at.whl", zip(threshold));
	case.write("over.whl", zip(threshold + 1));
	case.write("more.whl", zip(2 * threshold));
	case.run(&[
		"sizes",
		"--title",
		"Python",
		"--registry",
		"pypi",
		"--size-limit-percent",
		"1",
		"at.whl",
		"over.whl",
		"more.whl",
	]);
}

#[test]
fn sizes_checks_a_go_module_unpacked_too() {
	let case = Case::new("sizes-go");
	let mut module = zip::ZipWriter::new(std::io::Cursor::new(Vec::new()));
	let options = zip::write::SimpleFileOptions::default().compression_method(zip::CompressionMethod::Deflated);
	module
		.start_file("moq.dev/moq/v2@v2.0.1/rt/libmoq_linux_amd64.a", options)
		.unwrap();
	module.write_all(&vec![0; 6 << 20]).unwrap();
	let module = module.finish().unwrap().into_inner();
	case.write("v2.0.1.zip", module);
	case.run(&[
		"sizes",
		"--title=Go modules",
		"--registry=go",
		"--size-limit-percent=1",
		"v2.0.1.zip",
	]);
}

#[test]
fn sizes_refuses_a_missing_package() {
	let case = Case::new("sizes-missing");
	case.run(&["sizes", "--title", "None", "--registry", "github", "missing.zip"]);
}

fn package(case: &Case, name: &str, version: &str, targets: &str) {
	case.write(
		"moq/Cargo.toml",
		format!(
			"[package]\nname = \"{name}\"\nversion = \"{version}\"\nedition = \"2024\"\n\n[workspace]\n\n{targets}"
		),
	);
	for file in [
		"src/lib.rs",
		"src/main.rs",
		"examples/zebra.rs",
		"examples/transcript.rs",
	] {
		case.write(&format!("moq/{file}"), "fn main() {}\n");
	}
}

const FACTS: [&str; 3] = ["facts", "--manifest-path", "moq/Cargo.toml"];

#[test]
fn facts_prints_github_outputs() {
	let case = Case::new("facts");
	package(
		&case,
		"moq-ffi",
		"0.4.12-rc.1",
		"[lib]\nname = \"moq_net__ffi\"\ncrate-type = [\"cdylib\", \"rlib\"]\n\n[[example]]\nname = \"zebra\"\n\n[[example]]\nname = \"transcript\"\n",
	);
	case.run(&[&FACTS[..], &["--tag=moq-ffi-v0.4.12-rc.1"]].concat());
}

#[test]
fn facts_takes_no_tag() {
	let case = Case::new("facts-untagged");
	// A name Rust respells, and a version only Cargo reads.
	package(&case, "moq-ffi", "1.0.0-dev+build.5", "");
	case.run(&[&FACTS[..], &["--tag="]].concat());
}

#[test]
fn facts_refuses_another_tag_before_printing() {
	let case = Case::new("facts-tag");
	package(&case, "moq-ffi", "0.4.12", "");
	case.run(&[&FACTS[..], &["--tag=moq-ffi-v0.4.13"]].concat());
}

#[test]
fn facts_refuses_a_package_without_a_library() {
	let case = Case::new("facts-no-library");
	package(&case, "moq-derive", "0.4.12", "[lib]\nproc-macro = true\n");
	case.run(&FACTS);
}

#[test]
fn facts_refuses_a_virtual_manifest() {
	let case = Case::new("facts-virtual");
	case.write("moq/Cargo.toml", "[workspace]\nmembers = []\n");
	case.run(&FACTS);
}

#[test]
fn facts_refuses_a_time_no_zip_holds() {
	let case = Case::new("facts-epoch");
	package(&case, "moq-ffi", "0.4.12", "");
	case.run_with(&FACTS, |command| {
		command.env("SOURCE_DATE_EPOCH", "86400");
	});
}

/// Run `previous` with a `gh` that serves `tags`, drafts among them, and the api.json of `assets`.
#[cfg(unix)]
fn previous(case: &Case, version: &str, tags: &[&str], drafts: &[&str], assets: &[&str]) {
	use std::os::unix::fs::PermissionsExt;
	package(case, "moq-ffi", version, "");
	let release = |draft| move |tag: &&str| json!({"tag_name": tag, "draft": draft});
	let pages = json!([
		tags.iter().map(release(false)).collect::<Vec<_>>(),
		drafts.iter().map(release(true)).collect::<Vec<_>>(),
	]);
	case.write("releases.json", pages.to_string());
	for tag in assets {
		case.write(&format!("assets/{tag}"), tag);
	}
	case.write(
		"bin/gh",
		r#"#!/bin/sh
case "$*" in
"api --paginate --slurp repos/moq-dev/moq/releases") exec cat releases.json ;;
"release download "*" --repo moq-dev/moq --pattern api.json "*"--clobber"*) ;;
*) echo "unexpected gh $*" >&2; exit 2 ;;
esac
tag=$3
[ -f "assets/$tag" ] || { echo "no assets match the file pattern" >&2; exit 1; }
while [ "$1" != --dir ]; do shift; done
cp "assets/$tag" "$2/api.json"
"#,
	);
	let gh = case.path().join("bin/gh");
	std::fs::set_permissions(gh, std::fs::Permissions::from_mode(0o755)).unwrap();
	let args = [
		"previous",
		"--manifest-path",
		"moq/Cargo.toml",
		"--repo",
		"moq-dev/moq",
		"--out",
		"previous",
	];
	case.run_with(&args, |command| {
		let path = std::env::var_os("PATH").unwrap();
		let paths = std::iter::once(case.path().join("bin")).chain(std::env::split_paths(&path));
		command.env("PATH", std::env::join_paths(paths).unwrap());
	});
}

#[cfg(unix)]
#[test]
fn previous_fetches_the_changelogs_and_the_baselines_api() {
	let case = Case::new("previous");
	let tags = [
		"moq-ffi-v1.2.3",
		"moq-ffi-v1.3.0-rc.1",
		"moq-ffi-v1.4.0",
		"moq-net-v1.2.9",
		"moq-ffi-v0.9.0",
		"moq-ffi-v1.2.10",
	];
	previous(
		&case,
		"1.3.0",
		&tags,
		&["moq-ffi-v1.2.11"],
		&["moq-ffi-v1.3.0-rc.1", "moq-ffi-v1.2.10"],
	);
	let read = |role: &str| std::fs::read_to_string(case.path().join("previous").join(role).join("api.json")).unwrap();
	assert_eq!(read("previous"), "moq-ffi-v1.3.0-rc.1");
	assert_eq!(read("baseline"), "moq-ffi-v1.2.10");
}

#[cfg(unix)]
#[test]
fn previous_finds_none_for_a_first_release() {
	let case = Case::new("previous-none");
	previous(
		&case,
		"0.4.12",
		&["moq-ffi-v0.4.12", "moq-ffi-v0.4.13", "moq-net-v0.4.1"],
		&["moq-ffi-v0.4.11"],
		&[],
	);
	assert!(!case.path().join("previous").exists());
}

#[cfg(unix)]
#[test]
fn previous_refuses_a_release_without_its_api() {
	previous(&Case::new("previous-asset"), "0.4.12", &["moq-ffi-v0.4.11"], &[], &[]);
}

#[test]
fn release_pin_refuses_an_abbreviated_commit() {
	Case::new("release-pin").run(&["release-pin", "--sha", "250bf78b9bf9"]);
}

/// The real export, and one with `edit` applied.
fn changes(name: &'static str, edit: impl FnOnce(&mut Value)) {
	let case = Case::new(name);
	let old: Value = serde_json::from_str(include_str!("checks/api.json")).unwrap();
	let mut new = old.clone();
	edit(&mut new);
	case.write("old.json", old.to_string());
	case.write("new.json", new.to_string());
	case.run(&["changes", "--old", "old.json", "--new", "new.json", "--since", "0.4.11"]);
}

/// An item of a kind, or a method of one, by the path it is shown at or, with none, its own.
fn item<'a>(export: &'a mut Value, kind: &str, path: &str) -> &'a mut Value {
	let named = |item: &Value| {
		let shown = item["shown"].as_array().filter(|parts| !parts.is_empty());
		let parts = shown.or(item["path"].as_array()).unwrap();
		parts
			.iter()
			.map(|part| part.as_str().unwrap())
			.collect::<Vec<_>>()
			.join("::")
			== path
	};
	let items = export["api"][kind].as_array_mut().unwrap();
	for item in items {
		if named(item) {
			return item;
		}
		if let Some(Value::Array(methods)) = item.get_mut("methods")
			&& let Some(method) = methods.iter_mut().find(|method| named(method))
		{
			return method;
		}
	}
	panic!("the export lacks {path}")
}

fn remove(export: &mut Value, kind: &str, path: &str) -> Value {
	let removed = item(export, kind, path).clone();
	export["api"][kind]
		.as_array_mut()
		.unwrap()
		.retain(|item| *item != removed);
	removed
}

/// Move every reference to a record, enum, or object by one, as an item added before them does.
fn shift(value: &mut Value, kind: &str) {
	match value {
		Value::Object(fields) if fields.len() == 1 && fields.get(kind).is_some_and(Value::is_u64) => {
			fields[kind] = (fields[kind].as_u64().unwrap() + 1).into();
		}
		Value::Object(fields) => fields.values_mut().for_each(|value| shift(value, kind)),
		Value::Array(values) => values.iter_mut().for_each(|value| shift(value, kind)),
		_ => {}
	}
}

#[test]
fn changes_names_a_first_release() {
	let case = Case::new("changes-first");
	case.write("new.json", include_str!("checks/api.json"));
	case.run(&["changes", "--new", "new.json"]);
}

#[test]
fn changes_finds_none() {
	changes("changes-none", |new| {
		// None of what only the exporter or a reader of the source sees.
		let track = item(new, "records", "lock::Tick");
		track["docs"] = "Reworded.".into();
		track["span"]["lo"] = 7.into();
		let scale = item(new, "functions", "lock::scale");
		scale["leaf"] = true.into();
		scale["no_block"] = false.into();
		// Nor an item's place, which moves what refers to it.
		for (kind, reference) in [("records", "Record"), ("enums", "Enum"), ("objects", "Object")] {
			let items = new["api"][kind].as_array_mut().unwrap();
			items.rotate_right(1);
			let last = items.len() as u64 - 1;
			let api = new["api"].to_string();
			let mut api = api.replace(
				&format!("{{\"{reference}\":{last}}}"),
				&format!("{{\"{reference}\":\"first\"}}"),
			);
			let mut moved: Value = serde_json::from_str(&api).unwrap();
			shift(&mut moved, reference);
			api = moved.to_string().replace(
				&format!("{{\"{reference}\":\"first\"}}"),
				&format!("{{\"{reference}\":0}}"),
			);
			new["api"] = serde_json::from_str(&api).unwrap();
		}
	});
}

#[test]
fn changes_lists_every_kind_of_edit() {
	changes("changes-edits", |new| {
		// Removed, as a renamed item is beside its new name. A constant has no `shown`.
		remove(new, "constants", "lock::PAGES");
		remove(new, "functions", "lock::speed");
		remove(new, "enums", "lock::Speed");
		let mut renamed = remove(new, "functions", "lock::removed");
		renamed["path"] = json!(["lock", "taken"]);
		renamed["shown"] = json!(["lock", "graphics", "taken"]);
		// A trait, which has none either, that a function names.
		let mut log = renamed.clone();
		log["path"] = json!(["lock", "Sink", "log"]);
		log["shown"] = json!(["lock", "Sink", "log"]);
		new["api"]["callbacks"] = json!([{"path": ["lock", "Sink"], "on": 3, "docs": "", "methods": [log]}]);
		renamed["params"] = json!([{"name": "sink", "ty": {"Callback": [0, "Box"]}}]);
		new["api"]["functions"].as_array_mut().unwrap().insert(0, renamed);
		// Changed: a type, a value, a method's parameter, and where an item compiles.
		item(new, "functions", "lock::scale")["ok"] = json!({"Int": "I64"});
		item(new, "constants", "lock::LIMIT")["value"] = json!({"Int": ["U16", 5]});
		item(new, "objects", "lock::Meter::add")["err"] = json!("Str");
		item(new, "functions", "lock::portable")["on"] = 1.into();
		new["names"]["Kotlin"]["fn lock::scale"] = "rescale".into();
	});
}

#[test]
fn changes_falls_back_to_an_items_own_path() {
	changes("changes-shown", |new| {
		item(new, "functions", "lock::canvas")["shown"] = Value::Null;
		item(new, "functions", "lock::pick")["shown"] = json!([]);
		let nested = item(new, "functions", "lock::nested");
		nested["shown"] = json!(["lock", "inner", "nested"]);
	});
}

#[test]
fn changes_tells_a_getter_from_a_setter() {
	changes("changes-access", |new| {
		let add = item(new, "objects", "lock::Meter::add");
		add["access"] = json!({"Field": {"set": true, "through": true, "copy": true}});
		let total = item(new, "objects", "lock::Meter::total");
		total["access"] = json!({"Field": {"set": false, "through": true, "read": "Copy"}});
	});
}

#[test]
fn changes_names_targets() {
	changes("changes-targets", |new| {
		// One sorting first shifts every mask, whose targets stay the same but for the lost one's.
		new["api"]["targets"] = json!(["aarch64-apple-darwin", "x86_64-unknown-linux-gnu"]);
		for kind in ["records", "enums", "objects", "functions", "constants"] {
			new["api"][kind].as_array_mut().unwrap().retain(|item| item["on"] == 3);
		}
	});
}

#[test]
fn changes_renames_a_bindings_names() {
	changes("changes-renames", |new| {
		let names = &mut new["names"];
		names["C"]["prefix"] = "other".into();
		let kotlin = &mut names["Kotlin"];
		kotlin["fn lock::scale"] = "rescale".into();
		kotlin["type lock::Beat / PartialEq"] = "isEqual".into();
		kotlin["type lock::Canvas / field width"] = "wide".into();
		// The class and its alias, reported once, and a class whose old name another key keeps.
		kotlin["error vec_u16"] = "WordsException".into();
		kotlin["error vec_u16 / as kotlin.UShortArray"] = "WordsException".into();
		kotlin["error u32"] = "WordException".into();
		let swift = &mut names["Swift"];
		swift["fn lock::scale / omitted "] = "`repeat`".into();
		// A key only one export holds is an item added or removed, not a name.
		swift["fn lock::new"] = "new".into();
		names["Go"] = json!({"fn lock::scale": "Scale"});
	});
}
