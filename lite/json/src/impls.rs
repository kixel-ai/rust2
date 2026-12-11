//! [`Reflect`] for std's types. Each generic impl's glue is a few instructions per type; the
//! walking stays in the one serializer and deserializer.

use alloc::boxed::Box;
use alloc::collections::{BTreeMap, BTreeSet, VecDeque};
use alloc::string::String;
use alloc::vec::Vec;
use core::hash::{BuildHasher, Hash};
use core::mem::{MaybeUninit, offset_of};
use std::collections::{HashMap, HashSet};

use crate::shape::{Field, Init, Int, Kind, MapDesc, OptionDesc, SeqDesc, Shape, WrapDesc};
use crate::{Error, Reflect, shape_of};

macro_rules! leaf {
	($($ty:ty => $kind:expr),* $(,)?) => {$(
		// SAFETY: a leaf kind names exactly this type, which the codec reads and writes whole.
		unsafe impl Reflect for $ty {
			const SHAPE: &'static Shape = &Shape::new::<Self>(stringify!($ty), $kind);
		}
	)*};
}

leaf! {
	() => Kind::Unit,
	bool => Kind::Bool,
	u8 => Kind::Int(Int::U8),
	u16 => Kind::Int(Int::U16),
	u32 => Kind::Int(Int::U32),
	u64 => Kind::Int(Int::U64),
	usize => Kind::Int(Int::Usize),
	i8 => Kind::Int(Int::I8),
	i16 => Kind::Int(Int::I16),
	i32 => Kind::Int(Int::I32),
	i64 => Kind::Int(Int::I64),
	isize => Kind::Int(Int::Isize),
	f32 => Kind::F32,
	f64 => Kind::F64,
	char => Kind::Char,
	String => Kind::String,
	Ignored => Kind::Ignored,
}

/// Any JSON value, skipped when read and written as `null`, like serde's `IgnoredAny`.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Ignored;

mod sealed {
	pub trait Sealed {}
}

/// A map key type: a string, or an integer written as a quoted decimal.
pub trait MapKey: Reflect + sealed::Sealed {}

macro_rules! map_key {
	($($ty:ty),*) => {$(
		impl sealed::Sealed for $ty {}
		impl MapKey for $ty {}
	)*};
}

map_key!(String, u8, u16, u32, u64, usize, i8, i16, i32, i64, isize);

// SAFETY: the glue fns below read and write `Option<T>`.
unsafe impl<T: Reflect> Reflect for Option<T> {
	const SHAPE: &'static Shape = &Shape::new::<Self>(
		"Option",
		Kind::Option(&OptionDesc {
			inner: shape_of::<T>,
			get: option_get::<T>,
			none: option_none::<T>,
			some: option_some::<T>,
		}),
	);
}

unsafe fn option_get<T>(ptr: *const u8) -> *const u8 {
	// SAFETY: the caller passes an `Option<T>`.
	match unsafe { &*ptr.cast::<Option<T>>() } {
		Some(value) => core::ptr::from_ref(value).cast(),
		None => core::ptr::null(),
	}
}

unsafe fn option_none<T>(dst: *mut u8) {
	// SAFETY: the caller passes an uninitialized `Option<T>`.
	unsafe { dst.cast::<Option<T>>().write(None) }
}

unsafe fn option_some<T>(dst: *mut u8, init: Init<'_>) -> Result<(), Error> {
	let value = fill::<T>(init)?;
	// SAFETY: the caller passes an uninitialized `Option<T>`.
	unsafe { dst.cast::<Option<T>>().write(Some(value)) };
	Ok(())
}

/// Runs the init on a stack slot of `T`, returning the `T` it filled.
fn fill<T>(init: Init<'_>) -> Result<T, Error> {
	let mut slot = MaybeUninit::<T>::uninit();
	init(slot.as_mut_ptr().cast())?;
	// SAFETY: the init succeeded, so it filled the slot.
	Ok(unsafe { slot.assume_init() })
}

/// A sequence the codec walks by reference and builds by extending.
trait Seq<T>: Default + Extend<T> {
	fn for_each(&self, f: &mut dyn FnMut(*const u8));
}

macro_rules! seq {
	($($ty:ident<T $(, $s:ident)?> [$($bound:tt)*]),* $(,)?) => {$(
		impl<T $(, $s)?> Seq<T> for $ty<T $(, $s)?> where Self: Default + Extend<T> {
			fn for_each(&self, f: &mut dyn FnMut(*const u8)) {
				for item in self {
					f(core::ptr::from_ref(item).cast());
				}
			}
		}

		// SAFETY: the seq glue reads and writes this collection of `T`.
		unsafe impl<T: Reflect $(, $s)?> Reflect for $ty<T $(, $s)?> where Self: Seq<T>, $($bound)* {
			const SHAPE: &'static Shape = &Shape::new::<Self>(
				stringify!($ty),
				Kind::Seq(&SeqDesc { elem: shape_of::<T>, each: seq_each::<T, Self>, new: seq_new::<T, Self>, push: seq_push::<T, Self> }),
			);
		}
	)*};
}

seq! {
	Vec<T> [],
	VecDeque<T> [],
	BTreeSet<T> [T: Ord],
	HashSet<T, S> [T: Eq + Hash, S: BuildHasher + Default],
}

unsafe fn seq_each<T, C: Seq<T>>(ptr: *const u8, f: &mut dyn FnMut(*const u8)) {
	// SAFETY: the caller passes a `C`.
	unsafe { &*ptr.cast::<C>() }.for_each(f);
}

unsafe fn seq_new<T, C: Seq<T>>(dst: *mut u8) {
	// SAFETY: the caller passes an uninitialized `C`.
	unsafe { dst.cast::<C>().write(C::default()) }
}

unsafe fn seq_push<T, C: Seq<T>>(ptr: *mut u8, init: Init<'_>) -> Result<(), Error> {
	let value = fill::<T>(init)?;
	// SAFETY: the caller passes a `C`.
	unsafe { &mut *ptr.cast::<C>() }.extend(core::iter::once(value));
	Ok(())
}

/// A map the codec walks by reference and builds by extending, which replaces equal keys.
trait Map<K, V>: Default + Extend<(K, V)> {
	fn for_each(&self, f: &mut dyn FnMut(*const u8, *const u8));
}

macro_rules! map {
	($($ty:ident<K, V $(, $s:ident)?> [$($bound:tt)*]),* $(,)?) => {$(
		impl<K, V $(, $s)?> Map<K, V> for $ty<K, V $(, $s)?> where Self: Default + Extend<(K, V)> {
			fn for_each(&self, f: &mut dyn FnMut(*const u8, *const u8)) {
				for (key, value) in self {
					f(core::ptr::from_ref(key).cast(), core::ptr::from_ref(value).cast());
				}
			}
		}

		// SAFETY: the map glue reads and writes this map of `K` to `V`.
		unsafe impl<K: MapKey, V: Reflect $(, $s)?> Reflect for $ty<K, V $(, $s)?> where Self: Map<K, V>, $($bound)* {
			const SHAPE: &'static Shape = &Shape::new::<Self>(
				stringify!($ty),
				Kind::Map(&MapDesc {
					key: shape_of::<K>,
					value: shape_of::<V>,
					each: map_each::<K, V, Self>,
					new: map_new::<K, V, Self>,
					insert: map_insert::<K, V, Self>,
				}),
			);
		}
	)*};
}

map! {
	BTreeMap<K, V> [K: Ord],
	HashMap<K, V, S> [K: Eq + Hash, S: BuildHasher + Default],
}

unsafe fn map_each<K, V, M: Map<K, V>>(ptr: *const u8, f: &mut dyn FnMut(*const u8, *const u8)) {
	// SAFETY: the caller passes an `M`.
	unsafe { &*ptr.cast::<M>() }.for_each(f);
}

unsafe fn map_new<K, V, M: Map<K, V>>(dst: *mut u8) {
	// SAFETY: the caller passes an uninitialized `M`.
	unsafe { dst.cast::<M>().write(M::default()) }
}

unsafe fn map_insert<K, V, M: Map<K, V>>(ptr: *mut u8, key: Init<'_>, value: Init<'_>) -> Result<(), Error> {
	let key = fill::<K>(key)?;
	let value = fill::<V>(value)?;
	// SAFETY: the caller passes an `M`.
	unsafe { &mut *ptr.cast::<M>() }.extend(core::iter::once((key, value)));
	Ok(())
}

// SAFETY: the wrap glue reads the boxed `T` and boxes a new one.
unsafe impl<T: Reflect> Reflect for Box<T> {
	const SHAPE: &'static Shape = &Shape::new::<Self>(
		"Box",
		Kind::Wrap(&WrapDesc {
			ser: shape_of::<T>,
			de: shape_of::<T>,
			encode: box_encode::<T>,
			decode: box_decode::<T>,
		}),
	);
}

unsafe fn box_encode<T>(ptr: *const u8, f: &mut dyn FnMut(*const u8)) {
	// SAFETY: the caller passes a `Box<T>`.
	f(core::ptr::from_ref::<T>(unsafe { &**ptr.cast::<Box<T>>() }).cast());
}

unsafe fn box_decode<T>(dst: *mut u8, init: Init<'_>) -> Result<(), Error> {
	let mut boxed = Box::<T>::new_uninit();
	init(boxed.as_mut_ptr().cast())?;
	// SAFETY: the init filled the box, and the caller passes an uninitialized `Box<T>`.
	unsafe { dst.cast::<Box<T>>().write(boxed.assume_init()) };
	Ok(())
}

macro_rules! tuple {
	($(($($name:ident $index:tt),+))*) => {$(
		// SAFETY: each field's offset is `offset_of!` into this tuple, of the named type.
		unsafe impl<$($name: Reflect),+> Reflect for ($($name,)+) {
			const SHAPE: &'static Shape = &Shape::new::<Self>(
				"tuple",
				Kind::Tuple(&[$(Field::positional(offset_of!(Self, $index), shape_of::<$name>)),+]),
			);
		}
	)*};
}

tuple! {
	(A 0, B 1)
	(A 0, B 1, C 2)
	(A 0, B 1, C 2, D 3)
	(A 0, B 1, C 2, D 3, E 4)
	(A 0, B 1, C 2, D 3, E 4, F 5)
}

impl Field {
	/// A tuple's field: no name or defaults, always written and read.
	pub const fn positional(offset: usize, shape: crate::shape::ShapeFn) -> Self {
		Self {
			name: "",
			aliases: &[],
			offset,
			shape,
			default: crate::shape::Default::None,
			skip_if: None,
			ser: true,
			de: true,
			flatten: false,
		}
	}
}
