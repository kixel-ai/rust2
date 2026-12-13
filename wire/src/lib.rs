//! Compatibility of resolved serde records and tagged alternatives.

use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};

#[cfg(test)]
mod test;

/// Which side of the contract the new code implements.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Direction {
	/// The new reader must accept old requests.
	Input,
	/// Old readers must accept the new responses.
	Output,
}

/// A key in one direction, after serde renames, skips and defaults.
#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Field<T> {
	/// The shape of a present value, including whether it can be null.
	pub value: T,
	/// A writer always emits this key, or a reader requires it.
	pub required: bool,
	/// Other spellings accepted by the reader.
	pub aliases: BTreeSet<String>,
}

/// An object after expanding statically known flattened keys.
#[derive(Debug, Serialize, Deserialize)]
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
#[derive(Debug, Serialize, Deserialize)]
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
