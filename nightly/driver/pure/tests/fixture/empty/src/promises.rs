//! Which function answers for a panic that a denied one calls.

fn unpromising(bytes: &[u8]) -> u8 {
	bytes[0]
}

#[cfg_attr(rust_pure, deny(rust_pure::panic))]
fn promising(bytes: &[u8]) -> u8 {
	bytes[1]
}

#[cfg_attr(rust_pure, allow(rust_pure::bounds, reason = "caller checks"))]
fn accepting(bytes: &[u8]) -> u8 {
	bytes[2]
}

/// Accepts one kind of the two it reaches.
#[cfg_attr(rust_pure, allow(rust_pure::bounds, reason = "caller checks"))]
fn halfway(bytes: &[u8], n: u8) -> u8 {
	bytes[3] / n
}

#[cfg_attr(rust_pure, deny(rust_pure::panic))]
pub fn calls_unpromising(bytes: &[u8]) -> u8 {
	unpromising(bytes)
}

#[cfg_attr(rust_pure, deny(rust_pure::panic))]
pub fn calls_promising(bytes: &[u8]) -> u8 {
	promising(bytes)
}

#[cfg_attr(rust_pure, deny(rust_pure::panic))]
pub fn calls_accepting(bytes: &[u8]) -> u8 {
	accepting(bytes)
}

#[cfg_attr(rust_pure, deny(rust_pure::panic))]
pub fn calls_halfway(bytes: &[u8], n: u8) -> u8 {
	halfway(bytes, n)
}

/// The closure is part of what the attribute covers.
#[cfg_attr(rust_pure, deny(rust_pure::panic))]
pub fn closes(bytes: &[u8]) -> impl Iterator<Item = u8> {
	(0..4).map(|at| bytes[at])
}

/// LLVM sees no call here, so only MIR can clear a function that is handed on.
#[cfg_attr(rust_pure, deny(rust_pure::panic))]
pub fn hands_on() -> impl Fn(&[u8]) -> u8 {
	unpromising
}

fn pointer() -> fn(&[u8]) -> u8 {
	unpromising
}

/// The same, through a function that holds it.
#[cfg_attr(rust_pure, deny(rust_pure::panic))]
pub fn hands_on_pointer() -> fn(&[u8]) -> u8 {
	pointer()
}

/// LLVM proves the slice, but not what the callback does.
#[cfg_attr(rust_pure, deny(rust_pure::panic))]
pub fn calls_back(callback: fn(), bytes: &[u8]) -> Option<&[u8]> {
	callback();
	if bytes.len() >= 4 { Some(&bytes[..4]) } else { None }
}

/// LLVM copies this for the constant divisor below. The original still divides by zero.
#[inline(never)]
fn mix(mut sum: u64, mode: u64, divisor: u64, rounds: u64) -> u64 {
	// It copies only large functions.
	macro_rules! steps {
		($($n:literal)*) => {$(
			sum = sum.wrapping_mul(31 + $n).rotate_left($n);
			if sum & 3 == mode {
				sum = sum.wrapping_add($n);
			}
		)*};
	}
	for _ in 0..rounds {
		steps!(1 2 3 4 5 6 7 8 9 10 11 12 13 14 15 16 17 18 19 20);
		steps!(21 22 23 24 25 26 27 28 29 30 31 32 33 34 35 36 37 38 39 40);
		sum = sum.wrapping_add(sum / divisor);
	}
	sum
}

pub fn mixes_by_seven(sum: u64, rounds: u64) -> u64 {
	mix(sum, 9, 7, rounds)
}

#[cfg_attr(rust_pure, deny(rust_pure::panic))]
pub fn mixes(sum: u64, mode: u64, divisor: u64, rounds: u64) -> u64 {
	mix(sum, mode, divisor, rounds)
}

/// Code that no function holds.
#[cfg_attr(rust_pure, deny(rust_pure::panic))]
pub mod held {
	pub static CLOSURE: fn(&[u8]) -> u8 = |bytes| bytes[6];
	pub static POINTER: fn(&[u8]) -> u8 = super::unpromising;
	pub const CONSTANT: fn(&[u8]) -> u8 = super::unpromising;

	#[cfg_attr(rust_pure, expect(rust_pure::bounds, reason = "caller checks"))]
	pub static ACCEPTED: fn(&[u8]) -> u8 = |bytes| bytes[7];
}

/// A constant that holds a public method, and answers for less than the method does.
#[cfg_attr(rust_pure, deny(rust_pure::overflow))]
pub mod table {
	pub struct Table;

	impl Table {
		pub const DECODE: fn(&[u8]) -> u8 = Self::decode;

		pub fn decode(bytes: &[u8]) -> u8 {
			bytes[8]
		}
	}
}

pub struct Fussy(pub u8);

impl Drop for Fussy {
	fn drop(&mut self) {
		assert!(self.0 != 3);
	}
}

#[cfg_attr(rust_pure, deny(rust_pure::panic))]
pub fn drops(value: Fussy) {
	drop(value)
}

/// Reported once however many roots reach it.
fn shared(bytes: &[u8]) -> u8 {
	bytes[4]
}

pub fn root_one(bytes: &[u8]) -> u8 {
	shared(bytes)
}

pub fn root_two(bytes: &[u8]) -> u8 {
	shared(bytes)
}

/// An accepted call answers for all its kind that the callee does.
pub fn trusts(bytes: &[u8]) -> u8 {
	#[cfg_attr(rust_pure, expect(rust_pure::panic, reason = "checked above"))]
	let byte = trusted(bytes);
	byte
}

fn trusted(bytes: &[u8]) -> u8 {
	bytes[5]
}
