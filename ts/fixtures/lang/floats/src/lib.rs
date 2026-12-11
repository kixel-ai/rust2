//! A part of the language the driver translates, exercised against native Rust: what
//! each of its modules says.

mod durations;
mod floats;
#[path = "../../harness.rs"]
pub mod harness;
mod singles;
#[cfg(target_arch = "wasm32")]
#[path = "../../../wasm.rs"]
mod wasm;
#[cfg(target_arch = "wasm32")]
use harness::run as entry;

use harness::Case;

/// Each case's name and what it runs. The first two bytes, big-endian, pick one modulo
/// their count, so a case added at the end moves no other.
fn cases() -> Vec<(&'static str, Case)> {
	vec![
		("durations::durations", durations::durations),
		("floats::floats", floats::floats),
		("floats::formats", floats::formats),
		("floats::parses", floats::parses),
		("floats::mul_adds", floats::mul_adds),
		("floats::int_zeros", floats::int_zeros),
		("singles::singles", singles::singles),
		("singles::formats", singles::formats),
		("singles::parses", singles::parses),
		("singles::mul_adds", singles::mul_adds),
	]
}
