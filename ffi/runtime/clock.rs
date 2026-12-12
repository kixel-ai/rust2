//! kio's ambient clock in the web module, which runs no Tokio reactor for kio's host timers:
//! a deadline queue entered once, as the module's own ambient clock, advanced to the host's
//! clock as each call into the module starts, and JavaScript's one timer, armed for the
//! queue's earliest deadline as the outermost call returns, which calls back in once it passes.

use std::cell::Cell;

use super::kio;
use kio::clock::{Clock, Deadlines, Entered, Instant};

#[link(wasm_import_module = "rust2")]
unsafe extern "C" {
	/// Arm JavaScript's timer to call the module's `<space>_deadline` in `ms` milliseconds,
	/// in place of the one armed before, or with a negative `ms`, only disarm that one.
	fn rust2_deadline(ms: f64);
}

struct State {
	/// The host's clock, captured before the queue was entered, as nothing else reads it
	/// after: kio's `now` reads the queue.
	host: Clock,
	deadlines: Deadlines,
	/// The queue entered for the module's life, beneath any queue Rust enters and keeps
	/// across calls, as a caller's `Deadlines::enter` does, which drops back to it.
	_entered: Entered,
	/// How many calls into the module are running: one, unless Rust called JavaScript,
	/// which called back in.
	depth: Cell<usize>,
	/// The deadline JavaScript's timer is armed for, if any.
	armed: Cell<Option<Instant>>,
}

thread_local! {
	static STATE: State = {
		let host = Clock::current();
		let deadlines = Deadlines::new(host.now());
		State {
			_entered: deadlines.enter(),
			deadlines,
			host,
			depth: Cell::new(0),
			armed: Cell::new(None),
		}
	};
}

/// A call into the module.
pub(crate) struct Call(());

/// Start a call into the module, advancing the queue to the host's clock, which fires what
/// is due, unless an outer call runs: a call Rust makes into JavaScript and back sees the
/// outer call's instant.
pub(crate) fn enter() -> Call {
	STATE.with(|state| {
		let depth = state.depth.get();
		state.depth.set(depth + 1);
		if depth == 0 {
			state.deadlines.advance(state.host.now());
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
			// What the call armed or disarmed, JavaScript's timer follows.
			let next = state.deadlines.next();
			if next == state.armed.get() {
				return;
			}
			state.armed.set(next);
			let ms = match next {
				Some(at) => at.saturating_duration_since(state.host.now()).as_secs_f64() * 1e3,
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
