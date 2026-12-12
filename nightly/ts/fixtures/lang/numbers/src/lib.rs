//! A part of the language the driver translates, exercised against native Rust: what
//! each of its modules says.

#![feature(nonzero_ops, wrapping_int_impl, wrapping_next_power_of_two)]

#[path = "../../harness.rs"]
pub mod harness;
mod methods;
mod operators;
mod saturates;
#[cfg(target_arch = "wasm32")]
#[path = "../../../wasm.rs"]
mod wasm;
mod wraps;
#[cfg(target_arch = "wasm32")]
use harness::run as entry;

use harness::Case;

/// Each case's name and what it runs. The first two bytes, big-endian, pick one modulo
/// their count, so a case added at the end moves no other.
fn cases() -> Vec<(&'static str, Case)> {
	vec![
		("methods::u8s", methods::u8s),
		("methods::u16s", methods::u16s),
		("methods::u32s", methods::u32s),
		("methods::u64s", methods::u64s),
		("methods::u128s", methods::u128s),
		("methods::usizes", methods::usizes),
		("methods::i8s", methods::i8s),
		("methods::i16s", methods::i16s),
		("methods::i32s", methods::i32s),
		("methods::i64s", methods::i64s),
		("methods::i128s", methods::i128s),
		("methods::isizes", methods::isizes),
		("operators::u8s", operators::u8s),
		("operators::u16s", operators::u16s),
		("operators::u32s", operators::u32s),
		("operators::u64s", operators::u64s),
		("operators::u128s", operators::u128s),
		("operators::usizes", operators::usizes),
		("operators::i8s", operators::i8s),
		("operators::i16s", operators::i16s),
		("operators::i32s", operators::i32s),
		("operators::i64s", operators::i64s),
		("operators::i128s", operators::i128s),
		("operators::isizes", operators::isizes),
		("operators::f64s", operators::f64s),
		("operators::f32s", operators::f32s),
		("operators::bools", operators::bools),
		("saturates::u8s", saturates::u8s),
		("saturates::u16s", saturates::u16s),
		("saturates::u32s", saturates::u32s),
		("saturates::u64s", saturates::u64s),
		("saturates::u128s", saturates::u128s),
		("saturates::usizes", saturates::usizes),
		("saturates::i8s", saturates::i8s),
		("saturates::i16s", saturates::i16s),
		("saturates::i32s", saturates::i32s),
		("saturates::i64s", saturates::i64s),
		("saturates::i128s", saturates::i128s),
		("saturates::isizes", saturates::isizes),
		("wraps::u8s", wraps::u8s),
		("wraps::u16s", wraps::u16s),
		("wraps::u32s", wraps::u32s),
		("wraps::u64s", wraps::u64s),
		("wraps::u128s", wraps::u128s),
		("wraps::usizes", wraps::usizes),
		("wraps::i8s", wraps::i8s),
		("wraps::i16s", wraps::i16s),
		("wraps::i32s", wraps::i32s),
		("wraps::i64s", wraps::i64s),
		("wraps::i128s", wraps::i128s),
		("wraps::isizes", wraps::isizes),
	]
}
