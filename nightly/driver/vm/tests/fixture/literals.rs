struct Element(u8);

fn make(i: u8) -> Element {
	println!("make {i}");
	assert!(i != 3);
	Element(i)
}

impl Drop for Element {
	fn drop(&mut self) {
		println!("drop {}", self.0);
	}
}

#[test]
fn complete() {
	let mut v = vec![make(1), make(2), make(4)];
	v.truncate(2);
	drop(v);
}

#[test]
#[should_panic]
fn partial() {
	let _ = vec![make(1), make(2), make(3), make(4)];
}

#[test]
#[should_panic]
fn repeat() {
	use std::cell::Cell;
	struct Part<'a> {
		counter: &'a Cell<u8>,
		_element: Element,
	}
	impl Clone for Part<'_> {
		fn clone(&self) -> Self {
			let n = self.counter.get();
			self.counter.set(n + 1);
			Self {
				counter: self.counter,
				_element: make(n),
			}
		}
	}
	let counter = Cell::new(1);
	let _ = vec![
		Part {
			counter: &counter,
			_element: Element(9)
		};
		4
	];
}

#[test]
#[should_panic]
fn poison() {
	use std::sync::Mutex;
	struct Bomb;
	impl Drop for Bomb {
		fn drop(&mut self) {
			panic!("boom");
		}
	}
	struct Watch<'a>(&'a Mutex<()>);
	impl Drop for Watch<'_> {
		fn drop(&mut self) {
			if self.0.is_poisoned() {
				println!("drop poisoned");
			}
		}
	}
	let m = Mutex::new(());
	let _watch = Watch(&m);
	drop((Bomb, m.lock().unwrap()));
}

#[derive(PartialEq, Eq, PartialOrd, Ord)]
struct Key(u8);

impl Drop for Key {
	fn drop(&mut self) {
		println!("drop key {}", self.0);
	}
}

#[test]
#[should_panic]
fn vacant() {
	struct Missing;
	impl Default for Missing {
		fn default() -> Self {
			panic!("missing");
		}
	}
	let mut map = std::collections::BTreeMap::<Key, Missing>::new();
	map.entry(Key(8)).or_default();
}

#[test]
#[should_panic]
fn map() {
	let _: std::collections::BTreeMap<_, _> = (1..4).map(|i| (i, make(i))).collect();
}
