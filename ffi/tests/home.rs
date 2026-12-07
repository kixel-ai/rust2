//! A call lent to a home acts as its caller for the handles it borrows, as the runtime,
//! `runtime/std/lib.rs`, checks them: the caller's own borrow of a value that is not `Sync`
//! admits the call's, and a home waiting on a call it made, which acts as the home, runs
//! another thread's call as that thread, which the borrow the waited-on call holds refuses.

#[path = "../runtime/std/lib.rs"]
#[allow(dead_code, unused_imports, reason = "the test drives the borrows alone")]
#[allow(
	clippy::all,
	unexpected_cfgs,
	reason = "the runtime is linted, and its features declared, as the glue's crate"
)]
mod rt;

use rt::{Object, Status, Thread};
use std::cell::Cell;
use std::ffi::c_void;
use std::sync::mpsc;

/// A value that is `Send` but not `Sync`, borrowed on one thread at a time.
type Counter = Object<Cell<u32>>;
const WHAT: &str = "counter";

/// Borrow the counter and add one, or say what refused it.
///
/// # Safety
/// `counter` is a live handle.
unsafe fn bump(counter: *const c_void) -> Result<u32, Status> {
	// SAFETY: the caller's contract.
	let value = unsafe { Counter::borrow_local(counter, WHAT) }?;
	value.set(value.get() + 1);
	Ok(value.get())
}

/// A thread holding a borrow of a value calls a home that borrows it too: the call acts as
/// the thread, so Rust's reborrow on one thread passes.
#[test]
fn a_call_on_a_home_shares_its_callers_borrow() {
	let counter = Counter::new(Cell::new(0));
	let home = Thread::home();
	// SAFETY: the handle is live until freed below.
	let held = unsafe { Counter::borrow_local(counter, WHAT) }.unwrap();
	// SAFETY: a home; this waits for the call, which uses the live handle.
	let bumped = unsafe { home.run(|| bump(counter)) };
	assert!(
		matches!(bumped, Ok(1)),
		"the caller's own borrow refused its call on a home"
	);
	drop(held);
	Thread::release(home);
	// SAFETY: freed once, with no borrow left.
	unsafe { Counter::free(counter) };
}

/// A call on home `a` holds a borrow and waits on home `b`, which acts as the caller and
/// borrows it again, while another thread's call reaches `a`: `a` runs it meanwhile, as
/// that thread, so it meets the borrow and is refused rather than racing `b`'s.
#[test]
fn a_waiting_home_runs_another_callers_call_as_that_caller() {
	let counter = Counter::new(Cell::new(0));
	let (a, b) = (Thread::home(), Thread::home());
	let (ready, on_ready) = mpsc::channel();
	let (tried, on_tried) = mpsc::channel();
	std::thread::scope(|scope| {
		let other = {
			let a = a.clone();
			let counter = counter as usize;
			scope.spawn(move || {
				on_ready.recv().unwrap();
				// SAFETY: a home; this waits for the call, which uses the live handle.
				let bumped = unsafe { a.run(|| bump(counter as *const c_void)) };
				tried.send(bumped).unwrap();
				Thread::release(a);
			})
		};
		// SAFETY: homes; each call waits on the one it lends, and uses the live handle.
		let (outer, inner, refused) = unsafe {
			a.run(|| {
				let held = Counter::borrow_local(counter, WHAT).unwrap();
				let (inner, refused) = b.run(|| {
					let inner = bump(counter);
					ready.send(()).unwrap();
					(inner, on_tried.recv().unwrap())
				});
				drop(held);
				(bump(counter), inner, refused)
			})
		};
		other.join().unwrap();
		assert!(
			matches!(inner, Ok(1)),
			"a call acting as its caller refused the caller's borrow"
		);
		assert!(
			matches!(refused, Err(Status::Thread)),
			"a waiting home ran another thread's call as itself: {refused:?}"
		);
		assert!(matches!(outer, Ok(2)));
	});
	Thread::release(a);
	Thread::release(b);
	// SAFETY: freed once, with no borrow left.
	unsafe { Counter::free(counter) };
}
