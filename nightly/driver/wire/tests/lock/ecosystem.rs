use super::*;
use serde::Deserialize;
use std::fmt::Write;

pub(super) fn scalar(v: &Value, name: &str) -> bool {
	let number = v.as_i64();
	let text = v.as_str();
	match name {
		"chrono::ts_seconds" => number.and_then(chrono::DateTime::from_timestamp_secs).is_some(),
		"chrono::ts_milliseconds" => number.and_then(chrono::DateTime::from_timestamp_millis).is_some(),
		"chrono::ts_microseconds" => number.and_then(chrono::DateTime::from_timestamp_micros).is_some(),
		"chrono::ts_nanoseconds" => number.is_some(),
		"jiff::timestamp::second" => number.is_some_and(|n| jiff::Timestamp::from_second(n).is_ok()),
		"jiff::timestamp::millisecond" => number.is_some_and(|n| jiff::Timestamp::from_millisecond(n).is_ok()),
		"jiff::timestamp::microsecond" => number.is_some_and(|n| jiff::Timestamp::from_microsecond(n).is_ok()),
		"jiff::timestamp::nanosecond" => v
			.as_number()
			.and_then(serde_json::Number::as_i128)
			.is_some_and(|n| jiff::Timestamp::from_nanosecond(n).is_ok()),
		"time::timestamp" => number.is_some_and(|n| time::OffsetDateTime::from_unix_timestamp(n).is_ok()),
		"time::timestamp::milliseconds" | "time::timestamp::microseconds" | "time::timestamp::nanoseconds" => {
			let scale = match name {
				"time::timestamp::milliseconds" => 1_000_000,
				"time::timestamp::microseconds" => 1_000,
				_ => 1,
			};
			v.as_number()
				.and_then(serde_json::Number::as_i128)
				.is_some_and(|n| time::OffsetDateTime::from_unix_timestamp_nanos(n * scale).is_ok())
		}
		_ => text.is_some_and(|s| match name {
			"borrowed-bytes" => !s.contains(['"', '\\']) && !s.chars().any(|c| c < ' '),
			"uuid::Uuid" => uuid::Uuid::parse_str(s).is_ok(),
			"uuid::hyphenated::parse" => s.parse::<uuid::fmt::Hyphenated>().is_ok(),
			"uuid::simple::parse" => s.parse::<uuid::fmt::Simple>().is_ok(),
			"uuid::urn::parse" => s.parse::<uuid::fmt::Urn>().is_ok(),
			"uuid::braced::parse" => s.parse::<uuid::fmt::Braced>().is_ok(),
			"uuid::simple::lower" => uuid::Uuid::parse_str(s).is_ok_and(|u| u.simple().to_string() == s),
			"uuid::urn::lower" => uuid::Uuid::parse_str(s).is_ok_and(|u| u.urn().to_string() == s),
			"uuid::braced::lower" => uuid::Uuid::parse_str(s).is_ok_and(|u| u.braced().to_string() == s),
			"uuid::hyphenated::lower" => uuid::Uuid::parse_str(s).is_ok_and(|u| u.hyphenated().to_string() == s),
			"url::Url" => url::Url::parse(s).is_ok(),
			"chrono::datetime::DateTime" => s.parse::<chrono::DateTime<chrono::FixedOffset>>().is_ok(),
			"chrono::naive::date::NaiveDate" => s.parse::<chrono::NaiveDate>().is_ok(),
			"chrono::naive::datetime::NaiveDateTime" => s.parse::<chrono::NaiveDateTime>().is_ok(),
			"jiff::timestamp::Timestamp" => s.parse::<jiff::Timestamp>().is_ok(),
			"jiff::zoned::Zoned" => s.parse::<jiff::Zoned>().is_ok(),
			"time::iso8601" => time::serde::iso8601::deserialize(v).is_ok(),
			"time::date::Date" => time::Date::deserialize(v).is_ok(),
			"time::plain_date_time::PlainDateTime" => time::PlainDateTime::deserialize(v).is_ok(),
			"time::utc_date_time::UtcDateTime" => time::UtcDateTime::deserialize(v).is_ok(),
			"time::offset_date_time::OffsetDateTime" => time::OffsetDateTime::deserialize(v).is_ok(),
			"time::time::Time" => time::Time::deserialize(v).is_ok(),
			"time::utc_offset::UtcOffset" => time::UtcOffset::deserialize(v).is_ok(),
			"time::signed_duration::SignedDuration" => time::SignedDuration::deserialize(v).is_ok(),
			_ => panic!("untested scalar {name}"),
		}),
	}
}

#[derive(Default)]
struct Fixture {
	definitions: String,
	probes: String,
	cases: Vec<(String, String, Vec<Value>)>,
}

impl Fixture {
	fn field(&mut self, ty: &str, adapter: &str, values: &[Value]) {
		let name = format!("Case{}", self.cases.len());
		let attr = if adapter.is_empty() {
			String::new()
		} else {
			format!("#[serde(with={adapter:?})]")
		};
		let borrow = if ty.starts_with("std::borrow::Cow") {
			"#[serde(borrow)]"
		} else {
			""
		};
		let lifetime = if ty.contains("'a") { "<'a>" } else { "" };
		writeln!(
			self.definitions,
			"#[derive(serde::Serialize, serde::Deserialize)] pub struct {name}{lifetime} {{ {attr} {borrow} pub value: {ty} }}"
		)
		.unwrap();
		let mut inputs = vec![
			json!({}),
			json!({"value":null}),
			json!({"value":false}),
			json!({"value":"bad"}),
			json!({"value":[]}),
		];
		inputs.extend(values.iter().map(|v| json!({"value":v})));
		// Deserialize the original JSON buffer so borrowed slices and i128 use
		// serde_json's streaming visitor, as they do on the wire.
		writeln!(
			self.probes,
			"for text in {:?} {{
            let output = serde_json::from_str::<{name}>(text).ok().map(|v| serde_json::to_value(v).unwrap());
            println!(\"{{}}\", serde_json::to_string(&output).unwrap());
        }}",
			inputs.iter().map(Value::to_string).collect::<Vec<_>>()
		)
		.unwrap();
		self.cases.push((name, ty.into(), inputs));
	}

	fn verify(&self, lock: &Lock, stdout: &[u8]) {
		let mut lines = std::str::from_utf8(stdout).unwrap().lines();
		let schema = |direction| Schema {
			direction,
			types: &lock[&direction],
			bindings: None,
		};
		let input = schema(Direction::Input);
		let output = schema(Direction::Output);
		for (name, ty, values) in &self.cases {
			let name = format!("ecosystem::{name}");
			let reader = &input.types[&name].shape;
			let writer = &output.types[&name].shape;
			let mut emitted = false;
			for v in values {
				let native: Option<Value> = serde_json::from_str(lines.next().unwrap()).unwrap();
				assert_eq!(
					input.validate_shape(v, reader),
					native.is_some(),
					"{name} {ty} {reader:?} {v}"
				);
				if let Some(value) = native {
					assert!(output.validate_shape(&value, writer), "{name} {writer:?} {value}");
					// Alternative input representations must not leak into the output lock.
					if v["value"].is_string() != value["value"].is_string() || ty == "uuid::Uuid" && *v != value {
						assert!(!output.validate_shape(v, writer), "{name} {writer:?} accepted {v}");
					}
					emitted |= !value["value"].is_null();
				}
			}
			assert!(emitted, "no non-null native output for {name} {writer:?}");
		}
		assert_eq!(lines.next(), None);
	}
}

fn matrix() -> Fixture {
	let mut f = Fixture::default();
	let uuid = [
		json!("ffffffff-ffff-ffff-ffff-ffffffffffff"),
		json!("FFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFF"),
		json!("{ffffffff-ffff-ffff-ffff-ffffffffffff}"),
		json!("urn:uuid:ffffffff-ffff-ffff-ffff-ffffffffffff"),
		json!("0123456789abcdef"),
		json!(vec![255; 16]),
		json!(vec![0; 15]),
	];
	for module in [
		"",
		"uuid::serde::simple",
		"uuid::serde::braced",
		"uuid::serde::urn",
		"uuid::serde::compact",
		"uuid::serde::hyphenated",
		"uuid::serde::bytes",
	] {
		f.field("uuid::Uuid", module, &uuid);
		if !module.is_empty() {
			f.field("Option<uuid::Uuid>", &format!("{module}::option"), &uuid);
		}
	}
	f.field(
		"url::Url",
		"",
		&[json!("https://例子.test/"), json!("data:,"), json!("http://[")],
	);
	f.field("serde_json::Value", "", &[json!({"nested":[null,1]}), json!(u64::MAX)]);
	let bytes = [
		json!("é"),
		json!("abc"),
		json!("\n"),
		json!(bytes::Bytes::from_static(&[0, 255])),
		json!(serde_bytes::Bytes::new(&[255, 0, 1])),
		json!([256]),
		json!([-1, 0]),
	];
	for ty in ["bytes::Bytes", "bytes::BytesMut", "Vec<u8>"] {
		f.field(ty, "", &bytes);
	}
	for ty in [
		"Vec<u8>",
		"Option<Vec<u8>>",
		"Box<[u8]>",
		"std::borrow::Cow<'a,[u8]>",
		"&'a [u8]",
		"[u8;2]",
	] {
		f.field(ty, "serde_bytes", &bytes);
	}
	let stamp = [
		json!("1970-01-01T00:00:00Z"),
		json!("9999-12-31T23:59:59Z"),
		json!("2023-02-29T00:00:00Z"),
	];
	f.field("chrono::DateTime<chrono::Utc>", "", &stamp);
	f.field("chrono::NaiveDate", "", &[json!("2024-02-29"), json!("2023-02-29")]);
	f.field(
		"chrono::NaiveDateTime",
		"",
		&[json!("2024-02-29T23:59:59"), json!("2024-02-29T24:00:00")],
	);
	f.field("jiff::Timestamp", "", &stamp);
	f.field(
		"jiff::Zoned",
		"",
		&[
			json!("2024-02-29T23:59:59+01:00[+01:00]"),
			json!("2023-02-29T23:59:59+01:00[+01:00]"),
		],
	);
	let numbers = [
		json!(-1),
		json!(0),
		json!(1_234_567_890),
		json!(1.5),
		json!(i64::MAX),
		json!(i64::MIN),
	];
	for unit in ["second", "millisecond", "microsecond", "nanosecond"] {
		let chrono = format!("chrono::serde::ts_{unit}s");
		let jiff = format!("jiff::fmt::serde::timestamp::{unit}");
		let time = if unit == "second" {
			"time::serde::timestamp".into()
		} else {
			format!("time::serde::timestamp::{unit}s")
		};
		f.field("chrono::DateTime<chrono::Utc>", &chrono, &numbers);
		f.field(
			"Option<chrono::DateTime<chrono::Utc>>",
			&format!("{chrono}_option"),
			&numbers,
		);
		f.field("jiff::Timestamp", &format!("{jiff}::required"), &numbers);
		f.field("Option<jiff::Timestamp>", &format!("{jiff}::optional"), &numbers);
		f.field("time::OffsetDateTime", &time, &numbers);
		f.field("Option<time::OffsetDateTime>", &format!("{time}::option"), &numbers);
	}
	f.field(
		"time::OffsetDateTime",
		"time::serde::timestamp::milliseconds_i64",
		&numbers,
	);
	f.field(
		"Option<time::OffsetDateTime>",
		"time::serde::timestamp::milliseconds_i64::option",
		&numbers,
	);
	f.field("time::UtcOffset", "", &[json!([5]), json!([5, 30])]);
	f.field("time::OffsetDateTime", "time::serde::iso8601", &stamp);
	f.field("Option<time::OffsetDateTime>", "time::serde::iso8601::option", &stamp);
	for (ty, tuple, text) in [
		("Date", json!([2024, 366]), "2024-12-31"),
		(
			"PrimitiveDateTime",
			json!([2024, 366, 23, 59, 59, 999999999]),
			"2024-12-31 23:59:59.9",
		),
		("Duration", json!([-1, -999999999]), "-1.999999999"),
		(
			"OffsetDateTime",
			json!([2024, 366, 23, 59, 59, 999999999, 0, 0, 0]),
			"2024-12-31 23:59:59.9 +00:00:00",
		),
		(
			"PlainDateTime",
			json!([2024, 366, 23, 59, 59, 999999999]),
			"2024-12-31 23:59:59.9",
		),
		(
			"UtcDateTime",
			json!([2024, 366, 23, 59, 59, 999999999]),
			"2024-12-31 23:59:59.9",
		),
		("Time", json!([23, 59, 59, 999999999]), "23:59:59.9"),
		("UtcOffset", json!([-23, -59, -59]), "-23:59:59"),
		("SignedDuration", json!([-1, -999999999]), "-1.999999999"),
	] {
		let mut malformed = tuple.clone();
		malformed[0] = json!(u64::MAX);
		f.field(&format!("time::{ty}"), "", &[tuple, json!(text), malformed]);
	}
	f
}

#[test]
fn native_ecosystem() {
	let tmp = tempfile::tempdir().unwrap();
	let dir = tmp.path();
	fs::create_dir(dir.join("src")).unwrap();
	let src = dir.join("src/main.rs");
	let manifest = dir.join("Cargo.toml");
	let fixture = matrix();
	let command = |program: &str, args: &[&str], ok: bool| {
		let out = Command::new(program)
			.current_dir(dir)
			.args(args)
			.env(
				"CARGO_TARGET_DIR",
				std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join("wire-ecosystem"),
			)
			.output()
			.unwrap();
		assert_eq!(out.status.success(), ok, "{}", String::from_utf8_lossy(&out.stderr));
		out
	};
	let wire = |action: &str, ok| {
		String::from_utf8(command(env!("CARGO_BIN_EXE_rust2-wire"), &[action, "--", "--offline"], ok).stderr).unwrap()
	};
	let deps = include_str!("../../Cargo.toml")
		.split_once("[dev-dependencies]")
		.unwrap()
		.1
		.split_once("[lints]")
		.unwrap()
		.0
		.lines()
		// The standalone probe has no parent workspace to supply the HTTP fixture's dependencies.
		.filter(|line| {
			matches!(
				line.split_whitespace().next(),
				Some("bytes" | "chrono" | "jiff" | "serde_bytes" | "time" | "url" | "uuid")
			)
		})
		.collect::<Vec<_>>()
		.join("\n");
	let setup = |human: bool| {
		let deps = if human {
			deps.to_owned()
		} else {
			deps.replace("serde-human-readable", "serde")
		};
		fs::write(
			&manifest,
			format!(
				r#"[package]
name="ecosystem"
version="0.0.0"
edition="2024"
[workspace]
[dependencies]
serde={{version="1",features=["derive"]}}
serde_json="1"
{deps}"#
			),
		)
		.unwrap();
	};
	fs::write(
		&src,
		format!("{}\nfn main() {{ {} }}", fixture.definitions, fixture.probes),
	)
	.unwrap();
	for human in [false, true] {
		setup(human);
		if human {
			let err = wire("check", false);
			assert!(
				err.contains("time::date::Date Output") && !err.contains("time::date::Date Input"),
				"{err}"
			);
		}
		wire("lock", true);
		let lock: Lock = serde_json::from_slice(&fs::read(dir.join("wire.json")).unwrap()).unwrap();
		let oracle = command("cargo", &["run", "--offline", "--quiet"], true);
		fixture.verify(&lock, &oracle.stdout);
	}
	setup(false);
	let err = wire("check", false);
	assert!(
		err.contains("time::date::Date Input") && err.contains("time::date::Date Output"),
		"{err}"
	);
	let change = |field: &str| {
		fs::write(
			&src,
			format!("#[derive(serde::Serialize,serde::Deserialize)] struct Change {{ {field} }} fn main(){{}}"),
		)
		.unwrap()
	};
	change("data: bytes::Bytes");
	wire("lock", true);
	change("data: Vec<u8>");
	let err = wire("check", false);
	assert!(err.contains("Change Input") && !err.contains("Change Output"), "{err}");
	wire("lock", true);
	change("data: bytes::Bytes");
	wire("check", true);
	change("data: chrono::DateTime<chrono::Utc>");
	wire("lock", true);
	change(r#"#[serde(with="chrono::serde::ts_seconds")] data: chrono::DateTime<chrono::Utc>"#);
	let err = wire("check", false);
	assert!(err.contains("Change Input") && err.contains("Change Output"), "{err}");
	wire("lock", true);
	change(r#"#[serde(with="chrono::serde::ts_milliseconds")] data: chrono::DateTime<chrono::Utc>"#);
	let err = wire("check", false);
	assert!(err.contains("Change Input") && err.contains("Change Output"), "{err}");

	fs::write(
		&src,
		r#"
mod chrono {
    pub mod serde {
        pub mod ts_seconds {
            pub fn serialize<S: serde::Serializer>(_: &i64, s: S) -> Result<S::Ok,S::Error> { s.serialize_i64(0) }
        }
    }
}
#[derive(serde::Serialize)]
struct Unsupported {
    #[serde(serialize_with="chrono::serde::ts_seconds::serialize")] local: i64,
}
fn main() {}
"#,
	)
	.unwrap();
	let err = wire("lock", false);
	assert!(
		err.contains("src/main.rs:") && err.contains("unsupported serde adapter chrono::serde::ts_seconds::serialize"),
		"{err}"
	);
	for field in [
		r#"#[serde(with="serde_bytes")] data: serde_bytes::ByteBuf"#,
		r#"#[serde(with="jiff::fmt::serde::tz::required")] data: jiff::tz::TimeZone"#,
	] {
		change(field);
		let err = wire("lock", false);
		assert!(
			err.contains("src/main.rs:") && err.contains("unsupported serde adapter"),
			"{err}"
		);
	}
}
