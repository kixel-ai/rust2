//! A part of the language the driver translates, exercised against native Rust: what
//! each of its modules says.

mod clones;
mod collects;
mod combinators;
mod cycles;
mod folds;
#[path = "../../harness.rs"]
pub mod harness;
mod hints;
mod results;
mod tuples;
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
		("clones::iters", clones::iters),
		("clones::arrays", clones::arrays),
		("clones::clone_froms", clones::clone_froms),
		("clones::repeats", clones::repeats),
		("clones::sources", clones::sources),
		("clones::marked", clones::marked),
		("collects::collects", collects::collects),
		("collects::flattens", collects::flattens),
		("collects::chains", collects::chains),
		("combinators::combinators", combinators::combinators),
		("cycles::cycles", cycles::cycles),
		("folds::folds", folds::folds),
		("hints::hints", hints::hints),
		("hints::reserves", hints::reserves),
		("results::results", results::results),
		("results::option_slices", results::option_slices),
		("tuples::tuples", tuples::tuples),
	]
}
