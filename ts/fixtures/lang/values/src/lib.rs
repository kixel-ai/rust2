//! A part of the language the driver translates, exercised against native Rust: what
//! each of its modules says.

mod boxes;
mod captures;
mod constants;
mod conversions;
mod counts;
mod cows;
mod defaults;
mod drops;
#[path = "../../harness.rs"]
pub mod harness;
mod holds;
mod manual;
mod nested;
mod objects;
mod pointers;
mod refs;
mod shares;
mod uninit;
#[cfg(target_arch = "wasm32")]
#[path = "../../../wasm.rs"]
mod wasm;
mod zeros;
#[cfg(target_arch = "wasm32")]
use harness::run as entry;

use harness::Case;

/// Each case's name and what it runs. The first two bytes, big-endian, pick one modulo
/// their count, so a case added at the end moves no other.
fn cases() -> Vec<(&'static str, Case)> {
	vec![
		("boxes::boxes", boxes::boxes),
		("boxes::places", boxes::places),
		("boxes::impls", boxes::impls),
		("captures::captures", captures::captures),
		("constants::compares", |_, _, out| constants::compares(out)),
		("conversions::conversions", conversions::conversions),
		("conversions::byte_places", conversions::byte_places),
		("counts::arcs", |_, data, out| counts::arcs(data, out)),
		("counts::rcs", |_, data, out| counts::rcs(data, out)),
		("counts::cyclic_arcs", |_, data, out| counts::cyclic_arcs(data, out)),
		("counts::cyclic_rcs", |_, data, out| counts::cyclic_rcs(data, out)),
		("counts::unique_arcs", |_, data, out| counts::unique_arcs(data, out)),
		("counts::unique_rcs", |_, data, out| counts::unique_rcs(data, out)),
		("counts::cloned_arcs", |_, data, out| counts::cloned_arcs(data, out)),
		("counts::cloned_rcs", |_, data, out| counts::cloned_rcs(data, out)),
		("counts::copies", |_, data, out| counts::copies(data, out)),
		("counts::addressed_arcs", |_, data, out| {
			counts::addressed_arcs(data, out)
		}),
		("counts::addressed_rcs", |_, data, out| counts::addressed_rcs(data, out)),
		("counts::pointed_arcs", |_, data, out| counts::pointed_arcs(data, out)),
		("counts::pointed_rcs", |_, data, out| counts::pointed_rcs(data, out)),
		("cows::cows", cows::cows),
		("cows::slices", cows::slices),
		("cows::bytes", cows::bytes),
		("cows::clone_froms", cows::clone_froms),
		("cows::variants", cows::variants),
		("defaults::defaults", |_, data, out| defaults::defaults(data, out)),
		("drops::drops", drops::drops),
		("drops::if_lets", drops::if_lets),
		("holds::holds", holds::holds),
		("manual::arcs", |_, data, out| manual::arcs(data, out)),
		("manual::needs_drops", |_, data, out| manual::needs_drops(data, out)),
		("uninit::uninits", |_, data, out| uninit::uninits(data, out)),
		("uninit::boxed_uninits", |_, data, out| uninit::boxed_uninits(data, out)),
		("uninit::boxed_one", |_, data, out| uninit::boxed_one(data, out)),
		("uninit::boxed_zeroed", |_, data, out| uninit::boxed_zeroed(data, out)),
		("nested::nested", nested::nested),
		("objects::objects", |_, data, out| objects::objects(data, out)),
		("pointers::distinct", |_, data, out| pointers::distinct(data, out)),
		("pointers::arrays", |_, data, out| pointers::arrays(data, out)),
		("refs::refs", |_, data, out| refs::refs(data, out)),
		("refs::to_refs", |_, data, out| refs::to_refs(data, out)),
		("refs::adapted", |_, data, out| refs::adapted(data, out)),
		("refs::compared", refs::compared),
		("shares::bytes", shares::bytes),
		("shares::wides", shares::wides),
		("shares::copies", shares::copies),
		("shares::drops", shares::drops),
		("shares::strs", shares::strs),
		("shares::generics", shares::generics),
		("shares::keys", shares::keys),
		("shares::addresses", shares::addresses),
		("shares::unsized_arrays", shares::unsized_arrays),
		("zeros::zeros", zeros::zeros),
		("zeros::impls", zeros::impls),
		("zeros::keys", zeros::keys),
		("zeros::unread", zeros::unread),
		("zeros::writes", zeros::writes),
	]
}
