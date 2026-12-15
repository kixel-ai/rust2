//! A compiler diagnostic distinguishes lowering from a cache hit. Guest output
//! distinguishes replaying the bytecode from returning a remembered verdict.
use std::fs;
use std::path::Path;
use std::process::Command;

const SOURCE: &str = r#"
mod part;
#[test] fn run() {
    println!("guest ran");
    assert_eq!(include_str!("input"), env!("VALUE"));
    assert_eq!(include_bytes!("binary")[0], 7);
    assert!(dep::answer()==42);
    assert!(!cfg!(changed));
}
#[test] fn other(){panic!("other")}
"#;

fn leaf(dir: &Path, answer: u8) {
	fs::write(dir.join("leaf.rs"), format!("pub fn answer()->u8{{{answer}}}")).unwrap();
	assert!(
		Command::new("rustc")
			.current_dir(dir)
			.args(["--crate-type=rlib", "-Zalways-encode-mir", "leaf.rs"])
			.status()
			.unwrap()
			.success()
	);
}

fn dependency(dir: &Path, answer: u8) {
	leaf(dir, answer);
	fs::write(
		dir.join("dep.rs"),
		"extern crate leaf; pub fn answer()->u8 { leaf::answer() }",
	)
	.unwrap();
	assert!(
		Command::new("rustc")
			.current_dir(dir)
			.args([
				"--crate-type=rlib",
				"-Zalways-encode-mir",
				"--extern",
				"leaf=libleaf.rlib",
				"dep.rs"
			])
			.status()
			.unwrap()
			.success()
	);
}

#[test]
fn replay() {
	let dir = std::env::temp_dir().join(format!("r2ir-{}", std::process::id()));
	fs::create_dir_all(&dir).unwrap();
	fs::write(dir.join("lib.rs"), SOURCE).unwrap();
	fs::write(dir.join("part.rs"), "").unwrap();
	fs::write(dir.join("input"), "x").unwrap();
	fs::write(dir.join("binary"), [7]).unwrap();
	fs::write(dir.join("output"), "cargo::rustc-env=VALUE=x").unwrap();
	dependency(&dir, 42);
	let exe = Path::new(env!("CARGO_BIN_EXE_rust2-vm"));
	let command = |bin: &Path, flags: &[&str], env: &str, changed: bool| {
		let mut cmd = Command::new(bin);
		cmd.current_dir(&dir)
			.env("VALUE", env)
			.env("OUT_DIR", dir.join("out"))
			.arg("test")
			.args(flags)
			.args([
				"--",
				"--test",
				"--edition=2024",
				"--out-dir",
				"out",
				"--extern",
				"dep=libdep.rlib",
				"-Ldependency=.",
				"-Zmir-opt-level=0",
				"-Ztime-passes",
				"lib.rs",
			]);
		if changed {
			cmd.args(["--cfg", "changed"]);
		}
		cmd
	};
	let run = |bin: &Path, flags: &[&str], env: &str, changed: bool, success: bool, hit: bool| {
		let mut cmd = command(bin, flags, env, changed);
		let output = cmd.output().unwrap();
		let err = String::from_utf8(output.stderr).unwrap();
		assert_eq!(output.status.success(), success, "{cmd:?} {err}");
		assert_eq!(err.contains("parse_crate"), !hit, "{cmd:?} {err}");
		assert!(err.contains("guest ran"), "{err}");
	};
	let yolo = &["run", "--yolo"][..];
	for flags in [
		yolo,
		&["run"],
		&["--yolo", "--prove", "run"],
		&["--yolo", "ru"],
		&["--yolo", "ru", "--skip", "other"],
		&["--yolo", "ru", "--skip", "absent"],
	] {
		run(exe, flags, "x", false, true, false);
		run(exe, flags, "x", false, true, true);
	}
	fs::create_dir(dir.join("part")).unwrap();
	fs::write(dir.join("part/mod.rs"), "").unwrap();
	let ambiguous = command(exe, &["run"], "x", false).output().unwrap();
	assert!(
		String::from_utf8_lossy(&ambiguous.stderr).contains("E0761"),
		"{ambiguous:?}"
	);
	fs::remove_file(dir.join("part/mod.rs")).unwrap();
	run(exe, &["--yolo"], "x", false, false, false);
	run(exe, yolo, "x", true, false, false);
	run(exe, yolo, "y", false, false, false);
	fs::write(dir.join("input"), "y").unwrap();
	run(exe, yolo, "x", false, false, false);
	fs::write(dir.join("input"), "x").unwrap();
	fs::write(dir.join("binary"), [8]).unwrap();
	run(exe, yolo, "x", false, false, false);
	fs::write(dir.join("binary"), [7]).unwrap();
	fs::write(dir.join("output"), "cargo::rerun-if-changed=input").unwrap();
	run(exe, yolo, "x", false, true, false);
	fs::write(dir.join("lib.rs"), SOURCE.replace("==42", "==41")).unwrap();
	run(exe, yolo, "x", false, false, false);
	fs::write(dir.join("lib.rs"), SOURCE).unwrap();
	// Change only the transitive artifact, leaving the direct dependency
	// byte-for-byte identical. A hit here would hide rustc's SVH mismatch.
	run(exe, yolo, "x", false, true, true);
	leaf(&dir, 41);
	let stale = command(exe, yolo, "x", false).output().unwrap();
	assert!(!stale.status.success());
	assert!(String::from_utf8_lossy(&stale.stderr).contains("E0460"), "{stale:?}");
	dependency(&dir, 41);
	run(exe, yolo, "x", false, false, false);
	#[cfg(target_os = "linux")]
	{
		use std::io::Write;
		dependency(&dir, 42);
		run(exe, yolo, "x", false, true, true);
		let rebuilt = dir.join("rebuilt");
		fs::copy(exe, &rebuilt).unwrap();
		fs::OpenOptions::new()
			.append(true)
			.open(&rebuilt)
			.unwrap()
			.write_all(b"different producer")
			.unwrap();
		run(&rebuilt, yolo, "x", false, true, false);
	}
	fs::remove_dir_all(dir).unwrap();
}

// The macro runs after parsing, so the on-disk source changes deterministically
// before the compiler hands the lowered program to the cache.
#[test]
fn edit_during_expansion() {
	let dir = std::env::temp_dir().join(format!("r2ir-edit-{}", std::process::id()));
	fs::create_dir_all(&dir).unwrap();
	fs::write(
		dir.join("editor.rs"),
		r##"
extern crate proc_macro;
#[proc_macro]
pub fn edit(_: proc_macro::TokenStream) -> proc_macro::TokenStream {
    std::fs::write("edit.rs", "#[test] fn edited(){ panic!() }").unwrap();
    proc_macro::TokenStream::new()
}
"##,
	)
	.unwrap();
	let lib = format!("{}editor{}", std::env::consts::DLL_PREFIX, std::env::consts::DLL_SUFFIX);
	assert!(
		Command::new("rustc")
			.current_dir(&dir)
			.args(["--crate-type=proc-macro", "editor.rs", "-o", &lib])
			.status()
			.unwrap()
			.success()
	);
	for flags in [&[][..], &["--yolo", "--prove"]] {
		let mut cmd = Command::new(env!("CARGO_BIN_EXE_rust2-vm"));
		cmd.current_dir(&dir).arg("test").args(flags).args([
			"--",
			"--test",
			"--edition=2024",
			"--out-dir",
			".",
			"--extern",
			&format!("editor={lib}"),
			"edit.rs",
		]);
		fs::write(dir.join("edit.rs"), "editor::edit!(); #[test] fn original() {}").unwrap();
		let first = cmd.output().unwrap();
		assert!(first.status.success(), "{first:?}");
		let edited = cmd.output().unwrap();
		assert!(
			!edited.status.success() && String::from_utf8_lossy(&edited.stderr).contains("edited: Panic"),
			"{edited:?}"
		);
	}
	fs::remove_dir_all(dir).unwrap();
}
