//! A `mockall_double`-style attribute from another crate swaps library code's import for a
//! mock under `cfg(test)`.

mod clock {
	pub struct Clock;

	impl Clock {
		pub fn now(&self) -> u32 {
			1
		}
	}

	#[cfg(test)]
	pub struct MockClock;

	#[cfg(test)]
	impl MockClock {
		pub fn now(&self) -> u32 {
			2
		}
	}
}

#[double_macro::double]
use clock::Clock;

pub fn now() -> u32 {
	Clock.now()
}

#[cfg(test)]
mod tests {
	#[test]
	fn sees_the_mock() {
		assert_eq!(super::now(), 2);
	}
}
