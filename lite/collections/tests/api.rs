//! The root's types, which are `std`'s under `--release` and the erased ones otherwise, used
//! as a consumer would: this file compiles against both, so an erased signature that
//! drifts from `std`'s fails one profile's build. The `erased` module's own types are
//! checked here in either profile for what Miri should see: zero-sized and over-aligned
//! types, borrowed keys, and the auto traits and variance `std`'s have.

use std::collections::hash_map::RandomState;
use std::ops::Bound;
use std::panic::{RefUnwindSafe, UnwindSafe};

use rust2_collections::{BTreeMap, BTreeSet, HashMap, HashSet, btree_map, erased, hash_map};

/// `const` and bound-free, as `std`'s.
static EMPTY: BTreeMap<String, Vec<u8>> = BTreeMap::new();
static EMPTY_SET: BTreeSet<Unordered> = BTreeSet::new();

/// A type with no `Ord`, `Hash`, or `Eq`.
struct Unordered;
const EMPTY_HASH: HashMap<String, u8, std::hash::BuildHasherDefault<std::hash::DefaultHasher>> =
	HashMap::with_hasher(std::hash::BuildHasherDefault::new());

#[test]
fn constructors_are_const_and_bound_free() {
	assert!(EMPTY.is_empty());
	assert!(EMPTY_SET.is_empty());
	assert!(EMPTY_HASH.is_empty());
	// No `Ord` or `Hash`, as `std`'s `new` and `default` ask none.
	let map: BTreeMap<Unordered, ()> = BTreeMap::default();
	let hash: HashMap<Unordered, ()> = HashMap::new();
	assert_eq!((map.len(), hash.len()), (0, 0));
}

#[test]
fn borrowed_lookups() {
	let mut names: BTreeMap<String, u32> = BTreeMap::new();
	names.insert("b".into(), 2);
	names.insert("a".into(), 1);
	names.insert("c".into(), 3);
	assert_eq!(names.get("a"), Some(&1));
	assert_eq!(names["c"], 3);
	let range: Vec<_> = names
		.range::<str, _>((Bound::Included("b"), Bound::Unbounded))
		.map(|(k, v)| (k.as_str(), *v))
		.collect();
	assert_eq!(range, [("b", 2), ("c", 3)]);
	if let btree_map::Entry::Occupied(mut entry) = names.entry("b".into()) {
		*entry.get_mut() += 10;
	}
	assert_eq!(names.remove("b"), Some(12));

	let mut hashed: HashMap<String, Vec<&str>> = HashMap::new();
	hashed.entry("x".into()).or_default().push("one");
	hashed.entry("x".into()).or_default().push("two");
	assert_eq!(hashed["x"], ["one", "two"]);
	assert!(hashed.contains_key("x"));
	assert!(matches!(hashed.entry("y".into()), hash_map::Entry::Vacant(_)));

	let set: HashSet<String> = ["p".to_string(), "q".to_string()].into_iter().collect();
	assert!(set.contains("p"));
	let ordered: BTreeSet<String> = set.iter().cloned().collect();
	assert_eq!(ordered.first().map(String::as_str), Some("p"));
}

#[test]
fn non_static_borrows() {
	let words = ["delta".to_string(), "alpha".to_string(), "charlie".to_string()];
	let mut by_len: BTreeMap<usize, BTreeSet<&str>> = BTreeMap::new();
	for word in &words {
		by_len.entry(word.len()).or_default().insert(word.as_str());
	}
	assert_eq!(by_len[&5].iter().copied().collect::<Vec<_>>(), ["alpha", "delta"]);
	let index: HashMap<&str, &String> = words.iter().map(|w| (w.as_str(), w)).collect();
	assert_eq!(index["charlie"], &words[2]);
}

#[test]
#[should_panic(expected = "no entry found for key")]
fn index_panics_as_std() {
	let map: BTreeMap<u8, u8> = BTreeMap::new();
	let _ = map[&0];
}

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Default)]
#[repr(align(256))]
struct Aligned(u64);

#[test]
fn zero_sized_and_over_aligned() {
	let mut units: erased::BTreeMap<(), ()> = erased::BTreeMap::new();
	assert_eq!(units.insert((), ()), None);
	assert_eq!(units.insert((), ()), Some(()));
	assert_eq!(units.clone().len(), 1);
	let mut hashed: erased::HashMap<(), [u8; 0]> = erased::HashMap::new();
	hashed.insert((), []);
	assert_eq!(hashed.clone().into_iter().count(), 1);

	let mut aligned: erased::BTreeMap<Aligned, Aligned> = (0..40).map(|i| (Aligned(i), Aligned(i * 2))).collect();
	for (k, v) in aligned.iter_mut() {
		assert_eq!(std::ptr::from_ref(k).addr() % 256, 0);
		assert_eq!(std::ptr::from_mut(v).addr() % 256, 0);
		v.0 += 1;
	}
	assert_eq!(aligned.get(&Aligned(3)), Some(&Aligned(7)));
	let mut set: erased::HashSet<Aligned> = (0..40).map(Aligned).collect();
	set.retain(|a| a.0 % 2 == 0);
	assert_eq!(set.len(), 20);
	assert_eq!(set.replace(Aligned(4)), Some(Aligned(4)));
}

#[test]
fn clones_nest() {
	// A key whose `clone` clones another erased map, under the outer clone's cloners.
	let inner: erased::BTreeSet<String> = ["x".to_string()].into();
	let mut outer: erased::BTreeMap<erased::BTreeSet<String>, erased::HashMap<u8, String>> = erased::BTreeMap::new();
	outer.insert(inner.clone(), [(1, "one".to_string())].into());
	let copy = outer.clone();
	assert_eq!(copy, outer);
	assert_eq!(copy[&inner][&1], "one");
}

fn send_sync<T: Send + Sync>() {}
fn unwind_safe<T: UnwindSafe + RefUnwindSafe>() {}

#[test]
fn auto_traits_match_std() {
	send_sync::<erased::BTreeMap<String, Vec<u8>>>();
	send_sync::<erased::BTreeSet<String>>();
	send_sync::<erased::HashMap<String, u8, RandomState>>();
	send_sync::<erased::HashSet<String>>();
	send_sync::<erased::btree_map::Iter<'static, String, u8>>();
	send_sync::<erased::btree_map::IntoIter<String, u8>>();
	send_sync::<erased::hash_map::IntoIter<String, u8>>();
	unwind_safe::<erased::BTreeMap<String, u8>>();
	unwind_safe::<erased::HashMap<String, u8>>();
}

/// `std`'s maps are covariant in their keys and values.
#[test]
fn covariant() {
	fn shorten_map<'a>(map: erased::BTreeMap<&'static str, &'static str>) -> erased::BTreeMap<&'a str, &'a str> {
		map
	}
	fn shorten_hash<'a>(map: erased::HashMap<&'static str, &'static str>) -> erased::HashMap<&'a str, &'a str> {
		map
	}
	fn shorten_iter<'a, 'b>(
		iter: erased::btree_map::Iter<'b, &'static str, &'static str>,
	) -> erased::btree_map::Iter<'b, &'a str, &'a str> {
		iter
	}
	let map = shorten_map([("k", "v")].into());
	assert_eq!(shorten_iter(map.iter()).count(), 1);
	assert_eq!(shorten_hash([("k", "v")].into()).len(), 1);
}

#[cfg(feature = "serde")]
#[test]
fn serde_matches_std() {
	let std_map: std::collections::BTreeMap<String, Vec<u8>> = [("a".into(), vec![1]), ("b".into(), vec![])].into();
	let json = serde_json::to_string(&std_map).unwrap();
	let ours: erased::BTreeMap<String, Vec<u8>> = serde_json::from_str(&json).unwrap();
	assert_eq!(serde_json::to_string(&ours).unwrap(), json);

	let set: erased::BTreeSet<u8> = serde_json::from_str("[3,1,2,1]").unwrap();
	assert_eq!(serde_json::to_string(&set).unwrap(), "[1,2,3]");
	let hash: erased::HashMap<String, u8> = serde_json::from_str(r#"{"x":1,"x":2}"#).unwrap();
	assert_eq!(hash["x"], 2);
	let hash_set: erased::HashSet<u8> = serde_json::from_str("[1,1]").unwrap();
	assert_eq!(serde_json::to_string(&hash_set).unwrap(), "[1]");
	// The root's types, whichever they are, read and write the same JSON.
	let root: BTreeMap<String, Vec<u8>> = serde_json::from_str(&json).unwrap();
	assert_eq!(root.len(), 2);
}
