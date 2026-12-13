//! Directional wire schemas and structural compatibility for serde JSON.

use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};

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
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Field<T> {
	/// The shape of a present value, including whether it can be null.
	pub value: T,
	/// A writer always emits this key, or a reader requires it.
	pub required: bool,
	/// Other spellings accepted by the reader.
	pub aliases: BTreeSet<String>,
}

/// The named fields of a JSON object, separate from flattened contributions.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Record<T> {
	/// Keys indexed by wire name.
	pub fields: BTreeMap<String, Field<T>>,
	/// Whether an unrecognized key fails deserialization.
	pub deny_unknown_fields: bool,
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

impl<T: PartialEq> Record<T> {
	/// Compare resolved fields in canonical name order. The caller maps breaks to source spans.
	pub fn changes<'a>(&'a self, new: &'a Self, direction: Direction) -> Vec<Break<'a>> {
		let mut breaks = Vec::new();
		if direction == Direction::Input && !self.deny_unknown_fields && new.deny_unknown_fields {
			breaks.push(Break::UnknownFields);
		}
		for (name, old) in &self.fields {
			let Some(field) = new.fields.get(name) else {
				breaks.push(Break::Removed(name));
				continue;
			};
			if old.value != field.value {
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
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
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
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub enum Shape {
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
}

/// How a tagged enum identifies its variant.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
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
			(Self::Record(a), Self::Record(b)) => a.changes(b, direction),
			(Self::Flatten(a, x), Self::Flatten(b, y)) if x == y => a.changes(b, direction),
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
			) if a == b && direction == Direction::Input && new <= old => vec![],
			_ if self == new => vec![],
			_ => vec![Break::Value("representation")],
		}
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

	fn collect(
		&mut self,
		shape: &'a Shape,
		types: &'a BTreeMap<String, Definition>,
		stack: &mut BTreeSet<&'a str>,
	) -> Result<(), String> {
		match shape {
			Shape::Reference(name, _) => {
				if !stack.insert(name) {
					return Err(format!("recursive flatten through {name}"));
				}
				let target = types
					.get(name)
					.ok_or_else(|| format!("missing flattened type {name}"))?;
				self.collect(&target.shape, types, stack)?;
				stack.remove(name.as_str());
			}
			Shape::Newtype(inner)
			| Shape::Nullable(inner)
			| Shape::From(inner)
			| Shape::TryFrom(inner)
			| Shape::Into(inner) => self.collect(inner, types, stack)?,
			Shape::Record(record) | Shape::Flatten(record, _) => {
				for (name, field) in &record.fields {
					self.claim(name)?;
					for alias in &field.aliases {
						self.claim(alias)?;
					}
				}
				if let Shape::Flatten(_, fields) = shape {
					for field in fields {
						self.collect(&field.value, types, stack)?;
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
				self.alternatives(variants.variants.values(), types, stack)?;
			}
			Shape::Untagged(items) => self.alternatives(items, types, stack)?,
			Shape::Unit => {}
			Shape::Map(..) | Shape::Parameter(_) => self.remainder = true,
			_ => return Err("unsupported flattened representation".into()),
		}
		Ok(())
	}

	// Alternative bodies may share names with each other, but not with the parent.
	fn alternatives(
		&mut self,
		items: impl IntoIterator<Item = &'a Shape>,
		types: &'a BTreeMap<String, Definition>,
		stack: &mut BTreeSet<&'a str>,
	) -> Result<(), String> {
		let mut union = BTreeSet::new();
		for item in items {
			let mut keys = Keys::default();
			keys.collect(item, types, stack)?;
			union.extend(keys.names);
			self.remainder |= keys.remainder;
		}
		for key in union {
			self.claim(key)?;
		}
		Ok(())
	}
}

/// A key reserved by a named field instead of a flattened map, scoped to its variant.
pub type ReservedKey<'a> = (Option<&'a str>, &'a str);

impl Shape {
	/// Validate flattened objects and report names diverted from each variant's catch-all.
	pub fn flattened_keys<'a>(
		&'a self,
		types: &'a BTreeMap<String, Definition>,
	) -> Result<BTreeSet<ReservedKey<'a>>, String> {
		let mut diverted = BTreeSet::new();
		let mut visit = |variant, shape: &'a Shape| -> Result<(), String> {
			if matches!(shape, Shape::Flatten(..)) {
				let mut keys = Keys::default();
				keys.collect(shape, types, &mut BTreeSet::new())?;
				if keys.remainder {
					diverted.extend(keys.names.into_iter().map(|key| (variant, key)));
				}
			}
			Ok(())
		};
		match self {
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
			_ => visit(None, self)?,
		}
		Ok(diverted)
	}
}
