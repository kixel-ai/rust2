//! The type-erased representation every key and value takes inside the one `std` B-tree
//! and the one `hashbrown` table this crate instantiates.
//!
//! A key or value is boxed and held as a thin pointer beside the monomorphized functions
//! that know its type. The typed wrappers in `erased` build those functions where the
//! bounds are known (`K: Ord` when a key is made, `K: Clone` when a map is cloned), so the
//! wrappers' own constructors stay bound-free, as `std`'s are.

use std::borrow::Borrow;
use std::cell::Cell;
use std::cmp::Ordering;
use std::marker::PhantomData;
use std::ptr::NonNull;

pub(crate) type CmpFn = unsafe fn(*const u8, *const u8) -> Ordering;
pub(crate) type EqFn = unsafe fn(*const u8, *const u8) -> bool;
pub(crate) type DropFn = unsafe fn(*mut u8);
pub(crate) type CloneFn = unsafe fn(*const u8) -> NonNull<u8>;

/// What a stored key's type knows: `K: Ord`'s comparisons and how to drop its box.
pub(crate) struct KeyVt {
	cmp: CmpFn,
	eq: EqFn,
	drop: DropFn,
}

/// What a borrowed lookup's `Q` knows, for `K: Borrow<Q>`: each comparison `std` may make
/// between the query and a key, in the operand order `std` makes it.
pub(crate) struct ProbeVt {
	query_key: CmpFn,
	key_query: CmpFn,
	query_query: CmpFn,
	query_eq: EqFn,
}

#[derive(Clone, Copy)]
enum Kind {
	Key(&'static KeyVt),
	Probe(&'static ProbeVt),
}

/// A B-tree key: an owned, boxed `K`, or a borrowed `&Q` probe that lives on the stack for
/// one lookup and never enters the tree.
pub(crate) struct Erased {
	/// A `Box<K>` for a key; a pointer to a `&Q` for a probe, which keeps it thin for an
	/// unsized `Q`.
	ptr: NonNull<u8>,
	kind: Kind,
}

// SAFETY: an `Erased` is only reachable through a typed wrapper whose `PhantomData<(K, V)>`
// carries `K`'s and `V`'s own `Send` and `Sync`, as `std`'s collections do.
unsafe impl Send for Erased {}
// SAFETY: as for `Send`.
unsafe impl Sync for Erased {}

impl Erased {
	/// Box `key` with its comparisons.
	pub(crate) fn key<K: Ord>(key: K) -> Self {
		Self {
			ptr: into_raw(key),
			kind: Kind::Key(KeyVtOf::<K>::VT),
		}
	}

	/// A probe for `query`, valid while `query` is: it borrows the local holding the `&Q`.
	pub(crate) fn probe<K: Borrow<Q>, Q: ?Sized + Ord>(query: &&Q) -> Self {
		Self {
			ptr: NonNull::from(query).cast(),
			kind: Kind::Probe(ProbeVtOf::<K, Q>::VT),
		}
	}

	pub(crate) fn ptr(&self) -> *const u8 {
		self.ptr.as_ptr()
	}

	/// Take the key back out of its box.
	///
	/// # Safety
	///
	/// `self` must be a key made by `Erased::key::<K>`.
	pub(crate) unsafe fn into_key<K>(self) -> K {
		let ptr = self.ptr;
		std::mem::forget(self);
		// SAFETY: the caller's key was boxed by `into_raw::<K>`, and forgetting `self` hands
		// over its ownership.
		unsafe { from_raw(ptr) }
	}
}

impl Drop for Erased {
	fn drop(&mut self) {
		if let Kind::Key(vt) = self.kind {
			// SAFETY: a key owns its box, built for `vt`'s type.
			unsafe { (vt.drop)(self.ptr.as_ptr()) }
		}
	}
}

impl Ord for Erased {
	fn cmp(&self, other: &Self) -> Ordering {
		// SAFETY: each pointer is a key of the vtable's `K` or a probe of its `Q`, and a
		// probe's vtable was built for the `K` of the map it searches.
		unsafe {
			match (self.kind, other.kind) {
				(Kind::Key(vt), Kind::Key(_)) => (vt.cmp)(self.ptr(), other.ptr()),
				(Kind::Key(_), Kind::Probe(vt)) => (vt.key_query)(self.ptr(), other.ptr()),
				(Kind::Probe(vt), Kind::Key(_)) => (vt.query_key)(self.ptr(), other.ptr()),
				(Kind::Probe(vt), Kind::Probe(_)) => (vt.query_query)(self.ptr(), other.ptr()),
			}
		}
	}
}

impl PartialOrd for Erased {
	fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
		Some(self.cmp(other))
	}
}

impl PartialEq for Erased {
	fn eq(&self, other: &Self) -> bool {
		match (self.kind, other.kind) {
			// SAFETY: both are keys of `vt`'s `K`. `std` dedups a sorted `from_iter` with `==`,
			// which this keeps `K::eq`.
			(Kind::Key(vt), Kind::Key(_)) => unsafe { (vt.eq)(self.ptr(), other.ptr()) },
			// SAFETY: both are probes of `vt`'s `Q`. `std` rejects a range of two equal
			// excluded bounds with `==`.
			(Kind::Probe(vt), Kind::Probe(_)) => unsafe { (vt.query_eq)(self.ptr(), other.ptr()) },
			_ => self.cmp(other) == Ordering::Equal,
		}
	}
}

impl Eq for Erased {}

impl Clone for Erased {
	fn clone(&self) -> Self {
		let Kind::Key(_) = self.kind else {
			unreachable!("std never clones a lookup's probe");
		};
		// SAFETY: a key's pointer is its `K`'s box, which `with_cloners`' caller built for.
		let ptr = unsafe { (cloner().0)(self.ptr()) };
		Self { ptr, kind: self.kind }
	}
}

/// A B-tree value: a boxed `V`.
pub(crate) struct Val {
	ptr: NonNull<u8>,
	drop: DropFn,
}

// SAFETY: as for `Erased`.
unsafe impl Send for Val {}
// SAFETY: as for `Erased`.
unsafe impl Sync for Val {}

impl Val {
	pub(crate) fn new<V>(value: V) -> Self {
		Self {
			ptr: into_raw(value),
			drop: drop_box::<V>,
		}
	}

	pub(crate) fn ptr(&self) -> *mut u8 {
		self.ptr.as_ptr()
	}

	/// # Safety
	///
	/// `self` must be made by `Val::new::<V>`.
	pub(crate) unsafe fn into_value<V>(self) -> V {
		let ptr = self.ptr;
		std::mem::forget(self);
		// SAFETY: as for `Erased::into_key`.
		unsafe { from_raw(ptr) }
	}
}

impl Drop for Val {
	fn drop(&mut self) {
		// SAFETY: a value owns its box, built for `drop`'s type.
		unsafe { (self.drop)(self.ptr.as_ptr()) }
	}
}

impl Clone for Val {
	fn clone(&self) -> Self {
		// SAFETY: as for `Erased::clone`.
		let ptr = unsafe { (cloner().1)(self.ptr()) };
		Self { ptr, drop: self.drop }
	}
}

thread_local! {
	/// The key and value clone functions of the map `with_cloners` is cloning: `std`'s
	/// `Clone` takes no argument, and a key's vtable is built where `K: Clone` is unknown.
	static CLONERS: Cell<Option<(CloneFn, CloneFn)>> = const { Cell::new(None) };
}

fn cloner() -> (CloneFn, CloneFn) {
	CLONERS.get().expect("an erased key is cloned only inside with_cloners")
}

/// Run `f`, which clones erased keys and values, with `K` and `V`'s clone functions in
/// scope. A `K::clone` that clones another map nests its own and restores these after.
pub(crate) fn with_cloners<K: Clone, V: Clone, R>(f: impl FnOnce() -> R) -> R {
	struct Restore(Option<(CloneFn, CloneFn)>);
	impl Drop for Restore {
		fn drop(&mut self) {
			CLONERS.set(self.0);
		}
	}
	let _restore = Restore(CLONERS.replace(Some((clone_box::<K>, clone_box::<V>))));
	f()
}

/// A hash-table slot: the key's hash, which the table rehashes by, and the boxed key and value.
pub(crate) struct Slot {
	pub(crate) hash: u64,
	pub(crate) key: NonNull<u8>,
	pub(crate) val: NonNull<u8>,
}

// SAFETY: as for `Erased`.
unsafe impl Send for Slot {}
// SAFETY: as for `Erased`.
unsafe impl Sync for Slot {}

/// How a hash table's keys and values drop: one per table, as they share a type.
pub(crate) struct SlotVt {
	pub(crate) drop_key: DropFn,
	pub(crate) drop_val: DropFn,
}

pub(crate) struct SlotVtOf<K, V>(PhantomData<(K, V)>);

impl<K, V> SlotVtOf<K, V> {
	pub(crate) const VT: &'static SlotVt = &SlotVt {
		drop_key: drop_box::<K>,
		drop_val: drop_box::<V>,
	};
}

impl Slot {
	pub(crate) fn new<K, V>(hash: u64, key: K, val: V) -> Self {
		Self {
			hash,
			key: into_raw(key),
			val: into_raw(val),
		}
	}

	/// # Safety
	///
	/// `self` must be made by `Slot::new::<K, V>`.
	pub(crate) unsafe fn into_parts<K, V>(self) -> (K, V) {
		// SAFETY: as for `Erased::into_key`, a slot owning its boxes.
		unsafe { (from_raw(self.key), from_raw(self.val)) }
	}

	/// # Safety
	///
	/// `self` must hold boxes of `vt`'s types.
	pub(crate) unsafe fn drop_with(self, vt: &SlotVt) {
		// A key's drop that panics still drops the value, as dropping a `(K, V)` would.
		struct Val(NonNull<u8>, DropFn);
		impl Drop for Val {
			fn drop(&mut self) {
				// SAFETY: `drop_with`'s caller vouches for the box's type.
				unsafe { (self.1)(self.0.as_ptr()) }
			}
		}
		let _val = Val(self.val, vt.drop_val);
		// SAFETY: as for `Val`.
		unsafe { (vt.drop_key)(self.key.as_ptr()) }
	}
}

/// `Q::eq(query, key.borrow())`, as `std`'s hash map compares a lookup with a stored key.
pub(crate) unsafe fn eq_query_key<K: Borrow<Q>, Q: ?Sized + Eq>(key: *const u8, query: *const u8) -> bool {
	// SAFETY: the caller passes a `K` key and a pointer to a `&Q`.
	unsafe { Q::eq(*query.cast::<&Q>(), (*key.cast::<K>()).borrow()) }
}

/// `K::eq(key, new)`, as `std`'s hash map compares a stored key with an inserted one.
pub(crate) unsafe fn eq_key_new<K: Eq>(key: *const u8, new: *const u8) -> bool {
	// SAFETY: the caller passes two `K`s.
	unsafe { K::eq(&*key.cast::<K>(), &*new.cast::<K>()) }
}

/// `K::eq(new, key)`, the other operand order `std`'s hash map uses for an insert.
pub(crate) unsafe fn eq_new_key<K: Eq>(key: *const u8, new: *const u8) -> bool {
	// SAFETY: the caller passes two `K`s.
	unsafe { K::eq(&*new.cast::<K>(), &*key.cast::<K>()) }
}

struct KeyVtOf<K>(PhantomData<K>);

impl<K: Ord> KeyVtOf<K> {
	const VT: &'static KeyVt = &KeyVt {
		cmp: cmp_keys::<K>,
		eq: eq_keys::<K>,
		drop: drop_box::<K>,
	};
}

struct ProbeVtOf<K: ?Sized, Q: ?Sized>(PhantomData<(*const K, *const Q)>);

impl<K: Borrow<Q>, Q: ?Sized + Ord> ProbeVtOf<K, Q> {
	const VT: &'static ProbeVt = &ProbeVt {
		query_key: cmp_query_key::<K, Q>,
		key_query: cmp_key_query::<K, Q>,
		query_query: cmp_queries::<Q>,
		query_eq: eq_queries::<Q>,
	};
}

unsafe fn cmp_keys<K: Ord>(a: *const u8, b: *const u8) -> Ordering {
	// SAFETY: `Erased::cmp` passes two keys of this vtable's `K`.
	unsafe { K::cmp(&*a.cast::<K>(), &*b.cast::<K>()) }
}

unsafe fn eq_keys<K: Ord>(a: *const u8, b: *const u8) -> bool {
	// SAFETY: as for `cmp_keys`.
	unsafe { K::eq(&*a.cast::<K>(), &*b.cast::<K>()) }
}

unsafe fn cmp_query_key<K: Borrow<Q>, Q: ?Sized + Ord>(query: *const u8, key: *const u8) -> Ordering {
	// SAFETY: `Erased::cmp` passes a probe's `&Q` and a key of the probed map's `K`.
	unsafe { Q::cmp(*query.cast::<&Q>(), (*key.cast::<K>()).borrow()) }
}

unsafe fn cmp_key_query<K: Borrow<Q>, Q: ?Sized + Ord>(key: *const u8, query: *const u8) -> Ordering {
	// SAFETY: as for `cmp_query_key`.
	unsafe { Q::cmp((*key.cast::<K>()).borrow(), *query.cast::<&Q>()) }
}

unsafe fn cmp_queries<Q: ?Sized + Ord>(a: *const u8, b: *const u8) -> Ordering {
	// SAFETY: `Erased::cmp` passes two probes' `&Q`s.
	unsafe { Q::cmp(*a.cast::<&Q>(), *b.cast::<&Q>()) }
}

pub(crate) unsafe fn eq_queries<Q: ?Sized + Ord>(a: *const u8, b: *const u8) -> bool {
	// SAFETY: `Erased::eq` passes two probes' `&Q`s.
	unsafe { Q::eq(*a.cast::<&Q>(), *b.cast::<&Q>()) }
}

pub(crate) fn into_raw<T>(value: T) -> NonNull<u8> {
	NonNull::from(Box::leak(Box::new(value))).cast()
}

/// # Safety
///
/// `ptr` must come from `into_raw::<T>`, and nothing may use it after.
pub(crate) unsafe fn from_raw<T>(ptr: NonNull<u8>) -> T {
	// SAFETY: the caller's pointer is a leaked `Box<T>`, a dangling one for a zero-sized `T`
	// that `Box::from_raw` takes back as it was made.
	*unsafe { Box::from_raw(ptr.cast::<T>().as_ptr()) }
}

unsafe fn drop_box<T>(ptr: *mut u8) {
	// SAFETY: every caller holds a box of `T` it gives up.
	drop(unsafe { Box::from_raw(ptr.cast::<T>()) });
}

pub(crate) unsafe fn clone_box<T: Clone>(ptr: *const u8) -> NonNull<u8> {
	// SAFETY: `with_cloners` installs this for boxes of `T`.
	into_raw(unsafe { &*ptr.cast::<T>() }.clone())
}
