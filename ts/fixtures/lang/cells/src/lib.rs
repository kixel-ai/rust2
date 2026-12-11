//! A part of the language the driver translates, exercised against native Rust: what
//! each of its modules says.

#![feature(cell_leak, refcell_try_map, once_cell_try, mapped_lock_guards)]

mod atomics;
mod borrows;
mod cells;
#[path = "../../harness.rs"]
pub mod harness;
mod locals;
mod locks;
mod statics;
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
		("atomics::atomics", atomics::atomics),
		("atomics::spins", atomics::spins),
		("borrows::borrows", |_, data, out| borrows::borrows(data, out)),
		("borrows::guards", |_, data, out| borrows::guards(data, out)),
		("borrows::maps", |_, data, out| borrows::maps(data, out)),
		("borrows::tries", |_, data, out| borrows::tries(data, out)),
		("borrows::leaks", |_, data, out| borrows::leaks(data, out)),
		("borrows::printed", |_, data, out| borrows::printed(data, out)),
		("cells::cells", cells::cells),
		("locals::locals", |_, data, out| locals::locals(data, out)),
		("locals::keys", |_, data, out| locals::keys(data, out)),
		("locks::locks", |_, data, out| locks::locks(data, out)),
		("locks::relock", |_, data, out| locks::relock(data, out)),
		("locks::rwlocks", |_, data, out| locks::rwlocks(data, out)),
		("locks::mapped", |_, data, out| locks::mapped(data, out)),
		("locks::mutex_mapped", |_, data, out| locks::mutex_mapped(data, out)),
		("locks::printed", |_, data, out| locks::printed(data, out)),
		("locks::downgraded", |_, data, out| locks::downgraded(data, out)),
		("locks::shown", |_, data, out| locks::shown(data, out)),
		("locks::guarded", |_, data, out| locks::guarded(data, out)),
		("statics::statics", |_, data, out| statics::statics(data, out)),
		("statics::cells", |_, data, out| statics::cells(data, out)),
		("statics::onces", |_, data, out| statics::onces(data, out)),
		("statics::lazies", |_, data, out| statics::lazies(data, out)),
		("statics::writes", |_, data, out| statics::writes(data, out)),
	]
}
