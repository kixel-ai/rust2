//! OpenAPI 3.1 uses JSON Schema 2020-12, including prefixItems and null.
use super::*;
use rust2_wire::{
	Layout, Record, Shape, Tag,
	http::{Body, Operation},
};
use serde_json::{Value, json};

pub fn document(api: &Api, lock: &Lock, inputs: &BTreeMap<String, http::Extractors>) -> Result<Value, String> {
	let mut doc =
		json!({"openapi":"3.1.0","info":{"title":"API","version":"1"},"paths":{},"components":{"schemas":{}}});
	let mut schemas = Schemas {
		lock,
		components: &mut doc["components"]["schemas"],
		active: BTreeSet::new(),
	};
	let mut sections = vec![];
	for (section, routes, request, response) in [
		("paths", &api.paths, Direction::Input, Direction::Output),
		("webhooks", &api.webhooks, Direction::Output, Direction::Input),
	] {
		let mut paths = json!({});
		for (path, methods) in routes {
			for (method, op) in methods {
				let site = &inputs[&op.id].site;
				paths[path][method] = schemas
					.operation(op, request, response)
					.map_err(|e| format!("{site}: {method} {path}: {e}"))?;
			}
		}
		if !routes.is_empty() {
			sections.push((section, paths));
		}
	}
	for (section, paths) in sections {
		doc[section] = paths;
	}
	Ok(doc)
}

struct Schemas<'a> {
	lock: &'a Lock,
	components: &'a mut Value,
	active: BTreeSet<String>,
}

impl Schemas<'_> {
	fn operation(&mut self, op: &Operation, request: Direction, response: Direction) -> Result<Value, String> {
		let mut out = json!({"operationId":op.id,"tags":[op.tag],"responses":{}});
		let mut paragraphs = op.docs.splitn(2, "\n\n");
		if let Some(summary) = paragraphs.next().filter(|s| !s.is_empty()) {
			out["summary"] = json!(summary);
		}
		if let Some(details) = paragraphs.next() {
			out["description"] = json!(details);
		}
		let mut params = vec![];
		for (at, record) in [("path", &op.path), ("query", &op.query), ("header", &op.headers)] {
			for (key, field) in &record.fields {
				// URL values use a single textual representation even on a webhook writer.
				let schema = self.schema(&field.value, Direction::Input)?;
				params.push(json!({"in":at,"name":key,"required":field.required,"schema":schema}));
			}
		}
		if !params.is_empty() {
			out["parameters"] = json!(params);
		}
		if let Some(body) = &op.body {
			out["requestBody"] = json!({"required":true,"content":self.content(body,request)?});
		}
		for (status, body) in &op.responses {
			let mut result = json!({"description":format!("HTTP {status}")});
			if let Some(body) = body {
				result["content"] = self.content(body, response)?;
			}
			out["responses"][status.to_string()] = result;
		}
		Ok(out)
	}

	fn content(&mut self, body: &Body, dir: Direction) -> Result<Value, String> {
		Ok(json!({(body.media.clone()):{"schema":self.schema(&body.value,dir)?}}))
	}

	fn schema(&mut self, shape: &Shape, dir: Direction) -> Result<Value, String> {
		Ok(match shape {
			Shape::Reference(name, args) if args.is_empty() => {
				let key = format!("{}.{dir:?}", name.replace("::", "."));
				if self.components.get(&key).is_none() && self.active.insert(key.clone()) {
					let def = &self.lock[&dir][name];
					let mut schema = self.schema(&def.shape, dir)?;
					if let Some(desc) = def.docs.get("") {
						schema["description"] = json!(desc);
					}
					self.components[&key] = schema;
					self.active.remove(&key);
				}
				json!({"$ref":format!("#/components/schemas/{key}")})
			}
			Shape::Reference(name, args)
				if let [target] = args.as_slice()
					&& dir == Direction::Input
					&& let Shape::Checked { predicate, .. } = &self.lock[&dir][name].shape
					&& predicate == "rfc7386-declared-fields" =>
			{
				self.patch(target)?
			}
			Shape::Scalar(name) => scalar(name, dir)?,
			Shape::Checked { predicate, value }
				if predicate == "positive-safe-integer"
					&& matches!(value.as_ref(), Shape::TryFrom(_) | Shape::Into(_)) =>
			{
				json!({"type":"integer","minimum":1,"maximum":9007199254740991u64})
			}
			Shape::Checked { predicate, .. } if predicate == "ascii-header-1-16384" => {
				json!({"type":"string","minLength":1,"maxLength":16384,"pattern":"^[\\t -~]+$"})
			}
			Shape::Ignored => json!({}),
			Shape::Checked { predicate, value }
				if predicate == "visible-ascii-1-255" && matches!(value.as_ref(),Shape::Scalar(s) if s=="string") =>
			{
				json!({"type":"string","minLength":1,"maxLength":255,"pattern":"^[!-~]+$"})
			}
			Shape::Flatten(record, fields) if record.fields.is_empty() && fields.len() == 1 && fields[0].required => {
				json!({"type":"object","allOf":[self.schema(&fields[0].value,dir)?]})
			}
			Shape::Flatten(record, fields) if dir == Direction::Output => {
				let mut combined = record.clone();
				for field in fields {
					let Shape::Reference(name, args) = &field.value else {
						return Err("expected a flattened record".into());
					};
					let Shape::Record(inner) = &self.lock[&dir][name].shape else {
						return Err(format!("unsupported flattened type {name}"));
					};
					if !args.is_empty() || !field.required {
						return Err(format!("unsupported conditional or generic flatten {name}"));
					}
					for (key, value) in &inner.fields {
						if combined.fields.insert(key.clone(), value.clone()).is_some() {
							return Err(format!("duplicate flattened key {key}"));
						}
					}
				}
				self.record(&combined, dir)?
			}
			Shape::Unit => json!({"type":"null"}),
			Shape::Nullable(inner) => json!({"anyOf":[{"type":"null"},self.schema(inner,dir)?]}),
			Shape::Newtype(inner) | Shape::From(inner) | Shape::TryFrom(inner) | Shape::Into(inner) => {
				self.schema(inner, dir)?
			}
			Shape::Sequence(item) => json!({"type":"array","items":self.schema(item,dir)?}),
			Shape::Array(item, n) => json!({"type":"array","items":self.schema(item,dir)?,"minItems":n,"maxItems":n}),
			Shape::Tuple { items, required } => tuple(
				items.iter().map(|s| self.schema(s, dir)).collect::<Result<_, _>>()?,
				*required,
			),
			Shape::Map(key, item) if matches!(key.as_ref(),Shape::Scalar(k) if k=="string") => {
				json!({"type":"object","additionalProperties":self.schema(item,dir)?})
			}
			Shape::Record(record) => self.record(record, dir)?,
			Shape::Enum(Tag::External, variants)
				if variants.other.is_none() && variants.variants.values().all(|v| matches!(v, Shape::Unit)) =>
			{
				json!({"type":"string","enum":variants.variants.keys().collect::<Vec<_>>()})
			}
			Shape::Enum(Tag::Internal(tag), variants) if variants.other.is_none() => {
				let mut branches = vec![];
				for (key, body) in &variants.variants {
					let mut object = match body {
						Shape::Unit if dir == Direction::Output => {
							json!({"type":"object","additionalProperties":false})
						}
						Shape::Record(record) => {
							let mut record = record.clone();
							if let Layout::ObjectOrArray { fields, required } = &record.layout {
								let mut items = vec![json!({"const":key})];
								for name in fields {
									items.push(self.schema(&record.fields[name].value, dir)?);
								}
								branches.push(tuple(items, required + 1));
							}
							record.layout = Layout::Object;
							self.record(&record, dir)?
						}
						_ => return Err(format!("unsupported internal tag {tag} variant {key}")),
					};
					object["properties"][tag] = json!({"type":"string","const":key});
					if object.get("required").is_none() {
						object["required"] = json!([]);
					}
					object["required"]
						.as_array_mut()
						.expect("record requirements")
						.push(json!(tag));
					branches.push(object);
				}
				json!({"anyOf":branches})
			}
			Shape::Untagged(items) => {
				json!({"anyOf":items.iter().map(|s|self.schema(s,dir)).collect::<Result<Vec<_>,_>>()?})
			}
			Shape::Union(items) => {
				json!({"anyOf":items.iter().map(|s|self.schema(s,dir)).collect::<Result<Vec<_>,_>>()?})
			}
			_ => return Err(format!("unsupported OpenAPI shape {shape:?}")),
		})
	}

	fn patch(&mut self, target: &Shape) -> Result<Value, String> {
		let dir = Direction::Input;
		let Shape::Reference(name, args) = target else {
			return Err("expected a named merge target".into());
		};
		let Shape::Record(record) = &self.lock[&dir][name].shape else {
			return Err(format!("expected a record merge target {name}"));
		};
		if !args.is_empty() {
			return Err(format!("generic merge target {name}"));
		}
		let mut patch = record.clone();
		patch.layout = Layout::Object;
		patch.deny_unknown_fields = true;
		for (key, field) in &mut patch.fields {
			let value = match &field.value {
				Shape::Nullable(inner) => inner.as_ref(),
				other => other,
			};
			// Arrays replace wholesale. Nested objects instead depend on the
			// current document, so a create schema would reject valid patches.
			match value {
				Shape::Scalar(s) if s != "serde_json::value::Value" => {}
				Shape::Sequence(_) | Shape::Array(..) => {}
				Shape::Reference(n, args)
					if args.is_empty()
						&& let Shape::Enum(Tag::External, variants) = &self.lock[&dir][n].shape
						&& variants.variants.values().all(|s| matches!(s, Shape::Unit)) => {}
				_ => return Err(format!("unsupported nested merge for {name}.{key}")),
			}
			field.value = if field.required {
				value.clone()
			} else {
				Shape::Nullable(Box::new(value.clone()))
			};
			field.required = false;
		}
		self.record(&patch, dir)
	}

	fn record(&mut self, record: &Record<Shape>, dir: Direction) -> Result<Value, String> {
		let mut object = json!({"type":"object","properties":{}});
		let mut required = vec![];
		for (key, field) in &record.fields {
			if !field.aliases.is_empty() {
				return Err(format!("unsupported aliases for {key}"));
			}
			object["properties"][key] = self.schema(&field.value, dir)?;
			if field.required {
				required.push(key);
			}
		}
		if !required.is_empty() {
			object["required"] = json!(required);
		}
		if record.deny_unknown_fields {
			object["additionalProperties"] = json!(false);
		}
		if let Layout::ObjectOrArray { fields, required } = &record.layout {
			let array = tuple(
				fields.iter().map(|k| object["properties"][k].clone()).collect(),
				*required,
			);
			return Ok(json!({"anyOf":[object,array]}));
		}
		Ok(object)
	}
}

fn tuple(items: Vec<Value>, required: usize) -> Value {
	let mut schema = json!({"type":"array","minItems":required,"maxItems":items.len()});
	if !items.is_empty() {
		schema["prefixItems"] = json!(items);
	}
	schema
}

fn scalar(name: &str, dir: Direction) -> Result<Value, String> {
	Ok(match name {
		"serde_json::value::Value" => json!({}),
		"string" => json!({"type":"string"}),
		"rfc3339" => json!({"type":"string","format":"date-time"}),
		"char" => json!({"type":"string","minLength":1,"maxLength":1}),
		"bool" => json!({"type":"boolean"}),
		// serde_json writes NaN and infinities as null.
		"f32" | "f64" if dir == Direction::Output => json!({"anyOf":[{"type":"number"},{"type":"null"}]}),
		"f32" | "f64" => json!({"type":"number"}),
		_ if let Some((min, max)) = rust2_wire::http::integer_bounds(name) => {
			json!({"type":"integer","minimum":min,"maximum":max})
		}
		_ => return Err(format!("unsupported OpenAPI scalar {name}")),
	})
}
