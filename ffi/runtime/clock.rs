//! kio's ambient clock in the web module, which runs no Tokio reactor for kio's host timers:
//! a deadline queue that every call into the module enters, advanced to the host's clock as
//! each call starts, and JavaScript's one timer, armed for the queue's earliest deadline as
//! the outermost call returns, which calls back in once it passes.

use std::cell::{Cell, RefCell};

use super::kio;
use kio::clock::{Clock, Deadlines, Instant};

#[link(wasm_import_module = "rust2")]
unsafe extern "C" {
	/// Arm JavaScript's timer to call the module's `<space>_deadline` in `ms` milliseconds,
	/// in place of the one armed before, or with a negative `ms`, only disarm that one.
	fn rust2_deadline(ms: f64);
}

struct State {
	/// The host's clock, captured before the queue was first entered, as nothing else reads
	/// it then: once entered, kio's `now` reads the queue.
	host: Clock,
	deadlines: Deadlines,
	/// How many calls into the module are running: one, unless Rust called JavaScript,
	/// which called back in.
	depth: Cell<usize>,
	/// The queue entered as the ambient clock, while a call runs.
	entered: RefCell<Option<kio::clock::Entered>>,
	/// The deadline JavaScript's timer is armed for, if any.
	armed: Cell<Option<Instant>>,
}

thread_local! {
	static STATE: State = {
		let host = Clock::current();
		State {
			deadlines: Deadlines::new(host.now()),
			host,
			depth: Cell::new(0),
			entered: RefCell::new(None),
			armed: Cell::new(None),
		}
	};
}

/// A call into the module, during which kio's ambient clock is the queue.
pub(crate) struct Call(());

/// Start a call into the module: advance the queue to the host's clock, firing what is
/// due, and enter it unless an outer call has. A call Rust makes on the way, into
/// JavaScript and back, enters nothing, so a queue Rust entered meanwhile stays the
/// ambient clock, as it would natively.
pub(crate) fn enter() -> Call {
	STATE.with(|state| {
		state.deadlines.advance(state.host.now());
		let depth = state.depth.get();
		state.depth.set(depth + 1);
		if depth == 0 {
			*state.entered.borrow_mut() = Some(state.deadlines.enter());
		}
	});
	Call(())
}

impl Drop for Call {
	fn drop(&mut self) {
		STATE.with(|state| {
			let depth = state.depth.get() - 1;
			state.depth.set(depth);
			if depth != 0 {
				return;
			}
			drop(state.entered.borrow_mut().take());
			// What the call armed or disarmed, JavaScript's timer follows.
			let next = state.deadlines.next();
			if next == state.armed.get() {
				return;
			}
			state.armed.set(next);
			let ms = match next {
				Some(at) => at.saturating_duration_since(state.deadlines.now()).as_secs_f64() * 1e3,
				None => -1.0,
			};
			// SAFETY: JavaScript implements it, calling nothing of Rust's.
			unsafe { rust2_deadline(ms) };
		});
	}
}

/// JavaScript's timer fired: advance the queue to now, waking each deadline that passed,
/// and arm the timer again for what remains, even the deadline it was armed for, should
/// the host's clock read short of it.
pub(crate) fn fired() {
	STATE.with(|state| state.armed.set(None));
	drop(enter());
}
