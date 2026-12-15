//! Native Serde and the driver compile the same private definitions from moq-json.
#[path = "../data/moq-json/op.rs"]
mod op;

use super::{Command, Direction, Lock, Schema, Shape, Value, fs, json};
use op::{Header, Op};
use serde::{Serialize, de::DeserializeOwned};

const SOURCE: &str = include_str!("../data/moq-json/op.rs");
const LOCK: &str = include_str!("../data/moq-json/wire.json");

fn frames<T: DeserializeOwned + Serialize>(lock: &Lock, name: &str, parameter: Shape, samples: &[Value]) {
	let root = Shape::Reference(format!("moq_json::window::op::{name}"), vec![parameter]);
	let accepts = |direction, value: &Value| {
		Schema {
			types: &lock[&direction],
			direction,
			bindings: None,
		}
		.validate_shape(value, &root)
	};

	for sample in samples {
		let decoded = serde_json::from_str::<T>(&sample.to_string());
		assert_eq!(
			accepts(Direction::Input, sample),
			decoded.is_ok(),
			"{name} input {sample}"
		);
		// Both frames round-trip every emitted value. Unknown keys, positional
		// headers and explicit start:null therefore belong only to the reader.
		let emitted = decoded.ok().map(|frame| serde_json::to_value(frame).unwrap());
		if let Some(value) = &emitted {
			assert!(accepts(Direction::Output, value), "{name} output {value}");
		}
		assert_eq!(
			accepts(Direction::Output, sample),
			emitted.as_ref() == Some(sample),
			"{name} output {sample}"
		);
	}
}

#[test]
fn window_frames() {
	let lock = serde_json::from_str(LOCK).unwrap();
	let byte = Shape::Scalar("u8".into());
	frames::<Header<u8>>(
		&lock,
		"Header",
		byte.clone(),
		&[
			json!({"offset":0,"records":[]}),
			json!({"offset":u64::MAX,"start":null,"records":[0]}),
			json!({"offset":3,"start":4,"records":[255]}),
			json!({"offset":0,"records":[],"future":true}),
			json!([3, null, [255]]),
			json!([3, 4, []]),
			json!([3, []]),
			json!([3, 4, [], 1]),
			json!({"records":[]}),
			json!({"offset":1}),
			json!({"offset":-1,"records":[]}),
			json!({"offset":0,"start":false,"records":[]}),
			json!({"offset":0,"records":[256]}),
		],
	);
	frames::<Op<u8>>(
		&lock,
		"Op",
		byte,
		&[
			json!({"push":255}),
			json!({"pop":u64::MAX}),
			json!({"push":256}),
			json!({"pop":-1}),
			json!({"push":null}),
			json!({"Push":1}),
			json!({"pop":1,"push":2}),
			json!("push"),
			json!({}),
		],
	);
	let optional = Shape::Nullable(Box::new(Shape::Scalar("string".into())));
	frames::<Header<Option<String>>>(
		&lock,
		"Header",
		optional.clone(),
		&[json!({"offset":0,"records":[null,"hello"]}), json!([0, null, [3]])],
	);
	frames::<Op<Option<String>>>(
		&lock,
		"Op",
		optional,
		&[json!({"push":null}), json!({"push":"hello"}), json!({"push":1})],
	);
}

// Run the edit matrix on the exact source of the private roots without
// rebuilding the networking stack for every mutation.
#[test]
fn window_lock() {
	let tmp = tempfile::tempdir().unwrap();
	let dir = tmp.path();
	fs::write(
		dir.join("Cargo.toml"),
		r#"[package]
name="moq-json"
version="0.0.0"
edition="2024"
[workspace]
[lib]
path="lib.rs"
[dependencies]
serde={version="1",features=["derive"]}
"#,
	)
	.unwrap();
	fs::create_dir(dir.join("window")).unwrap();
	fs::write(dir.join("lib.rs"), "mod window { mod op; }").unwrap();
	let src = dir.join("window/op.rs");
	fs::write(&src, SOURCE).unwrap();
	let file = dir.join("wire.json");
	let run = |action: &str, ok| {
		let out = Command::new(env!("CARGO_BIN_EXE_rust2-wire"))
			.current_dir(dir)
			.env(
				"CARGO_TARGET_DIR",
				std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join("wire-moq"),
			)
			.args([action, "--", "--offline", "--lib"])
			.output()
			.unwrap();
		let err = String::from_utf8(out.stderr).unwrap();
		assert_eq!(out.status.success(), ok, "{err}");
		err
	};
	let expected = LOCK.replace("\r\n", "\n");
	for action in ["lock", "lock", "check"] {
		run(action, true);
		assert_eq!(fs::read_to_string(&file).unwrap(), expected);
	}

	for (codec, broken, other) in [("deserialize", "Input", "Output"), ("serialize", "Output", "Input")] {
		let edited = SOURCE
			.replace("Push(T)", &format!(r#"#[serde(rename({codec} = "append"))] Push(T)"#))
			.replace(
				"pub offset:",
				&format!(r#"#[serde(rename({codec} = "base"))] pub offset:"#),
			);
		let incompatible = || {
			let err = run("check", false);
			for name in ["Op", "Header"] {
				assert!(
					err.contains("op.rs:")
						&& err.contains(&format!("{name} {broken}"))
						&& !err.contains(&format!("{name} {other}")),
					"{err}"
				);
			}
		};
		fs::write(&src, edited).unwrap();
		incompatible();
		run("lock", true);
		fs::write(&src, SOURCE).unwrap();
		incompatible();
		fs::write(&file, &expected).unwrap();
	}

	// Every object key and value stays the same, only array input changes.
	let moved = SOURCE
		.replace("pub offset: u64,", "")
		.replace("pub records: Vec<T>,", "pub records: Vec<T>, pub offset: u64,");
	fs::write(&src, moved).unwrap();
	let err = run("check", false);
	assert!(err.contains("Header Input") && !err.contains("Header Output"), "{err}");

	// Both edits accept the old objects. Only a default lets Serde read a
	// three-element array when the trailing Option slot is absent.
	let added = SOURCE.replace("pub records: Vec<T>,", "pub records: Vec<T>, pub extra: Option<u8>,");
	fs::write(&src, &added).unwrap();
	let err = run("check", false);
	assert!(err.contains("Header Input") && !err.contains("Header Output"), "{err}");
	fs::write(&src, added.replace("pub extra:", "#[serde(default)] pub extra:")).unwrap();
	run("check", true);
}
