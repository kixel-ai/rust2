use std::cell::Cell;
use std::collections::{BTreeMap, HashMap};
use std::hash::{DefaultHasher, Hash, Hasher};
use std::num::NonZeroU32;

#[test]
fn moved_box() {
	let b = Box::new(String::from("test"));
	let s = *b;
	assert_eq!(s, "test");
}

#[test]
fn ordinary_unwrap() {
	#[derive(Debug)]
	struct Error(char);
	fn parse(ok: bool) -> Result<u8, Error> {
		if ok { Ok(42) } else { Err(Error('x')) }
	}
	assert_eq!(parse(true).unwrap(), 42);
	let Err(e) = parse(false) else { panic!() };
	assert!(e.0 == 'x');
}

#[test]
fn key_refs() {
	let mut a = BTreeMap::new();
	a.insert(&1u32, 2);
	assert_eq!(a[&&1], 2);
	let mut b = HashMap::new();
	b.insert(&1u32, 2);
	assert_eq!(b[&&1], 2);
}

#[test]
fn nonzero() {
	let a = NonZeroU32::new(1).unwrap();
	let b = NonZeroU32::MIN;
	assert_eq!(a, b);
	assert_eq!(a.cmp(&b), std::cmp::Ordering::Equal);
	assert!(a < NonZeroU32::new(2).unwrap());
	let mut h = DefaultHasher::new();
	let mut g = DefaultHasher::new();
	a.hash(&mut h);
	b.hash(&mut g);
	assert_eq!(h.finish(), g.finish());
	let mut m = HashMap::new();
	m.insert(a, 42);
	assert_eq!(m[&b], 42);
}

struct Count<'a>(&'a Cell<u32>);
impl Drop for Count<'_> {
	fn drop(&mut self) {
		self.0.set(self.0.get() + 1);
	}
}
fn clear(items: &mut Vec<Count<'_>>) {
	items.clear()
}
fn run(f: fn(&mut Vec<Count<'_>>), count: &Cell<u32>) {
	let mut v = vec![Count(count)];
	f(&mut v);
	assert_eq!(count.get(), 1);
}
#[test]
fn borrowed_clear() {
	let count = Cell::new(0);
	run(clear, &count);
}

#[test]
fn dedup() {
	#[derive(Eq)]
	struct Key(u8, u8);
	impl PartialEq for Key {
		fn eq(&self, other: &Self) -> bool {
			self.0 == other.0
		}
	}
	impl Ord for Key {
		fn cmp(&self, other: &Self) -> std::cmp::Ordering {
			self.0.cmp(&other.0)
		}
	}
	impl PartialOrd for Key {
		fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
			Some(self.cmp(other))
		}
	}
	let mut heap = std::collections::BinaryHeap::new();
	for id in 0..3 {
		heap.push(Key(1, id));
	}
	for id in 0..3 {
		assert_eq!(heap.pop().unwrap().1, id);
	}
	let set = std::collections::BTreeSet::from([Key(1, 0), Key(1, 1)]);
	assert_eq!(set.iter().next().unwrap().1, 1);
}

#[test]
fn forwarded_next() {
	let mut map = BTreeMap::new();
	map.insert(1, 2);
	let mut it = map.iter();
	let mut sum = 0;
	for (k, v) in &mut it {
		sum += *k + *v;
	}
	assert_eq!(sum, 3);
}

#[test]
fn collect_override() {
	struct Custom;
	impl Iterator for Custom {
		type Item = (u8, u8);
		fn next(&mut self) -> Option<Self::Item> {
			None
		}
		fn collect<B: FromIterator<Self::Item>>(self) -> B {
			[(1, 2), (1, 3)].into_iter().collect()
		}
	}
	let v: Vec<_> = Custom.collect();
	assert_eq!(v.len(), 2);
	let m: BTreeMap<_, _> = Custom.collect();
	assert_eq!(m[&1], 3);
}

#[test]
fn collect_hint() {
	struct Count<'a>(u8, &'a Cell<u8>);
	impl Iterator for Count<'_> {
		type Item = u8;
		fn next(&mut self) -> Option<u8> {
			self.0 += 1;
			(self.0 <= 10).then_some(self.0)
		}
		fn size_hint(&self) -> (usize, Option<usize>) {
			self.1.set(self.1.get() + self.0);
			(0, None)
		}
	}
	let calls = Cell::new(0);
	let v: Vec<_> = Count(0, &calls).collect();
	assert_eq!(v.len(), 10);
	assert_eq!(calls.get(), 10);
}
