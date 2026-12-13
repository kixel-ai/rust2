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
	let mut command = Command::new(env!("CARGO_BIN_EXE_vango"));
	fixture::scrub(&mut command);
	// What a debugger reads of the patch is spliced too, whatever the host's Cargo config says.
	command.env("CARGO_PROFILE_DEV_DEBUG", "2");
	let (args, rest) = match args.iter().position(|a| *a == "--") {
		Some(at) => args.split_at(at),
		None => (args, &[][..]),
	};
	command
		.args(args)
		.args(["--no-cache", "-v"])
		.args(rest)
		.current_dir(root)
		.output()
		.unwrap()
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

#[test]
fn a_body_edit_splices_into_the_binary_and_matches_a_rebuild() {
	let workspace = Workspace::new();
	workspace.vango(&["build"]);
	assert_eq!(workspace.app(), "hello 1 41 <7> 1");

	workspace.edit("hub/src/lib.rs", "format!(\"hello {}\", 1)", "format!(\"hi {}\", 2)");
	let output = workspace.vango(&["build"]);
	assert_eq!(origin(&output, HUB_LIB), "Spliced");
	assert_eq!(origin(&output, MID_LIB), "Fresh");
	assert_eq!(origin(&output, APP_BIN), "Fresh");
	assert!(stderr(&output).contains("1 spliced"), "{}", stderr(&output));
	assert_eq!(workspace.app(), "hi 2 41 <7> 1");
	assert_eq!(workspace.app(), rebuilt(&workspace));

	// The next build undoes the splice first, then splices the same edit again.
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
}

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

	let launches: serde_json::Value =
		serde_json::from_slice(&fs::read(workspace.root.join("target/vango/debug/vango-tests.json")).unwrap()).unwrap();
	for launch in launches.as_array().unwrap() {
		let applied = launch["applied_patch_digests"].as_array().unwrap();
		assert_eq!(applied.len(), 1, "{launch}");
	}
}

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
