//! A JSON codec over static reflection tables, with no proc macro and no `syn`.
//!
//! [`reflect!`] wraps a struct or enum definition and emits, beside it, an `unsafe impl`
//! [`Reflect`] whose [`Shape`] table records each field's name, `core::mem::offset_of!` offset,
//! and type, and each enum variant's thin build and project fns. One non-generic serializer and
//! deserializer walk those tables, so a crate with many JSON types compiles one codec rather than
//! a `Serialize`/`Deserialize` visitor per type, and builds no proc-macro crate.
//!
//! The JSON it writes and the JSON it accepts match `serde_json` with serde's derives under the
//! same attributes, which the crate's differential tests check:
//!
//! ```
//! lite_json::reflect! {
//!     #[derive(Debug, PartialEq)]
//!     #[reflect(rename_all = "camelCase")]
//!     struct Grant {
//!         publish_path: String,
//!         #[reflect(default, skip_serializing_if = Option::is_none)]
//!         expires: Option<u64>,
//!     }
//! }
//!
//! let grant = Grant { publish_path: "room".into(), expires: None };
//! let json = lite_json::to_string(&grant);
//! assert_eq!(json, r#"{"publishPath":"room"}"#);
//! assert_eq!(lite_json::from_str::<Grant>(&json).unwrap(), grant);
//! ```
//!
//! # Attributes
//!
//! `#[reflect(...)]` takes serde's names for the attributes it supports, with paths and types
//! unquoted: `skip_serializing_if = Option::is_none`, not `"Option::is_none"`.
//!
//! - Struct: `rename_all = "..."`, `deny_unknown_fields`, `default`, `default = path`,
//!   `from = Type`, `try_from = Type`, and `into = Type` (a conversion pair, both directions).
//! - Enum: `rename_all`, `tag = "..."`, `untagged`, and the conversions.
//! - Field: `rename`, `alias`, `default`, `default = path`, `skip`, `skip_serializing`,
//!   `skip_deserializing`, `skip_serializing_if = path`, `flatten`, and `with = Adapter`, an
//!   [`Adapter`] in place of serde's `with` module.
//! - Variant: `rename`, `alias`, `rename_all` (its fields), and `other`.
//!
//! Any other attribute, a generic type, or a shape the codec cannot write (such as a flattened
//! string, or a tuple variant in an internally tagged enum) is a compile error.

extern crate alloc;

mod de;
mod error;
mod impls;
mod macros;
mod ser;

pub mod __private;
pub mod shape;

pub use error::{Error, ErrorKind};
pub use impls::{Ignored, MapKey};
pub use shape::Shape;

/// A type with a static [`Shape`] table, which [`reflect!`] implements.
///
/// # Safety
///
/// `SHAPE` describes `Self` exactly: its layout and drop glue, and for each part the offset,
/// type, and glue fns the codec reads and writes through raw pointers.
pub unsafe trait Reflect {
	/// The type's table.
	const SHAPE: &'static Shape;
}

/// Returns `T`'s shape, as a fn pointer tables store to name types without evaluating them.
pub fn shape_of<T: Reflect>() -> &'static Shape {
	T::SHAPE
}

/// Converts a field to and from another type's JSON, in place of serde's `with` module.
pub trait Adapter<T> {
	/// The type written and read.
	type Wire: Reflect;
	/// Converts the field to what is written.
	fn encode(value: &T) -> Self::Wire;
	/// Converts what was read to the field, or refuses it.
	fn decode(wire: Self::Wire) -> Result<T, Error>;
}

/// Writes `value` as compact JSON.
pub fn to_string<T: Reflect>(value: &T) -> String {
	// serde_json's starting capacity, so short values allocate once.
	let mut ser = ser::Ser {
		out: Vec::with_capacity(128),
	};
	// SAFETY: `value` is an initialized `T`, which `T::SHAPE` describes.
	unsafe { ser.value(T::SHAPE, core::ptr::from_ref(value).cast()) };
	// SAFETY: the serializer writes only ASCII punctuation and whole strings' UTF-8.
	unsafe { String::from_utf8_unchecked(ser.out) }
}

/// Reads a `T` from JSON text, which must hold one value and nothing else but whitespace.
pub fn from_str<T: Reflect>(json: &str) -> Result<T, Error> {
	let mut slot = core::mem::MaybeUninit::<T>::uninit();
	let mut de = de::De::new(json);
	// SAFETY: the slot fits a `T`, which `T::SHAPE` describes; on error it stays uninitialized.
	unsafe { de.value(T::SHAPE, slot.as_mut_ptr().cast())? };
	// SAFETY: the decode succeeded, so the slot holds a `T`.
	let value = unsafe { slot.assume_init() };
	de.end()?;
	Ok(value)
}
