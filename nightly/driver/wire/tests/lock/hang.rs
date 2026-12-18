//! Replay native observations without linking the media stack into the driver.
use super::*;
use serde::de::{self, Deserialize, MapAccess, SeqAccess, Visitor};

const ROOT: &str = "hang::catalog::root::Catalog";
const RESERVED: [&str; 11] = [
	"version",
	"video",
	"audio",
	"sync",
	"text",
	"thumbnail",
	"json",
	"binary",
	"stats",
	"echo",
	"include",
];

// A Value alone cannot witness duplicate keys, even in an ignored extension.
struct Strict(Value);

impl<'de> Deserialize<'de> for Strict {
	fn deserialize<D: de::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
		d.deserialize_any(StrictVisitor).map(Self)
	}
}

struct StrictVisitor;
impl<'de> Visitor<'de> for StrictVisitor {
	type Value = Value;
	fn expecting(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
		f.write_str("JSON with unique keys")
	}
	fn visit_bool<E>(self, v: bool) -> Result<Value, E> {
		Ok(v.into())
	}
	fn visit_i64<E>(self, v: i64) -> Result<Value, E> {
		Ok(v.into())
	}
	fn visit_u64<E>(self, v: u64) -> Result<Value, E> {
		Ok(v.into())
	}
	fn visit_f64<E>(self, v: f64) -> Result<Value, E> {
		Ok(v.into())
	}
	fn visit_str<E>(self, v: &str) -> Result<Value, E> {
		Ok(v.into())
	}
	fn visit_unit<E>(self) -> Result<Value, E> {
		Ok(Value::Null)
	}
	fn visit_seq<A: SeqAccess<'de>>(self, mut seq: A) -> Result<Value, A::Error> {
		let mut a = vec![];
		while let Some(Strict(v)) = seq.next_element()? {
			a.push(v);
		}
		Ok(Value::Array(a))
	}
	fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<Value, A::Error> {
		let mut obj = serde_json::Map::new();
		while let Some((key, Strict(v))) = map.next_entry::<String, Strict>()? {
			if obj.insert(key, v).is_some() {
				return Err(de::Error::custom("duplicate member"));
			}
		}
		Ok(Value::Object(obj))
	}
}

fn extension() -> Shape {
	Shape::Map(
		Box::new(Shape::Scalar("string".into())),
		Box::new(Shape::Scalar("serde_json::value::Value".into())),
	)
}

#[test]
fn library() {
	let lock: Lock = serde_json::from_str(include_str!("../data/hang/wire.json")).unwrap();
	for types in lock.values() {
		for def in types.values() {
			def.shape.graph(types).unwrap();
		}
	}
	let schema = |direction| Schema {
		types: &lock[&direction],
		direction,
		bindings: None,
	};
	let reader = schema(Direction::Input);
	let writer = schema(Direction::Output);
	let catalog = Shape::Reference(ROOT.into(), vec![extension()]);
	for line in include_str!("../data/hang/samples.jsonl").lines() {
		let row: Value = serde_json::from_str(line).unwrap();
		let emitted = &row["write"];
		if let Some(ext) = row.get("extension") {
			let Shape::Flatten(_, fields) = &writer.types[ROOT].shape else {
				panic!()
			};
			let binding = Schema {
				bindings: Some((&writer.types[ROOT].parameters, &[extension()], &writer)),
				..writer
			};
			assert_eq!(
				binding.validate_shape(ext, &fields[0].value),
				!emitted.is_null(),
				"{line}"
			);
		} else if let Some(tracks) = row.get("tracks") {
			let Shape::Record(record) = &writer.types["hang::catalog::json::Json"].shape else {
				panic!()
			};
			let Shape::Checked { predicate, value } = &record.fields["tracks"].value else {
				panic!()
			};
			assert_eq!(predicate, "hang-written-entries");
			// A caller-provided version is forbidden even if it matches the computed one.
			let Shape::Map(_, entry) = value.as_ref() else { panic!() };
			let Shape::Flatten(_, fields) = entry.as_ref() else {
				panic!()
			};
			let mut expected = tracks.clone();
			let accepted = expected.as_object_mut().unwrap().iter_mut().all(|(id, v)| {
				if !writer.validate_shape(v, &fields[0].value) {
					return false;
				}
				if renamed(id, v) {
					v["version"] = json!(4);
				}
				true
			});
			assert_eq!(accepted, !emitted.is_null(), "{line}");
			if accepted {
				assert_eq!(expected, emitted["json"]["tracks"]);
				assert!(writer.validate_shape(&expected, value));
				let mut wrong = expected.clone();
				wrong["j"]["version"] = json!(3);
				assert!(!writer.validate_shape(&wrong, &record.fields["tracks"].value));
				assert_eq!(
					writer.validate_shape(tracks, &record.fields["tracks"].value),
					expected == *tracks
				);
			}
		} else {
			let name = format!("hang::{}", row["type"].as_str().unwrap());
			let root = if name == ROOT {
				catalog.clone()
			} else {
				Shape::Reference(name.clone(), vec![])
			};
			let raw = row["raw"].as_str().unwrap();
			let parsed = if matches!(&reader.types[&name].shape,Shape::Checked{predicate,..} if predicate=="hang-strict-catalog")
			{
				serde_json::from_str::<Strict>(raw).map(|doc| doc.0)
			} else {
				serde_json::from_str(raw)
			};
			let accepted = parsed.as_ref().is_ok_and(|v| reader.validate_shape(v, &root));
			assert_eq!(accepted, row["read"], "{line}");
			if accepted {
				if name == ROOT {
					let input = parsed.unwrap();
					for (section, skipped) in row["skipped"].as_object().unwrap() {
						let entries = |v: &Value| match section.as_str() {
							"include" => v[section].clone(),
							"json" | "binary" => v[section]["tracks"].clone(),
							_ => v[section]["renditions"].clone(),
						};
						let current = entries(emitted);
						let mut future = json!({});
						for (id, item) in entries(&input).as_object().into_iter().flatten() {
							if is_future(item) {
								future[id] = item["version"].clone();
								assert!(current.get(id).is_none(), "{line}");
							} else {
								assert!(current.get(id).is_some(), "{line}");
							}
						}
						assert_eq!(&future, skipped, "{line}");
					}
				}
				assert!(writer.validate_shape(emitted, &root), "{line}");
			}
			continue;
		}
		if !emitted.is_null() {
			assert!(writer.validate_shape(emitted, &catalog), "{line}");
		}
	}
}

fn renamed(id: &str, v: &Value) -> bool {
	v["track"].as_str().is_some_and(|track| track != id)
}
fn is_future(v: &Value) -> bool {
	scalar(&v["version"], "hang-version-after-4")
}

pub(super) fn predicate(v: &Value, name: &str) -> bool {
	match name {
		"hang-strict-catalog" => v["audio"]["renditions"].as_object().is_none_or(|audio| {
			audio.iter().all(|(id, a)| {
				let video = &v["video"]["renditions"][id];
				video.is_null() || is_future(a) || is_future(video)
			})
		}),
		"hang-written-entries" => v
			.as_object()
			.unwrap()
			.iter()
			.all(|(id, item)| item.get("version").is_some() == renamed(id, item)),
		"hang-no-reserved-members" => RESERVED.iter().all(|key| v.get(key).is_none()),
		"hang-extra" => {
			predicate(v, "hang-no-reserved-members")
				&& [
					"archive",
					"timeline",
					"generatedAt",
					"isComplete",
					"tracks",
					"initDataList",
				]
				.iter()
				.all(|key| v.get(key).is_none())
		}
		"hang-video-entry" => ["codedWidth", "codedHeight", "displayAspectWidth", "displayAspectHeight"]
			.iter()
			.all(|key| v[key] != 0),
		"hang-thumbnail-entry" => v["width"] != 0 && v["height"] != 0,
		"hang-no-entry-version" => v.get("version").is_none(),
		"hang-audio-entry" => {
			let rate = v["sampleRate"].as_u64().unwrap();
			let count = v["numberOfChannels"].as_u64().unwrap();
			rate > 0
				&& count > 0
				&& (v["layout"] != "ambisonic" || count >= 4 && count.isqrt().pow(2) == count)
				&& (v["codec"] != "pcm"
					|| v.get("description").is_none()
						&& v["bitrate"]
							.as_u64()
							.is_none_or(|n| u128::from(n) == u128::from(rate) * u128::from(count) * 32))
		}
		"hang-clock" => scalar(&v["wall"], "hang-safe-integer") && v["timescale"] != 0,
		"hang-unknown-container" => v["kind"]
			.as_str()
			.is_some_and(|k| !matches!(k, "cmaf" | "raw" | "cts" | "loc" | "legacy")),
		"hang-unknown-projection" => v["kind"]
			.as_str()
			.is_some_and(|k| !matches!(k, "rectilinear" | "equirectangular")),
		"hang-projection" => v["kind"] != "equirectangular" || v["fov"].as_f64().is_none_or(|f| f > 0. && f <= 360.),
		_ => panic!("untested predicate {name}"),
	}
}

pub(super) fn scalar(v: &Value, name: &str) -> bool {
	match name {
		"hang-version-0-4" => v.as_u64().is_some_and(|n| n <= 4),
		"hang-version-4" => v == 4,
		"hang-version-after-4" => v.as_u64().is_some_and(|n| n > 4),
		"hang-safe-integer" => v.as_u64().is_some_and(|n| n < 1 << 53),
		"hang-positive-safe-integer" => v != 0 && scalar(v, "hang-safe-integer"),
		"hang-wall-millis" => v
			.as_u64()
			.is_some_and(|n| n <= u64::MAX / 1_000_000 - 1_577_836_800_000),
		"kixel-identity" => v.as_str().is_some_and(|s| (1..=256).contains(&s.len())),
		"kixel-path" | "kixel-relative" | "kixel-normalized-relative" => v.as_str().is_some_and(|s| path(s, name)),
		"hang-audio-codec" => v.as_str().is_some_and(|s| {
			s.strip_prefix("mp4a.40.")
				.is_none_or(|p| decimal(p) && p.parse::<u8>().is_ok())
		}),
		"hang-video-codec" => v.as_str().is_some_and(video),
		_ => panic!("untested scalar {name}"),
	}
}

fn path(s: &str, name: &str) -> bool {
	if s.len() > 4096 || s.starts_with('/') || s.ends_with('/') || s.contains("//") {
		return false;
	}
	let mut parts = vec![];
	let mut start = 0;
	let mut chars = s.char_indices();
	while let Some((i, c)) = chars.next() {
		match c {
			'\\' if !matches!(chars.next(), Some((_, '/' | '\\'))) => return false,
			'/' => {
				parts.push(&s[start..i]);
				start = i + 1;
			}
			_ => {}
		}
	}
	parts.push(&s[start..]);
	(name != "kixel-path" || parts.len() <= 32)
		&& (name != "kixel-normalized-relative" || s == "." || !parts.contains(&"."))
}

fn decimal(s: &str) -> bool {
	!s.is_empty() && s.bytes().all(|b| b.is_ascii_digit())
}
fn video(s: &str) -> bool {
	let Some((kind, rest)) = s.split_once('.') else {
		return true;
	};
	let fields: Vec<_> = rest.split('.').collect();
	let pair = |s: &str| s.len() == 2 && decimal(s);
	match kind {
		"avc1" | "avc3" => rest.len() == 6 && rest.bytes().all(|b| b.is_ascii_hexdigit()),
		"vp09" => {
			(fields.len() == 3 || fields.len() == 8 && matches!(fields[7], "00" | "01"))
				&& fields.iter().all(|s| pair(s))
		}
		"av01" => {
			let [profile, level, depth, extra @ ..] = fields.as_slice() else {
				return false;
			};
			matches!(*profile, "0" | "1" | "2")
				&& matches!(level.as_bytes(), [b'0'..=b'9', b'0'..=b'9', b'M' | b'H'])
				&& pair(depth)
				&& match extra {
					[] => true,
					["0" | "1", chroma, a, b, c, "0" | "1"] => {
						matches!(chroma.as_bytes(), [b'0'..=b'1', b'0'..=b'1', b'0'..=b'3'])
							&& pair(a)
							&& pair(b)
							&& pair(c)
					}
					_ => false,
				}
		}
		"hvc1" | "hev1" => {
			let [profile, flags, level, rest @ ..] = fields.as_slice() else {
				return false;
			};
			let profile = profile.strip_prefix(['A', 'B', 'C']).unwrap_or(profile);
			let Some(level) = level.strip_prefix(['H', 'L']) else {
				return false;
			};
			let rest = rest.strip_suffix(&[""]).unwrap_or(rest);
			let byte = |s: &str| decimal(s) && s.parse::<u8>().is_ok();
			let hex = |s: &str| s.bytes().all(|b| b.is_ascii_hexdigit());
			byte(profile)
				&& byte(level)
				&& hex(flags)
				&& u32::from_str_radix(flags, 16).is_ok()
				&& rest.len() <= 6
				&& rest.iter().all(|s| hex(s) && u8::from_str_radix(s, 16).is_ok())
		}
		_ => true,
	}
}
