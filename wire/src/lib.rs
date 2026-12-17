//! Directional wire schemas and structural compatibility for serde JSON.

use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};

pub mod http;

#[cfg(test)]
mod test;

/// Which side of the contract the new code implements.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum Direction {
	/// The new reader must accept old requests.
	Input,
	/// Old readers must accept the new responses.
	Output,
}

/// A key in one direction, after serde renames, skips and defaults.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Field<T> {
	/// The shape of a present value, including whether it can be null.
	pub value: T,
	/// A writer always emits this key, or a reader requires it.
	pub required: bool,
	/// Other spellings accepted by the reader.
	pub aliases: BTreeSet<String>,
}

/// A derived struct may also accept an array in declaration order.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub enum Layout {
	/// Writers, flattened structs and map-only readers.
	Object,
	/// Readers accepting both JSON objects and positional arrays.
	ObjectOrArray {
		/// Keys into the record, excluding skipped fields.
		fields: Vec<String>,
		/// Minimum length, including every slot through the last field without a default.
		required: usize,
	},
}

/// The named fields of a JSON object, separate from flattened contributions.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Record<T> {
	/// Representations accepted or emitted in this direction.
	pub layout: Layout,
	/// Keys indexed by wire name.
	pub fields: BTreeMap<String, Field<T>>,
	/// Whether an unrecognized key fails deserialization.
	pub deny_unknown_fields: bool,
}

impl<T> Default for Record<T> {
	fn default() -> Self {
		Self {
			layout: Layout::Object,
			fields: BTreeMap::new(),
			deny_unknown_fields: false,
		}
	}
}

/// A structural break, relative to the live enclosing type.
#[derive(Debug, PartialEq, Eq)]
pub enum Break<'a> {
	/// Unknown keys were accepted and now fail.
	UnknownFields,
	/// An unknown tag is no longer handled by the same fallback variant.
	UnknownTag,
	/// A key or variant disappeared.
	Removed(&'a str),
	/// A new key or variant cannot cross the boundary.
	Added(&'a str),
	/// The reader can no longer rely on the key being present.
	Presence(&'a str),
	/// A value changed representation.
	Value(&'a str),
	/// A previously accepted spelling disappeared.
	Alias(&'a str),
}

impl Record<Shape> {
	/// Compare resolved fields in canonical name order. The caller maps breaks to source spans.
	pub fn changes<'a>(&'a self, new: &'a Self, direction: Direction) -> Vec<Break<'a>> {
		self.changes_by(new, direction, |a, b| a.changes(b, direction).is_empty())
	}

	fn changes_by<'a>(
		&'a self,
		new: &'a Self,
		direction: Direction,
		compatible: impl Fn(&Shape, &Shape) -> bool,
	) -> Vec<Break<'a>> {
		let mut breaks = Vec::new();
		// Comparing the named values below covers each preserved slot. Even
		// equally typed fields cannot trade places without rerouting a value.
		if direction == Direction::Input
			&& let Layout::ObjectOrArray { fields, required } = &self.layout
			&& !matches!(&new.layout, Layout::ObjectOrArray { fields: next, required: min }
				if next.starts_with(fields) && min <= required)
		{
			breaks.push(Break::Value("positional fields"));
		}
		if direction == Direction::Input && !self.deny_unknown_fields && new.deny_unknown_fields {
			breaks.push(Break::UnknownFields);
		}
		for (name, old) in &self.fields {
			let Some(field) = new.fields.get(name) else {
				breaks.push(Break::Removed(name));
				continue;
			};
			if !compatible(&old.value, &field.value) {
				breaks.push(Break::Value(name));
			}
			let (writer, reader) = match direction {
				Direction::Input => (old, field),
				Direction::Output => (field, old),
			};
			if reader.required && !writer.required {
				breaks.push(Break::Presence(name));
			}
			if direction == Direction::Input {
				breaks.extend(old.aliases.difference(&field.aliases).map(|alias| Break::Alias(alias)));
			}
		}
		for (name, field) in &new.fields {
			if !self.fields.contains_key(name)
				&& match direction {
					Direction::Input => field.required,
					Direction::Output => self.deny_unknown_fields,
				} {
				breaks.push(Break::Added(name));
			}
		}
		breaks
	}
}

/// Named alternatives of a tagged enum. Untagged enums additionally depend on trial order.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Tagged<T> {
	/// Variants by wire name, including the unit variant used as a fallback.
	pub variants: BTreeMap<String, T>,
	/// The unit variant accepting unknown tags, when present.
	pub other: Option<String>,
}

impl Tagged<Shape> {
	/// Compare alternatives after the tag representation itself has been checked.
	fn changes<'a>(&'a self, new: &'a Self, direction: Direction, tag: &Tag) -> Vec<Break<'a>> {
		let mut breaks = Vec::new();
		for (name, value) in &self.variants {
			match new.variants.get(name) {
				None => breaks.push(Break::Removed(name)),
				Some(next) if !value.changes(next, direction).is_empty() => breaks.push(Break::Value(name)),
				Some(_) => {}
			}
		}
		if direction == Direction::Input && self.other.is_some() && new.other != self.other {
			breaks.push(Break::UnknownTag);
		}
		for (name, payload) in &new.variants {
			if self.variants.contains_key(name) {
				continue;
			}
			// Internal unit fallbacks discard the remaining object. Adjacent and
			// external fallbacks deserialize the content as a unit instead.
			let compatible = match direction {
				Direction::Input => self.other.is_none() || matches!(payload, Shape::Unit),
				Direction::Output => {
					self.other.is_some() && (matches!(tag, Tag::Internal(_)) || matches!(payload, Shape::Unit))
				}
			};
			if !compatible {
				breaks.push(Break::Added(name));
			}
		}
		breaks
	}
}

/// A lock contains independent reader and writer graphs, keyed by fully qualified Rust path.
pub type Lock = BTreeMap<Direction, BTreeMap<String, Definition>>;

/// Documentation is carried for generators but does not affect compatibility.
#[derive(Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Definition {
	/// Type parameters in declaration order.
	pub parameters: Vec<String>,
	/// Documentation keyed by member path, with the empty path for the type.
	pub docs: BTreeMap<String, String>,
	/// Representation for this direction.
	pub shape: Shape,
}

/// JSON representation, retaining named references so recursive types have finite locks.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub enum Shape {
	/// An input consumed by Serde without interpreting its JSON value.
	Ignored,
	/// A verified codec narrows this shape with a named value predicate.
	Checked {
		predicate: String,
		value: Box<Shape>,
	},
	Unit,
	Scalar(String),
	Parameter(String),
	Reference(String, Vec<Shape>),
	Nullable(Box<Shape>),
	Sequence(Box<Shape>),
	Array(Box<Shape>, u64),
	Map(Box<Shape>, Box<Shape>),
	Tuple {
		items: Vec<Shape>,
		required: usize,
	},
	Encoded {
		encoding: String,
		bytes: Box<Shape>,
	},
	Newtype(Box<Shape>),
	Record(Record<Shape>),
	Flatten(Record<Shape>, Vec<Field<Shape>>),
	Enum(Tag, Tagged<Shape>),
	Untagged(Vec<Shape>),
	/// Infallible serde input conversion from this schema.
	From(Box<Shape>),
	/// Fallible serde input conversion with an application-defined predicate.
	TryFrom(Box<Shape>),
	/// Serde output conversion into this schema.
	Into(Box<Shape>),
	/// Unordered alternatives with no trial-reader precedence.
	Union(BTreeSet<Shape>),
}

/// How a tagged enum identifies its variant.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum Tag {
	External,
	Internal(String),
	Adjacent {
		tag: String,
		content: String,
		deny_unknown_fields: bool,
	},
}

impl Tag {
	fn compatible(&self, new: &Self, direction: Direction) -> bool {
		match (self, new) {
			(
				Self::Adjacent {
					tag,
					content,
					deny_unknown_fields: old,
				},
				Self::Adjacent {
					tag: new_tag,
					content: new_content,
					deny_unknown_fields: new,
				},
			) => tag == new_tag && content == new_content && (direction == Direction::Output || *old || !new),
			_ => self == new,
		}
	}
}

impl Shape {
	// A present value has the same JSON shape through a newtype or a conversion.
	fn representation(&self) -> &Self {
		match self {
			Self::From(inner) | Self::TryFrom(inner) | Self::Into(inner) | Self::Newtype(inner) => inner,
			_ => self,
		}
	}

	/// Structural breaks within one definition. Referenced definitions are compared separately.
	pub fn changes<'a>(&'a self, new: &'a Self, direction: Direction) -> Vec<Break<'a>> {
		if direction == Direction::Input && matches!(new, Self::TryFrom(_)) && !matches!(self, Self::TryFrom(_)) {
			return vec![Break::Value("added try_from")];
		}
		let conversion = |shape: &Self| matches!(shape, Self::From(_) | Self::TryFrom(_) | Self::Into(_));
		if conversion(self) || conversion(new) {
			// Serde supplies None to deserialize_option for a missing key, but rejects
			// deserialize_newtype_struct before the inner Option is reached.
			if direction == Direction::Input
				&& matches!(self, Self::From(inner) | Self::TryFrom(inner) if matches!(**inner, Self::Nullable(_)))
				&& matches!(new, Self::Newtype(_))
			{
				return vec![Break::Value("newly required input key")];
			}
			return self.representation().changes(new.representation(), direction);
		}
		match (self, new) {
			(_, Self::Ignored) if direction == Direction::Input => vec![],
			(
				Self::Checked {
					predicate: a,
					value: old,
				},
				Self::Checked {
					predicate: b,
					value: new,
				},
			) if a == b => old.changes(new, direction),
			(Self::Record(a), Self::Record(b)) => a.changes(b, direction),
			(Self::Flatten(a, x), Self::Flatten(b, y)) if x == y => a.changes(b, direction),
			(Self::Nullable(a), Self::Nullable(b))
			| (Self::Sequence(a), Self::Sequence(b))
			| (Self::Newtype(a), Self::Newtype(b)) => a.changes(b, direction),
			(Self::Array(a, n), Self::Array(b, m)) if n == m => a.changes(b, direction),
			(Self::Map(k, a), Self::Map(l, b)) if k.changes(l, direction).is_empty() => a.changes(b, direction),
			(Self::Union(a), Self::Union(b))
				if match direction {
					Direction::Input => a.is_subset(b),
					Direction::Output => b.is_subset(a),
				} =>
			{
				vec![]
			}
			(a, Self::Union(b)) if direction == Direction::Input && b.contains(a) => vec![],
			(Self::Union(a), b) if direction == Direction::Output && a.contains(b) => vec![],
			(Self::Enum(t, a), Self::Enum(u, b)) if t.compatible(u, direction) => a.changes(b, direction, t),
			(
				Self::Tuple {
					items: a,
					required: old,
				},
				Self::Tuple {
					items: b,
					required: new,
				},
			) if a.len() == b.len()
				&& (old == new || direction == Direction::Input && new <= old)
				&& a.iter().zip(b).all(|(a, b)| a.changes(b, direction).is_empty()) =>
			{
				vec![]
			}
			_ if self == new => vec![],
			_ => vec![Break::Value("representation")],
		}
	}
}

// Each argument is written in the caller's scope. Keep that scope when following
// a parameter through more than one generic definition.
struct Scope<'a, 's> {
	types: &'a BTreeMap<String, Definition>,
	bindings: Option<(&'a [String], &'a [Shape], &'s Scope<'a, 's>)>,
}

impl<'a> Scope<'a, '_> {
	fn bind<'s>(&'s self, target: &'a Definition, args: &'a [Shape]) -> Scope<'a, 's> {
		Scope {
			types: self.types,
			bindings: Some((&target.parameters, args, self)),
		}
	}

	fn argument(&self, name: &str) -> Result<Option<(&'a Shape, &Self)>, String> {
		let Some((params, args, parent)) = self.bindings else {
			return Ok(None);
		};
		let (_, arg) = params
			.iter()
			.zip(args)
			.find(|(p, _)| *p == name)
			.ok_or_else(|| format!("missing argument for {name}"))?;
		Ok(Some((arg, parent)))
	}

	// Key collection has already rejected cycles along flattened edges.
	fn flattened_option(&self, shape: &'a Shape) -> Result<bool, String> {
		match shape {
			Shape::Nullable(_) => Ok(true),
			Shape::Parameter(name) => match self.argument(name)? {
				Some((arg, parent)) => parent.flattened_option(arg),
				None => Ok(false),
			},
			Shape::Reference(name, args) => {
				let target = self.types.get(name).ok_or_else(|| format!("missing type {name}"))?;
				self.bind(target, args).flattened_option(&target.shape)
			}
			Shape::Checked { value: inner, .. }
			| Shape::Newtype(inner)
			| Shape::From(inner)
			| Shape::TryFrom(inner) => self.flattened_option(inner),
			_ => Ok(false),
		}
	}

	// A trial reader can steal a request from a later alternative, or turn
	// None into Some. Even a compatible widening of its dependencies matters.
	fn instances(&self, shape: &'a Shape, trial: bool, graph: &mut Graph<'a>) -> Result<(), String> {
		let trial = trial || matches!(shape, Shape::Untagged(_));
		let mut visit = |item| self.instances(item, trial, graph);
		match shape {
			Shape::Parameter(name) if trial => {
				if let Some((arg, parent)) = self.argument(name)? {
					parent.instances(arg, true, graph)?;
				}
			}
			Shape::Reference(name, args) => {
				for arg in args {
					visit(arg)?;
				}
				if !trial && args.is_empty() {
					return Ok(());
				}
				let target = self.types.get(name).ok_or_else(|| format!("missing type {name}"))?;
				if trial && graph.trials.insert(name, &target.shape).is_none() {
					// Arguments were visited in the caller. Follow each definition once,
					// even for recursive types whose arguments grow at every step.
					Scope {
						types: self.types,
						bindings: None,
					}
					.instances(&target.shape, true, graph)?;
				}
				if !args.is_empty()
					&& !graph
						.path
						.iter()
						.any(|s| matches!(s, Shape::Reference(n, _) if n == name))
				{
					let scope = self.bind(target, args);
					graph.path.push(shape);
					graph
						.objects
						.push((graph.path.clone(), &target.shape, scope.objects(&target.shape)?));
					scope.instances(&target.shape, false, graph)?;
					graph.path.pop();
				}
			}
			Shape::Record(record) | Shape::Flatten(record, _) => {
				for field in record.fields.values() {
					visit(&field.value)?;
				}
				if let Shape::Flatten(_, fields) = shape {
					for field in fields {
						self.instances(&field.value, trial || self.flattened_option(&field.value)?, graph)?;
					}
				}
			}
			Shape::Enum(_, tagged) => {
				for item in tagged.variants.values() {
					visit(item)?;
				}
			}
			Shape::Union(items) => {
				for item in items {
					visit(item)?;
				}
			}
			Shape::Tuple { items, .. } | Shape::Untagged(items) => {
				for item in items {
					visit(item)?;
				}
			}
			Shape::Map(key, value) => {
				visit(key)?;
				visit(value)?;
			}
			Shape::Checked { value: inner, .. }
			| Shape::Newtype(inner)
			| Shape::Nullable(inner)
			| Shape::From(inner)
			| Shape::TryFrom(inner)
			| Shape::Into(inner)
			| Shape::Sequence(inner)
			| Shape::Array(inner, _) => visit(inner)?,
			_ => {}
		}
		Ok(())
	}
}

/// Resolve the names competing for one object's keys, following only flattened edges.
/// A map (or an open generic) receives the remainder after named keys are claimed.
#[derive(Default)]
struct Keys<'a> {
	names: BTreeSet<&'a str>,
	remainder: bool,
}

impl<'a> Keys<'a> {
	fn claim(&mut self, name: &'a str) -> Result<(), String> {
		if !self.names.insert(name) {
			return Err(format!("duplicate flattened key {name}"));
		}
		Ok(())
	}

	fn collect(&mut self, shape: &'a Shape, scope: &Scope<'a, '_>, stack: &mut Vec<&'a str>) -> Result<(), String> {
		match shape {
			Shape::Reference(name, args) => {
				if stack.contains(&name.as_str()) {
					return Err(format!("recursive flatten through {name}"));
				}
				stack.push(name);
				let target = scope
					.types
					.get(name)
					.ok_or_else(|| format!("missing flattened type {name}"))?;
				self.collect(&target.shape, &scope.bind(target, args), stack)?;
				stack.pop();
			}
			Shape::Checked { value: inner, .. }
			| Shape::Newtype(inner)
			| Shape::Nullable(inner)
			| Shape::From(inner)
			| Shape::TryFrom(inner)
			| Shape::Into(inner) => self.collect(inner, scope, stack)?,
			Shape::Record(record) | Shape::Flatten(record, _) => {
				for (name, field) in &record.fields {
					self.claim(name)?;
					for alias in &field.aliases {
						self.claim(alias)?;
					}
				}
				if let Shape::Flatten(_, fields) = shape {
					for field in fields {
						self.collect(&field.value, scope, stack)?;
					}
				}
			}
			Shape::Enum(Tag::Adjacent { tag, content, .. }, _) => {
				self.claim(tag)?;
				self.claim(content)?;
			}
			Shape::Enum(Tag::External, variants) => {
				for name in variants.variants.keys() {
					self.claim(name)?;
				}
			}
			Shape::Enum(Tag::Internal(tag), variants) => {
				self.claim(tag)?;
				self.alternatives(variants.variants.values(), scope, stack)?;
			}
			Shape::Untagged(items) => self.alternatives(items, scope, stack)?,
			Shape::Unit => {}
			Shape::Parameter(name) => {
				if let Some((arg, parent)) = scope.argument(name)? {
					// Substitution returns to the caller. Wrap<Wrap<T>> is finite.
					let callee = stack.pop();
					self.collect(arg, parent, stack)?;
					stack.extend(callee);
				} else {
					self.remainder = true;
				}
			}
			Shape::Scalar(name) if name == "serde_json::value::Value" => self.remainder = true,
			Shape::Map(..) => self.remainder = true,
			_ => return Err("unsupported flattened representation".into()),
		}
		Ok(())
	}

	// Alternative bodies may share names with each other, but not with the parent.
	fn alternatives(
		&mut self,
		items: impl IntoIterator<Item = &'a Shape>,
		scope: &Scope<'a, '_>,
		stack: &mut Vec<&'a str>,
	) -> Result<(), String> {
		let mut union = BTreeSet::new();
		for item in items {
			let mut keys = Keys::default();
			keys.collect(item, scope, stack)?;
			union.extend(keys.names);
			self.remainder |= keys.remainder;
		}
		for key in union {
			self.claim(key)?;
		}
		Ok(())
	}
}

type ReservedKey<'a> = (Option<&'a str>, &'a str);
type Object<'a> = (Vec<&'a Shape>, &'a Shape, BTreeSet<ReservedKey<'a>>);

/// Resolved object keys and dependencies of order-sensitive readers for one root.
#[derive(Default)]
pub struct Graph<'a> {
	path: Vec<&'a Shape>,
	objects: Vec<Object<'a>>,
	trials: BTreeMap<&'a str, &'a Shape>,
}

impl Shape {
	/// Check flattened objects, including concrete instantiations of generic fields.
	pub fn graph<'a>(&'a self, types: &'a BTreeMap<String, Definition>) -> Result<Graph<'a>, String> {
		let scope = Scope { types, bindings: None };
		let mut graph = Graph::default();
		graph.objects.push((vec![], self, scope.objects(self)?));
		scope.instances(self, false, &mut graph)?;
		Ok(graph)
	}
}

impl Graph<'_> {
	/// Compare the dependencies whose effect is invisible in a local shape diff.
	pub fn changes(&self, new: &Self, direction: Direction) -> Vec<String> {
		let mut breaks = BTreeSet::new();
		if direction == Direction::Input {
			for (name, shape) in &self.trials {
				if new.trials.get(name) != Some(shape) {
					breaks.insert(format!("trial input changed through {name}"));
				}
			}
		}
		for (path, shape, keys) in &self.objects {
			let Some((_, _, next)) = new.objects.iter().find(|(p, _, _)| p == path) else {
				continue;
			};
			for (variant, key) in next.difference(keys) {
				if let (Some(variant), Shape::Enum(_, tagged)) = (variant, shape)
					&& !tagged.variants.contains_key(*variant)
				{
					continue;
				}
				breaks.insert(format!("key {key} shadows flattened data"));
			}
		}
		breaks.into_iter().collect()
	}
}

impl<'a> Scope<'a, '_> {
	fn objects(&self, root: &'a Shape) -> Result<BTreeSet<ReservedKey<'a>>, String> {
		if let Shape::Checked { value: inner, .. } = root {
			return self.objects(inner);
		}
		let tag = match root {
			Shape::Enum(Tag::Internal(tag), _) => Some(tag.as_str()),
			_ => None,
		};
		let mut diverted = BTreeSet::new();
		let mut visit = |variant, shape: &'a Shape| -> Result<(), String> {
			if tag.is_some() || matches!(shape, Shape::Flatten(..)) {
				let mut keys = Keys::default();
				if let Some(tag) = tag {
					keys.claim(tag)?;
				}
				keys.collect(shape, self, &mut Vec::new())?;
				if keys.remainder {
					diverted.extend(keys.names.into_iter().map(|key| (variant, key)));
				}
			}
			Ok(())
		};
		match root {
			Shape::Enum(_, variants) => {
				for (name, shape) in &variants.variants {
					visit(Some(name.as_str()), shape)?;
				}
			}
			Shape::Untagged(items) => {
				// Any change to the ordered alternatives already breaks compatibility.
				for shape in items {
					visit(None, shape)?;
				}
			}
			_ => visit(None, root)?,
		}
		Ok(diverted)
	}
}
