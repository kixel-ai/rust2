//! Exercise the installed command protocol, including Cargo freshness on repeated runs.
#[path = "data/contract.rs"]
pub mod contract;
use contract::*;
use rust2_wire::{Direction, Lock, Shape, Tag};
use serde_json::json;
use std::{fs, process::Command};

#[test]
fn lock_and_check() {
	let tmp = tempfile::tempdir().unwrap();
	let dir = tmp.path();
	fs::create_dir(dir.join("src")).unwrap();
	fs::write(
		dir.join("Cargo.toml"),
		r#"[package]
name="fixture"
version="0.0.0"
edition="2024"
[workspace]
members=["dep"]
[dependencies]
serde={version="1",features=["derive"]}
serde_json="1"
dep={path="dep"}
hex={version="0.4.3",features=["serde"]}
serde_with={version="3.25.0",default-features=false,features=["alloc","base64","hex","macros"]}
"#,
	)
	.unwrap();
	fs::create_dir_all(dir.join("dep/src")).unwrap();
	fs::write(
		dir.join("dep/Cargo.toml"),
		r#"[package]
name="dep"
version="0.0.0"
edition="2024"
[dependencies]
serde={version="1",features=["derive"]}
"#,
	)
	.unwrap();
	fs::write(
		dir.join("dep/src/lib.rs"),
		r#"#[derive(serde::Serialize)] pub struct Nested { #[serde(rename="wire")] pub field: bool }"#,
	)
	.unwrap();
	let src = dir.join("src/lib.rs");
	let fixture =
		include_str!("data/contract.rs").to_owned() + "\n#[derive(Serialize)] pub struct Root(pub dep::Nested);";
	fs::write(&src, &fixture).unwrap();
	let invoke = |action: &str, extra: &[&str], ok: bool| {
		let out = Command::new(env!("CARGO_BIN_EXE_rust2-wire"))
			.current_dir(dir)
			.env(
				"CARGO_TARGET_DIR",
				std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join("wire-fixture"),
			)
			.args([action, "--", "--offline"])
			.args(extra)
			.output()
			.unwrap();
		let err = String::from_utf8_lossy(&out.stderr).into_owned();
		assert_eq!(out.status.success(), ok, "{err}");
		err
	};
	let run = |action: &str, ok: bool| invoke(action, &[], ok);
	run("lock", true);
	let file = dir.join("wire.json");
	let first = fs::read(&file).unwrap();
	run("lock", true);
	assert_eq!(first, fs::read(&file).unwrap());
	let lock: Lock = serde_json::from_slice(&first).unwrap();
	let output = &lock[&Direction::Output];
	let input = &lock[&Direction::Input];
	let json: serde_json::Value = serde_json::from_slice(&first).unwrap();
	assert_eq!(
		serde_json::to_value(Webhook::Custom(json!({"a":1}))).unwrap(),
		json!({"kind":"Custom","a":1})
	);
	for types in [input, output] {
		assert!(matches!(&types["fixture::TransparentDigest"].shape,Shape::Encoded{encoding,..} if encoding=="hex"));
	}
	let encoded = serde_json::to_value(r#type::Encodings {
		hex: vec![255],
		base64: vec![255],
	})
	.unwrap();
	assert_eq!(encoded, json!({"hex":"ff","base64":"/w=="}));
	for types in [input, output] {
		let Shape::Record(fields) = &types["fixture::type::Encodings"].shape else {
			panic!()
		};
		for name in ["hex", "base64"] {
			let Shape::Encoded { encoding, .. } = &fields.fields[name].value else {
				panic!()
			};
			assert!(encoding.starts_with(&format!("serde_with::{name}::")), "{encoding}");
		}
	}
	for name in ["fixture::Rate", "fixture::Count"] {
		assert_eq!(json["Output"][name]["shape"], json!({"Into":{"Scalar":"u64"}}));
	}
	assert_eq!(
		json["Input"]["fixture::Count"]["shape"],
		json!({"From":{"Scalar":"u64"}})
	);
	for graph in [input, output] {
		assert_eq!(graph["fixture::Positive"].shape, Shape::Scalar("NonZero<u64>".into()));
	}
	assert!(serde_json::from_value::<Positive>(json!(0)).is_err());
	assert_eq!(
		serde_json::to_value(serde_json::from_value::<Positive>(json!(1)).unwrap()).unwrap(),
		json!(1)
	);
	assert_eq!(
		input["fixture::Rate"].shape,
		Shape::TryFrom(Box::new(Shape::Scalar("u64".into())))
	);
	assert!(serde_json::from_value::<Rate>(json!(0)).is_err());
	assert!(serde_json::from_value::<Rate>(json!(1_u64 << 53)).is_err());
	for value in [1, (1_u64 << 53) - 1] {
		let encoded = serde_json::to_value(Rate(value)).unwrap();
		assert_eq!(encoded, json!(value));
		assert_eq!(serde_json::from_value::<Rate>(encoded).unwrap().0, value);
	}
	for value in [0, u64::MAX] {
		let encoded = serde_json::to_value(Count(value)).unwrap();
		assert_eq!(encoded, json!(value));
		assert_eq!(serde_json::from_value::<Count>(encoded).unwrap().0, value);
	}

	assert_eq!(
		serde_json::from_value::<Request<Limit>>(json!({})).unwrap().limit.0,
		None
	);
	assert_eq!(
		serde_json::from_value::<Request<CheckedLimit>>(json!({}))
			.unwrap()
			.limit
			.0,
		None
	);
	assert!(serde_json::from_value::<Request<PlainLimit>>(json!({})).is_err());
	assert!(serde_json::from_value::<Request<PlainLimit>>(json!({"limit": null})).is_ok());
	fs::write(
		&src,
		fixture
			.replace(r#"#[serde(from = "Option<u64>")]"#, "")
			.replace(r#"#[serde(try_from = "Option<u64>")]"#, ""),
	)
	.unwrap();
	let err = run("check", false);
	for name in ["fixture::Limit Input", "fixture::CheckedLimit Input"] {
		assert!(err.contains(name), "{err}");
	}
	fs::write(&src, &fixture).unwrap();

	// Use the actual extracted definitions as earlier versions of the same root.
	let mut previous = json.clone();
	for before in ["fixture::Id", "fixture::Count"] {
		previous["Input"]["fixture::Rate"] = json["Input"][before].clone();
		fs::write(&file, serde_json::to_vec(&previous).unwrap()).unwrap();
		let err = run("check", false);
		assert!(
			err.contains("src/lib.rs:") && err.contains("Rate Input") && !err.contains("Rate Output"),
			"{err}"
		);
	}
	previous = json.clone();
	for now in ["fixture::Id", "fixture::Count"] {
		previous["Input"][now] = json["Input"]["fixture::Rate"].clone();
	}
	previous["Output"]["fixture::Id"] = json["Output"]["fixture::Rate"].clone();
	fs::write(&file, serde_json::to_vec(&previous).unwrap()).unwrap();
	run("check", true);
	fs::write(&file, &first).unwrap();
	let Shape::Enum(Tag::Internal(key), events) = &output["fixture::Event"].shape else {
		panic!()
	};
	let event = serde_json::to_value(Event::Start { stream_id: 2 }).unwrap();
	let Shape::Record(start) = &events.variants[event[key].as_str().unwrap()] else {
		panic!()
	};
	assert_eq!(event[start.fields.keys().next().unwrap()], json!(2));
	assert_eq!(events.other.as_deref(), Some("Unknown"));
	assert!(matches!(
		serde_json::from_value::<Event>(json!({"type":"future"})).unwrap(),
		Event::Unknown
	));
	let Shape::Newtype(number) = &output["fixture::Signed"].shape else {
		panic!()
	};
	assert_eq!(**number, Shape::Scalar("i16".into()));
	assert_eq!(serde_json::to_value(Signed(-1)).unwrap(), json!(-1));
	let Shape::Record(dep) = &output["dep::Nested"].shape else {
		panic!()
	};
	assert!(dep.fields.contains_key("wire"));
	let Shape::Enum(Tag::Adjacent { tag, content, .. }, ops) = &output["fixture::Op"].shape else {
		panic!()
	};
	let Shape::Flatten(header, flatten) = &output["fixture::Header"].shape else {
		panic!()
	};
	let Shape::Flatten(reader, _) = &input["fixture::Header"].shape else {
		panic!()
	};
	let Shape::Record(extra) = &output["fixture::Extra"].shape else {
		panic!()
	};
	assert_eq!(flatten.len(), 1);
	assert!(reader.fields["start"].aliases.contains("old"));
	assert!(!reader.fields["end"].required);
	for start in [None, Some(3)] {
		let op = Op::Push(Header {
			first_record: 7,
			start,
			end: None,
			extra: Extra { offset: 2 },
		});
		let payload = serde_json::to_value(&op).unwrap();
		assert!(ops.variants.contains_key(payload[tag].as_str().unwrap()));
		let body = &payload[content];
		for (name, field) in header.fields.iter().chain(&extra.fields) {
			assert_eq!(body.get(name).is_some(), field.required || start.is_some());
		}
		assert_eq!(body["end"], json!(null));
		assert!(matches!(header.fields["end"].value, Shape::Nullable(_)));
		assert_eq!(serde_json::from_value::<Op>(payload).unwrap(), op);
	}
	assert_eq!(serde_json::to_value(Id(5)).unwrap(), json!(5));
	assert_eq!(output["fixture::Id"].shape, Shape::Scalar("u64".into()));
	let Shape::Untagged(alternatives) = &output["fixture::Either"].shape else {
		panic!()
	};
	assert_eq!(
		alternatives,
		&["string", "u32"].map(|name| Shape::Newtype(Box::new(Shape::Scalar(name.into()))))
	);
	for value in [Either::Number(4), Either::Text("4".into())] {
		let json = serde_json::to_value(value).unwrap();
		let decoded = serde_json::from_value::<Either>(json.clone()).unwrap();
		assert_eq!(matches!(decoded, Either::Number(_)), json.is_number());
	}
	assert!(
		matches!(&output["fixture::Algorithm"].shape,Shape::Enum(Tag::External,t) if t.variants.contains_key("hS256"))
	);
	assert_eq!(serde_json::from_value::<Pair>(json!([1])).unwrap().1, 0);
	assert_eq!(serde_json::from_value::<TaggedStruct>(json!({"id":1})).unwrap().id, 1);
	assert!(serde_json::from_value::<Adjacent>(json!({"kind":"Push","data":7})).is_err());
	assert!(serde_json::from_value::<Event>(json!({"type":"Future"})).is_ok());
	assert!(serde_json::from_value::<Op>(json!({"kind":"pop","data":1,"extra":true})).is_ok());
	let digest = serde_json::to_value(Digest { bytes: [0; 16] }).unwrap();
	assert!(<[u8; 32] as hex::FromHex>::from_hex(digest["bytes"].as_str().unwrap()).is_err());
	assert!(serde_json::from_value::<OpenMap>(json!({"label":"text"})).is_ok());
	let changed = fixture
		.replace("from = \"Bits\", into = \"Bits\"", "from = \"u32\", into = \"String\"")
		.replace("struct OpenMap {", "struct OpenMap { pub label: Option<u32>,")
		.replace(", skip_serializing_if = \"Option::is_none\"", "")
		.replace("#[serde(default)] pub u32", "pub u32")
		.replace("[u8; 16]", "[u8; 32]")
		.replace("enum Adjacent {", "enum Adjacent { Push(u64),")
		.replace("enum Event {", "enum Event { Future { required: bool },")
		.replace(
			"content = \"data\", rename_all",
			"content = \"data\", deny_unknown_fields, rename_all",
		);
	fs::write(
		&src,
		changed
			+ r#"
impl From<u32> for Count { fn from(value: u32) -> Self { Self(value.into()) } }
impl From<Count> for String { fn from(count: Count) -> Self { count.0.to_string() } }
"#,
	)
	.unwrap();
	let errors = run("check", false);
	fs::write(
		&src,
		fixture.replace("pub extra: Extra,", "pub extra: Extra, pub offset: Option<u64>,"),
	)
	.unwrap();
	let collision = run("check", false);
	assert!(
		collision.contains("duplicate flattened key offset") && collision.contains("src/lib.rs:"),
		"{collision}"
	);
	for (key, extra) in [
		(
			"kind",
			r#"#[derive(Serialize)] #[serde(tag="kind")] enum TaggedPayload { Start(Payload) }
        #[derive(Serialize)] struct Payload { kind: Option<String> }"#,
		),
		(
			"id",
			r#"#[derive(Serialize)] struct Envelope<T> { id: u8, #[serde(flatten)] extra: T }
        #[derive(Serialize)] struct Detail { id: Option<u8> }
        #[derive(Serialize)] struct Reply { body: Envelope<Detail> }"#,
		),
	] {
		fs::write(&src, format!("{fixture}\n{extra}")).unwrap();
		let error = run("check", false);
		assert!(
			error.contains(&format!("duplicate flattened key {key}")) && error.contains("src/lib.rs:"),
			"{error}"
		);
	}
	fs::write(
		&src,
		r#"
#[derive(serde::Serialize, serde::Deserialize)]
pub struct Mixed {
    #[serde(serialize_with="hex::serde::serialize", deserialize_with="serialize")]
    value: Vec<u8>,
}
fn serialize<'de,D:serde::Deserializer<'de>>(d:D)->Result<Vec<u8>,D::Error>{
    Ok(vec![<u8 as serde::Deserialize>::deserialize(d)?])
}"#,
	)
	.unwrap();
	let error = run("lock", false);
	assert!(error.contains("unsupported serde adapter serialize"), "{error}");
	fs::write(&src, &fixture).unwrap();
	fs::create_dir(dir.join("src/bin")).unwrap();
	let bin = dir.join("src/bin/build_script_api.rs");
	fs::write(
		&bin,
		r#"
#[derive(serde::Serialize)]
pub enum OnlyOutput { #[serde(deserialize_with="unused")] Item(u8) }
#[derive(serde::Deserialize)]
pub struct OnlyInput(#[serde(skip_serializing_if="unused")] pub u8);
fn main(){}"#,
	)
	.unwrap();
	invoke("lock", &["--all-targets"], true);
	let targets: Lock = serde_json::from_slice(&fs::read(&file).unwrap()).unwrap();
	assert!(targets[&Direction::Input].contains_key("build_script_api::OnlyInput"));
	assert!(targets[&Direction::Output].contains_key("build_script_api::OnlyOutput"));
	fs::remove_file(bin).unwrap();
	fs::write(&file, &first).unwrap();
	invoke("check", &["--all-targets"], true);
	for case in [
		"Count Input",
		"Count Output",
		"Header Output",
		"Pair Input",
		"OpenMap Input key label",
		"Digest Input",
		"Digest Output",
		"Adjacent Output",
		"Event Input",
		"Op Input",
	] {
		assert!(errors.contains(case), "missing {case}: {errors}");
	}
	assert!(matches!(input["fixture::TaggedStruct"].shape, Shape::Record(_)));
	assert_eq!(header.fields["start"].value, Shape::Scalar("u64".into()));
	assert!(matches!(reader.fields["start"].value, Shape::Nullable(_)));
	fs::write(
		&src,
		fixture
			.replace(", deny_unknown_fields", "")
			.replace(
				"enum Input {",
				"enum Input { B { id: u64, #[serde(flatten)] rest: std::collections::BTreeMap<String, String> },",
			)
			.replace("pub extra: Extra,", "pub extra: Extra, pub unrelated: Option<u64>,"),
	)
	.unwrap();
	run("check", true);
	fs::write(&src, fixture.replace("enum Output {", "enum Output { B,")).unwrap();
	let err = run("check", false);
	assert!(err.contains("src/lib.rs:") && err.contains("Added"), "{err}");
	fs::write(
		&src,
		fixture.replace("pub offset: u64,", "pub offset: u64, pub required: bool,"),
	)
	.unwrap();
	let err = run("check", false);
	assert!(err.contains("Input") && err.contains("required"), "{err}");
	fs::write(
		&src,
		format!(
			r#"{fixture}
 #[derive(Serialize)] pub struct Message {{
 #[serde(serialize_with="serialize")] pub data: bool,
 }}
 fn serialize<S:serde::Serializer>(_:&bool,s:S)->Result<S::Ok,S::Error>{{s.serialize_unit()}}
 "#
		),
	)
	.unwrap();
	let err = run("lock", false);
	assert!(
		err.contains("src/lib.rs:") && err.contains("unsupported serde adapter"),
		"{err}"
	);
	fs::write(
		&src,
		format!(
			r#"{fixture}
 pub struct Claims;
 impl serde::Serialize for Claims {{
     fn serialize<S: serde::Serializer>(&self,s:S)->Result<S::Ok,S::Error>{{s.serialize_unit()}}
 }}"#
		),
	)
	.unwrap();
	let err = run("lock", false);
	assert!(
		err.contains("src/lib.rs:") && err.contains("opaque manual") && err.contains("Claims"),
		"{err}"
	);
	fs::write(
		dir.join("dep/src/lib.rs"),
		r#"
#[derive(serde::Serialize)] pub struct Nested { #[serde(rename="wire")] pub field: bool }
pub struct Opaque;
impl<'de> serde::Deserialize<'de> for Opaque {
	fn deserialize<D: serde::Deserializer<'de>>(_: D) -> Result<Self, D::Error> {
		Err(serde::de::Error::custom("opaque"))
	}
}"#,
	)
	.unwrap();
	fs::write(
		&src,
		format!(
			r#"{fixture}
#[derive(Deserialize)]
#[serde(try_from = "dep::Opaque")]
pub struct Checked;
impl TryFrom<dep::Opaque> for Checked {{
	type Error = &'static str;
	fn try_from(_: dep::Opaque) -> Result<Self, Self::Error> {{ Ok(Self) }}
}}"#
		),
	)
	.unwrap();
	let err = run("lock", false);
	assert!(
		err.contains("src/lib.rs:") && err.contains("opaque manual Input codec for dep::Opaque"),
		"{err}"
	);
	assert_eq!(first, fs::read(file).unwrap());
}
