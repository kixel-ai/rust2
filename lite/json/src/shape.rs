//! The static tables [`reflect!`](crate::reflect) and the std impls build, which the one
//! serializer and deserializer walk. Every table holds plain data and fn pointers, so no code
//! here is generic over the type it describes; the few per-type fns are a handful of
//! instructions each (a `drop_in_place`, a `Vec::push`, a variant match).
//!
//! The tables are public so the macro can build them in the caller's crate; build them only
//! through [`reflect!`](crate::reflect) or [`Reflect`](crate::Reflect)'s std impls, as
//! [`Reflect`](crate::Reflect) is an `unsafe trait` whose tables must describe the type exactly.

use core::alloc::Layout;

use crate::Error;

/// Returns `T`'s shape, as a fn pointer so tables can name recursive types without a cycle.
pub type ShapeFn = fn() -> &'static Shape;

/// Fills the uninitialized `T` at the pointer, or fails having left it uninitialized.
pub type Init<'a> = &'a mut dyn FnMut(*mut u8) -> Result<(), Error>;

/// One type's layout, drop glue, and JSON form.
pub struct Shape {
	/// The type's name, for error messages.
	pub name: &'static str,
	/// The type's size and alignment.
	pub layout: Layout,
	/// Drops the `T` at the pointer in place.
	pub drop: unsafe fn(*mut u8),
	/// The JSON form.
	pub kind: Kind,
}

impl Shape {
	/// Describes `T`, whose JSON form is `kind`.
	pub const fn new<T>(name: &'static str, kind: Kind) -> Self {
		Self {
			name,
			layout: Layout::new::<T>(),
			drop: drop_erased::<T>,
			kind,
		}
	}
}

unsafe fn drop_erased<T>(ptr: *mut u8) {
	// SAFETY: the caller passes an initialized `T` it gives up.
	unsafe { ptr.cast::<T>().drop_in_place() }
}

/// A shape's JSON form.
pub enum Kind {
	/// `()`, as `null`.
	Unit,
	/// `bool`.
	Bool,
	/// An integer of the given width and signedness.
	Int(Int),
	/// `f32`.
	F32,
	/// `f64`.
	F64,
	/// `char`, as a one-character string.
	Char,
	/// `String`.
	String,
	/// [`Ignored`](crate::Ignored): any JSON value, skipped; written as `null`.
	Ignored,
	/// `Option<T>`: `null` or `T`.
	Option(&'static OptionDesc),
	/// A sequence, as an array.
	Seq(&'static SeqDesc),
	/// A map with string or integer keys, as an object.
	Map(&'static MapDesc),
	/// A tuple or tuple struct of two or more fields, as an array.
	Tuple(&'static [Field]),
	/// A struct with named fields, as an object.
	Struct(&'static StructDesc),
	/// An enum.
	Enum(&'static EnumDesc),
	/// A value written as another, such as `Box<T>`, a newtype struct, or a conversion.
	Wrap(&'static WrapDesc),
}

/// An integer type.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Int {
	U8,
	U16,
	U32,
	U64,
	Usize,
	I8,
	I16,
	I32,
	I64,
	Isize,
}

/// `Option<T>`'s glue.
pub struct OptionDesc {
	/// `T`.
	pub inner: ShapeFn,
	/// The `T` inside, or null for `None`.
	pub get: unsafe fn(*const u8) -> *const u8,
	/// Writes `None`.
	pub none: unsafe fn(*mut u8),
	/// Writes `Some` of the `T` the init fills.
	pub some: unsafe fn(*mut u8, Init<'_>) -> Result<(), Error>,
}

/// A sequence's glue.
pub struct SeqDesc {
	/// The element type.
	pub elem: ShapeFn,
	/// Calls the callback with each element, in order.
	pub each: unsafe fn(*const u8, &mut dyn FnMut(*const u8)),
	/// Writes an empty sequence.
	pub new: unsafe fn(*mut u8),
	/// Appends the element the init fills.
	pub push: unsafe fn(*mut u8, Init<'_>) -> Result<(), Error>,
}

/// A map's glue. Its key shape is a [`Kind::String`] or [`Kind::Int`], which
/// [`MapKey`](crate::MapKey) guarantees.
pub struct MapDesc {
	/// The key type.
	pub key: ShapeFn,
	/// The value type.
	pub value: ShapeFn,
	/// Calls the callback with each key and value, in iteration order.
	pub each: unsafe fn(*const u8, &mut dyn FnMut(*const u8, *const u8)),
	/// Writes an empty map.
	pub new: unsafe fn(*mut u8),
	/// Inserts the key and value the inits fill, replacing any value under an equal key.
	pub insert: unsafe fn(*mut u8, Init<'_>, Init<'_>) -> Result<(), Error>,
}

/// A value written as another type's JSON.
pub struct WrapDesc {
	/// The type written.
	pub ser: ShapeFn,
	/// The type read.
	pub de: ShapeFn,
	/// Calls the callback with the value to write, a `ser`.
	pub encode: unsafe fn(*const u8, &mut dyn FnMut(*const u8)),
	/// Writes the value built from the `de` the init fills.
	pub decode: unsafe fn(*mut u8, Init<'_>) -> Result<(), Error>,
}

/// What a missing field takes.
pub enum Default {
	/// No default: `None` for an `Option`, else a missing-field error.
	None,
	/// `#[reflect(default)]` or `#[reflect(default = path)]`.
	Field(unsafe fn(*mut u8)),
	/// A skipped field's `Default::default()`, unless the container has its own default.
	Skipped(unsafe fn(*mut u8)),
}

/// A named or positional field.
pub struct Field {
	/// The JSON key.
	pub name: &'static str,
	/// Other keys accepted when reading.
	pub aliases: &'static [&'static str],
	/// The byte offset from the start of the struct or variant's tuple.
	pub offset: usize,
	/// The field's type.
	pub shape: ShapeFn,
	/// What a missing field takes.
	pub default: Default,
	/// Skips writing the field when this returns true.
	pub skip_if: Option<unsafe fn(*const u8) -> bool>,
	/// Whether the field is written.
	pub ser: bool,
	/// Whether the field is read; a skipped field takes its default.
	pub de: bool,
	/// Whether the field's own keys sit inline in its container's object.
	pub flatten: bool,
}

/// A struct with named fields.
pub struct StructDesc {
	/// The fields, in declaration order.
	pub fields: &'static [Field],
	/// Whether an unknown key is an error.
	pub deny_unknown: bool,
	/// Writes the container's `Default`, whose fields fill those missing.
	pub default: Option<unsafe fn(*mut u8)>,
}

/// How an enum's variant is marked.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Tag {
	/// `"Unit"` or `{"Variant": content}`.
	External,
	/// `{"<tag>": "Variant", ...fields}`.
	Internal(&'static str),
	/// The content alone, read as the first variant that accepts it.
	Untagged,
}

/// A variant's fields.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum VariantKind {
	/// No fields.
	Unit,
	/// One unnamed field, written as itself.
	Newtype,
	/// Unnamed fields, as an array.
	Tuple,
	/// Named fields, as an object.
	Struct,
}

/// An enum's variant. Its fields' offsets are into a tuple of the field types, which the
/// variant is built from.
pub struct Variant {
	/// The JSON name.
	pub name: &'static str,
	/// Other names accepted when reading.
	pub aliases: &'static [&'static str],
	/// Whether this unit variant takes every unknown name.
	pub other: bool,
	/// The variant's fields' form.
	pub kind: VariantKind,
	/// The fields.
	pub fields: StructDesc,
	/// Calls the callback with each field of the enum at the pointer, which is this variant.
	pub project: unsafe fn(*const u8, &mut dyn FnMut(*const u8)),
	/// Writes this variant from the field tuple the init fills.
	pub build: unsafe fn(*mut u8, Init<'_>) -> Result<(), Error>,
}

/// An enum.
pub struct EnumDesc {
	/// How variants are marked.
	pub tag: Tag,
	/// The variants, in declaration order.
	pub variants: &'static [Variant],
	/// The index of the variant the enum at the pointer holds.
	pub index: unsafe fn(*const u8) -> usize,
}

impl Kind {
	/// Whether a field of this kind can be `#[reflect(flatten)]`ed, its keys inline.
	pub const fn flattens(&self) -> bool {
		match self {
			Kind::Struct(_) | Kind::Map(_) => true,
			Kind::Enum(desc) => !matches!(desc.tag, Tag::Untagged),
			_ => false,
		}
	}
}
