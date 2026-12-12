//! Unit tests reaching the library's private items, which an overlay compiles over the library.
use std::sync::atomic::{AtomicUsize, Ordering};

mod inner;
pub mod shapes;

static COUNTER: AtomicUsize = AtomicUsize::new(0);

fn bump() -> usize {
	COUNTER.fetch_add(1, Ordering::SeqCst) + 1
}

pub fn count() -> usize {
	bump()
}

macro_rules! double {
	($e:expr) => {
		$e * 2
	};
}

fn private_generic<T: Clone>(value: &T) -> (T, T) {
	(value.clone(), value.clone())
}

pub(crate) fn crate_visible() -> u32 {
	double!(21)
}

#[repr(u8)]
#[derive(Debug, PartialEq, Clone, Copy)]
enum Mode {
	Off = 3,
	On = 7,
}

struct Secret {
	value: u32,
	name: String,
}

impl Secret {
	fn new(value: u32) -> Self {
		Self { value, name: format!("s{value}") }
	}
	fn doubled(&self) -> u32 {
		double!(self.value)
	}
}

const LIMIT: u32 = 3;
type Pair = (u32, u32);

thread_local! {
	static LOCAL: std::cell::Cell<u32> = const { std::cell::Cell::new(LIMIT) };
}

macro_rules! getter {
	($name:ident, $value:expr) => {
		fn $name() -> u32 {
			$value
		}
	};
}

getter!(seven, 7);

mod nested {
	pub(crate) mod deeper {
		pub(in crate::nested) fn hidden() -> u32 {
			11
		}
		pub(crate) fn exposed() -> u32 {
			hidden()
		}
	}
}

pub(crate) use nested::deeper::exposed;

/// A function named like a module beside it, as rust2-ts's `array_slice` is.
fn nested() -> u32 {
	nested::deeper::exposed() + 1
}

#[test]
fn root_level_test() {
	assert_eq!(crate_visible(), 42);
}

#[cfg(test)]
fn helper() -> Secret {
	Secret::new(5)
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn private_fields() {
		let s = helper();
		assert_eq!(s.value, 5);
		assert_eq!(s.name, "s5");
		assert_eq!(s.doubled(), 10);
		let lit = Secret { value: 1, name: String::new() };
		let Secret { value, .. } = lit;
		assert_eq!(value, 1);
	}

	#[test]
	fn statics_are_shared() {
		let a = count();
		let b = bump();
		assert_eq!(b, a + 1);
	}

	#[test]
	fn generics_and_enums() {
		assert_eq!(private_generic(&3u8), (3, 3));
		assert_eq!(Mode::On as u8, 7);
		assert_eq!(Mode::Off as u8, 3);
		assert_ne!(Mode::On, Mode::Off);
		assert_eq!(std::mem::size_of::<Mode>(), 1);
	}

	#[test]
	fn expansions_and_aliases() {
		assert_eq!(seven(), 7);
		assert_eq!(LOCAL.with(|local| local.get()), LIMIT);
		let pair: Pair = (1, 2);
		assert_eq!(pair.1, 2);
		assert_eq!(exposed(), 11);
		assert_eq!(nested(), 12);
	}

	#[test]
	#[ignore = "fixture: ignored in both"]
	fn ignored() {}

	#[test]
	fn fails_in_both() {
		assert_eq!(seven(), 8);
	}

	#[test]
	#[should_panic(expected = "boom")]
	fn panics() {
		inner::explode();
	}
}
