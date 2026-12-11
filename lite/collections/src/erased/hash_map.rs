//! A type-erased `HashMap`, with `std::collections::hash_map`'s names.

use std::borrow::Borrow;
use std::fmt;
use std::hash::{BuildHasher, Hash};
use std::iter::FusedIterator;
use std::marker::PhantomData;
use std::ops::Index;

use hashbrown::hash_table;

pub use std::collections::hash_map::{DefaultHasher, RandomState};

use crate::raw::{CloneFn, EqFn, Slot, SlotVt, SlotVtOf, clone_box, eq_key_new, eq_new_key, eq_query_key};

/// The one hash table every map here shares, whose methods no key, value, or hasher type
/// re-instantiates: each takes the typed comparison as a function pointer.
pub(crate) struct Table {
	table: hash_table::HashTable<Slot>,
	vt: &'static SlotVt,
}

fn rehash(slot: &Slot) -> u64 {
	slot.hash
}

impl Table {
	const fn new(vt: &'static SlotVt) -> Self {
		Self {
			table: hash_table::HashTable::new(),
			vt,
		}
	}

	fn with_capacity(capacity: usize, vt: &'static SlotVt) -> Self {
		Self {
			table: hash_table::HashTable::with_capacity(capacity),
			vt,
		}
	}

	fn find(&self, hash: u64, query: *const u8, eq: EqFn) -> Option<&Slot> {
		// SAFETY: the typed caller pairs `eq` with its own query and this table's keys.
		self.table.find(hash, |slot| unsafe { eq(slot.key.as_ptr(), query) })
	}

	fn find_mut(&mut self, hash: u64, query: *const u8, eq: EqFn) -> Option<&mut Slot> {
		// SAFETY: as for `find`.
		self.table
			.find_mut(hash, |slot| unsafe { eq(slot.key.as_ptr(), query) })
	}

	fn entry(&mut self, hash: u64, query: *const u8, eq: EqFn) -> hash_table::Entry<'_, Slot> {
		// SAFETY: as for `find`.
		self.table
			.entry(hash, |slot| unsafe { eq(slot.key.as_ptr(), query) }, rehash)
	}

	fn remove(&mut self, hash: u64, query: *const u8, eq: EqFn) -> Option<Slot> {
		// SAFETY: as for `find`.
		let entry = self
			.table
			.find_entry(hash, |slot| unsafe { eq(slot.key.as_ptr(), query) });
		entry.ok().map(|entry| entry.remove().0)
	}

	fn insert_unique(&mut self, slot: Slot) -> &mut Slot {
		self.table.insert_unique(slot.hash, slot, rehash).into_mut()
	}

	fn retain(&mut self, keep: &mut dyn FnMut(&mut Slot) -> bool) {
		let vt = self.vt;
		// Each rejected slot leaves the table before its drop runs, so a panicking drop
		// cannot leave a freed box behind in the table.
		for slot in self.table.extract_if(|slot| !keep(slot)) {
			// SAFETY: this table's slots are of `vt`'s types, and the slot has left it.
			unsafe { slot.drop_with(vt) };
		}
	}

	fn clear(&mut self) {
		// SAFETY: this table's slots are of its `vt`'s types.
		unsafe { drop_slots(&mut self.table.drain(), self.vt) };
	}

	fn reserve(&mut self, additional: usize) {
		self.table.reserve(additional, rehash);
	}

	fn shrink_to(&mut self, min_capacity: usize) {
		self.table.shrink_to(min_capacity, rehash);
	}

	/// A copy with each key and value cloned, keeping their hashes, so it compares no key.
	fn clone_with(&self, key: CloneFn, val: CloneFn) -> Self {
		let mut clone = Self::with_capacity(self.table.len(), self.vt);
		for slot in &self.table {
			// SAFETY: the typed caller passes this table's types' clones. A panicking
			// clone drops what `clone` holds, the key cloned before it with a value of
			// its own cloned into a slot only once both are.
			let slot = unsafe {
				let k = key(slot.key.as_ptr());
				let guard = Guard(k, self.vt);
				let v = val(slot.val.as_ptr());
				std::mem::forget(guard);
				Slot {
					hash: slot.hash,
					key: k,
					val: v,
				}
			};
			clone.insert_unique(slot);
		}
		clone
	}

	fn into_table(mut self) -> (hash_table::HashTable<Slot>, &'static SlotVt) {
		(std::mem::take(&mut self.table), self.vt)
	}
}

/// Drop every slot `slots` yields, going on past a panicking drop as `std`'s collections
/// do, so a panic leaks nothing; a second panic aborts.
///
/// # Safety
///
/// Every slot must hold boxes of `vt`'s types, given up by its table.
unsafe fn drop_slots(slots: &mut dyn Iterator<Item = Slot>, vt: &'static SlotVt) {
	struct Rest<'a>(&'a mut dyn Iterator<Item = Slot>, &'static SlotVt);
	impl Drop for Rest<'_> {
		fn drop(&mut self) {
			for slot in &mut *self.0 {
				// SAFETY: as `drop_slots`' caller vouches.
				unsafe { slot.drop_with(self.1) };
			}
		}
	}
	while let Some(slot) = slots.next() {
		let rest = Rest(slots, vt);
		// SAFETY: as the caller vouches.
		unsafe { slot.drop_with(vt) };
		std::mem::forget(rest);
	}
}

/// Drops a cloned key whose value's clone panicked.
struct Guard(std::ptr::NonNull<u8>, &'static SlotVt);

impl Drop for Guard {
	fn drop(&mut self) {
		// SAFETY: the guarded key is a box of the table's key type.
		unsafe { (self.1.drop_key)(self.0.as_ptr()) }
	}
}

impl Drop for Table {
	fn drop(&mut self) {
		self.clear();
	}
}

/// A hash map, as `std::collections::HashMap`, over one shared type-erased table.
pub struct HashMap<K, V, S = RandomState> {
	hash_builder: S,
	table: Table,
	marker: PhantomData<(K, V)>,
}

/// # Safety
///
/// `slot` must be a slot of a map of `K` and `V`, alive for `'a`.
unsafe fn entry<K, V>(slot: &Slot) -> (&K, &V) {
	// SAFETY: the caller's slot boxes a `K` and a `V`.
	unsafe { (&*slot.key.as_ptr().cast::<K>(), &*slot.val.as_ptr().cast::<V>()) }
}

/// # Safety
///
/// As for `entry`, held exclusively for `'a`.
unsafe fn entry_mut<K, V>(slot: &mut Slot) -> (&K, &mut V) {
	// SAFETY: as for `entry`, `&mut Slot` being the value's only path.
	unsafe { (&*slot.key.as_ptr().cast::<K>(), &mut *slot.val.as_ptr().cast::<V>()) }
}

/// A pointer to a lookup's `&Q`, the form `eq_query_key` reads.
fn query<Q: ?Sized>(q: &&Q) -> *const u8 {
	(q as *const &Q).cast()
}

impl<K, V> HashMap<K, V, RandomState> {
	/// An empty map with a fresh `RandomState`.
	pub fn new() -> Self {
		Self::with_hasher(RandomState::new())
	}

	/// An empty map with room for `capacity` entries.
	pub fn with_capacity(capacity: usize) -> Self {
		Self::with_capacity_and_hasher(capacity, RandomState::new())
	}
}

impl<K, V, S> HashMap<K, V, S> {
	/// An empty map hashing with `hash_builder`.
	pub const fn with_hasher(hash_builder: S) -> Self {
		Self {
			hash_builder,
			table: Table::new(SlotVtOf::<K, V>::VT),
			marker: PhantomData,
		}
	}

	/// An empty map with room for `capacity` entries, hashing with `hash_builder`.
	pub fn with_capacity_and_hasher(capacity: usize, hash_builder: S) -> Self {
		Self {
			hash_builder,
			table: Table::with_capacity(capacity, SlotVtOf::<K, V>::VT),
			marker: PhantomData,
		}
	}

	/// How many entries the map holds without reallocating.
	pub fn capacity(&self) -> usize {
		self.table.table.capacity()
	}

	/// The keys, in arbitrary order.
	pub fn keys(&self) -> Keys<'_, K, V> {
		Keys { inner: self.iter() }
	}

	/// The keys, by value, in arbitrary order.
	pub fn into_keys(self) -> IntoKeys<K, V> {
		IntoKeys {
			inner: self.into_iter(),
		}
	}

	/// The values, in arbitrary order.
	pub fn values(&self) -> Values<'_, K, V> {
		Values { inner: self.iter() }
	}

	/// The values, mutably, in arbitrary order.
	pub fn values_mut(&mut self) -> ValuesMut<'_, K, V> {
		ValuesMut { inner: self.iter_mut() }
	}

	/// The values, by value, in arbitrary order.
	pub fn into_values(self) -> IntoValues<K, V> {
		IntoValues {
			inner: self.into_iter(),
		}
	}

	/// The entries, in arbitrary order.
	pub fn iter(&self) -> Iter<'_, K, V> {
		Iter {
			inner: self.table.table.iter(),
			marker: PhantomData,
		}
	}

	/// The entries with mutable values, in arbitrary order.
	pub fn iter_mut(&mut self) -> IterMut<'_, K, V> {
		IterMut {
			inner: self.table.table.iter_mut(),
			marker: PhantomData,
		}
	}

	/// The number of entries.
	pub fn len(&self) -> usize {
		self.table.table.len()
	}

	/// Whether the map has no entries.
	pub fn is_empty(&self) -> bool {
		self.len() == 0
	}

	/// Remove every entry, returning them by value, keeping the allocation.
	pub fn drain(&mut self) -> Drain<'_, K, V> {
		let vt = self.table.vt;
		Drain {
			inner: self.table.table.drain(),
			vt,
			marker: PhantomData,
		}
	}

	/// Keep the entries `f` accepts.
	pub fn retain<F: FnMut(&K, &mut V) -> bool>(&mut self, mut f: F) {
		self.table.retain(&mut |slot| {
			// SAFETY: this map's slots are `K`s and `V`s.
			let (k, v) = unsafe { entry_mut::<K, V>(slot) };
			f(k, v)
		});
	}

	/// Remove every entry, keeping the allocation.
	pub fn clear(&mut self) {
		self.table.clear();
	}

	/// The map's hasher.
	pub fn hasher(&self) -> &S {
		&self.hash_builder
	}
}

impl<K: Eq + Hash, V, S: BuildHasher> HashMap<K, V, S> {
	/// Make room for `additional` more entries.
	pub fn reserve(&mut self, additional: usize) {
		self.table.reserve(additional);
	}

	/// Shrink the allocation to fit the entries.
	pub fn shrink_to_fit(&mut self) {
		self.table.shrink_to(0);
	}

	/// Shrink the allocation, keeping room for at least `min_capacity` entries.
	pub fn shrink_to(&mut self, min_capacity: usize) {
		self.table.shrink_to(min_capacity);
	}

	/// The entry for `key`, for in-place insertion or update.
	pub fn entry(&mut self, key: K) -> Entry<'_, K, V> {
		let hash = self.hash_builder.hash_one(&key);
		match self.table.entry(hash, (&key as *const K).cast(), eq_key_new::<K>) {
			hash_table::Entry::Occupied(inner) => Entry::Occupied(OccupiedEntry {
				inner,
				marker: PhantomData,
			}),
			hash_table::Entry::Vacant(inner) => Entry::Vacant(VacantEntry {
				key,
				hash,
				inner,
				marker: PhantomData,
			}),
		}
	}

	/// The value for `k`.
	pub fn get<Q: ?Sized + Hash + Eq>(&self, k: &Q) -> Option<&V>
	where
		K: Borrow<Q>,
	{
		self.get_key_value(k).map(|(_, v)| v)
	}

	/// The stored key and value for `k`.
	pub fn get_key_value<Q: ?Sized + Hash + Eq>(&self, k: &Q) -> Option<(&K, &V)>
	where
		K: Borrow<Q>,
	{
		if self.is_empty() {
			return None;
		}
		let hash = self.hash_builder.hash_one(k);
		// SAFETY: this map's slots are `K`s and `V`s.
		self.table
			.find(hash, query(&k), eq_query_key::<K, Q>)
			.map(|slot| unsafe { entry(slot) })
	}

	/// Whether the map holds `k`.
	pub fn contains_key<Q: ?Sized + Hash + Eq>(&self, k: &Q) -> bool
	where
		K: Borrow<Q>,
	{
		self.get_key_value(k).is_some()
	}

	/// The value for `k`, mutably.
	pub fn get_mut<Q: ?Sized + Hash + Eq>(&mut self, k: &Q) -> Option<&mut V>
	where
		K: Borrow<Q>,
	{
		if self.is_empty() {
			return None;
		}
		let hash = self.hash_builder.hash_one(k);
		// SAFETY: as for `get_key_value`.
		self.table
			.find_mut(hash, query(&k), eq_query_key::<K, Q>)
			.map(|slot| unsafe { entry_mut::<K, V>(slot).1 })
	}

	/// Insert `v` at `k`, returning the value it replaced. An existing key stays.
	pub fn insert(&mut self, k: K, v: V) -> Option<V> {
		let hash = self.hash_builder.hash_one(&k);
		match self.table.entry(hash, (&k as *const K).cast(), eq_new_key::<K>) {
			hash_table::Entry::Occupied(mut slot) => {
				// SAFETY: as for `get_key_value`.
				let old = unsafe { entry_mut::<K, V>(slot.get_mut()).1 };
				Some(std::mem::replace(old, v))
			}
			hash_table::Entry::Vacant(slot) => {
				slot.insert(Slot::new(hash, k, v));
				None
			}
		}
	}

	/// Remove `k`, returning its value.
	pub fn remove<Q: ?Sized + Hash + Eq>(&mut self, k: &Q) -> Option<V>
	where
		K: Borrow<Q>,
	{
		self.remove_entry(k).map(|(_, v)| v)
	}

	/// Remove `k`, returning its stored key and value.
	pub fn remove_entry<Q: ?Sized + Hash + Eq>(&mut self, k: &Q) -> Option<(K, V)>
	where
		K: Borrow<Q>,
	{
		let hash = self.hash_builder.hash_one(k);
		// SAFETY: as for `get_key_value`.
		self.table
			.remove(hash, query(&k), eq_query_key::<K, Q>)
			.map(|slot| unsafe { slot.into_parts() })
	}
}

impl<K, V, S: Default> Default for HashMap<K, V, S> {
	fn default() -> Self {
		Self::with_hasher(S::default())
	}
}

impl<K: Clone, V: Clone, S: Clone> Clone for HashMap<K, V, S> {
	fn clone(&self) -> Self {
		Self {
			hash_builder: self.hash_builder.clone(),
			table: self.table.clone_with(clone_box::<K>, clone_box::<V>),
			marker: PhantomData,
		}
	}
}

impl<K: fmt::Debug, V: fmt::Debug, S> fmt::Debug for HashMap<K, V, S> {
	fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
		f.debug_map().entries(self.iter()).finish()
	}
}

impl<K: Eq + Hash, V: PartialEq, S: BuildHasher> PartialEq for HashMap<K, V, S> {
	fn eq(&self, other: &Self) -> bool {
		self.len() == other.len()
			&& self
				.iter()
				.all(|(key, value)| other.get(key).is_some_and(|v| *value == *v))
	}
}

impl<K: Eq + Hash, V: Eq, S: BuildHasher> Eq for HashMap<K, V, S> {}

impl<K: Eq + Hash + Borrow<Q>, Q: ?Sized + Eq + Hash, V, S: BuildHasher> Index<&Q> for HashMap<K, V, S> {
	type Output = V;

	fn index(&self, key: &Q) -> &V {
		self.get(key).expect("no entry found for key")
	}
}

impl<K: Eq + Hash, V, S: BuildHasher + Default> FromIterator<(K, V)> for HashMap<K, V, S> {
	fn from_iter<I: IntoIterator<Item = (K, V)>>(iter: I) -> Self {
		let mut map = Self::with_hasher(S::default());
		map.extend(iter);
		map
	}
}

impl<K: Eq + Hash, V, S: BuildHasher> Extend<(K, V)> for HashMap<K, V, S> {
	fn extend<I: IntoIterator<Item = (K, V)>>(&mut self, iter: I) {
		let iter = iter.into_iter();
		// `std`'s reservation: the whole hint into an empty map, half of it otherwise.
		let reserve = if self.is_empty() {
			iter.size_hint().0
		} else {
			iter.size_hint().0.div_ceil(2)
		};
		self.reserve(reserve);
		iter.for_each(move |(k, v)| {
			self.insert(k, v);
		});
	}
}

impl<'a, K: Eq + Hash + Copy, V: Copy, S: BuildHasher> Extend<(&'a K, &'a V)> for HashMap<K, V, S> {
	fn extend<I: IntoIterator<Item = (&'a K, &'a V)>>(&mut self, iter: I) {
		self.extend(iter.into_iter().map(|(&k, &v)| (k, v)));
	}
}

impl<K: Eq + Hash, V, const N: usize> From<[(K, V); N]> for HashMap<K, V, RandomState> {
	fn from(entries: [(K, V); N]) -> Self {
		entries.into_iter().collect()
	}
}

impl<'a, K, V, S> IntoIterator for &'a HashMap<K, V, S> {
	type Item = (&'a K, &'a V);
	type IntoIter = Iter<'a, K, V>;

	fn into_iter(self) -> Iter<'a, K, V> {
		self.iter()
	}
}

impl<'a, K, V, S> IntoIterator for &'a mut HashMap<K, V, S> {
	type Item = (&'a K, &'a mut V);
	type IntoIter = IterMut<'a, K, V>;

	fn into_iter(self) -> IterMut<'a, K, V> {
		self.iter_mut()
	}
}

impl<K, V, S> IntoIterator for HashMap<K, V, S> {
	type Item = (K, V);
	type IntoIter = IntoIter<K, V>;

	fn into_iter(self) -> IntoIter<K, V> {
		let (table, vt) = self.table.into_table();
		IntoIter {
			inner: table.into_iter(),
			vt,
			marker: PhantomData,
		}
	}
}

/// A view into one entry of a map, vacant or occupied.
pub enum Entry<'a, K: 'a, V: 'a> {
	/// A key the map holds.
	Occupied(OccupiedEntry<'a, K, V>),
	/// A key the map lacks.
	Vacant(VacantEntry<'a, K, V>),
}

/// A key the map holds.
pub struct OccupiedEntry<'a, K, V> {
	inner: hash_table::OccupiedEntry<'a, Slot>,
	marker: PhantomData<&'a mut (K, V)>,
}

/// A key the map lacks, held for insertion.
pub struct VacantEntry<'a, K, V> {
	key: K,
	hash: u64,
	inner: hash_table::VacantEntry<'a, Slot>,
	marker: PhantomData<&'a mut (K, V)>,
}

impl<'a, K, V> Entry<'a, K, V> {
	/// The value, inserting `default` if vacant.
	pub fn or_insert(self, default: V) -> &'a mut V {
		match self {
			Entry::Occupied(entry) => entry.into_mut(),
			Entry::Vacant(entry) => entry.insert(default),
		}
	}

	/// The value, inserting `default()` if vacant.
	pub fn or_insert_with<F: FnOnce() -> V>(self, default: F) -> &'a mut V {
		match self {
			Entry::Occupied(entry) => entry.into_mut(),
			Entry::Vacant(entry) => entry.insert(default()),
		}
	}

	/// The value, inserting `default(&key)` if vacant.
	pub fn or_insert_with_key<F: FnOnce(&K) -> V>(self, default: F) -> &'a mut V {
		match self {
			Entry::Occupied(entry) => entry.into_mut(),
			Entry::Vacant(entry) => {
				let value = default(entry.key());
				entry.insert(value)
			}
		}
	}

	/// The entry's key.
	pub fn key(&self) -> &K {
		match self {
			Entry::Occupied(entry) => entry.key(),
			Entry::Vacant(entry) => entry.key(),
		}
	}

	/// Run `f` on an occupied entry's value.
	pub fn and_modify<F: FnOnce(&mut V)>(self, f: F) -> Self {
		match self {
			Entry::Occupied(mut entry) => {
				f(entry.get_mut());
				Entry::Occupied(entry)
			}
			Entry::Vacant(entry) => Entry::Vacant(entry),
		}
	}
}

impl<'a, K, V: Default> Entry<'a, K, V> {
	/// The value, inserting `V::default()` if vacant.
	pub fn or_default(self) -> &'a mut V {
		match self {
			Entry::Occupied(entry) => entry.into_mut(),
			Entry::Vacant(entry) => entry.insert(V::default()),
		}
	}
}

impl<'a, K, V> OccupiedEntry<'a, K, V> {
	/// The stored key.
	pub fn key(&self) -> &K {
		// SAFETY: this map's slots are `K`s and `V`s.
		unsafe { entry::<K, V>(self.inner.get()).0 }
	}

	/// Remove the entry, returning its key and value.
	pub fn remove_entry(self) -> (K, V) {
		// SAFETY: as for `key`.
		unsafe { self.inner.remove().0.into_parts() }
	}

	/// The value.
	pub fn get(&self) -> &V {
		// SAFETY: as for `key`.
		unsafe { entry::<K, V>(self.inner.get()).1 }
	}

	/// The value, mutably.
	pub fn get_mut(&mut self) -> &mut V {
		// SAFETY: as for `key`.
		unsafe { entry_mut::<K, V>(self.inner.get_mut()).1 }
	}

	/// The value, mutably, for the map's borrow.
	pub fn into_mut(self) -> &'a mut V {
		// SAFETY: as for `key`.
		unsafe { entry_mut::<K, V>(self.inner.into_mut()).1 }
	}

	/// Replace the value, returning the old one.
	pub fn insert(&mut self, value: V) -> V {
		std::mem::replace(self.get_mut(), value)
	}

	/// Remove the entry, returning its value.
	pub fn remove(self) -> V {
		self.remove_entry().1
	}
}

impl<'a, K, V> VacantEntry<'a, K, V> {
	/// The key that would be inserted.
	pub fn key(&self) -> &K {
		&self.key
	}

	/// The key, without inserting.
	pub fn into_key(self) -> K {
		self.key
	}

	/// Insert `value`, returning it mutably.
	pub fn insert(self, value: V) -> &'a mut V {
		let slot = self.inner.insert(Slot::new(self.hash, self.key, value)).into_mut();
		// SAFETY: the slot just made boxes a `K` and a `V`.
		unsafe { entry_mut::<K, V>(slot).1 }
	}
}

impl<K: fmt::Debug, V: fmt::Debug> fmt::Debug for Entry<'_, K, V> {
	fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
		match self {
			Entry::Vacant(v) => f.debug_tuple("Entry").field(v).finish(),
			Entry::Occupied(o) => f.debug_tuple("Entry").field(o).finish(),
		}
	}
}

impl<K: fmt::Debug, V: fmt::Debug> fmt::Debug for OccupiedEntry<'_, K, V> {
	fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
		f.debug_struct("OccupiedEntry")
			.field("key", self.key())
			.field("value", self.get())
			.finish()
	}
}

impl<K: fmt::Debug, V> fmt::Debug for VacantEntry<'_, K, V> {
	fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
		f.debug_tuple("VacantEntry").field(self.key()).finish()
	}
}

/// The entries of a map, by reference, in arbitrary order.
pub struct Iter<'a, K, V> {
	inner: hash_table::Iter<'a, Slot>,
	marker: PhantomData<&'a (K, V)>,
}

impl<'a, K, V> Iterator for Iter<'a, K, V> {
	type Item = (&'a K, &'a V);

	fn next(&mut self) -> Option<(&'a K, &'a V)> {
		// SAFETY: the map's slots are its `K`s and `V`s.
		self.inner.next().map(|slot| unsafe { entry(slot) })
	}

	fn size_hint(&self) -> (usize, Option<usize>) {
		self.inner.size_hint()
	}
}

impl<K, V> Clone for Iter<'_, K, V> {
	fn clone(&self) -> Self {
		Self {
			inner: self.inner.clone(),
			marker: PhantomData,
		}
	}
}

impl<K: fmt::Debug, V: fmt::Debug> fmt::Debug for Iter<'_, K, V> {
	fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
		f.debug_list().entries(self.clone()).finish()
	}
}

/// The entries of a map with mutable values, in arbitrary order.
pub struct IterMut<'a, K, V> {
	inner: hash_table::IterMut<'a, Slot>,
	marker: PhantomData<(&'a K, &'a mut V)>,
}

impl<'a, K, V> Iterator for IterMut<'a, K, V> {
	type Item = (&'a K, &'a mut V);

	fn next(&mut self) -> Option<(&'a K, &'a mut V)> {
		// SAFETY: as for `Iter`.
		self.inner.next().map(|slot| unsafe { entry_mut(slot) })
	}

	fn size_hint(&self) -> (usize, Option<usize>) {
		self.inner.size_hint()
	}
}

/// The entries of a map, by value, in arbitrary order.
pub struct IntoIter<K, V> {
	inner: hash_table::IntoIter<Slot>,
	vt: &'static SlotVt,
	marker: PhantomData<(K, V)>,
}

impl<K, V> Iterator for IntoIter<K, V> {
	type Item = (K, V);

	fn next(&mut self) -> Option<(K, V)> {
		// SAFETY: as for `Iter`.
		self.inner.next().map(|slot| unsafe { slot.into_parts() })
	}

	fn size_hint(&self) -> (usize, Option<usize>) {
		self.inner.size_hint()
	}
}

impl<K, V> Drop for IntoIter<K, V> {
	fn drop(&mut self) {
		// SAFETY: the slots left are the map's own.
		unsafe { drop_slots(&mut self.inner, self.vt) };
	}
}

/// The entries drained from a map, by value, in arbitrary order.
pub struct Drain<'a, K, V> {
	inner: hash_table::Drain<'a, Slot>,
	vt: &'static SlotVt,
	marker: PhantomData<&'a mut (K, V)>,
}

impl<K, V> Iterator for Drain<'_, K, V> {
	type Item = (K, V);

	fn next(&mut self) -> Option<(K, V)> {
		// SAFETY: as for `Iter`.
		self.inner.next().map(|slot| unsafe { slot.into_parts() })
	}

	fn size_hint(&self) -> (usize, Option<usize>) {
		self.inner.size_hint()
	}
}

impl<K, V> Drop for Drain<'_, K, V> {
	fn drop(&mut self) {
		// SAFETY: the slots left are the map's own.
		unsafe { drop_slots(&mut self.inner, self.vt) };
	}
}

/// `ExactSizeIterator` and `FusedIterator`, which every iterator here has.
macro_rules! exact {
	($($name:ident<$($lt:lifetime,)? K, V>),*) => {$(
		impl<$($lt,)? K, V> ExactSizeIterator for $name<$($lt,)? K, V> {
			fn len(&self) -> usize {
				self.inner.len()
			}
		}

		impl<$($lt,)? K, V> FusedIterator for $name<$($lt,)? K, V> {}
	)*};
}

exact!(Iter<'a, K, V>, IterMut<'a, K, V>, IntoIter<K, V>, Drain<'a, K, V>);
exact!(Keys<'a, K, V>, Values<'a, K, V>, ValuesMut<'a, K, V>, IntoKeys<K, V>, IntoValues<K, V>);

/// The projections of another iterator here: keys or values.
macro_rules! project {
	($(#[$doc:meta])* $name:ident<$($lt:lifetime,)? K, V>, $from:ty, $item:ty, |$x:pat_param| $map:expr) => {
		$(#[$doc])*
		pub struct $name<$($lt,)? K, V> {
			inner: $from,
		}

		impl<$($lt,)? K, V> Iterator for $name<$($lt,)? K, V> {
			type Item = $item;

			fn next(&mut self) -> Option<$item> {
				self.inner.next().map(|$x| $map)
			}

			fn size_hint(&self) -> (usize, Option<usize>) {
				self.inner.size_hint()
			}
		}
	};
}

project!(
	/// The keys of a map, in arbitrary order.
	Keys<'a, K, V>, Iter<'a, K, V>, &'a K, |(k, _)| k
);
project!(
	/// The values of a map, in arbitrary order.
	Values<'a, K, V>, Iter<'a, K, V>, &'a V, |(_, v)| v
);
project!(
	/// The values of a map, mutably, in arbitrary order.
	ValuesMut<'a, K, V>, IterMut<'a, K, V>, &'a mut V, |(_, v)| v
);
project!(
	/// The keys of a map, by value, in arbitrary order.
	IntoKeys<K, V>, IntoIter<K, V>, K, |(k, _)| k
);
project!(
	/// The values of a map, by value, in arbitrary order.
	IntoValues<K, V>, IntoIter<K, V>, V, |(_, v)| v
);

impl<K, V> Clone for Keys<'_, K, V> {
	fn clone(&self) -> Self {
		Self {
			inner: self.inner.clone(),
		}
	}
}

impl<K, V> Clone for Values<'_, K, V> {
	fn clone(&self) -> Self {
		Self {
			inner: self.inner.clone(),
		}
	}
}

impl<K: fmt::Debug, V> fmt::Debug for Keys<'_, K, V> {
	fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
		f.debug_list().entries(self.clone()).finish()
	}
}

impl<K, V: fmt::Debug> fmt::Debug for Values<'_, K, V> {
	fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
		f.debug_list().entries(self.clone()).finish()
	}
}

impl<K, S> HashMap<K, (), S> {
	/// The set's `replace`: insert `key`, or swap it for the equal stored key and return that.
	pub(crate) fn replace_key(&mut self, key: K) -> Option<K>
	where
		K: Eq + Hash,
		S: BuildHasher,
	{
		let hash = self.hash_builder.hash_one(&key);
		match self.table.entry(hash, (&key as *const K).cast(), eq_key_new::<K>) {
			hash_table::Entry::Occupied(mut slot) => {
				let stored = &mut slot.get_mut().key;
				let old = std::mem::replace(stored, crate::raw::into_raw(key));
				// SAFETY: the stored key was this map's `K`, now given up by the slot.
				Some(unsafe { crate::raw::from_raw(old) })
			}
			hash_table::Entry::Vacant(slot) => {
				slot.insert(Slot::new(hash, key, ()));
				None
			}
		}
	}
}
