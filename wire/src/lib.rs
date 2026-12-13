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

impl<T: PartialEq> Tagged<T> {
	/// Compare alternatives after the tag representation itself has been checked.
	pub fn changes<'a>(&'a self, new: &'a Self, direction: Direction) -> Vec<Break<'a>> {
		let mut breaks = Vec::new();
		for (name, value) in &self.variants {
			match new.variants.get(name) {
				None => breaks.push(Break::Removed(name)),
				Some(next) if value != next => breaks.push(Break::Value(name)),
				Some(_) => {}
			}
		}
		match direction {
			Direction::Input if self.other.is_some() && new.other != self.other => {
				breaks.push(Break::UnknownTag);
			}
			Direction::Output if self.other.is_none() => {
				for name in new.variants.keys() {
					if !self.variants.contains_key(name) {
						breaks.push(Break::Added(name));
					}
				}
			}
			_ => {}
		}
		breaks
	}
}

/// A lock contains independent reader and writer graphs, keyed by fully qualified Rust path.
pub type Lock = BTreeMap<Direction, BTreeMap<String, Definition>>;

/// Documentation is carried for generators but does not affect compatibility.
#[derive(Debug, Serialize, Deserialize)]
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
	Tuple(Vec<Shape>),
	Newtype(Box<Shape>),
	Record(Record<Shape>),
	Flatten(Record<Shape>, Vec<Field<Shape>>),
	Enum(Tag, Tagged<Shape>),
	Untagged(Vec<Shape>),
	TryFrom(Box<Shape>),
}

/// How a tagged enum identifies its variant.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum Tag {
	External,
	Internal(String),
	Adjacent(String, String),
}

impl Shape {
	/// Structural breaks within one definition. Referenced definitions are compared separately.
	pub fn changes<'a>(&'a self, new: &'a Self, direction: Direction) -> Vec<Break<'a>> {
		match (self, new) {
			(Self::Record(a), Self::Record(b)) => a.changes(b, direction),
			(Self::Flatten(a, x), Self::Flatten(b, y)) if x == y => a.changes(b, direction),
			(Self::Enum(t, a), Self::Enum(u, b)) if t == u => {
				let mut changes = a.changes(b, direction);
				changes.retain(|change| match change {
					Break::Value(key) => !a.variants[*key].changes(&b.variants[*key], direction).is_empty(),
					_ => true,
				});
				changes
			}
			_ if self == new => vec![],
			_ => vec![Break::Value("representation")],
		}
	}
}
