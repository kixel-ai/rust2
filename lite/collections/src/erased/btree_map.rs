//! A type-erased `BTreeMap`, with `std::collections::btree_map`'s names.

use std::borrow::Borrow;
use std::cmp::Ordering;
use std::fmt;
use std::hash::{Hash, Hasher};
use std::iter::FusedIterator;
use std::marker::PhantomData;
use std::ops::{Bound, Index, RangeBounds};

use crate::raw::{Erased, Val, with_cloners};

type Inner = std::collections::BTreeMap<Erased, Val>;

/// An ordered map, as `std::collections::BTreeMap`, over one shared type-erased B-tree.
pub struct BTreeMap<K, V> {
	inner: Inner,
	marker: PhantomData<(K, V)>,
}

/// # Safety
///
/// `key` must be a key of a map of `K`, alive for `'a`.
unsafe fn key<K>(key: &Erased) -> &K {
	// SAFETY: the caller's key boxes a `K`.
	unsafe { &*key.ptr().cast::<K>() }
}

/// # Safety
///
/// `val` must be a value of a map of `V`, alive for `'a`.
unsafe fn val<V>(val: &Val) -> &V {
	// SAFETY: the caller's value boxes a `V`.
	unsafe { &*val.ptr().cast::<V>() }
}

/// # Safety
///
/// As for `val`, held exclusively for `'a`.
unsafe fn val_mut<V>(val: &mut Val) -> &mut V {
	// SAFETY: the caller's value boxes a `V`, and `&mut Val` is its only path.
	unsafe { &mut *val.ptr().cast::<V>() }
}

/// # Safety
///
/// `pair` must be an entry of a map of `K` and `V`.
unsafe fn pair<K, V>((k, v): (Erased, Val)) -> (K, V) {
	// SAFETY: as the caller vouches.
	unsafe { (k.into_key(), v.into_value()) }
}

/// The probes a borrowed range bound searches with, pointing at `bound`'s `&T`.
fn probe<K: Borrow<T>, T: ?Sized + Ord>(bound: &Bound<&T>) -> Bound<Erased> {
	match bound {
		Bound::Included(t) => Bound::Included(Erased::probe::<K, T>(t)),
		Bound::Excluded(t) => Bound::Excluded(Erased::probe::<K, T>(t)),
		Bound::Unbounded => Bound::Unbounded,
	}
}

impl<K, V> BTreeMap<K, V> {
	/// An empty map.
	pub const fn new() -> Self {
		Self {
			inner: Inner::new(),
			marker: PhantomData,
		}
	}

	/// Remove every entry.
	pub fn clear(&mut self) {
		self.inner.clear();
	}

	/// The number of entries.
	pub fn len(&self) -> usize {
		self.inner.len()
	}

	/// Whether the map has no entries.
	pub fn is_empty(&self) -> bool {
		self.inner.is_empty()
	}

	/// The entries in key order.
	pub fn iter(&self) -> Iter<'_, K, V> {
		Iter {
			inner: self.inner.iter(),
			marker: PhantomData,
		}
	}

	/// The entries in key order, with mutable values.
	pub fn iter_mut(&mut self) -> IterMut<'_, K, V> {
		IterMut {
			inner: self.inner.iter_mut(),
			marker: PhantomData,
		}
	}

	/// The keys in order.
	pub fn keys(&self) -> Keys<'_, K, V> {
		Keys { inner: self.iter() }
	}

	/// The values in key order.
	pub fn values(&self) -> Values<'_, K, V> {
		Values { inner: self.iter() }
	}

	/// The values in key order, mutably.
	pub fn values_mut(&mut self) -> ValuesMut<'_, K, V> {
		ValuesMut { inner: self.iter_mut() }
	}

	/// The keys in order, by value.
	pub fn into_keys(self) -> IntoKeys<K, V> {
		IntoKeys {
			inner: self.into_iter(),
		}
	}

	/// The values in key order, by value.
	pub fn into_values(self) -> IntoValues<K, V> {
		IntoValues {
			inner: self.into_iter(),
		}
	}
}

impl<K: Ord, V> BTreeMap<K, V> {
	/// The value for `k`.
	pub fn get<Q: ?Sized + Ord>(&self, k: &Q) -> Option<&V>
	where
		K: Borrow<Q>,
	{
		// SAFETY: this map's values are `V`s.
		self.inner.get(&Erased::probe::<K, Q>(&k)).map(|v| unsafe { val(v) })
	}

	/// The stored key and value for `k`.
	pub fn get_key_value<Q: ?Sized + Ord>(&self, k: &Q) -> Option<(&K, &V)>
	where
		K: Borrow<Q>,
	{
		// SAFETY: this map's entries are `K`s and `V`s.
		self.inner
			.get_key_value(&Erased::probe::<K, Q>(&k))
			.map(|(k, v)| unsafe { (key(k), val(v)) })
	}

	/// The value for `k`, mutably.
	pub fn get_mut<Q: ?Sized + Ord>(&mut self, k: &Q) -> Option<&mut V>
	where
		K: Borrow<Q>,
	{
		// SAFETY: as for `get`.
		self.inner
			.get_mut(&Erased::probe::<K, Q>(&k))
			.map(|v| unsafe { val_mut(v) })
	}

	/// Whether the map holds `k`.
	pub fn contains_key<Q: ?Sized + Ord>(&self, k: &Q) -> bool
	where
		K: Borrow<Q>,
	{
		self.inner.contains_key(&Erased::probe::<K, Q>(&k))
	}

	/// Insert `value` at `key`, returning the value it replaced. An existing key stays.
	pub fn insert(&mut self, key: K, value: V) -> Option<V> {
		// SAFETY: this map's values are `V`s.
		self.inner
			.insert(Erased::key(key), Val::new(value))
			.map(|v| unsafe { v.into_value() })
	}

	/// Remove `k`, returning its value.
	pub fn remove<Q: ?Sized + Ord>(&mut self, k: &Q) -> Option<V>
	where
		K: Borrow<Q>,
	{
		self.remove_entry(k).map(|(_, v)| v)
	}

	/// Remove `k`, returning its stored key and value.
	pub fn remove_entry<Q: ?Sized + Ord>(&mut self, k: &Q) -> Option<(K, V)>
	where
		K: Borrow<Q>,
	{
		// SAFETY: this map's entries are `K`s and `V`s.
		self.inner
			.remove_entry(&Erased::probe::<K, Q>(&k))
			.map(|e| unsafe { pair(e) })
	}

	/// Keep the entries `f` accepts, visiting them in key order.
	pub fn retain<F: FnMut(&K, &mut V) -> bool>(&mut self, mut f: F) {
		// SAFETY: this map's entries are `K`s and `V`s.
		let mut f = |k: &Erased, v: &mut Val| unsafe { f(key(k), val_mut(v)) };
		retain(&mut self.inner, &mut f);
	}

	/// Move every entry of `other` into `self`, `other`'s value replacing on a shared key.
	pub fn append(&mut self, other: &mut Self) {
		self.inner.append(&mut other.inner);
	}

	/// Split off the entries from `key` on.
	pub fn split_off<Q: ?Sized + Ord>(&mut self, key: &Q) -> Self
	where
		K: Borrow<Q>,
	{
		Self {
			inner: self.inner.split_off(&Erased::probe::<K, Q>(&key)),
			marker: PhantomData,
		}
	}

	/// The entry for `key`, for in-place insertion or update.
	pub fn entry(&mut self, key: K) -> Entry<'_, K, V> {
		match self.inner.entry(Erased::key(key)) {
			std::collections::btree_map::Entry::Vacant(inner) => Entry::Vacant(VacantEntry {
				inner,
				marker: PhantomData,
			}),
			std::collections::btree_map::Entry::Occupied(inner) => Entry::Occupied(OccupiedEntry {
				inner,
				marker: PhantomData,
			}),
		}
	}

	/// The first entry.
	pub fn first_key_value(&self) -> Option<(&K, &V)> {
		// SAFETY: this map's entries are `K`s and `V`s.
		self.inner.first_key_value().map(|(k, v)| unsafe { (key(k), val(v)) })
	}

	/// The last entry.
	pub fn last_key_value(&self) -> Option<(&K, &V)> {
		// SAFETY: as for `first_key_value`.
		self.inner.last_key_value().map(|(k, v)| unsafe { (key(k), val(v)) })
	}

	/// The first entry, for in-place update or removal.
	pub fn first_entry(&mut self) -> Option<OccupiedEntry<'_, K, V>> {
		self.inner.first_entry().map(|inner| OccupiedEntry {
			inner,
			marker: PhantomData,
		})
	}

	/// The last entry, for in-place update or removal.
	pub fn last_entry(&mut self) -> Option<OccupiedEntry<'_, K, V>> {
		self.inner.last_entry().map(|inner| OccupiedEntry {
			inner,
			marker: PhantomData,
		})
	}

	/// Remove and return the first entry.
	pub fn pop_first(&mut self) -> Option<(K, V)> {
		// SAFETY: this map's entries are `K`s and `V`s.
		self.inner.pop_first().map(|e| unsafe { pair(e) })
	}

	/// Remove and return the last entry.
	pub fn pop_last(&mut self) -> Option<(K, V)> {
		// SAFETY: as for `pop_first`.
		self.inner.pop_last().map(|e| unsafe { pair(e) })
	}

	/// The entries within `range`, in key order.
	pub fn range<T: ?Sized + Ord, R: RangeBounds<T>>(&self, range: R) -> Range<'_, K, V>
	where
		K: Borrow<T>,
	{
		let (start, end) = (range.start_bound(), range.end_bound());
		let (start, end) = (probe::<K, T>(&start), probe::<K, T>(&end));
		Range {
			inner: self.inner.range((start.as_ref(), end.as_ref())),
			marker: PhantomData,
		}
	}

	/// The entries within `range`, in key order, with mutable values.
	pub fn range_mut<T: ?Sized + Ord, R: RangeBounds<T>>(&mut self, range: R) -> RangeMut<'_, K, V>
	where
		K: Borrow<T>,
	{
		let (start, end) = (range.start_bound(), range.end_bound());
		let (start, end) = (probe::<K, T>(&start), probe::<K, T>(&end));
		RangeMut {
			inner: self.inner.range_mut((start.as_ref(), end.as_ref())),
			marker: PhantomData,
		}
	}
}

/// `std`'s `retain` over the erased tree, through one closure type.
fn retain(inner: &mut Inner, f: &mut dyn FnMut(&Erased, &mut Val) -> bool) {
	inner.retain(|k, v| f(k, v));
}

impl<K, V> Default for BTreeMap<K, V> {
	fn default() -> Self {
		Self::new()
	}
}

impl<K: Clone, V: Clone> Clone for BTreeMap<K, V> {
	fn clone(&self) -> Self {
		Self {
			inner: with_cloners::<K, V, _>(|| self.inner.clone()),
			marker: PhantomData,
		}
	}
}

impl<K: fmt::Debug, V: fmt::Debug> fmt::Debug for BTreeMap<K, V> {
	fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
		f.debug_map().entries(self.iter()).finish()
	}
}

impl<K: PartialEq, V: PartialEq> PartialEq for BTreeMap<K, V> {
	fn eq(&self, other: &Self) -> bool {
		self.len() == other.len() && self.iter().zip(other).all(|(a, b)| a == b)
	}
}

impl<K: Eq, V: Eq> Eq for BTreeMap<K, V> {}

impl<K: PartialOrd, V: PartialOrd> PartialOrd for BTreeMap<K, V> {
	fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
		self.iter().partial_cmp(other.iter())
	}
}

impl<K: Ord, V: Ord> Ord for BTreeMap<K, V> {
	fn cmp(&self, other: &Self) -> Ordering {
		self.iter().cmp(other.iter())
	}
}

impl<K: Hash, V: Hash> Hash for BTreeMap<K, V> {
	fn hash<H: Hasher>(&self, state: &mut H) {
		// What `std`'s `write_length_prefix` writes by default.
		state.write_usize(self.len());
		for entry in self {
			entry.hash(state);
		}
	}
}

impl<K: Ord + Borrow<Q>, Q: ?Sized + Ord, V> Index<&Q> for BTreeMap<K, V> {
	type Output = V;

	fn index(&self, key: &Q) -> &V {
		self.get(key).expect("no entry found for key")
	}
}

impl<K: Ord, V> FromIterator<(K, V)> for BTreeMap<K, V> {
	fn from_iter<I: IntoIterator<Item = (K, V)>>(iter: I) -> Self {
		let entries: Vec<(Erased, Val)> = iter.into_iter().map(|(k, v)| (Erased::key(k), Val::new(v))).collect();
		Self {
			inner: from_entries(entries),
			marker: PhantomData,
		}
	}
}

/// `std`'s sort, dedup, and bulk build, over the erased entries.
fn from_entries(entries: Vec<(Erased, Val)>) -> Inner {
	entries.into_iter().collect()
}

impl<K: Ord, V> Extend<(K, V)> for BTreeMap<K, V> {
	fn extend<I: IntoIterator<Item = (K, V)>>(&mut self, iter: I) {
		iter.into_iter().for_each(move |(k, v)| {
			self.insert(k, v);
		});
	}
}

impl<'a, K: Ord + Copy, V: Copy> Extend<(&'a K, &'a V)> for BTreeMap<K, V> {
	fn extend<I: IntoIterator<Item = (&'a K, &'a V)>>(&mut self, iter: I) {
		self.extend(iter.into_iter().map(|(&k, &v)| (k, v)));
	}
}

impl<K: Ord, V, const N: usize> From<[(K, V); N]> for BTreeMap<K, V> {
	fn from(entries: [(K, V); N]) -> Self {
		entries.into_iter().collect()
	}
}

impl<'a, K, V> IntoIterator for &'a BTreeMap<K, V> {
	type Item = (&'a K, &'a V);
	type IntoIter = Iter<'a, K, V>;

	fn into_iter(self) -> Iter<'a, K, V> {
		self.iter()
	}
}

impl<'a, K, V> IntoIterator for &'a mut BTreeMap<K, V> {
	type Item = (&'a K, &'a mut V);
	type IntoIter = IterMut<'a, K, V>;

	fn into_iter(self) -> IterMut<'a, K, V> {
		self.iter_mut()
	}
}

impl<K, V> IntoIterator for BTreeMap<K, V> {
	type Item = (K, V);
	type IntoIter = IntoIter<K, V>;

	fn into_iter(self) -> IntoIter<K, V> {
		IntoIter {
			inner: self.inner.into_iter(),
			marker: PhantomData,
		}
	}
}

/// A view into one entry of a map, vacant or occupied.
pub enum Entry<'a, K: 'a, V: 'a> {
	/// A key the map lacks.
	Vacant(VacantEntry<'a, K, V>),
	/// A key the map holds.
	Occupied(OccupiedEntry<'a, K, V>),
}

/// A key the map lacks, held for insertion.
pub struct VacantEntry<'a, K, V> {
	inner: std::collections::btree_map::VacantEntry<'a, Erased, Val>,
	marker: PhantomData<&'a mut (K, V)>,
}

/// A key the map holds.
pub struct OccupiedEntry<'a, K, V> {
	inner: std::collections::btree_map::OccupiedEntry<'a, Erased, Val>,
	marker: PhantomData<&'a mut (K, V)>,
}

impl<'a, K: Ord, V> Entry<'a, K, V> {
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

impl<'a, K: Ord, V: Default> Entry<'a, K, V> {
	/// The value, inserting `V::default()` if vacant.
	pub fn or_default(self) -> &'a mut V {
		match self {
			Entry::Occupied(entry) => entry.into_mut(),
			Entry::Vacant(entry) => entry.insert(V::default()),
		}
	}
}

impl<'a, K: Ord, V> VacantEntry<'a, K, V> {
	/// The key that would be inserted.
	pub fn key(&self) -> &K {
		// SAFETY: this map's keys are `K`s.
		unsafe { key(self.inner.key()) }
	}

	/// The key, without inserting.
	pub fn into_key(self) -> K {
		// SAFETY: as for `key`.
		unsafe { self.inner.into_key().into_key() }
	}

	/// Insert `value`, returning it mutably.
	pub fn insert(self, value: V) -> &'a mut V {
		// SAFETY: this map's values are `V`s.
		unsafe { val_mut(self.inner.insert(Val::new(value))) }
	}
}

impl<'a, K: Ord, V> OccupiedEntry<'a, K, V> {
	/// The stored key.
	pub fn key(&self) -> &K {
		// SAFETY: this map's keys are `K`s.
		unsafe { key(self.inner.key()) }
	}

	/// Remove the entry, returning its key and value.
	pub fn remove_entry(self) -> (K, V) {
		// SAFETY: this map's entries are `K`s and `V`s.
		unsafe { pair(self.inner.remove_entry()) }
	}

	/// The value.
	pub fn get(&self) -> &V {
		// SAFETY: this map's values are `V`s.
		unsafe { val(self.inner.get()) }
	}

	/// The value, mutably.
	pub fn get_mut(&mut self) -> &mut V {
		// SAFETY: as for `get`.
		unsafe { val_mut(self.inner.get_mut()) }
	}

	/// The value, mutably, for the map's borrow.
	pub fn into_mut(self) -> &'a mut V {
		// SAFETY: as for `get`.
		unsafe { val_mut(self.inner.into_mut()) }
	}

	/// Replace the value, returning the old one.
	pub fn insert(&mut self, value: V) -> V {
		// SAFETY: as for `get`.
		unsafe { self.inner.insert(Val::new(value)).into_value() }
	}

	/// Remove the entry, returning its value.
	pub fn remove(self) -> V {
		self.remove_entry().1
	}
}

impl<K: fmt::Debug + Ord, V: fmt::Debug> fmt::Debug for Entry<'_, K, V> {
	fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
		match self {
			Entry::Vacant(v) => f.debug_tuple("Entry").field(v).finish(),
			Entry::Occupied(o) => f.debug_tuple("Entry").field(o).finish(),
		}
	}
}

impl<K: fmt::Debug + Ord, V> fmt::Debug for VacantEntry<'_, K, V> {
	fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
		f.debug_tuple("VacantEntry").field(self.key()).finish()
	}
}

impl<K: fmt::Debug + Ord, V: fmt::Debug> fmt::Debug for OccupiedEntry<'_, K, V> {
	fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
		f.debug_struct("OccupiedEntry")
			.field("key", self.key())
			.field("value", self.get())
			.finish()
	}
}

/// The trait impls every iterator here shares, mapping its erased item to the typed one.
macro_rules! iterator {
	([$($gen:tt)*] $name:ty, $item:ty, |$x:pat_param| $map:expr) => {
		impl<$($gen)*> Iterator for $name {
			type Item = $item;

			fn next(&mut self) -> Option<$item> {
				// SAFETY: the map's entries are its `K`s and `V`s.
				self.inner.next().map(|$x| unsafe { $map })
			}

			fn size_hint(&self) -> (usize, Option<usize>) {
				self.inner.size_hint()
			}
		}

		impl<$($gen)*> DoubleEndedIterator for $name {
			fn next_back(&mut self) -> Option<$item> {
				// SAFETY: as for `next`.
				self.inner.next_back().map(|$x| unsafe { $map })
			}
		}

		impl<$($gen)*> FusedIterator for $name {}
	};
}

/// An iterator's `ExactSizeIterator`, which `std`'s has for every one but a range.
macro_rules! exact {
	([$($gen:tt)*] $name:ty) => {
		impl<$($gen)*> ExactSizeIterator for $name {
			fn len(&self) -> usize {
				self.inner.len()
			}
		}
	};
}

/// A borrowing iterator's `Clone` and `Debug`.
macro_rules! cloned {
	([$($gen:tt)*] $name:ty, [$($debug:tt)*]) => {
		impl<$($gen)*> Clone for $name {
			fn clone(&self) -> Self {
				Self { inner: self.inner.clone(), ..*self }
			}
		}

		impl<$($gen)* , > fmt::Debug for $name where $($debug)* {
			fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
				f.debug_list().entries(self.clone()).finish()
			}
		}
	};
}

/// The entries of a map, by reference, in key order.
pub struct Iter<'a, K, V> {
	inner: std::collections::btree_map::Iter<'a, Erased, Val>,
	marker: PhantomData<&'a (K, V)>,
}
iterator!(['a, K: 'a, V: 'a] Iter<'a, K, V>, (&'a K, &'a V), |(k, v)| (key(k), val(v)));
exact!(['a, K, V] Iter<'a, K, V>);
cloned!(['a, K, V] Iter<'a, K, V>, [K: fmt::Debug, V: fmt::Debug]);

/// The entries of a map in key order, with mutable values.
pub struct IterMut<'a, K, V> {
	inner: std::collections::btree_map::IterMut<'a, Erased, Val>,
	marker: PhantomData<(&'a K, &'a mut V)>,
}
iterator!(['a, K: 'a, V: 'a] IterMut<'a, K, V>, (&'a K, &'a mut V), |(k, v)| (key(k), val_mut(v)));
exact!(['a, K, V] IterMut<'a, K, V>);

/// The entries of a map, by value, in key order.
pub struct IntoIter<K, V> {
	inner: std::collections::btree_map::IntoIter<Erased, Val>,
	marker: PhantomData<(K, V)>,
}
iterator!([K, V] IntoIter<K, V>, (K, V), |e| pair(e));
exact!([K, V] IntoIter<K, V>);

/// The entries of a map within a range.
pub struct Range<'a, K, V> {
	inner: std::collections::btree_map::Range<'a, Erased, Val>,
	marker: PhantomData<&'a (K, V)>,
}
iterator!(['a, K: 'a, V: 'a] Range<'a, K, V>, (&'a K, &'a V), |(k, v)| (key(k), val(v)));
cloned!(['a, K, V] Range<'a, K, V>, [K: fmt::Debug, V: fmt::Debug]);

/// The entries of a map within a range, with mutable values.
pub struct RangeMut<'a, K, V> {
	inner: std::collections::btree_map::RangeMut<'a, Erased, Val>,
	marker: PhantomData<(&'a K, &'a mut V)>,
}
iterator!(['a, K: 'a, V: 'a] RangeMut<'a, K, V>, (&'a K, &'a mut V), |(k, v)| (key(k), val_mut(v)));

/// The projections of another iterator here: keys or values.
macro_rules! project {
	($(#[$doc:meta])* $name:ident<$($lt:lifetime,)? K, V>, $from:ty, $item:ty, |$x:pat_param| $map:expr, exact: $exact:literal) => {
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

		impl<$($lt,)? K, V> DoubleEndedIterator for $name<$($lt,)? K, V> {
			fn next_back(&mut self) -> Option<$item> {
				self.inner.next_back().map(|$x| $map)
			}
		}

		impl<$($lt,)? K, V> FusedIterator for $name<$($lt,)? K, V> {}

		impl<$($lt,)? K, V> ExactSizeIterator for $name<$($lt,)? K, V> {
			fn len(&self) -> usize {
				self.inner.len()
			}
		}
	};
}

project!(
	/// The keys of a map, in order.
	Keys<'a, K, V>, Iter<'a, K, V>, &'a K, |(k, _)| k, exact: true
);
project!(
	/// The values of a map, in key order.
	Values<'a, K, V>, Iter<'a, K, V>, &'a V, |(_, v)| v, exact: true
);
project!(
	/// The values of a map in key order, mutably.
	ValuesMut<'a, K, V>, IterMut<'a, K, V>, &'a mut V, |(_, v)| v, exact: true
);
project!(
	/// The keys of a map, by value, in order.
	IntoKeys<K, V>, IntoIter<K, V>, K, |(k, _)| k, exact: true
);
project!(
	/// The values of a map, by value, in key order.
	IntoValues<K, V>, IntoIter<K, V>, V, |(_, v)| v, exact: true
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
