//! Each fixture under `fixtures/` is translated, compared with its `expected/` snapshot,
//! type-checked with `tsc`, and, if it has a harness, run against its native build.
//!
//! Run through `just ts test` so the differential modules are ready before nextest starts.
//! `UPDATE_EXPECT=1 just ts test --test fixtures` rewrites the snapshots.
//!
//! Each translation, native build, type check, and differential run is a [`Step`], replayed
//! while everything it reads is unchanged, so a run after an edit runs only what the edit
//! reaches.

use std::path::{Path, PathBuf};
use std::process::{Command, Output};

use rust2_driver_launch::sysroot;
use rust2_step as step;
use step::{Step, Tests};

const TARGET: &str = "wasm32-unknown-unknown";

/// The native side's profile, from `Cargo.toml`.
const PROFILE: &str = "differential";

/// The tests of rust2-ts, whose package's directory holds theirs.
static TESTS: Tests = step::tests!("rust2-ts");

/// rust2-ts's directory, which holds this package.
fn manifest_dir() -> PathBuf {
	TESTS.driver_dir().to_path_buf()
}

/// The tests' scratch, apart from every other driver's in the workspace's shared target.
fn scratch() -> PathBuf {
	TESTS.scratch()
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

/// `path` with `suffix` appended to its name: where a file about the output directory `path`
/// goes, beside it, outside what a step reads of it.
fn beside(path: &Path, suffix: &str) -> PathBuf {
	let mut name = path.as_os_str().to_owned();
	name.push(suffix);
	name.into()
}

/// Where the driver writes the translation for `out`, beside it at its depth, so the source
/// maps' relative paths hold in both: `out` is a copy with the hand-written callers beside the
/// translation, which in the driver's own directory would change what a replay finds there.
fn generated(out: &Path) -> PathBuf {
	beside(out, ".gen")
}

/// What translating fixture `name`, or building it natively, reads besides its program,
/// arguments, and environment: the fixture's files, the files beside each directory above it
/// up to `fixtures/`, such as the `lang` fixtures' harness and the fixtures' workspace's
/// manifest and lockfile, cargo's config wherever cargo reads it, and `inputs`. Left out is
/// what only the checks after translation read, or what a test writes: a fixture's snapshots
/// (`expected/`), hand-written callers and expected errors beside its manifest, the shared
/// callers, and the target directory `just ts lint` builds a fixture of its own workspace in.
/// [`Build::prepare`] checks that cargo compiled nothing outside these.
fn fixture_reads(name: &str, inputs: &[&Path]) -> Vec<PathBuf> {
	let fixtures = manifest_dir().join("fixtures");
	let dir = fixture(name);
	let downstream = |path: &Path| path.extension().is_some_and(|e| e == "ts" || e == "txt" || e == "md");
	let mut reads = Vec::new();
	let mut stack = vec![dir.clone()];
	while let Some(next) = stack.pop() {
		for entry in std::fs::read_dir(&next).unwrap() {
			let entry = entry.unwrap();
			let path = entry.path();
			if entry.file_type().unwrap().is_dir() {
				if !["target", "expected"].iter().any(|skip| entry.file_name() == *skip) {
					stack.push(path);
				}
			} else if next != dir || !downstream(&path) {
				reads.push(path);
			}
		}
	}
	for shared in dir.ancestors().skip(1).take_while(|up| up.starts_with(&fixtures)) {
		for entry in std::fs::read_dir(shared).unwrap() {
			let entry = entry.unwrap();
			if entry.file_type().unwrap().is_file() && !downstream(&entry.path()) {
				reads.push(entry.path());
			}
		}
	}
	if name == "web" {
		let web = lexical(&manifest_dir().join("../../web/kodecs"));
		reads.extend(["src", "Cargo.toml", "harness/src", "harness/Cargo.toml"].map(|path| web.join(path)));
		reads.push(lexical(&web.join("../../Cargo.toml")));
	}
	if name == "zlib" {
		let dir = zlib_dir();
		reads.extend([
			dir.join("src"),
			dir.join("Cargo.toml"),
			dir.join("harness/report.rs"),
			lexical(&dir.join("../../Cargo.toml")),
		]);
	}
	reads.sort();
	let home = std::env::var_os("CARGO_HOME")
		.map(PathBuf::from)
		.or_else(|| std::env::home_dir().map(|home| home.join(".cargo")));
	for config in dir.ancestors().map(|up| up.join(".cargo")).chain(home) {
		reads.extend([config.join("config.toml"), config.join("config")]);
	}
	reads.extend(inputs.iter().map(|input| input.to_path_buf()));
	reads
}

/// The sources the make-style dep-info at `path` lists for its one target.
fn dep_sources(path: &Path) -> Vec<PathBuf> {
	let text = std::fs::read_to_string(path).unwrap_or_else(|err| panic!("reading {}: {err}", path.display()));
	let line = text.lines().next().unwrap_or_default();
	let (_, sources) = line
		.split_once(": ")
		.unwrap_or_else(|| panic!("{} names no target", path.display()));
	// Make escapes a space in a path with a backslash.
	let mut paths = Vec::new();
	let mut current = String::new();
	let mut chars = sources.chars();
	while let Some(c) = chars.next() {
		match c {
			'\\' if chars.clone().next() == Some(' ') => current.push(chars.next().unwrap()),
			' ' => paths.extend((!current.is_empty()).then(|| PathBuf::from(std::mem::take(&mut current)))),
			c => current.push(c),
		}
	}
	paths.extend((!current.is_empty()).then(|| PathBuf::from(current)));
	paths
}

/// `paths` as the borrowed list a [`Step`] takes.
fn refs(paths: &[PathBuf]) -> Vec<&Path> {
	paths.iter().map(PathBuf::as_path).collect()
}

/// `cmd`, the driver on fixture `name` writing `written`, as a step whose stamp is beside it:
/// replayed while the driver, its arguments, environment, and what it reads,
/// [`fixture_reads`] with `inputs`, are unchanged. Expected to succeed unless `fails`.
fn driven(cmd: &mut Command, name: &str, written: &Path, inputs: &[&Path], fails: bool) -> Output {
	let reads = fixture_reads(name, inputs);
	let step = Step {
		tests: &crate::TESTS,
		stamp: &step::stamp(written),
		reads: &refs(&reads),
		writes: &[written],
	};
	match fails {
		false => step.attempt(cmd),
		true => step.output(cmd),
	}
}

/// Translate fixture `name` with `cmd`, the driver writing [`generated`] for `out`, as a step
/// ([`driven`]), failing with its errors if it fails, then make `out` its copy.
fn translate_for(cmd: &mut Command, name: &str, out: &Path, inputs: &[&Path], what: &str) {
	let generated = generated(out);
	let output = driven(cmd, name, &generated, inputs, false);
	assert!(
		output.status.success(),
		"translating {what} failed:\n{}",
		String::from_utf8_lossy(&output.stderr)
	);
	step::mirror(&generated, out);
}

fn cargo() -> Command {
	let mut cmd = Command::new(std::env::var_os("CARGO").unwrap_or_else(|| "cargo".into()));
	cmd.env_remove("RUSTC_WORKSPACE_WRAPPER")
		.env_remove("CARGO_BUILD_WARNINGS");
	cmd
}

/// The shared manifest for fixtures without a standalone workspace.
fn workspace() -> PathBuf {
	manifest_dir().join("fixtures").join("Cargo.toml")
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

/// The command that runs the driver on the package of `manifest`, in the build directory
/// `build` has for the package: cargo locks a target directory for the whole of a check, which
/// holds the whole translation, so packages sharing one would translate one at a time.
fn driver_at(manifest: &Path, config: &Path, args: &[&std::ffi::OsStr], build: &str) -> Command {
	let package = manifest.parent().unwrap();
	let rel = (package.strip_prefix(manifest_dir().join("fixtures")))
		.or_else(|_| package.strip_prefix(scratch()))
		.unwrap_or_else(|_| {
			panic!(
				"{} is neither a fixture nor in the scratch directory",
				package.display()
			)
		});
	let target = scratch().join(build).join(rel);
	let mut command = Command::new(TESTS.driver());
	command
		.arg("--config")
		.arg(config)
		.arg("--manifest-path")
		.arg(manifest)
		.args(args)
		.env("CARGO_TARGET_DIR", target)
		.env("RUSTFLAGS", remap());
	command
}

/// The flags that name cargo's home `/cargo` in both builds, so the files of the registry's
/// crates, which a hook's locations name, are named alike on any host, and tokio's `sync`
/// module `tokio/channels` and bytes' `src` `bytes/source`, remaps of a directory within a
/// crate, which the locations of their panics must follow as native does.
fn remap() -> String {
	static FLAGS: std::sync::OnceLock<String> = std::sync::OnceLock::new();
	// Once a test run, rather than a `cargo fetch` in each test's process.
	TESTS.once(&FLAGS, "remap", remap_flags).clone()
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
	// The fixtures' workspace's lockfile, which resolves them.
	let lock = std::fs::read_to_string(workspace().with_file_name("Cargo.lock")).unwrap();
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

/// The output directory of fixture `name`'s translation with its `ts.toml`.
fn out_of(name: &str) -> PathBuf {
	scratch().join(name).join("out")
}

/// The driver on fixture `name`'s `ts.toml` into the directory `into`.
fn plain(name: &str, into: &Path) -> Command {
	driver_command(
		name,
		&fixture(name).join("ts.toml"),
		&["--out".as_ref(), into.as_ref()],
		"build",
	)
}

/// The driver on fixture `name`'s `ts.toml` into `into`, its crate built with `feature`.
fn featured(name: &str, feature: &str, into: &Path, build: &str) -> Command {
	let args = [
		"--out".as_ref(),
		into.as_os_str(),
		"--".as_ref(),
		"--features".as_ref(),
		feature.as_ref(),
	];
	driver_command(name, &fixture(name).join("ts.toml"), &args, build)
}

/// Translate fixture `name` with its `ts.toml` into [`out_of`] it, as [`translate_for`] does.
fn translated(name: &str) -> PathBuf {
	let out = out_of(name);
	translate_for(&mut plain(name, &generated(&out)), name, &out, &[], name);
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
	// The pinned compiler produces this asset locally. Never commit its bytes.
	let asset = (name == "zlib").then(|| std::fs::read_to_string(zlib_dir().join("src/web/zlib.wasm.b64")).unwrap());
	let got: Vec<_> = sources(out)
		.into_iter()
		.filter(|(rel, _)| snapshotted(name, rel))
		.map(|(rel, text)| {
			let text = match &asset {
				Some(bytes) => text.replace(bytes, "<zlib.wasm.b64>"),
				None => text,
			};
			(rel, slashed_locations(&mask_type_ids(&text)))
		})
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
/// translates the shared harness, and std's output it reaches, so only `values` keeps the
/// harness and only `iters`, `shapes`, and `collections` keep std's output; the others still
/// type-check and run theirs against native Rust.
fn snapshotted(name: &str, rel: &Path) -> bool {
	let Some(group) = name.strip_prefix("lang/") else {
		return true;
	};
	if rel == Path::new("harness.ts") {
		return group == "values";
	}
	["iters", "shapes", "collections"].contains(&group)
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

/// Type-check the output as strict, erasable TypeScript, which Node runs as is, as a step:
/// replayed while `tsc`, the output, the settings it extends, and any `@types` it would find
/// above the output are unchanged.
fn typecheck(out: &Path) {
	// The runtime's settings: strict, and erasable so Node runs it as is. The binding of
	// flate2's streams' module, which rust2-ffi generates, reads ES2024's string checks.
	let runtime = manifest_dir().join("runtime").join("tsconfig.json");
	let lib = match out.join("rs").join("flate").is_dir() {
		true => ", \"compilerOptions\": { \"lib\": [\"es2024\", \"esnext.disposable\", \"dom\"] }",
		false => "",
	};
	step::copy(&runtime, &out.join("tsconfig.runtime.json"));
	let config =
		format!("{{ \"extends\": \"./tsconfig.runtime.json\", \"files\": [], \"include\": [\"**/*.ts\"]{lib} }}\n");
	step::write(&out.join("tsconfig.json"), config);
	let mut reads = vec![out.to_path_buf()];
	reads.extend(out.ancestors().map(|up| up.join("node_modules").join("@types")));
	let output = Step {
		tests: &crate::TESTS,
		stamp: &beside(out, ".tsc.stamp"),
		reads: &refs(&reads),
		writes: &[],
	}
	.try_compile(Command::new("tsc").arg("-p").arg(out));
	assert!(
		output.status.success(),
		"tsc rejected the output:\n{}{}",
		String::from_utf8_lossy(&output.stdout),
		String::from_utf8_lossy(&output.stderr)
	);
}

/// Packages built by one Cargo invocation. A feature build must have its own invocation:
/// Cargo would unify its features with the default build of the same package.
struct Build {
	names: &'static [&'static str],
	feature: Option<&'static str>,
}

const SHARE_FEATURES: [&str; 3] = ["call", "pointer", "unwritten"];

fn builds() -> impl Iterator<Item = Build> {
	let plain = |names| Build { names, feature: None };
	[
		plain(&[
			"bind",
			"codec",
			"crates",
			"flate",
			"share",
			"task",
			"tokio",
			"lang/adaptors",
			"lang/cells",
			"lang/collections",
			"lang/dyns",
			"lang/ends",
			"lang/floats",
			"lang/futures",
			"lang/ints",
			"lang/iters",
			"lang/numbers",
			"lang/orders",
			"lang/panics",
			"lang/shapes",
			"lang/slices",
			"lang/strs",
			"lang/values",
		]),
		plain(&["stock"]),
		plain(&["model"]),
		plain(&["bindgen"]),
		plain(&["encoder"]),
		plain(&["web"]),
		plain(&["zlib"]),
		Build {
			names: &["lang/panics"],
			feature: Some("hook"),
		},
	]
	.into_iter()
	.chain(SHARE_FEATURES.map(|feature| Build {
		names: &["share"],
		feature: Some(feature),
	}))
}

impl Build {
	/// Keep one stamp per module. On the first miss Cargo builds the whole group, then
	/// each changed fixture checks its own dep-info and saves its own copy.
	fn prepare(&self) {
		if self.names == ["zlib"] {
			embed_zlib();
		}
		let target_dir = scratch().join("wasm");
		let manifest = match self.names {
			[name @ ("model" | "bindgen" | "encoder" | "web" | "zlib")] => fixture(name).join("Cargo.toml"),
			_ => workspace(),
		};
		let package = |name: &str| format!("{}-fixture", name.replace('/', "-"));
		let command = || {
			let mut cmd = cargo();
			cmd.args([
				"build",
				"--locked",
				"--target",
				TARGET,
				"--profile",
				PROFILE,
				"--target-dir",
			])
			.arg(&target_dir)
			.env("CARGO_UNSTABLE_PROFILE_RUSTFLAGS", "true")
			.env(
				"RUSTFLAGS",
				if self.names == ["encoder"] {
					encoder_flags()
				} else {
					remap()
				},
			)
			.arg("--manifest-path")
			.arg(&manifest);
			for name in self.names {
				cmd.arg("--package").arg(package(name));
			}
			if matches!(self.names, ["stock" | "model"]) {
				cmd.args(["--config", GETRANDOM]);
			}
			if let Some(feature) = self.feature {
				cmd.args(["--features", feature]);
			}
			cmd
		};
		let cmd = command();
		let build = std::cell::OnceCell::new();
		for &name in self.names {
			let wasm = module(name, self.feature);
			let reads = fixture_reads(name, &[&manifest]);
			Step {
				tests: &TESTS,
				stamp: &step::stamp(&wasm),
				reads: &refs(&reads),
				writes: &[&wasm],
			}
			.check(&cmd, || {
				build.get_or_init(|| {
					assert!(command().status().expect("running cargo").success(), "{cmd:?} failed");
				});
				let built = target_dir
					.join(TARGET)
					.join(PROFILE)
					.join(package(name).replace('-', "_"));
				// A #[path] outside these reads would let an edit replay a stale step.
				for source in dep_sources(&built.with_extension("d")) {
					let source = lexical(&source);
					assert!(
						reads.iter().any(|read| source.starts_with(read)),
						"{name} compiles {}, which its steps don't read: keep it in the fixture or beside it",
						source.display()
					);
				}
				step::copy(&built.with_extension("wasm"), &wasm);
			});
		}
		if self.names == ["bindgen"] {
			prepare_bindgen();
		}
	}
}

fn module(name: &str, feature: Option<&str>) -> PathBuf {
	beside(&scratch().join(name).join(feature.unwrap_or("out")), ".wasm")
}

/// Run by the test recipe with libtest before nextest starts any test's clock.
#[test]
#[ignore = "just ts test prepares the differential modules before nextest"]
fn prebuild() {
	let selected = std::env::var_os("RUST2_TS_PREBUILD");
	let builds = builds().filter_map(|mut build| {
		if let Some(name) = &selected {
			let fixture = build.names.iter().find(|&&fixture| name == fixture)?;
			build.names = std::slice::from_ref(fixture);
		}
		Some(build)
	});
	// With --run-ignored all, nextest also selects this test. Only check the handoff.
	if std::env::var_os("NEXTEST_RUN_ID").is_some() {
		for build in builds {
			for name in build.names {
				native(name, build.feature);
			}
		}
		return;
	}
	// The FFI facade has its own targets and needs none of the native modules.
	// Keep builds sharing the native target serial, including each feature's copy.
	std::thread::scope(|scope| {
		for build in builds {
			if build.names.contains(&"flate") && std::env::var_os("RUST2_TS_SKIP_FLATE").is_none() {
				scope.spawn(prepare_flate);
			}
			build.prepare();
		}
	});
}

/// The recipe sets `RUST2_TS_PREBUILT` only after every stamp and its output have been checked. Recomputing
/// Cargo's key under nextest would include the runner's different dynamic library path.
fn native(name: &str, feature: Option<&str>) -> PathBuf {
	assert!(
		builds().any(|build| build.feature == feature && build.names.contains(&name)),
		"no native build for {name} {feature:?}"
	);
	let wasm = module(name, feature);
	assert!(
		std::env::var_os("RUST2_TS_PREBUILT").is_some() && step::stamp(&wasm).is_file() && wasm.is_file(),
		"run just ts test to prepare {}",
		wasm.display()
	);
	wasm
}

/// Run wasm-bindgen while the driver translates the same fixture.
fn overlapped<N: Send, T>(native: impl FnOnce() -> N + Send, translate: impl FnOnce() -> T) -> (N, T) {
	std::thread::scope(|scope| {
		let native = scope.spawn(native);
		let translated = translate();
		let built = native.join().unwrap_or_else(|panic| std::panic::resume_unwind(panic));
		(built, translated)
	})
}

/// The salt `inputs.ts` mixes into every random input's seed: `RUST2_TS_SALT`, which the
/// nightly sets afresh each run and a failure's output prints, or zero, so the merge gate's
/// inputs never change. An argument of each step, so a new salt never replays an old run.
fn salt() -> String {
	std::env::var("RUST2_TS_SALT")
		.ok()
		.filter(|salt| !salt.is_empty())
		.unwrap_or_else(|| "0".into())
}

/// Run the native module `wasm` and the translation in `out`, through its module `entry`,
/// on the same inputs: `wasm` with wasm-bindgen's JS `glue`, the `_bg.js` its CLI made, if
/// it imports any. A step, replayed while Node, the modules, the harness's scripts, and the
/// arguments are unchanged.
fn compare(wasm: &Path, out: &Path, entry: &str, cases: u32, glue: Option<&Path>) {
	step::write(&out.join("package.json"), "{ \"type\": \"module\" }\n");
	let tests = manifest_dir().join("tests");
	// Every script beside the harness, which it may import, but the fuzzer, which none does.
	let mut reads: Vec<PathBuf> = std::fs::read_dir(&tests)
		.unwrap()
		.map(|entry| entry.unwrap().path())
		.filter(|path| path.extension().is_some_and(|e| e == "ts") && !path.ends_with("fuzz.ts"))
		.collect();
	reads.sort();
	reads.extend([out.to_path_buf(), wasm.to_path_buf()]);
	// The glue's directory, whose other modules it imports.
	reads.extend(glue.map(|glue| glue.parent().unwrap().to_path_buf()));
	// Disable V8's background compilation and collection within each isolate.
	// Independent scripts can still run in parallel on separate Node workers.
	let mut cmd = Command::new("node");
	cmd.arg("--single-threaded")
		.arg(tests.join("differential.ts"))
		.arg(wasm)
		.arg(out.join(entry))
		.arg(cases.to_string())
		.arg(salt())
		.args(glue);
	let output = Step {
		tests: &crate::TESTS,
		stamp: &beside(out, ".node.stamp"),
		reads: &refs(&reads),
		writes: &[],
	}
	.attempt(&mut cmd);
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
	let wasm = native("codec", None);
	let out = translated("codec");
	snapshot("codec", &generated(&out));
	step::write(&out.join("shake.ts"), SHAKE);
	step::copy(&fixture("codec").join("caller.ts"), &out.join("caller.ts"));
	typecheck(&out);
	// As many random inputs per case as each had of 20,000 picked by their first byte.
	compare(&wasm, &out, "caller.ts", 2_300, None);
	shake(&out);
}

/// Mutated inputs [`codec_fuzz`] runs.
const FUZZ_RUNS: u32 = 300_000;

/// The codec's translation fuzzed against its wasm32 build, guided by coverage of the
/// translation, from the salt [`salt`] reads.
#[test]
#[ignore = "a long run: nightly"]
fn codec_fuzz() {
	let wasm = native("codec", None);
	let out = translated("codec");
	step::write(&out.join("package.json"), "{ \"type\": \"module\" }\n");
	step::copy(&fixture("codec").join("caller.ts"), &out.join("caller.ts"));
	// One thread, as `compare` runs: about 800 runs a second on a developer host. Its reports
	// go straight to the log, so a run the nightly's bound kills keeps the differences it found.
	let status = Command::new("node")
		.arg("--single-threaded")
		.arg(manifest_dir().join("tests").join("fuzz.ts"))
		.arg(&wasm)
		.arg(out.join("caller.ts"))
		.arg(FUZZ_RUNS.to_string())
		.arg(salt())
		.status()
		.expect("running node, which the dev shell provides");
	assert!(
		status.success(),
		"fuzzing the codec found a difference from native Rust"
	);
}

/// moq-net's model at the moq pin, translated with the harness as one program.
#[test]
fn model() {
	let wasm = native("model", None);
	let out = translated("model");
	snapshot("model", &generated(&out));
	step::copy(&fixture("model").join("caller.ts"), &out.join("caller.ts"));
	typecheck(&out);
	compare(&wasm, &out, "caller.ts", 2_000, None);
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
		// Replayed while the bundler and the output it bundles are unchanged.
		let output = Step {
			tests: &crate::TESTS,
			stamp: &beside(out, &format!(".{bundler}.stamp")),
			reads: &[out],
			writes: &[],
		}
		.try_compile(Command::new(bundler).args(args).arg(out.join("shake.ts")));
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
	snapshot("names", &generated(&out));
	typecheck(&out);
	let added = r#"roots = ["added", "run"]"#;
	let more = rooted("names", r#"roots = ["run"]"#, "added", added);
	kept(&sources(&generated(&out)), &more, added);
}

/// Translate fixture `name` into `file` with its config's `roots` line replaced by `with`.
fn rooted(name: &str, roots: &str, file: &str, with: &str) -> Vec<(PathBuf, String)> {
	let config = std::fs::read_to_string(fixture(name).join("ts.toml")).unwrap();
	assert!(config.contains(roots), "{name}'s roots changed: update this test");
	let dir = scratch().join(name).join("order");
	let path = dir.join(format!("{file}.toml"));
	step::write(&path, config.replace(roots, with));
	let out = dir.join(file);
	let output = driven(
		&mut driver_command(name, &path, &["--out".as_ref(), out.as_ref()], "order"),
		name,
		&out,
		&[&path],
		false,
	);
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

/// The language, a fixture per theme of its modules: each translated, compared with its
/// snapshot, type-checked with its hand-written callers, and run against its native build.
mod lang {
	macro_rules! lang {
		($($fixture:ident),* $(,)?) => {
			$(
				#[test]
				fn $fixture() {
					super::lang(stringify!($fixture), None);
				}
			)*
		};
	}

	/// Panics as a program without a hook has them, and with one, built with the `hook`
	/// feature, whose own snapshot has every panic carry its location.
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
		super::translate_for(
			super::featured(name, "hook", &super::generated(&out), "nodebug-build")
				.env("CARGO_PROFILE_DEV_DEBUG_ASSERTIONS", "false"),
			name,
			&out,
			&[],
			&format!("{name} without debug assertions"),
		);
	}

	lang!(
		adaptors,
		cells,
		collections,
		dyns,
		ends,
		floats,
		futures,
		ints,
		iters,
		numbers,
		orders,
		shapes,
		slices,
		strs,
		values,
	);
}

/// A `lang` fixture's tests, with `feature`, whose snapshot is in the directory it names.
fn lang(group: &str, feature: Option<&str>) {
	let name = format!("lang/{group}");
	let (out, expected) = match feature {
		None => (out_of(&name), name.clone()),
		Some(feature) => (scratch().join(&name).join(feature), format!("{name}/{feature}")),
	};
	let mut cmd = match feature {
		None => plain(&name, &generated(&out)),
		Some(feature) => featured(&name, feature, &generated(&out), "build"),
	};
	let wasm = native(&name, feature);
	translate_for(&mut cmd, &name, &out, &[], &expected);
	snapshot(&expected, &generated(&out));
	// Hand-written callers, type-checked against the output they call: `lang.ts` runs the
	// harness, and a fixture's own name the inputs it covers, accept the one difference from
	// native it accepts, or mix integer types, which `tsc` must refuse.
	let shared = manifest_dir().join("fixtures/lang");
	let mut entry = "lang.ts";
	for dir in [shared.clone(), fixture(&name)] {
		for file in std::fs::read_dir(&dir).unwrap() {
			let path = file.unwrap().path();
			if path.extension().is_some_and(|e| e == "ts") {
				step::copy(&path, &out.join(path.file_name().unwrap()));
				if path.file_name().unwrap() == "caller.ts" {
					entry = "caller.ts";
				}
			}
		}
	}
	typecheck(&out);
	// As many random inputs per case as when one fixture held every module.
	compare(&wasm, &out, entry, 151, None);
}

/// A copy that only one write in the crate keeps, of each kind: one per feature.
#[test]
fn share() {
	let wasm = native("share", None);
	let out = translated("share");
	snapshot("share", &generated(&out));
	typecheck(&out);
	compare(&wasm, &out, "harness.ts", 1_000, None);
	for feature in SHARE_FEATURES {
		let out = scratch().join("share").join(feature);
		let wasm = native("share", Some(feature));
		translate_for(
			&mut featured("share", feature, &generated(&out), "build"),
			"share",
			&out,
			&[],
			&format!("share with {feature}"),
		);
		typecheck(&out);
		compare(&wasm, &out, "harness.ts", 1_000, None);
	}
}

/// Futures and drops: the harness is hand-written TS around the translation, whose FIFO
/// executor logs every poll, wake, and drop as the fixture's native one does.
#[test]
fn task() {
	let wasm = native("task", None);
	let out = translated("task");
	snapshot("task", &generated(&out));
	task_differential(&wasm, &out);
}

fn task_differential(wasm: &Path, out: &Path) {
	// Beside the translation, which `tsc` and Node both import it from on every host, by a
	// name no module's file can have.
	step::copy(
		&manifest_dir().join("tests").join("task.ts"),
		&out.join("task-harness.ts"),
	);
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
	step::write(&out.join("caller.ts"), text);
	typecheck(out);
	// Each step as often in random scripts as its share of 20,000 that mixed every step.
	compare(wasm, out, "caller.ts", 800, None);
}

/// Check both dependency graphs with the same MIR profile and sysroot as the driver.
/// With no translation configured the wrapper passes every crate to the compiler cache,
/// so even a broken translation stays isolated to the bindgen test.
fn prepare_bindgen() {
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
		step::copy(&fixture("bindgen").join(file), &next.join(file));
	}
	step::copy(
		&fixture("bindgen").join("wasm-bindgen-0.2.130.lock"),
		&next.join("Cargo.lock"),
	);
	let wasm_rs = scratch().join("bindgen").join("wasm.rs");
	step::copy(&manifest_dir().join("fixtures").join("wasm.rs"), &wasm_rs);

	let sysroot = sysroot::resolve("rust2-ts", TARGET).unwrap();
	for (dir, target) in [
		(fixture("bindgen"), scratch().join("build/bindgen")),
		(next, scratch().join("build/bindgen/next")),
	] {
		let mut cmd = cargo();
		cmd.current_dir(dir)
			.args(["check", "--locked", "--lib", "--target", TARGET, "--target-dir"])
			.arg(target)
			.args(sysroot::profile_args())
			.env("RUSTFLAGS", remap())
			.env("RUSTC_WRAPPER", TESTS.driver())
			.env_remove("RUST2_TS_CONFIG")
			.env(sysroot::VAR, &sysroot)
			.env("CARGO_CACHE_RUSTC_INFO", "0")
			.env("CARGO_UNSTABLE_PROFILE_RUSTFLAGS", "true")
			.env("CARGO_UNSTABLE_SEPARATE_NIGHTLIES", "true");
		if let Some(cache) = std::env::var_os("RUSTC_WRAPPER") {
			cmd.env("RUST2_DRIVER_CACHE", cache);
		}
		assert!(cmd.status().expect("running cargo").success(), "{cmd:?} failed");
	}
}

/// js-sys's and web-sys's imports, and the fixture's own of each kind, as direct JS calls.
/// The native side runs through wasm-bindgen's CLI, whose JS glue must match the
/// fixture's locked wasm-bindgen exactly; the translated side, once per schema translation
/// reads, against that one native run: the locked version's, then the next one's, from
/// the fixture's other lockfile. What translation refuses fails at its span.
#[test]
fn bindgen() {
	let glue = scratch().join("bindgen").join("glue");
	std::fs::create_dir_all(glue.parent().unwrap()).unwrap();
	let (wasm, out) = overlapped(
		|| {
			let wasm = native("bindgen", None);
			Step {
				tests: &crate::TESTS,
				stamp: &step::stamp(&glue),
				reads: &[&wasm],
				writes: &[&glue],
			}
			.compile(
				Command::new("wasm-bindgen")
					.args(["--target", "bundler", "--out-dir"])
					.arg(&glue)
					.arg(&wasm),
			);
			wasm
		},
		|| translated("bindgen"),
	);
	// Named after the module wasm-bindgen reads.
	let stem = wasm.file_stem().unwrap().to_str().unwrap();
	let (glued, js) = (glue.join(format!("{stem}_bg.wasm")), glue.join(format!("{stem}_bg.js")));
	// Each case as many times as `model`'s, of about as many steps.
	let cases = 300;

	snapshot("bindgen", &generated(&out));
	step::copy(&fixture("bindgen").join("caller.ts"), &out.join("caller.ts"));
	typecheck(&out);
	compare(&glued, &out, "caller.ts", cases, Some(&js));

	let next = scratch().join("bindgen").join("next");
	let wasm_rs = scratch().join("bindgen").join("wasm.rs");
	let out = scratch().join("bindgen").join("next-out");
	// The copy, made of what the fixture's reads hold, and the sources its native build lists.
	let inputs = [next.clone(), wasm_rs];
	translate_for(
		&mut driver_at(
			&next.join("Cargo.toml"),
			&next.join("ts.toml"),
			&["--out".as_ref(), generated(&out).as_ref()],
			"build",
		),
		"bindgen",
		&out,
		&refs(&inputs),
		"bindgen at the next schema",
	);
	step::copy(&fixture("bindgen").join("caller.ts"), &out.join("caller.ts"));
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
	let config = fixture("bindgen").join("refused.toml");
	let output = driven(
		&mut driver_command("bindgen", &config, &args, "build"),
		"bindgen",
		&out,
		&[],
		true,
	);
	rejected(&out, &output, &fixture("bindgen").join("refused.txt"));
}

/// The `RUSTFLAGS` of both encoder builds: WebCodecs is behind web-sys's unstable APIs.
fn encoder_flags() -> String {
	format!("{} --cfg=web_sys_unstable_apis", remap())
}

/// Translate the encoder fixture into [`out_of`] it, as [`translate_for`] does, so its
/// snapshot's test and its Chromium run share one translation step.
fn encoder_translated() -> PathBuf {
	let out = out_of("encoder");
	let mut cmd = plain("encoder", &generated(&out));
	cmd.env("RUSTFLAGS", encoder_flags());
	translate_for(&mut cmd, "encoder", &out, &[], "encoder");
	out
}

/// The encoder's translation matches its snapshot and type-checks, without the Chromium
/// run [`encoder`] adds, so a change to the generated code fails the merge gate.
#[test]
fn encoder_snapshot() {
	let out = encoder_translated();
	snapshot("encoder", &generated(&out));
	typecheck(&out);
}

/// web-codecs' `VideoEncoder` calls over web-sys, with wasm-bindgen's closures and
/// js-sys's futures, translate with no binding and run as their wasm-bindgen build does,
/// both in one headless Chromium page, the only place here WebCodecs runs.
/// [`encoder_snapshot`] checks the translation itself.
#[test]
#[ignore = "needs Chromium, which only the bench shell carries: run nightly"]
fn encoder() {
	println!("{}", browser_report("encoder", encoder_translated));
}

#[test]
fn web_snapshot() {
	let out = translated("web");
	snapshot("web", &generated(&out));
	typecheck(&out);
}

#[test]
#[ignore = "needs Chromium from the bench shell"]
fn web_chromium() {
	#[derive(serde::Deserialize)]
	struct Report {
		report: String,
		audio: Vec<Audio>,
		video: Vec<Video>,
	}
	#[derive(serde::Deserialize)]
	struct Video {
		codec: String,
		description: Vec<u8>,
		packets: Vec<Vec<u8>>,
	}
	#[derive(serde::Deserialize)]
	struct Audio {
		channels: u8,
		description: Vec<u8>,
		packets: Vec<Vec<u8>>,
		pcm: Vec<u8>,
	}
	let report = browser_report("web", || translated("web"));
	let builds: [Report; 2] = serde_json::from_str(&report).unwrap();
	let golden = std::fs::read_to_string(manifest_dir().join("../../web/kodecs/harness/expected/report.txt")).unwrap();
	let dir = scratch().join("web");
	let reference = dir.join("reference.sw");
	let actual = dir.join("browser.sw");
	for build in &builds {
		assert_eq!(build.report, golden);
		assert_eq!(build.video.len(), golden.matches("h264 ").count());
		for (run, wasm) in build.video.iter().zip(&builds[0].video) {
			assert_eq!(run.description, wasm.description);
			assert_eq!(run.codec, wasm.codec);
			let mut replay = std::pin::pin!(rust2_web_harness::video::reference(
				&run.codec,
				run.description.clone(),
				run.packets.clone()
			));
			assert!(
				replay
					.as_mut()
					.poll(&mut std::task::Context::from_waker(std::task::Waker::noop()))
					.is_ready()
			);
		}
		assert_eq!(build.audio.len(), golden.matches("opus ").count());
		for (run, wasm) in build.audio.iter().zip(&builds[0].audio) {
			assert_eq!(run.description, wasm.description);
			assert_eq!(run.channels, wasm.channels);
			let mut replay = std::pin::pin!(rust2_web_harness::audio::reference(
				run.channels,
				run.description.clone(),
				run.packets.clone()
			));
			let std::task::Poll::Ready(pcm) = replay
				.as_mut()
				.poll(&mut std::task::Context::from_waker(std::task::Waker::noop()))
			else {
				panic!("native replay suspended")
			};
			assert_eq!(run.pcm.len(), pcm.len());
			let mut compare = Command::new("opus_compare");
			if run.channels == 2 {
				compare.arg("-s");
				std::fs::write(&reference, pcm).unwrap();
			} else {
				// The reference input is always stereo, even in mono comparison mode.
				let stereo: Vec<u8> = pcm
					.as_chunks::<2>()
					.0
					.iter()
					.flat_map(|s| [s[0], s[1], s[0], s[1]])
					.collect();
				std::fs::write(&reference, stereo).unwrap();
			}
			std::fs::write(&actual, &run.pcm).unwrap();
			assert!(compare.arg(&reference).arg(&actual).status().unwrap().success());
		}
	}
}

fn browser_report(name: &str, translate: impl FnOnce() -> PathBuf + Send) -> String {
	let glue = scratch().join(name).join("glue");
	let (wasm, out) = overlapped(
		|| {
			let wasm = native(name, None);
			let status = Command::new("wasm-bindgen")
				.args(["--target", "web", "--out-dir"])
				.arg(&glue)
				.arg(&wasm)
				.status()
				.expect("running wasm-bindgen, which the dev shell provides");
			assert!(status.success(), "wasm-bindgen failed on {}", wasm.display());
			wasm
		},
		translate,
	);

	let output = Command::new("bun")
		.arg(manifest_dir().join("tests").join("browser.ts"))
		.arg(glue.join(wasm.with_extension("js").file_name().unwrap()))
		.arg(out.join("harness.ts"))
		.arg(scratch().join(name).join("page"))
		.output()
		.expect("running bun, which the dev shell provides");
	let stdout = String::from_utf8_lossy(&output.stdout);
	let stderr = String::from_utf8_lossy(&output.stderr);
	assert!(
		output.status.success(),
		"{name} differs from native Rust:\n{stdout}{stderr}"
	);
	stdout.into_owned()
}

/// Each construct outside the subset fails with its span, and nothing is written.
#[test]
fn reject() {
	let out = out_of("reject");
	let output = driven(&mut plain("reject", &out), "reject", &out, &[], true);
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
	translate_for(
		&mut driver_command(
			"reject",
			&config,
			&["--out".as_ref(), generated(&out).as_ref()],
			"spans-build",
		),
		"reject",
		&out,
		&[&config],
		"spans",
	);
	let mut diagnostics = String::new();
	// The fixture's own modules, not std's it reaches.
	for (rel, text) in sources(&generated(&out))
		.into_iter()
		.filter(|(rel, _)| rel.to_string_lossy().starts_with("spans"))
	{
		for (line, col, what) in failures(&text) {
			diagnostics.push_str(&format!("{}({line},{col}): error {what}\n", rel.display()));
		}
	}
	let bin = scratch().join("spans").join("bin");
	step::write(&bin.join("diagnostics.txt"), diagnostics);
	// An executable, since rust2-ts runs `tsc` by its bare name, which on Windows finds only
	// an `.exe`.
	let stub = bin.join("tsc.rs");
	step::write(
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
	);
	let tsc = bin.join(format!("tsc{}", std::env::consts::EXE_SUFFIX));
	Step {
		tests: &crate::TESTS,
		stamp: &beside(&bin, ".tsc.stamp"),
		reads: &[&stub],
		writes: &[&tsc],
	}
	.run(
		Command::new("rustc")
			.args(["--edition=2024", "-o"])
			.arg(&tsc)
			.arg(&stub),
	);
	let path = std::env::join_paths(
		std::iter::once(bin.clone()).chain(std::env::split_paths(&std::env::var_os("PATH").unwrap())),
	)
	.unwrap();
	// Apart from the translation the stub's diagnostics came from, which a step replays.
	let stubbed = scratch().join("spans").join("stubbed");
	let output = driven(
		driver_command("reject", &config, &["--out".as_ref(), stubbed.as_ref()], "spans-build").env("PATH", path),
		"reject",
		&stubbed,
		&[&config, &tsc, &bin.join("diagnostics.txt")],
		true,
	);
	rejected(&stubbed, &output, &fixture("reject").join("spans.txt"));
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
	let wasm = native("bind", None);
	let out = translated("bind");
	snapshot("bind", &generated(&out));
	typecheck(&out);
	compare(&wasm, &out, "harness.ts", 1_000, None);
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
		let output = driven(
			&mut driver_command("bind", &toml, &["--out".as_ref(), out.as_ref()], "build"),
			"bind",
			&out,
			&[],
			true,
		);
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
	let output = driven(
		&mut driver_command("bind", &config, &["--census".as_ref(), census.as_ref()], "census"),
		"bind",
		&census,
		&[],
		false,
	);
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
/// suffixes are alike. Through a compiler cache, it translates the same ([`cached`]).
#[test]
fn crates() {
	let wasm = native("crates", None);
	let out = translated("crates");
	snapshot("crates", &generated(&out));
	// Only with a given sysroot, whose path the cache's command lines must name.
	#[cfg(unix)]
	if std::env::var_os("RUST2_SYSROOT").is_some_and(|dir| !dir.is_empty()) {
		cached(&generated(&out));
	}
	typecheck(&out);
	compare(&wasm, &out, "harness.ts", 1_000, None);
	let cases: [(&str, &str, &[&str]); 3] = [
		("refused", "refused.toml", &[]),
		("shared", "ts.toml", &["--", "--features", "shared"]),
		("alike", "alike.toml", &["--", "--features", "alike"]),
	];
	for (case, config, cargo) in cases {
		let out = scratch().join("crates").join(case);
		let mut args: Vec<&std::ffi::OsStr> = vec!["--out".as_ref(), out.as_ref()];
		args.extend(cargo.iter().map(std::ffi::OsStr::new));
		let output = driven(
			&mut driver_command("crates", &fixture("crates").join(config), &args, "build"),
			"crates",
			&out,
			&[],
			true,
		);
		rejected(&out, &output, &fixture("crates").join(format!("{case}.txt")));
	}
}

/// A compiler cache in cargo's `RUSTC_WRAPPER`, such as vango-shim, compiles every crate of
/// the `crates` fixture but the translated one, with the driver as its compiler and the
/// driver's sysroot on its command line, which the cache keys it by, and the translation is
/// `plain`, the one without the cache.
#[cfg(unix)]
fn cached(plain: &Path) {
	let dir = scratch().join("crates").join("cache");
	// A build of its own, fresh, so cargo compiles every crate through the cache.
	let build = "crates-cache";
	for dir in [&dir, &scratch().join(build)] {
		let _ = std::fs::remove_dir_all(dir);
	}
	std::fs::create_dir_all(&dir).unwrap();
	let (log, cache) = (dir.join("calls"), dir.join("cache.sh"));
	std::fs::write(
		&cache,
		format!(
			"#!/bin/sh
printf '%s\\n' \"$*\" >> '{}'\nexec \"$@\"\n",
			log.display()
		),
	)
	.unwrap();
	std::fs::set_permissions(&cache, std::os::unix::fs::PermissionsExt::from_mode(0o755)).unwrap();
	// Beside the plain translation, at its depth, so the source maps' relative paths match.
	let out = scratch().join("crates").join("cached");
	let config = fixture("crates").join("ts.toml");
	let output = driver_command("crates", &config, &["--out".as_ref(), out.as_ref()], build)
		.env("RUSTC_WRAPPER", &cache)
		.output()
		.expect("running rust2-ts");
	assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
	let calls = std::fs::read_to_string(&log).unwrap();
	let compiles = |name: &str| {
		let flag = format!(" --crate-name {name} ");
		calls
			.lines()
			.filter(|call| format!("{call} ").contains(&flag))
			.collect::<Vec<_>>()
	};
	assert!(
		compiles("crates_fixture").is_empty(),
		"the cache compiled the translated crate:\n{calls}"
	);
	let dep = compiles("crates_dep");
	assert!(!dep.is_empty(), "the cache never compiled the dependency:\n{calls}");
	let sysroot = std::env::var("RUST2_SYSROOT").unwrap();
	let sysroot = std::path::absolute(sysroot).unwrap();
	let driver = std::fs::canonicalize(TESTS.driver()).unwrap();
	for call in dep {
		let compiler = call.split_once(' ').map_or(call, |(compiler, _)| compiler);
		assert!(
			std::fs::canonicalize(compiler).is_ok_and(|compiler| compiler == driver),
			"not through the driver: {call}"
		);
		assert!(
			format!("{call} ").contains(&format!(" --sysroot {} ", sysroot.display())),
			"without the sysroot: {call}"
		);
	}
	assert!(
		files(&out) == files(plain),
		"the cached translation differs from the plain one"
	);
}

/// Every file under `dir`, by path relative to it.
#[cfg(unix)]
fn files(dir: &Path) -> Vec<(PathBuf, Vec<u8>)> {
	let mut files = Vec::new();
	let mut stack = vec![dir.to_path_buf()];
	while let Some(next) = stack.pop() {
		for entry in std::fs::read_dir(&next).unwrap() {
			let path = entry.unwrap().path();
			match path.is_dir() {
				true => stack.push(path),
				false => files.push((
					path.strip_prefix(dir).unwrap().to_path_buf(),
					std::fs::read(&path).unwrap(),
				)),
			}
		}
	}
	files.sort();
	files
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
	// Relative to the fixtures' workspace's root, where cargo runs rustc.
	let Ok(text) = std::fs::read_to_string(workspace().with_file_name(&file)) else {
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
	let output = driven(
		&mut driver_command("census", &config, &["--census".as_ref(), census.as_ref()], "census"),
		"census",
		&census,
		&[],
		false,
	);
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
	let output = driven(
		&mut driver_command("reject", &config, &["--census".as_ref(), census.as_ref()], "census"),
		"reject",
		&census,
		&[],
		false,
	);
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
	unless_passed("sysroot", "census", || {
		let Some(std) = std::env::var("RUST2_SYSROOT").ok().filter(|dir| !dir.is_empty()) else {
			// The user cache's sysroot, whose path the test cannot name.
			return;
		};
		let name = Path::new(&std).file_name().unwrap().to_str().unwrap();
		let other = format!("{std}/../{name}");
		let dir = scratch().join("sysroot");
		let _ = std::fs::remove_dir_all(&dir);
		let checked = |sysroot: &str| {
			let output = Command::new(TESTS.driver())
				.arg("--config")
				.arg(fixture("census").join("ts.toml"))
				.arg("--census")
				.arg(dir.join("census.md"))
				.env("CARGO_TARGET_DIR", dir.join("build"))
				.env("RUST2_SYSROOT", sysroot)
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
	});
}

/// Runs `test`, a test of the driver's own behavior on fixture `name` that steps can't
/// replay piece by piece, unless it passed last with this build of the tests and of the
/// driver, and with what the fixture reads unchanged.
fn unless_passed(test: &str, name: &str, run: impl FnOnce()) {
	let tests = std::env::current_exe().unwrap();
	let mut cmd = Command::new(&tests);
	cmd.arg(test);
	let reads = fixture_reads(name, &[TESTS.driver()]);
	Step {
		tests: &crate::TESTS,
		stamp: &scratch().join(format!("{test}.stamp")),
		reads: &refs(&reads),
		writes: &[],
	}
	.check(&cmd, run);
}

/// Selects the fixture's own getrandom backend, which `rand::rng()` seeds from natively:
/// wasm32 has no OS to read. Only getrandom's flags change, so nothing else rebuilds.
const GETRANDOM: &str = r#"profile.differential.package.getrandom.rustflags=["--cfg", 'getrandom_backend="custom"']"#;

/// `bytes`, `rand`, and `tracing`, which translation maps without a binding or config:
/// it picks getrandom's backend itself, as a browser's binary would.
#[test]
fn stock() {
	let wasm = native("stock", None);
	let out = translated("stock");
	snapshot("stock", &generated(&out));
	// A hand-written caller, which names the cases and inputs the generated ones never reach.
	step::copy(&fixture("stock").join("caller.ts"), &out.join("caller.ts"));
	typecheck(&out);
	// As many random inputs per case as each had of 5,000 picked by their first byte.
	compare(&wasm, &out, "caller.ts", 320, None);
}

/// tokio's `sync` channels and `select!`, which translation maps without a binding or
/// config, against tokio itself: each log shows the values, their order and drops, the
/// errors, and when each waiting task was woken and became ready.
#[test]
fn tokio() {
	let wasm = native("tokio", None);
	let out = translated("tokio");
	snapshot("tokio", &generated(&out));
	// A hand-written caller, which names the cases and the scripts random steps rarely reach.
	step::copy(&fixture("tokio").join("caller.ts"), &out.join("caller.ts"));
	typecheck(&out);
	compare(&wasm, &out, "caller.ts", 2000, None);
}

/// The launcher translates on the pinned nightly when the caller's cargo and rustc are another
/// toolchain's, as rustup's stable default would put first on `PATH` and in cargo's own
/// variables: here ones that fail, so a run reaching either fails.
#[cfg(unix)]
#[test]
fn stable_default_toolchain() {
	unless_passed("stable_default_toolchain", "names", || {
		use std::os::unix::fs::PermissionsExt;
		let dir = scratch().join("names").join("stable");
		let _ = std::fs::remove_dir_all(&dir);
		let bin = dir.join("bin");
		std::fs::create_dir_all(&bin).unwrap();
		for tool in ["cargo", "rustc"] {
			let path = bin.join(tool);
			std::fs::write(&path, format!("#!/bin/sh\necho 'the stable {tool} ran' >&2\nexit 1\n")).unwrap();
			std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o755)).unwrap();
		}
		let path = std::env::join_paths(
			std::iter::once(bin.clone()).chain(std::env::split_paths(&std::env::var_os("PATH").unwrap())),
		)
		.unwrap();
		let out = dir.join("out");
		let output = driver_command(
			"names",
			&fixture("names").join("ts.toml"),
			&["--out".as_ref(), out.as_ref()],
			"stable",
		)
		.env("PATH", path)
		.env("CARGO", bin.join("cargo"))
		.env("RUSTC", bin.join("rustc"))
		.output()
		.expect("running rust2-ts");
		let stderr = String::from_utf8_lossy(&output.stderr);
		assert!(output.status.success(), "{stderr}");
		assert!(!stderr.contains("the stable"), "{stderr}");
		assert!(out.join("lib.ts").is_file(), "no translation in {}", out.display());
	});
}

/// flate2's streams, which translation runs as zlib-rs's WASM module, against flate2 over
/// zlib-rs itself: each call's status, error, consumed and written bytes, buffer, and totals,
/// and moq-net's per-frame framing, whose compressed bytes compare directly.
#[test]
fn flate() {
	let wasm = native("flate", None);
	let module = scratch().join("flate/module");
	assert!(
		std::env::var_os("RUST2_TS_SKIP_FLATE").is_none() && module.join("rust2_ts_flate.wasm").is_file(),
		"run just ts test to prepare {}",
		module.display()
	);
	let out = out_of("flate");
	let mut cmd = plain("flate", &generated(&out));
	cmd.env("RUST2_TS_FLATE", &module);
	translate_for(&mut cmd, "flate", &out, &[&module], "flate");
	snapshot("flate", &generated(&out));
	// A hand-written caller, which loads the module and names the inputs random ones rarely reach.
	step::copy(&fixture("flate").join("caller.ts"), &out.join("caller.ts"));
	typecheck(&out);
	compare(&wasm, &out, "caller.ts", 200, None);
}

/// A translation reaching flate2's streams without the module refuses each stream it makes.
#[test]
fn flate_unset() {
	let out = scratch().join("flate").join("unset");
	let config = fixture("flate").join("ts.toml");
	// A build directory of its own, as `flate`'s translation of the package runs beside it.
	let mut cmd = driver_command("flate", &config, &["--out".as_ref(), out.as_ref()], "unset");
	let output = driven(cmd.env_remove("RUST2_TS_FLATE"), "flate", &out, &[], true);
	let stderr = String::from_utf8_lossy(&output.stderr);
	assert!(!output.status.success(), "translating without the module succeeded");
	assert!(
		stderr.contains("RUST2_TS_FLATE") && stderr.contains("is not set") && stderr.contains("Compress::new"),
		"{stderr}"
	);
}

/// zlib-rs's WASM module and its binding, rust2-ffi's export of `flate/` built for
/// wasm32-wasip1, as `just ts flate` builds it, once a run: the directory
/// `RUST2_TS_FLATE` names. Beside it, `@rust2/std`, which the binding imports, installed where
/// the translation's output resolves it.
fn prepare_flate() {
	let repo = manifest_dir().join("../..");
	let ffi = || TESTS.ffi(&repo);
	let dir = scratch().join("flate");
	let (export, module, std) = (dir.join("export"), dir.join("module"), dir.join("std"));
	let facade = manifest_dir().join("flate");
	let std_crate = repo.join("ffi").join("std");
	let mut cmd = ffi();
	cmd.arg("--manifest-path")
		.arg(facade.join("Cargo.toml"))
		.args(["--target", "wasm32-wasip1", "--out"])
		.arg(&export)
		.env("CARGO_TARGET_DIR", dir.join("facade"))
		.env("RUST2_STD", &std_crate)
		.env_remove("RUSTC_WORKSPACE_WRAPPER")
		.env_remove("CARGO_BUILD_WARNINGS");
	Step {
		tests: &crate::TESTS,
		stamp: &step::stamp(&export),
		reads: &[
			&facade.join("Cargo.toml"),
			&facade.join("Cargo.lock"),
			&facade.join("src"),
			&std_crate,
		],
		writes: &[&export],
	}
	.update(&mut cmd);
	let mut build = cargo();
	build
		.args([
			"build",
			"--locked",
			"--release",
			"--features",
			"web",
			"--target",
			"wasm32-wasip1",
		])
		.arg("--manifest-path")
		.arg(export.join("Cargo.toml"))
		.arg("--target-dir")
		.arg(dir.join("target"));
	let built = step::output(&mut build);
	step::check(&build, &built);
	let _ = std::fs::remove_dir_all(&module);
	std::fs::create_dir_all(&module).unwrap();
	for entry in std::fs::read_dir(export.join("web")).unwrap() {
		let path = entry.unwrap().path();
		let name = path.file_name().unwrap().to_string_lossy().into_owned();
		if name.ends_with(".ts") && !name.ends_with(".d.ts") {
			step::copy(&path, &module.join(name));
		}
	}
	step::copy(
		&dir.join("target/wasm32-wasip1/release/rust2_ts_flate.wasm"),
		&module.join("rust2_ts_flate.wasm"),
	);
	let mut std_cmd = ffi();
	std_cmd.arg("--std").arg(&std);
	let made = step::output(&mut std_cmd);
	step::check(&std_cmd, &made);
	let scoped = dir.join("node_modules").join("@rust2");
	std::fs::create_dir_all(&scoped).unwrap();
	let link = scoped.join("std");
	// An earlier run's link: Windows removes a directory's by `remove_dir` alone.
	if link.symlink_metadata().is_ok() {
		std::fs::remove_file(&link)
			.or_else(|_| std::fs::remove_dir(&link))
			.unwrap();
	}
	symlink(&std.join("web"), &link);
}

/// A translation over earlier output retires its stale modules and their maps, and leaves
/// everything else, including what links lead to, as it was; a destination it didn't
/// write, or behind a link, fails the translation before anything changes.
#[test]
fn regenerate() {
	unless_passed("regenerate", "names", || {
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
	});
}

/// A map names its sources from the output's path as written, as a consumer resolving them
/// as URLs does, even where a link puts the output elsewhere, here at another depth, as a
/// target directory linked into a cache does.
#[test]
fn maps_through_a_link() {
	unless_passed("maps_through_a_link", "names", || {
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
	});
}

#[path = "../../../web/zlib/harness/report.rs"]
mod zlib_report;

fn zlib_dir() -> PathBuf {
	lexical(&manifest_dir().join("../../web/zlib"))
}

fn embed_zlib() {
	let dir = zlib_dir();
	let target = dir.join("wasm/target");
	assert!(
		cargo()
			.args(["build", "--release", "--locked", "--target", TARGET, "--manifest-path"])
			.arg(dir.join("wasm/Cargo.toml"))
			.arg("--target-dir")
			.arg(&target)
			.status()
			.unwrap()
			.success()
	);
	assert!(
		Command::new("node")
			.arg(dir.join("harness/embed.mjs"))
			.arg(target.join(TARGET).join("release/rust2_zlib_core.wasm"))
			.status()
			.unwrap()
			.success()
	);
}

fn zlib_build(target: &str) -> (PathBuf, PathBuf) {
	let glue = scratch().join("zlib").join(target);
	overlapped(
		|| {
			let wasm = native("zlib", None);
			assert!(
				Command::new("wasm-bindgen")
					.args(["--target", target, "--out-dir"])
					.arg(&glue)
					.arg(&wasm)
					.status()
					.unwrap()
					.success()
			);
			glue.join(wasm.with_extension("js").file_name().unwrap())
		},
		|| {
			let out = translated("zlib");
			step::copy(&fixture("zlib").join("caller.ts"), &out.join("caller.ts"));
			out
		},
	)
}

#[test]
fn zlib() {
	let expected = scratch().join("zlib/report");
	step::write(&expected, zlib_report::run());
	let (glue, out) = zlib_build("nodejs");
	typecheck(&out);
	for entry in [glue, out.join("caller.ts")] {
		for fault in [None, Some("abi_version"), Some("zlib_rs_version_len")] {
			assert!(
				Command::new("node")
					.arg(zlib_dir().join("harness/check.mjs"))
					.arg(&entry)
					.arg(&expected)
					.args(fault)
					.status()
					.unwrap()
					.success()
			);
		}
	}
	snapshot("zlib", &generated(&out));
}

#[test]
#[ignore = "needs Chromium from the bench shell"]
fn zlib_chromium() {
	let (glue, out) = zlib_build("web");
	assert!(
		Command::new("bun")
			.arg(manifest_dir().join("tests/browser.ts"))
			.arg(glue)
			.arg(out.join("caller.ts"))
			.arg(scratch().join("zlib/page"))
			.status()
			.unwrap()
			.success()
	);
}
