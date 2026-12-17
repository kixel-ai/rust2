//! Axum binds names to individual strings. Resolve extractor types once, after
//! joining workspace definitions, without importing JSON array layouts.
use super::*;
use rust2_wire::{Field, Layout, Record, Tag};

#[derive(Serialize, Deserialize)]
pub(crate) struct Extractors {
	pub site: String,
	pub(super) path: Option<Extractor>,
	pub(super) query: Option<Extractor>,
}

#[derive(Serialize, Deserialize)]
pub(super) struct Extractor {
	pub site: String,
	pub shape: Shape,
}

pub(crate) fn resolve(api: &mut Api, lock: &Lock, inputs: &BTreeMap<String, Extractors>) -> Result<(), String> {
	for (routes, dir) in [
		(&mut api.paths, Direction::Input),
		(&mut api.webhooks, Direction::Output),
	] {
		let types = Parameters { lock, dir };
		for (path, methods) in routes {
			for (method, op) in methods {
				let url = &inputs[&op.id];
				let error = |site: &str, e: &str| format!("{site}: {method} {path}: {e}");
				op.path = types
					.path(path, url.path.as_ref().map(|p| &p.shape))
					.map_err(|e| error(url.path.as_ref().map_or(&url.site, |p| &p.site), &e))?;
				if let Some(query) = &url.query {
					let Shape::Record(record) = types.root(&query.shape) else {
						return Err(error(&query.site, "unsupported query extractor shape"));
					};
					op.query = types.record(record, "query").map_err(|e| error(&query.site, &e))?;
				}
			}
		}
	}
	Ok(())
}

struct Parameters<'a> {
	lock: &'a Lock,
	dir: Direction,
}

impl Parameters<'_> {
	fn root<'a>(&'a self, shape: &'a Shape) -> &'a Shape {
		match shape {
			Shape::Reference(name, args) if args.is_empty() => &self.lock[&self.dir][name].shape,
			_ => shape,
		}
	}

	fn path(&self, path: &str, shape: Option<&Shape>) -> Result<Record<Shape>, String> {
		let mut captures = vec![];
		for segment in path.split('/').filter(|s| s.contains(['{', '}'])) {
			let unsupported = || format!("unsupported Axum template segment {segment}");
			let (prefix, capture) = segment.split_once('{').ok_or_else(unsupported)?;
			let name = capture.strip_suffix('}').ok_or_else(unsupported)?;
			// Escaped braces and catch-alls have no equivalent OpenAPI template.
			if prefix.contains('}') || name.is_empty() || name.contains(['{', '}', '*']) || captures.contains(&name) {
				return Err(unsupported());
			}
			captures.push(name);
		}
		let mut record = Record::default();
		match shape.map(|s| self.root(s)) {
			Some(Shape::Record(fields)) => {
				record = self.record(fields, "path")?;
				if record.fields.keys().any(|k| !captures.contains(&k.as_str())) {
					return Err("path extractor fields do not match template".into());
				}
			}
			Some(Shape::Tuple { items, .. }) if items.len() == captures.len() => {
				for (name, item) in captures.iter().zip(items) {
					record.fields.insert((*name).into(), self.field(item, "path", name)?);
				}
			}
			Some(value) if captures.len() == 1 && !matches!(value, Shape::Nullable(_)) => {
				let name = captures[0];
				record.fields.insert(name.into(), self.field(value, "path", name)?);
			}
			Some(_) => return Err("unsupported path extractor shape".into()),
			None => {}
		}
		for name in captures {
			if let Some(field) = record.fields.get_mut(name) {
				field.required = true;
			} else if record.deny_unknown_fields {
				return Err(format!("unbound path capture {name}"));
			} else {
				// Middleware can consume captures ignored by the handler.
				record.fields.insert(name.into(), required(verify::scalar("string")));
			}
		}
		// The template fixes the entire key set, including ignored captures.
		record.deny_unknown_fields = false;
		Ok(record)
	}

	fn record(&self, record: &Record<Shape>, at: &str) -> Result<Record<Shape>, String> {
		let mut result = record.clone();
		result.layout = Layout::Object;
		for (key, field) in &mut result.fields {
			if !field.aliases.is_empty() {
				return Err(format!("parameter aliases for {key}"));
			}
			let resolved = self.field(&field.value, at, key)?;
			field.required &= resolved.required;
			field.value = resolved.value;
		}
		Ok(result)
	}

	fn field(&self, shape: &Shape, at: &str, key: &str) -> Result<Field<Shape>, String> {
		// A missing key passes through From/TryFrom and references. Serde
		// supplies None only if deserialize_option precedes any newtype.
		let mut first_wrapper = None;
		let mut value = shape;
		let mut seen = BTreeSet::new();
		let mut checked = false;
		loop {
			match value {
				Shape::Reference(name, args) if args.is_empty() && seen.insert(name) => value = self.root(value),
				Shape::Nullable(inner) | Shape::Newtype(inner) => {
					first_wrapper.get_or_insert(value);
					value = inner;
				}
				Shape::From(inner) | Shape::Into(inner) => value = inner,
				Shape::TryFrom(inner) => {
					checked = true;
					value = inner;
				}
				Shape::Scalar(name) if name != "serde_json::value::Value" => break,
				Shape::Enum(Tag::External, variants)
					if variants.other.is_none() && variants.variants.values().all(|v| matches!(v, Shape::Unit)) =>
				{
					break;
				}
				_ => {
					return Err(format!(
						"unsupported {at} parameter {key}: expected a scalar or unit enum"
					));
				}
			}
		}
		let mut field = required(if checked {
			Shape::TryFrom(Box::new(value.clone()))
		} else {
			value.clone()
		});
		// Direct Option fields already carry the derive's presence rule,
		// including deserialize_with adapters that require a key.
		if self.dir == Direction::Input
			&& matches!(shape, Shape::Reference(..))
			&& matches!(first_wrapper, Some(Shape::Nullable(_)))
		{
			field.required = false;
		}
		Ok(field)
	}
}

fn required(value: Shape) -> Field<Shape> {
	Field {
		value,
		required: true,
		aliases: BTreeSet::new(),
	}
}
