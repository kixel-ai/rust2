//! Exercise the installed command protocol, including Cargo freshness on repeated runs.
#[path = "lock/auth.rs"]
mod auth;
#[path = "data/contract.rs"]
pub mod contract;
#[path = "lock/ecosystem.rs"]
mod ecosystem;
#[path = "lock/hang.rs"]
mod hang;
#[path = "lock/moq.rs"]
mod moq;
use contract::*;
use rust2_wire::{Definition, Direction, Lock, Shape, Tag};
use serde_json::{Value, json};
use std::collections::{BTreeMap, BTreeSet};
use std::{fs, process::Command};

type Definitions = BTreeMap<String, Definition>;

struct Schema<'a> {
	types: &'a Definitions,
	direction: Direction,
	// Type arguments are interpreted in the scope of the referring definition.
	bindings: Option<(&'a [String], &'a [Shape], &'a Schema<'a>)>,
}

impl Schema<'_> {
	fn validate_shape(&self, value: &Value, shape: &Shape) -> bool {
		self.validate(Some(value), shape)
	}

	// A missing key reaches deserialize_option through From, but a newtype
	// requests deserialize_newtype_struct first and rejects the missing key.
	fn validate(&self, value: Option<&Value>, shape: &Shape) -> bool {
		match shape {
			Shape::Reference(name, args) => {
				let def = &self.types[name];
				assert_eq!(def.parameters.len(), args.len());
				return Schema {
					bindings: Some((&def.parameters, args, self)),
					..*self
				}
				.validate(value, &def.shape);
			}
			Shape::Parameter(name) => {
				let (params, args, parent) = self.bindings.unwrap();
				return parent.validate(value, &args[params.iter().position(|p| p == name).unwrap()]);
			}
			Shape::From(inner) | Shape::TryFrom(inner) => return self.validate(value, inner),
			_ => {}
		}
		let input = self.direction == Direction::Input;
		let Some(v) = value else {
			return input && matches!(shape, Shape::Nullable(_));
		};
		let check = |v: &Value, s: &Shape| self.validate_shape(v, s);
		match shape {
			Shape::Reference(..) | Shape::Parameter(_) | Shape::From(_) | Shape::TryFrom(_) => unreachable!(),
			Shape::Ignored => input,
			Shape::Checked { predicate, value } if predicate == "rsa-private-all-or-none-no-oth" => {
				v.get("oth").is_none()
					&& (["d", "p", "q", "dp", "dq", "qi"].iter().all(|k| v.get(k).is_none()) || check(v, value))
			}
			Shape::Checked { predicate, value } if predicate.starts_with("hang-") => {
				check(v, value) && hang::predicate(v, predicate)
			}
			Shape::Checked { predicate, value } => check(v, value) && auth::predicate(v, predicate),
			Shape::Unit => v.is_null(),
			Shape::Newtype(inner) | Shape::Into(inner) => check(v, inner),
			Shape::Nullable(inner) => v.is_null() || check(v, inner),
			Shape::Scalar(name) => scalar(v, name),
			Shape::Sequence(item) | Shape::Array(item, _) => v.as_array().is_some_and(|items| {
				!matches!(shape, Shape::Array(_, n) if *n != items.len() as u64) && items.iter().all(|v| check(v, item))
			}),
			Shape::Tuple { items, required } => v.as_array().is_some_and(|values| {
				(*required..=items.len()).contains(&values.len())
					&& values.iter().zip(items).all(|(v, item)| check(v, item))
			}),
			Shape::Map(key, item) => v
				.as_object()
				.is_some_and(|map| map.iter().all(|(k, v)| check(&json!(k), key) && check(v, item))),
			Shape::Encoded { encoding, bytes } => {
				let Some(text) = v.as_str() else { return false };
				let decoded = if encoding == "utf8" {
					Some(text.as_bytes().to_vec())
				} else if encoding == "hex-lower" {
					if text.bytes().any(|b| b.is_ascii_uppercase()) {
						return false;
					}
					hex::decode(text).ok()
				} else if encoding == "hex" || encoding.starts_with("serde_with::hex::Hex<") {
					hex::decode(text).ok()
				} else if encoding.starts_with("serde_with::base64::Base64<") {
					<serde_with::base64::Base64 as serde_with::DeserializeAs<Vec<u8>>>::deserialize_as(v).ok()
				} else {
					panic!("untested encoding {encoding}")
				};
				decoded.is_some_and(|data| check(&json!(data), bytes))
			}
			Shape::Record(record) | Shape::Flatten(record, _) => {
				if let (rust2_wire::Layout::ObjectOrArray { fields, required }, Value::Array(values)) =
					(&record.layout, v)
				{
					return (*required..=fields.len()).contains(&values.len())
						&& values
							.iter()
							.zip(fields)
							.all(|(v, key)| check(v, &record.fields[key].value));
				}
				let Some(mut rest) = v.as_object().cloned() else {
					return false;
				};
				for (name, field) in &record.fields {
					let mut values = std::iter::once(name)
						.chain(&field.aliases)
						.filter_map(|k| rest.remove(k));
					let first = values.next();
					if values.next().is_some()
						|| first.is_none() && field.required && matches!(field.value, Shape::Nullable(_))
						|| (first.is_some() || field.required) && !self.validate(first.as_ref(), &field.value)
					{
						return false;
					}
				}
				if let Shape::Flatten(_, fields) = shape {
					// Project each required or optional flattened writer onto its own keys.
					if !input
						&& fields.len() > 1
						&& fields.iter().all(|field| matches!(field.value, Shape::Reference(..)))
					{
						for field in fields {
							let Shape::Reference(name, _) = &field.value else {
								unreachable!()
							};
							let Shape::Record(part) = &self.types[name].shape else {
								panic!("{name}")
							};
							let keys = part
								.fields
								.keys()
								.filter_map(|k| rest.remove(k).map(|v| (k.clone(), v)))
								.collect::<serde_json::Map<_, _>>();
							if (field.required || !keys.is_empty()) && !check(&Value::Object(keys), &field.value) {
								return false;
							}
						}
						return rest.is_empty();
					}
					let rest = Value::Object(rest);
					return fields.iter().all(|field| match &field.value {
						// Serde's flat-map deserializer treats a failed option as None.
						Shape::Nullable(inner) => input || rest.as_object().unwrap().is_empty() || check(&rest, inner),
						other => check(&rest, other),
					});
				}
				(input && !record.deny_unknown_fields) || rest.is_empty()
			}
			Shape::Union(items) => items.iter().any(|item| check(v, item)),
			Shape::Untagged(items) => items.iter().any(|item| check(v, item)),
			Shape::Enum(tag, variants) => {
				let variant = |name: &str| {
					variants.variants.get(name).or_else(|| {
						variants
							.other
							.as_ref()
							.filter(|_| input)
							.map(|other| &variants.variants[other])
					})
				};
				match tag {
					Tag::External => {
						if let Some(name) = v.as_str() {
							return matches!(variant(name), Some(Shape::Unit));
						}
						let Some(obj) = v.as_object().filter(|o| o.len() == 1) else {
							return false;
						};
						let (name, data) = obj.iter().next().unwrap();
						variant(name).is_some_and(|s| (input || *s != Shape::Unit) && check(data, s))
					}
					Tag::Internal(key) => {
						if input && let Value::Array(items) = v {
							let [Value::String(name), rest @ ..] = items.as_slice() else {
								return false;
							};
							return match variant(name) {
								Some(Shape::Unit) => rest.is_empty(),
								Some(s) => check(&Value::Array(rest.to_vec()), s),
								None => false,
							};
						}
						let Some(mut body) = v.as_object().cloned() else {
							return false;
						};
						let Some(Value::String(name)) = body.remove(key) else {
							return false;
						};
						match variant(&name) {
							Some(Shape::Unit) => input || body.is_empty(),
							Some(s) => check(&Value::Object(body), s),
							None => false,
						}
					}
					Tag::Adjacent {
						tag,
						content,
						deny_unknown_fields,
					} => {
						let Some(obj) = v.as_object() else { return false };
						if (!input || *deny_unknown_fields) && obj.keys().any(|k| k != tag && k != content) {
							return false;
						}
						let Some(s) = obj.get(tag).and_then(Value::as_str).and_then(variant) else {
							return false;
						};
						match obj.get(content) {
							Some(data) => (input || *s != Shape::Unit) && check(data, s),
							None => *s == Shape::Unit,
						}
					}
				}
			}
		}
	}
}

fn scalar(value: &Value, name: &str) -> bool {
	if let Some(inner) = name.strip_prefix("NonZero<").and_then(|s| s.strip_suffix('>')) {
		return value.as_i64() != Some(0) && scalar(value, inner);
	}
	match name {
		"serde_json::value::Value" => true,
		name if name.starts_with("hang-") || name.starts_with("kixel-") => hang::scalar(value, name),
		"socket-address" => value
			.as_str()
			.is_some_and(|s| s.parse::<std::net::SocketAddr>().is_ok()),
		"duration-seconds-f64" => value
			.as_f64()
			.is_some_and(|s| std::time::Duration::try_from_secs_f64(s).is_ok()),
		"base64url-unpadded" | "base64url-nonempty" => {
			use serde_with::{
				DeserializeAs,
				base64::{Base64, UrlSafe},
				formats::Unpadded,
			};
			value.as_str().is_some_and(|s| {
				if name == "base64url-nonempty" {
					!s.is_empty()
				} else {
					!s.contains('=')
				}
			}) && <Base64<UrlSafe, Unpadded> as DeserializeAs<Vec<u8>>>::deserialize_as(value).is_ok()
		}
		"unix-seconds-wall" | "unix-seconds-rounded" => auth::scalar(value, name),
		name if name.starts_with("moq-") => auth::scalar(value, name),
		"string" => value.is_string(),
		"bool" => value.is_boolean(),
		"char" => value.as_str().is_some_and(|s| s.chars().count() == 1),
		"f32" | "f64" => value.is_number(),
		"usize" | "u64" | "u128" => value.is_u64(),
		"isize" | "i64" => value.is_i64(),
		"i128" => value.is_i64() || value.is_u64(),
		"u8" | "u16" | "u32" => value
			.as_u64()
			.is_some_and(|n| n < 1u64 << name[1..].parse::<u32>().unwrap()),
		"i8" | "i16" | "i32" => {
			let bound = 1i64 << (name[1..].parse::<u32>().unwrap() - 1);
			value.as_i64().is_some_and(|n| (-bound..bound).contains(&n))
		}
		_ => ecosystem::scalar(value, name),
	}
}

fn differential(lock: &Lock) {
	let mut remaining: BTreeSet<_> = lock
		.iter()
		.flat_map(|(direction, types)| {
			types
				.keys()
				.filter(|name| name.starts_with("fixture::") && *name != "fixture::Root")
				.map(|name| (*direction, name.clone()))
		})
		.collect();
	let mut validate = |direction, name: &str, args: Vec<Shape>, value: &Value| {
		let name = format!("fixture::{name}");
		remaining.remove(&(direction, name.clone()));
		Schema {
			types: &lock[&direction],
			direction,
			bindings: None,
		}
		.validate_shape(value, &Shape::Reference(name, args))
	};
	// Decode the sample independently. Check the writer against the native
	// serialization, since aliases, defaults and skipped keys need not round-trip.
	macro_rules! cases {
		($mode:ident $ty:ty, $name:expr, $args:expr, [$($good:expr),+], [$($bad:expr),+]) => {{
			for sample in [$($good),+] {
				let decoded = serde_json::from_value::<$ty>(sample.clone()).unwrap();
				assert!(validate(Direction::Input, $name, $args, &sample), "{} input: {sample}", $name);
				cases!(@$mode decoded, $name, $args);
			}
			for sample in [$($bad),+] {
				assert!(serde_json::from_value::<$ty>(sample.clone()).is_err(), "{} native: {sample}", $name);
				assert!(!validate(Direction::Input, $name, $args, &sample), "{} input: {sample}", $name);
				cases!(@$mode invalid sample, $name, $args);
			}
		}};
		(@both $decoded:ident, $name:expr, $args:expr) => {
			let payload = serde_json::to_value($decoded).unwrap();
			assert!(validate(Direction::Output, $name, $args, &payload), "{} output: {payload}", $name);
		};
		(@both invalid $sample:ident, $name:expr, $args:expr) => {
			assert!(!validate(Direction::Output, $name, $args, &$sample), "{} output: {}", $name, $sample);
		};
		(@input $decoded:ident, $name:expr, $args:expr) => {let _ = $decoded;};
		(@input invalid $sample:ident, $name:expr, $args:expr) => {};
		($mode:ident $ty:ident, $good:tt, $bad:tt) => {
			cases!($mode $ty, stringify!($ty), vec![], $good, $bad);
		};
	}
	let reference = |name| vec![Shape::Reference(format!("fixture::{name}"), vec![])];
	cases!(both Delegated<u8>, "Delegated", vec![Shape::Scalar("u8".into())],
 [json!({"request":9}),json!([7])], [json!({"payload":1}),json!({"request":256})]);
	cases!(both Presence, [json!({}), json!({"value":1,"metadata":{"any":[null,false]}})], [json!({"value":null}), json!({"value":-1})]);
	let header = json!({"firstRecord":1,"old":2,"offset":3});
	let missing = json!({"firstRecord":1});
	cases!(both Header<u32>, "Header", vec![Shape::Scalar("u32".into())],
		[header.clone(), json!({"firstRecord":1,"end":null,"offset":3})],
		[missing.clone(), json!({"firstRecord":1,"start":1,"old":2,"offset":3}), json!({"firstRecord":-1,"offset":0})]);
	cases!(both Extra, [json!({"offset":1}), json!([1])], [json!({}), json!([])]);
	cases!(both Op, [json!({"kind":"push","data":header}), json!({"kind":"pop","data":0,"ignored":true})],
		[json!({"kind":"push","data":missing}), json!({"kind":"pop"}), json!({"kind":"future"})]);
	cases!(both Either, [json!("x"), json!(u32::MAX)], [json!(-1), json!(1u64<<32), json!(true)]);
	cases!(both Id, [json!(0)], [json!(null)]);
	cases!(both Algorithm, [json!("hS256"), json!("edDSA")], [json!("HS256")]);
	cases!(input Input, [json!("A")], [json!("B")]);
	cases!(input StrictInput, [json!({"kind":"A"})], [json!({"kind":"A","extra":1})]);
	assert!(validate(
		Direction::Output,
		"Output",
		vec![],
		&serde_json::to_value(Output::A).unwrap()
	));
	assert!(!validate(Direction::Output, "Output", vec![], &json!("B")));
	cases!(both Rate, [json!(1), json!((1u64<<53)-1)], [json!(-1)]);
	cases!(both Count, [json!(0),json!(u64::MAX)], [json!(false)]);
	cases!(both Event, [json!({"type":"Start","streamId":65535}),json!(["Start",1]),json!(["future"]),json!({"type":"future","payload":0})],
		[json!({"type":"Start","streamId":65536}),json!({"type":"Start"}),json!(["Start"]),json!(["future",1])]);
	cases!(both Signed, [json!(-32768),json!(32767)], [json!(-32769),json!(32768)]);
	cases!(input Pair, [json!([1]),json!([1,2])], [json!([]),json!([1,2,3])]);
	let hex = "ff".repeat(16);
	cases!(both Digest, [json!({"bytes":hex})], [json!({"bytes":"ff"}),json!({"bytes":"xx".repeat(16)})]);
	cases!(both TransparentDigest, [json!(hex)], [json!("ff"),json!("zz")]);
	cases!(both r#type::Encodings, "type::Encodings", vec![], [json!({"hex":"ff","base64":"/w=="})],
		[json!({"hex":"f","base64":"AA=="}),json!({"hex":"ff","base64":"!"})]);
	cases!(input TaggedStruct, [json!({"id":1})], [json!({"kind":"TaggedStruct"})]);
	cases!(both Adjacent, [json!({"kind":"A"}),json!({"kind":"future"})], [json!({"kind":"future","data":7})]);
	cases!(input OpenMap, [json!({"key":"value"})], [json!({"key":7}),json!([])]);
	cases!(both Positive, [json!(u64::MAX)], [json!(0),json!(-1)]);
	cases!(input Limit, [json!(null),json!(0)], [json!(-1)]);
	cases!(input CheckedLimit, [json!(null),json!(1)], [json!(true)]);
	cases!(input PlainLimit, [json!(null),json!(0)], [json!("1")]);
	cases!(input MapReader<Presence>, "MapReader", reference("Presence"), [json!({}),json!({"value":1})], [json!([]),json!([1]),json!({"value":null})]);
	cases!(input Request<Limit>, "Request", reference("Limit"), [json!({}),json!({"limit":null})], [json!({"limit":-1})]);
	cases!(input Request<CheckedLimit>, "Request", reference("CheckedLimit"), [json!({})], [json!({"limit":false})]);
	cases!(input Request<PlainLimit>, "Request", reference("PlainLimit"), [json!({"limit":null})], [json!({})]);
	cases!(both Webhook, [json!({"kind":"Custom","a":1}),json!({"kind":"Extra","nested":[true]})],
		[json!({"kind":"Bad"}),json!({})]);
	let token = json!({"token":"t"});
	let password = json!({"password":"p"});
	let session = json!({"user":"a"});
	cases!(both Token, [token.clone()], [json!({})]);
	cases!(both Login<Token>, "Login", reference("Token"), [token.clone(),password.clone()], [json!({})]);
	cases!(both LoginRequest, [token,password], [json!({"password":3})]);
	cases!(both Session<Token>, "Session", reference("Token"), [session.clone(),json!({"user":"a","token":"t"})], [json!({})]);
	cases!(both SessionRequest, [session,json!({"user":"a","token":0})], [json!({"token":"t"})]);
	// The contract is structural. The conversion body can still reject a valid integer.
	for value in [json!(0), json!(1u64 << 53)] {
		assert!(validate(Direction::Input, "Rate", vec![], &value));
		assert!(serde_json::from_value::<Rate>(value).is_err());
	}
	assert!(validate(Direction::Input, "CheckedLimit", vec![], &json!(0)));
	assert!(serde_json::from_value::<CheckedLimit>(json!(0)).is_err());
	for invalid in [
		json!({"firstRecord":1,"offset":0}),
		json!({"firstRecord":1,"offset":0,"end":null,"start":null}),
		json!({"firstRecord":1,"offset":0,"end":null,"old":1}),
	] {
		assert!(serde_json::from_value::<Header<u32>>(invalid.clone()).is_ok());
		assert!(!validate(
			Direction::Output,
			"Header",
			vec![Shape::Scalar("u32".into())],
			&invalid
		));
	}
	assert!(!validate(
		Direction::Output,
		"Presence",
		vec![],
		&json!({"metadata":true})
	));
	assert!(remaining.is_empty(), "untested schemas: {remaining:?}");
}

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
[features]
build-only=[]
[dependencies]
serde={version="1",features=["derive"]}
"#,
	)
	.unwrap();
	fs::write(
		dir.join("dep/src/lib.rs"),
		r#"#[derive(serde::Serialize)] pub struct Nested { #[serde(rename="wire")] pub field: bool, #[cfg(feature="build-only")] pub build: bool }"#,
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
	// A remote derive in scope does not justify a handwritten transformation.
	fs::write(
		&src,
		fixture.replace("Mirror::serialize(self, s)", "s.serialize_unit()")
			+ r#"
 pub enum Target { Item(String) }
 #[derive(Serialize)]
 #[serde(remote = "Target")]
 enum Stale { Item(u32) }
 impl Serialize for Target {
     fn serialize<S: serde::Serializer>(&self,s:S)->Result<S::Ok,S::Error>{ Stale::serialize(self,s) }
 }
 "#,
	)
	.unwrap();
	let err = run("lock", false);
	assert!(
		err.contains("src/lib.rs:")
			&& err.contains("opaque manual Output codec for fixture::Delegated")
			&& err.contains("opaque manual Output codec for fixture::Target"),
		"{err}"
	);
	assert_eq!(first, fs::read(&file).unwrap());
	fs::write(
		&src,
		fixture.replace("T::deserialize(d).map(Some)", "Option::<T>::deserialize(d)"),
	)
	.unwrap();
	let err = run("lock", false);
	assert!(
		err.contains("src/lib.rs:") && err.contains("unsupported serde adapter some"),
		"{err}"
	);
	assert_eq!(first, fs::read(&file).unwrap());
	fs::write(&src, &fixture).unwrap();
	run("lock", true);
	assert_eq!(first, fs::read(&file).unwrap());
	let lock: Lock = serde_json::from_slice(&first).unwrap();
	differential(&lock);
	let output = &lock[&Direction::Output];
	let input = &lock[&Direction::Input];
	#[derive(serde::Deserialize)]
	struct DefaultToken {
		#[serde(default)]
		token: String,
	}
	let login = json!({"password":"secret"});
	assert!(matches!(
		serde_json::from_value::<LoginRequest>(login.clone()).unwrap().0,
		Login::Password { .. }
	));
	assert!(
		matches!(serde_json::from_value::<Login<DefaultToken>>(login).unwrap(), Login::Token(t) if t.token.is_empty())
	);
	let session = json!({"user":"alice"});
	assert!(
		serde_json::from_value::<SessionRequest>(session.clone())
			.unwrap()
			.0
			.credentials
			.is_none()
	);
	assert!(
		serde_json::from_value::<Session<DefaultToken>>(session)
			.unwrap()
			.credentials
			.is_some()
	);
	fs::write(
		&src,
		fixture.replace("pub token: String", "#[serde(default)] pub token: String"),
	)
	.unwrap();
	let rerouted = run("check", false);
	assert!(
		rerouted.contains("src/lib.rs:") && rerouted.contains("through fixture::Token"),
		"{rerouted}"
	);
	for name in ["fixture::LoginRequest", "fixture::SessionRequest"] {
		assert!(rerouted.contains(&format!("{name} Input")), "{rerouted}");
	}
	assert!(!rerouted.contains("Output"), "{rerouted}");
	fs::write(&src, &fixture).unwrap();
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
	// Compile a second copy of dep with a different schema only on this run.
	let manifest = dir.join("Cargo.toml");
	let original = fs::read_to_string(&manifest).unwrap();
	fs::write(
		&manifest,
		format!(
			r#"{original}
[build-dependencies]
dep={{path="dep",features=["build-only"]}}
"#
		),
	)
	.unwrap();
	fs::write(
		dir.join("build.rs"),
		"fn main() { let _ = dep::Nested { field: true, build: true }; }",
	)
	.unwrap();
	invoke("lock", &["--all-targets"], true);
	fs::remove_file(dir.join("build.rs")).unwrap();
	fs::write(manifest, original).unwrap();
	let targets: Lock = serde_json::from_slice(&fs::read(&file).unwrap()).unwrap();
	assert_eq!(targets[&Direction::Output]["dep::Nested"], output["dep::Nested"]);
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
		"fixture::Digest Input",
		"fixture::Digest Output",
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
 struct Claims;
 impl serde::Serialize for Claims {{
     fn serialize<S: serde::Serializer>(&self,s:S)->Result<S::Ok,S::Error>{{s.serialize_unit()}}
 }}"#
		),
	)
	.unwrap();
	let err = run("lock", false);
	assert!(
		err.contains("src/lib.rs:") && err.contains("opaque manual Output codec for fixture::Claims"),
		"{err}"
	);
	assert_eq!(first, fs::read(&file).unwrap());
	fs::write(
		dir.join("dep/src/lib.rs"),
		r#"
#[derive(serde::Serialize)] pub struct Nested { #[serde(rename="wire")] pub field: bool, #[cfg(feature="build-only")] pub build: bool }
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
