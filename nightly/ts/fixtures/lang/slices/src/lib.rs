//! A part of the language the driver translates, exercised against native Rust: what
//! each of its modules says.

#![feature(split_as_slice)]

mod args;
mod arrays;
mod bounds;
mod chunks;
mod edits;
mod fields;
#[path = "../../harness.rs"]
pub mod harness;
mod inlines;
mod joins;
mod lengths;
mod returns;
mod separated;
mod slices;
mod spare;
mod splits;
#[cfg(target_arch = "wasm32")]
#[path = "../../../wasm.rs"]
mod wasm;
mod wrappers;
#[cfg(target_arch = "wasm32")]
use harness::run as entry;

use harness::Case;

/// Each case's name and what it runs. The first two bytes, big-endian, pick one modulo
/// their count, so a case added at the end moves no other.
fn cases() -> Vec<(&'static str, Case)> {
	vec![
		("args::args", args::args),
		("arrays::from_fns", |_, data, out| arrays::from_fns(data, out)),
		("arrays::as_slices", |_, data, out| arrays::as_slices(data, out)),
		("arrays::maps", |_, data, out| arrays::maps(data, out)),
		("arrays::lent", |_, data, out| arrays::lent(data, out)),
		("arrays::given", arrays::given),
		("arrays::flattened", arrays::flattened),
		("arrays::rests", arrays::rests),
		("arrays::converted", arrays::converted),
		("bounds::bounds", bounds::bounds),
		("chunks::chunks", chunks::chunks),
		("edits::edits", edits::edits),
		("edits::bytes", edits::bytes),
		("edits::values", edits::values),
		("edits::resizes", edits::resizes),
		("edits::extracts", edits::extracts),
		("spare::spares", spare::spares),
		("fields::fields", fields::fields),
		("inlines::texts", inlines::texts),
		("inlines::values", inlines::values),
		("inlines::stacks", inlines::stacks),
		("joins::joins", joins::joins),
		("lengths::lengths", lengths::lengths),
		("returns::returns", returns::returns),
		("returns::options", returns::options),
		("separated::separated", separated::separated),
		("slices::parts", slices::parts),
		("slices::drains", slices::drains),
		("slices::chunked", slices::chunked),
		("slices::subslices", slices::subslices),
		("slices::ranges", slices::ranges),
		("slices::edits", slices::edits),
		("slices::arrays", slices::arrays),
		("slices::arrays_mut", slices::arrays_mut),
		("slices::array_forms", slices::array_forms),
		("slices::array_identity", slices::array_identity),
		("slices::array_sources", slices::array_sources),
		("slices::item_writes", slices::item_writes),
		("slices::array_parts", slices::array_parts),
		("splits::splits", splits::splits),
		("wrappers::wrappers", wrappers::wrappers),
		("wrappers::reverses", wrappers::reverses),
		("arrays::copied", arrays::copied),
	]
}
