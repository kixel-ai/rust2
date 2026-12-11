//! A type-erased `BTreeSet`, with `std::collections::btree_set`'s names.

use std::borrow::Borrow;
use std::cmp::Ordering;
use std::fmt;
use std::hash::{Hash, Hasher};
use std::iter::FusedIterator;
use std::marker::PhantomData;
use std::ops::{Bound, RangeBounds};

use crate::raw::{Erased, with_cloners};

type Inner = std::collections::BTreeSet<Erased>;

/// An ordered set, as `std::collections::BTreeSet`, over one shared type-erased B-tree.
pub struct BTreeSet<T> {
	inner: Inner,
	marker: PhantomData<T>,
}

/// # Safety
///
/// `item` must be a key of a set of `T`, alive for `'a`.
unsafe fn item<T>(item: &Erased) -> &T {
	// SAFETY: the caller's key boxes a `T`.
	unsafe { &*item.ptr().cast::<T>() }
}

fn probe<T: Borrow<Q>, Q: ?Sized + Ord>(bound: &Bound<&Q>) -> Bound<Erased> {
	match bound {
		Bound::Included(q) => Bound::Included(Erased::probe::<T, Q>(q)),
		Bound::Excluded(q) => Bound::Excluded(Erased::probe::<T, Q>(q)),
		Bound::Unbounded => Bound::Unbounded,
	}
}

impl<T> BTreeSet<T> {
	/// An empty set.
	pub const fn new() -> Self {
		Self {
			inner: Inner::new(),
			marker: PhantomData,
		}
	}

	/// Remove every item.
	pub fn clear(&mut self) {
		self.inner.clear();
	}

	/// The number of items.
	pub fn len(&self) -> usize {
		self.inner.len()
	}

	/// Whether the set has no items.
	pub fn is_empty(&self) -> bool {
		self.inner.is_empty()
	}

	/// The items in order.
	pub fn iter(&self) -> Iter<'_, T> {
		Iter {
			inner: self.inner.iter(),
			marker: PhantomData,
		}
	}
}

impl<T: Ord> BTreeSet<T> {
	/// Whether the set holds `value`.
	pub fn contains<Q: ?Sized + Ord>(&self, value: &Q) -> bool
	where
		T: Borrow<Q>,
	{
		self.inner.contains(&Erased::probe::<T, Q>(&value))
	}

	/// The stored item equal to `value`.
	pub fn get<Q: ?Sized + Ord>(&self, value: &Q) -> Option<&T>
	where
		T: Borrow<Q>,
	{
		// SAFETY: this set's items are `T`s.
		self.inner
			.get(&Erased::probe::<T, Q>(&value))
			.map(|t| unsafe { item(t) })
	}

	/// Insert `value`, returning whether it was new. An existing equal item stays.
	pub fn insert(&mut self, value: T) -> bool {
		self.inner.insert(Erased::key(value))
	}

	/// Insert `value`, returning the equal item it replaced.
	pub fn replace(&mut self, value: T) -> Option<T> {
		// SAFETY: this set's items are `T`s.
		self.inner.replace(Erased::key(value)).map(|t| unsafe { t.into_key() })
	}

	/// Remove `value`, returning whether it was present.
	pub fn remove<Q: ?Sized + Ord>(&mut self, value: &Q) -> bool
	where
		T: Borrow<Q>,
	{
		self.inner.remove(&Erased::probe::<T, Q>(&value))
	}

	/// Remove and return the stored item equal to `value`.
	pub fn take<Q: ?Sized + Ord>(&mut self, value: &Q) -> Option<T>
	where
		T: Borrow<Q>,
	{
		// SAFETY: this set's items are `T`s.
		self.inner
			.take(&Erased::probe::<T, Q>(&value))
			.map(|t| unsafe { t.into_key() })
	}

	/// The first item.
	pub fn first(&self) -> Option<&T> {
		// SAFETY: this set's items are `T`s.
		self.inner.first().map(|t| unsafe { item(t) })
	}

	/// The last item.
	pub fn last(&self) -> Option<&T> {
		// SAFETY: this set's items are `T`s.
		self.inner.last().map(|t| unsafe { item(t) })
	}

	/// Remove and return the first item.
	pub fn pop_first(&mut self) -> Option<T> {
		// SAFETY: this set's items are `T`s.
		self.inner.pop_first().map(|t| unsafe { t.into_key() })
	}

	/// Remove and return the last item.
	pub fn pop_last(&mut self) -> Option<T> {
		// SAFETY: this set's items are `T`s.
		self.inner.pop_last().map(|t| unsafe { t.into_key() })
	}

	/// Keep the items `f` accepts, visiting them in order.
	pub fn retain<F: FnMut(&T) -> bool>(&mut self, mut f: F) {
		// SAFETY: this set's items are `T`s.
		let mut f = |t: &Erased| f(unsafe { item(t) });
		retain(&mut self.inner, &mut f);
	}

	/// Move every item of `other` into `self`.
	pub fn append(&mut self, other: &mut Self) {
		self.inner.append(&mut other.inner);
	}

	/// Split off the items from `value` on.
	pub fn split_off<Q: ?Sized + Ord>(&mut self, value: &Q) -> Self
	where
		T: Borrow<Q>,
	{
		Self {
			inner: self.inner.split_off(&Erased::probe::<T, Q>(&value)),
			marker: PhantomData,
		}
	}

	/// The items within `range`, in order.
	pub fn range<K: ?Sized + Ord, R: RangeBounds<K>>(&self, range: R) -> Range<'_, T>
	where
		T: Borrow<K>,
	{
		let (start, end) = (range.start_bound(), range.end_bound());
		let (start, end) = (probe::<T, K>(&start), probe::<T, K>(&end));
		Range {
			inner: self.inner.range((start.as_ref(), end.as_ref())),
			marker: PhantomData,
		}
	}

	/// The items in `self` but not `other`, in order.
	pub fn difference<'a>(&'a self, other: &'a Self) -> Difference<'a, T> {
		Difference {
			inner: self.inner.difference(&other.inner),
			marker: PhantomData,
		}
	}

	/// The items in exactly one of `self` and `other`, in order.
	pub fn symmetric_difference<'a>(&'a self, other: &'a Self) -> SymmetricDifference<'a, T> {
		SymmetricDifference {
			inner: self.inner.symmetric_difference(&other.inner),
			marker: PhantomData,
		}
	}

	/// The items in both `self` and `other`, in order.
	pub fn intersection<'a>(&'a self, other: &'a Self) -> Intersection<'a, T> {
		Intersection {
			inner: self.inner.intersection(&other.inner),
			marker: PhantomData,
		}
	}

	/// The items in either `self` or `other`, in order, once each.
	pub fn union<'a>(&'a self, other: &'a Self) -> Union<'a, T> {
		Union {
			inner: self.inner.union(&other.inner),
			marker: PhantomData,
		}
	}

	/// Whether `self` and `other` share no item.
	pub fn is_disjoint(&self, other: &Self) -> bool {
		self.inner.is_disjoint(&other.inner)
	}

	/// Whether every item of `self` is in `other`.
	pub fn is_subset(&self, other: &Self) -> bool {
		self.inner.is_subset(&other.inner)
	}

	/// Whether every item of `other` is in `self`.
	pub fn is_superset(&self, other: &Self) -> bool {
		self.inner.is_superset(&other.inner)
	}
}

fn retain(inner: &mut Inner, f: &mut dyn FnMut(&Erased) -> bool) {
	inner.retain(|t| f(t));
}

impl<T> Default for BTreeSet<T> {
	fn default() -> Self {
		Self::new()
	}
}

impl<T: Clone> Clone for BTreeSet<T> {
	fn clone(&self) -> Self {
		Self {
			inner: with_cloners::<T, (), _>(|| self.inner.clone()),
			marker: PhantomData,
		}
	}
}

impl<T: fmt::Debug> fmt::Debug for BTreeSet<T> {
	fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
		f.debug_set().entries(self.iter()).finish()
	}
}

impl<T: PartialEq> PartialEq for BTreeSet<T> {
	fn eq(&self, other: &Self) -> bool {
		self.len() == other.len() && self.iter().zip(other).all(|(a, b)| a == b)
	}
}

impl<T: Eq> Eq for BTreeSet<T> {}

impl<T: PartialOrd> PartialOrd for BTreeSet<T> {
	fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
		self.iter().partial_cmp(other.iter())
	}
}

impl<T: Ord> Ord for BTreeSet<T> {
	fn cmp(&self, other: &Self) -> Ordering {
		self.iter().cmp(other.iter())
	}
}

impl<T: Hash> Hash for BTreeSet<T> {
	fn hash<H: Hasher>(&self, state: &mut H) {
		// `std`'s set hashes as its map of unit values, whose hash writes nothing.
		state.write_usize(self.len());
		for item in self {
			item.hash(state);
		}
	}
}

impl<T: Ord> FromIterator<T> for BTreeSet<T> {
	fn from_iter<I: IntoIterator<Item = T>>(iter: I) -> Self {
		let items: Vec<Erased> = iter.into_iter().map(Erased::key).collect();
		Self {
			inner: from_items(items),
			marker: PhantomData,
		}
	}
}

/// `std`'s sort, dedup, and bulk build, over the erased items.
fn from_items(items: Vec<Erased>) -> Inner {
	items.into_iter().collect()
}

impl<T: Ord> Extend<T> for BTreeSet<T> {
	fn extend<I: IntoIterator<Item = T>>(&mut self, iter: I) {
		iter.into_iter().for_each(move |item| {
			self.insert(item);
		});
	}
}

impl<'a, T: 'a + Ord + Copy> Extend<&'a T> for BTreeSet<T> {
	fn extend<I: IntoIterator<Item = &'a T>>(&mut self, iter: I) {
		self.extend(iter.into_iter().copied());
	}
}

impl<T: Ord, const N: usize> From<[T; N]> for BTreeSet<T> {
	fn from(items: [T; N]) -> Self {
		items.into_iter().collect()
	}
}

impl<'a, T> IntoIterator for &'a BTreeSet<T> {
	type Item = &'a T;
	type IntoIter = Iter<'a, T>;

	fn into_iter(self) -> Iter<'a, T> {
		self.iter()
	}
}

impl<T> IntoIterator for BTreeSet<T> {
	type Item = T;
	type IntoIter = IntoIter<T>;

	fn into_iter(self) -> IntoIter<T> {
		IntoIter {
			inner: self.inner.into_iter(),
			marker: PhantomData,
		}
	}
}

/// The trait impls every iterator here shares.
macro_rules! iterator {
	($(#[$doc:meta])* $name:ident<$($lt:lifetime,)? T>, $inner:ty, $item:ty, |$x:ident| $map:expr, double: $double:tt, exact: $exact:tt, clone: $clone:tt) => {
		$(#[$doc])*
		pub struct $name<$($lt,)? T> {
			inner: $inner,
			marker: PhantomData<$item>,
		}

		impl<$($lt,)? T> Iterator for $name<$($lt,)? T> {
			type Item = $item;

			fn next(&mut self) -> Option<$item> {
				// SAFETY: the set's items are its `T`s.
				self.inner.next().map(|$x| unsafe { $map })
			}

			fn size_hint(&self) -> (usize, Option<usize>) {
				self.inner.size_hint()
			}
		}

		impl<$($lt,)? T> FusedIterator for $name<$($lt,)? T> {}

		iterator!(@double $double [$($lt,)? T] $name<$($lt,)? T>, $item, |$x| $map);
		iterator!(@exact $exact [$($lt,)? T] $name<$($lt,)? T>);
		iterator!(@clone $clone [$($lt,)? T] $name<$($lt,)? T>);
	};
	(@double true [$($gen:tt)*] $name:ty, $item:ty, |$x:ident| $map:expr) => {
		impl<$($gen)*> DoubleEndedIterator for $name {
			fn next_back(&mut self) -> Option<$item> {
				// SAFETY: the set's items are its `T`s.
				self.inner.next_back().map(|$x| unsafe { $map })
			}
		}
	};
	(@double false $($rest:tt)*) => {};
	(@exact true [$($gen:tt)*] $name:ty) => {
		impl<$($gen)*> ExactSizeIterator for $name {
			fn len(&self) -> usize {
				self.inner.len()
			}
		}
	};
	(@exact false $($rest:tt)*) => {};
	(@clone true [$($gen:tt)*] $name:ty) => {
		impl<$($gen)*> Clone for $name {
			fn clone(&self) -> Self {
				Self { inner: self.inner.clone(), marker: PhantomData }
			}
		}

		impl<$($gen)*> fmt::Debug for $name where T: fmt::Debug {
			fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
				f.debug_list().entries(self.clone()).finish()
			}
		}
	};
	(@clone false $($rest:tt)*) => {};
}

iterator!(
	/// The items of a set, by reference, in order.
	Iter<'a, T>, std::collections::btree_set::Iter<'a, Erased>, &'a T, |t| item(t),
	double: true, exact: true, clone: true
);
iterator!(
	/// The items of a set, by value, in order.
	IntoIter<T>, std::collections::btree_set::IntoIter<Erased>, T, |t| t.into_key(),
	double: true, exact: true, clone: false
);
iterator!(
	/// The items of a set within a range.
	Range<'a, T>, std::collections::btree_set::Range<'a, Erased>, &'a T, |t| item(t),
	double: true, exact: false, clone: true
);
iterator!(
	/// The items in one set but not another.
	Difference<'a, T>, std::collections::btree_set::Difference<'a, Erased>, &'a T, |t| item(t),
	double: false, exact: false, clone: true
);
iterator!(
	/// The items in exactly one of two sets.
	SymmetricDifference<'a, T>, std::collections::btree_set::SymmetricDifference<'a, Erased>, &'a T, |t| item(t),
	double: false, exact: false, clone: true
);
iterator!(
	/// The items in both of two sets.
	Intersection<'a, T>, std::collections::btree_set::Intersection<'a, Erased>, &'a T, |t| item(t),
	double: false, exact: false, clone: true
);
iterator!(
	/// The items in either of two sets.
	Union<'a, T>, std::collections::btree_set::Union<'a, Erased>, &'a T, |t| item(t),
	double: false, exact: false, clone: true
);
