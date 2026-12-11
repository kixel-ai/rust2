//! `serde` for the erased collections, in the same data model as `std`'s: a map as a map
//! and a set as a sequence, so either profile reads what the other wrote.

use std::fmt;
use std::hash::{BuildHasher, Hash};
use std::marker::PhantomData;

use serde::de::{Deserialize, Deserializer, MapAccess, SeqAccess, Visitor};
use serde::ser::{Serialize, Serializer};

use crate::erased::{BTreeMap, BTreeSet, HashMap, HashSet};

impl<K: Serialize, V: Serialize> Serialize for BTreeMap<K, V> {
	fn serialize<Z: Serializer>(&self, serializer: Z) -> Result<Z::Ok, Z::Error> {
		serializer.collect_map(self)
	}
}

impl<K: Serialize, V: Serialize, S> Serialize for HashMap<K, V, S> {
	fn serialize<Z: Serializer>(&self, serializer: Z) -> Result<Z::Ok, Z::Error> {
		serializer.collect_map(self)
	}
}

impl<T: Serialize> Serialize for BTreeSet<T> {
	fn serialize<Z: Serializer>(&self, serializer: Z) -> Result<Z::Ok, Z::Error> {
		serializer.collect_seq(self)
	}
}

impl<T: Serialize, S> Serialize for HashSet<T, S> {
	fn serialize<Z: Serializer>(&self, serializer: Z) -> Result<Z::Ok, Z::Error> {
		serializer.collect_seq(self)
	}
}

/// `serde`'s bound on a preallocation from a size hint, as it caps `std`'s maps'.
fn cautious<T>(hint: Option<usize>) -> usize {
	const MAX_PREALLOC_BYTES: usize = 1024 * 1024;
	let size = std::mem::size_of::<T>().max(1);
	hint.unwrap_or(0).min(MAX_PREALLOC_BYTES / size)
}

/// Fills a map from a `serde` map, a later duplicate key replacing the earlier's value.
struct MapVisitor<M>(PhantomData<M>);

/// Fills a set from a `serde` sequence.
struct SetVisitor<C>(PhantomData<C>);

impl<'de, K: Deserialize<'de> + Ord, V: Deserialize<'de>> Visitor<'de> for MapVisitor<BTreeMap<K, V>> {
	type Value = BTreeMap<K, V>;

	fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
		f.write_str("a map")
	}

	fn visit_map<A: MapAccess<'de>>(self, mut access: A) -> Result<Self::Value, A::Error> {
		let mut map = BTreeMap::new();
		while let Some((k, v)) = access.next_entry()? {
			map.insert(k, v);
		}
		Ok(map)
	}
}

impl<'de, K, V, S> Visitor<'de> for MapVisitor<HashMap<K, V, S>>
where
	K: Deserialize<'de> + Eq + Hash,
	V: Deserialize<'de>,
	S: BuildHasher + Default,
{
	type Value = HashMap<K, V, S>;

	fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
		f.write_str("a map")
	}

	fn visit_map<A: MapAccess<'de>>(self, mut access: A) -> Result<Self::Value, A::Error> {
		let mut map = HashMap::with_capacity_and_hasher(cautious::<(K, V)>(access.size_hint()), S::default());
		while let Some((k, v)) = access.next_entry()? {
			map.insert(k, v);
		}
		Ok(map)
	}
}

impl<'de, T: Deserialize<'de> + Ord> Visitor<'de> for SetVisitor<BTreeSet<T>> {
	type Value = BTreeSet<T>;

	fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
		f.write_str("a sequence")
	}

	fn visit_seq<A: SeqAccess<'de>>(self, mut access: A) -> Result<Self::Value, A::Error> {
		let mut set = BTreeSet::new();
		while let Some(item) = access.next_element()? {
			set.insert(item);
		}
		Ok(set)
	}
}

impl<'de, T, S> Visitor<'de> for SetVisitor<HashSet<T, S>>
where
	T: Deserialize<'de> + Eq + Hash,
	S: BuildHasher + Default,
{
	type Value = HashSet<T, S>;

	fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
		f.write_str("a sequence")
	}

	fn visit_seq<A: SeqAccess<'de>>(self, mut access: A) -> Result<Self::Value, A::Error> {
		let mut set = HashSet::with_capacity_and_hasher(cautious::<T>(access.size_hint()), S::default());
		while let Some(item) = access.next_element()? {
			set.insert(item);
		}
		Ok(set)
	}
}

impl<'de, K: Deserialize<'de> + Ord, V: Deserialize<'de>> Deserialize<'de> for BTreeMap<K, V> {
	fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
		deserializer.deserialize_map(MapVisitor::<Self>(PhantomData))
	}
}

impl<'de, K, V, S> Deserialize<'de> for HashMap<K, V, S>
where
	K: Deserialize<'de> + Eq + Hash,
	V: Deserialize<'de>,
	S: BuildHasher + Default,
{
	fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
		deserializer.deserialize_map(MapVisitor::<Self>(PhantomData))
	}
}

impl<'de, T: Deserialize<'de> + Ord> Deserialize<'de> for BTreeSet<T> {
	fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
		deserializer.deserialize_seq(SetVisitor::<Self>(PhantomData))
	}
}

impl<'de, T, S> Deserialize<'de> for HashSet<T, S>
where
	T: Deserialize<'de> + Eq + Hash,
	S: BuildHasher + Default,
{
	fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
		deserializer.deserialize_seq(SetVisitor::<Self>(PhantomData))
	}
}
