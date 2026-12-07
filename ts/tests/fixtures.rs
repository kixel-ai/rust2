//! Each fixture under `fixtures/` is translated, compared with its `expected/` snapshot,
//! type-checked with `tsc`, and, if it has a harness, run against its native build.
//!
//! `UPDATE_EXPECT=1 just ts test --test fixtures` rewrites the snapshots.

use std::path::{Path, PathBuf};
use std::process::{Command, Output};

const TARGET: &str = "wasm32-unknown-unknown";

/// The native side's profile, from `Cargo.toml`.
const PROFILE: &str = "differential";

fn manifest_dir() -> PathBuf {
	PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

/// The tests' scratch, apart from every other driver's in the workspace's shared target.
fn scratch() -> PathBuf {
	let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(env!("CARGO_PKG_NAME"));
	std::fs::create_dir_all(&dir).unwrap();
	dir
}

/// Link `link` to `target`, an existing directory or file.
fn symlink(target: &Path, link: &Path) {
	#[cfg(unix)]
	let made = std::os::unix::fs::symlink(target, link);
	#[cfg(windows)]
	let made = match target.is_dir() {
		true => std::os::windows::fs::symlink_dir(target, link),
		false => std::os::windows::fs::symlink_file(target, link),
	};
	if let Err(err) = made {
		// ERROR_PRIVILEGE_NOT_HELD: Windows lets only an administrator, or anyone in
		// Developer Mode, make a link.
		let hint = match err.raw_os_error() {
			Some(1314) if cfg!(windows) => ", which needs Developer Mode on: Settings, System, For developers",
			_ => "",
		};
		panic!("linking {} to {}: {err}{hint}", link.display(), target.display());
	}
}

fn cargo() -> Command {
	let mut cmd = Command::new(std::env::var_os("CARGO").unwrap_or_else(|| "cargo".into()));
	cmd.env_remove("RUSTC_WORKSPACE_WRAPPER")
		.env_remove("CARGO_BUILD_WARNINGS");
	cmd
}

/// The manifest of the workspace the fixtures but `model` are members of.
fn workspace() -> PathBuf {
	manifest_dir().join("Cargo.toml")
}

fn fixture(name: &str) -> PathBuf {
	manifest_dir().join("fixtures").join(name)
}

/// Run the driver on a fixture with `config` and `args`, in its own build directory per
/// `build`.
fn driver(name: &str, config: &Path, args: &[&std::ffi::OsStr], build: &str) -> Output {
	driver_command(name, config, args, build)
		.output()
		.expect("running rust2-ts")
}

/// The command [`driver`] runs.
fn driver_command(name: &str, config: &Path, args: &[&std::ffi::OsStr], build: &str) -> Command {
	driver_at(&fixture(name).join("Cargo.toml"), config, args, build)
}

/// The command that runs the driver on the package of `manifest`.
fn driver_at(manifest: &Path, config: &Path, args: &[&std::ffi::OsStr], build: &str) -> Command {
	let mut command = Command::new(env!("CARGO_BIN_EXE_rust2-ts"));
	command
		.arg("--config")
		.arg(config)
		.arg("--manifest-path")
		.arg(manifest)
		.args(args)
		.env("CARGO_TARGET_DIR", scratch().join(build))
		.env("CARGO_UNSTABLE_FINE_GRAIN_LOCKING", "true")
		.env("RUSTFLAGS", remap());
	command
}

/// The flags that name cargo's home `/cargo` in both builds, so the files of the registry's
/// crates, which a hook's locations name, are named alike on any host, and tokio's `sync`
/// module `tokio/channels` and bytes' `src` `bytes/source`, remaps of a directory within a
/// crate, which the locations of their panics must follow as native does.
fn remap() -> String {
	static FLAGS: std::sync::OnceLock<String> = std::sync::OnceLock::new();
	FLAGS.get_or_init(remap_flags).clone()
}

/// The flags [`remap`] gives, once the lockfile's crates are unpacked, so they don't
/// depend on what a build before unpacked.
fn remap_flags() -> String {
	let status = cargo()
		.args(["fetch", "--locked", "--manifest-path"])
		.arg(workspace())
		.status()
		.expect("running cargo");
	assert!(status.success(), "fetching the fixtures' crates failed");
	let home = match std::env::var_os("CARGO_HOME") {
		Some(home) => PathBuf::from(home),
		None => std::env::home_dir()
			.expect("a home directory, which holds cargo's")
			.join(".cargo"),
	};
	// The nightly workspace's lockfile, which resolves the fixtures.
	let lock = std::fs::read_to_string(manifest_dir().parent().unwrap().join("Cargo.lock")).unwrap();
	let version = |name: &str| {
		let (_, rest) = lock
			.split_once(&format!("name = \"{name}\"\nversion = \""))
			.unwrap_or_else(|| panic!("{name} in the lockfile"));
		format!("{name}-{}", &rest[..rest.find('"').unwrap()])
	};
	let dirs = [
		(version("tokio") + "/src/sync", "tokio/channels"),
		(version("bytes") + "/src", "bytes/source"),
	];
	// The later flag wins where both match.
	let mut flags = format!("--remap-path-prefix={}=/cargo", home.display());
	for index in std::fs::read_dir(home.join("registry/src")).into_iter().flatten() {
		let index = index.unwrap().path();
		for (dir, to) in &dirs {
			let dir = index.join(dir);
			if dir.is_dir() {
				flags += &format!(" --remap-path-prefix={}={to}", dir.display());
			}
		}
	}
	flags
}

/// Run the driver on a fixture, returning its output directory and what it printed.
fn translate(name: &str) -> (PathBuf, Output) {
	let out = scratch().join(name).join("out");
	let config = fixture(name).join("ts.toml");
	let output = driver(name, &config, &["--out".as_ref(), out.as_ref()], "build");
	(out, output)
}

/// The driver on fixture `name`'s `ts.toml` into `out`, its crate built with `feature`.
fn featured(name: &str, feature: &str, out: &Path, build: &str) -> Command {
	let args = [
		"--out".as_ref(),
		out.as_os_str(),
		"--".as_ref(),
		"--features".as_ref(),
		feature.as_ref(),
	];
	driver_command(name, &fixture(name).join("ts.toml"), &args, build)
}

/// Run `command`, the translation of `what`, failing with its errors if it fails.
fn succeed(command: &mut Command, what: &str) {
	let output = command.output().expect("running rust2-ts");
	assert!(
		output.status.success(),
		"translating {what} failed:\n{}",
		String::from_utf8_lossy(&output.stderr)
	);
}

fn translated(name: &str) -> PathBuf {
	let (out, output) = translate(name);
	assert!(
		output.status.success(),
		"translating {name} failed:\n{}",
		String::from_utf8_lossy(&output.stderr)
	);
	out
}

/// The generated TypeScript, by path relative to `dir`, without the runtime.
fn sources(dir: &Path) -> Vec<(PathBuf, String)> {
	let mut files = Vec::new();
	let mut stack = vec![dir.to_path_buf()];
	while let Some(next) = stack.pop() {
		let Ok(entries) = std::fs::read_dir(&next) else {
			continue;
		};
		for entry in entries {
			let entry = entry.unwrap();
			let (path, kind) = (entry.path(), entry.file_type().unwrap());
			// The translator writes no links, so one is no part of the output.
			if kind.is_dir() {
				stack.push(path);
			} else if kind.is_file() && path.extension().is_some_and(|e| e == "ts") {
				let rel = path.strip_prefix(dir).unwrap().to_path_buf();
				let text = std::fs::read_to_string(&path).unwrap();
				// A hand-written caller copied in beside the output is no part of it.
				if rel != Path::new("rs.ts") && !rel.starts_with("rs") && text.starts_with("// Generated by rust2-ts.")
				{
					files.push((rel, text));
				}
			}
		}
	}
	files.sort();
	files
}

/// Compare the output with the fixture's `expected/` directory, and check its source maps.
fn snapshot(name: &str, out: &Path) {
	maps(out);
	let expected = fixture(name).join("expected");
	let got: Vec<_> = sources(out)
		.into_iter()
		.filter(|(rel, _)| snapshotted(name, rel))
		.map(|(rel, text)| (rel, slashed_locations(&mask_type_ids(&text))))
		.collect();
	if std::env::var_os("UPDATE_EXPECT").is_some() {
		let _ = std::fs::remove_dir_all(&expected);
		for (rel, text) in &got {
			let path = expected.join(rel);
			std::fs::create_dir_all(path.parent().unwrap()).unwrap();
			std::fs::write(path, text).unwrap();
		}
		return;
	}
	let want = sources(&expected);
	let names = |files: &[(PathBuf, String)]| files.iter().map(|(p, _)| p.clone()).collect::<Vec<_>>();
	assert_eq!(
		names(&got),
		names(&want),
		"{name}: the generated files differ; rerun with UPDATE_EXPECT=1"
	);
	for ((rel, got), (_, want)) in got.iter().zip(&want) {
		assert!(
			got == want,
			"{name}: {} differs from its snapshot; rerun with UPDATE_EXPECT=1\n{}",
			rel.display(),
			diff(want, got)
		);
	}
}

/// Each module's source map in `out` names its module, and each Rust source by its path
/// from the map with `/` between directories, which the snapshot can't hold, as it depends
/// on where the output is: on every host, each names the file whose text the map embeds.
fn maps(out: &Path) {
	for (rel, text) in sources(out) {
		// A binding's file, copied in as it is, names no map.
		let Some((_, named)) = text.trim_end().rsplit_once("\n//# sourceMappingURL=") else {
			continue;
		};
		let path = out.join(&rel).with_file_name(named);
		let text = std::fs::read_to_string(&path).unwrap_or_else(|err| panic!("reading {}: {err}", path.display()));
		let map = oxc_sourcemap::SourceMap::from_json_string(&text).unwrap();
		assert_eq!(
			map.get_file(),
			rel.file_name().and_then(|name| name.to_str()),
			"{}",
			path.display()
		);
		for (source, content) in map.get_sources().zip(map.get_source_contents()) {
			assert!(
				!source.contains('\\'),
				"{} names {source} with the host's separator",
				path.display()
			);
			// Resolved from the map's path as written, as a URL is, rather than through any link
			// on it, which a target directory linked into a cache would be.
			let file = lexical(&path.parent().unwrap().join(source));
			assert_eq!(
				std::fs::read_to_string(&file).ok().as_deref(),
				content,
				"{} names {source}, which doesn't hold the text it embeds",
				path.display()
			);
		}
	}
}

/// `path` with each `..` taking the component before it away, with no file system to read.
fn lexical(path: &Path) -> PathBuf {
	let mut out = PathBuf::new();
	for component in path.components() {
		match component {
			std::path::Component::CurDir => {}
			std::path::Component::ParentDir => assert!(out.pop(), "{} climbs above its root", path.display()),
			other => out.push(other),
		}
	}
	out
}

/// Whether fixture `name`'s snapshot keeps the generated file `rel`. Every `lang` fixture
/// translates the shared harness, and std's output it reaches, so only `boxes` keeps the
/// harness and only `iters`, `shapes`, and `collections` keep std's output; the others still
/// type-check and run theirs against native Rust.
fn snapshotted(name: &str, rel: &Path) -> bool {
	let Some(module) = name.strip_prefix("lang/") else {
		return true;
	};
	if rel == Path::new("harness.ts") {
		return module == "boxes";
	}
	["iters", "shapes", "collections"].contains(&module)
		|| !["core", "alloc", "std"].iter().any(|std| rel.starts_with(std))
}

/// `text` with each `TypeId`, a string literal of 32 hex digits, named by its first
/// appearance: cargo hashes the host's profile into a crate's `-C metadata`, and so into
/// the hash of every type it defines, which leaves only which ids are equal alike on
/// every host.
fn mask_type_ids(text: &str) -> String {
	let mut seen: Vec<&str> = Vec::new();
	let mut out = String::with_capacity(text.len());
	let mut rest = text;
	while let Some(at) = rest.find('"') {
		out.push_str(&rest[..=at]);
		rest = &rest[at + 1..];
		let hash = rest
			.get(..32)
			.filter(|hash| hash.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f')))
			.filter(|_| rest[32..].starts_with('"'));
		if let Some(hash) = hash {
			let n = seen.iter().position(|seen| *seen == hash).unwrap_or_else(|| {
				seen.push(hash);
				seen.len() - 1
			});
			out.push_str(&format!("<TypeId {}>\"", n + 1));
			rest = &rest[33..];
		}
	}
	out.push_str(rest);
	out
}

/// `text` with `/` for the host's separator in each `rs.Location`'s file, `{ file: "..." }`:
/// the name the native build gives the file, which rustc spells with the host's separators,
/// so the translation matches native Rust on each host.
fn slashed_locations(text: &str) -> String {
	const FILE: &str = "{ file: \"";
	if std::path::MAIN_SEPARATOR == '/' {
		return text.to_string();
	}
	let mut out = String::with_capacity(text.len());
	let mut rest = text;
	while let Some(at) = rest.find(FILE) {
		let (before, after) = rest.split_at(at + FILE.len());
		let end = after.find('"').unwrap();
		out.push_str(before);
		out.push_str(&after[..end].replace("\\\\", "/"));
		rest = &after[end..];
	}
	out.push_str(rest);
	out
}

/// The first lines where two texts differ.
fn diff(want: &str, got: &str) -> String {
	let (want, got): (Vec<&str>, Vec<&str>) = (want.lines().collect(), got.lines().collect());
	let start = want.iter().zip(&got).take_while(|(a, b)| a == b).count();
	let mut out = String::new();
	for line in want.iter().skip(start).take(8) {
		out.push_str(&format!("- {line}\n"));
	}
	for line in got.iter().skip(start).take(8) {
		out.push_str(&format!("+ {line}\n"));
	}
	out
}

/// Type-check the output as strict, erasable TypeScript, which Node runs as is.
fn typecheck(out: &Path) {
	// The runtime's settings: strict, and erasable so Node runs it as is.
	let runtime = manifest_dir().join("runtime").join("tsconfig.json");
	let config = format!(
		"{{ \"extends\": {:?}, \"files\": [], \"include\": [\"**/*.ts\"] }}\n",
		runtime.display().to_string()
	);
	std::fs::write(out.join("tsconfig.json"), config).unwrap();
	let output = Command::new("tsc")
		.arg("-p")
		.arg(out)
		.output()
		.expect("running tsc, which the dev shell provides");
	assert!(
		output.status.success(),
		"tsc rejected the output:\n{}",
		String::from_utf8_lossy(&output.stdout)
	);
}

/// Run the harness natively, as wasm32, and translated, on the same inputs: the
/// translated side through `entry`, a module in `out`. `build` are the native build's
/// arguments, such as `--features`, in the workspace whose manifest is `workspace`.
fn differential(workspace: &Path, package: &str, build: &[&str], out: &Path, entry: &str, cases: u32) {
	let wasm = native(workspace, package, build, &remap());
	compare(&wasm, out, entry, cases, None);
}

/// Build the harness natively, as wasm32, with `RUSTFLAGS` `flags`, returning its module.
fn native(workspace: &Path, package: &str, build: &[&str], flags: &str) -> PathBuf {
	let scratch = scratch();
	// Cargo still locks the whole artifact directory during a build. Give each fixture
	// its own output while sharing intermediates under Cargo's per-unit locks.
	let target_dir = scratch.join("wasm-artifacts").join(package);
	let status = cargo()
		.args([
			"build",
			"--locked",
			"--package",
			package,
			"--target",
			TARGET,
			"--profile",
			PROFILE,
			"--target-dir",
		])
		.arg(&target_dir)
		.args(build)
		.env("CARGO_BUILD_BUILD_DIR", scratch.join("wasm"))
		.env("CARGO_UNSTABLE_FINE_GRAIN_LOCKING", "true")
		.env("CARGO_UNSTABLE_PROFILE_RUSTFLAGS", "true")
		.env("RUSTFLAGS", flags)
		.arg("--manifest-path")
		.arg(workspace)
		.status()
		.expect("running cargo");
	assert!(status.success(), "building {package} for {TARGET} failed");
	target_dir
		.join(TARGET)
		.join(PROFILE)
		.join(format!("{}.wasm", package.replace('-', "_")))
}

/// Run the native module `wasm` and the translation in `out`, through its module `entry`,
/// on the same inputs: `wasm` with wasm-bindgen's JS `glue`, the `_bg.js` its CLI made, if
/// it imports any.
fn compare(wasm: &Path, out: &Path, entry: &str, cases: u32, glue: Option<&Path>) {
	std::fs::write(out.join("package.json"), "{ \"type\": \"module\" }\n").unwrap();
	// One thread: the cases run one at a time, and V8's background compilers and
	// collectors would spend more CPU than they save.
	let output = Command::new("node")
		.arg("--single-threaded")
		.arg(manifest_dir().join("tests").join("differential.ts"))
		.arg(wasm)
		.arg(out.join(entry))
		.arg(cases.to_string())
		.args(glue)
		.output()
		.expect("running node, which the dev shell provides");
	let stdout = String::from_utf8_lossy(&output.stdout);
	let stderr = String::from_utf8_lossy(&output.stderr);
	assert!(
		output.status.success(),
		"{} differs from native Rust:\n{stdout}{stderr}",
		wasm.display()
	);
	println!("{stdout}");
}

#[test]
fn codec() {
	let out = translated("codec");
	snapshot("codec", &out);
	std::fs::write(out.join("shake.ts"), SHAKE).unwrap();
	std::fs::copy(fixture("codec").join("caller.ts"), out.join("caller.ts")).unwrap();
	typecheck(&out);
	// As many random inputs per case as each had of 20,000 picked by their first byte.
	differential(&workspace(), "codec-fixture", &[], &out, "caller.ts", 2_300);
	shake(&out);
}

/// moq-net's model at the moq pin, translated with the harness as one program.
#[test]
fn model() {
	let out = translated("model");
	snapshot("model", &out);
	std::fs::copy(fixture("model").join("caller.ts"), out.join("caller.ts")).unwrap();
	typecheck(&out);
	differential(
		&fixture("model").join("Cargo.toml"),
		"model-fixture",
		&["--config", GETRANDOM],
		&out,
		"caller.ts",
		2_000,
	);
}

/// A caller of two functions of a type, through its module, as moq's TypeScript calls
/// the codec.
const SHAKE: &str = r#"import * as Decoder from "./coding/decode.Decoder.ts";
import * as rs from "./rs.ts";

export const run = (buf: Uint8Array) => Decoder.u8(Decoder.new(rs.byteSliceFrom(buf), { tag: "Quic" }));
"#;

/// Bun's and esbuild's tree-shaken bundles of [`SHAKE`] keep the functions it calls and
/// what they call, runtime included, and nothing else: no other function of the type,
/// though the caller imports its whole module, and none of the runtime's, though the
/// translation imports it whole. The bundles minify all but names and whitespace, which
/// would only rename and pack what is left.
fn shake(out: &Path) {
	let bundlers: [(&str, &[&str]); 2] = [
		("bun", &["build", "--target=browser", "--minify-syntax"]),
		(
			"esbuild",
			&["--bundle", "--format=esm", "--platform=browser", "--minify-syntax"],
		),
	];
	for (bundler, args) in bundlers {
		let output = Command::new(bundler)
			.args(args)
			.arg(out.join("shake.ts"))
			.output()
			.unwrap_or_else(|err| panic!("running {bundler}, which the dev shell provides: {err}"));
		let bundle = String::from_utf8_lossy(&output.stdout);
		assert!(
			output.status.success(),
			"bundling shake.ts with {bundler} failed:\n{}",
			String::from_utf8_lossy(&output.stderr)
		);
		// A bundler numbers a name another module also declares, `slice3`, so the digits
		// it adds go.
		let unnumbered = |name: &str| name.trim_end_matches(|c: char| c.is_ascii_digit()).to_string();
		let mut kept: Vec<String> = bundle
			.lines()
			.filter_map(|line| {
				["function ", "class ", "var ", "let ", "const "]
					.iter()
					.find_map(|k| line.strip_prefix(k))
			})
			.map(|decl| decl.split(['(', ' ', '{', '=']).next().unwrap())
			.map(unnumbered)
			.collect();
		kept.sort_unstable();
		let want = [
			// The runtime's.
			"ByteSlice",
			"Err",
			"ISIZE_MAX",
			"OK",
			"Ok",
			"PLUS",
			"Panic",
			"RsString",
			"StringWriter",
			"byteSliceFrom",
			"byteSliceSplitAtChecked",
			"capReserve",
			"capTryReserve",
			"charLen",
			"checked",
			"display",
			"fmtFormatText",
			"fmtOwned",
			"fmtPadIntegral",
			"idx",
			"integral",
			"max",
			"padded",
			"panic",
			"panicFmt",
			"panicSizes",
			"saturate",
			"stringLen",
			"stringNew",
			"stringPush",
			"stringPushStr",
			"stringReserve",
			"u32SaturatingAdd",
			"u32Sub",
			"usizeSaturatingAdd",
			"usizeSub",
			"utf8Len",
			"vecMax",
			"write",
			// The translation's, and the caller.
			"copy$coding_varint_Form",
			"new_",
			"run",
			"short",
			"slice",
			"u8",
		];
		let mut want: Vec<String> = want.map(unnumbered).to_vec();
		want.sort_unstable();
		assert_eq!(
			kept, want,
			"{bundler}'s bundle keeps more than the caller reaches:\n{bundle}"
		);
	}
}

/// Adding a root changes only the output of what it reaches: everything else keeps its
/// text and order, though translation reaches it in another order.
#[test]
fn source_order() {
	let roots = r#"roots = ["harness::run", "bench::run"]"#;
	let base = rooted("codec", roots, "base", r#"roots = ["harness::run"]"#);
	// First, so that translation reaches what both share in another order.
	let added = r#"roots = ["bench::run", "harness::run"]"#;
	kept(&base, &rooted("codec", roots, "added", added), added);
}

/// Adding a root that reaches another instance of a generic function, or another trait's
/// impl of a method, renames nothing the old roots reach.
#[test]
fn stable_names() {
	let out = translated("names");
	snapshot("names", &out);
	typecheck(&out);
	let added = r#"roots = ["added", "run"]"#;
	let more = rooted("names", r#"roots = ["run"]"#, "added", added);
	kept(&sources(&out), &more, added);
}

/// Translate fixture `name` into `file` with its config's `roots` line replaced by `with`.
fn rooted(name: &str, roots: &str, file: &str, with: &str) -> Vec<(PathBuf, String)> {
	let config = std::fs::read_to_string(fixture(name).join("ts.toml")).unwrap();
	assert!(config.contains(roots), "{name}'s roots changed: update this test");
	let dir = scratch().join(name).join("order");
	std::fs::create_dir_all(&dir).unwrap();
	let path = dir.join(format!("{file}.toml"));
	std::fs::write(&path, config.replace(roots, with)).unwrap();
	let out = dir.join(file);
	let output = driver(name, &path, &["--out".as_ref(), out.as_ref()], "order");
	assert!(
		output.status.success(),
		"translating {name} with {with} failed:\n{}",
		String::from_utf8_lossy(&output.stderr)
	);
	sources(&out)
}

/// Check that every line of `base` stays, in order, in `more`, its translation once `added`.
fn kept(base: &[(PathBuf, String)], more: &[(PathBuf, String)], added: &str) {
	for (rel, text) in base {
		let more = more.iter().find(|(r, _)| r == rel).map(|(_, text)| text);
		let more = more.unwrap_or_else(|| panic!("{} is gone once {added}", rel.display()));
		let mut rest = lines(more).into_iter();
		for line in lines(text) {
			assert!(
				rest.any(|l| l == line),
				"{}: this line changed or moved once {added}:\n{line}",
				rel.display()
			);
		}
	}
}

/// A file's lines, with a line per imported name, so that importing one more name
/// changes no other line.
fn lines(text: &str) -> Vec<String> {
	let mut lines = Vec::new();
	for line in text.lines() {
		match line.strip_prefix("import { ").and_then(|l| l.split_once(" } from ")) {
			Some((names, from)) => {
				lines.extend(names.split(", ").map(|name| format!("import {{ {name} }} from {from}")))
			}
			None => lines.push(line.to_string()),
		}
	}
	lines
}

/// The language, a fixture per module: each translated, compared with its snapshot,
/// type-checked with its hand-written callers, and run against its native build.
mod lang {
	macro_rules! lang {
		($($module:ident),* $(,)?) => {
			$(
				#[test]
				fn $module() {
					super::lang(stringify!($module), None);
				}
			)*
		};
	}

	/// Panics as a program without a hook has them, and with one, built with the `hook`
	/// feature, whose own snapshot has every panic carry its location; one after the other,
	/// as both build the same wasm32 module.
	#[test]
	fn panics() {
		super::lang("panics", None);
		super::lang("panics", Some("hook"));
	}

	/// A program with a hook translates when its crates are built without debug assertions,
	/// which leave out the panic of `bytes`' `debug_assert!`.
	#[test]
	fn panics_without_debug_assertions() {
		let name = "lang/panics";
		let out = super::scratch().join(name).join("nodebug");
		super::succeed(
			super::featured(name, "hook", &out, "nodebug-build").env("CARGO_PROFILE_DEV_DEBUG_ASSERTIONS", "false"),
			&format!("{name} without debug assertions"),
		);
	}

	lang!(
		args,
		arrays,
		ascii,
		atomics,
		borrows,
		bounds,
		boxes,
		capacity,
		captures,
		cells,
		chars,
		chunks,
		clones,
		collects,
		collections,
		combinators,
		constants,
		conversions,
		counts,
		cows,
		cycles,
		defaults,
		drops,
		durations,
		dyns,
		edits,
		elements,
		ends,
		errors,
		fields,
		floats,
		folds,
		futures,
		hashes,
		hints,
		holds,
		inlines,
		ints,
		iters,
		joins,
		keys,
		lengths,
		lists,
		locals,
		locks,
		manual,
		methods,
		nested,
		objects,
		operators,
		orders,
		pointers,
		refs,
		results,
		returns,
		rings,
		saturates,
		searches,
		separated,
		shapes,
		shares,
		singles,
		slices,
		sorts,
		splits,
		statics,
		strs,
		tuples,
		utf8,
		wrappers,
		wraps,
		zeros
	);
}

/// A `lang` fixture's tests, with `feature`, whose snapshot is in the directory it names.
fn lang(module: &str, feature: Option<&str>) {
	let name = format!("lang/{module}");
	let (out, build, expected) = match feature {
		None => (translated(&name), vec![], name.clone()),
		Some(feature) => {
			let out = scratch().join(&name).join(feature);
			succeed(
				&mut featured(&name, feature, &out, "build"),
				&format!("{name} with {feature}"),
			);
			(out, vec!["--features", feature], format!("{name}/{feature}"))
		}
	};
	snapshot(&expected, &out);
	// Hand-written callers, type-checked against the output they call: `lang.ts` runs the
	// harness, and a fixture's own name the inputs it covers, accept the one difference from
	// native it accepts, or mix integer types, which `tsc` must refuse.
	let shared = manifest_dir().join("fixtures/lang");
	let mut entry = "lang.ts";
	for dir in [shared.clone(), fixture(&name)] {
		for file in std::fs::read_dir(&dir).unwrap() {
			let path = file.unwrap().path();
			if path.extension().is_some_and(|e| e == "ts") {
				std::fs::copy(&path, out.join(path.file_name().unwrap())).unwrap();
				if path.file_name().unwrap() == "caller.ts" {
					entry = "caller.ts";
				}
			}
		}
	}
	typecheck(&out);
	// As many random inputs per case as when one fixture held every module.
	differential(
		&workspace(),
		&format!("lang-{module}-fixture"),
		&build,
		&out,
		entry,
		151,
	);
}

/// A copy that only one write in the crate keeps, of each kind: one per feature.
#[test]
fn share() {
	let out = translated("share");
	snapshot("share", &out);
	typecheck(&out);
	differential(&workspace(), "share-fixture", &[], &out, "harness.ts", 1_000);
	for feature in ["call", "pointer", "unwritten"] {
		let out = scratch().join("share").join(feature);
		succeed(
			&mut featured("share", feature, &out, "build"),
			&format!("share with {feature}"),
		);
		typecheck(&out);
		differential(
			&workspace(),
			"share-fixture",
			&["--features", feature],
			&out,
			"harness.ts",
			1_000,
		);
	}
}

/// Futures and drops: the harness is hand-written TS around the translation, whose FIFO
/// executor logs every poll, wake, and drop as the fixture's native one does.
#[test]
fn task() {
	let out = translated("task");
	snapshot("task", &out);
	task_differential(&out);
}

fn task_differential(out: &Path) {
	// Beside the translation, which `tsc` and Node both import it from on every host, by a
	// name no module's file can have.
	std::fs::copy(
		manifest_dir().join("tests").join("task.ts"),
		out.join("task-harness.ts"),
	)
	.unwrap();
	let text = r#"import * as rs from "./rs.ts";
import * as Log from "./log.Log.ts";
import * as Channel from "./model.Channel.ts";
import * as Guard from "./model.Guard.ts";
import { blocks, drain, front, sum, watch } from "./model.ts";
import * as drops from "./drops.ts";
import * as futures from "./futures.ts";
import * as closures from "./closures.ts";
import { harness } from "./task-harness.ts";

export { cases, input, ops } from "./task-harness.ts";
const fixture = { Pending: rs.Pending, u64: { of: rs.u64Of }, string: rs.stringFrom, Log, Channel, Guard, sum, drain, blocks, watch, front, drops, futures, closures };
const script = harness(fixture);
export const run = (input: rs.ByteSlice) => script(rs.byteSliceView(input));
"#;
	std::fs::write(out.join("caller.ts"), text).unwrap();
	typecheck(out);
	// Each step as often in random scripts as its share of 20,000 that mixed every step.
	differential(&workspace(), "task-fixture", &[], out, "caller.ts", 800);
}

/// js-sys's and web-sys's imports, and the fixture's own of each kind, as direct JS calls.
/// The native side runs through wasm-bindgen's CLI, whose JS glue must match the
/// fixture's locked wasm-bindgen exactly; the translated side, once per schema translation
/// reads, against that one native run: the locked version's, then the next one's, from
/// the fixture's other lockfile. What translation refuses fails at its span.
#[test]
fn bindgen() {
	let wasm = native(&fixture("bindgen").join("Cargo.toml"), "bindgen-fixture", &[], &remap());
	let glue = scratch().join("bindgen").join("glue");
	let status = Command::new("wasm-bindgen")
		.args(["--target", "bundler", "--out-dir"])
		.arg(&glue)
		.arg(&wasm)
		.status()
		.expect("running wasm-bindgen, which the dev shell provides");
	assert!(status.success(), "wasm-bindgen failed on {}", wasm.display());
	let (glued, js) = (glue.join("bindgen_fixture_bg.wasm"), glue.join("bindgen_fixture_bg.js"));
	// Each case as many times as `model`'s, of about as many steps.
	let cases = 300;

	let out = translated("bindgen");
	snapshot("bindgen", &out);
	std::fs::copy(fixture("bindgen").join("caller.ts"), out.join("caller.ts")).unwrap();
	typecheck(&out);
	compare(&glued, &out, "caller.ts", cases, Some(&js));

	// The next schema: a copy of the fixture with its other lockfile, beside the shared
	// `wasm.rs` its `lib.rs` reaches.
	let next = scratch().join("bindgen").join("next");
	let _ = std::fs::remove_dir_all(&next);
	for file in [
		"Cargo.toml",
		"ts.toml",
		"src/lib.rs",
		"src/harness.rs",
		"src/imports.rs",
	] {
		let to = next.join(file);
		std::fs::create_dir_all(to.parent().unwrap()).unwrap();
		std::fs::copy(fixture("bindgen").join(file), to).unwrap();
	}
	std::fs::copy(
		fixture("bindgen").join("wasm-bindgen-0.2.130.lock"),
		next.join("Cargo.lock"),
	)
	.unwrap();
	std::fs::copy(
		manifest_dir().join("fixtures").join("wasm.rs"),
		scratch().join("bindgen").join("wasm.rs"),
	)
	.unwrap();
	let out = scratch().join("bindgen").join("next-out");
	let output = driver_at(
		&next.join("Cargo.toml"),
		&next.join("ts.toml"),
		&["--out".as_ref(), out.as_ref()],
		"build",
	)
	.output()
	.expect("running rust2-ts");
	assert!(
		output.status.success(),
		"translating bindgen at the next schema failed:\n{}",
		String::from_utf8_lossy(&output.stderr)
	);
	std::fs::copy(fixture("bindgen").join("caller.ts"), out.join("caller.ts")).unwrap();
	typecheck(&out);
	compare(&glued, &out, "caller.ts", cases, Some(&js));

	let out = scratch().join("bindgen").join("refused");
	let args: [&std::ffi::OsStr; 5] = [
		"--out".as_ref(),
		out.as_ref(),
		"--".as_ref(),
		"--features".as_ref(),
		"refused".as_ref(),
	];
	let output = driver("bindgen", &fixture("bindgen").join("refused.toml"), &args, "build");
	rejected(&out, &output, &fixture("bindgen").join("refused.txt"));
}

/// web-codecs' `VideoEncoder` calls over web-sys, with wasm-bindgen's closures and
/// js-sys's futures, translate with no binding and run as their wasm-bindgen build does,
/// both in one headless Chromium page, the only place here WebCodecs runs.
#[test]
#[ignore = "needs Chromium, which only the bench shell carries: run nightly"]
fn encoder() {
	// WebCodecs is behind web-sys's unstable APIs, in both builds.
	let flags = format!("{} --cfg=web_sys_unstable_apis", remap());
	let wasm = native(&fixture("encoder").join("Cargo.toml"), "encoder-fixture", &[], &flags);
	let glue = scratch().join("encoder").join("glue");
	let status = Command::new("wasm-bindgen")
		.args(["--target", "web", "--out-dir"])
		.arg(&glue)
		.arg(&wasm)
		.status()
		.expect("running wasm-bindgen, which the dev shell provides");
	assert!(status.success(), "wasm-bindgen failed on {}", wasm.display());

	let out = scratch().join("encoder").join("out");
	let config = fixture("encoder").join("ts.toml");
	let output = driver_command("encoder", &config, &["--out".as_ref(), out.as_ref()], "build")
		.env("RUSTFLAGS", &flags)
		.output()
		.expect("running rust2-ts");
	assert!(
		output.status.success(),
		"translating encoder failed:\n{}",
		String::from_utf8_lossy(&output.stderr)
	);
	snapshot("encoder", &out);
	typecheck(&out);

	let output = Command::new("bun")
		.arg(manifest_dir().join("tests").join("browser.ts"))
		.arg(glue.join("encoder_fixture.js"))
		.arg(out.join("harness.ts"))
		.arg(scratch().join("encoder").join("page"))
		.output()
		.expect("running bun, which the dev shell provides");
	let stdout = String::from_utf8_lossy(&output.stdout);
	let stderr = String::from_utf8_lossy(&output.stderr);
	assert!(
		output.status.success(),
		"the encoder differs from native Rust:\n{stdout}{stderr}"
	);
	println!("{stdout}");
}

/// Each construct outside the subset fails with its span, and nothing is written.
#[test]
fn reject() {
	let (out, output) = translate("reject");
	rejected(&out, &output, &fixture("reject").join("expected.txt"));
}

/// Each error `tsc` finds in translated code is reported at the Rust that made it: a
/// stand-in `tsc` on `PATH` fails each `return` and each call's argument where `tsc`
/// reports them, in output that translates.
#[test]
fn spans() {
	let config = fixture("reject").join("spans.toml");
	let out = scratch().join("spans").join("out");
	// A build of its own, which `reject`'s, of the same crate, would race.
	let output = driver("reject", &config, &["--out".as_ref(), out.as_ref()], "spans-build");
	assert!(
		output.status.success(),
		"translating spans failed:\n{}",
		String::from_utf8_lossy(&output.stderr)
	);
	let mut diagnostics = String::new();
	// The fixture's own modules, not std's it reaches.
	for (rel, text) in sources(&out)
		.into_iter()
		.filter(|(rel, _)| rel.to_string_lossy().starts_with("spans"))
	{
		for (line, col, what) in failures(&text) {
			diagnostics.push_str(&format!("{}({line},{col}): error {what}\n", rel.display()));
		}
	}
	let bin = scratch().join("spans").join("bin");
	std::fs::create_dir_all(&bin).unwrap();
	std::fs::write(bin.join("diagnostics.txt"), diagnostics).unwrap();
	// An executable, since rust2-ts runs `tsc` by its bare name, which on Windows finds only
	// an `.exe`.
	let stub = bin.join("tsc.rs");
	std::fs::write(
		&stub,
		format!(
			r#"fn main() {{
	if std::env::args().nth(1).as_deref() == Some("--version") {{
		println!("Version 7.0.0");
	}} else {{
		print!("{{}}", std::fs::read_to_string({:?}).unwrap());
		std::process::exit(2);
	}}
}}
"#,
			bin.join("diagnostics.txt")
		),
	)
	.unwrap();
	let tsc = bin.join(format!("tsc{}", std::env::consts::EXE_SUFFIX));
	let status = Command::new("rustc")
		.args(["--edition=2024", "-o"])
		.arg(&tsc)
		.arg(&stub)
		.status()
		.expect("running rustc");
	assert!(status.success(), "building the stand-in tsc failed");
	let path =
		std::env::join_paths(std::iter::once(bin).chain(std::env::split_paths(&std::env::var_os("PATH").unwrap())))
			.unwrap();
	let output = driver_command("reject", &config, &["--out".as_ref(), out.as_ref()], "spans-build")
		.env("PATH", path)
		.output()
		.expect("running rust2-ts");
	rejected(&out, &output, &fixture("reject").join("spans.txt"));
}

/// Where `tsc` would report a mistyped `return` or argument in the module `text`: each
/// `return`'s keyword, and each argument of a call where it starts, by one-based line and
/// column, with what is there.
fn failures(text: &str) -> Vec<(usize, usize, String)> {
	// Each open bracket, and whether it is a call's.
	let mut open: Vec<bool> = Vec::new();
	let mut found = Vec::new();
	for (i, line) in text.lines().enumerate() {
		if ["import", "export function", "function", "//"]
			.iter()
			.any(|p| line.starts_with(p))
		{
			continue;
		}
		let chars: Vec<char> = line.chars().collect();
		// Where an argument starts, once past the spaces after its `(` or `,`.
		let mut argument = false;
		let mut at = 0;
		while at < chars.len() {
			let c = chars[at];
			if argument && c != ' ' {
				argument = false;
				if c != ')' {
					let rest: String = chars[at..].iter().collect();
					found.push((i + 1, at + 1, format!("TS2345: an argument, {}", argument_text(&rest))));
				}
			}
			let word: String = chars[..at]
				.iter()
				.rev()
				.take_while(|c| c.is_alphanumeric() || **c == '_' || **c == '$')
				.collect();
			match c {
				'"' => {
					at += 1;
					while at < chars.len() && chars[at] != '"' {
						at += if chars[at] == '\\' { 2 } else { 1 };
					}
				}
				'r' if word.is_empty() && chars[at..].starts_with(&['r', 'e', 't', 'u', 'r', 'n', ' ']) => {
					found.push((i + 1, at + 1, "TS2322: a return".to_string()));
				}
				'(' => {
					let keyword = ["if", "while", "for", "switch", "return"]
						.contains(&word.chars().rev().collect::<String>().as_str());
					let call = !keyword && at > 0 && (!word.is_empty() || matches!(chars[at - 1], ')' | ']'));
					open.push(call);
					argument = call;
				}
				'[' | '{' => open.push(false),
				')' | ']' | '}' => _ = open.pop(),
				',' if open.last() == Some(&true) => argument = true,
				_ => {}
			}
			at += 1;
		}
	}
	found
}

/// The argument at the start of `rest`, up to the `,` or `)` that ends it on its line.
fn argument_text(rest: &str) -> &str {
	let mut depth = 0;
	for (i, c) in rest.char_indices() {
		match c {
			'(' | '[' | '{' => depth += 1,
			')' | ']' | '}' if depth == 0 => return &rest[..i],
			')' | ']' | '}' => depth -= 1,
			',' if depth == 0 => return &rest[..i],
			_ => {}
		}
	}
	rest
}

/// Bindings stand in for what translation refuses, `bytes::Bytes` and the crate's own
/// function and type over raw pointers, and run as native Rust does. `tsc` refuses each
/// binding that doesn't match the Rust signature at its item, and the config refuses each
/// binding it can't make.
#[test]
fn bind() {
	let out = translated("bind");
	snapshot("bind", &out);
	typecheck(&out);
	differential(&workspace(), "bind-fixture", &[], &out, "harness.ts", 1_000);
	// Each through a symlink, as a linked target directory reaches its output, though `tsc`
	// names each file from the real directory.
	let real = scratch().join("bind").join("real");
	let linked = scratch().join("bind").join("linked");
	std::fs::create_dir_all(&real).unwrap();
	if !linked.exists() {
		symlink(&real, &linked);
	}
	for config in ["wrong", "refused"] {
		let out = linked.join(config);
		let toml = fixture("bind").join(format!("{config}.toml"));
		let output = driver("bind", &toml, &["--out".as_ref(), out.as_ref()], "build");
		assert!(
			!out.join("bind/blob.ts").exists(),
			"a failed translation left a binding's file"
		);
		rejected(&out, &output, &fixture("bind").join(format!("{config}.txt")));
	}
	// A census starts from the roots, as translation does: `harness::refused`, which no
	// root reaches, refuses nothing in it.
	let census = scratch().join("bind").join("census.md");
	let config = fixture("bind").join("ts.toml");
	let output = driver("bind", &config, &["--census".as_ref(), census.as_ref()], "census");
	assert!(
		output.status.success(),
		"the census of bind failed:\n{}",
		String::from_utf8_lossy(&output.stderr)
	);
	let got = std::fs::read_to_string(&census).unwrap();
	assert!(
		got.contains("\n- Refusals: 0\n"),
		"the census of bind's roots refused:\n{got}"
	);
}

/// A package and its dependency translate as one program, trait objects of the
/// dependency's trait and its safe twin of its `unsafe` included, and run as native Rust
/// does. Its `unsafe` that nothing binds is refused at its span, and so are a module of
/// the package's that would share the dependency's files, and two instances whose
/// suffixes are alike.
#[test]
fn crates() {
	let out = translated("crates");
	snapshot("crates", &out);
	typecheck(&out);
	differential(&workspace(), "crates-fixture", &[], &out, "harness.ts", 1_000);
	let cases: [(&str, &str, &[&str]); 3] = [
		("refused", "refused.toml", &[]),
		("shared", "ts.toml", &["--", "--features", "shared"]),
		("alike", "alike.toml", &["--", "--features", "alike"]),
	];
	for (case, config, cargo) in cases {
		let out = scratch().join("crates").join(case);
		let mut args: Vec<&std::ffi::OsStr> = vec!["--out".as_ref(), out.as_ref()];
		args.extend(cargo.iter().map(std::ffi::OsStr::new));
		let output = driver("crates", &fixture("crates").join(config), &args, "build");
		rejected(&out, &output, &fixture("crates").join(format!("{case}.txt")));
	}
}

/// The errors of a failed translation, each with where it points, against `expected`: by
/// item rather than line and sorted, so that a case added or removed moves no other's.
fn rejected(out: &Path, output: &Output, expected: &Path) {
	assert!(!output.status.success(), "translating {} succeeded", expected.display());
	assert!(!out.join("lib.ts").exists(), "a failed translation wrote output");
	let stderr = String::from_utf8_lossy(&output.stderr);
	// Each error and where it points, without rustc's rendering of the source, and with a
	// dependency's source from wherever cargo keeps it.
	let mut errors = Vec::new();
	let mut lines = stderr.lines().peekable();
	while let Some(line) = lines.next() {
		if let Some(error) = line.strip_prefix("error: rust2-ts: ") {
			let mut message = error.to_string();
			// What goes on in the lines after, as `tsc`'s messages do.
			while let Some(more) = lines
				.peek()
				.filter(|l| l.starts_with("   ") && !l.trim_start().starts_with("--> "))
			{
				message.push_str(&format!("\n{more}"));
				lines.next();
			}
			let at = lines
				.peek()
				.and_then(|l| l.trim_start().strip_prefix("--> "))
				.map(|at| {
					// rustc names a file with the host's separators.
					let at = at.replace(std::path::MAIN_SEPARATOR, "/");
					at.split_once("/registry/src/")
						.map_or(&*at, |(_, rest)| rest.split_once('/').map_or(rest, |(_, path)| path))
						.to_string()
				});
			errors.push((at, message));
		}
	}
	expect(expected, &listed(errors));
}

/// Each refusal on a line, sorted, those without a span first: where it points as its
/// item and the line and column from where that starts, so a case added elsewhere moves
/// none of them.
fn listed(errors: Vec<(Option<String>, String)>) -> String {
	let mut errors: Vec<_> = errors
		.into_iter()
		.map(|(at, message)| (at.map(|at| keyed(&at)), closures(&message)))
		.collect();
	errors.sort();
	let mut got = String::new();
	for (at, message) in &errors {
		match at {
			Some((file, item, line, col)) if item.is_empty() => got.push_str(&format!("{file}:{line}:{col}: ")),
			Some((file, item, line, col)) => got.push_str(&format!("{file}:{item}{line:+}:{col}: ")),
			None => {}
		}
		got.push_str(message);
		got.push('\n');
	}
	got
}

/// Compare `got` with the snapshot at `path`, or rewrite it under `UPDATE_EXPECT`.
fn expect(path: &Path, got: &str) {
	if std::env::var_os("UPDATE_EXPECT").is_some() {
		std::fs::write(path, got).unwrap();
		return;
	}
	let want = std::fs::read_to_string(path).unwrap_or_default();
	assert!(
		got == want,
		"{} differs; rerun with UPDATE_EXPECT=1\n{}",
		path.display(),
		diff(&want, got)
	);
}

/// `text` with each closure's span, `{closure@file:line:col: line:col}`, keyed by item.
fn closures(text: &str) -> String {
	let mut out = String::new();
	let mut rest = text;
	while let Some((before, after)) = rest.split_once("{closure@") {
		let (span, after) = after.split_once('}').unwrap();
		let (start, end) = span.split_once(": ").unwrap();
		let span = match keyed(start) {
			(_, item, ..) if item.is_empty() => span.to_string(),
			(file, item, line, col) => {
				let (end_line, end_col) = end.split_once(':').unwrap();
				let lines =
					end_line.parse::<i64>().unwrap() - start.rsplit(':').nth(1).unwrap().parse::<i64>().unwrap();
				format!("{file}:{item}{line:+}:{col}: {:+}:{end_col}", line + lines)
			}
		};
		out.push_str(&format!("{before}{{closure@{span}}}"));
		rest = after;
	}
	out.push_str(rest);
	out
}

/// Where `at`, a `file:line:col`, points: the file, the item there, the line counted from
/// the item's own, and the column. A file outside this crate, as a dependency's, keys by
/// its line, with no item.
fn keyed(at: &str) -> (String, String, i64, i64) {
	let mut parts = at.rsplitn(3, ':');
	let (Some(col), Some(line), Some(file)) = (parts.next(), parts.next(), parts.next()) else {
		panic!("{at} is no file:line:col");
	};
	let (line, col): (i64, i64) = (line.parse().unwrap(), col.parse().unwrap());
	// rustc names a file with the host's separators.
	let file = file.replace(std::path::MAIN_SEPARATOR, "/");
	// Relative to the nightly workspace's root, where cargo runs rustc.
	let Ok(text) = std::fs::read_to_string(manifest_dir().parent().unwrap().join(&file)) else {
		return (file, String::new(), line, col);
	};
	let lines: Vec<&str> = text.lines().collect();
	// Each item's name, the line its docs and attributes start at, and its header's.
	let items: Vec<(String, usize, usize)> = (lines.iter().enumerate())
		.filter_map(|(i, header)| {
			let name = item(header)?;
			let mut first = i;
			while first > 0 && (lines[first - 1].starts_with("///") || lines[first - 1].starts_with("#[")) {
				first -= 1;
			}
			Some((name, first, i))
		})
		.collect();
	// The last item that starts at or before the line.
	let (name, _, header) = (items.iter())
		.take_while(|(_, first, _)| (*first as i64) < line)
		.last()
		.unwrap_or_else(|| panic!("{at} is in no item"));
	assert!(
		items.iter().filter(|(n, ..)| n == name).count() == 1,
		"{file} has two items named {name}, which errors in it can't tell apart"
	);
	(file, name.clone(), line - *header as i64 - 1, col)
}

/// The name of the item a line at the top level of a file starts, if it starts one: a
/// function's, a type's, a trait's, or a static's name, an impl's header, or a macro's
/// name and `!`.
fn item(line: &str) -> Option<String> {
	if !line.starts_with(|c: char| c.is_ascii_lowercase()) {
		return None;
	}
	let ident = |s: &str| {
		s.split(|c: char| !(c.is_alphanumeric() || c == '_'))
			.next()
			.unwrap()
			.to_string()
	};
	if let Some(header) = line.strip_prefix("impl") {
		return Some(format!("impl{}", header.trim_end_matches('{').trim_end()));
	}
	if let Some(name) = line.strip_prefix("macro_rules! ") {
		return Some(format!("{}!", ident(name)));
	}
	if let Some((name, _)) = line.split_once("! ").filter(|(name, _)| !name.contains(' ')) {
		return Some(format!("{name}!"));
	}
	let mut words = line
		.split_whitespace()
		.skip_while(|w| ["pub", "pub(crate)", "async", "unsafe"].contains(w));
	let kind = words.next()?;
	if ![
		"fn", "struct", "enum", "union", "trait", "static", "const", "type", "mod",
	]
	.contains(&kind)
	{
		return None;
	}
	let name = words.find(|w| *w != "mut")?;
	Some(ident(name))
}

/// A census of a config without roots ranks every refusal in the crate, reached from each
/// of its items, and succeeds where translation fails.
#[test]
fn census() {
	let census = scratch().join("census").join("census.md");
	let config = fixture("census").join("ts.toml");
	let output = driver("census", &config, &["--census".as_ref(), census.as_ref()], "census");
	assert!(
		output.status.success(),
		"the census failed:\n{}",
		String::from_utf8_lossy(&output.stderr)
	);
	expect(
		&fixture("census").join("census.md"),
		&std::fs::read_to_string(&census).unwrap(),
	);
}

/// A census of `reject` from each of its items, a generic one lowered over its type
/// parameters, which no root reaches: each span it lists, keyed as `reject`'s errors are.
#[test]
fn reject_census() {
	let census = scratch().join("reject").join("census.md");
	let config = fixture("reject").join("census.toml");
	let output = driver("reject", &config, &["--census".as_ref(), census.as_ref()], "census");
	assert!(
		output.status.success(),
		"the census of reject failed:\n{}",
		String::from_utf8_lossy(&output.stderr)
	);
	let census = std::fs::read_to_string(&census).unwrap();
	let spans = census.split_once("\n## Spans\n").expect("a census lists its spans").1;
	let errors = spans
		.lines()
		.filter_map(|line| line.strip_prefix("- "))
		.map(|line| {
			let (at, message) = line.split_once(": ").unwrap();
			(Some(at.to_string()), message.to_string())
		})
		.collect();
	expect(&fixture("reject").join("census.txt"), &listed(errors));
}

/// One target directory keeps what it checked against each sysroot apart: a crate
/// checked against another std is never loaded. Switching sysroots checks a registry
/// dependency again, and switching back checks none. The other sysroot is the same std by
/// another path, which is all that tells sysroots apart.
#[test]
fn sysroot() {
	let Some(std) = std::env::var("RUST2_TS_SYSROOT").ok().filter(|dir| !dir.is_empty()) else {
		// Each target directory checks its own std instead.
		return;
	};
	let name = Path::new(&std).file_name().unwrap().to_str().unwrap();
	let other = format!("{std}/../{name}");
	let dir = scratch().join("sysroot");
	let _ = std::fs::remove_dir_all(&dir);
	let checked = |sysroot: &str| {
		let output = Command::new(env!("CARGO_BIN_EXE_rust2-ts"))
			.arg("--config")
			.arg(fixture("census").join("ts.toml"))
			.arg("--census")
			.arg(dir.join("census.md"))
			.env("CARGO_TARGET_DIR", dir.join("build"))
			.env("RUST2_TS_SYSROOT", sysroot)
			.output()
			.expect("running rust2-ts");
		let stderr = String::from_utf8_lossy(&output.stderr);
		assert!(
			output.status.success(),
			"the census against {sysroot} failed:\n{stderr}"
		);
		stderr
			.lines()
			.filter_map(|line| line.trim_start().strip_prefix("Checking "))
			.map(|line| line.split(' ').next().unwrap().to_string())
			.collect::<Vec<_>>()
	};
	let all = checked(&std);
	assert!(all.iter().any(|c| c == "bytes"), "bytes was not checked: {all:?}");
	assert_eq!(
		checked(&other),
		all,
		"switching to {other} kept a crate checked against {std}"
	);
	assert_eq!(
		checked(&std),
		["census-fixture"],
		"switching back to {std} checked its crates again"
	);
}

/// Selects the fixture's own getrandom backend, which `rand::rng()` seeds from natively:
/// wasm32 has no OS to read. Only getrandom's flags change, so nothing else rebuilds.
const GETRANDOM: &str = r#"profile.differential.package.getrandom.rustflags=["--cfg", 'getrandom_backend="custom"']"#;

/// `bytes`, `rand`, and `tracing`, which translation maps without a binding or config:
/// it picks getrandom's backend itself, as a browser's binary would.
#[test]
fn stock() {
	let out = scratch().join("stock").join("out");
	let config = fixture("stock").join("ts.toml");
	let output = driver("stock", &config, &["--out".as_ref(), out.as_ref()], "build");
	assert!(
		output.status.success(),
		"translating stock failed:\n{}",
		String::from_utf8_lossy(&output.stderr)
	);
	snapshot("stock", &out);
	// A hand-written caller, which names the cases and inputs the generated ones never reach.
	std::fs::copy(fixture("stock").join("caller.ts"), out.join("caller.ts")).unwrap();
	typecheck(&out);
	// As many random inputs per case as each had of 5,000 picked by their first byte.
	differential(
		&workspace(),
		"stock-fixture",
		&["--config", GETRANDOM],
		&out,
		"caller.ts",
		320,
	);
}

/// tokio's `sync` channels and `select!`, which translation maps without a binding or
/// config, against tokio itself: each log shows the values, their order and drops, the
/// errors, and when each waiting task was woken and became ready.
#[test]
fn tokio() {
	let out = scratch().join("tokio").join("out");
	let config = fixture("tokio").join("ts.toml");
	let output = driver("tokio", &config, &["--out".as_ref(), out.as_ref()], "build");
	assert!(
		output.status.success(),
		"translating tokio failed:\n{}",
		String::from_utf8_lossy(&output.stderr)
	);
	snapshot("tokio", &out);
	// A hand-written caller, which names the cases and the scripts random steps rarely reach.
	std::fs::copy(fixture("tokio").join("caller.ts"), out.join("caller.ts")).unwrap();
	typecheck(&out);
	differential(&workspace(), "tokio-fixture", &[], &out, "caller.ts", 2000);
}

/// A translation over earlier output retires its stale modules and their maps, and leaves
/// everything else, including what links lead to, as it was; a destination it didn't
/// write, or behind a link, fails the translation before anything changes.
#[test]
fn regenerate() {
	const HEADER: &str = "// Generated by rust2-ts. Do not edit.\n";
	let dir = scratch().join("names").join("regenerate");
	let _ = std::fs::remove_dir_all(&dir);
	let (out, outside) = (dir.join("out"), dir.join("outside"));
	let config = fixture("names").join("ts.toml");
	// Its own build, which a concurrent translation of the same fixture would race.
	let run = || driver("names", &config, &["--out".as_ref(), out.as_ref()], "regenerate");
	let output = run();
	assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
	let first = sources(&out);

	let write = |path: &Path, text: &str| {
		std::fs::create_dir_all(path.parent().unwrap()).unwrap();
		std::fs::write(path, text).unwrap();
	};
	let stale = [
		"stale.ts",
		"stale.ts.map",
		"old/deep.ts",
		"old/deep.ts.map",
		"mixed/deep.ts",
	];
	for file in stale {
		// A translated module names its map; the map's own text doesn't matter.
		let name = Path::new(file).file_name().unwrap().to_str().unwrap();
		write(&out.join(file), &format!("{HEADER}//# sourceMappingURL={name}.map\n"));
	}
	let kept = [
		("notes.ts", "// mine\n"),
		("notes.ts.map", "{}"),
		("orphan.ts.map", "{}"),
		// The runtime names no map, so one beside it is another tool's.
		("rs.ts.map", "{}"),
		("mixed/mine.txt", "mine"),
	];
	for (file, text) in kept {
		write(&out.join(file), text);
	}
	std::fs::create_dir_all(out.join("empty")).unwrap();
	let linked = [("linked.ts", HEADER), ("linked.ts.map", "{}"), ("target.ts", HEADER)];
	for (file, text) in linked {
		write(&outside.join(file), text);
	}
	symlink(&outside, &out.join("link"));
	symlink(&outside.join("linked.ts"), &out.join("file.ts"));

	let output = run();
	assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
	assert_eq!(sources(&out), first);
	for file in stale {
		assert!(!out.join(file).exists(), "{file} stayed");
	}
	assert!(!out.join("old").exists(), "old/ stayed");
	for (file, text) in kept {
		assert_eq!(std::fs::read_to_string(out.join(file)).unwrap(), text, "{file}");
	}
	assert!(out.join("empty").is_dir());
	for (file, text) in linked {
		assert_eq!(std::fs::read_to_string(outside.join(file)).unwrap(), text, "{file}");
		assert_eq!(std::fs::read_to_string(out.join("link").join(file)).unwrap(), text);
	}
	assert!(out.join("file.ts").is_symlink());

	// A module's file that isn't the translator's, one behind a link, then a map that isn't a file.
	let bytes = out.join("bytes.ts");
	let generated = std::fs::read_to_string(&bytes).unwrap();
	let refused = |want: &str| {
		let before = sources(&out);
		let output = run();
		let stderr = String::from_utf8_lossy(&output.stderr);
		assert!(!output.status.success() && stderr.contains(want), "{stderr}");
		assert_eq!(sources(&out), before, "a refused translation changed the output");
	};
	write(&bytes, "// mine\n");
	refused("bytes.ts isn't from rust2-ts");
	assert_eq!(std::fs::read_to_string(&bytes).unwrap(), "// mine\n");
	std::fs::remove_file(&bytes).unwrap();
	symlink(&outside.join("target.ts"), &bytes);
	refused("bytes.ts is a link");
	assert_eq!(std::fs::read_to_string(outside.join("target.ts")).unwrap(), HEADER);
	std::fs::remove_file(&bytes).unwrap();
	write(&bytes, &generated);
	// A map's destination that isn't a file, beside the generated module that names it.
	let map = out.join("bytes.ts.map");
	let generated_map = std::fs::read_to_string(&map).unwrap();
	std::fs::remove_file(&map).unwrap();
	std::fs::create_dir(&map).unwrap();
	refused("bytes.ts.map isn't from rust2-ts");
	std::fs::remove_dir(&map).unwrap();
	write(&map, &generated_map);
	let output = run();
	assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
	assert_eq!(sources(&out), first);

	// The type check's scratch project, behind a link.
	symlink(&outside.join("target.ts"), &out.join("rs/bind.json"));
	refused("bind.json is a link");
	assert_eq!(std::fs::read_to_string(outside.join("target.ts")).unwrap(), HEADER);

	// Which a translation of the runtime alone, which type-checks nothing, never touches.
	let roots = dir.join("runtime.toml");
	let names = std::fs::read_to_string(&config).unwrap();
	std::fs::write(&roots, names.replace(r#"roots = ["run"]"#, "roots = []")).unwrap();
	let output = driver("names", &roots, &["--out".as_ref(), out.as_ref()], "regenerate");
	assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
	assert!(sources(&out).is_empty());
	assert!(out.join("rs/bind.json").is_symlink());
}

/// A map names its sources from the output's path as written, as a consumer resolving them
/// as URLs does, even where a link puts the output elsewhere, here at another depth, as a
/// target directory linked into a cache does.
#[test]
fn maps_through_a_link() {
	let dir = scratch().join("names").join("linked");
	let _ = std::fs::remove_dir_all(&dir);
	let real = dir.join("elsewhere").join("deeper");
	std::fs::create_dir_all(&real).unwrap();
	let out = dir.join("out");
	symlink(&real, &out);
	let config = fixture("names").join("ts.toml");
	// Its own build, which a concurrent translation of the same fixture would race.
	let output = driver("names", &config, &["--out".as_ref(), out.as_ref()], "linked");
	assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
	assert!(!sources(&out).is_empty());
	maps(&out);
}
