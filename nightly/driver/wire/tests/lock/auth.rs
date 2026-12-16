//! Replay native Serde outcomes from the complete pinned library offline.
use super::*;

#[test]
fn documents() {
	let lock: Lock = serde_json::from_str(include_str!("../data/moq-auth/wire.json")).unwrap();
	for types in lock.values() {
		for def in types.values() {
			def.shape.graph(types).unwrap();
		}
	}
	for line in include_str!("../data/moq-auth/samples.jsonl").lines() {
		let row: Vec<Value> = serde_json::from_str(line).unwrap();
		if let [Value::String(name), sample, emitted] = row.as_slice() {
			let root = Shape::Reference(format!("moq_auth::{name}"), vec![]);
			let accepts = |direction, value| {
				Schema {
					types: &lock[&direction],
					direction,
					bindings: None,
				}
				.validate_shape(value, &root)
			};
			assert_eq!(accepts(Direction::Input, sample), !emitted.is_null(), "{line}");
			if !emitted.is_null() {
				assert!(accepts(Direction::Output, emitted), "{line}");
			}
			continue;
		}
		let [sample, claims, scope, grant]: [Value; 4] = row.try_into().unwrap();
		for (name, emitted) in [
			("claims::Claims", claims),
			("claims::Scope", scope),
			("grant::Grant", grant),
		] {
			let root = Shape::Reference(format!("moq_auth::{name}"), vec![]);
			let accepts = |direction, value: &Value| {
				Schema {
					types: &lock[&direction],
					direction,
					bindings: None,
				}
				.validate_shape(value, &root)
			};
			assert_eq!(
				accepts(Direction::Input, &sample),
				!emitted.is_null(),
				"{name} input {line}"
			);
			if !emitted.is_null() {
				assert!(accepts(Direction::Output, &emitted), "{name} emitted {line}");
			}
			// Within this corpus all outputs round trip. A legacy spelling or
			// value that normalizes on read must never match the writer.
			assert_eq!(
				accepts(Direction::Output, &sample),
				!emitted.is_null() && emitted == sample,
				"{name} output {line}"
			);
		}
	}
}

// Split independently of moq's Path iterator, retaining escaped separators.
fn parts(text: &str, legacy: bool) -> Option<Vec<&str>> {
	if text.is_empty() {
		return Some(vec![]);
	}
	let mut parts = vec![];
	let mut start = 0;
	let mut chars = text.char_indices();
	while let Some((i, c)) = chars.next() {
		match c {
			'*' => return None,
			'\\' if !matches!(chars.next(), Some((_, '/' | '\\'))) => return None,
			'/' => {
				parts.push(&text[start..i]);
				start = i + 1;
			}
			_ => {}
		}
	}
	parts.push(&text[start..]);
	if legacy {
		parts.retain(|part| !part.is_empty());
	}
	(parts.len() <= 32 && !parts.contains(&"")).then_some(parts)
}

fn subtree(text: &str) -> Option<&str> {
	if text == "**" {
		Some("")
	} else {
		text.strip_suffix("/**").filter(|s| !s.is_empty())
	}
}

pub(super) fn scalar(value: &Value, name: &str) -> bool {
	match name {
		"unix-seconds-wall" => value.as_u64().is_some_and(|s| s <= u64::MAX / 1_000_000_000),
		"unix-seconds-rounded" => value.as_u64().is_some_and(|s| s <= u64::MAX.div_ceil(1_000_000_000)),
		"moq-tier" => value.as_str().is_some_and(|s| {
			s.is_empty()
				|| s.split('/').all(|part| {
					!part.is_empty()
						&& part
							.bytes()
							.all(|c| c.is_ascii_alphanumeric() || matches!(c, b'.' | b'_' | b'-'))
				})
		}),
		"moq-prefix" => value.as_str().is_some_and(|s| parts(s, false).is_some()),
		"moq-link" => matches!(value.as_str(), Some("peer" | "upstream")),
		"moq-prefix-or-subtree" => value
			.as_str()
			.is_some_and(|s| parts(subtree(s).unwrap_or(s), false).is_some()),
		"moq-subtree" => value.as_str().is_some_and(|s| match subtree(s) {
			Some(head) => parts(head, false).is_some_and(|p| p.len() < 32),
			None => parts(s, false).is_some_and(|p| p.len() == 32),
		}),
		_ => panic!("untested auth scalar {name}"),
	}
}

pub(super) fn predicate(v: &Value, predicate: &str) -> bool {
	let written_roles = || ["publish", "subscribe"].iter().all(|k| v[*k] != json!([]));
	match predicate {
		"positive-safe-integer" => v.as_u64().is_some_and(|n| (1..1 << 53).contains(&n)),
		"moq-token-id" => v
			.as_str()
			.is_some_and(|s| (1..=128).contains(&s.len()) && s.bytes().all(|b| b.is_ascii_graphic())),
		"nonempty" => v.as_array().is_some_and(|a| !a.is_empty()),
		"moq-legacy-or-current" => ["put", "get"].into_iter().filter_map(|k| v.get(k)).all(|paths| {
			let valid = |v: &Value| v.as_str().is_some_and(|s| parts(s, true).is_some());
			v.get("publish").is_none()
				&& v.get("subscribe").is_none()
				&& paths.as_array().map_or_else(|| valid(paths), |a| a.iter().all(valid))
		}),
		"moq-written-claims" => written_roles() && v["root"] != "",
		"moq-link-peer-consistent" => v.get("link").is_none() || v["peer"] != false,
		"moq-written-grant" => {
			written_roles()
				&& v["mounts"] != json!({})
				&& match v.get("link") {
					Some(_) => v["peer"] == true,
					None => v.get("peer").is_none(),
				}
		}
		"moq-reduced-prefixes" => {
			let paths: Vec<_> = v
				.as_array()
				.unwrap()
				.iter()
				.map(|item| {
					let s = item.as_str().unwrap();
					parts(subtree(s).unwrap_or(s), false).unwrap()
				})
				.collect();
			paths.windows(2).all(|p| p[0] < p[1] && !p[1].starts_with(&p[0]))
		}
		_ => panic!("untested auth predicate {predicate}"),
	}
}
