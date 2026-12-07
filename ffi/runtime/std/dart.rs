//! The runtime the `dart` feature builds for `dart/<prefix>.dart`: what an isolate needs
//! of Rust that `dart:ffi` lacks.
//!
//! A wake and a dropped waker each reach the isolate as an integer posted to its port,
//! which never blocks and which a port closed with its isolate drops. Dart runs code only
//! on the thread in its isolate, so a call into Dart from any other thread, and the drop of
//! an implementation there, waits in the isolate's queue for it to run: from its event
//! loop, which the port tells of each, or, while it waits in a call from Dart, from that
//! wait. A call waits so only while Rust holds an implementation, a closure, or a lent
//! reader of the isolate, any of which another thread may call: then it runs on a worker
//! thread.

use std::cell::Cell;
use std::collections::{HashMap, VecDeque};
use std::ffi::{CStr, c_char, c_void};
use std::mem::{ManuallyDrop, MaybeUninit};
use std::panic::AssertUnwindSafe;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, Condvar, Mutex, MutexGuard, OnceLock};

use crate as rt;

/// What an integer posted to an isolate's port asks, in its low two bits.
const WAKE: i64 = 0;
const DROP: i64 = 1;
const RUN: i64 = 2;

/// What Rust calls of Dart's API.
struct Api {
	post: unsafe extern "C" fn(i64, i64) -> bool,
	isolate: unsafe extern "C" fn() -> *mut c_void,
	finalizable: unsafe extern "C" fn(*mut c_void, *mut c_void, isize, Finalize) -> *mut c_void,
	unfinalize: unsafe extern "C" fn(*mut c_void, *mut c_void),
	native_port: unsafe extern "C" fn(*const c_char, Handler, bool) -> i64,
	close_native_port: unsafe extern "C" fn(i64) -> bool,
	send_port: unsafe extern "C" fn(i64) -> *mut c_void,
}

/// What a native port calls with each message posted to it, on a thread of Dart's pool:
/// the port, then the message, a `Dart_CObject`.
type Handler = unsafe extern "C" fn(i64, *mut c_void);

/// What the garbage collector calls with a handle once the Dart object owning it is
/// unreachable, with no current isolate: the isolate group's data, then the handle.
pub type Finalize = unsafe extern "C" fn(*mut c_void, *mut c_void);

static API: OnceLock<Api> = OnceLock::new();

fn api() -> &'static Api {
	API.get()
		.unwrap_or_else(|| rt::fail("dart", "Dart's API is not initialized"))
}

/// `NativeApi.initializeApiDLData`'s table, as `dart_api_dl.c` reads it.
#[repr(C)]
struct Table {
	major: i32,
	minor: i32,
	functions: *const Entry,
}

#[repr(C)]
struct Entry {
	name: *const c_char,
	function: *const c_void,
}

/// Find what Rust calls of Dart's API in `NativeApi.initializeApiDLData`, returning
/// whether its major version is the 2 this was written against.
///
/// # Safety
/// `data` is `NativeApi.initializeApiDLData`.
pub unsafe fn init(data: *const c_void) -> bool {
	// SAFETY: the caller's contract.
	let table = unsafe { &*data.cast::<Table>() };
	if table.major != 2 {
		return false;
	}
	let find = |name: &CStr| {
		let mut entry = table.functions;
		loop {
			// SAFETY: the table ends at an entry with a null name.
			let e = unsafe { &*entry };
			if e.name.is_null() {
				return None;
			}
			// SAFETY: as above, each name is a C string.
			if unsafe { CStr::from_ptr(e.name) } == name {
				return Some(e.function);
			}
			// SAFETY: as above.
			entry = unsafe { entry.add(1) };
		}
	};
	let (
		Some(post),
		Some(isolate),
		Some(finalizable),
		Some(unfinalize),
		Some(native_port),
		Some(close_native_port),
		Some(send_port),
	) = (
		find(c"Dart_PostInteger"),
		find(c"Dart_CurrentIsolate"),
		find(c"Dart_NewFinalizableHandle"),
		find(c"Dart_DeleteFinalizableHandle"),
		find(c"Dart_NewNativePort"),
		find(c"Dart_CloseNativePort"),
		find(c"Dart_NewSendPort"),
	)
	else {
		return false;
	};
	// SAFETY: Dart's API declares them so.
	let _ = API.set(unsafe {
		Api {
			post: std::mem::transmute::<*const c_void, unsafe extern "C" fn(i64, i64) -> bool>(post),
			isolate: std::mem::transmute::<*const c_void, unsafe extern "C" fn() -> *mut c_void>(isolate),
			finalizable: std::mem::transmute::<
				*const c_void,
				unsafe extern "C" fn(*mut c_void, *mut c_void, isize, Finalize) -> *mut c_void,
			>(finalizable),
			unfinalize: std::mem::transmute::<*const c_void, unsafe extern "C" fn(*mut c_void, *mut c_void)>(
				unfinalize,
			),
			native_port: std::mem::transmute::<*const c_void, unsafe extern "C" fn(*const c_char, Handler, bool) -> i64>(
				native_port,
			),
			close_native_port: std::mem::transmute::<*const c_void, unsafe extern "C" fn(i64) -> bool>(
				close_native_port,
			),
			send_port: std::mem::transmute::<*const c_void, unsafe extern "C" fn(i64) -> *mut c_void>(send_port),
		}
	});
	true
}

/// Make the garbage collector call `finalize` with `raw` once `object` is unreachable,
/// unless [`disown`] comes first: what lets Dart own `raw`, for a fraction of what a
/// `NativeFinalizer` that `close` detaches costs.
///
/// # Safety
/// Called from Dart in its isolate, with `object` a handle of the Dart object.
pub unsafe fn own(object: *mut c_void, raw: *mut c_void, finalize: Finalize) -> *mut c_void {
	// SAFETY: the caller's contract.
	let own = unsafe { (api().finalizable)(object, raw, 0, finalize) };
	if own.is_null() {
		rt::fail("dart", "Dart made no finalizable handle");
	}
	own
}

/// Take back what [`own`] gave the garbage collector, which then never finalizes it.
///
/// # Safety
/// Called from Dart in its isolate, once for `own`, which [`own`] made of `object`, a
/// handle of the same Dart object.
pub unsafe fn disown(own: *mut c_void, object: *mut c_void) {
	// SAFETY: the caller's contract.
	unsafe { (api().unfinalize)(own, object) }
}

/// The slots of a nursery of `len` objects, which Dart fills: `len`, then each object's
/// handle, then the C function freeing it, the handle null while the slot is out. Once the
/// garbage collector finds `object`, the nursery, unreachable, as when its isolate exits,
/// each handle still in a slot is freed.
///
/// # Safety
/// Called from Dart in its isolate, with `object` a handle of the Dart object, which writes
/// only handles the function beside each frees, and only while reachable.
pub unsafe fn nursery(object: *mut c_void, len: usize) -> *mut *mut c_void {
	unsafe extern "C" fn finalize(_: *mut c_void, slots: *mut c_void) {
		let slots = slots.cast::<*mut c_void>();
		// SAFETY: `nursery` made `slots`, whose first word is its length.
		let len = unsafe { *slots } as usize;
		// SAFETY: as above, nothing writes it once the nursery is unreachable.
		let slots = unsafe { Box::from_raw(std::ptr::slice_from_raw_parts_mut(slots, 1 + 2 * len)) };
		for i in 0..len {
			let raw = slots[1 + i];
			if !raw.is_null() {
				// SAFETY: Dart's contract: each handle beside the function that frees it.
				let free = unsafe {
					std::mem::transmute::<*mut c_void, unsafe extern "C" fn(*mut c_void)>(slots[1 + len + i])
				};
				// SAFETY: as above, and this frees each at most once, as no Dart object owns it.
				unsafe { free(raw) };
			}
		}
	}
	let mut slots = vec![std::ptr::null_mut::<c_void>(); 1 + 2 * len].into_boxed_slice();
	slots[0] = len as *mut c_void;
	let slots = Box::into_raw(slots).cast::<*mut c_void>();
	// SAFETY: the caller's contract.
	unsafe { own(object, slots.cast(), finalize) };
	slots
}

/// An isolate: its port, and the calls into it other threads wait on. One lives for each
/// isolate that loads the library, and is never freed, since what Rust holds of the
/// isolate, and a finalizer the garbage collector runs after it exited, may still use it.
pub struct Home {
	port: i64,
	isolate: usize,
	/// The native port the isolate's exit listener posts to, which [`exited`] closes.
	exit: i64,
	/// Whether the isolate exited: nothing queued then or later runs.
	exited: AtomicBool,
	/// What tells Dart, on its thread, that Rust dropped the implementation of a token.
	dropped: unsafe extern "C" fn(i64),
	/// How many relays Rust holds: the implementations, closures, and lent readers of the
	/// isolate it may call from another thread.
	relays: AtomicUsize,
	tasks: Mutex<VecDeque<Task>>,
	ready: Condvar,
	/// Dart's half of each future that has yet to settle, by its address.
	futures: Mutex<HashMap<usize, Pending>>,
}

/// The isolate the calling thread is in, whose port is `port` and which `dropped` tells
/// of each implementation Rust drops on its thread.
///
/// # Safety
/// A call from Dart, after [`init`], whose `port` is the isolate's: `dropped` may be called
/// on the isolate's thread with the token of any implementation the isolate gives Rust.
pub unsafe fn home(port: i64, dropped: unsafe extern "C" fn(i64)) -> &'static Home {
	// SAFETY: the caller's contract.
	let isolate = unsafe { (api().isolate)() } as usize;
	// SAFETY: Dart's API may be called from any thread, and `exited` takes any message.
	let exit = unsafe { (api().native_port)(c"rust2-ffi isolate exit".as_ptr(), exited, false) };
	if exit == 0 {
		rt::fail("dart", "Dart made no native port");
	}
	let home: &'static Home = Box::leak(Box::new(Home {
		port,
		isolate,
		exit,
		exited: AtomicBool::new(false),
		dropped,
		relays: AtomicUsize::new(0),
		tasks: Mutex::default(),
		ready: Condvar::new(),
		futures: Mutex::default(),
	}));
	// No two live isolates share an address, so a home listed at this one's is of an isolate
	// that exited before its exit listener ran: abandon what waits on it now. It stays listed
	// for [`exited`] to close its port.
	let stale: Vec<&'static Home> = {
		let mut exits = EXITS.lock().unwrap_or_else(|e| e.into_inner());
		let stale = exits.iter().copied().filter(|h| h.isolate == isolate).collect();
		exits.push(home);
		stale
	};
	for h in stale {
		h.exited.store(true, Ordering::SeqCst);
		h.abandon();
	}
	home
}

/// The homes of isolates yet to exit, which [`exited`] finds by their exit's port.
static EXITS: Mutex<Vec<&'static Home>> = Mutex::new(Vec::new());

/// The send port of `home`'s exit, for the isolate to pass `Isolate.addOnExitListener`:
/// once it exits, what is queued for it, and all queued later, is abandoned, and a call
/// waiting on it fails rather than wait on.
///
/// # Safety
/// Called from Dart in `home`'s isolate, which returns the handle to Dart.
pub unsafe fn exit_port(home: &Home) -> *mut c_void {
	// SAFETY: the caller's contract: in an isolate, inside a call's handle scope.
	unsafe { (api().send_port)(home.exit) }
}

/// An exit listener's message, as its isolate exits.
unsafe extern "C" fn exited(port: i64, _: *mut c_void) {
	let home = {
		let mut exits = EXITS.lock().unwrap_or_else(|e| e.into_inner());
		let Some(at) = exits.iter().position(|home| home.exit == port) else {
			return;
		};
		// Under the lock, so a later isolate at its address finds it listed or exited.
		exits[at].exited.store(true, Ordering::SeqCst);
		exits.swap_remove(at)
	};
	home.abandon();
	// Only the exit listener guarantees Dart will never use any of these raw handles again.
	let futures = std::mem::take(&mut *home.futures());
	for Pending { foreign, abandon } in futures.into_values() {
		let waker = foreign.waker().take();
		drop(waker);
		if let Some((data, release)) = abandon {
			// SAFETY: Dart exited without settling this future, so its wrapper half is live.
			unsafe { release(data.get()) };
		}
	}
	// SAFETY: the port is this home's, closed once; Dart defers its handler's deletion until
	// this returns.
	unsafe { (api().close_native_port)(port) };
}

/// What the isolate runs on its thread for another.
enum Task {
	/// A call into Dart another thread waits on.
	Call(Arc<Job>),
	/// An implementation of this token Rust dropped, which nothing waits on, since the
	/// garbage collector's free may drop it on a thread it holds.
	Drop(i64),
}

impl Home {
	fn post(&self, message: i64) -> bool {
		// SAFETY: Dart may be posted to from any thread.
		unsafe { (api().post)(self.port, message) }
	}

	/// Whether the calling thread is in this isolate, so it may call into Dart, never in a
	/// finalizer the garbage collector runs there with no current isolate. In a call from
	/// Dart that [`Inside`] marks, only if it marks this home, which a later isolate reusing
	/// an exited one's address never is. In one it doesn't, such as a buffer's free, only if
	/// this home has not exited, which [`home`] marks before the later isolate runs any of
	/// the library.
	fn here(&self) -> bool {
		let inside = HERE.get();
		(std::ptr::eq(inside, self) || (inside.is_null() && !self.exited.load(Ordering::SeqCst)))
			// SAFETY: Dart's API may be called from any thread.
			&& unsafe { (api().isolate)() as usize == self.isolate }
	}

	fn lock(&self) -> MutexGuard<'_, VecDeque<Task>> {
		self.tasks.lock().unwrap_or_else(|e| e.into_inner())
	}

	fn futures(&self) -> MutexGuard<'_, HashMap<usize, Pending>> {
		self.futures.lock().unwrap_or_else(|e| e.into_inner())
	}

	/// Queue `task` for a wait in a call from Dart to run, and tell the event loop to run
	/// it if none does first: once the isolate exited, it is abandoned unrun.
	fn push(&self, task: Task) {
		self.lock().push_back(task);
		self.ready.notify_all();
		// After the task is queued, so either this sees the exit or the exit's abandon sees
		// the task.
		if self.exited.load(Ordering::SeqCst) {
			self.abandon();
			return;
		}
		// A port that refuses the post closed with its isolate, which runs nothing more,
		// though it may have run the task first, from a wait in a call.
		if !self.post(RUN) {
			self.exited.store(true, Ordering::SeqCst);
			self.abandon();
		}
	}

	/// Drop each queued task unrun, a call's waiter told it was abandoned.
	fn abandon(&self) {
		let tasks = std::mem::take(&mut *self.lock());
		for task in tasks {
			if let Task::Call(job) = task {
				job.finish();
			}
		}
	}

	/// Run `task` on the isolate's thread.
	///
	/// # Safety
	/// Called from Dart in this isolate.
	unsafe fn run(&self, task: Task) {
		match task {
			Task::Call(job) => job.run(),
			// SAFETY: the caller's contract.
			Task::Drop(token) => unsafe { (self.dropped)(token) },
		}
	}

	/// Run `f`, which calls into Dart, on this isolate's thread: at once if called there,
	/// or else as a job the isolate runs while this thread waits.
	///
	/// # Safety
	/// `f` only calls into Dart, and what it captures, and what it returns, may be used and
	/// dropped on the isolate's thread while this one waits, and this thread may then
	/// receive, use, and drop what `f` returned. `R` is not bound by `Send` because a C
	/// value, such as a handle's pointer, is not.
	pub unsafe fn call<R>(&self, what: &str, f: impl FnOnce() -> R) -> R {
		if self.here() {
			return f();
		}
		let mut out = MaybeUninit::uninit();
		let mut run = ManuallyDrop::new(|| {
			out.write(f());
		});
		let job = Arc::new(Job {
			// SAFETY: this thread waits below until the job ran, so `run` outlives its use.
			run: Mutex::new(Some(unsafe { Run::new(&mut run) })),
			thread: rt::thread(),
			waiter: std::thread::current(),
			done: Mutex::new(false),
			ran: Condvar::new(),
		});
		// An isolate that exited abandoned the job, unless it ran first: its outcome below
		// says which.
		self.push(Task::Call(job.clone()));
		// A home runs meanwhile what the Dart it calls asks of the values it holds.
		if !rt::Thread::serve_until(|| *job.done.lock().unwrap_or_else(|e| e.into_inner())) {
			let mut done = job.done.lock().unwrap_or_else(|e| e.into_inner());
			while !*done {
				done = job.ran.wait(done).unwrap_or_else(|e| e.into_inner());
			}
		}
		// A job done with its call still in it was abandoned unrun.
		if job.run.lock().unwrap_or_else(|e| e.into_inner()).is_some() {
			rt::fail(what, "the Dart isolate it calls into has exited");
		}
		// SAFETY: the job is done only once it ran.
		unsafe { out.assume_init() }
	}

	/// Run `f`, a call from Dart, at once if Rust holds no relay of this isolate, since
	/// then nothing it waits on can call into Dart. Else run it on a [`Worker`] while this
	/// one, the isolate's, runs each task queued until `f` returns. The worker acts as this
	/// thread does for the handles `f` borrows, as does this one for each job's.
	///
	/// # Safety
	/// Called from Dart in this isolate, and `f` is a call through the C ABI, which, with
	/// what it captures and returns, may run on a worker while this thread waits; this
	/// thread may then receive, use, and drop what `f` returned. `R` is not bound by `Send`
	/// because a C value, such as a handle's pointer, is not.
	pub unsafe fn serve<R>(&'static self, f: impl FnOnce() -> R) -> R {
		let _inside = Inside::enter(self);
		// Only this thread makes a relay, so none appears before `f` returns.
		if self.relays.load(Ordering::Acquire) == 0 {
			return f();
		}
		// Each of the glue's thousands of calls instantiates this, so it holds no `Option`,
		// `expect`, or `catch_unwind` of its own: the worker aborts on a panic instead.
		let mut out = MaybeUninit::uninit();
		let mut run = ManuallyDrop::new(|| {
			out.write(f());
		});
		// SAFETY: the caller's contract, and `serve_relays` returns once `run` returned.
		unsafe { self.serve_relays(Run::new(&mut run)) };
		// SAFETY: as above.
		unsafe { out.assume_init() }
	}

	/// Lend `run` to a worker, which calls it once, and run each task queued for this
	/// isolate's thread until it returns. Not generic, so every `serve` shares this code.
	///
	/// # Safety
	/// Called from Dart in this isolate, and `run` makes only calls through the C ABI.
	#[inline(never)]
	unsafe fn serve_relays(&'static self, run: Run) {
		let acting = rt::thread();
		let done = Arc::new(AtomicBool::new(false));
		let holder = Arc::new(rt::Carry::new());
		Worker::lend(Lent {
			run,
			home: self,
			done: done.clone(),
			acting,
			holder: holder.clone(),
		});
		// The worker is this thread now, so what this one runs meanwhile but a job the worker
		// waits on, which acts as the worker, acts as another.
		let stand = rt::Stand::default();
		let was = ACTING.replace(stand.id());
		let mut tasks = self.lock();
		let mut ended = false;
		loop {
			// Once the worker is done, this thread is itself again for what is left.
			if !ended && done.load(Ordering::Acquire) {
				ended = true;
				ACTING.set(was);
			}
			if let Some(task) = tasks.pop_front() {
				drop(tasks);
				// SAFETY: the caller's contract.
				unsafe { self.run(task) };
				tasks = self.lock();
			} else if ended {
				holder.give();
				break;
			} else {
				tasks = self.ready.wait(tasks).unwrap_or_else(|e| e.into_inner());
			}
		}
		drop(tasks);
	}
}

/// The workers parked for a call to run, shared by every isolate: a spawn per call costs
/// about three times a handoff to one.
static IDLE: Mutex<Vec<Arc<Worker>>> = Mutex::new(Vec::new());

/// A thread that runs a call from Dart while the isolate's thread serves.
struct Worker {
	call: Mutex<Option<Lent>>,
	ready: Condvar,
}

/// A call lent to a worker, which acts as `acting` while `run` runs, and tells `home` once
/// `run` returned by setting `done`.
struct Lent {
	run: Run,
	home: &'static Home,
	done: Arc<AtomicBool>,
	acting: usize,
	/// The status holder `run` left, as its status reaches `home`'s thread.
	holder: Arc<rt::Carry>,
}

impl Worker {
	/// Run `call` on an idle worker, or a new one if none is.
	fn lend(call: Lent) {
		let idle = IDLE.lock().unwrap_or_else(|e| e.into_inner()).pop();
		let worker = idle.unwrap_or_else(|| {
			let worker = Arc::new(Worker {
				call: Mutex::new(None),
				ready: Condvar::new(),
			});
			let parked = worker.clone();
			std::thread::spawn(move || parked.park());
			worker
		});
		*worker.call.lock().unwrap_or_else(|e| e.into_inner()) = Some(call);
		worker.ready.notify_one();
	}

	/// Run each call lent to this worker, idle between them.
	fn park(self: Arc<Self>) {
		loop {
			let mut call = self.call.lock().unwrap_or_else(|e| e.into_inner());
			let Lent {
				run,
				home,
				done,
				acting,
				holder,
			} = loop {
				match call.take() {
					Some(lent) => break lent,
					None => call = self.ready.wait(call).unwrap_or_else(|e| e.into_inner()),
				}
			};
			drop(call);
			ACTING.set(acting);
			// A panic here would leave the lending thread waiting forever, so it aborts, as
			// one through the C ABI would.
			// SAFETY: the lending thread waits until `done`.
			if std::panic::catch_unwind(AssertUnwindSafe(|| unsafe { run.run() })).is_err() {
				rt::fail("dart", "a call from Dart panicked");
			}
			ACTING.set(0);
			holder.keep();
			let tasks = home.lock();
			done.store(true, Ordering::Release);
			drop(tasks);
			home.ready.notify_all();
			IDLE.lock().unwrap_or_else(|e| e.into_inner()).push(self.clone());
		}
	}
}

thread_local!(static ACTING: Cell<usize> = const { Cell::new(0) });

// The home of the call from Dart this thread runs, if any.
thread_local!(static HERE: Cell<*const Home> = const { Cell::new(std::ptr::null()) });

/// Marks this thread as running a call from Dart in a home's isolate until dropped, which
/// restores the call it interrupted, if any.
struct Inside(*const Home);

impl Inside {
	#[inline]
	fn enter(home: &Home) -> Self {
		Inside(HERE.replace(home))
	}
}

impl Drop for Inside {
	#[inline]
	fn drop(&mut self) {
		HERE.set(self.0);
	}
}

/// The thread this one acts as for the handles it borrows, if another: one waiting on it.
pub fn acting() -> Option<usize> {
	Some(ACTING.get()).filter(|&id| id != 0)
}

/// A closure another thread calls once, erased to a function and its data rather than a
/// `dyn FnOnce`, whose vtable would compile an unused shim of every call's closure.
struct Run {
	call: unsafe fn(*mut ()),
	data: *mut (),
}

// SAFETY: the thread that made it waits until it ran.
unsafe impl Send for Run {}

impl Run {
	/// # Safety
	/// `f` outlives the call, which takes it, and is not otherwise called or dropped.
	unsafe fn new<F: FnOnce()>(f: &mut ManuallyDrop<F>) -> Self {
		unsafe fn call<F: FnOnce()>(data: *mut ()) {
			// SAFETY: `new`'s contract.
			unsafe { ManuallyDrop::take(&mut *data.cast::<ManuallyDrop<F>>())() }
		}
		Run {
			call: call::<F>,
			data: std::ptr::from_mut(f).cast(),
		}
	}

	/// # Safety
	/// What made it is still alive, as [`Run::new`] requires.
	unsafe fn run(self) {
		// SAFETY: the caller's contract.
		unsafe { (self.call)(self.data) }
	}
}

/// A call into Dart another thread waits on.
pub struct Job {
	run: Mutex<Option<Run>>,
	/// The waiting thread, which the isolate's acts as while it runs the call.
	thread: usize,
	/// The waiting thread, which a home's wait parks.
	waiter: std::thread::Thread,
	done: Mutex<bool>,
	ran: Condvar,
}

impl Job {
	fn run(&self) {
		let run = self.run.lock().unwrap_or_else(|e| e.into_inner()).take();
		if let Some(run) = run {
			let was = ACTING.replace(self.thread);
			// SAFETY: the waiting thread keeps it alive until `done`.
			unsafe { run.run() };
			ACTING.set(was);
		}
		self.finish();
	}

	/// Wake the waiting thread: the job ran, or else was abandoned with its call in it.
	fn finish(&self) {
		*self.done.lock().unwrap_or_else(|e| e.into_inner()) = true;
		self.ran.notify_all();
		self.waiter.unpark();
	}
}

/// Run the task the isolate's port was told of, unless a wait in a call ran it already.
///
/// # Safety
/// Called from Dart in `home`'s isolate.
pub unsafe fn run(home: &Home) {
	let _inside = Inside::enter(home);
	let task = home.lock().pop_front();
	if let Some(task) = task {
		// SAFETY: the caller's contract.
		unsafe { home.run(task) };
	}
}

/// A waker posting its token to the isolate's port: to wake, and once dropped.
struct Wake {
	home: &'static Home,
	token: i64,
}

unsafe extern "C" fn wake(data: *mut c_void) {
	// SAFETY: `waker` made `data`, which `drop_wake` has not freed.
	let wake = unsafe { &*data.cast::<Wake>() };
	wake.home.post((wake.token << 2) | WAKE);
}

unsafe extern "C" fn drop_wake(data: *mut c_void) {
	// SAFETY: `waker` made `data`, freed once.
	let wake = unsafe { Box::from_raw(data.cast::<Wake>()) };
	wake.home.post((wake.token << 2) | DROP);
}

/// A waker for the isolate's `token`.
pub fn waker(home: &'static Home, token: i64) -> rt::Waker {
	rt::Waker {
		wake: Some(wake),
		drop: Some(drop_wake),
		data: Box::into_raw(Box::new(Wake { home, token })).cast(),
	}
}

/// The data Rust passes a closure, a reader, or an implementation's method from Dart: the
/// function, or the table of functions, Dart made for it, and the token Dart passes it,
/// which Rust calls through on the isolate's thread.
#[repr(C)]
pub struct Relay {
	pub f: *const c_void,
	pub token: *mut c_void,
	pub home: &'static Home,
}

/// A relay for the isolate's `token`, which Dart frees after the call it lends it for, or
/// Rust once it drops the implementation or kept closure it is the data of.
pub fn relay(home: &'static Home, f: *const c_void, token: i64) -> *mut Relay {
	home.relays.fetch_add(1, Ordering::Relaxed);
	Box::into_raw(Box::new(Relay {
		f,
		token: token as *mut c_void,
		home,
	}))
}

/// Free a relay lent for a call.
///
/// # Safety
/// `relay` came from [`relay`], freed once.
pub unsafe fn relay_free(relay: *mut Relay) {
	// SAFETY: the caller's contract.
	let relay = unsafe { Box::from_raw(relay) };
	relay.home.relays.fetch_sub(1, Ordering::Release);
}

/// An implementation's or a kept closure's `free`: tell the isolate Rust dropped it, so
/// Dart lets go of it, and an implementation's `close` runs, before the call that dropped
/// it returns, on the isolate's thread or one the call serves, or else from its event
/// loop. The garbage collector's free runs with no current isolate, so a drop it makes
/// never runs Dart at once.
///
/// # Safety
/// `relay` came from [`relay`], freed once.
pub unsafe extern "C" fn relay_drop(relay: *mut c_void) {
	// SAFETY: the caller's contract.
	let relay = unsafe { Box::from_raw(relay.cast::<Relay>()) };
	let token = relay.token as i64;
	let home = relay.home;
	home.relays.fetch_sub(1, Ordering::Release);
	if home.here() {
		// SAFETY: on the isolate's thread, in a call from Dart.
		return unsafe { (home.dropped)(token) };
	}
	// An isolate that exited has nothing left to close.
	home.push(Task::Drop(token));
}

/// The trampolines of a reader Dart implements, which its relay's `f` points to: `read`'s,
/// then `seek`'s.
type ReaderTable = [*const c_void; 2];

/// A reader's `read`, through its relay on the isolate's thread.
///
/// # Safety
/// `data` is a relay lent for the call, whose `f` is a [`ReaderTable`].
pub unsafe fn reader_read(data: *mut c_void, buf: *mut u8, len: usize, n: *mut usize, err: *mut rt::Buf) -> bool {
	// SAFETY: the caller's contract.
	let relay = unsafe { &*data.cast::<Relay>() };
	// SAFETY: as above; Dart made the table's first entry so.
	let f = unsafe {
		std::mem::transmute::<
			*const c_void,
			unsafe extern "C" fn(*mut c_void, *mut u8, usize, *mut usize, *mut rt::Buf) -> bool,
		>((*relay.f.cast::<ReaderTable>())[0])
	};
	// SAFETY: `f` only calls into Dart.
	unsafe {
		relay
			.home
			.call("a reader's read", move || f(relay.token, buf, len, n, err))
	}
}

/// A reader's `seek`, through its relay on the isolate's thread.
///
/// # Safety
/// As [`reader_read`].
pub unsafe fn reader_seek(
	data: *mut c_void,
	whence: std::ffi::c_int,
	offset: i64,
	position: *mut u64,
	err: *mut rt::Buf,
) -> bool {
	// SAFETY: the caller's contract.
	let relay = unsafe { &*data.cast::<Relay>() };
	// SAFETY: as above; Dart made the table's second entry so.
	let f = unsafe {
		std::mem::transmute::<
			*const c_void,
			unsafe extern "C" fn(*mut c_void, std::ffi::c_int, i64, *mut u64, *mut rt::Buf) -> bool,
		>((*relay.f.cast::<ReaderTable>())[1])
	};
	// SAFETY: `f` only calls into Dart.
	unsafe {
		relay
			.home
			.call("a reader's seek", move || f(relay.token, whence, offset, position, err))
	}
}

/// A future Dart runs that Rust polls: Rust holds it until it frees the future, and Dart
/// until it completes it or exits.
struct Foreign {
	home: &'static Home,
	token: i64,
	done: AtomicBool,
	/// Set as Rust frees it, before Dart hears of it, so a failure Dart sees after it
	/// does not abort.
	freed: AtomicBool,
	waker: Mutex<Option<std::task::Waker>>,
}

struct Pending {
	foreign: Arc<Foreign>,
	/// Dart's half of a payload or output slot wrapper, released here only on exit.
	abandon: Option<(rt::Data, unsafe extern "C" fn(*mut c_void))>,
}

impl Foreign {
	fn waker(&self) -> MutexGuard<'_, Option<std::task::Waker>> {
		self.waker.lock().unwrap_or_else(|e| e.into_inner())
	}
}

unsafe extern "C" fn poll_foreign(data: *mut c_void, waker: rt::Waker) -> bool {
	// SAFETY: `future` made `data`, which Rust holds until `free_foreign`.
	let foreign = unsafe { &*data.cast::<Foreign>() };
	// SAFETY: the future's contract: Rust's poll gives it a waker it owns.
	let waker = unsafe { waker.lift() };
	let previous = {
		let mut registered = foreign.waker();
		if foreign.done.load(Ordering::Acquire) {
			return true;
		}
		// Exit drops the last registered waker. No output will arrive to wake a later poll.
		if foreign.home.exited.load(Ordering::SeqCst) {
			return false;
		}
		registered.replace(waker)
	};
	drop(previous);
	false
}

unsafe extern "C" fn free_foreign(data: *mut c_void) {
	// SAFETY: `future` made `data`, Rust's half of which this frees once.
	let foreign = unsafe { Arc::from_raw(data.cast::<Foreign>()) };
	foreign.freed.store(true, Ordering::Release);
	let waker = foreign.waker().take();
	drop(waker);
	// Tell Dart, which cancels the future if it is a call into Rust.
	foreign.home.post((foreign.token << 2) | DROP);
}

/// A future of the isolate's `token`, which Dart completes with [`future_done`].
pub fn future(home: &'static Home, token: i64) -> rt::ForeignFuture {
	let foreign = Arc::new(Foreign {
		home,
		token,
		done: AtomicBool::new(false),
		freed: AtomicBool::new(false),
		waker: Mutex::default(),
	});
	let mut futures = home.futures();
	if home.exited.load(Ordering::SeqCst) {
		rt::fail("dart", "a future was registered after its isolate exited");
	}
	let data = Arc::into_raw(foreign.clone());
	futures.insert(data.addr(), Pending { foreign, abandon: None });
	rt::ForeignFuture {
		poll: Some(poll_foreign),
		free: Some(free_foreign),
		data: data.cast_mut().cast(),
	}
}

/// Arrange to release a future's Dart-owned wrapper if its isolate exits before settling it.
///
/// # Safety
/// `data` is Dart's half of a live future made by [`future`]. Its isolate calls this once,
/// before it hands the future to Rust. On isolate exit `abandon` may release `wrapper`
/// from any thread, once. On normal settlement Dart releases `wrapper` itself.
pub unsafe fn future_on_exit(data: *const c_void, wrapper: *mut c_void, abandon: unsafe extern "C" fn(*mut c_void)) {
	// SAFETY: the caller's contract: the pending entry keeps the data live.
	let foreign = unsafe { &*data.cast::<Foreign>() };
	let mut futures = foreign.home.futures();
	let pending = futures.get_mut(&data.addr()).expect("the Dart future is pending");
	assert!(pending.abandon.is_none(), "the Dart future already has an exit hook");
	pending.abandon = Some((rt::Data::new(wrapper), abandon));
}

/// Whether Rust freed the future `future` made of `data`, which it may have done before Dart
/// hears of it.
///
/// # Safety
///
/// `data` is a future's, not yet done.
pub unsafe fn future_freed(data: *const c_void) -> bool {
	// SAFETY: the caller's contract: Dart's half keeps it live.
	unsafe { &*data.cast::<Foreign>() }.freed.load(Ordering::Acquire)
}

/// Dart completed the future `future` made of `data`, or it `failed`, freeing Dart's half.
/// False when it failed while Rust still holds it, which Dart then aborts on: Rust never
/// sees it done.
///
/// # Safety
///
/// `data` is a future's, done once.
pub unsafe fn future_done(data: *const c_void, failed: bool) -> bool {
	// SAFETY: the caller's contract: Dart's pending entry keeps the data live.
	let home = unsafe { &*data.cast::<Foreign>() }.home;
	let Pending { foreign, .. } = home.futures().remove(&data.addr()).expect("the Dart future is pending");
	if failed && !foreign.freed.load(Ordering::Acquire) {
		return false;
	}
	foreign.done.store(true, Ordering::Release);
	let waker = foreign.waker().take();
	if let Some(waker) = waker {
		// Dart calls this outside any served call, and a wake that polls at once may call
		// into the isolate, which would otherwise queue onto itself and wait forever.
		let _inside = Inside::enter(foreign.home);
		waker.wake();
	}
	true
}

#[cfg(test)]
mod tests {
	use super::*;

	thread_local!(static ISOLATE: Cell<usize> = const { Cell::new(0) });

	/// Dart's API as these tests need it: the current isolate is the one the thread set.
	fn fake() {
		unsafe extern "C" fn post(_: i64, _: i64) -> bool {
			true
		}
		unsafe extern "C" fn isolate() -> *mut c_void {
			ISOLATE.get() as *mut c_void
		}
		unsafe extern "C" fn finalizable(_: *mut c_void, _: *mut c_void, _: isize, _: Finalize) -> *mut c_void {
			unreachable!()
		}
		unsafe extern "C" fn unfinalize(_: *mut c_void, _: *mut c_void) {
			unreachable!()
		}
		unsafe extern "C" fn native_port(_: *const c_char, _: Handler, _: bool) -> i64 {
			static NEXT: AtomicUsize = AtomicUsize::new(1);
			NEXT.fetch_add(1, Ordering::Relaxed) as i64
		}
		unsafe extern "C" fn close_native_port(_: i64) -> bool {
			true
		}
		unsafe extern "C" fn send_port(_: i64) -> *mut c_void {
			unreachable!()
		}
		let _ = API.set(Api {
			post,
			isolate,
			finalizable,
			unfinalize,
			native_port,
			close_native_port,
			send_port,
		});
	}

	unsafe extern "C" fn dropped(_: i64) {}

	/// Home `a` of an isolate that exited unheard of, then `b` of one reusing its address,
	/// `address`, as the calling thread's current isolate. Each test takes its own address,
	/// since `EXITS` is shared.
	fn reused(address: usize) -> (&'static Home, &'static Home) {
		fake();
		ISOLATE.set(address);
		// SAFETY: the fake API, whose isolate is the thread's.
		let a = unsafe { home(1, dropped) };
		// SAFETY: as above.
		let b = unsafe { home(2, dropped) };
		(a, b)
	}

	#[test]
	fn here_only_inside_own_call() {
		let (a, b) = reused(0x1000);
		assert!(!a.here() && b.here(), "an unmarked call from Dart is the live home's");
		// SAFETY: the fake isolate is this thread's.
		let (in_a, in_b) = unsafe { b.serve(|| (a.here(), b.here())) };
		assert!(!in_a && in_b, "a served call of b is b's alone");
		// SAFETY: as above.
		let (in_a, in_b) = unsafe { a.serve(|| b.serve(|| (a.here(), b.here()))) };
		assert!(!in_a && in_b, "the innermost call wins");
		// SAFETY: as above.
		assert!(
			unsafe { a.serve(|| a.here()) } && !a.here(),
			"leaving restores the outer call"
		);
	}

	#[test]
	fn here_not_in_finalizer() {
		let (_, b) = reused(0x2000);
		// SAFETY: as above; the finalizer runs with no current isolate.
		let here = unsafe {
			b.serve(|| {
				ISOLATE.set(0);
				let here = b.here();
				ISOLATE.set(0x2000);
				here
			})
		};
		assert!(!here);
	}

	#[test]
	fn here_not_on_worker() {
		let (_, b) = reused(0x3000);
		let r = relay(b, std::ptr::null(), 1);
		// SAFETY: with a relay held, `f` runs on a worker, never in the isolate.
		let here = unsafe { b.serve(|| b.here()) };
		// SAFETY: made above, freed once.
		unsafe { relay_free(r) };
		assert!(!here);
	}

	#[test]
	fn here_in_run() {
		let (a, b) = reused(0x4000);
		let seen = Arc::new(Mutex::new(None));
		let probe = seen.clone();
		let mut f = ManuallyDrop::new(move || *probe.lock().unwrap() = Some((a.here(), b.here())));
		let job = Arc::new(Job {
			// SAFETY: `f` lives until `run` below returns.
			run: Mutex::new(Some(unsafe { Run::new(&mut f) })),
			thread: 0,
			waiter: std::thread::current(),
			done: Mutex::new(false),
			ran: Condvar::new(),
		});
		b.lock().push_back(Task::Call(job));
		// SAFETY: the fake isolate is this thread's.
		unsafe { run(b) };
		assert_eq!(*seen.lock().unwrap(), Some((false, true)));
	}

	#[test]
	fn here_in_future_done_wake() {
		struct Probe(&'static Home, &'static Home, Mutex<Option<(bool, bool)>>);
		impl std::task::Wake for Probe {
			fn wake(self: Arc<Self>) {
				self.wake_by_ref();
			}
			fn wake_by_ref(self: &Arc<Self>) {
				*self.2.lock().unwrap() = Some((self.0.here(), self.1.here()));
			}
		}
		let (a, b) = reused(0x5000);
		let probe = Arc::new(Probe(a, b, Mutex::new(None)));
		let f = future(b, 1);
		*unsafe { &*f.data.cast::<Foreign>() }.waker() = Some(probe.clone().into());
		// SAFETY: Dart's half, done once.
		assert!(unsafe { future_done(f.data, false) });
		assert_eq!(*probe.2.lock().unwrap(), Some((false, true)));
		assert_eq!(HERE.get(), std::ptr::null(), "the wake's scope ends with it");
		// SAFETY: Rust's half, freed once.
		unsafe { (f.free.unwrap())(f.data) };
	}

	#[test]
	fn exit_releases_future() {
		struct Probe;
		impl std::task::Wake for Probe {
			fn wake(self: Arc<Self>) {
				panic!("an abandoned future must not wake as if it completed");
			}
		}

		unsafe extern "C" fn release(data: *mut c_void) {
			// SAFETY: the exit hook owns this reference.
			drop(unsafe { Arc::from_raw(data.cast::<()>()) });
		}

		fake();
		ISOLATE.set(0x7000);
		// SAFETY: the fake API, whose isolate is the thread's.
		let home = unsafe { home(1, dropped) };
		let f = future(home, 1);
		// SAFETY: Rust's half keeps the pointer live while we make a weak reference.
		let weak = unsafe {
			let data = f.data.cast::<Foreign>();
			Arc::increment_strong_count(data);
			Arc::downgrade(&Arc::from_raw(data))
		};
		// SAFETY: Rust's half, freed once, before Dart can handle its drop message.
		unsafe { (f.free.unwrap())(f.data) };
		assert_eq!(weak.strong_count(), 1);

		let held = future(home, 2);
		let wrapper = Arc::new(());
		let wrapper_weak = Arc::downgrade(&wrapper);
		let wrapper = Arc::into_raw(wrapper).cast_mut().cast();
		// SAFETY: the wrapper's Dart half is handed to `release` only on exit.
		unsafe { future_on_exit(held.data, wrapper, release) };
		let waker: std::task::Waker = Arc::new(Probe).into();
		// SAFETY: Rust still holds the future and gives its poll a waker it owns.
		assert!(!unsafe { (held.poll.unwrap())(held.data, rt::Waker::lower(waker.clone())) });
		// SAFETY: Rust's half of `held` keeps this reference valid.
		let held_foreign = unsafe { &*held.data.cast::<Foreign>() };
		assert!(held_foreign.waker().is_some());
		ISOLATE.set(0);
		// SAFETY: simulate Dart delivering this home's exit notification.
		unsafe { exited(home.exit, std::ptr::null_mut()) };
		assert_eq!(weak.strong_count(), 0);
		assert_eq!(wrapper_weak.strong_count(), 0);
		assert!(held_foreign.waker().is_none());
		// SAFETY: the Rust half remains valid and the future remains pending on exit.
		assert!(!unsafe { (held.poll.unwrap())(held.data, rt::Waker::lower(waker)) });
		assert!(held_foreign.waker().is_none());
		// SAFETY: Rust's half of `held`, freed once.
		unsafe { (held.free.unwrap())(held.data) };
	}

	#[test]
	fn home_abandons_stale_same_address() {
		fake();
		ISOLATE.set(0x6000);
		// SAFETY: the fake API, whose isolate is the thread's.
		let a = unsafe { home(1, dropped) };
		a.lock().push_back(Task::Drop(7));
		ISOLATE.set(0x6001);
		// SAFETY: as above.
		let other = unsafe { home(2, dropped) };
		assert!(!a.exited.load(Ordering::SeqCst), "another address leaves it be");
		ISOLATE.set(0x6000);
		// SAFETY: as above.
		let b = unsafe { home(3, dropped) };
		assert!(a.exited.load(Ordering::SeqCst) && a.lock().is_empty());
		assert!(!b.exited.load(Ordering::SeqCst) && !other.exited.load(Ordering::SeqCst));
		let listed = EXITS.lock().unwrap().iter().any(|h| std::ptr::eq(*h, a));
		assert!(listed, "its exit listener still closes its port");
	}
}
