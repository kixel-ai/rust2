//! Shared cross-thread call relay primitives for runtimes (`dart`, `node`) whose
//! single-threaded host runs queued Rust-initiated calls while Rust workers run
//! host-initiated calls on its behalf.

use std::cell::Cell;
use std::mem::ManuallyDrop;
use std::sync::{Arc, Condvar, Mutex};

use crate as rt;

/// Which host runtime the current thread is acting on behalf of, if any.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Kind {
	None,
	#[cfg(feature = "dart")]
	Dart,
	#[cfg(feature = "node")]
	Node,
}

thread_local!(static ACTING: Cell<(usize, Kind)> = const { Cell::new((0, Kind::None)) });

/// The thread this one acts as for the handles it borrows, if another: one waiting on it.
pub fn acting() -> Option<usize> {
	Some(ACTING.get().0).filter(|&id| id != 0)
}

/// Whether this thread is currently acting for a Node JavaScript thread.
#[cfg(feature = "node")]
pub(crate) fn acting_node() -> bool {
	let (id, kind) = ACTING.get();
	id != 0 && kind == Kind::Node
}

/// Marks this thread as acting as `id` (for `kind`) until dropped, restoring the previous
/// acting identity.
pub(crate) struct ActingGuard((usize, Kind));

impl ActingGuard {
	#[inline]
	pub(crate) fn enter(id: usize, kind: Kind) -> Self {
		Self(ACTING.replace((id, kind)))
	}
}

impl Drop for ActingGuard {
	#[inline]
	fn drop(&mut self) {
		ACTING.set(self.0);
	}
}

/// A closure another thread calls once, erased to a function and its data rather than a
/// `dyn FnOnce`, whose vtable would compile an unused shim of every call's closure.
pub(crate) struct Run {
	call: unsafe fn(*mut ()),
	data: *mut (),
}

// SAFETY: the thread that made it waits until it ran.
unsafe impl Send for Run {}

impl Run {
	/// # Safety
	/// `f` outlives the call, which takes it, and is not otherwise called or dropped.
	pub(crate) unsafe fn new<F: FnOnce()>(f: &mut ManuallyDrop<F>) -> Self {
		unsafe fn call<F: FnOnce()>(data: *mut ()) {
			// SAFETY: `new`'s contract.
			unsafe { ManuallyDrop::take(&mut *data.cast::<ManuallyDrop<F>>())() }
		}
		Self {
			call: call::<F>,
			data: std::ptr::from_mut(f).cast(),
		}
	}

	/// # Safety
	/// What made it is still alive, as [`Run::new`] requires.
	pub(crate) unsafe fn run(self) {
		// SAFETY: the caller's contract.
		unsafe { (self.call)(self.data) }
	}
}

/// Lifecycle of a [`Job`]: starts [`Pending`](Self::Pending) with its closure, moves to
/// [`Running`](Self::Running) once claimed by the host thread, and ends in either
/// [`Completed`](Self::Completed) or [`Abandoned`](Self::Abandoned).
enum JobState {
	Pending(Run),
	Running,
	Completed,
	Abandoned,
}

/// Result observed by the waiting thread once a [`Submitted`] job finishes.
pub(crate) enum Outcome {
	Completed,
	Abandoned,
}

/// A call into a single-threaded host (Dart isolate or Node JS environment) that another
/// thread waits on.
pub struct Job {
	state: Mutex<JobState>,
	/// The waiting thread, which the host thread acts as while it runs the call.
	thread: usize,
	kind: Kind,
	/// The waiting thread, which a home's wait parks.
	waiter: std::thread::Thread,
	ran: Condvar,
}

/// Typestate handle proving the caller submitted a [`Job`] and has not yet waited for its
/// completion; consuming [`Self::wait`] yields the terminal [`Outcome`].
pub(crate) struct Submitted {
	job: Arc<Job>,
}

/// Typestate handle proving the host thread claimed a pending [`Job`] and owns its [`Run`];
/// consuming [`Self::run`] executes it and transitions the job to `Completed`.
pub(crate) struct Running<'a> {
	job: &'a Job,
	run: Run,
}

impl Job {
	/// Create a pending job and its caller-side [`Submitted`] wait handle.
	pub(crate) fn submit(run: Run, kind: Kind) -> (Arc<Self>, Submitted) {
		let job = Arc::new(Self {
			state: Mutex::new(JobState::Pending(run)),
			thread: rt::thread(),
			kind,
			waiter: std::thread::current(),
			ran: Condvar::new(),
		});
		let handle = Submitted { job: job.clone() };
		(job, handle)
	}

	/// Claim a pending job for execution on the host thread, transitioning
	/// `Pending -> Running`.
	pub(crate) fn take(&self) -> Option<Running<'_>> {
		let mut state = self.state.lock().unwrap_or_else(|e| e.into_inner());
		if !matches!(*state, JobState::Pending(_)) {
			return None;
		}
		let JobState::Pending(run) = std::mem::replace(&mut *state, JobState::Running) else {
			unreachable!("checked pending above");
		};
		Some(Running { job: self, run })
	}

	/// Claim and run the job if still pending, notifying the waiter either way.
	pub(crate) fn run(&self) {
		if let Some(running) = self.take() {
			running.run();
		}
	}

	/// Abandon an unrun job (`Pending -> Abandoned`) and wake the waiting thread.
	pub(crate) fn abandon(&self) {
		let mut state = self.state.lock().unwrap_or_else(|e| e.into_inner());
		if matches!(*state, JobState::Pending(_)) {
			*state = JobState::Abandoned;
			drop(state);
			self.ran.notify_all();
			self.waiter.unpark();
		}
	}

	fn is_done(&self) -> bool {
		matches!(
			*self.state.lock().unwrap_or_else(|e| e.into_inner()),
			JobState::Completed | JobState::Abandoned
		)
	}
}

impl Running<'_> {
	/// Execute the claimed closure while acting as the waiting thread, then transition
	/// `Running -> Completed` and wake the waiter.
	pub(crate) fn run(self) {
		{
			let _acting = ActingGuard::enter(self.job.thread, self.job.kind);
			// SAFETY: the waiting thread keeps the closure alive until `Completed`.
			unsafe { self.run.run() };
		}
		*self.job.state.lock().unwrap_or_else(|e| e.into_inner()) = JobState::Completed;
		self.job.ran.notify_all();
		self.job.waiter.unpark();
	}
}

impl Submitted {
	/// Wait until the host thread either ran or abandoned this job, serving any home jobs on
	/// this thread in the meantime.
	pub(crate) fn wait(self) -> Outcome {
		if !rt::Thread::serve_until(|| self.job.is_done()) {
			let mut state = self.job.state.lock().unwrap_or_else(|e| e.into_inner());
			while matches!(*state, JobState::Pending(_) | JobState::Running) {
				state = self.job.ran.wait(state).unwrap_or_else(|e| e.into_inner());
			}
			return match *state {
				JobState::Completed => Outcome::Completed,
				JobState::Abandoned => Outcome::Abandoned,
				JobState::Pending(_) | JobState::Running => unreachable!("loop exits on terminal state"),
			};
		}
		match *self.job.state.lock().unwrap_or_else(|e| e.into_inner()) {
			JobState::Completed => Outcome::Completed,
			JobState::Abandoned => Outcome::Abandoned,
			JobState::Pending(_) | JobState::Running => unreachable!("serve_until returned on terminal state"),
		}
	}
}
