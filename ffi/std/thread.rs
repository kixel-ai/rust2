//! The threads values that are not `Send` stay on. Such a value, an object or a future,
//! records the thread that made it, which alone borrows, polls, moves, or drops it: a use
//! on another thread fails its check, and a free there queues the drop to its thread,
//! which runs it at its next check, when it exits, or at once if it waits for work. One
//! freed once its thread exited leaks, saying so, as nothing may drop it. A binding whose
//! thread runs a loop, as a Python event loop or a C++ executor, gives the thread a
//! [`Wake`], which schedules a drain on that loop so a free reaches an idle thread.
//!
//! A home is a thread Rust owns, for a binding with no thread of its own that stays put,
//! as a goroutine moves between threads: a call it makes on a value a
//! home owns runs there while the caller waits, so the value never leaves its thread. The
//! call acts as its caller for the handles it borrows, as the caller would if it ran the
//! call itself, and a home waiting on a call it made acts as another meanwhile, as whatever
//! runs that call acts as the home.
//!
//! The runtime compiles this beside `lib.rs`, and `ffi/tests/thread.rs` under loom, each
//! with its own locks, atomics, `Arc`, and threads.

use std::cell::{Cell, OnceCell};
use std::mem::{ManuallyDrop, MaybeUninit};
use std::panic::AssertUnwindSafe;

use super::{
	Arc, AtomicBool, Carry, Mutex, MutexGuard, OnceLock, Ordering, Stand, StaticMutex, Status, exiting, fail, os,
};

/// A thread values that are not `Send` stay on.
pub struct Thread {
	/// Set while `jobs` holds one, so a check on the thread finds it with a load.
	pending: AtomicBool,
	jobs: Mutex<Jobs>,
	/// A home's thread, which parks for a job, unparked as one is queued.
	parked: OnceLock<os::Thread>,
	/// Whether it is a home, which runs a call from any thread.
	home: bool,
}

/// What other threads left a thread to run.
struct Jobs {
	queue: std::collections::VecDeque<Job>,
	/// Whether the thread exited, so that nothing queued runs.
	gone: bool,
	/// Called, from the thread that queues, as the queue goes from empty to not.
	wake: Option<Wake>,
}

/// What schedules a drain of a thread's queue on the loop it runs, from any thread:
/// [`Thread::drain_here`] there does it.
pub type Wake = Arc<dyn Fn() + Send + Sync>;

enum Job {
	Drop(Dropped),
	/// A call another thread waits on, on a home.
	Run(Run),
}

// SAFETY: a job runs on the thread it is queued for alone, which its maker ensures.
unsafe impl Send for Job {}

/// A value that is not `Send`, freed elsewhere, to drop on its own thread: erased, and
/// with the record of its thread, which it keeps alive until it drops.
pub struct Dropped {
	data: *mut (),
	drop: unsafe fn(*mut ()),
	what: &'static str,
	owner: Arc<Thread>,
}

impl Dropped {
	/// `value`, `what` a leak names, to drop on `owner`'s thread.
	///
	/// # Safety
	/// `value` is `owner`'s: it may move to another thread only to drop there.
	pub unsafe fn new<T>(value: T, owner: Arc<Thread>, what: &'static str) -> Self {
		unsafe fn drop_box<T>(data: *mut ()) {
			// SAFETY: `new` boxed it, and it drops once.
			drop(unsafe { Box::from_raw(data.cast::<T>()) });
		}
		Self {
			data: Box::into_raw(Box::new(value)).cast(),
			drop: drop_box::<T>,
			what,
			owner,
		}
	}

	/// Queue it to its thread, or leak it, saying so, if that exited: whether it queued.
	pub fn send(self) -> bool {
		// Kept until the push returns, so its thread may run the drop first: then this is
		// the last record, which lets the home go idle.
		let owner = self.owner.clone();
		let queued = match owner.push(Job::Drop(self)) {
			Ok(()) => true,
			Err(Job::Drop(dropped)) => {
				eprintln!(
					"rust2-ffi: {} leaks: it is not Send, and its thread exited before it was freed",
					dropped.what
				);
				false
			}
			Err(_) => unreachable!("a push returns the job it was given"),
		};
		Thread::let_go(owner);
		queued
	}
}

/// A call lent to a home, which another thread waits on.
struct Run {
	call: unsafe fn(*mut ()),
	data: *mut (),
	done: *const Done,
	/// The waiting thread's [`super::thread`] id, which the home acts as while it runs the call.
	caller: usize,
}

/// What a thread waiting on a call it lent a home waits for.
struct Done {
	ran: AtomicBool,
	waiter: os::Thread,
	/// The status holder the call left, as its status reaches the waiting thread.
	holder: Carry,
	/// The [`Raised`] the call unwound with, if any, which unwinds on in the waiting thread:
	/// written before `ran`, and read once it is, as `run`'s result is.
	raised: std::cell::UnsafeCell<Option<Box<dyn std::any::Any + Send>>>,
}

/// What a binding's failed check unwinds with, as a Kotlin closure's does: out of a call a
/// home runs for another thread, it unwinds on in that thread, which waits below the call and
/// throws it to the binding's caller. Any other panic on a home aborts there at once.
pub struct Raised(pub Box<dyn std::any::Any + Send>);

impl Job {
	fn run(self) {
		match self {
			// SAFETY: queued for this thread, which owns it.
			Job::Drop(dropped) => unsafe { (dropped.drop)(dropped.data) },
			Job::Run(run) => {
				let was = ACTING.with(|acting| acting.replace(run.caller));
				let carried = CARRIES.with(|carries| carries.replace(true));
				// SAFETY: the waiting thread keeps the call alive until `ran`.
				let ran = std::panic::catch_unwind(AssertUnwindSafe(|| unsafe { (run.call)(run.data) }));
				CARRIES.with(|carries| carries.set(carried));
				ACTING.with(|acting| acting.set(was));
				// SAFETY: as above; once `ran`, the waiter may return, so it is read first.
				let done = unsafe { &*run.done };
				if let Err(payload) = ran {
					// A panic would leave the waiting thread waiting forever, so it aborts, as
					// one through the C ABI does; a failed check unwinds on in the waiter.
					if !payload.is::<Raised>() {
						fail("a home", "a call panicked");
					}
					// SAFETY: the waiter reads it only once `ran`, which is set below.
					unsafe { *done.raised.get() = Some(payload) };
				}
				let waiter = done.waiter.clone();
				done.holder.keep();
				done.ran.store(true, Ordering::Release);
				waiter.unpark();
			}
		}
	}
}

/// The record of the thread it is a field of, until the thread exits, then empty, and
/// whether a value made here since [`Thread::made`] last looked asked for it.
struct Here(OnceCell<Arc<Thread>>, Cell<bool>);

impl Drop for Here {
	fn drop(&mut self) {
		if let Some(thread) = self.0.take() {
			// A process exiting may have ended a thread holding this one's queue lock, or one
			// a queued drop or the binding's wake would take: what was queued goes with the
			// process, which runs no binding's code meanwhile.
			if exiting() {
				std::mem::forget(thread);
			} else {
				thread.exit();
			}
		}
		// After what was queued ran, as that may use the borrows that stay on this thread.
		super::exit_thread();
	}
}

thread_local!(static HERE: Here = const { Here(OnceCell::new(), Cell::new(false)) });

// The id a home acts as, if not its own: its caller's in a call it runs, or a stand-in while
// it waits on a call it made.
thread_local!(static ACTING: Cell<usize> = const { Cell::new(0) });

// Whether this home runs a call another thread waits on, which carries a [`Raised`] back.
thread_local!(static CARRIES: Cell<bool> = const { Cell::new(false) });

/// The [`super::thread`] id this thread acts as for the handles it borrows, if a home acts
/// as another: the caller of a call it runs, or a stand-in while it waits on a call it made,
/// which acts as the home.
#[inline]
pub fn acting() -> Option<usize> {
	ACTING.try_with(Cell::get).ok().filter(|&id| id != 0)
}

/// Act as `id`, as a home running a call for the thread `id` does, until acting as another,
/// and return what this thread acted as before, 0 for itself: for tests of what a borrow
/// under another thread's id may do.
#[cfg(test)]
pub fn act(id: usize) -> usize {
	ACTING.with(|acting| acting.replace(id))
}

/// The homes no value lives on, idle until a call takes one.
static IDLE: StaticMutex<Vec<Arc<Thread>>> = StaticMutex::new(Vec::new());

impl Thread {
	fn new(home: bool, gone: bool) -> Self {
		Self {
			pending: AtomicBool::new(false),
			jobs: Mutex::new(Jobs {
				queue: std::collections::VecDeque::new(),
				gone,
				wake: None,
			}),
			parked: OnceLock::new(),
			home,
		}
	}

	/// This thread's record, which a value it makes keeps. A thread past its thread locals'
	/// teardown has one that is gone, so a value it makes is used nowhere and leaks.
	pub fn here() -> Arc<Thread> {
		let _ = HERE.try_with(|here| here.1.set(true));
		Self::record()
	}

	/// This thread's record, as [`Self::here`], if it is a home: none on any other thread.
	pub(crate) fn home_here() -> Option<Arc<Thread>> {
		Self::record().home.then(Self::here)
	}

	/// This thread's record, as [`Self::here`] without noting a value made.
	fn record() -> Arc<Thread> {
		HERE.try_with(|here| here.0.get_or_init(|| Arc::new(Self::new(false, false))).clone())
			.unwrap_or_else(|_| Arc::new(Self::new(false, true)))
	}

	/// Whether this thread made a value that is not `Send` since this last asked: a binding
	/// whose thread runs a loop then gives it a [`Wake`] for the loop running.
	#[inline]
	pub fn made() -> bool {
		HERE.try_with(|here| here.1.replace(false)).unwrap_or(false)
	}

	/// Have each free elsewhere of a value of this thread call `wake` as it queues the
	/// first drop since the last drain, in place of any earlier one: the thread's loop
	/// then drains, though it calls nothing. A drop already queued wakes it at once, as
	/// no earlier wake may have scheduled its drain.
	pub fn wake_here(wake: Wake) {
		let thread = Self::record();
		let mut jobs = thread.lock();
		let now = thread.pending.load(Ordering::Relaxed).then(|| wake.clone());
		let old = jobs.wake.replace(wake);
		drop(jobs);
		// Outside the lock, as a foreign drop or wake may take its own.
		drop(old);
		if let Some(wake) = now {
			wake();
		}
	}

	/// Run what other threads queued for this thread, if any: what a [`Wake`] schedules.
	pub fn drain_here() {
		Self::drained_here();
	}

	/// [`Self::drain_here`], and whether it ran any.
	pub fn drained_here() -> bool {
		HERE.try_with(|here| match here.0.get() {
			Some(thread) if thread.pending.load(Ordering::Acquire) => {
				thread.drain();
				true
			}
			_ => false,
		})
		.unwrap_or(false)
	}

	/// Have this thread's record drop in its thread locals' teardown, so its id is marked
	/// exited then.
	pub(crate) fn watch_exit() {
		let _ = HERE.try_with(|_| ());
	}

	/// Whether this is its thread.
	pub fn is_here(&self) -> bool {
		HERE.try_with(|here| here.0.get().is_some_and(|thread| std::ptr::eq(&**thread, self)))
			.unwrap_or(false)
	}

	/// Whether this is its thread, so a value of it may be used, after dropping what other
	/// threads freed of it meanwhile.
	#[inline]
	pub fn own(&self) -> Result<(), Status> {
		if !self.is_here() {
			return Err(Status::NotSend);
		}
		if self.pending.load(Ordering::Acquire) {
			self.drain();
		}
		Ok(())
	}

	/// Whether it is a home on another thread, which a call on its values runs on.
	pub fn away(&self) -> bool {
		self.home && !self.is_here()
	}

	/// Hold its queue's lock for good, as a thread ended holding it would: for a test of
	/// what then still runs.
	#[cfg(test)]
	pub fn jam(&self) {
		std::mem::forget(self.lock());
	}

	fn lock(&self) -> MutexGuard<'_, Jobs> {
		self.jobs.lock().unwrap_or_else(|e| e.into_inner())
	}

	/// Queue `job` for this thread, telling it, unless it exited.
	fn push(&self, job: Job) -> Result<(), Job> {
		let mut jobs = self.lock();
		if jobs.gone {
			return Err(job);
		}
		jobs.queue.push_back(job);
		let first = !self.pending.swap(true, Ordering::Release);
		let wake = jobs.wake.clone().filter(|_| first);
		drop(jobs);
		if let Some(thread) = self.parked.get() {
			thread.unpark();
		}
		// Outside the lock, as it calls into the binding.
		if let Some(wake) = wake {
			wake();
		}
		Ok(())
	}

	/// Run what other threads queued for this one, on it: one at a time, so a job waiting
	/// on a later one, as a binding's close in a callback may on a close queued after it,
	/// runs that one through a drain of its own.
	#[cold]
	fn drain(&self) {
		loop {
			let job = {
				let mut jobs = self.lock();
				match jobs.queue.pop_front() {
					Some(job) => job,
					None => {
						self.pending.store(false, Ordering::Relaxed);
						return;
					}
				}
			};
			job.run();
		}
	}

	/// The thread exited: drop what was queued, and what those drops queue in turn, as a
	/// future's drop does its borrowed value's, then leak what is freed later.
	fn exit(&self) {
		loop {
			let queue = {
				let mut jobs = self.lock();
				if jobs.queue.is_empty() {
					jobs.gone = true;
					let wake = jobs.wake.take();
					drop(jobs);
					drop(wake);
					return;
				}
				std::mem::take(&mut jobs.queue)
			};
			queue.into_iter().for_each(Job::run);
		}
	}

	/// A home no value lives on: an idle one, or a new thread. [`Self::release`] gives it
	/// back once the call that took it returns.
	pub fn home() -> Arc<Thread> {
		if let Some(home) = IDLE.lock().unwrap_or_else(|e| e.into_inner()).pop() {
			return home;
		}
		let home = Arc::new(Self::new(true, false));
		let serving = home.clone();
		let spawned = os::Builder::new()
			.name("rust2-ffi home".to_string())
			.spawn(move || Self::serve(serving));
		match spawned {
			// Set before the home is returned, so every push to it finds its thread to
			// unpark: one set by the home's own thread could land after a push that missed
			// it, and the home, missing the push's pending flag in turn, would park for good.
			Ok(spawned) => {
				let _ = home.parked.set(spawned.thread().clone());
			}
			Err(_) => fail("a home", "its thread could not be spawned"),
		}
		home
	}

	/// Give back a home [`Self::home`] took: idle at once if no value lives on it, else
	/// once the last that does is dropped.
	pub fn release(home: Arc<Thread>) {
		// The home's own thread holds the other count. A greater one may be another
		// thread's for a moment, so the home sees for itself once this lets go.
		match Arc::strong_count(&home) {
			2 => IDLE.lock().unwrap_or_else(|e| e.into_inner()).push(home),
			_ => Self::let_go(home),
		}
	}

	/// Drop `this`, a record of a thread, waking it if it is a home, which then sees
	/// whether any value still lives on it: no count another thread holds for a moment
	/// keeps it from going idle.
	pub fn let_go(this: Arc<Thread>) {
		let parked = this.home.then(|| this.parked.get().cloned()).flatten();
		drop(this);
		if let Some(thread) = parked {
			thread.unpark();
		}
	}

	/// A home's thread: run each job queued for it, forever. Idle with no value living on
	/// it, which a value's record would count.
	fn serve(this: Arc<Self>) {
		let me: *const Self = &*this;
		HERE.with(|here| {
			let _ = here.0.set(this);
		});
		// SAFETY: this thread's record holds it for as long as the thread runs, which is forever.
		let me = unsafe { &*me };
		loop {
			if me.pending.load(Ordering::Acquire) {
				me.drain();
			}
			// Each wake, as by a record let go, checks whether the last record is its own.
			// None other appears while it is: no value nor caller holds one, nor `IDLE`.
			HERE.with(|here| {
				let record = here.0.get().expect("a home's record is set");
				if Arc::strong_count(record) == 1 {
					IDLE.lock().unwrap_or_else(|e| e.into_inner()).push(record.clone());
				}
			});
			if !me.pending.load(Ordering::Acquire) {
				os::park();
			}
		}
	}

	/// This thread's record, if it is a home.
	fn serving() -> Option<Arc<Thread>> {
		HERE.try_with(|here| here.0.get().filter(|thread| thread.home).cloned())
			.ok()
			.flatten()
	}

	/// Wait until `done`, running each job queued for `home`, this thread, meanwhile:
	/// whatever makes `done` true then unparks it. The call waited on acts as this thread,
	/// so what runs here meanwhile acts as another: a stand-in, or a call's own caller.
	fn wait_serving(home: &Thread, done: impl Fn() -> bool) {
		let stand = Stand::default();
		let was = ACTING.with(|acting| acting.replace(stand.id()));
		while !done() {
			match home.pending.load(Ordering::Acquire) {
				true => home.drain(),
				false => os::park(),
			}
		}
		ACTING.with(|acting| acting.set(was));
	}

	/// Whether this thread is a home running a call another thread waits on: a [`Raised`]
	/// unwinding out of it unwinds on in that thread, which a binding with no frame of its
	/// own below on this one reads as somewhere to throw it.
	pub fn carries() -> bool {
		CARRIES.try_with(Cell::get).unwrap_or(false)
	}

	/// Whether this thread is a home.
	pub fn homed() -> bool {
		HERE.try_with(|here| here.0.get().is_some_and(|thread| thread.home))
			.unwrap_or(false)
	}

	/// Wait until `done`, running each call queued meanwhile if this thread is a home, as one
	/// a call it waits on makes may be: false at once if it is none, to wait as it would.
	/// Whatever makes `done` true then unparks this thread.
	pub fn serve_until(done: impl Fn() -> bool) -> bool {
		let Some(home) = Self::serving() else {
			return false;
		};
		Self::wait_serving(&home, done);
		true
	}

	/// Run `f` on a home no value lives on, which this thread waits for, then give the home
	/// back, as [`Self::release`] does, however `f` ends.
	///
	/// # Safety
	/// What `f` captures may be used on the home's thread while this waits.
	pub unsafe fn on_home<R>(f: impl FnOnce() -> R) -> R {
		struct Taken(Option<Arc<Thread>>);
		impl Drop for Taken {
			fn drop(&mut self) {
				if let Some(home) = self.0.take() {
					Thread::release(home);
				}
			}
		}
		let taken = Taken(Some(Self::home()));
		let home = taken.0.as_deref().expect("taken until dropped");
		// SAFETY: a home, and the caller's contract.
		unsafe { home.run(f) }
	}

	/// Run `f` on this home's thread, which this one waits for: at once if this is it. A
	/// [`Raised`] unwinding out of `f` there unwinds on here.
	///
	/// # Safety
	/// It is a home, and what `f` captures may be used on its thread while this waits.
	pub unsafe fn run<R>(&self, f: impl FnOnce() -> R) -> R {
		if self.is_here() {
			return f();
		}
		let mut out = MaybeUninit::uninit();
		let mut call = ManuallyDrop::new(|| {
			out.write(f());
		});
		unsafe fn invoke<F: FnOnce()>(data: *mut ()) {
			// SAFETY: `run`'s caller waits until it ran, once.
			unsafe { ManuallyDrop::take(&mut *data.cast::<ManuallyDrop<F>>())() }
		}
		fn invoker<F: FnOnce()>(_: &ManuallyDrop<F>) -> unsafe fn(*mut ()) {
			invoke::<F>
		}
		let done = Done {
			ran: AtomicBool::new(false),
			waiter: os::current(),
			holder: Carry::new(),
			raised: std::cell::UnsafeCell::new(None),
		};
		let run = Run {
			call: invoker(&call),
			data: std::ptr::from_mut(&mut call).cast(),
			done: &done,
			caller: super::thread(),
		};
		if self.push(Job::Run(run)).is_err() {
			fail("a home", "its thread exited");
		}
		let ran = || done.ran.load(Ordering::Acquire);
		// A home waiting on another runs each call queued for it meanwhile, as one the call
		// it waits on makes back may be, so two homes calling each other never both wait.
		match Self::serving() {
			Some(home) => Self::wait_serving(&home, ran),
			None => {
				while !ran() {
					os::park();
				}
				// What the home queued meanwhile for the JavaScript thread waiting, such as a
				// wake, runs before the call returns, as it would have on that thread.
				#[cfg(feature = "node")]
				crate::relay::waited();
			}
		}
		done.holder.give();
		if let Some(raised) = done.raised.into_inner() {
			std::panic::resume_unwind(raised);
		}
		// SAFETY: it ran, writing `out`.
		unsafe { out.assume_init() }
	}
}
