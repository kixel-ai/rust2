//! HTTP boundaries share the reader and writer graphs with standalone Serde locks.
use super::*;

/// Selected routers, including only codecs reached from their operations.
#[derive(Debug, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Api {
	/// Ordinary request readers and response writers, by template then method.
	pub paths: Routes,
	/// Outgoing delivery writers and acknowledgement readers, by event then method.
	pub webhooks: Routes,
	/// Named definitions reached by the two sets of operations.
	pub schemas: Lock,
}

/// Operation names are metadata, independent of routing identity.
pub type Routes = BTreeMap<String, BTreeMap<String, Operation>>;

/// A resolved endpoint, before application publication and access policy.
#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Operation {
	/// Stable client-facing identifier.
	pub id: String,
	/// Handler module or nesting prefix.
	pub tag: String,
	/// Handler documentation, first paragraph followed by details.
	pub docs: String,
	/// Required captures, including any left to middleware.
	pub path: Record<Shape>,
	/// URL query record.
	pub query: Record<Shape>,
	/// Lowercase header names and their presence requirements.
	pub headers: Record<Shape>,
	/// The body the extractor accepts, when present.
	pub body: Option<Body>,
	/// Success and failure cases by HTTP status.
	pub responses: BTreeMap<u16, Option<Body>>,
}

/// The media type and structural contract must both agree.
#[derive(Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Body {
	/// HTTP content type.
	pub media: String,
	/// Shape in the message's wire direction.
	pub value: Shape,
}

impl Body {
	fn compatible(old: Option<&Self>, new: Option<&Self>, dir: Direction) -> bool {
		match (old, new) {
			(None, None) => true,
			(Some(a), Some(b)) => a.media == b.media && a.value.changes(&b.value, dir).is_empty(),
			_ => false,
		}
	}
}

/// Integer ranges shared by HTTP parameter compatibility and OpenAPI.
pub fn integer_bounds(name: &str) -> Option<(i128, i128)> {
	let bits = match name {
		"u8" | "i8" => 8,
		"u16" | "i16" => 16,
		"u32" | "i32" => 32,
		"u64" | "i64" => 64,
		_ => return None,
	};
	Some(if name.starts_with('u') {
		(0, (1_i128 << bits) - 1)
	} else {
		let limit = 1_i128 << (bits - 1);
		(-limit, limit - 1)
	})
}

fn parameter(old: &Shape, new: &Shape, direction: Direction) -> bool {
	if let (Shape::Scalar(a), Shape::Scalar(b)) = (old, new)
		&& let (Some((lo, hi)), Some((next_lo, next_hi))) = (integer_bounds(a), integer_bounds(b))
	{
		return match direction {
			Direction::Input => next_lo <= lo && hi <= next_hi,
			Direction::Output => lo <= next_lo && next_hi <= hi,
		};
	}
	old.changes(new, direction).is_empty()
}

impl Api {
	/// Compare operation boundaries. Check the referenced definitions separately.
	pub fn changes(&self, new: &Self) -> Vec<String> {
		use Direction::*;
		let mut breaks = vec![];
		for (kind, old, next, request, response) in [
			("path", &self.paths, &new.paths, Input, Output),
			("webhook", &self.webhooks, &new.webhooks, Output, Input),
		] {
			for (path, methods) in old {
				for (method, a) in methods {
					let key = format!("{kind} {method} {path}");
					let Some(b) = next.get(path).and_then(|m| m.get(method)) else {
						breaks.push(format!("removed {key}"));
						continue;
					};
					if a.id != b.id {
						breaks.push(format!("{key} changed operationId"));
					}
					for (label, x, y) in [
						("path", &a.path, &b.path),
						("query", &a.query, &b.query),
						("header", &a.headers, &b.headers),
					] {
						for change in x.changes_by(y, request, |a, b| parameter(a, b, request)) {
							breaks.push(format!("{key} {label} {change:?}"));
						}
					}
					if !Body::compatible(a.body.as_ref(), b.body.as_ref(), request) {
						breaks.push(format!("{key} changed body"));
					}
					for (status, body) in &a.responses {
						match b.responses.get(status) {
							None if response == Input => breaks.push(format!("{key} removed response {status}")),
							Some(other) if !Body::compatible(body.as_ref(), other.as_ref(), response) => {
								breaks.push(format!("{key} changed response {status}"));
							}
							_ => {}
						}
					}
					if response == Output {
						for status in b.responses.keys().filter(|s| !a.responses.contains_key(s)) {
							breaks.push(format!("{key} added response {status}"));
						}
					}
				}
			}
		}
		breaks
	}
}
