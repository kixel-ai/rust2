//! What [`reflect!`](crate::reflect)'s expansion calls in the caller's crate: `rename_all`'s
//! const renaming, glue fns, and compile-time shape checks. Not an API to call directly.

use core::marker::PhantomData;
use core::mem::MaybeUninit;

use crate::shape::{EnumDesc, Init, Kind, Shape, StructDesc, Tag, VariantKind, WrapDesc};
use crate::{Adapter, Error, Reflect, shape_of};

pub use core::mem::offset_of;

/// A `rename_all` case rule, as serde spells them.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Rule {
	None,
	Lower,
	Upper,
	Pascal,
	Camel,
	Snake,
	ScreamingSnake,
	Kebab,
	ScreamingKebab,
}

impl Rule {
	/// Parses serde's spelling of a rule; an unknown one fails const evaluation.
	pub const fn parse(name: &str) -> Self {
		match name.as_bytes() {
			b"lowercase" => Self::Lower,
			b"UPPERCASE" => Self::Upper,
			b"PascalCase" => Self::Pascal,
			b"camelCase" => Self::Camel,
			b"snake_case" => Self::Snake,
			b"SCREAMING_SNAKE_CASE" => Self::ScreamingSnake,
			b"kebab-case" => Self::Kebab,
			b"SCREAMING-KEBAB-CASE" => Self::ScreamingKebab,
			_ => panic!("unknown rename_all rule"),
		}
	}
}

/// An identifier's text without a raw `r#` prefix.
pub const fn unraw(ident: &'static str) -> &'static str {
	match ident.as_bytes() {
		[b'r', b'#', ..] => ident.split_at(2).1,
		_ => ident,
	}
}

/// The length of `ident` renamed by `rule`, as a variant or as a field.
pub const fn renamed_len(rule: Rule, variant: bool, ident: &str) -> usize {
	apply(rule, variant, ident.as_bytes(), &mut [])
}

/// `ident` renamed by `rule`, as a variant or as a field, whose length is `N`.
pub const fn renamed<const N: usize>(rule: Rule, variant: bool, ident: &str) -> [u8; N] {
	let mut out = [0; N];
	apply(rule, variant, ident.as_bytes(), &mut out);
	out
}

/// The renamed bytes as a `str`.
pub const fn utf8(bytes: &'static [u8]) -> &'static str {
	match core::str::from_utf8(bytes) {
		Ok(text) => text,
		Err(_) => panic!("a rename produced invalid UTF-8"),
	}
}

/// Applies serde's case rules (`serde_derive`'s `case.rs`) to ASCII letters, writing into `out`
/// when it is long enough, and returns the length.
const fn apply(rule: Rule, variant: bool, ident: &[u8], out: &mut [u8]) -> usize {
	let mut len = 0;
	let mut i = 0;
	// Whether the next letter is capitalized, for a field's Pascal and camel case.
	let mut capitalize = true;
	while i < ident.len() {
		let c = ident[i];
		let (sep, byte) = if variant {
			match rule {
				Rule::None | Rule::Pascal => (None, c),
				Rule::Lower => (None, c.to_ascii_lowercase()),
				Rule::Upper => (None, c.to_ascii_uppercase()),
				Rule::Camel => (None, if i == 0 { c.to_ascii_lowercase() } else { c }),
				Rule::Snake | Rule::ScreamingSnake | Rule::Kebab | Rule::ScreamingKebab => {
					let sep = match rule {
						Rule::Kebab | Rule::ScreamingKebab => b'-',
						_ => b'_',
					};
					let sep = if i > 0 && c.is_ascii_uppercase() {
						Some(sep)
					} else {
						None
					};
					let byte = match rule {
						Rule::ScreamingSnake | Rule::ScreamingKebab => c.to_ascii_uppercase(),
						_ => c.to_ascii_lowercase(),
					};
					(sep, byte)
				}
			}
		} else {
			match rule {
				Rule::None | Rule::Lower | Rule::Snake => (None, c),
				Rule::Upper | Rule::ScreamingSnake => (None, c.to_ascii_uppercase()),
				Rule::Kebab => (None, if c == b'_' { b'-' } else { c }),
				Rule::ScreamingKebab => (None, if c == b'_' { b'-' } else { c.to_ascii_uppercase() }),
				Rule::Pascal | Rule::Camel => {
					if c == b'_' {
						capitalize = true;
						i += 1;
						continue;
					}
					let first = len == 0;
					let byte = if capitalize { c.to_ascii_uppercase() } else { c };
					capitalize = false;
					let byte = if first && matches!(rule, Rule::Camel) {
						byte.to_ascii_lowercase()
					} else {
						byte
					};
					(None, byte)
				}
			}
		};
		if let Some(sep) = sep {
			if len < out.len() {
				out[len] = sep;
			}
			len += 1;
		}
		if len < out.len() {
			out[len] = byte;
		}
		len += 1;
		i += 1;
	}
	len
}

/// Writes `T::default()`.
///
/// # Safety
/// `dst` is valid for writes of a `T`.
pub unsafe fn default_of<T: Default>(dst: *mut u8) {
	// SAFETY: the caller passes an uninitialized `T`.
	unsafe { dst.cast::<T>().write(T::default()) }
}

/// Writes the `W` that a clone of the `T` converts into, for `into = W`.
///
/// # Safety
/// `ptr` points at a `T`.
pub unsafe fn encode_into<T: Clone + Into<W>, W>(ptr: *const u8, f: &mut dyn FnMut(*const u8)) {
	// SAFETY: the caller passes a `T`.
	let wire: W = unsafe { &*ptr.cast::<T>() }.clone().into();
	f(core::ptr::from_ref(&wire).cast());
}

/// Builds the `T` from the `W` read, for `from = W`.
///
/// # Safety
/// `dst` is valid for writes of a `T`.
pub unsafe fn decode_from<T: From<W>, W>(dst: *mut u8, init: Init<'_>) -> Result<(), Error> {
	let wire = fill::<W>(init)?;
	// SAFETY: the caller passes an uninitialized `T`.
	unsafe { dst.cast::<T>().write(T::from(wire)) };
	Ok(())
}

/// Builds the `T` from the `W` read, or fails with the conversion's error, for `try_from = W`.
///
/// # Safety
/// `dst` is valid for writes of a `T`.
pub unsafe fn decode_try_from<T: TryFrom<W, Error: core::fmt::Display>, W>(
	dst: *mut u8,
	init: Init<'_>,
) -> Result<(), Error> {
	let wire = fill::<W>(init)?;
	let value = T::try_from(wire).map_err(Error::custom)?;
	// SAFETY: the caller passes an uninitialized `T`.
	unsafe { dst.cast::<T>().write(value) };
	Ok(())
}

fn fill<T>(init: Init<'_>) -> Result<T, Error> {
	let mut slot = MaybeUninit::<T>::uninit();
	init(slot.as_mut_ptr().cast())?;
	// SAFETY: the init succeeded, so it filled the slot.
	Ok(unsafe { slot.assume_init() })
}

/// The shape of a field of type `T` written through adapter `A`.
pub fn via<T, A: Adapter<T>>() -> &'static Shape {
	Via::<T, A>::SHAPE
}

struct Via<T, A>(PhantomData<(T, A)>);

impl<T, A: Adapter<T>> Via<T, A> {
	const SHAPE: &'static Shape = &Shape::new::<T>(
		"adapter",
		Kind::Wrap(&WrapDesc {
			ser: shape_of::<A::Wire>,
			de: shape_of::<A::Wire>,
			encode: via_encode::<T, A>,
			decode: via_decode::<T, A>,
		}),
	);
}

unsafe fn via_encode<T, A: Adapter<T>>(ptr: *const u8, f: &mut dyn FnMut(*const u8)) {
	// SAFETY: the caller passes a `T`.
	let wire = A::encode(unsafe { &*ptr.cast::<T>() });
	f(core::ptr::from_ref(&wire).cast());
}

unsafe fn via_decode<T, A: Adapter<T>>(dst: *mut u8, init: Init<'_>) -> Result<(), Error> {
	let value = A::decode(fill::<A::Wire>(init)?)?;
	// SAFETY: the caller passes an uninitialized `T`.
	unsafe { dst.cast::<T>().write(value) };
	Ok(())
}

/// Whether a field of type `T` can be flattened.
pub const fn flattens<T: Reflect>() -> bool {
	T::SHAPE.kind.flattens()
}

/// Whether a newtype variant of type `T` can sit in an internally tagged enum: its content is
/// an object whose members join the tag's.
pub const fn inlines<T: Reflect>() -> bool {
	T::SHAPE.kind.flattens()
}

/// Fails const evaluation on a struct the codec refuses.
pub const fn check_struct(shape: &Shape) {
	let Kind::Struct(desc) = &shape.kind else { return };
	check_fields(desc);
}

const fn check_fields(desc: &StructDesc) {
	let mut i = 0;
	while i < desc.fields.len() {
		if desc.fields[i].flatten && desc.deny_unknown {
			panic!("reflect(deny_unknown_fields) cannot sit with reflect(flatten)");
		}
		i += 1;
	}
}

/// Fails const evaluation on an enum the codec refuses.
pub const fn check_enum(shape: &Shape, inline: &[bool]) {
	let Kind::Enum(desc) = &shape.kind else { return };
	check_variants(desc, inline);
}

const fn check_variants(desc: &EnumDesc, inline: &[bool]) {
	let mut i = 0;
	while i < desc.variants.len() {
		let variant = &desc.variants[i];
		if variant.other && !matches!(variant.kind, VariantKind::Unit) {
			panic!("reflect(other) goes on a unit variant");
		}
		if variant.other && matches!(desc.tag, Tag::Untagged) {
			panic!("an untagged enum has no reflect(other) variant");
		}
		if let Tag::Internal(_) = desc.tag {
			match variant.kind {
				VariantKind::Tuple => panic!("an internally tagged enum cannot hold a tuple variant"),
				VariantKind::Newtype if !inline[i] => {
					panic!("an internally tagged enum's newtype variant must hold a struct, map, or tagged enum")
				}
				_ => {}
			}
		}
		i += 1;
	}
}
