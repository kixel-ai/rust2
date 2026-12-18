//! End to end: a body-only edit of a workspace library is spliced into the binaries and test binaries
//! linked from it, leaving its dependents fresh and behaving as a full rebuild does, while any other
//! edit rebuilds in full.

#[expect(dead_code, reason = "these tests write their own workspace, not the fixture's")]
mod fixture;

use std::{
	fs,
	path::{Path, PathBuf},
	process::{Command, Output},
};

const FILES: &[(&str, &str)] = &[
	(
		"Cargo.toml",
		"[workspace]\nmembers = [\"hub\", \"mid\", \"app\"]\nresolver = \"3\"\n",
	),
	(
		"hub/Cargo.toml",
		"[package]\nname = \"hub\"\nversion = \"0.1.0\"\nedition = \"2024\"\n\n[lib]\ndoctest = false\n",
	),
	("hub/src/lib.rs", HUB),
	(
		"mid/Cargo.toml",
		"[package]\nname = \"mid\"\nversion = \"0.1.0\"\nedition = \"2024\"\n\n[lib]\ndoctest = false\n\n[dependencies]\nhub = { path = \"../hub\" }\n",
	),
	(
		"mid/src/lib.rs",
		"pub fn relay() -> String {\n\tformat!(\"{} {}\", hub::greeting(), hub::count())\n}\n",
	),
	(
		"app/Cargo.toml",
		"[package]\nname = \"app\"\nversion = \"0.1.0\"\nedition = \"2024\"\n\n[dependencies]\nhub = { path = \"../hub\" }\nmid = { path = \"../mid\" }\n",
	),
	(
		"app/src/main.rs",
		"fn main() {\n\tprintln!(\"{} {} {}\", mid::relay(), hub::shared(7), hub::local());\n}\n",
	),
	(
		"app/tests/relay.rs",
		"#[test]\nfn relays() {\n\tprintln!(\"integration {}\", mid::relay());\n}\n",
	),
];

const HUB: &str = r#"use std::cell::Cell;

thread_local! {
	static CALLS: Cell<u32> = const { Cell::new(0) };
}

pub fn greeting() -> String {
	format!("hello {}", 1)
}

pub fn count() -> u32 {
	41
}

/// Reads and writes a thread-local, which the splice must leave where the executable has it.
pub fn local() -> u32 {
	CALLS.with(|calls| {
		calls.set(calls.get() + 1);
		calls.get()
	})
}

pub fn shared<T: std::fmt::Display>(t: T) -> String {
	format!("<{t}>")
}

#[cfg(test)]
mod tests {
	#[test]
	fn greets() {
		println!("unit {}", super::greeting());
	}
}
"#;

struct Workspace {
	_dir: tempfile::TempDir,
	root: PathBuf,
}

impl Workspace {
	fn new() -> Self {
		let dir = tempfile::Builder::new().prefix("vango-splice").tempdir().unwrap();
		let root = dir.path().join("ws");
		write(&root);
		Self { _dir: dir, root }
	}

	fn vango(&self, args: &[&str]) -> Output {
		vango(&self.root, args)
	}

	fn edit(&self, path: &str, from: &str, to: &str) {
		let path = self.root.join(path);
		let text = fs::read_to_string(&path).unwrap();
		assert!(text.contains(from), "{} lacks {from:?}", path.display());
		fs::write(&path, text.replacen(from, to, 1)).unwrap();
	}

	fn app(&self) -> String {
		run(&self.root.join("target/vango/debug/app"))
	}
}

fn write(root: &Path) {
	for (path, contents) in FILES {
		let path = root.join(path);
		fs::create_dir_all(path.parent().unwrap()).unwrap();
		fs::write(path, contents).unwrap();
	}
	let status = fixture::cargo()
		.args(["generate-lockfile", "--offline"])
		.current_dir(root)
		.status()
		.unwrap();
	assert!(status.success());
}

fn vango(root: &Path, args: &[&str]) -> Output {
	let output = attempt(root, args);
	assert!(
		output.status.success(),
		"vango {args:?} failed:\n{}",
		String::from_utf8_lossy(&output.stderr)
	);
	output
}

/// Runs vango, which may fail.
fn attempt(root: &Path, args: &[&str]) -> Output {
	command(root, args).output().unwrap()
}

fn command(root: &Path, args: &[&str]) -> Command {
	let mut command = Command::new(env!("CARGO_BIN_EXE_vango"));
	fixture::scrub(&mut command);
	// What a debugger reads of the patch is spliced too, whatever the host's Cargo config says.
	command
		.env("CARGO_PROFILE_DEV_DEBUG", "2")
		.env("CARGO_INCREMENTAL", "1");
	let (args, rest) = match args.iter().position(|a| *a == "--") {
		Some(at) => args.split_at(at),
		None => (args, &[][..]),
	};
	command
		.args(args)
		.args((args.first() == Some(&"test")).then_some("--no-sandbox"))
		.args(["--no-cache", "-v"])
		.args(rest)
		.current_dir(root);
	command
}

fn run(program: &Path) -> String {
	let output = Command::new(program).output().unwrap();
	assert!(output.status.success());
	String::from_utf8(output.stdout).unwrap().trim().to_owned()
}

fn stderr(output: &Output) -> String {
	String::from_utf8_lossy(&output.stderr).into_owned()
}

/// How the action describing `what` ran, by `-v`'s label.
fn origin(output: &Output, what: &str) -> String {
	let stderr = stderr(output);
	let line = stderr
		.lines()
		.find(|line| line.ends_with(what))
		.unwrap_or_else(|| panic!("no {what:?} in:\n{stderr}"));
	line.split_whitespace().next().unwrap().to_owned()
}

/// What a full build of the workspace as it is now prints, in a copy of its sources.
fn rebuilt(workspace: &Workspace) -> String {
	let dir = tempfile::Builder::new().prefix("vango-full").tempdir().unwrap();
	let root = dir.path().join("ws");
	write(&root);
	for (path, _) in FILES {
		fs::copy(workspace.root.join(path), root.join(path)).unwrap();
	}
	vango(&root, &["build"]);
	run(&root.join("target/vango/debug/app"))
}

const HUB_LIB: &str = "compiling lib `hub` of hub v0.1.0";
const MID_LIB: &str = "compiling lib `mid` of mid v0.1.0";
const APP_BIN: &str = "compiling bin `app` of app v0.1.0";

#[cfg(all(target_os = "linux", any(target_arch = "x86_64", target_arch = "aarch64")))]
fn repeat(workspace: &Workspace, args: &[&str]) -> Output {
	let dir = tempfile::tempdir().unwrap();
	let output = command(&workspace.root, args)
		.env("VANGO_SUMMARY_DIR", dir.path())
		.output()
		.unwrap();
	assert!(output.status.success(), "{}", stderr(&output));
	let path = fs::read_dir(dir.path()).unwrap().next().unwrap().unwrap().path();
	let summary: serde_json::Value = serde_json::from_slice(&fs::read(path).unwrap()).unwrap();
	assert_eq!(summary["compiled"], 0, "{}", stderr(&output));
	assert_eq!(origin(&output, HUB_LIB), "Spliced");
	output
}

#[cfg(all(target_os = "linux", any(target_arch = "x86_64", target_arch = "aarch64")))]
#[test]
fn repeat_keeps_the_splice_until_an_input_or_the_executable_changes() {
	let workspace = Workspace::new();
	workspace.vango(&["build"]);
	let native = || {
		fixture::run(
			fixture::cargo()
				.args(["build", "--locked"])
				.current_dir(&workspace.root),
		);
		run(&workspace.root.join("target/debug/app"))
	};
	workspace.edit("hub/src/lib.rs", "41", "42");
	workspace.vango(&["build"]);
	let exe = workspace.root.join("target/vango/debug/app");
	let modified = fs::metadata(&exe).unwrap().modified().unwrap();
	repeat(&workspace, &["build"]);
	assert_eq!(fs::metadata(&exe).unwrap().modified().unwrap(), modified);
	assert_eq!(workspace.app(), native());

	// Preserve length and mtime so only the content digest detects the replacement.
	let mut file = fs::File::options().write(true).open(&exe).unwrap();
	std::io::Write::write_all(&mut file, b"oops").unwrap();
	file.set_modified(modified).unwrap();
	drop(file);
	let output = workspace.vango(&["build"]);
	assert_eq!(origin(&output, APP_BIN), "Ran");
	assert_eq!(workspace.app(), native());
	repeat(&workspace, &["build"]);
	workspace.edit("hub/src/lib.rs", "42", "43");
	let output = workspace.vango(&["build"]);
	assert_eq!(origin(&output, HUB_LIB), "Spliced");
	assert_eq!(origin(&output, APP_BIN), "Fresh");
	assert_eq!(workspace.app(), native());
	// The edit introduces an input absent from the original stamp.
	let data = workspace.root.join("hub/src/message.txt");
	fs::write(&data, "one").unwrap();
	workspace.edit("hub/src/lib.rs", "43", r#"include_bytes!("message.txt")[0] as u32"#);
	let explain = || {
		let mut cmd = Command::new(env!("CARGO_BIN_EXE_vango"));
		fixture::scrub(&mut cmd);
		let output = cmd
			.current_dir(&workspace.root)
			.args(["explain", "--last", "--json"])
			.output()
			.unwrap();
		assert!(output.status.success(), "{}", stderr(&output));
		let report: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
		let actions = report["actions"].as_array().unwrap();
		let mut hub = actions.iter().filter(|a| a["name"] == HUB_LIB);
		let action = hub.next().unwrap();
		assert!(hub.next().is_none(), "{report}");
		let mut hasher = vango_cache::Hasher::new();
		hasher.update(&fs::read(&data).unwrap());
		assert_eq!(
			action["inputs"]["file:workspace:hub/src/message.txt"],
			serde_json::to_value(hasher.finalize()).unwrap()
		);
		for edit in actions.iter().filter(|a| a["spliced"] == true) {
			assert_eq!(edit["outcome"], "disabled");
			assert_eq!(edit["seed"], true);
			assert!(edit["cpu_ns"].as_u64().unwrap() > 0);
			assert!(!edit["changes"].as_array().unwrap().is_empty());
		}
		action.clone()
	};
	workspace.vango(&["build", "--explain"]);
	let compiled = explain();
	assert_eq!(compiled["spliced"], true);
	assert_eq!(compiled["outcome"], "disabled");
	let output = repeat(&workspace, &["build", "--explain"]);
	assert!(stderr(&output).contains("unchanged (bypassed)"));
	let kept = explain();
	assert_eq!(kept["inputs"], compiled["inputs"]);
	assert_eq!(kept["outcome"], "bypassed");
	assert_eq!(kept["cpu_ns"], 0);
	assert!(kept["seed"].is_null());
	assert_eq!(kept["spliced"], false);
	fs::write(&data, "two").unwrap();
	workspace.vango(&["build"]);
	assert_ne!(explain()["inputs"], kept["inputs"]);
	assert_eq!(workspace.app(), native());

	// Retry with both the kept edit and a pending compile from the first pass.
	workspace.edit("mid/src/lib.rs", "{} {}", "mid {} {}");
	workspace.edit("app/src/main.rs", "println!(\"{}", "println!(\"app {}");
	let output = workspace.vango(&["build", "--explain"]);
	assert!(stderr(&output).contains("2 spliced"), "{}", stderr(&output));
	let retried = explain();
	assert_eq!(retried["spliced"], true);
	assert_eq!(retried["seed"], true);
	assert_eq!(workspace.app(), native());
	repeat(&workspace, &["build"]);
}

#[cfg(not(all(target_os = "linux", any(target_arch = "x86_64", target_arch = "aarch64"))))]
#[test]
fn a_body_edit_rebuilds_in_full_without_elf_splicing() {
	let workspace = Workspace::new();
	workspace.vango(&["build"]);
	assert_eq!(workspace.app(), "hello 1 41 <7> 1");

	workspace.edit("hub/src/lib.rs", "41", "42");
	let output = workspace.vango(&["build"]);
	for unit in [HUB_LIB, MID_LIB, APP_BIN] {
		assert_eq!(origin(&output, unit), "Ran", "{}", stderr(&output));
	}
	assert_eq!(workspace.app(), "hello 1 42 <7> 1");
	assert_eq!(workspace.app(), rebuilt(&workspace));
}

#[cfg(all(target_os = "linux", any(target_arch = "x86_64", target_arch = "aarch64")))]
#[test]
fn a_body_edit_splices_into_the_binary_and_matches_a_rebuild() {
	use object::{Object, ObjectSection};

	fn info(bytes: &[u8]) -> &[u8] {
		object::read::elf::ElfFile64::<object::Endianness>::parse(bytes)
			.unwrap()
			.section_by_name(".debug_info")
			.unwrap()
			.data()
			.unwrap()
	}

	let workspace = Workspace::new();
	workspace.vango(&["build"]);
	assert_eq!(workspace.app(), "hello 1 41 <7> 1");
	let exe = workspace.root.join("target/vango/debug/app");
	let baseline = fs::read(&exe).unwrap();

	workspace.edit("hub/src/lib.rs", "format!(\"hello {}\", 1)", "format!(\"hi {}\", 2)");
	let output = workspace.vango(&["build", "--explain"]);
	assert_eq!(origin(&output, HUB_LIB), "Spliced");
	assert_eq!(origin(&output, MID_LIB), "Fresh");
	assert_eq!(origin(&output, APP_BIN), "Fresh");
	assert!(stderr(&output).contains("1 spliced"), "{}", stderr(&output));
	// The new compilation unit follows the linked DWARF without duplicating it.
	let patched = fs::read(&exe).unwrap();
	let original = info(&baseline);
	assert!(
		info(&patched)
			.strip_prefix(original)
			.is_some_and(|extra| !extra.is_empty())
	);
	assert_eq!(memchr::memmem::find_iter(&patched, original).count(), 1);
	let trace = stderr(&output).replace('\\', "/");
	assert!(
		trace
			.lines()
			.any(|line| line.starts_with("spliced ") && line.contains("hub/src/lib.rs") && line.contains("seed=")),
		"{trace}"
	);
	let report: serde_json::Value =
		serde_json::from_slice(&fs::read(workspace.root.join("target/vango/.explain/build-dev.json")).unwrap())
			.unwrap();
	let edit = report["actions"]
		.as_array()
		.unwrap()
		.iter()
		.find(|a| a["spliced"] == true)
		.unwrap();
	assert_eq!(edit["outcome"], "disabled");
	assert_eq!(edit["seed"], true);
	let mut hasher = vango_cache::Hasher::new();
	hasher.update(&fs::read(workspace.root.join("hub/src/lib.rs")).unwrap());
	assert_eq!(
		edit["inputs"]["file:workspace:hub/src/lib.rs"],
		serde_json::to_value(hasher.finalize()).unwrap()
	);
	assert_eq!(workspace.app(), "hi 2 41 <7> 1");
	assert_eq!(workspace.app(), rebuilt(&workspace));

	// A new consumer links only the published archive, without Vango patching its binary.
	fs::write(
		workspace.root.join("consumer.rs"),
		r#"fn main() { println!("{}", hub::greeting()); }"#,
	)
	.unwrap();
	let consumer = Command::new("rustc")
		.current_dir(&workspace.root)
		.args(["consumer.rs", "--extern", "hub=target/vango/debug/libhub.rlib"])
		.output()
		.unwrap();
	assert!(consumer.status.success(), "{}", stderr(&consumer));
	assert_eq!(run(&workspace.root.join("consumer")), "hi 2");

	// Neither a build that links nothing nor one that fails takes the edit out of the binary.
	workspace.vango(&["check"]);
	assert_eq!(workspace.app(), "hi 2 41 <7> 1");
	workspace.edit("hub/src/lib.rs", "format!(\"hi {}\", 2)", "format!(\"hi {}\", 2");
	assert!(!attempt(&workspace.root, &["build"]).status.success());
	assert_eq!(workspace.app(), "hi 2 41 <7> 1");
	workspace.edit("hub/src/lib.rs", "format!(\"hi {}\", 2", "format!(\"hi {}\", 2)");

	// The last successful splice still matches the repaired source.
	let output = workspace.vango(&["build"]);
	assert_eq!(origin(&output, HUB_LIB), "Spliced");
	assert_eq!(workspace.app(), "hi 2 41 <7> 1");

	// A body edit that touches the thread-local splices too.
	workspace.edit(
		"hub/src/lib.rs",
		"calls.set(calls.get() + 1);",
		"calls.set(calls.get() + 5);",
	);
	let output = workspace.vango(&["build"]);
	assert_eq!(origin(&output, HUB_LIB), "Spliced");
	assert_eq!(workspace.app(), "hi 2 41 <7> 5");
	assert_eq!(workspace.app(), rebuilt(&workspace));

	// Undoing the edits leaves the library as it last compiled: every action is fresh again, and
	// the binary is the one the linker wrote.
	workspace.edit("hub/src/lib.rs", "format!(\"hi {}\", 2)", "format!(\"hello {}\", 1)");
	workspace.edit(
		"hub/src/lib.rs",
		"calls.set(calls.get() + 5);",
		"calls.set(calls.get() + 1);",
	);
	let output = workspace.vango(&["build"]);
	assert_eq!(origin(&output, HUB_LIB), "Fresh");
	assert_eq!(origin(&output, APP_BIN), "Fresh");
	assert_eq!(workspace.app(), "hello 1 41 <7> 1");
	assert!(fs::read(exe).unwrap() == baseline, "undo must restore every byte");
}

#[cfg(all(target_os = "linux", any(target_arch = "x86_64", target_arch = "aarch64")))]
#[test]
fn other_edits_rebuild_in_full_and_say_why() {
	let workspace = Workspace::new();
	workspace.vango(&["build"]);

	// An added line moves `shared`, which `app` compiles its own copy of.
	workspace.edit("hub/src/lib.rs", "\t41\n", "\tlet n = 42;\n\tn\n");
	let output = workspace.vango(&["build"]);
	assert!(
		stderr(&output).contains("moved the function `shared`, which is generic"),
		"{}",
		stderr(&output)
	);
	assert_eq!(origin(&output, HUB_LIB), "Ran");
	assert_eq!(origin(&output, MID_LIB), "Ran");
	assert_eq!(workspace.app(), "hello 1 42 <7> 1");

	// A signature change, likewise.
	workspace.edit("hub/src/lib.rs", "pub fn count() -> u32 {", "pub fn count() -> u64 {");
	let output = workspace.vango(&["build"]);
	assert!(stderr(&output).contains("changed the signature or attributes of `count`"));
	assert_eq!(origin(&output, MID_LIB), "Ran");
	assert_eq!(workspace.app(), "hello 1 42 <7> 1");

	// The rebuilt library is the new baseline: a body edit after it splices.
	workspace.edit("hub/src/lib.rs", "let n = 42;", "let n = 43;");
	let output = workspace.vango(&["build"]);
	assert_eq!(origin(&output, HUB_LIB), "Spliced");
	assert_eq!(workspace.app(), "hello 1 43 <7> 1");
	assert_eq!(workspace.app(), rebuilt(&workspace));
}

#[cfg(all(target_os = "linux", any(target_arch = "x86_64", target_arch = "aarch64")))]
#[test]
fn a_body_edit_splices_into_test_binaries() {
	let workspace = Workspace::new();
	let output = workspace.vango(&["test", "--", "--nocapture"]);
	let stdout = String::from_utf8_lossy(&output.stdout).into_owned();
	assert!(stdout.contains("unit hello 1"), "{stdout}");
	assert!(stdout.contains("integration hello 1 41"), "{stdout}");

	workspace.edit("hub/src/lib.rs", "format!(\"hello {}\", 1)", "format!(\"hi {}\", 2)");
	let output = workspace.vango(&["test", "--", "--nocapture"]);
	let stdout = String::from_utf8_lossy(&output.stdout).into_owned();
	assert!(stdout.contains("unit hi 2"), "{stdout}\n{}", stderr(&output));
	assert!(stdout.contains("integration hi 2 41"), "{stdout}\n{}", stderr(&output));
	assert_eq!(origin(&output, HUB_LIB), "Spliced");
	assert_eq!(origin(&output, MID_LIB), "Fresh");
	assert_eq!(origin(&output, "compiling test `hub` of hub v0.1.0"), "Spliced");

	for launch in launches(&workspace) {
		let applied = launch["applied_patch_digests"].as_array().unwrap();
		assert_eq!(applied.len(), 1, "{launch}");
	}

	let before = launches(&workspace);
	let output = repeat(&workspace, &["test", "--", "--nocapture"]);
	assert!(String::from_utf8_lossy(&output.stdout).contains("integration hi 2 41"));
	assert_eq!(launches(&workspace), before);

	// Reading `current_exe` keeps a test out of a shared binary, which a splice into one would not.
	let hub_test = |launches: &[serde_json::Value]| {
		launches
			.iter()
			.find(|l| l["package"] == "hub" && l["target"] == "hub")
			.cloned()
			.unwrap()
	};
	assert_eq!(hub_test(&launches(&workspace))["isolated"], serde_json::Value::Null);
	workspace.edit(
		"hub/src/lib.rs",
		"println!(\"unit {}\", super::greeting());",
		"println!(\"unit {} {}\", super::greeting(), std::env::current_exe().is_ok());",
	);
	let output = workspace.vango(&["test", "--", "--nocapture"]);
	assert!(
		stderr(&output).contains("the edit changes whether it may share a test binary"),
		"{}",
		stderr(&output)
	);
	assert_eq!(origin(&output, "compiling test `hub` of hub v0.1.0"), "Ran");
	assert!(String::from_utf8_lossy(&output.stdout).contains("unit hi 2 true"));
	assert_eq!(hub_test(&launches(&workspace))["isolated"], "current-exe");
}

#[cfg(all(target_os = "linux", any(target_arch = "x86_64", target_arch = "aarch64")))]
fn launches(workspace: &Workspace) -> Vec<serde_json::Value> {
	let path = workspace.root.join("target/vango/debug/vango-tests.json");
	serde_json::from_slice(&fs::read(path).unwrap()).unwrap()
}

#[cfg(all(target_os = "linux", any(target_arch = "x86_64", target_arch = "aarch64")))]
#[test]
fn an_embedded_rust_file_rebuilds_what_copies_it() {
	let workspace = Workspace::new();
	// As `rust2-c`'s `STD_ABI` is computed from the text of `rust2-std`'s `lib.rs`, and inlined into
	// the crates that use it.
	fs::write(
		workspace.root.join("hub/src/abi.rs"),
		"pub fn version() -> u32 {\n\t1\n}\n",
	)
	.unwrap();
	workspace.edit(
		"hub/src/lib.rs",
		"use std::cell::Cell;",
		"pub const ABI: usize = include_str!(\"abi.rs\").len();\nuse std::cell::Cell;",
	);
	workspace.edit(
		"app/src/main.rs",
		"fn main() {\n",
		"fn main() {\n\tprintln!(\"abi {}\", hub::ABI);\n",
	);
	workspace.vango(&["build"]);
	assert!(workspace.app().starts_with("abi 31\n"), "{}", workspace.app());

	workspace.edit("hub/src/abi.rs", "\t1\n", "\t12345\n");
	let output = workspace.vango(&["build"]);
	assert!(
		stderr(&output).contains("hub/src/abi.rs is not a module the crate declares"),
		"{}",
		stderr(&output)
	);
	assert_eq!(origin(&output, HUB_LIB), "Ran");
	assert_eq!(origin(&output, APP_BIN), "Ran");
	assert!(workspace.app().starts_with("abi 35\n"), "{}", workspace.app());
}

#[cfg(all(target_os = "linux", any(target_arch = "x86_64", target_arch = "aarch64")))]
#[test]
fn a_splice_recovers_the_outputs_an_interrupted_one_left_aside() {
	let workspace = Workspace::new();
	workspace.vango(&["build"]);
	workspace.edit("hub/src/lib.rs", "format!(\"hello {}\", 1)", "format!(\"hi {}\", 2)");

	// As a splice killed while it compiled leaves hub's outputs.
	let dest = workspace.root.join("target/vango/debug");
	let deps = dest.join("deps");
	let meta = fs::read_dir(&deps)
		.unwrap()
		.find_map(|entry| {
			let name = entry.unwrap().file_name().into_string().unwrap();
			Some(name.strip_prefix("libhub-")?.strip_suffix(".rlib")?.to_owned())
		})
		.unwrap();
	let aside = dest.join(".vango-splice/aside").join(&meta);
	fs::create_dir_all(&aside).unwrap();
	for entry in fs::read_dir(&deps).unwrap() {
		let entry = entry.unwrap();
		if entry.file_name().to_string_lossy().contains(&format!("-{meta}")) {
			fs::rename(entry.path(), aside.join(entry.file_name())).unwrap();
		}
	}

	let output = workspace.vango(&["build"]);
	assert_eq!(origin(&output, HUB_LIB), "Spliced");
	assert_eq!(origin(&output, MID_LIB), "Fresh");
	assert_eq!(workspace.app(), "hi 2 41 <7> 1");
}

#[cfg(all(target_os = "linux", any(target_arch = "x86_64", target_arch = "aarch64")))]
#[test]
fn doctests_run_the_spliced_edit() {
	let workspace = Workspace::new();
	workspace.edit("hub/Cargo.toml", "\n[lib]\ndoctest = false\n", "");
	workspace.edit(
		"hub/src/lib.rs",
		"pub fn greeting() -> String {",
		"/// ```\n/// assert_eq!(hub::greeting(), \"hello 1\");\n/// ```\npub fn greeting() -> String {",
	);
	let output = workspace.vango(&["test"]);
	assert!(stderr(&output).contains("Doc-tests hub"), "{}", stderr(&output));

	// The doctest still expects the old greeting, so it fails against the edit, as after a full rebuild.
	workspace.edit("hub/src/lib.rs", "format!(\"hello {}\", 1)", "format!(\"hi {}\", 2)");
	let output = attempt(&workspace.root, &["test", "--", "--nocapture"]);
	assert_eq!(origin(&output, HUB_LIB), "Spliced");
	assert_eq!(origin(&output, MID_LIB), "Fresh");
	let stdout = String::from_utf8_lossy(&output.stdout);
	assert!(!output.status.success(), "{stdout}");
	assert!(stdout.contains("unit hi 2"), "{stdout}");
	assert!(stdout.contains("integration hi 2 41"), "{stdout}");
	let failure = format!("{stdout}{}", stderr(&output));
	assert!(failure.contains("left: \"hi 2\""), "{failure}");

	// mid's doctests link hub through mid, which was compiled against hub as it last built.
	workspace.edit("mid/Cargo.toml", "\n[lib]\ndoctest = false\n", "");
	workspace.edit("hub/src/lib.rs", "format!(\"hi {}\", 2)", "format!(\"hey {}\", 3)");
	let output = attempt(&workspace.root, &["test"]);
	assert!(
		stderr(&output).contains("rebuilding what depends on it: doctests link it through another crate"),
		"{}",
		stderr(&output)
	);
	assert_eq!(origin(&output, MID_LIB), "Ran");
}

#[cfg(all(target_os = "linux", any(target_arch = "x86_64", target_arch = "aarch64")))]
#[test]
fn running_hard_link_keeps_its_baseline() {
	let ws = Workspace::new();
	ws.edit(
		"app/src/main.rs",
		"fn main() {",
		"fn main() { let mut s=String::new(); std::io::stdin().read_line(&mut s).unwrap();",
	);
	ws.vango(&["build"]);
	let mut child = Command::new(ws.root.join("target/vango/debug/app"))
		.stdin(std::process::Stdio::piped())
		.stdout(std::process::Stdio::piped())
		.spawn()
		.unwrap();
	ws.edit("hub/src/lib.rs", "41", "42");
	let output = ws.vango(&["build"]);
	drop(child.stdin.take());
	let old = child.wait_with_output().unwrap();
	assert!(stderr(&output).contains("1 spliced"), "{}", stderr(&output));
	assert_eq!(String::from_utf8(old.stdout).unwrap().trim(), "hello 1 41 <7> 1");
	assert_eq!(origin(&output, HUB_LIB), "Spliced", "{}", stderr(&output));
	assert_eq!(ws.app(), "hello 1 42 <7> 1");
}

#[cfg(target_os = "macos")]
struct LockedSession {
	path: PathBuf,
	permissions: fs::Permissions,
}

#[cfg(target_os = "macos")]
impl LockedSession {
	fn lock(path: PathBuf) -> Self {
		use std::os::unix::fs::PermissionsExt;

		let permissions = fs::metadata(&path).unwrap().permissions();
		let session = Self { path, permissions };
		fs::set_permissions(&session.path, fs::Permissions::from_mode(0o000)).unwrap();
		assert_eq!(
			fs::read_dir(&session.path).unwrap_err().kind(),
			std::io::ErrorKind::PermissionDenied
		);
		session
	}
}

#[cfg(target_os = "macos")]
impl Drop for LockedSession {
	fn drop(&mut self) {
		let restored = fs::set_permissions(&self.path, self.permissions.clone());
		// A second panic during cleanup would abort and hide the original failure.
		if !std::thread::panicking() {
			restored.unwrap();
		}
	}
}

#[cfg(target_os = "macos")]
#[test]
fn partial_session_setup_restores_permissions_on_unwind() {
	let dir = tempfile::tempdir().unwrap();
	let path = dir.path().join("session");
	fs::create_dir(&path).unwrap();
	let original = fs::metadata(&path).unwrap().permissions();
	let panic = std::panic::catch_unwind(|| {
		let _locked = LockedSession::lock(path.clone());
		panic!("interrupted setup");
	})
	.unwrap_err();
	assert_eq!(panic.downcast_ref::<&str>(), Some(&"interrupted setup"));
	assert_eq!(fs::metadata(&path).unwrap().permissions(), original);
	dir.close().unwrap();
}

#[cfg(unix)]
#[test]
fn explain_last_checks_finalized_sessions_without_reading_their_files() {
	#[cfg(not(target_os = "macos"))]
	use std::{ffi::OsStr, os::unix::ffi::OsStrExt};
	let ws = Workspace::new();
	let seed = || {
		let mut cmd = Command::new(env!("CARGO_BIN_EXE_vango"));
		fixture::scrub(&mut cmd);
		let output = cmd
			.current_dir(&ws.root)
			.args(["explain", "--last", "--json"])
			.output()
			.unwrap();
		assert!(output.status.success(), "{}", stderr(&output));
		let report: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
		report["actions"]
			.as_array()
			.unwrap()
			.iter()
			.find(|a| a["name"] == APP_BIN)
			.unwrap()["seed"]
			.clone()
	};
	ws.vango(&["build"]);
	assert_eq!(seed(), false);
	// A snapshot would read the directory and encode its filenames. APFS
	// rejects invalid UTF-8, so deny the directory read there instead.
	#[cfg(target_os = "macos")]
	let mut locked = Vec::new();
	for unit in fs::read_dir(ws.root.join("target/vango/debug/incremental")).unwrap() {
		let session = unit.unwrap().path().join("unused/s-abc-def-ghi");
		fs::create_dir_all(&session).unwrap();
		#[cfg(target_os = "macos")]
		locked.push(LockedSession::lock(session));
		#[cfg(not(target_os = "macos"))]
		fs::write(session.join(OsStr::from_bytes(b"\xff")), []).unwrap();
	}
	ws.edit("app/src/main.rs", "println!(\"{}", "println!(\"edited {}");
	ws.vango(&["build"]);
	#[cfg(target_os = "macos")]
	drop(locked);
	assert_eq!(seed(), true);
}
