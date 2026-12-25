//! The API changelog of one export's `api.json` against another's.

use std::collections::{BTreeMap, BTreeSet};

use anyhow::{Context, Result};
use serde_json::{Map, Value};

#[cfg(test)]
mod test;

/// Each kind of item an API lists, and how a changelog names it.
const KINDS: [(&str, &str); 6] = [
	("records", "struct"),
	("enums", "enum"),
	("objects", "type"),
	("callbacks", "trait"),
	("functions", "fn"),
	("constants", "const"),
];

/// What an API records beside what it declares: docs, source spans, the methods, which are items
/// of their own, and the exporter's proofs.
const INTERNAL: [&str; 11] = [
	"docs",
	"span",
	"methods",
	"leaf",
	"leaf_eq",
	"leaf_hash",
	"leaf_sized",
	"sizes",
	"no_block",
	"no_foreign_callback",
	"trivial_drop",
];

/// A Markdown changelog of `new`'s API against `old`'s, the export of version `since`, or of a
/// first release.
pub fn changelog(old: Option<&Value>, new: &Value, since: &str) -> Result<String> {
	let Some(old) = old else {
		return Ok("## API\n\nThe first release.\n".into());
	};
	let (before, after) = (Api::read(old)?, Api::read(new)?);
	let (old_items, new_items) = (before.items()?, after.items()?);
	let lacking = |ours: &BTreeMap<String, Value>, theirs: &BTreeMap<String, Value>| {
		(ours.keys())
			.filter(|item| !theirs.contains_key(*item))
			.cloned()
			.collect::<Vec<_>>()
	};
	let targets = |ours: &Api, theirs: &Api, verb: &str| {
		(ours.targets.iter())
			.filter(|target| !theirs.targets.contains(target))
			.map(|target| format!("{verb} `{target}`"))
			.collect::<Vec<_>>()
	};
	let changed = (old_items.iter())
		.filter(|(item, was)| new_items.get(*item).is_some_and(|is| is != *was))
		.map(|(item, _)| item.clone())
		.collect();
	let sections = [
		(
			"Targets",
			[targets(&before, &after, "Removed"), targets(&after, &before, "Added")].concat(),
		),
		("Removed", lacking(&old_items, &new_items)),
		("Changed", changed),
		("Renamed", renames(old, new)?),
		("Added", lacking(&new_items, &old_items)),
	];
	let mut text = format!("## API changes since {since}\n");
	for (title, lines) in &sections {
		if !lines.is_empty() {
			text += &format!("\n### {title}\n\n");
			text.extend(lines.iter().map(|line| format!("- {line}\n")));
		}
	}
	if sections.iter().all(|(_, lines)| lines.is_empty()) {
		text += "\nNone.\n";
	}
	Ok(text)
}

struct Api<'a> {
	api: &'a Value,
	targets: Vec<&'a str>,
}

impl<'a> Api<'a> {
	fn read(export: &'a Value) -> Result<Self> {
		let api = export.get("api").context("api.json holds no api")?;
		let targets = (array(api, "targets")?.iter())
			.map(|target| target.as_str().context("a target is no string"))
			.collect::<Result<_>>()?;
		Ok(Self { api, targets })
	}

	/// Each item by how a changelog names it, with what it declares. Types are named, not indexed,
	/// so an item added elsewhere changes no other.
	fn items(&self) -> Result<BTreeMap<String, Value>> {
		let mut items = BTreeMap::new();
		for (kind, label) in KINDS {
			for item in array(self.api, kind)? {
				let label = if kind == "functions" { accessor(item) } else { label };
				let mut declared = self.resolve(item)?;
				// Only word-sized opaque values use this proof to choose a public binding type.
				if kind == "records"
					&& let Some(Value::Object(opaque)) = declared.get_mut("opaque")
					&& opaque.get("size").and_then(Value::as_u64).is_some_and(|size| size > 8)
				{
					opaque.remove("dense");
				}
				items.insert(format!("{label} `{}`", path(item)?), declared);
				if kind != "functions" && item.get("methods").is_some() {
					for method in array(item, "methods")? {
						items.insert(
							format!("{} `{}`", accessor(method), path(method)?),
							self.resolve(method)?,
						);
					}
				}
			}
		}
		Ok(items)
	}

	/// The name of the `index`th item of a kind.
	fn name(&self, kind: &str, index: u64) -> Result<Value> {
		let item = (array(self.api, kind)?.get(usize::try_from(index)?))
			.with_context(|| format!("the api names {kind} {index}, which it lacks"))?;
		path(item).map(Value::String)
	}

	fn resolve(&self, value: &Value) -> Result<Value> {
		let fields = match value {
			Value::Object(fields) => fields,
			Value::Array(values) => return values.iter().map(|value| self.resolve(value)).collect(),
			value => return Ok(value.clone()),
		};
		if fields.len() == 1
			&& let Some((key, inner)) = fields.iter().next()
			&& let Some(named) = self.reference(key, inner)?
		{
			return Ok(Value::Object(Map::from_iter([(key.clone(), named)])));
		}
		let mut declared = self.fields(fields, &INTERNAL)?;
		if let Some(mask) = fields.get("on").and_then(Value::as_u64) {
			let on = (self.targets.iter().enumerate())
				.filter(|&(bit, _)| mask >> bit & 1 != 0)
				.map(|(_, target)| Value::from(*target));
			declared.insert("on".into(), on.collect());
		}
		Ok(Value::Object(declared))
	}

	fn fields(&self, fields: &Map<String, Value>, without: &[&str]) -> Result<Map<String, Value>> {
		(fields.iter())
			.filter(|(key, _)| !without.contains(&key.as_str()))
			.map(|(key, value)| Ok((key.clone(), self.resolve(value)?)))
			.collect()
	}

	/// What a one-field object holds, where it refers to an item by index or is a field's access.
	fn reference(&self, key: &str, inner: &Value) -> Result<Option<Value>> {
		Ok(match (key, inner) {
			("Record", Value::Number(index)) => Some(self.name("records", index.as_u64().context("an index")?)?),
			("Enum", Value::Number(index)) => Some(self.name("enums", index.as_u64().context("an index")?)?),
			("Object", Value::Number(index)) => Some(self.name("objects", index.as_u64().context("an index")?)?),
			("Callback", Value::Array(values)) => match values.split_first() {
				Some((Value::Number(index), rest)) => {
					let mut named = vec![self.name("callbacks", index.as_u64().context("an index")?)?];
					for value in rest {
						named.push(self.resolve(value)?);
					}
					Some(Value::Array(named))
				}
				_ => None,
			},
			("Made", Value::Object(made)) => match made.get("object").and_then(Value::as_u64) {
				Some(index) => {
					let mut named = self.resolve(inner)?;
					named["object"] = self.name("objects", index)?;
					Some(named)
				}
				None => None,
			},
			("Field", Value::Object(access)) => {
				Some(Value::Object(self.fields(access, &["read", "unfrozen", "copy"])?))
			}
			_ => None,
		})
	}
}

fn array<'a>(value: &'a Value, key: &str) -> Result<&'a Vec<Value>> {
	(value.get(key).and_then(Value::as_array)).with_context(|| format!("api.json holds no {key}"))
}

/// The path an item is shown at, or its own where the export shows it at no other.
fn path(item: &Value) -> Result<String> {
	let parts = |key| {
		item.get(key)
			.and_then(Value::as_array)
			.filter(|parts| !parts.is_empty())
	};
	let parts = parts("shown")
		.or_else(|| parts("path"))
		.context("an api item has no path")?;
	let parts: Option<Vec<_>> = parts.iter().map(Value::as_str).collect();
	Ok(parts.context("an api item's path is no list of strings")?.join("::"))
}

/// How a changelog names a function: a field's getter and setter share its path.
fn accessor(function: &Value) -> &'static str {
	match function.pointer("/access/Field") {
		Some(field) if field["set"] == true => "set",
		Some(_) => "get",
		None => "fn",
	}
}

/// The new spelling of each name a language's binding keeps the key of, sorted.
fn renames(old: &Value, new: &Value) -> Result<Vec<String>> {
	type Names = BTreeMap<String, BTreeMap<String, String>>;
	let read = |export: &Value| match export.get("names") {
		Some(names) => serde_json::from_value::<Names>(names.clone()).context("api.json's names"),
		None => Ok(Names::new()),
	};
	let (before, after) = (read(old)?, read(new)?);
	let mut lines = Vec::new();
	for (language, before) in &before {
		let Some(after) = after.get(language) else {
			continue;
		};
		// The unsuffixed exception key aliases one of its native classes. Skip it if the old class
		// name survives or its specific key reports the rename.
		let aliases: BTreeSet<_> = (before.iter().filter(|(key, _)| after.contains_key(*key)))
			.chain(after)
			.filter(|(key, _)| key.starts_with("error "))
			.filter_map(|(key, name)| Some((key.split_once(" / as ")?.0, name)))
			.collect();
		for (key, was) in before {
			let Some(is) = after.get(key).filter(|is| *is != was) else {
				continue;
			};
			if aliases.contains(&(key.as_str(), was)) {
				continue;
			}
			let (owner, suffix) = key.split_once(" / ").unwrap_or((key, ""));
			// The C prefix is binding-wide metadata.
			let Some((kind, path)) = owner.split_once(' ') else {
				continue;
			};
			let kind = if kind == "error" { "exception class for" } else { kind };
			let suffix = match suffix.strip_prefix("omitted ") {
				_ if suffix.is_empty() => String::new(),
				Some("") => " / overload with all Rust parameters".into(),
				Some(indices) => format!(" / overload omitting Rust parameter indices {indices} (zero-based)"),
				None => suffix.split(" / ").map(|part| format!(" / {}", member(part))).collect(),
			};
			lines.push(format!(
				"{language} {kind} {}{suffix} from {} to {}",
				code(path),
				code(was),
				code(is)
			));
		}
	}
	lines.sort();
	Ok(lines)
}

/// A spelling as Markdown code. A Swift identifier can include its own backticks.
fn code(spelling: &str) -> String {
	if spelling.contains('`') {
		format!("`` {spelling} ``")
	} else {
		format!("`{spelling}`")
	}
}

fn member(part: &str) -> String {
	match part.split_once(' ') {
		Some((kind @ ("as" | "field" | "variant" | "member"), name)) => format!("{kind} {}", code(name)),
		_ => part.into(),
	}
}
