//! Exercise the two links and real libtest children, including a kept edit.
#![cfg(all(
	target_os = "linux",
	target_env = "gnu",
	any(target_arch = "x86_64", target_arch = "aarch64")
))]

#[expect(dead_code, reason = "this test writes its own workspace")]
mod fixture;

use std::{
	fs,
	path::{Path, PathBuf},
	process::Command,
};

#[test]
fn coverage_requires_native_tests() {
	let dir = tempfile::tempdir().unwrap();
	for (args, message) in [
		(&["test", "--affected", "--mir"][..], "unexpected argument"),
		(
			&["__vango_coverage", "--mir"],
			"coverage producer requires a complete native test run",
		),
	] {
		let output = Command::new(env!("CARGO_BIN_EXE_vango"))
			.current_dir(dir.path())
			.args(args)
			.output()
			.unwrap();
		let error = String::from_utf8_lossy(&output.stderr);
		assert!(!output.status.success() && error.contains(message), "{args:?}: {error}");
	}
}

#[tokio::test(flavor = "multi_thread", worker_threads = 1)]
async fn affected_unified_tests() {
	let dir = tempfile::tempdir().unwrap();
	let root = &probe(dir.path());
	fs::create_dir(root.join("tests")).unwrap();
	fs::write(root.join("fixture"), "first").unwrap();
	let source = root.join("src/lib.rs");
	let baseline = r#"pub mod a{pub fn hot(x:u32)->u32{x+123}}
pub mod b{pub fn other(x:u32)->u32{x+321}}
#[test] fn direct_read(){assert!(std::fs::read("fixture").is_ok())}
#[test] fn alias_read(){
    let alias = std::env::temp_dir().join("alias");
    std::os::unix::fs::symlink(std::env::current_dir().unwrap().join("fixture"), &alias).unwrap();
    assert_eq!(std::fs::read(alias).unwrap(), b"first");
}
"#;
	fs::write(&source, baseline).unwrap();
	fs::write(
		root.join("tests/child.rs"),
		r#"
#[test] fn spawn(){assert!(std::process::Command::new("/bin/sh").args(["-c","exit 0"]).status().unwrap().success())}
#[test] fn untouched(){}
"#,
	)
	.unwrap();
	fs::write(
		root.join("tests/fork.rs"),
		r#"
unsafe extern "C" { fn fork()->i32; fn _exit(code:i32)->!; fn waitpid(pid:i32,status:*mut i32,flags:i32)->i32; }
#[test] fn fork_only(){
    // SAFETY: the child calls only arithmetic and _exit. The parent waits for that child.
    unsafe {
        let pid=fork();
        if pid==0 { _exit((probe::a::hot(1)!=124) as i32); }
        assert!(pid>0);
        let mut status=0;
        assert_eq!(waitpid(pid,&mut status,0),pid);
        assert_eq!(status,0);
    }
}
#[test] fn direct(){assert_eq!(probe::a::hot(1),124)}
"#,
	)
	.unwrap();
	for target in ["one", "two"] {
		fs::write(
			root.join(format!("tests/{target}.rs")),
			r#"
 #[test] fn left(){assert_eq!(std::thread::spawn(||probe::a::hot(1)).join().unwrap(),124)}
 #[test] fn right(){assert_eq!(probe::b::other(2),323)}
 #[test] fn reads(){assert!(std::fs::read("fixture").is_ok())}
 "#,
		)
		.unwrap();
	}
	commit(root);
	let run = |mode: &str, success| run(root, mode, success);
	let indexed = run("produce", true);
	assert_eq!(indexed.matches("subprocess observed").count(), 2, "{indexed}");
	assert_eq!(indexed.matches("indexed 3 tests").count(), 2, "{indexed}");
	let report: serde_json::Value =
		serde_json::from_slice(&fs::read(root.join("target/vango/.explain/test-test.json")).unwrap()).unwrap();
	let actions = report["actions"].as_array().unwrap();
	let ids: std::collections::BTreeMap<_, _> = actions.iter().map(|a| (a["id"].as_u64().unwrap(), a)).collect();
	assert_eq!(ids.len(), actions.len(), "duplicate action IDs");
	for action in actions.iter().filter(|a| a["kind"] == "test") {
		assert_eq!(ids[&action["deps"][0].as_u64().unwrap()]["kind"], "link");
	}
	let table: serde_json::Value =
		serde_json::from_slice(&fs::read(root.join("target/vango/debug/vango-tests.json")).unwrap()).unwrap();
	assert!(table.as_array().unwrap().iter().all(|t| t["test_id"].is_string()));
	fs::write(root.join("fixture"), "second").unwrap();
	let log = run("", false);
	assert!(log.contains("test alias_read ... FAILED"), "{log}");
	fs::write(root.join("fixture"), "first").unwrap();
	fs::write(&source, baseline.replace("123", "124")).unwrap();
	for _ in 0..2 {
		let log = run("", false);
		assert_eq!(log.matches("selected 1 of 3").count(), 2, "{log}");
		assert_eq!(log.matches("test left ... FAILED").count(), 2, "{log}");
		assert!(!log.contains("test right ..."), "{log}");
		assert!(log.contains("test fork_only ... FAILED"), "{log}");
		assert!(
			log.contains("missing matching baseline") && log.contains("test untouched ... ok"),
			"{log}"
		);
	}
	fs::write(root.join("fixture"), "second").unwrap();
	let log = run("", false);
	assert_eq!(log.matches("test reads ... ok").count(), 2, "{log}");
	assert!(
		log.contains("fixture or other non-source change") && log.contains("test right ... ok"),
		"{log}"
	);
	fs::write(&source, baseline.replace("123", "124").replace("321", "322")).unwrap();
	fs::write(root.join("fixture"), "first").unwrap();
	let log = run("", false);
	assert_eq!(log.matches("selected 2 of 3").count(), 2, "{log}");
	assert_eq!(log.matches("test right ... FAILED").count(), 2, "{log}");
	assert_eq!(log.matches("test left ... FAILED").count(), 2, "{log}");
	fs::write(&source, baseline.replace("123", "124")).unwrap();
	let log = run("", false);
	assert_eq!(log.matches("selected 1 of 3").count(), 2, "{log}");
	assert!(!log.contains("test right ..."), "{log}");
	fs::write(root.join("untracked"), "unclassified").unwrap();
	let log = run("", false);
	assert!(
		log.contains("untracked workspace inputs") && log.contains("test right ... ok"),
		"{log}"
	);
}

fn probe(dir: &Path) -> PathBuf {
	daemon(dir);
	let root = dir.join("ws");
	fs::create_dir_all(root.join("src")).unwrap();
	fs::write(root.join(".gitignore"), "/target/\n").unwrap();
	fs::write(
		root.join("Cargo.toml"),
		"[package]\nname='probe'\nversion='0.1.0'\nedition='2024'\n[lib]\ndoctest=false\n[profile.dev]\ndebug=false\n",
	)
	.unwrap();
	root
}

fn daemon(dir: &Path) {
	use std::os::unix::fs::PermissionsExt;
	use vango_cache::{Config, Daemon, Endpoint};
	fs::set_permissions(dir, fs::Permissions::from_mode(0o700)).unwrap();
	let config = Config::local(
		dir.join("cache"),
		1 << 30,
		Endpoint::at(dir.join("vango.sock")).unwrap(),
	);
	let daemon = Daemon::bind(config).unwrap();
	tokio::spawn(daemon.serve());
}

fn commit(root: &Path) {
	assert!(
		fixture::cargo()
			.args(["generate-lockfile", "--offline"])
			.current_dir(root)
			.status()
			.unwrap()
			.success()
	);
	for args in [
		&["init", "-q", "-b", "main"][..],
		&["add", "."],
		&[
			"-c",
			"user.name=test",
			"-c",
			"user.email=test@example.org",
			"-c",
			"commit.gpgsign=false",
			"commit",
			"-qm",
			"baseline",
		],
	] {
		assert!(
			Command::new("git")
				.args(args)
				.current_dir(root)
				.env("GIT_CONFIG_GLOBAL", "/dev/null")
				.status()
				.unwrap()
				.success()
		);
	}
}

fn run(root: &Path, mode: &str, success: bool) -> String {
	let mut cmd = Command::new(env!("CARGO_BIN_EXE_vango"));
	fixture::scrub(&mut cmd);
	let mut args = mode.split_whitespace().peekable();
	cmd.env_remove("CI").env_remove("GITHUB_ACTIONS");
	if let Some(key) = args.next_if(|s| matches!(*s, "CI" | "GITHUB_ACTIONS")) {
		cmd.env(key, "1");
	}
	let collection = if args.next_if_eq(&"produce").is_some() {
		Some("__vango_coverage")
	} else if args.next_if_eq(&"dirty").is_some() {
		Some("__vango_dirty")
	} else if args.next_if_eq(&"oracle").is_some() {
		Some("__vango_oracle")
	} else {
		None
	};
	cmd.current_dir(root)
		.env("CARGO_INCREMENTAL", "1")
		.args([collection.unwrap_or("test"), "-v", "--no-clippy"]);
	if args.peek() != Some(&"--no-cache") {
		cmd.arg("--socket").arg(root.parent().unwrap().join("vango.sock"));
	}
	let out = cmd.args(args).output().unwrap();
	let log = format!(
		"{}\n{}",
		String::from_utf8_lossy(&out.stdout),
		String::from_utf8_lossy(&out.stderr)
	);
	assert_eq!(out.status.success(), success, "{log}");
	log
}

fn reached(log: &str) -> Vec<&str> {
	let mut rows: Vec<_> = log.lines().filter(|line| line.contains("vango: reached ")).collect();
	rows.sort_unstable();
	rows
}

#[tokio::test(flavor = "multi_thread", worker_threads = 1)]
async fn affected_scope_and_relinks() {
	let dir = tempfile::tempdir().unwrap();
	let ws = dir.path().join("ws");
	let root = ws.as_path();
	fs::create_dir(root).unwrap();
	daemon(dir.path());
	fs::write(root.join(".gitignore"), "/target/\n").unwrap();
	fs::write(
		root.join("Cargo.toml"),
		r#"[workspace]
members=["base","client","other"]
default-members=["base"]
resolver="3"

[profile.dev]
debug=false

[profile.opt]
inherits="dev"
[profile.opt.package.base]
opt-level=1
"#,
	)
	.unwrap();
	for name in ["base", "client", "other"] {
		fs::create_dir_all(root.join(name).join("src")).unwrap();
		let dep = if name == "client" {
			"[dependencies]\nbase={path='../base'}"
		} else {
			""
		};
		fs::write(
			root.join(name).join("Cargo.toml"),
			format!("[package]\nname='{name}'\nversion='0.1.0'\nedition='2024'\n[lib]\ndoctest=false\n{dep}"),
		)
		.unwrap();
	}
	let source = root.join("base/src/lib.rs");
	let baseline = r#"#[inline(always)] pub fn copied()->u32 { 50 }
pub mod first {pub fn hot()->u32 { 10 }}
pub fn position()->u32 { line!() }
pub mod second {pub fn hot()->u32 { 20 }}
pub struct Type;
impl Type { pub fn hot()->u32 { 30 } }
#[unsafe(export_name="other_hot")] pub fn hot()->u32 { 40 }
pub fn indirect()->u32 { first::hot() }
pub fn unused()->u32 { 60 }
#[test] fn owner(){ assert_eq!(first::hot(),10) }
#[test] #[ignore] fn skipped(){ panic!() }
#[test] fn control(){}
"#;
	fs::write(&source, baseline).unwrap();
	let client = root.join("client/src/lib.rs");
	let cases = r#"#[test] fn direct(){assert_eq!(base::first::hot(),10)}
#[test] fn indirect(){assert_eq!(base::indirect(),10)}
#[test] fn location(){assert_eq!(base::position(),3)}
#[test] fn second(){assert_eq!(base::second::hot(),20)}
#[test] fn method(){assert_eq!(base::Type::hot(),30)}
#[test] fn exported(){assert_eq!(base::hot(),40)}
#[test] fn inlined(){assert_eq!(base::copied(),50)}
#[test] fn unrelated(){}
"#;
	fs::write(&client, cases).unwrap();
	fs::write(root.join("other/src/lib.rs"), "#[test] fn independent(){}").unwrap();
	commit(root);
	let run = |mode: &str, success| run(root, mode, success);
	let none = run("produce -p base --profile opt", false);
	assert!(none.contains("no coverage baseline published"), "{none}");
	let index = run("produce --workspace", true);
	assert!(index.contains("indexed 8 tests"), "{index}");
	let select = "--workspace";
	fs::write(&source, baseline.replace(" 10 ", " 11 ")).unwrap();
	let dirty = run("produce", false);
	assert!(
		dirty.contains("clean checkout") && !dirty.contains("compiling"),
		"{dirty}"
	);
	let log = run(select, false);
	for case in ["direct", "indirect", "owner"] {
		assert!(log.contains(&format!("test {case} ... FAILED")), "{log}");
	}
	assert!(
		log.contains("selected 2 of 8") && log.contains("selected 0 of 1"),
		"{log}"
	);
	assert!(!log.contains("test independent ..."), "{log}");

	fs::write(&source, baseline.replace(" 30 ", " 31 ")).unwrap();
	assert!(
		Command::new("git")
			.args(["add", "base/src/lib.rs"])
			.current_dir(root)
			.status()
			.unwrap()
			.success()
	);
	fs::write(&client, cases.replace("fn unrelated(){}", "fn unrelated(){panic!()}")).unwrap();
	let log = run(select, false);
	assert!(
		log.contains("test method ... FAILED")
			&& log.contains("test unrelated ... FAILED")
			&& !log.contains("test second ..."),
		"{log}"
	);
	fs::write(&client, cases).unwrap();
	fs::write(&source, baseline.replace(" 40 ", " 41 ")).unwrap();
	let log = run(select, false);
	assert!(
		log.contains("exported, nested")
			&& log.contains("test exported ... FAILED")
			&& log.contains("test unrelated ... ok"),
		"{log}"
	);
	fs::write(&source, baseline.replace(" 60 ", " 61 ")).unwrap();
	let log = run(select, true);
	assert!(
		log.contains("guard for base::unused") && log.contains("test unrelated ... ok"),
		"{log}"
	);

	fs::write(&source, baseline.replace(" 10 ", " 12 ")).unwrap();
	let log = run("", false);
	assert!(
		log.contains("selected 1 of 3") && log.contains("test owner ... FAILED") && !log.contains("test indirect ..."),
		"{log}"
	);
	// Keep the indexed client + other executable while excluding the base test root.
	let log = run("-p client -p other", false);
	assert!(
		log.contains("selected 2 of 8") && log.contains("test indirect ... FAILED") && !log.contains("test owner ..."),
		"{log}"
	);
	fs::write(&source, baseline.replace(" 50 ", " 51 ")).unwrap();
	let log = run(select, false);
	assert!(
		log.contains("test inlined ... FAILED") && log.contains("test unrelated ... ok"),
		"{log}"
	);
	// Force a real relink and move a sibling whose result depends on its line.
	fs::remove_dir_all(root.join("target/vango/debug/.vango-splice/sources")).unwrap();
	fs::write(&source, baseline.replace(" 10 ", "\n 11 ")).unwrap();
	let log = run(select, false);
	assert!(
		log.contains("test location ... FAILED") && !log.contains("test unrelated ..."),
		"{log}"
	);
	let launches: serde_json::Value =
		serde_json::from_slice(&fs::read(root.join("target/vango/debug/vango-tests.json")).unwrap()).unwrap();
	assert!(
		launches
			.as_array()
			.unwrap()
			.iter()
			.all(|l| l["applied_patch_digests"].as_array().unwrap().is_empty()),
		"{log}"
	);

	// A splice on the shifted executable cannot use the pristine index.
	fs::write(&source, baseline.replace(" 10 ", "\n 12 ")).unwrap();
	let log = run(select, false);
	assert!(
		log.contains("Spliced")
			&& log.contains("unfiltered client client: missing matching baseline")
			&& log.contains("test unrelated ... ok"),
		"{log}"
	);

	let log = run("-p client --profile opt", false);
	assert!(
		log.contains("optimized or LTO workspace unit ")
			&& log.contains("test indirect ... FAILED")
			&& log.contains("test unrelated ... ok"),
		"{log}"
	);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 1)]
async fn affected_after_main_advances() {
	let dir = tempfile::tempdir().unwrap();
	let root = &probe(dir.path());
	let source = root.join("src/lib.rs");
	let baseline = "fn value()->u32{10}\n#[test] fn checks(){assert_eq!(value(),10)}\n#[test] fn control(){}";
	fs::write(&source, baseline).unwrap();
	commit(root);
	fs::write(&source, baseline.replace("10", "20")).unwrap();
	commit(root);
	// Recreate the producer checkout after a fetch advanced main past its pinned commit.
	assert!(
		Command::new("git")
			.current_dir(root)
			.args(["switch", "--detach", "HEAD^"])
			.status()
			.unwrap()
			.success()
	);
	let log = run(root, "produce", true);
	assert!(log.contains("indexed 2 tests"), "{log}");
	fs::write(source, baseline.replacen("10", "11", 1)).unwrap();
	let log = run(root, "", false);
	assert!(
		log.contains("selected 1 of 2") && log.contains("test checks ... FAILED"),
		"{log}"
	);
	// The second partition requests only the unaffected control.
	let log = run(root, "--partition count:2/2", true);
	assert!(
		log.contains("selected 0 of 1") && !log.contains("test control ..."),
		"{log}"
	);
}

fn write_selection(source: &Path, n: u32) {
	fs::write(
		source,
		format!("fn value()->u32{{{n}}}\n#[test] fn checks(){{assert!(value()>0)}}\n#[test] fn control(){{}}"),
	)
	.unwrap();
}

fn selection_baseline(root: &Path, source: &Path) {
	write_selection(source, 10);
	commit(root);
	run(root, "produce", true);
	write_selection(source, 11);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 1)]
async fn affected_selection_modes() {
	let dir = tempfile::tempdir().unwrap();
	let root = &probe(dir.path());
	let source = root.join("src/lib.rs");
	selection_baseline(root, &source);
	let run = |mode: &str| run(root, mode, true);
	let log = run("");
	assert!(log.contains("selected 1 of 2"), "{log}");
	let dirty = run("dirty");
	let oracle = run("oracle");
	assert_eq!(
		reached(&dirty),
		reached(&oracle),
		"dirty coverage differs from oracle\n{dirty}\n{oracle}"
	);
	assert!(
		dirty.contains("test checks ... ok") && !dirty.contains("Stored test verdict"),
		"{dirty}"
	);
	let log = run("");
	assert!(log.contains("selected 1 of 2"), "{log}");
	assert!(
		!log.contains("Cached test verdict") && !log.contains("Stored test verdict"),
		"{log}"
	);
	for mode in ["CI", "GITHUB_ACTIONS", "--all-tests", "--host", "--no-cache"] {
		let log = run(mode);
		let reason = if mode == "GITHUB_ACTIONS" { "CI" } else { mode };
		assert!(
			log.contains(&format!("unfiltered requested roots: {reason}")) && log.contains("test control ... ok"),
			"{log}"
		);
	}
	// A complete selection has exactly the ordinary batch keys.
	fs::write(
		&source,
		fs::read_to_string(&source)
			.unwrap()
			.replace("control(){}", "control(){value();}"),
	)
	.unwrap();
	let log = run("");
	assert!(
		log.contains("selected 2 of 2") && log.contains("Stored test verdict"),
		"{log}"
	);
	let log = run("");
	assert!(log.contains("Cached test verdict"), "{log}");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 1)]
async fn affected_reindex() {
	let dir = tempfile::tempdir().unwrap();
	let root = &probe(dir.path());
	let source = root.join("src/lib.rs");
	selection_baseline(root, &source);
	let run = |mode: &str| run(root, mode, true);
	// A different checkout and a commit on its branch must not invalidate main.
	let topic = dir.path().join("topic");
	assert!(
		Command::new("git")
			.current_dir(root)
			.args(["worktree", "add", "-b", "topic"])
			.arg(&topic)
			.arg("main")
			.status()
			.unwrap()
			.success()
	);
	let file = topic.join("src/lib.rs");
	fs::write(&file, fs::read(&source).unwrap()).unwrap();
	let log = self::run(&topic, "", true);
	assert!(
		log.contains("selected 1 of 2") && log.contains("test checks ... ok"),
		"{log}"
	);
	commit(&topic);
	let log = self::run(&topic, "", true);
	assert!(log.contains("selected 1 of 2"), "{log}");
	commit(root);
	let log = run("produce");
	assert!(log.contains("indexed 2 tests") && !log.contains("Spliced"), "{log}");
	write_selection(&source, 12);
	commit(root);
	write_selection(&source, 13);
	let log = run("");
	assert!(
		log.contains("Stored test verdict") && !log.contains("indexed "),
		"{log}"
	);
	let log = run("");
	assert!(
		log.contains("Cached test verdict") && !log.contains("indexed "),
		"{log}"
	);
	assert!(
		log.contains("missing matching baseline") && log.contains("test control ... ok"),
		"{log}"
	);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 1)]
async fn affected_finalizers() {
	let dir = tempfile::tempdir().unwrap();
	let root = &probe(dir.path());
	let source = root.join("src/lib.rs");
	let run = |mode: &str| run(root, mode, true);
	let teardown = r#"
use std::sync::atomic::{AtomicBool,Ordering};
static ARMED:AtomicBool=AtomicBool::new(false);
fn value()->u32 { 10 }
extern "C" fn finish(){ if ARMED.load(Ordering::Relaxed) { std::hint::black_box(value()); } }
#[used] #[unsafe(link_section=".fini_array")] static FINISH:extern "C" fn()=finish;
#[test] fn direct(){assert!(value()>0)}
#[test] fn teardown(){ARMED.store(true,Ordering::Relaxed)}
#[test] fn control(){}
"#;
	fs::write(&source, teardown).unwrap();
	commit(root);
	run("produce");
	fs::write(&source, teardown.replace(" 10 ", " 11 ")).unwrap();
	let log = run("");
	assert!(
		log.contains("selected 2 of 3") && log.contains("test teardown ... ok"),
		"{log}"
	);

	// A shifted type can affect callers without ever entering a function in the type.
	let types = "pub fn body() {}\npub enum Flag { Bit = line!() as isize }\n";
	fs::write(&source, types).unwrap();
	fs::create_dir(root.join("tests")).unwrap();
	fs::write(
		root.join("tests/location.rs"),
		"#[test] fn caller(){probe::body()} #[test] fn discriminant(){assert_eq!(probe::Flag::Bit as isize,2)}",
	)
	.unwrap();
	// A clean exit after libtest reports success can bypass the coverage finalizer.
	fs::write(
		root.join("tests/no_dump.rs"),
		r#"
unsafe extern "C" { fn _exit(code:i32)->!; }
extern "C" fn finish(){
    // SAFETY: _exit terminates this process without running more finalizers.
    unsafe { _exit(0) }
}
#[used] #[unsafe(link_section=".fini_array")] static FINISH:extern "C" fn()=finish;
#[test] fn no_dump(){}
"#,
	)
	.unwrap();
	commit(root);
	let log = run("produce");
	assert!(
		log.contains("missing coverage dump") && log.contains("indexed 2 tests"),
		"{log}"
	);
	fs::write(&source, types.replace("{}", "{\n}")).unwrap();
	let log = self::run(root, "", false);
	assert!(log.contains("test discriminant ... FAILED"), "{log}");
}
