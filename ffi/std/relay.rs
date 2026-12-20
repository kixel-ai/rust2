//! How the `node` runtime relays calls between its single-threaded host and Rust's threads: a call from Rust waits in the host's queue as a [`Job`], and a
//! call from the host a worker runs acts as the host's thread through [`ActingGuard`].

use std::cell::Cell;
use std::marker::PhantomData;
use std::mem::ManuallyDrop;
use std::sync::{Arc, Condvar, Mutex, MutexGuard, OnceLock};
use std::time::{Duration, Instant};

use crate as rt;

thread_local! {
	static ACTING: Cell<usize> = const { Cell::new(0) };
	static ON_WAIT: Cell<Option<fn()>> = const { Cell::new(None) };
}

/// Register the current environment's drain for calls that return from a home thread.
/// Clear it on teardown, before freeing the environment.
pub fn on_wait(drain: Option<fn()>) {
	ON_WAIT.set(drain);
}

/// Run wakes queued during a home call before returning to the host.
pub(crate) fn waited() {
	if let Some(drain) = ON_WAIT.get() {
		drain();
	}
}

/// A cancellation from the host or a worker acting for it waits for the future to drop.
pub(crate) fn from_js() -> bool {
	ON_WAIT.get().is_some() || acting().is_some()
}

/// How long a worker spins for its next call, and JavaScript's thread for its call's end
/// or a task, before parking: a handoff between spinning threads costs a tenth of one
/// through a park, so a run of calls keeps both awake, while an idle one parks within this.
const SPIN: Duration = Duration::from_micros(20);

/// Spin while `f` returns none, until [`SPIN`] passed since it began.
#[inline]
pub fn spin<T>(mut f: impl FnMut() -> Option<T>) -> Option<T> {
	static PARALLEL: OnceLock<bool> = OnceLock::new();
	if !*PARALLEL.get_or_init(|| std::thread::available_parallelism().is_ok_and(|n| n.get() > 1)) {
		return f();
	}
	let start = Instant::now();
	let mut spins = 0u32;
	loop {
		if let Some(v) = f() {
			return Some(v);
		}
		spins = spins.wrapping_add(1);
		// The clock costs a few dozen spins, so it is read once in 64.
		if spins.is_multiple_of(64) && start.elapsed() >= SPIN {
			return None;
		}
		std::hint::spin_loop();
	}
}

/// The thread this one acts as for the handles it borrows, if another: one waiting on it.
pub(crate) fn acting() -> Option<usize> {
	Some(ACTING.get()).filter(|&id| id != 0)
}

/// Marks this thread as acting as `id` until dropped, which restores what it acted as before.
pub struct ActingGuard {
	was: usize,
	local: PhantomData<*mut ()>,
}

impl ActingGuard {
	/// Use the thread identity of a waiting caller.
	///
	/// # Safety
	/// No other thread may act as `id` until this guard is dropped on this thread.
	pub unsafe fn enter(id: usize) -> Self {
		Self {
			was: ACTING.replace(id),
			local: PhantomData,
		}
	}
}

impl Drop for ActingGuard {
	fn drop(&mut self) {
		ACTING.set(self.was);
	}
}

/// A closure another thread calls once, erased to a function and its data rather than a
/// `dyn FnOnce`, whose vtable would compile an unused shim of every call's closure.
pub struct Run {
	call: unsafe fn(*mut ()),
	data: *mut (),
}

// SAFETY: the thread that made it waits until it ran.
unsafe impl Send for Run {}

impl Run {
	/// # Safety
	/// `f` may run on the receiving thread. Its address stays valid until the call
	/// completes or is abandoned, and it is not otherwise called or dropped.
	pub unsafe fn new<F: FnOnce()>(f: &mut ManuallyDrop<F>) -> Self {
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
	pub unsafe fn run(self) {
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
pub enum Outcome {
	Completed,
	Abandoned,
}

/// A call into a single-threaded host (a JavaScript thread) that another
/// thread waits on.
pub struct Job {
	state: Mutex<JobState>,
	/// The waiting thread, which the host's acts as while it runs the call.
	thread: usize,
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
pub struct Submitted {
	job: Arc<Job>,
	local: PhantomData<*mut ()>,
}

impl Job {
	/// A pending job of `run`, for the host's queue, and the waiting thread's side of it.
	///
	/// # Safety
	/// The submitting thread must wait on the returned submission while the host
	/// acts on its behalf. Only the designated host may run the job.
	pub unsafe fn submit(run: Run) -> (Arc<Self>, Submitted) {
		let job = Arc::new(Self {
			state: Mutex::new(JobState::Pending(run)),
			thread: rt::thread(),
			waiter: std::thread::current(),
			home: rt::Thread::homed(),
			lend: Mutex::new(None),
			ran: Condvar::new(),
		});
		let submitted = Submitted {
			job: job.clone(),
			local: PhantomData,
		};
		(job, submitted)
	}

	fn lock(&self) -> MutexGuard<'_, JobState> {
		self.state.lock().unwrap_or_else(|e| e.into_inner())
	}

	/// Run the call on the host thread, acting as the waiting thread, then wake it: only
	/// once, and never once abandoned.
	pub fn run(&self) {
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
			// SAFETY: the submitter waits while the host serves this job.
			let _acting = unsafe { ActingGuard::enter(self.thread) };
			// SAFETY: the waiting thread keeps the call alive until the job ends.
			unsafe { run.run() };
		}
		self.end(JobState::Completed);
	}

	/// Whether a call into Rust the job makes is lent to its waiting thread, as it is no home.
	pub fn lends(&self) -> bool {
		!self.home
	}

	/// Lend `call`, a call into Rust the job makes, to the waiting thread, which is no home.
	///
	/// # Safety
	/// The job runs, and its host thread keeps what `call` was made of alive until it ran.
	pub unsafe fn lend(&self, call: Run) {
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

	/// After a lent call, until the next or the job's end: the waiter spins a while, as
	/// Node's worker does, so a run of nested calls hands off through shared memory.
	fn idle(&self) {
		spin(|| (self.lent() || self.outcome().is_some()).then_some(()));
	}

	/// Abandon the unrun call, as the host exited, and wake the waiting thread.
	pub fn abandon(&self) {
		self.end(JobState::Abandoned);
	}

	fn end(&self, state: JobState) {
		let mut current = self.lock();
		// A waiter owns the closure until completion. Abandoning a running job
		// would let its waiter free that closure while the host still uses it.
		if matches!(state, JobState::Abandoned) && !matches!(*current, JobState::Pending(_)) {
			return;
		}
		*current = state;
		drop(current);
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
	pub fn wait(self) -> Outcome {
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

#[cfg(test)]
mod test;
