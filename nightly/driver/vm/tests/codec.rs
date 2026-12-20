//! Run the same Cargo test crate through libtest and the checked MIR VM.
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
fn captured_sliding_buffer() {
    use bytes::{Buf, BufMut, Bytes, BytesMut};
    let mut b = BytesMut::with_capacity(32);
    b.put_slice(b"abcdef");
    b.advance(2);
    b.put_slice(b"gh");
    assert_eq!(b.chunk(), b"cdefgh");
    let saved = b.clone();
    let mut head = b.split_to(1);
    b.truncate(3);
    b[0] = b'x';
    head[0] = b'y';
    assert_eq!(saved.chunk(), b"cdefgh");
    assert_eq!(head.chunk(), b"y");
    assert_eq!(b.chunk(), b"xef");
    assert_eq!(Bytes::from(String::from("abc")).chunk(), b"abc");
    assert_eq!(Bytes::from(vec![1,2,3]).chunk(), &[1,2,3]);

    for initial in [7usize, 107, 193] {
        let mut seed = initial;
        let mut data = BytesMut::default();
        let mut model = Vec::new();
        for _ in 0..256 {
            seed = (seed * 251 + 17) % 65521;
            let n = (seed / 8) % (model.len() + 1);
            let op = seed % 8;
            match op {
                0 => data.advance(n),
                1 => {
                    let mut prefix = data.split_to(n);
                    assert_eq!(prefix.chunk(), &model[..n]);
                    prefix.put_u8(42);
                }
                2 => assert_eq!(data.copy_to_bytes(n).chunk(), &model[..n]),
                3 => {
                    data.truncate(n);
                    model.truncate(n);
                }
                4 => {
                    let mut frozen = data.freeze();
                    let saved = frozen.clone();
                    assert_eq!(frozen.copy_to_bytes(n).chunk(), &model[..n]);
                    assert!(saved == Bytes::copy_from_slice(&model));
                    data = BytesMut::from(frozen);
                }
                _ => {
                    let block = [seed as u8, 2, 3, 4, 5];
                    data.put_slice(&block);
                    model.extend_from_slice(&block);
                }
            }
            if op <= 2 || op == 4 {
                model = model[n..].to_vec();
            }
            assert_eq!(data.remaining(), model.len());
            assert_eq!(data.chunk(), model.as_slice());
            let mut index = 0;
            for byte in &data {
                assert_eq!(*byte, model[index]);
                index += 1;
            }
            assert_eq!(index, model.len());
        }
    }
}

#[test]
#[should_panic(expected = "capacity overflow")]
fn captured_capacity() {
    let _ = bytes::BytesMut::with_capacity(usize::MAX);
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
	assert!(run(cmd.args(["test", "--lib"])).contains("6 passed"));
	for args in [
		&["check"][..],
		&["test"],
		&["test", "capt", "captured", "--skip", "slow"],
	] {
		let text = run(Command::new(env!("CARGO_BIN_EXE_rust2-vm"))
			.current_dir(dir)
			.env_remove("RUSTFLAGS")
			.env_remove("CARGO_ENCODED_RUSTFLAGS")
			.args(args));
		assert!(text.contains("pass tests=6"), "{text}");
	}
}

fn prepare() -> String {
	capture_environment(&PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("capture"));
	let dir = PathBuf::from(std::env::var_os("CARGO_MANIFEST_DIR").unwrap()).join("../../ts/fixtures/codec");
	let native = run(Command::new("cargo")
		.current_dir(&dir)
		.env_remove("RUSTC_WORKSPACE_WRAPPER")
		.env_remove("CARGO_BUILD_WARNINGS")
		.args(["test", "--locked", "--lib", "--", "--test-threads=1"]));
	run(Command::new(env!("CARGO_BIN_EXE_rust2-vm"))
		.current_dir(&dir)
		.arg("check"));
	native
}

#[test]
#[ignore = "just driver test builds both Cargo graphs before nextest"]
fn prebuild() {
	let dir = PathBuf::from(std::env::var_os("RUST2_VM_PREBUILT").unwrap());
	let native = prepare();
	std::fs::write(dir.join("native"), native).unwrap();
}

#[test]
fn codec() {
	let native = if let Some(dir) = std::env::var_os("RUST2_VM_PREBUILT") {
		std::fs::read_to_string(PathBuf::from(dir).join("native")).unwrap()
	} else {
		prepare()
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
	let output = run(Command::new(env!("CARGO_BIN_EXE_rust2-vm"))
		.args(["test", "--json"])
		.current_dir(PathBuf::from(std::env::var_os("CARGO_MANIFEST_DIR").unwrap()).join("../../ts/fixtures/codec")));
	let report: serde_json::Value = serde_json::from_str(&output).unwrap();
	assert_eq!(
		report,
		serde_json::json!({"tier":"mir","tests":8,"result":"pass","outcomes":outcomes,"error":null})
	);
}
