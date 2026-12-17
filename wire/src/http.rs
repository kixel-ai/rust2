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
	/// Capture values in extractor order.
	pub path: Option<Shape>,
	/// URL query record.
	pub query: Option<Shape>,
	/// Lowercase header names and their presence requirements.
	pub headers: BTreeMap<String, Field<Shape>>,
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
					for (label, x, y) in [("path", &a.path, &b.path), ("query", &a.query, &b.query)] {
						if x != y {
							breaks.push(format!("{key} changed {label} parameters"));
						}
					}
					if !Body::compatible(a.body.as_ref(), b.body.as_ref(), request) {
						breaks.push(format!("{key} changed body"));
					}
					let headers = |op: &Operation| Record {
						layout: Layout::Object,
						fields: op.headers.clone(),
						deny_unknown_fields: false,
					};
					for change in headers(a).changes(&headers(b), request) {
						breaks.push(format!("{key} header {change:?}"));
					}
					for (status, body) in &a.responses {
						if !b
							.responses
							.get(status)
							.is_some_and(|other| Body::compatible(body.as_ref(), other.as_ref(), response))
						{
							breaks.push(format!("{key} changed response {status}"));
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
