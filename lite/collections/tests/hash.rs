//! Differential tests: the erased `HashMap` and `HashSet` against `std`'s, over random
//! operation sequences, comparing every result and the entries left, in sorted order since
//! a hash map's iteration order is its hasher's, and that each key and value drops once.

mod support;

use std::collections::HashSet as Tags;
use std::hash::BuildHasherDefault;

use support::{Event, K, Q, Rng, SEEDS, STEPS, V, arm, arm_sparing_drops, catch, live, reset, take_log};

type Trace = Vec<String>;

/// A seeded hasher, so `S` other than `RandomState` is exercised.
type Fixed = BuildHasherDefault<std::hash::DefaultHasher>;

fn sorted<T: Ord>(mut items: Vec<T>) -> Vec<T> {
	items.sort();
	items
}

macro_rules! map_ops {
	($name:ident, $Map:ident, $($entry:ident)::+) => {
		fn $name(seed: u64, fuse: Option<usize>, spare_drops: bool) -> Trace {
			type Map = $Map<K, V, Fixed>;
			let mut rng = Rng::new(seed);
			let mut map = Map::default();
			let mut trace = Trace::new();
			reset();
			let live_before = live();
			if spare_drops {
				arm_sparing_drops(fuse);
			} else {
				arm(fuse);
			}
			for step in 0..STEPS {
				let a = rng.id();
				let b = rng.id();
				let n = step as u32;
				let op = rng.below(20);
				let out = catch(|| match op {
					0..=2 => format!("{:?}", map.insert(K::new(a), V::new(n))),
					3 => format!("{:?}", map.remove(&Q(a))),
					4 => format!("{:?} {:?}", map.get(&Q(a)), map.get_key_value(&Q(b)).map(|(k, v)| (k.tag, v.0))),
					5 => {
						let v = map.entry(K::new(a)).or_insert_with(|| V::new(n));
						v.0 += 1000;
						format!("{v:?}")
					}
					6 => match map.entry(K::new(a)) {
						$($entry)::+::Occupied(mut o) => {
							let tag = o.key().tag;
							format!("occupied {tag} {:?}", o.insert(V::new(n)))
						}
						$($entry)::+::Vacant(v) => format!("vacant {:?}", v.into_key().tag),
					},
					7 => format!("{:?}", map.entry(K::new(a)).and_modify(|v| v.0 += 1).or_default()),
					8 => {
						map.retain(|k, v| {
							v.0 += 1;
							k.id() % 3 != a % 3
						});
						String::new()
					}
					9 => {
						let clone = map.clone();
						format!("{} {}", clone == map, clone.len())
					}
					10 => {
						map.extend([(K::new(a), V::new(n)), (K::new(b), V::new(n + 1)), (K::new(a), V::new(n + 2))]);
						String::new()
					}
					11 => {
						map = (0..a % 9).map(|i| (K::new((a + i * 7) % 24), V::new(n + u32::from(i)))).collect();
						String::new()
					}
					12 => {
						let all = sorted(std::mem::take(&mut map).into_iter().map(|(k, v)| (k.tag, v.0)).collect());
						format!("{all:?}")
					}
					13 => {
						let all = sorted(map.drain().map(|(k, v)| (k.tag, v.0)).collect());
						format!("{all:?}")
					}
					14 => {
						for (_, v) in map.iter_mut() {
							v.0 += 7;
						}
						for v in map.values_mut() {
							v.0 += 1;
						}
						String::new()
					}
					15 => {
						let keys = sorted(map.keys().map(|k| k.tag).collect());
						let values = sorted(map.values().map(|v| v.0).collect());
						format!("{keys:?} {values:?} {}", map.contains_key(&Q(a)))
					}
					16 => format!("{:?}", map.remove_entry(&Q(a))),
					17 => {
						map.reserve(usize::from(a));
						map.shrink_to_fit();
						format!("{}", map.len())
					}
					18 => {
						let mut drain = map.drain();
						let some = drain.next().is_some();
						drop(drain);
						format!("{some} {}", map.is_empty())
					}
					_ => format!("{:?}", map.get_mut(&Q(a)).map(|v| { v.0 += 5; v.0 })),
				});
				let log = take_log();
				trace.push(format!("{op} {out:?}"));
				drops(&log);
			}
			arm(None);
			let entries = sorted(map.iter().map(|(k, v)| (k.id(), k.tag, v.0)).collect());
			trace.push(format!("{entries:?}"));
			drop(map);
			drops(&take_log());
			trace.push(format!("{}", live() - live_before));
			trace
		}
	};
}

/// Each key tag drops at most once in a step: a second drop would be a double free.
fn drops(log: &[Event]) {
	let mut seen = Tags::new();
	for event in log {
		if let Event::DropKey(_, tag) = event {
			assert!(seen.insert(*tag), "key {tag} dropped twice: {log:?}");
		}
	}
}

use rust2_collections::erased::HashMap as ErasedMap;
use std::collections::HashMap as StdMap;

map_ops!(std_map, StdMap, std::collections::hash_map::Entry);
map_ops!(erased_map, ErasedMap, rust2_collections::erased::hash_map::Entry);

#[test]
fn map_matches_std() {
	for seed in 0..SEEDS {
		let expected = std_map(seed, None, true);
		assert_eq!(erased_map(seed, None, true), expected, "seed {seed}");
	}
}

/// A panic in any comparison, hash, or clone leaves a map that drops every key and value
/// once: `std`'s calls them in another order, so the two can't be lined up. (A panicking
/// drop can leak, in `std`'s maps too; `drops` checks no key drops twice regardless.)
#[test]
fn map_survives_panics() {
	let seeds = if cfg!(miri) { 1 } else { 8 };
	for seed in 0..seeds {
		let stride = if cfg!(miri) { 40 } else { 1 };
		for fuse in (0..400).step_by(stride) {
			let trace = erased_map(seed, Some(fuse), true);
			assert_eq!(
				trace.last().map(String::as_str),
				Some("0"),
				"seed {seed}, fuse {fuse}: leaked"
			);
		}
	}
}

/// A panicking drop anywhere leaves a map that drops no key twice, which `drops` asserts
/// each step, and that Miri checks for any use after free.
#[test]
fn map_survives_drop_panics() {
	let seeds = if cfg!(miri) { 1 } else { 8 };
	for seed in 0..seeds {
		let stride = if cfg!(miri) { 40 } else { 1 };
		for fuse in (0..400).step_by(stride) {
			erased_map(seed, Some(fuse), false);
		}
	}
}

macro_rules! set_ops {
	($name:ident, $Set:ident) => {
		fn $name(seed: u64, fuse: Option<usize>) -> Trace {
			type Set = $Set<K>;
			let mut rng = Rng::new(seed);
			let mut set = Set::new();
			let mut other = Set::new();
			let mut trace = Trace::new();
			reset();
			let live_before = live();
			arm(fuse);
			for _ in 0..STEPS {
				let a = rng.id();
				let b = rng.id();
				let op = rng.below(13);
				let out = catch(|| match op {
					0..=1 => format!("{}", set.insert(K::new(a))),
					2 => format!("{}", other.insert(K::new(a))),
					3 => format!("{:?}", set.replace(K::new(a))),
					4 => format!("{}", set.remove(&Q(a))),
					5 => format!("{:?}", set.take(&Q(a))),
					6 => format!("{} {:?}", set.contains(&Q(a)), set.get(&Q(b)).map(|k| k.tag)),
					7 => {
						set.retain(|k| k.id() % 4 != a % 4);
						String::new()
					}
					8 => {
						let union = sorted(set.union(&other).map(|k| k.tag).collect());
						let inter = sorted(set.intersection(&other).map(|k| k.tag).collect());
						let diff = sorted(set.difference(&other).map(|k| k.tag).collect());
						let sym = sorted(set.symmetric_difference(&other).map(|k| k.tag).collect());
						format!("{union:?} {inter:?} {diff:?} {sym:?}")
					}
					9 => format!(
						"{} {} {}",
						set.is_subset(&other),
						set.is_superset(&other),
						set.is_disjoint(&other)
					),
					10 => {
						let clone = set.clone();
						format!("{} {}", clone == set, clone == other)
					}
					11 => {
						set = (0..a % 9).map(|i| K::new((a + i * 5) % 24)).collect();
						String::new()
					}
					_ => format!("{:?}", sorted(other.drain().map(|k| k.tag).collect())),
				});
				take_log();
				trace.push(format!("{op} {out:?}"));
			}
			arm(None);
			let items = sorted(set.iter().chain(&other).map(|k| (k.id(), k.tag)).collect());
			trace.push(format!("{items:?}"));
			drop((set, other));
			take_log();
			trace.push(format!("{}", live() - live_before));
			trace
		}
	};
}

use rust2_collections::erased::HashSet as ErasedSet;
use std::collections::HashSet as StdSet;

set_ops!(std_set, StdSet);
set_ops!(erased_set, ErasedSet);

#[test]
fn set_matches_std() {
	for seed in 0..SEEDS {
		let expected = std_set(seed, None);
		assert_eq!(erased_set(seed, None), expected, "seed {seed}");
	}
}
