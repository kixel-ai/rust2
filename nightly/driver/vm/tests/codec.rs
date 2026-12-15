//! Run the same Cargo test crate through libtest and all three VM modes.
use std::path::{Path, PathBuf};
use std::process::Command;

fn run(command: &mut Command) -> String {
	let output = command.output().unwrap();
	let stdout = String::from_utf8(output.stdout).unwrap();
	assert!(
		output.status.success(),
		"{command:?}\n{stdout}\n{}",
		String::from_utf8_lossy(&output.stderr)
	);
	stdout
}

// Use a separate package to exercise a fresh and a cached build script,
// including cargo:rustc-env, without adding one to the codec fixture.
fn capture_environment(dir: &Path) {
	std::fs::create_dir_all(dir.join("src")).unwrap();
	std::fs::create_dir_all(dir.join("tests")).unwrap();
	std::fs::create_dir_all(dir.join(".cargo")).unwrap();
	std::fs::write(dir.join("src/main.rs"), "fn main() {}").unwrap();
	std::fs::write(
		dir.join("tests/it.rs"),
		"compile_error!(\"unexpected integration test\");",
	)
	.unwrap();
	std::fs::write(
		dir.join(".cargo/config.toml"),
		r#"[build]
rustflags = ["--cfg", "vm_config", "--check-cfg=cfg(vm_config)"]
"#,
	)
	.unwrap();
	std::fs::write(
		dir.join("Cargo.toml"),
		r#"[workspace]
[package]
name="vm-capture"
version="0.1.0"
edition="2024"
[dependencies]
bytes="=1.12.1"
hashbrown="=0.17.2"
"#,
	)
	.unwrap();
	std::fs::write(
		dir.join("build.rs"),
		r#"fn main() { println!("cargo::rustc-env=VM_TEST_VALUE=from-script"); }"#,
	)
	.unwrap();
	std::fs::write(
		dir.join("src/lib.rs"),
		r#"#[test]
fn captured() {
	assert!(cfg!(vm_config));
	assert!(env!("CARGO_PKG_NAME") == "vm-capture");
	assert!(option_env!("VM_TEST_VALUE") == Some("from-script"));
    use bytes::{Buf, BufMut, Bytes, BytesMut};
    let mut b = BytesMut::new();
    b.put_u8(1);
    b.extend_from_slice(&[2,3,4]);
    let mut packet = b.freeze();
    let saved = packet.clone();
    packet.advance(1);
    assert_eq!(packet.split_to(2).chunk(), &[2,3]);
    assert_eq!(packet.remaining(), 1);
    assert_eq!(saved.chunk(), Bytes::from_static(&[1,2,3,4]).chunk());
    let mut map = hashbrown::HashMap::new();
    map.insert(7u32, 3);
    assert_eq!(map.get(&7), Some(&3));
    let mut set = hashbrown::HashSet::new();
    assert!(set.insert(8u32));
    assert!(!set.insert(8));
    assert!(set.contains(&8));
    let mut table = hashbrown::HashTable::new();
    if let hashbrown::hash_table::Entry::Vacant(slot) = table.entry(1, |_: &u32| false, |_| 1) {
        slot.insert(7);
    }
    assert_eq!(table.find(1, |_| table.find(1, |_| true).is_some()), Some(&7));
}

#[test]
#[should_panic(expected = "cannot advance past `remaining`: 3 <= 2")]
fn captured_advance() {
    use bytes::{Buf, Bytes};
    Bytes::from_static(b"ab").advance(3);
}

#[test]
#[should_panic(expected = "split_to out of bounds: 4 <= 2")]
fn captured_split() {
    let _ = bytes::BytesMut::from(&b"ab"[..]).split_to(4);
}

#[test]
#[should_panic(expected = "split_to out of bounds: 3 <= 2")]
fn captured_copy() {
    use bytes::{Buf, Bytes};
    let _ = Bytes::from_static(b"ab").copy_to_bytes(3);
}"#,
	)
	.unwrap();
	let mut cmd = Command::new("cargo");
	cmd.current_dir(dir)
		.env_remove("RUSTC_WORKSPACE_WRAPPER")
		.env_remove("CARGO_BUILD_WARNINGS")
		.env_remove("RUSTFLAGS")
		.env_remove("CARGO_ENCODED_RUSTFLAGS");
	assert!(run(cmd.args(["test", "--lib"])).contains("4 passed"));
	for args in [
		&["check", "--save-args", "args.json"][..],
		&["test"],
		&["test", "--yolo", "--args-file", "args.json"],
		&["test", "--yolo", "--prove", "--args-file", "args.json"],
		&["test", "capt", "--args-file", "args.json", "captured", "--skip", "slow"],
	] {
		let text = run(Command::new(env!("CARGO_BIN_EXE_rust2-vm"))
			.current_dir(dir)
			.env_remove("RUSTFLAGS")
			.env_remove("CARGO_ENCODED_RUSTFLAGS")
			.args(args));
		assert!(text.contains("pass tests=4"), "{text}");
	}
}

fn prepare(args: &Path) -> String {
	capture_environment(&PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("capture"));
	let dir = PathBuf::from(std::env::var_os("CARGO_MANIFEST_DIR").unwrap()).join("../../ts/fixtures/codec");
	let native = run(Command::new("cargo")
		.current_dir(&dir)
		.env_remove("RUSTC_WORKSPACE_WRAPPER")
		.env_remove("CARGO_BUILD_WARNINGS")
		.args(["test", "--locked", "--lib", "--", "--test-threads=1"]));
	run(Command::new(env!("CARGO_BIN_EXE_rust2-vm"))
		.current_dir(&dir)
		.args(["check", "--save-args"])
		.arg(args));
	native
}

#[test]
#[ignore = "just driver test builds both Cargo graphs before nextest"]
fn prebuild() {
	let dir = PathBuf::from(std::env::var_os("RUST2_VM_PREBUILT").unwrap());
	let native = prepare(&dir.join("args.json"));
	std::fs::write(dir.join("native"), native).unwrap();
}

#[test]
fn codec() {
	let (args, native) = if let Some(dir) = std::env::var_os("RUST2_VM_PREBUILT") {
		let dir = PathBuf::from(dir);
		(
			dir.join("args.json"),
			std::fs::read_to_string(dir.join("native")).unwrap(),
		)
	} else {
		let args = std::env::temp_dir().join(format!("rust2-vm-codec-{}.json", std::process::id()));
		let native = prepare(&args);
		(args, native)
	};
	let outcomes: Vec<_> = native
		.lines()
		.filter_map(|line| {
			let case = line.strip_prefix("test ")?.strip_suffix(" ... ok")?;
			let name = case.trim_end_matches(" - should panic");
			Some(serde_json::json!({"name":name,"result":"pass","should_panic":name!=case}))
		})
		.collect();
	assert_eq!(outcomes.len(), 8, "{native}");
	assert!(native.contains("test::truncated - should panic ... ok"), "{native}");
	for (options, tier) in [
		(&["--args-file"][..], "mir"),
		(&["--yolo", "--args-file"], "yolo"),
		(&["--yolo", "--prove", "--args-file"], "mir"),
	] {
		let output = run(Command::new(env!("CARGO_BIN_EXE_rust2-vm"))
			.args(["test", "--json"])
			.args(options)
			.arg(&args));
		let report: serde_json::Value = serde_json::from_str(&output).unwrap();
		assert_eq!(
			report,
			serde_json::json!({"tier":tier,"tests":8,"result":"pass","outcomes":outcomes,"error":null})
		);
	}
	std::fs::remove_file(args).unwrap();
}
