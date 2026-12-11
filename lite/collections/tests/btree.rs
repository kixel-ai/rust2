//! Differential tests: the erased `BTreeMap` and `BTreeSet` against `std`'s, over random
//! operation sequences, comparing every result, every comparison, clone, and drop each
//! operation makes (in order), and the state after a panic injected at each such call.

mod support;

use std::ops::Bound;

use support::{K, Q, Rng, SEEDS, STEPS, V, arm, catch, live, reset, take_log};

/// One step's result and the calls it made, as text both collections must match.
type Trace = Vec<String>;

macro_rules! map_ops {
	($name:ident, $Map:ident, $($entry:ident)::+) => {
		fn $name(seed: u64, fuse: Option<usize>) -> Trace {
			type Map = $Map<K, V>;
			let mut rng = Rng::new(seed);
			let mut map = Map::new();
			let mut trace = Trace::new();
			reset();
			let live_before = live();
			arm(fuse);
			for step in 0..STEPS {
				let a = rng.id();
				let b = rng.id();
				let n = step as u32;
				let op = rng.below(24);
				let out = catch(|| match op {
					0..=2 => format!("{:?}", map.insert(K::new(a), V::new(n))),
					3 => format!("{:?}", map.remove(&Q(a))),
					4 => format!("{:?}", map.get(&Q(a))),
					5 => format!("{:?}", map.get_key_value(&Q(a)).map(|(k, v)| (k.tag, v.0))),
					6 => {
						let v = map.entry(K::new(a)).or_insert_with(|| V::new(n));
						v.0 += 1000;
						format!("{v:?}")
					}
					7 => match map.entry(K::new(a)) {
						$($entry)::+::Occupied(mut o) => {
							let tag = o.key().tag;
							format!("occupied {tag} {:?}", o.insert(V::new(n)))
						}
						$($entry)::+::Vacant(v) => format!("vacant {:?}", v.into_key().tag),
					},
					8 => format!("{:?}", map.entry(K::new(a)).and_modify(|v| v.0 += 1).or_default()),
					9 => {
						let keys: Vec<_> = map.range(Q(a)..=Q(b)).map(|(k, v)| (k.id(), k.tag, v.0)).collect();
						format!("{keys:?}")
					}
					10 => {
						let keys: Vec<_> = map
							.range((Bound::Excluded(Q(a)), Bound::Excluded(Q(b))))
							.rev()
							.map(|(k, _)| k.tag)
							.collect();
						format!("{keys:?}")
					}
					11 => format!("{:?}", map.pop_first()),
					12 => format!("{:?}", map.pop_last()),
					13 => {
						map.retain(|k, v| {
							v.0 += 1;
							k.id() % 3 != a % 3
						});
						String::new()
					}
					14 => {
						let clone = map.clone();
						let same = clone == map;
						let ord = clone.cmp(&map);
						format!("{same} {ord:?} {:?}", clone.len())
					}
					15 => {
						let mut tail = map.split_off(&Q(a));
						let len = tail.len();
						map.append(&mut tail);
						format!("{len} {}", tail.len())
					}
					16 => {
						map.extend([(K::new(a), V::new(n)), (K::new(b), V::new(n + 1)), (K::new(a), V::new(n + 2))]);
						String::new()
					}
					17 => {
						map = (0..rng_len(a)).map(|i| (K::new((a + i * 7) % 24), V::new(n + u32::from(i)))).collect();
						String::new()
					}
					18 => {
						let mut iter = std::mem::take(&mut map).into_iter();
						let first: Vec<_> = iter.by_ref().take(usize::from(a % 4)).map(|(k, v)| (k.tag, v.0)).collect();
						let last = iter.next_back().map(|(k, _)| k.tag);
						drop(iter);
						format!("{first:?} {last:?}")
					}
					19 => {
						for (_, v) in map.iter_mut().rev().take(usize::from(a % 5)) {
							v.0 += 7;
						}
						for v in map.values_mut() {
							v.0 += 1;
						}
						String::new()
					}
					20 => format!("{:?}", map.first_entry().map(|o| o.remove_entry())),
					21 => format!("{:?}", map.last_entry().map(|mut o| { *o.get_mut() = V::new(n); o.key().tag })),
					22 => {
						let keys: Vec<_> = map.keys().map(|k| k.tag).collect();
						let values: Vec<_> = map.values().rev().map(|v| v.0).collect();
						format!("{keys:?} {values:?} {:?} {:?}", map.first_key_value(), map.last_key_value())
					}
					_ => {
						for (_, v) in map.range_mut(Q(a.min(b))..Q(a.max(b))) {
							v.0 += 3;
						}
						format!("{} {}", map.contains_key(&Q(a)), map.len())
					}
				});
				trace.push(format!("{op} {out:?} {:?}", take_log()));
			}
			arm(None);
			let entries: Vec<_> = map.iter().map(|(k, v)| (k.id(), k.tag, v.0)).collect();
			trace.push(format!("{entries:?}"));
			drop(map);
			trace.push(format!("{:?} {}", take_log(), live() - live_before));
			trace
		}
	};
}

fn rng_len(a: u8) -> u8 {
	a % 9
}

use rust2_collections::erased::BTreeMap as ErasedMap;
use std::collections::BTreeMap as StdMap;

map_ops!(std_map, StdMap, std::collections::btree_map::Entry);
map_ops!(erased_map, ErasedMap, rust2_collections::erased::btree_map::Entry);

/// Assert two traces match, naming the first step that differs.
fn same(erased: Trace, expected: Trace, context: &str) {
	if let Some(i) = (0..erased.len().max(expected.len())).find(|&i| erased.get(i) != expected.get(i)) {
		panic!(
			"{context}, step {i}:\nerased: {:?}\nstd:    {:?}",
			erased.get(i),
			expected.get(i)
		);
	}
}

/// The number of events a sequence logs, so each can be a panic point.
fn events(trace: &Trace) -> usize {
	trace
		.iter()
		.map(|line| line.matches("Cmp(").count() + line.matches("Clone").count() + line.matches("Drop").count())
		.sum()
}

#[test]
fn map_matches_std() {
	for seed in 0..SEEDS {
		let expected = std_map(seed, None);
		same(erased_map(seed, None), expected, &format!("seed {seed}"));
	}
}

#[test]
fn map_matches_std_after_panics() {
	let seeds = if cfg!(miri) { 1 } else { 12 };
	for seed in 0..seeds {
		let total = events(&std_map(seed, None));
		let stride = if cfg!(miri) { total / 6 } else { 1 }.max(1);
		for fuse in (0..total).step_by(stride) {
			let expected = std_map(seed, Some(fuse));
			same(
				erased_map(seed, Some(fuse)),
				expected,
				&format!("seed {seed}, fuse {fuse}"),
			);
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
				let op = rng.below(17);
				let out = catch(|| match op {
					0..=1 => format!("{}", set.insert(K::new(a))),
					2 => format!("{}", other.insert(K::new(a))),
					3 => format!("{:?}", set.replace(K::new(a))),
					4 => format!("{}", set.remove(&Q(a))),
					5 => format!("{:?}", set.take(&Q(a))),
					6 => format!("{} {:?}", set.contains(&Q(a)), set.get(&Q(b)).map(|k| k.tag)),
					7 => format!("{:?} {:?}", set.first(), set.last()),
					8 => format!("{:?} {:?}", set.pop_first(), other.pop_last()),
					9 => {
						set.retain(|k| k.id() % 4 != a % 4);
						String::new()
					}
					10 => {
						let range: Vec<_> = set.range(Q(a)..=Q(b)).rev().map(|k| k.tag).collect();
						format!("{range:?}")
					}
					11 => {
						let union: Vec<_> = set.union(&other).map(|k| k.tag).collect();
						let inter: Vec<_> = set.intersection(&other).map(|k| k.tag).collect();
						let diff: Vec<_> = set.difference(&other).map(|k| k.tag).collect();
						let sym: Vec<_> = set.symmetric_difference(&other).map(|k| k.tag).collect();
						format!("{union:?} {inter:?} {diff:?} {sym:?}")
					}
					12 => format!(
						"{} {} {}",
						set.is_subset(&other),
						set.is_superset(&other),
						set.is_disjoint(&other)
					),
					13 => {
						let clone = set.clone();
						format!("{} {:?}", clone == set, clone.partial_cmp(&other))
					}
					14 => {
						let mut tail = set.split_off(&Q(a));
						other.append(&mut tail);
						String::new()
					}
					15 => {
						set = (0..a % 9).map(|i| K::new((a + i * 5) % 24)).collect();
						String::new()
					}
					_ => {
						let mut iter = std::mem::take(&mut other).into_iter();
						let first: Vec<_> = iter.by_ref().take(usize::from(a % 3)).map(|k| k.tag).collect();
						format!("{first:?} {}", iter.len())
					}
				});
				trace.push(format!("{op} {out:?} {:?}", take_log()));
			}
			arm(None);
			let items: Vec<_> = set.iter().chain(&other).map(|k| (k.id(), k.tag)).collect();
			trace.push(format!("{items:?}"));
			drop((set, other));
			trace.push(format!("{:?} {}", take_log(), live() - live_before));
			trace
		}
	};
}

use rust2_collections::erased::BTreeSet as ErasedSet;
use std::collections::BTreeSet as StdSet;

set_ops!(std_set, StdSet);
set_ops!(erased_set, ErasedSet);

#[test]
fn set_matches_std() {
	for seed in 0..SEEDS {
		let expected = std_set(seed, None);
		same(erased_set(seed, None), expected, &format!("seed {seed}"));
	}
}

#[test]
fn set_matches_std_after_panics() {
	let seeds = if cfg!(miri) { 1 } else { 12 };
	for seed in 0..seeds {
		let total = events(&std_set(seed, None));
		let stride = if cfg!(miri) { total / 6 } else { 1 }.max(1);
		for fuse in (0..total).step_by(stride) {
			let expected = std_set(seed, Some(fuse));
			same(
				erased_set(seed, Some(fuse)),
				expected,
				&format!("seed {seed}, fuse {fuse}"),
			);
		}
	}
}
