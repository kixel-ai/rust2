//! A type-erased `HashSet`, with `std::collections::hash_set`'s names.

use std::borrow::Borrow;
use std::fmt;
use std::hash::{BuildHasher, Hash};
use std::iter::{Chain, FusedIterator};

use super::hash_map::{self, HashMap, RandomState};

/// A hash set, as `std::collections::HashSet`, over the maps' one type-erased table.
pub struct HashSet<T, S = RandomState> {
	map: HashMap<T, (), S>,
}

impl<T> HashSet<T, RandomState> {
	/// An empty set with a fresh `RandomState`.
	pub fn new() -> Self {
		Self { map: HashMap::new() }
	}

	/// An empty set with room for `capacity` items.
	pub fn with_capacity(capacity: usize) -> Self {
		Self {
			map: HashMap::with_capacity(capacity),
		}
	}
}

impl<T, S> HashSet<T, S> {
	/// An empty set hashing with `hasher`.
	pub const fn with_hasher(hasher: S) -> Self {
		Self {
			map: HashMap::with_hasher(hasher),
		}
	}

	/// An empty set with room for `capacity` items, hashing with `hasher`.
	pub fn with_capacity_and_hasher(capacity: usize, hasher: S) -> Self {
		Self {
			map: HashMap::with_capacity_and_hasher(capacity, hasher),
		}
	}

	/// How many items the set holds without reallocating.
	pub fn capacity(&self) -> usize {
		self.map.capacity()
	}

	/// The items, in arbitrary order.
	pub fn iter(&self) -> Iter<'_, T> {
		Iter { inner: self.map.keys() }
	}

	/// The number of items.
	pub fn len(&self) -> usize {
		self.map.len()
	}

	/// Whether the set has no items.
	pub fn is_empty(&self) -> bool {
		self.map.is_empty()
	}

	/// Remove every item, returning them by value, keeping the allocation.
	pub fn drain(&mut self) -> Drain<'_, T> {
		Drain {
			inner: self.map.drain(),
		}
	}

	/// Keep the items `f` accepts.
	pub fn retain<F: FnMut(&T) -> bool>(&mut self, mut f: F) {
		self.map.retain(|k, _| f(k));
	}

	/// Remove every item, keeping the allocation.
	pub fn clear(&mut self) {
		self.map.clear();
	}

	/// The set's hasher.
	pub fn hasher(&self) -> &S {
		self.map.hasher()
	}
}

impl<T: Eq + Hash, S: BuildHasher> HashSet<T, S> {
	/// Make room for `additional` more items.
	pub fn reserve(&mut self, additional: usize) {
		self.map.reserve(additional);
	}

	/// Shrink the allocation to fit the items.
	pub fn shrink_to_fit(&mut self) {
		self.map.shrink_to_fit();
	}

	/// Shrink the allocation, keeping room for at least `min_capacity` items.
	pub fn shrink_to(&mut self, min_capacity: usize) {
		self.map.shrink_to(min_capacity);
	}

	/// The items in `self` but not `other`.
	pub fn difference<'a>(&'a self, other: &'a Self) -> Difference<'a, T, S> {
		Difference {
			iter: self.iter(),
			other,
		}
	}

	/// The items in exactly one of `self` and `other`.
	pub fn symmetric_difference<'a>(&'a self, other: &'a Self) -> SymmetricDifference<'a, T, S> {
		SymmetricDifference {
			iter: self.difference(other).chain(other.difference(self)),
		}
	}

	/// The items in both `self` and `other`, iterating the smaller.
	pub fn intersection<'a>(&'a self, other: &'a Self) -> Intersection<'a, T, S> {
		if self.len() <= other.len() {
			Intersection {
				iter: self.iter(),
				other,
			}
		} else {
			Intersection {
				iter: other.iter(),
				other: self,
			}
		}
	}

	/// The items in either `self` or `other`, once each, iterating the larger first.
	pub fn union<'a>(&'a self, other: &'a Self) -> Union<'a, T, S> {
		if self.len() >= other.len() {
			Union {
				iter: self.iter().chain(other.difference(self)),
			}
		} else {
			Union {
				iter: other.iter().chain(self.difference(other)),
			}
		}
	}

	/// Whether the set holds `value`.
	pub fn contains<Q: ?Sized + Hash + Eq>(&self, value: &Q) -> bool
	where
		T: Borrow<Q>,
	{
		self.map.contains_key(value)
	}

	/// The stored item equal to `value`.
	pub fn get<Q: ?Sized + Hash + Eq>(&self, value: &Q) -> Option<&T>
	where
		T: Borrow<Q>,
	{
		self.map.get_key_value(value).map(|(k, _)| k)
	}

	/// Whether `self` and `other` share no item.
	pub fn is_disjoint(&self, other: &Self) -> bool {
		if self.len() <= other.len() {
			self.iter().all(|v| !other.contains(v))
		} else {
			other.iter().all(|v| !self.contains(v))
		}
	}

	/// Whether every item of `self` is in `other`.
	pub fn is_subset(&self, other: &Self) -> bool {
		self.len() <= other.len() && self.iter().all(|v| other.contains(v))
	}

	/// Whether every item of `other` is in `self`.
	pub fn is_superset(&self, other: &Self) -> bool {
		other.is_subset(self)
	}

	/// Insert `value`, returning whether it was new. An existing equal item stays.
	pub fn insert(&mut self, value: T) -> bool {
		self.map.insert(value, ()).is_none()
	}

	/// Insert `value`, returning the equal item it replaced.
	pub fn replace(&mut self, value: T) -> Option<T> {
		self.map.replace_key(value)
	}

	/// Remove `value`, returning whether it was present.
	pub fn remove<Q: ?Sized + Hash + Eq>(&mut self, value: &Q) -> bool
	where
		T: Borrow<Q>,
	{
		self.map.remove(value).is_some()
	}

	/// Remove and return the stored item equal to `value`.
	pub fn take<Q: ?Sized + Hash + Eq>(&mut self, value: &Q) -> Option<T>
	where
		T: Borrow<Q>,
	{
		self.map.remove_entry(value).map(|(k, _)| k)
	}
}

impl<T, S: Default> Default for HashSet<T, S> {
	fn default() -> Self {
		Self {
			map: HashMap::default(),
		}
	}
}

impl<T: Clone, S: Clone> Clone for HashSet<T, S> {
	fn clone(&self) -> Self {
		Self { map: self.map.clone() }
	}
}

impl<T: fmt::Debug, S> fmt::Debug for HashSet<T, S> {
	fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
		f.debug_set().entries(self.iter()).finish()
	}
}

impl<T: Eq + Hash, S: BuildHasher> PartialEq for HashSet<T, S> {
	fn eq(&self, other: &Self) -> bool {
		self.len() == other.len() && self.iter().all(|key| other.contains(key))
	}
}

impl<T: Eq + Hash, S: BuildHasher> Eq for HashSet<T, S> {}

impl<T: Eq + Hash, S: BuildHasher + Default> FromIterator<T> for HashSet<T, S> {
	fn from_iter<I: IntoIterator<Item = T>>(iter: I) -> Self {
		let mut set = Self::with_hasher(S::default());
		set.extend(iter);
		set
	}
}

impl<T: Eq + Hash, S: BuildHasher> Extend<T> for HashSet<T, S> {
	fn extend<I: IntoIterator<Item = T>>(&mut self, iter: I) {
		self.map.extend(iter.into_iter().map(|k| (k, ())));
	}
}

impl<'a, T: 'a + Eq + Hash + Copy, S: BuildHasher> Extend<&'a T> for HashSet<T, S> {
	fn extend<I: IntoIterator<Item = &'a T>>(&mut self, iter: I) {
		self.extend(iter.into_iter().copied());
	}
}

impl<T: Eq + Hash, const N: usize> From<[T; N]> for HashSet<T, RandomState> {
	fn from(items: [T; N]) -> Self {
		items.into_iter().collect()
	}
}

impl<'a, T, S> IntoIterator for &'a HashSet<T, S> {
	type Item = &'a T;
	type IntoIter = Iter<'a, T>;

	fn into_iter(self) -> Iter<'a, T> {
		self.iter()
	}
}

impl<T, S> IntoIterator for HashSet<T, S> {
	type Item = T;
	type IntoIter = IntoIter<T>;

	fn into_iter(self) -> IntoIter<T> {
		IntoIter {
			inner: self.map.into_keys(),
		}
	}
}

/// The items of a set, by reference, in arbitrary order.
pub struct Iter<'a, T> {
	inner: hash_map::Keys<'a, T, ()>,
}

/// The items of a set, by value, in arbitrary order.
pub struct IntoIter<T> {
	inner: hash_map::IntoKeys<T, ()>,
}

/// The items drained from a set, by value, in arbitrary order.
pub struct Drain<'a, T> {
	inner: hash_map::Drain<'a, T, ()>,
}

impl<'a, T> Iterator for Iter<'a, T> {
	type Item = &'a T;

	fn next(&mut self) -> Option<&'a T> {
		self.inner.next()
	}

	fn size_hint(&self) -> (usize, Option<usize>) {
		self.inner.size_hint()
	}
}

impl<T> Iterator for IntoIter<T> {
	type Item = T;

	fn next(&mut self) -> Option<T> {
		self.inner.next()
	}

	fn size_hint(&self) -> (usize, Option<usize>) {
		self.inner.size_hint()
	}
}

impl<T> Iterator for Drain<'_, T> {
	type Item = T;

	fn next(&mut self) -> Option<T> {
		self.inner.next().map(|(k, ())| k)
	}

	fn size_hint(&self) -> (usize, Option<usize>) {
		self.inner.size_hint()
	}
}

macro_rules! exact {
	($($name:ident<$($lt:lifetime,)? T>),*) => {$(
		impl<$($lt,)? T> ExactSizeIterator for $name<$($lt,)? T> {
			fn len(&self) -> usize {
				self.inner.len()
			}
		}

		impl<$($lt,)? T> FusedIterator for $name<$($lt,)? T> {}
	)*};
}

exact!(Iter<'a, T>, IntoIter<T>, Drain<'a, T>);

impl<T> Clone for Iter<'_, T> {
	fn clone(&self) -> Self {
		Self {
			inner: self.inner.clone(),
		}
	}
}

impl<T: fmt::Debug> fmt::Debug for Iter<'_, T> {
	fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
		f.debug_list().entries(self.clone()).finish()
	}
}

/// The items in one set but not another.
pub struct Difference<'a, T, S> {
	iter: Iter<'a, T>,
	other: &'a HashSet<T, S>,
}

/// The items in both of two sets.
pub struct Intersection<'a, T, S> {
	iter: Iter<'a, T>,
	other: &'a HashSet<T, S>,
}

/// The items in exactly one of two sets.
pub struct SymmetricDifference<'a, T, S> {
	iter: Chain<Difference<'a, T, S>, Difference<'a, T, S>>,
}

/// The items in either of two sets.
pub struct Union<'a, T, S> {
	iter: Chain<Iter<'a, T>, Difference<'a, T, S>>,
}

impl<'a, T: Eq + Hash, S: BuildHasher> Iterator for Difference<'a, T, S> {
	type Item = &'a T;

	fn next(&mut self) -> Option<&'a T> {
		self.iter.by_ref().find(|item| !self.other.contains(*item))
	}

	fn size_hint(&self) -> (usize, Option<usize>) {
		(0, self.iter.size_hint().1)
	}
}

impl<'a, T: Eq + Hash, S: BuildHasher> Iterator for Intersection<'a, T, S> {
	type Item = &'a T;

	fn next(&mut self) -> Option<&'a T> {
		self.iter.by_ref().find(|item| self.other.contains(*item))
	}

	fn size_hint(&self) -> (usize, Option<usize>) {
		(0, self.iter.size_hint().1)
	}
}

impl<'a, T: Eq + Hash, S: BuildHasher> Iterator for SymmetricDifference<'a, T, S> {
	type Item = &'a T;

	fn next(&mut self) -> Option<&'a T> {
		self.iter.next()
	}

	fn size_hint(&self) -> (usize, Option<usize>) {
		self.iter.size_hint()
	}
}

impl<'a, T: Eq + Hash, S: BuildHasher> Iterator for Union<'a, T, S> {
	type Item = &'a T;

	fn next(&mut self) -> Option<&'a T> {
		self.iter.next()
	}

	fn size_hint(&self) -> (usize, Option<usize>) {
		self.iter.size_hint()
	}
}

macro_rules! set_op {
	($($name:ident { $($field:ident),* }),*) => {$(
		impl<T, S> Clone for $name<'_, T, S> {
			fn clone(&self) -> Self {
				Self { $($field: Clone::clone(&self.$field)),* }
			}
		}

		impl<T: Eq + Hash, S: BuildHasher> FusedIterator for $name<'_, T, S> {}

		impl<T: fmt::Debug + Eq + Hash, S: BuildHasher> fmt::Debug for $name<'_, T, S> {
			fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
				f.debug_list().entries(self.clone()).finish()
			}
		}
	)*};
}

set_op!(
	Difference { iter, other },
	Intersection { iter, other },
	SymmetricDifference { iter },
	Union { iter }
);
