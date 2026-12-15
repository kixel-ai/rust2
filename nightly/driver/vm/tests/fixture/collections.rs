use std::cell::{Cell, RefCell};
use std::collections::{BTreeMap, BTreeSet, BinaryHeap, HashMap, HashSet, VecDeque};
use std::rc::Rc;
use std::sync::{Arc, Mutex};

#[test]
fn references() {
	let shared = Rc::new(RefCell::new(3));
	let copy = shared.clone();
	let a = shared.borrow();
	let b = copy.borrow();
	assert_eq!(*a + *b, 6);
	assert!(copy.try_borrow_mut().is_err());
	drop((a, b));
	*copy.borrow_mut() += 1;
	assert_eq!(*shared.borrow(), 4);
	let counter = Cell::new(1usize);
	counter.set(counter.get() + 3);
	assert_eq!(counter.replace(0), 4);
	let mut m = Mutex::new(counter.get());
	*m.get_mut().unwrap() += 1;
	let shared = Arc::new(m);
	*shared.clone().lock().unwrap() += 2;
	assert_eq!(*shared.lock().unwrap(), 3);
	assert!(!shared.is_poisoned());
}

#[test]
#[should_panic(expected = "already borrowed")]
fn conflict() {
	let x = RefCell::new(1);
	let _first = x.borrow();
	let _second = x.borrow_mut();
}

#[test]
fn collections() {
	let mut heap = BinaryHeap::new();
	for n in [2, 5, 2, 4, 1] {
		heap.push(n);
	}
	assert_eq!(heap.peek(), Some(&5));
	for n in [5, 4, 2, 2, 1] {
		assert_eq!(heap.pop(), Some(n));
	}
	assert!(heap.is_empty());
	let mut queue = VecDeque::from([2, 3]);
	queue.push_back(4);
	assert_eq!(queue.pop_front(), Some(2));
	assert_eq!(queue.front(), Some(&3));
	let mut map = BTreeMap::new();
	map.insert(3, 2);
	map.insert(1, 4);
	*map.get_mut(&1).unwrap() += 1;
	assert_eq!(map.remove(&1), Some(5));
	let mut h = HashMap::new();
	*h.entry(3u8).or_insert(1) += 1;
	assert_eq!(h[&3], 2);
	let mut set = HashSet::from([1u32, 2]);
	assert!(!set.insert(1));
	assert!(set.remove(&2));
	assert!(set.contains(&1));
}

#[test]
fn iteration() {
	let sorted: Vec<_> = BTreeSet::from([2u32, 1]).into_iter().collect();
	assert_eq!(sorted, [1, 2]);
	let mut strings = [String::from("a"), String::from("b")].into_iter();
	assert_eq!(strings.next().unwrap().len(), 1);
	assert_eq!(strings.size_hint(), (1, Some(1)));
	let rest: Vec<_> = strings.collect();
	assert_eq!(rest.len(), 1);
	let mut numbers: Vec<_> = (-2..6).map(|n| n * 2).collect();
	numbers.retain(|n| *n > 2);
	assert_eq!(numbers.iter().rposition(|&x| x == 6), Some(1));
	assert_eq!(numbers.iter().rev().next(), Some(&10));
	let tail: Vec<_> = numbers.drain(2..).collect();
	assert_eq!(tail, [8, 10]);
	assert_eq!(numbers, [4, 6]);
}

#[test]
fn collisions() {
	#[derive(PartialEq, Eq)]
	struct Key(u8);
	impl std::hash::Hash for Key {
		fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
			state.write_u8(0)
		}
	}
	let mut a = HashMap::new();
	let mut b = HashMap::new();
	a.insert(Key(1), 10);
	a.insert(Key(2), 20);
	b.insert(Key(2), 20);
	b.insert(Key(1), 10);
	assert!(a == b);
	b.insert(Key(1), 30);
	assert!(a != b);
}

#[test]
fn cell_drop() {
	struct Count<'a>(&'a Cell<u32>);
	impl Drop for Count<'_> {
		fn drop(&mut self) {
			self.0.set(self.0.get() + 1);
		}
	}
	let n = Cell::new(0);
	let cell = Cell::new(Count(&n));
	cell.set(Count(&n));
	assert_eq!(n.get(), 1);
	drop(cell);
	assert_eq!(n.get(), 2);
}

#[test]
#[should_panic(expected = "poison probe")]
fn poison() {
	struct Check<'a>(&'a Mutex<u32>);
	impl Drop for Check<'_> {
		fn drop(&mut self) {
			assert!(self.0.is_poisoned());
			let Err(poison) = self.0.lock() else { panic!() };
			assert_eq!(*poison.into_inner(), 4);
		}
	}
	let mutex = Mutex::new(4);
	let _check = Check(&mutex);
	let _guard = mutex.lock().unwrap();
	panic!("poison probe");
}
