//! The public API surface of a crate's rustdoc JSON, as a set of atoms keyed by import path and
//! normalized signature, so the atoms only the current side has are its compatible additions.
//!
//! `cargo-semver-checks` reads no lint configuration from rustdoc JSON alone, so its allow-level
//! minor lints (`function_added`, `inherent_method_added`, `function_now_const`, ...) never fire;
//! this diff covers them. A changed atom counts as an addition: a respelled signature, renamed
//! generic, or moved external type is over-reported as one rather than missed, and a change the
//! lints call a break floors the crate at a break anyway. Members of a type callers can reach
//! but not name (returned from a function, defined in a private module) are not walked.

use std::collections::{BTreeMap, BTreeSet, VecDeque};

use anyhow::{Context, Result};
use serde_json::{Map, Value};

use crate::api::{Finding, Source};

/// Each atom of `doc`'s public API, with how it reads in a report (`function alpha::f`), under
/// the kind it belongs to.
type Surface = BTreeMap<String, (String, String)>;

/// The additions `current` makes to `baseline`'s public API: one finding per item kind.
pub fn added(baseline: &Value, current: &Value) -> Result<Vec<Finding>> {
	let before = surface(baseline).context("walking the published rustdoc JSON")?;
	let after = surface(current).context("walking the current rustdoc JSON")?;
	let mut by_kind: BTreeMap<String, Vec<String>> = BTreeMap::new();
	for (atom, (kind, shown)) in &after {
		if !before.contains_key(atom) {
			let items = by_kind.entry(kind.clone()).or_default();
			if !items.contains(shown) {
				items.push(shown.clone());
			}
		}
	}
	Ok(by_kind
		.into_iter()
		.map(|(kind, mut items)| {
			items.sort();
			Finding {
				source: Source::Rustdoc,
				message: format!("{} added or changed", kind.replace('_', " ")),
				id: Some(kind),
				items,
			}
		})
		.collect())
}

struct Doc<'a> {
	index: &'a Map<String, Value>,
	paths: &'a Map<String, Value>,
	crates: &'a Map<String, Value>,
	/// Each local item's shortest import path, which keys its members.
	keys: BTreeMap<u64, String>,
}

fn surface(doc: &Value) -> Result<Surface> {
	let index = doc["index"].as_object().context("rustdoc JSON has no index")?;
	let paths = doc["paths"].as_object().context("rustdoc JSON has no paths")?;
	let crates = doc["external_crates"]
		.as_object()
		.context("rustdoc JSON has no external_crates")?;
	let root = doc["root"].as_u64().context("rustdoc JSON has no root")?;
	let root_name = index
		.get(&root.to_string())
		.and_then(|r| r["name"].as_str())
		.context("rustdoc JSON's root has no name")?;
	let mut doc = Doc {
		index,
		paths,
		crates,
		keys: BTreeMap::new(),
	};
	let mut out = Surface::new();
	// Every import path of every public item, shortest first. A module enters once by name, so
	// a module re-exporting itself ends, and once per prefix a glob imports it under, which adds
	// no segment.
	let mut named: Vec<(u64, String)> = Vec::new();
	let mut entered = BTreeSet::from([root]);
	let mut globbed: BTreeSet<(u64, String)> = BTreeSet::new();
	let mut queue = VecDeque::from([(root, root_name.to_string())]);
	while let Some((module, prefix)) = queue.pop_front() {
		for child in ids(&item(index, module)["inner"]["module"]["items"]) {
			let Some(it) = index.get(&child.to_string()) else {
				continue;
			};
			if it["visibility"] != "public" || hidden(it) {
				continue;
			}
			let (kind, inner) = kind(it);
			let (target, name) = if kind == "use" {
				let name = inner["name"].as_str().unwrap_or_default();
				match inner["id"].as_u64().filter(|id| index.contains_key(&id.to_string())) {
					Some(target) if inner["is_glob"] == true => {
						// A glob of a module imports its items here; one of an enum, its variants.
						match self::kind(item(index, target)) {
							("module", _) => {
								if globbed.insert((target, prefix.clone())) {
									queue.push_back((target, prefix.clone()));
								}
							}
							("enum", e) => {
								for variant in ids(&e["variants"]) {
									let variant = item(index, variant);
									if !hidden(variant) {
										let name = variant["name"].as_str().unwrap_or_default();
										let path = format!("{prefix}::{name}");
										out.insert(
											format!("path {path} variant"),
											("variant".into(), format!("variant {path}")),
										);
									}
								}
							}
							_ => {}
						}
						continue;
					}
					Some(target) => (target, name),
					None => {
						// A re-export of an item rustdoc did not inline: its source path is all there is.
						let source = inner["source"].as_str().unwrap_or_default();
						let glob = if inner["is_glob"] == true { "::*" } else { "" };
						let path = format!("{prefix}::{name}{glob}");
						out.insert(format!("use {path} = {source}"), ("use".into(), format!("use {path}")));
						continue;
					}
				}
			} else {
				(child, it["name"].as_str().unwrap_or_default())
			};
			let path = format!("{prefix}::{name}");
			if kind_of(index, target) == "module" {
				if item(index, target)["inner"]["module"]["is_stripped"] == true {
					continue;
				}
				if entered.insert(target) {
					queue.push_back((target, path.clone()));
				}
			}
			named.push((target, path));
		}
	}
	for (id, path) in &named {
		doc.keys.entry(*id).or_insert_with(|| path.clone());
	}
	for (id, path) in &named {
		let it = item(index, *id);
		let (kind, _) = kind(it);
		// Each import path is API; the item's own atoms and members go under its shortest.
		out.insert(
			format!("path {path} {kind}"),
			(kind.to_string(), format!("{kind} {path}")),
		);
		if doc.keys[id] == *path {
			doc.atoms(it, path, &mut out);
		}
	}
	Ok(out)
}

/// Whether `#[doc(hidden)]` keeps an item out of the API, as `cargo-semver-checks` reads it.
fn hidden(it: &Value) -> bool {
	it["attrs"]
		.as_array()
		.into_iter()
		.flatten()
		.any(|a| a["other"].as_str().is_some_and(|o| o.contains("doc(hidden)")))
}

fn item(index: &Map<String, Value>, id: u64) -> &Value {
	index.get(&id.to_string()).unwrap_or(&Value::Null)
}

/// An item's kind and its kind's object, such as `("function", {sig, generics, header, ...})`.
fn kind(item: &Value) -> (&str, &Value) {
	match item["inner"].as_object().and_then(|o| o.iter().next()) {
		Some((kind, inner)) => (kind.as_str(), inner),
		None => ("", &Value::Null),
	}
}

/// Whether a field is as public as its parent: a variant's fields are `default`, and a private
/// field is `crate` in the crate root but `restricted` inside a module.
fn field_public(field: &Value) -> bool {
	field["visibility"] == "public" || field["visibility"] == "default"
}

fn kind_of(index: &Map<String, Value>, id: u64) -> &str {
	kind(item(index, id)).0
}

/// Every integer under `value`, which holds only item ids where this reads it.
fn ids(value: &Value) -> Vec<u64> {
	match value {
		Value::Number(n) => n.as_u64().into_iter().collect(),
		Value::Array(a) => a.iter().flat_map(ids).collect(),
		Value::Object(o) => o.values().flat_map(ids).collect(),
		_ => Vec::new(),
	}
}

impl Doc<'_> {
	/// The atoms of `it`, named `key`, and of its members.
	fn atoms(&self, it: &Value, key: &str, out: &mut Surface) {
		let (kind, inner) = kind(it);
		self.atom(kind, key, it, None, out);
		let public = |id: &u64| {
			let member = item(self.index, *id);
			member["visibility"] != "crate" && !hidden(member)
		};
		match kind {
			"struct" | "union" => {
				self.fields(key, inner, out);
				self.impls(key, &inner["impls"], out);
			}
			"enum" => {
				for id in ids(&inner["variants"]).iter().filter(|id| public(id)) {
					let variant = item(self.index, *id);
					let path = format!("{key}::{}", variant["name"].as_str().unwrap_or_default());
					self.atom("variant", &path, variant, None, out);
					self.fields(&path, &variant["inner"]["variant"], out);
				}
				self.impls(key, &inner["impls"], out);
			}
			"trait" => {
				for id in ids(&inner["items"]).iter().filter(|id| public(id)) {
					let member = item(self.index, *id);
					let path = format!("{key}::{}", member["name"].as_str().unwrap_or_default());
					self.atom(kind_of(self.index, *id), &path, member, None, out);
				}
				for id in ids(&inner["implementations"]) {
					self.implementation(&format!("{key} for"), item(self.index, id), out);
				}
			}
			_ => {}
		}
	}

	/// The public fields of a struct, union, or variant, named under `key`.
	fn fields(&self, key: &str, inner: &Value, out: &mut Surface) {
		for id in ids(&inner["kind"]).into_iter().chain(ids(&inner["fields"])) {
			let field = item(self.index, id);
			if field_public(field) && !hidden(field) {
				let path = format!("{key}.{}", field["name"].as_str().unwrap_or_default());
				self.atom("struct_field", &path, field, None, out);
			}
		}
	}

	/// The impls on the type named `key` that callers write against, and an inherent impl's items.
	fn impls(&self, key: &str, list: &Value, out: &mut Surface) {
		for id in ids(list) {
			let imp = item(self.index, id);
			if !imp["inner"]["impl"]["blanket_impl"].is_null() {
				continue;
			}
			if imp["inner"]["impl"]["trait"].is_null() {
				// An inherent item is callable as far as its impl's bounds and self type allow.
				let bounds = serde_json::json!({
					"generics": imp["inner"]["impl"]["generics"],
					"for": imp["inner"]["impl"]["for"],
				});
				for member in ids(&imp["inner"]["impl"]["items"]) {
					let member = item(self.index, member);
					if member["visibility"] != "public" || hidden(member) {
						continue;
					}
					let path = format!("{key}::{}", member["name"].as_str().unwrap_or_default());
					self.atom(kind(member).0, &path, member, Some(&bounds), out);
				}
			} else {
				self.implementation(key, imp, out);
			}
		}
	}

	/// Whether `path` (a `{path, id}` object) names a local item callers cannot name.
	fn unnameable(&self, path: &Value) -> bool {
		path["id"].as_u64().is_some_and(|id| {
			let local = match self.index.get(&id.to_string()) {
				Some(it) => it["crate_id"] == 0,
				None => self.paths.get(&id.to_string()).is_some_and(|p| p["crate_id"] == 0),
			};
			local && !self.keys.contains_key(&id)
		})
	}

	/// One trait impl, shown as `impl Trait for <shown>`, unless its trait or type is a local one
	/// callers cannot name.
	fn implementation(&self, shown: &str, imp: &Value, out: &mut Surface) {
		let inner = &imp["inner"]["impl"];
		if self.unnameable(&inner["trait"]) || self.unnameable(&inner["for"]["resolved_path"]) {
			return;
		}
		let mut normalized = serde_json::json!({
			"generics": inner["generics"],
			"trait": inner["trait"],
			"for": inner["for"],
			"is_unsafe": inner["is_unsafe"],
			"is_negative": inner["is_negative"],
		});
		self.normalize(&mut normalized);
		let negative = if inner["is_negative"] == true { "!" } else { "" };
		let name = inner["trait"]["path"].as_str().unwrap_or_default();
		let target = inner["for"]["resolved_path"]["path"].as_str();
		let shown = match (shown.strip_suffix(" for"), target) {
			// Reached from the trait: name the type it is for.
			(Some(_), Some(target)) => format!("impl {negative}{name} for {target}"),
			(Some(_), None) => format!("impl {negative}{name} for a type"),
			(None, _) => format!("impl {negative}{name} for {shown}"),
		};
		out.insert(format!("impl {normalized}"), ("impl".into(), shown));
	}

	/// One atom for item `it`, named `key`: its kind, API attributes, whether it is deprecated,
	/// its normalized signature, and the bounds and self type of the impl holding it, if any, leaving out its
	/// members (which take their own atoms) and its bodies.
	fn atom(&self, kind: &str, key: &str, it: &Value, bounds: Option<&Value>, out: &mut Surface) {
		let mut inner = it["inner"][kind].clone();
		if let Value::Object(o) = &mut inner {
			for member in ["items", "impls", "variants", "implementations", "fields"] {
				o.remove(member);
			}
			// A plain struct's or struct variant's field list too; a tuple's stays as its public
			// positions and whether it has a private one, since how many it has is not API.
			if let Some(Value::Object(shape)) = o.get_mut("kind") {
				for fields in shape.values_mut().filter_map(Value::as_object_mut) {
					fields.remove("fields");
				}
				if let Some(Value::Array(tuple)) = shape.get_mut("tuple") {
					let public: Vec<bool> = tuple
						.iter()
						.map(|f| f.as_u64().is_some_and(|id| field_public(item(self.index, id))))
						.collect();
					// As text, since normalizing reads every number as an id.
					let positions: Vec<String> = (0..public.len())
						.filter(|&i| public[i])
						.map(|i| i.to_string())
						.collect();
					let private = public.contains(&false);
					shape.insert(
						"tuple".into(),
						serde_json::json!({"public": positions, "private": private}),
					);
				}
			}
			match kind {
				// A constant's or static's value is behavior, not API; a default's presence is.
				"constant" => {
					o.remove("const");
				}
				"static" => {
					o.remove("expr");
				}
				"assoc_const" => {
					let default = o.remove("value").is_some_and(|v| !v.is_null());
					o.insert("value".into(), default.into());
				}
				"function" => {
					// Parameter names are no API.
					if let Some(inputs) = o.get_mut("sig").and_then(|s| s.get_mut("inputs")) {
						for input in inputs.as_array_mut().into_iter().flatten() {
							if let Some(pair) = input.as_array_mut() {
								pair[0] = Value::Null;
							}
						}
					}
				}
				_ => {}
			}
		} else {
			// A declarative macro's inner is its source text, whose body is no API.
			inner = Value::Null;
		}
		// Codegen and doc attributes (`other`, such as `#[inline]`) and a deprecation's wording
		// are no API.
		let attrs: Vec<&Value> = it["attrs"]
			.as_array()
			.into_iter()
			.flatten()
			.filter(|a| a.get("other").is_none())
			.collect();
		let mut atom = serde_json::json!({
			"inner": inner,
			"attrs": attrs,
			"deprecated": !it["deprecation"].is_null(),
			"bounds": bounds,
		});
		self.normalize(&mut atom);
		out.insert(
			format!("{kind} {key} {atom}"),
			(kind.to_string(), format!("{kind} {key}")),
		);
	}

	/// Replace each path an item id resolves with a stable name, its local import path or its
	/// defining crate and module path, since ids differ between builds; keep remaining ids (a
	/// tuple struct's fields) only as their presence.
	fn normalize(&self, value: &mut Value) {
		match value {
			Value::Array(a) => a.iter_mut().for_each(|v| self.normalize(v)),
			Value::Object(o) => {
				if let Some(id) = o.get("id").and_then(Value::as_u64)
					&& o.get("path").is_some_and(Value::is_string)
				{
					o.remove("id");
					o.insert("path".into(), self.name(id).into());
				}
				o.values_mut().for_each(|v| self.normalize(v));
			}
			Value::Number(_) => *value = Value::Bool(true),
			_ => {}
		}
	}

	fn name(&self, id: u64) -> String {
		if let Some(key) = self.keys.get(&id) {
			return key.clone();
		}
		let Some(summary) = self.paths.get(&id.to_string()) else {
			return String::new();
		};
		let mut path: Vec<&str> = summary["path"]
			.as_array()
			.into_iter()
			.flatten()
			.filter_map(Value::as_str)
			.collect();
		if let Some(krate) = summary["crate_id"]
			.as_u64()
			.filter(|&k| k != 0)
			.and_then(|k| self.crates.get(&k.to_string()))
			.and_then(|k| k["name"].as_str())
			&& let Some(first) = path.first_mut()
		{
			*first = krate;
		}
		path.join("::")
	}
}

#[cfg(test)]
mod tests {
	use super::*;
	use serde_json::json;

	/// A rustdoc JSON document of `items`, each `(id, name, inner)`, public, under root module 0.
	fn doc(items: &[(u64, &str, Value)], root_items: &[u64]) -> Value {
		let mut index = serde_json::Map::new();
		index.insert(
			"0".into(),
			json!({"name": "x", "visibility": "public", "attrs": [], "deprecation": null,
				"inner": {"module": {"is_crate": true, "items": root_items, "is_stripped": false}}}),
		);
		for (id, name, inner) in items {
			index.insert(
				id.to_string(),
				json!({"name": name, "visibility": "public", "attrs": [], "deprecation": null, "inner": inner}),
			);
		}
		json!({"root": 0, "index": index, "paths": {}, "external_crates": {}})
	}

	fn function(is_const: bool, input: &str) -> Value {
		json!({"function": {
			"sig": {"inputs": [[input, {"primitive": "u8"}]], "output": null, "is_c_variadic": false},
			"generics": {"params": [], "where_predicates": []},
			"header": {"is_const": is_const, "is_unsafe": false, "is_async": false, "abi": "Rust"},
			"has_body": true,
		}})
	}

	fn shown(findings: &[Finding]) -> Vec<String> {
		findings.iter().flat_map(|f| f.items.clone()).collect()
	}

	#[test]
	fn reports_new_and_loosened_items_but_not_renames_or_bodies() {
		let base = doc(&[(1, "f", function(false, "a"))], &[1]);
		// Renaming a parameter and reordering ids changes nothing.
		let same = doc(&[(7, "f", function(false, "b"))], &[7]);
		assert!(added(&base, &same).unwrap().is_empty());
		// A new function, and `f` made `const`.
		let grown = doc(
			&[(1, "f", function(true, "a")), (2, "g", function(false, "a"))],
			&[1, 2],
		);
		assert_eq!(
			shown(&added(&base, &grown).unwrap()),
			["function x::f", "function x::g"]
		);
	}

	#[test]
	fn walks_reexports_modules_and_members() {
		let base = doc(
			&[
				(
					1,
					"inner",
					json!({"module": {"is_crate": false, "items": [2], "is_stripped": true}}),
				),
				(
					2,
					"S",
					json!({"struct": {"kind": {"plain": {"fields": [], "has_stripped_fields": true}},
					"generics": {"params": [], "where_predicates": []}, "impls": [3]}}),
				),
				(
					3,
					"",
					json!({"impl": {"is_unsafe": false, "generics": {"params": [], "where_predicates": []},
					"trait": null, "for": {"resolved_path": {"path": "S", "id": 2, "args": null}},
					"items": [], "is_negative": false, "is_synthetic": false, "blanket_impl": null}}),
				),
				(
					4,
					"S",
					json!({"use": {"source": "inner::S", "name": "S", "id": 2, "is_glob": false}}),
				),
			],
			&[4],
		);
		// A method on S, a public field, a module, and a re-export of S under a second name.
		let mut grown = base.clone();
		let index = grown["index"].as_object_mut().unwrap();
		index["3"]["inner"]["impl"]["items"] = json!([5]);
		index.insert(
			"5".into(),
			json!({"name": "m", "visibility": "public", "attrs": [], "deprecation": null, "inner": function(false, "a")}),
		);
		index["2"]["inner"]["struct"]["kind"]["plain"]["fields"] = json!([6]);
		index.insert(
			"6".into(),
			json!({"name": "a", "visibility": "public", "attrs": [], "deprecation": null, "inner": {"struct_field": {"primitive": "u8"}}}),
		);
		index.insert(
			"8".into(),
			json!({"name": "T", "visibility": "public", "attrs": [], "deprecation": null,
				"inner": {"use": {"source": "inner::S", "name": "T", "id": 2, "is_glob": false}}}),
		);
		index.insert(
			"9".into(),
			json!({"name": "m", "visibility": "public", "attrs": [], "deprecation": null,
				"inner": {"module": {"is_crate": false, "items": [], "is_stripped": false}}}),
		);
		index["0"]["inner"]["module"]["items"] = json!([4, 8, 9]);
		assert_eq!(
			shown(&added(&base, &grown).unwrap()),
			["function x::S::m", "module x::m", "struct x::T", "struct_field x::S.a"]
		);
		// The private module itself is no path, and a non-inlined re-export is kept by its source.
		let external = doc(
			&[(
				4,
				"Arc",
				json!({"use": {"source": "std::sync::Arc", "name": "Arc", "id": 99, "is_glob": false}}),
			)],
			&[4],
		);
		assert_eq!(shown(&added(&base, &external).unwrap()), ["use x::Arc"]);
	}
}
