use std::fmt;

use rust2_web_host::JsHandle;

/// Why a message did not post, or one that arrived is no value of its Rust type.
#[derive(Debug)]
pub enum Error {
	/// A value of another JavaScript type than the Rust type takes, such as `"an integer"`.
	Expected(&'static str),
	/// A plain object lacked the field of this name.
	Missing(&'static str),
	/// An array of another length than the tuple's.
	Length {
		/// The tuple's.
		expected: usize,
		/// The array's.
		found: usize,
	},
	/// An enum has no variant of this name of the form it arrived in: a bare string for a
	/// unit variant, or an object's one key for any other.
	Variant(String),
	/// What failed at a field, element, or variant of the value.
	At {
		/// Where.
		at: At,
		/// What failed there.
		error: Box<Error>,
	},
	/// What arrived has no [`crate::Value`].
	Unreadable(Unreadable),
	/// `postMessage` threw this, such as a `DataCloneError` for an object it cannot
	/// transfer; the message's objects were dropped, closing those whose class closes.
	Post(JsHandle),
}

impl Error {
	/// `error`, found at `at`.
	pub fn at(at: At, error: Error) -> Self {
		Self::At {
			at,
			error: Box::new(error),
		}
	}
}

/// A place in a message.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum At {
	/// A struct's or variant's named field.
	Field(&'static str),
	/// A tuple's or array's element.
	Index(usize),
	/// An enum's variant.
	Variant(&'static str),
}

/// Why a message that arrived has no [`crate::Value`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Unreadable {
	/// The receiver could not deserialize it: a `messageerror` event, as for a
	/// `SharedArrayBuffer` across agent clusters.
	Deserialize,
	/// It holds an array or object inside itself.
	Cycle,
	/// It holds one array, object, or [`crate::Transferable`] object in two places: a
	/// [`crate::Value`] would copy an array or object as often as the paths to it, apart, and
	/// hold a transferable one in two handles, each of which posts or closes it.
	Shared,
	/// It nests deeper than [`crate::DEPTH`] arrays and objects, which a post refuses too.
	Depth,
	/// A string or key with a lone surrogate, which no `String` holds.
	LoneSurrogate,
	/// A `bigint` whose magnitude is 2^128 or more, which neither `u128` nor `i128` holds.
	BigInt,
}

impl Unreadable {
	/// What `host.ts` reports by `code`.
	///
	/// # Panics
	/// `code` is none: a bug in `host.ts`.
	pub(crate) fn from_code(code: u32) -> Self {
		match code {
			1 => Self::Deserialize,
			2 => Self::Cycle,
			3 => Self::Depth,
			4 => Self::LoneSurrogate,
			5 => Self::BigInt,
			6 => Self::Shared,
			_ => panic!("host.ts reports no unreadable message {code}"),
		}
	}
}

impl fmt::Display for Error {
	fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
		match self {
			Self::Expected(what) => write!(f, "expected {what}"),
			Self::Missing(field) => write!(f, "missing field `{field}`"),
			Self::Length { expected, found } => write!(f, "expected {expected} elements, found {found}"),
			Self::Variant(name) => write!(f, "no variant `{name}` of this form"),
			Self::At { at, error } => match at {
				At::Field(name) => write!(f, "at `{name}`: {error}"),
				At::Index(i) => write!(f, "at [{i}]: {error}"),
				At::Variant(name) => write!(f, "in `{name}`: {error}"),
			},
			Self::Unreadable(why) => match why {
				Unreadable::Deserialize => f.write_str("the message could not be deserialized"),
				Unreadable::Cycle => f.write_str("the message holds itself"),
				Unreadable::Shared => f.write_str("the message holds one object in two places"),
				Unreadable::Depth => write!(f, "the message nests deeper than {}", crate::DEPTH),
				Unreadable::LoneSurrogate => f.write_str("the message holds a string with a lone surrogate"),
				Unreadable::BigInt => f.write_str("the message holds a bigint of 2^128 or more"),
			},
			Self::Post(_) => f.write_str("postMessage threw"),
		}
	}
}

impl std::error::Error for Error {}
