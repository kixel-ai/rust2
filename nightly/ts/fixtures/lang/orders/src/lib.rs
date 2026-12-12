//! A part of the language the driver translates, exercised against native Rust: what
//! each of its modules says.

#![feature(hasher_prefixfree_extras)]

mod errors;
#[path = "../../harness.rs"]
pub mod harness;
mod hashes;
mod keys;
mod orders;
mod sorts;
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
		("errors::eqs", errors::eqs),
		("errors::objects", |_, data, out| errors::objects(data, out)),
		("errors::parses", |_, data, out| errors::parses(data, out)),
		("hashes::values", hashes::values),
		("hashes::random", |_, data, out| hashes::random(data, out)),
		("hashes::bytes", |_, data, out| hashes::bytes(data, out)),
		("hashes::own", |_, data, out| hashes::own(data, out)),
		("hashes::copied", |_, data, out| hashes::copied(data, out)),
		("hashes::maps", |_, data, out| hashes::maps(data, out)),
		("hashes::equal", |_, data, out| hashes::equal(data, out)),
		("hashes::defaults", |_, data, out| hashes::defaults(data, out)),
		("hashes::marked", |_, data, out| hashes::marked(data, out)),
		("keys::keys", keys::keys),
		("keys::overrides", keys::overrides),
		("keys::bytes", keys::bytes),
		("keys::lent_keys", keys::lent_keys),
		("keys::lent_values", keys::lent_values),
		("keys::arrays", keys::arrays),
		("keys::byte_refs", keys::byte_refs),
		("orders::orders", orders::orders),
		("orders::bytes", |_, data, out| orders::bytes(data, out)),
		("orders::held", |_, data, out| orders::held(data, out)),
		("orders::tuples", |_, data, out| orders::tuples(data, out)),
		("orders::btrees", orders::btrees),
		("sorts::sorts", sorts::sorts),
		("sorts::disorders", sorts::disorders),
		("sorts::btrees", sorts::btrees),
	]
}
