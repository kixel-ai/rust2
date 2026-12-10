//! What the `dart` and `node` runtimes share of relaying calls between a single-threaded
//! host and Rust's threads: a call from Rust waits in the host's queue as a [`Job`], and a
//! call from the host a worker runs acts as the host's thread through [`ActingGuard`].

use std::cell::Cell;
use std::mem::ManuallyDrop;
use std::sync::{Arc, Condvar, Mutex, MutexGuard};
use std::thread::LocalKey;

use crate as rt;

/// The host runtime a thread acts for, each with its own acting identity, as a thread may
/// act for one while it calls into the other.
#[derive(Clone, Copy)]
pub(crate) enum Kind {
	#[cfg(feature = "dart")]
	Dart,
	#[cfg(feature = "node")]
	Node,
}

#[cfg(feature = "dart")]
thread_local!(static DART: Cell<usize> = const { Cell::new(0) });
#[cfg(feature = "node")]
thread_local!(static NODE: Cell<usize> = const { Cell::new(0) });

impl Kind {
	fn cell(self) -> &'static LocalKey<Cell<usize>> {
		match self {
			#[cfg(feature = "dart")]
			Kind::Dart => &DART,
			#[cfg(feature = "node")]
			Kind::Node => &NODE,
		}
	}

	/// The thread this one acts as for `self`'s handles it borrows, if another: one waiting
	/// on it.
	pub(crate) fn acting(self) -> Option<usize> {
		Some(self.cell().get()).filter(|&id| id != 0)
	}
}

/// The thread this one acts as for the handles it borrows, if another: Dart's first.
pub(crate) fn acting() -> Option<usize> {
	#[cfg(feature = "dart")]
	if let Some(id) = Kind::Dart.acting() {
		return Some(id);
	}
	#[cfg(feature = "node")]
	if let Some(id) = Kind::Node.acting() {
		return Some(id);
	}
	None
}

/// Marks this thread as acting as `id` for `kind` until dropped, which restores what it
/// acted as before.
pub(crate) struct ActingGuard {
	kind: Kind,
	was: usize,
}

impl ActingGuard {
	pub(crate) fn enter(id: usize, kind: Kind) -> Self {
		Self {
			kind,
			was: kind.cell().replace(id),
		}
	}
}

impl Drop for ActingGuard {
	fn drop(&mut self) {
		self.kind.cell().set(self.was);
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

/// Where a [`Job`] is: [`Pending`](Self::Pending) with its call until the host thread
/// claims it, then [`Running`](Self::Running) until [`Completed`](Self::Completed), or
/// [`Abandoned`](Self::Abandoned) unrun once the host exited.
enum JobState {
	Pending(Run),
	Running,
	Completed,
	Abandoned,
}

/// How a [`Job`] the waiting thread waited on ended.
pub(crate) enum Outcome {
	Completed,
	Abandoned,
}

/// A call into a single-threaded host (a Dart isolate or a JavaScript thread) that another
/// thread waits on.
pub struct Job {
	state: Mutex<JobState>,
	/// The waiting thread, which the host's acts as while it runs the call.
	thread: usize,
	kind: Kind,
	/// The waiting thread, which a home's wait parks.
	waiter: std::thread::Thread,
	/// Whether the waiting thread is a home, which runs what other threads ask of its values
	/// as it waits, so a call into Rust the job makes runs on a worker instead.
	home: bool,
	/// A call into Rust the job makes, lent to the waiting thread, which is no home, to run
	/// as a Rust callback's would on its caller: what it made there, though not `Send`, and
	/// its thread locals, are its own.
	lend: Mutex<Option<Run>>,
	ran: Condvar,
}

/// The waiting thread's side of a [`Job`], which [`Self::wait`] consumes.
pub(crate) struct Submitted {
	job: Arc<Job>,
}

impl Job {
	/// A pending job of `run`, for the host's queue, and the waiting thread's side of it.
	pub(crate) fn submit(run: Run, kind: Kind) -> (Arc<Self>, Submitted) {
		let job = Arc::new(Self {
			state: Mutex::new(JobState::Pending(run)),
			thread: rt::thread(),
			kind,
			waiter: std::thread::current(),
			home: rt::Thread::homed(),
			lend: Mutex::new(None),
			ran: Condvar::new(),
		});
		let submitted = Submitted { job: job.clone() };
		(job, submitted)
	}

	fn lock(&self) -> MutexGuard<'_, JobState> {
		self.state.lock().unwrap_or_else(|e| e.into_inner())
	}

	/// Run the call on the host thread, acting as the waiting thread, then wake it: only
	/// once, and never once abandoned.
	pub(crate) fn run(&self) {
		let run = {
			let mut state = self.lock();
			match std::mem::replace(&mut *state, JobState::Running) {
				JobState::Pending(run) => run,
				ended => {
					*state = ended;
					return;
				}
			}
		};
		{
			let _acting = ActingGuard::enter(self.thread, self.kind);
			// SAFETY: the waiting thread keeps the call alive until the job ends.
			unsafe { run.run() };
		}
		self.end(JobState::Completed);
	}

	/// Whether a call into Rust the job makes is lent to its waiting thread, as it is no home.
	pub(crate) fn lends(&self) -> bool {
		!self.home
	}

	/// Lend `call`, a call into Rust the job makes, to the waiting thread, which is no home.
	///
	/// # Safety
	/// The job runs, and its host thread keeps what `call` was made of alive until it ran.
	pub(crate) unsafe fn lend(&self, call: Run) {
		// The host thread waits on each call it lends until it ran, so none is pending.
		if self
			.lend
			.lock()
			.unwrap_or_else(|e| e.into_inner())
			.replace(call)
			.is_some()
		{
			rt::fail("ffi", "a call into Rust was lent to a waiter with one pending");
		}
		// Under the lock the waiter holds until it waits, so this wakes it.
		let _state = self.lock();
		self.ran.notify_all();
	}

	/// Whether a call is lent and not yet taken.
	fn lent(&self) -> bool {
		self.lend.lock().unwrap_or_else(|e| e.into_inner()).is_some()
	}

	/// On the waiting thread, which is no home, run each call lent it until the job ends.
	fn serve(&self) {
		let mut state = self.lock();
		loop {
			let call = self.lend.lock().unwrap_or_else(|e| e.into_inner()).take();
			if let Some(call) = call {
				drop(state);
				// SAFETY: the host thread keeps it alive until it ran.
				unsafe { call.run() };
				self.idle();
				state = self.lock();
			} else if !matches!(*state, JobState::Pending(_) | JobState::Running) {
				return;
			} else {
				state = self.ran.wait(state).unwrap_or_else(|e| e.into_inner());
			}
		}
	}

	/// After a lent call, until the next or the job's end: Node's waiter spins a while, as
	/// its worker does, so a run of nested calls hands off through shared memory, while
	/// Dart's, as nothing of Dart's spins, parks at once.
	fn idle(&self) {
		match self.kind {
			#[cfg(feature = "dart")]
			Kind::Dart => {}
			#[cfg(feature = "node")]
			Kind::Node => {
				crate::node::spin(|| (self.lent() || self.outcome().is_some()).then_some(()));
			}
		}
	}

	/// Abandon the unrun call, as the host exited, and wake the waiting thread.
	pub(crate) fn abandon(&self) {
		self.end(JobState::Abandoned);
	}

	fn end(&self, state: JobState) {
		*self.lock() = state;
		self.ran.notify_all();
		self.waiter.unpark();
	}

	/// How the job ended, if it did.
	fn outcome(&self) -> Option<Outcome> {
		match *self.lock() {
			JobState::Pending(_) | JobState::Running => None,
			JobState::Completed => Some(Outcome::Completed),
			JobState::Abandoned => Some(Outcome::Abandoned),
		}
	}
}

impl Submitted {
	/// Wait until the host thread ran or abandoned the job, running meanwhile what this
	/// thread's home is asked, as the call may ask it of the values it holds, or, if this
	/// thread is no home, each call into Rust the call makes, as a Rust callback's would run
	/// on its caller.
	pub(crate) fn wait(self) -> Outcome {
		let job = &*self.job;
		match job.home {
			true => {
				rt::Thread::serve_until(|| job.outcome().is_some());
			}
			false => job.serve(),
		}
		job.outcome().expect("the job ended")
	}
}
