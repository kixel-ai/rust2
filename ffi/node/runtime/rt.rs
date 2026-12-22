//! Direct Node-API calls. Only the environment thread touches JS values and local state.
use crate::{PROVEN, TARGET};
use std::{any::Any, cell::RefCell, collections::HashMap, rc::Rc};

use std::cell::{Cell, UnsafeCell};
use std::collections::{BTreeMap, VecDeque};
use std::ffi::{CStr, c_char, c_void};
use std::hash::{BuildHasher, BuildHasherDefault, Hasher, RandomState};
use std::mem::{ManuallyDrop, MaybeUninit};
use std::panic::AssertUnwindSafe;
use std::ptr::{null, null_mut};
use std::sync::atomic::{AtomicBool, AtomicPtr, AtomicUsize, Ordering};
use std::sync::{Arc, Condvar, Mutex, MutexGuard, OnceLock};

use crate::rt;
use rt::relay::{self, ActingGuard, Job, Outcome, Run, spin};

pub type Env = *mut c_void;
pub type Value = *mut c_void;
pub type Info = *mut c_void;
pub type Callback = unsafe extern "C" fn(Env, Info) -> Value;
type Ref = *mut c_void;
type Tsfn = *mut c_void;
type Status = i32;
// napi_status from js_native_api_types.h.
const NAPI_PENDING_EXCEPTION: Status = 10;
// napi_valuetype, likewise.
const NULL: i32 = 1;
const NUMBER: i32 = 3;
const OBJECT: i32 = 6;
type CallJs = unsafe extern "C" fn(Env, Value, *mut c_void, *mut c_void);
type Finalize = unsafe extern "C" fn(Env, *mut c_void, *mut c_void);

/// What the addon calls of Node-API, each found by name in the process.
struct Api {
	get_global: unsafe extern "C" fn(Env, *mut Value) -> Status,
	typeof_: unsafe extern "C" fn(Env, Value, *mut i32) -> Status,
	create_arraybuffer: unsafe extern "C" fn(Env, usize, *mut *mut c_void, *mut Value) -> Status,
	create_typedarray: unsafe extern "C" fn(Env, i32, usize, Value, usize, *mut Value) -> Status,
	create_array_with_length: unsafe extern "C" fn(Env, usize, *mut Value) -> Status,
	get_element: unsafe extern "C" fn(Env, Value, u32, *mut Value) -> Status,
	set_element: unsafe extern "C" fn(Env, Value, u32, Value) -> Status,
	strict_equals: unsafe extern "C" fn(Env, Value, Value, *mut bool) -> Status,
	new_instance: unsafe extern "C" fn(Env, Value, usize, *const Value, *mut Value) -> Status,
	create_promise: unsafe extern "C" fn(Env, *mut *mut c_void, *mut Value) -> Status,
	resolve_deferred: unsafe extern "C" fn(Env, *mut c_void, Value) -> Status,
	reject_deferred: unsafe extern "C" fn(Env, *mut c_void, Value) -> Status,
	is_arraybuffer: unsafe extern "C" fn(Env, Value, *mut bool) -> Status,
	is_typedarray: unsafe extern "C" fn(Env, Value, *mut bool) -> Status,
	instanceof: unsafe extern "C" fn(Env, Value, Value, *mut bool) -> Status,
	is_error: unsafe extern "C" fn(Env, Value, *mut bool) -> Status,

	create_function: unsafe extern "C" fn(Env, *const c_char, usize, Callback, *mut c_void, *mut Value) -> Status,
	set_named_property: unsafe extern "C" fn(Env, Value, *const c_char, Value) -> Status,
	get_named_property: unsafe extern "C" fn(Env, Value, *const c_char, *mut Value) -> Status,
	get_cb_info: unsafe extern "C" fn(Env, Info, *mut usize, *mut Value, *mut Value, *mut *mut c_void) -> Status,
	get_value_bool: unsafe extern "C" fn(Env, Value, *mut bool) -> Status,
	get_value_bigint_int64: unsafe extern "C" fn(Env, Value, *mut i64, *mut bool) -> Status,
	get_value_bigint_words: unsafe extern "C" fn(Env, Value, *mut i32, *mut usize, *mut u64) -> Status,
	create_bigint_words: unsafe extern "C" fn(Env, i32, usize, *const u64, *mut Value) -> Status,
	get_typedarray_info:
		unsafe extern "C" fn(Env, Value, *mut i32, *mut usize, *mut *mut c_void, *mut Value, *mut usize) -> Status,
	create_int32: unsafe extern "C" fn(Env, i32, *mut Value) -> Status,
	create_uint32: unsafe extern "C" fn(Env, u32, *mut Value) -> Status,
	create_double: unsafe extern "C" fn(Env, f64, *mut Value) -> Status,
	create_bigint_int64: unsafe extern "C" fn(Env, i64, *mut Value) -> Status,
	create_object: unsafe extern "C" fn(Env, *mut Value) -> Status,
	get_value_double: unsafe extern "C" fn(Env, Value, *mut f64) -> Status,
	get_boolean: unsafe extern "C" fn(Env, bool, *mut Value) -> Status,
	create_string_utf8: unsafe extern "C" fn(Env, *const c_char, usize, *mut Value) -> Status,
	get_undefined: unsafe extern "C" fn(Env, *mut Value) -> Status,
	create_reference: unsafe extern "C" fn(Env, Value, u32, *mut Ref) -> Status,
	get_reference_value: unsafe extern "C" fn(Env, Ref, *mut Value) -> Status,
	delete_reference: unsafe extern "C" fn(Env, Ref) -> Status,
	call_function: unsafe extern "C" fn(Env, Value, Value, usize, *const Value, *mut Value) -> Status,
	open_handle_scope: unsafe extern "C" fn(Env, *mut *mut c_void) -> Status,
	close_handle_scope: unsafe extern "C" fn(Env, *mut c_void) -> Status,
	get_and_clear_last_exception: unsafe extern "C" fn(Env, *mut Value) -> Status,
	coerce_to_string: unsafe extern "C" fn(Env, Value, *mut Value) -> Status,
	get_value_string_utf8: unsafe extern "C" fn(Env, Value, *mut c_char, usize, *mut usize) -> Status,
	throw: unsafe extern "C" fn(Env, Value) -> Status,
	throw_error: unsafe extern "C" fn(Env, *const c_char, *const c_char) -> Status,
	adjust_external_memory: unsafe extern "C" fn(Env, i64, *mut i64) -> Status,
	create_threadsafe_function: unsafe extern "C" fn(
		Env,
		Value,
		Value,
		Value,
		usize,
		usize,
		*mut c_void,
		Option<Finalize>,
		*mut c_void,
		Option<CallJs>,
		*mut Tsfn,
	) -> Status,
	call_threadsafe_function: unsafe extern "C" fn(Tsfn, *mut c_void, i32) -> Status,
	ref_threadsafe_function: unsafe extern "C" fn(Env, Tsfn) -> Status,
	unref_threadsafe_function: unsafe extern "C" fn(Env, Tsfn) -> Status,
	add_env_cleanup_hook: unsafe extern "C" fn(Env, unsafe extern "C" fn(*mut c_void), *mut c_void) -> Status,
}

static API: OnceLock<Api> = OnceLock::new();

#[inline]
fn api() -> &'static Api {
	// SAFETY: set as the addon registers, before any call can reach this.
	unsafe { API.get().unwrap_unchecked() }
}

#[cfg(unix)]
unsafe extern "C" {
	fn dlsym(handle: *mut c_void, symbol: *const c_char) -> *mut c_void;
}

/// The handle `dlsym` searches every loaded object by: null on Linux, and -2 on the BSDs,
/// macOS, and Solaris's family, where null searches only from the caller.
#[cfg(any(target_os = "linux", target_os = "android"))]
const RTLD_DEFAULT: *mut c_void = null_mut();
#[cfg(all(unix, not(any(target_os = "linux", target_os = "android"))))]
const RTLD_DEFAULT: *mut c_void = -2isize as *mut c_void;

#[cfg(windows)]
#[link(name = "kernel32")]
unsafe extern "system" {
	fn GetModuleHandleW(name: *const u16) -> *mut c_void;
	fn GetProcAddress(module: *mut c_void, name: *const c_char) -> *mut c_void;
}

/// The process's function of `name`, which Node, Bun, and Deno each export.
fn symbol(name: &CStr) -> *mut c_void {
	#[cfg(unix)]
	// SAFETY: a C string, searched for in what the process loaded.
	let found = unsafe { dlsym(RTLD_DEFAULT, name.as_ptr()) };
	#[cfg(windows)]
	// SAFETY: the process's own module, searched by a C string.
	let found = unsafe { GetProcAddress(GetModuleHandleW(null()), name.as_ptr()) };
	if found.is_null() {
		rt::fail(
			"node",
			&format!(
				"the process that loaded the addon has no {}, so it is no Node-API host",
				name.to_string_lossy()
			),
		);
	}
	found
}

/// Find Node-API in the process.
fn resolve() -> Api {
	macro_rules! find {
		($name:literal) => {
			// SAFETY: Node-API declares the function so.
			unsafe { std::mem::transmute(symbol($name)) }
		};
	}
	Api {
		get_global: find!(c"napi_get_global"),
		typeof_: find!(c"napi_typeof"),
		create_arraybuffer: find!(c"napi_create_arraybuffer"),
		create_typedarray: find!(c"napi_create_typedarray"),
		create_array_with_length: find!(c"napi_create_array_with_length"),
		get_element: find!(c"napi_get_element"),
		set_element: find!(c"napi_set_element"),
		strict_equals: find!(c"napi_strict_equals"),
		new_instance: find!(c"napi_new_instance"),
		create_promise: find!(c"napi_create_promise"),
		resolve_deferred: find!(c"napi_resolve_deferred"),
		reject_deferred: find!(c"napi_reject_deferred"),
		is_arraybuffer: find!(c"napi_is_arraybuffer"),
		is_typedarray: find!(c"napi_is_typedarray"),
		instanceof: find!(c"napi_instanceof"),
		is_error: find!(c"napi_is_error"),
		create_function: find!(c"napi_create_function"),
		set_named_property: find!(c"napi_set_named_property"),
		get_named_property: find!(c"napi_get_named_property"),
		get_cb_info: find!(c"napi_get_cb_info"),
		get_value_bool: find!(c"napi_get_value_bool"),
		get_value_bigint_int64: find!(c"napi_get_value_bigint_int64"),
		get_value_bigint_words: find!(c"napi_get_value_bigint_words"),
		create_bigint_words: find!(c"napi_create_bigint_words"),
		get_typedarray_info: find!(c"napi_get_typedarray_info"),
		create_int32: find!(c"napi_create_int32"),
		create_uint32: find!(c"napi_create_uint32"),
		create_double: find!(c"napi_create_double"),
		create_bigint_int64: find!(c"napi_create_bigint_int64"),
		create_object: find!(c"napi_create_object"),
		get_value_double: find!(c"napi_get_value_double"),
		get_boolean: find!(c"napi_get_boolean"),
		create_string_utf8: find!(c"napi_create_string_utf8"),
		get_undefined: find!(c"napi_get_undefined"),
		create_reference: find!(c"napi_create_reference"),
		get_reference_value: find!(c"napi_get_reference_value"),
		delete_reference: find!(c"napi_delete_reference"),
		call_function: find!(c"napi_call_function"),
		open_handle_scope: find!(c"napi_open_handle_scope"),
		close_handle_scope: find!(c"napi_close_handle_scope"),
		get_and_clear_last_exception: find!(c"napi_get_and_clear_last_exception"),
		coerce_to_string: find!(c"napi_coerce_to_string"),
		get_value_string_utf8: find!(c"napi_get_value_string_utf8"),
		throw: find!(c"napi_throw"),
		throw_error: find!(c"napi_throw_error"),
		adjust_external_memory: find!(c"napi_adjust_external_memory"),
		create_threadsafe_function: find!(c"napi_create_threadsafe_function"),
		call_threadsafe_function: find!(c"napi_call_threadsafe_function"),
		ref_threadsafe_function: find!(c"napi_ref_threadsafe_function"),
		unref_threadsafe_function: find!(c"napi_unref_threadsafe_function"),
		add_env_cleanup_hook: find!(c"napi_add_env_cleanup_hook"),
	}
}

/// Abort on a Node-API call that failed: only a value of the wrong type, which the
/// generated TypeScript never passes, or a host gone, fails one.
#[inline]
fn ok(status: Status, what: &str) {
	if status != 0 {
		failed(status, what);
	}
}

#[cold]
#[inline(never)]
fn failed(status: Status, what: &str) -> ! {
	rt::fail("node", &format!("{what}: Node-API failed with status {status}"))
}
/// What only JavaScript's thread touches, which every call from JavaScript and every call
/// into it runs on.
struct Js<T>(UnsafeCell<T>);

// SAFETY: only JavaScript's thread reaches its value, as each use says.
unsafe impl<T> Sync for Js<T> {}
// SAFETY: as above; the home that holds it drops on any thread, once nothing uses its values.
unsafe impl<T> Send for Js<T> {}

impl<T> Js<T> {
	/// # Safety
	/// Called on JavaScript's thread, and no other borrow of the value is live.
	#[allow(clippy::mut_from_ref, reason = "the caller's contract makes the borrow unique")]
	unsafe fn get(&self) -> &mut T {
		// SAFETY: the caller's contract.
		unsafe { &mut *self.0.get() }
	}
}

thread_local!(static HERE: Cell<*const Home> = const { Cell::new(null()) });

/// The home of the environment whose JavaScript runs on this thread, if any.
#[inline]
fn here() -> Option<&'static Home> {
	// SAFETY: set as an environment registers the addon on this thread, and cleared as it is
	// torn down, before its home is let go.
	unsafe { HERE.get().as_ref() }
}

/// Where a call or wake through a token goes.
enum Route {
	/// This thread's environment, which runs it at once.
	Here(&'static Home),
	/// Another thread's environment, whose queue it waits in.
	Away(Arc<Home>),
	/// An environment that exited.
	Gone,
}

/// Where a call or wake through `token` goes: to the environment whose block holds it.
fn route(token: usize) -> Route {
	let block = token as u64 / TOKENS;
	if let Some(home) = here() {
		// SAFETY: on its JavaScript's thread.
		if unsafe { home.blocks.get() }.binary_search(&block).is_ok() {
			return Route::Here(home);
		}
	}
	match blocks().owners.get(&block) {
		Some(home) => Route::Away(home.clone()),
		None => Route::Gone,
	}
}

/// How many tokens a block holds, as the generated Node runtime's `TOKENS` takes them.
const TOKENS: u64 = 1 << 20;

/// The blocks of tokens environments hold, each handed out once, so a token names one
/// environment for the process's life.
struct Blocks {
	/// The block handed out next: 0 is none's, so no token is 0.
	next: u64,
	/// The environment that holds each block, until it exits.
	owners: BTreeMap<u64, Arc<Home>>,
}

static BLOCKS: Mutex<Blocks> = Mutex::new(Blocks {
	next: 1,
	owners: BTreeMap::new(),
});

fn blocks() -> MutexGuard<'static, Blocks> {
	BLOCKS.lock().unwrap_or_else(|e| e.into_inner())
}

// JavaScript's thread, and the calls into it other threads wait on.

/// What JavaScript's thread runs for another.
enum Task {
	/// A call into JavaScript another thread waits on.
	Call(Arc<Job>),
	/// A call into JavaScript, of a token, that nothing waits on: a wake, a waker's drop,
	/// or the free of what JavaScript implements.
	Token(usize, usize),
	/// Drop what other threads freed of the values JavaScript's thread made.
	Drain,
}

/// One environment's addon: what its JavaScript thread alone touches, and the queue other
/// threads reach that thread through.
struct Home {
	/// The environment, which registered the addon.
	env: Js<Env>,
	local: Js<Local>,
	workers: Js<Workers>,
	/// The job JavaScript's thread runs whose waiter is no home, if any: a call into Rust it
	/// makes is lent back to that waiter.
	waited: Js<*const Job>,
	/// The blocks of tokens the addon handed the environment, ascending, as it hands them out.
	blocks: Js<Vec<u64>>,
	/// Whether a copy of the binding took the addon's imports.
	initialized: Js<bool>,
	/// Whether JavaScript's thread gave its thread's record a wake that queues a drain.
	draining: Js<bool>,
	/// Whether the environment was torn down.
	gone: Js<bool>,
	tasks: Mutex<VecDeque<Task>>,
	ready: Condvar,
	/// Whether the event loop was told of a task it has yet to run.
	told: AtomicBool,
	/// Whether JavaScript refused to run what is queued, as its environment is torn down:
	/// nothing queued then or later runs.
	exited: AtomicBool,
	/// The thread-safe function, null once Node frees it as the environment is torn down.
	tsfn: AtomicPtr<c_void>,
	/// Held across a call of `tsfn` and while it is nulled, so no call reaches it freed.
	telling: Mutex<()>,
	/// How many tasks were ever queued, and taken, each changed under the queue's lock, which
	/// JavaScript's thread reads as it spins.
	pushed: AtomicUsize,
	popped: AtomicUsize,
	/// Whether JavaScript's thread waits on `ready`, set under the queue's lock: else it
	/// spins, and nothing need wake it.
	parked: AtomicBool,
}

impl Home {
	fn new(env: Env) -> Self {
		Self {
			env: Js(UnsafeCell::new(env)),
			local: Js(UnsafeCell::new(Local::default())),
			workers: Js(UnsafeCell::new(Workers {
				all: Vec::new(),
				depth: 0,
			})),
			waited: Js(UnsafeCell::new(std::ptr::null())),
			blocks: Js(UnsafeCell::new(Vec::new())),
			initialized: Js(UnsafeCell::new(false)),
			draining: Js(UnsafeCell::new(false)),
			gone: Js(UnsafeCell::new(false)),
			tasks: Mutex::new(VecDeque::new()),
			ready: Condvar::new(),
			told: AtomicBool::new(false),
			exited: AtomicBool::new(false),
			tsfn: AtomicPtr::new(null_mut()),
			telling: Mutex::new(()),
			pushed: AtomicUsize::new(0),
			popped: AtomicUsize::new(0),
			parked: AtomicBool::new(false),
		}
	}

	/// Another hold of this home.
	///
	/// # Safety
	/// `self` is a home an `Arc` holds, as every one [`register`] makes is.
	unsafe fn arc(&self) -> Arc<Home> {
		// SAFETY: the caller's contract.
		unsafe {
			Arc::increment_strong_count(self);
			Arc::from_raw(self)
		}
	}
	unsafe fn relays(&self) -> usize {
		// SAFETY: on the home thread, outside a borrow of the token table.
		unsafe { self.local.get().tokens.len() }
	}
	/// Let go of the environment as it is torn down: what is queued and every token of it
	/// reach nothing, its workers stop and each handle its table holds is freed.
	///
	/// # Safety
	/// On JavaScript's thread, which calls nothing of the environment after.
	unsafe fn teardown(&self) {
		// SAFETY: the caller's contract.
		unsafe {
			*self.gone.get() = true;
			relay::on_wait(None);
			HERE.set(null());
			let mut blocks = blocks();
			for block in self.blocks.get().drain(..) {
				blocks.owners.remove(&block);
			}
			drop(blocks);
			self.exit();
			// Freed once no token reaches this environment, so a free that wakes, drops, or
			// frees what JavaScript implements does nothing, and before the workers stop: a
			// value that is not `Send` drops on the thread that owns it, as a worker's as that
			// worker exits. One that calls into JavaScript aborts, as any call into an
			// environment that exited does.
			let local = std::mem::take(self.local.get());
			drop(local);
			for (worker, thread) in self.workers.get().all.drain(..) {
				worker.stop();
				if thread.join().is_err() {
					rt::fail("node", "a worker panicked");
				}
			}
		}
	}
}

impl Home {
	fn lock(&self) -> MutexGuard<'_, VecDeque<Task>> {
		self.tasks.lock().unwrap_or_else(|e| e.into_inner())
	}

	/// Queue `task` for a wait in a call from JavaScript to run, and tell the event loop to
	/// run it if none does first, returning whether JavaScript is alive to.
	fn push(&self, task: Task) -> bool {
		let parked = {
			let mut tasks = self.lock();
			tasks.push_back(task);
			self.pushed.fetch_add(1, Ordering::SeqCst);
			self.parked.load(Ordering::Relaxed)
		};
		if parked {
			self.ready.notify_all();
		}
		// After the task is queued, so either this sees an exit or the exit's abandon sees
		// the task.
		if self.exited.load(Ordering::SeqCst) {
			self.abandon();
			return false;
		}
		if self.told.swap(true, Ordering::SeqCst) {
			return true;
		}
		let told = {
			let _telling = self.telling.lock().unwrap_or_else(|e| e.into_inner());
			let tsfn = self.tsfn.load(Ordering::Acquire);
			// SAFETY: `on_freed` nulls it, under the same lock, before Node frees it.
			!tsfn.is_null() && unsafe { (api().call_threadsafe_function)(tsfn, null_mut(), 0) } == 0
		};
		if !told {
			self.exit();
		}
		told
	}

	/// JavaScript refused what is queued: abandon it, and all that is queued later.
	fn exit(&self) {
		self.exited.store(true, Ordering::SeqCst);
		self.abandon();
	}

	/// The task first in the queue, if any.
	fn pop(&self) -> Option<Task> {
		let mut tasks = self.lock();
		let task = tasks.pop_front();
		if task.is_some() {
			self.popped.fetch_add(1, Ordering::Release);
		}
		task
	}

	/// Drop each queued task unrun, a call's waiter told it was abandoned.
	fn abandon(&self) {
		let tasks = {
			let mut tasks = self.lock();
			self.popped.fetch_add(tasks.len(), Ordering::Release);
			std::mem::take(&mut *tasks)
		};
		for task in tasks {
			if let Task::Call(job) = task {
				job.abandon();
			}
		}
	}

	/// Run `task` on JavaScript's thread.
	///
	/// # Safety
	/// On JavaScript's thread.
	unsafe fn run(&'static self, task: Task) {
		// Only a job's own JavaScript lends its calls into Rust to the job's waiter: a task no
		// thread waits on, run meanwhile, lends to none.
		let waited = match &task {
			Task::Call(job) if job.lends() => Arc::as_ptr(job),
			_ => std::ptr::null(),
		};
		// SAFETY: the caller's contract.
		let was = std::mem::replace(unsafe { self.waited.get() }, waited);
		// SAFETY: as above.
		unsafe { self.run_task(task) };
		// SAFETY: as above.
		unsafe { *self.waited.get() = was };
	}

	/// [`Home::run`]'s run of `task`.
	///
	/// # Safety
	/// On JavaScript's thread.
	unsafe fn run_task(&'static self, task: Task) {
		match task {
			Task::Call(job) => job.run(),
			Task::Token(import, token) => {
				// SAFETY: the caller's contract.
				let out = unsafe { Out::new(self) };
				out.notify(import, token);
			}
			Task::Drain => rt::Thread::drain_here(),
		}
	}

	/// Run the tasks queued by now, but none queued meanwhile, so a steady producer can't
	/// hold this thread.
	///
	/// # Safety
	/// On JavaScript's thread.
	unsafe fn run_queued(&'static self) {
		let queued = self.lock().len();
		for _ in 0..queued {
			let Some(task) = self.pop() else { break };
			// SAFETY: the caller's contract.
			unsafe { self.run(task) };
		}
	}

	/// Run `f`, which calls into JavaScript, on its thread, from another, as a job it runs
	/// while this thread waits.
	fn wait<R>(&'static self, what: &str, f: impl FnOnce(&mut Out) -> R) -> R {
		let mut result = MaybeUninit::uninit();
		let mut run = ManuallyDrop::new(|| {
			// SAFETY: a job runs on JavaScript's thread.
			let mut out = unsafe { Out::new(self) };
			result.write(f(&mut out));
		});
		// SAFETY: only this home's JS thread runs the job. The submitting thread
		// waits below, keeping the closure alive until completion or abandonment.
		let (job, submitted) = unsafe { Job::submit(Run::new(&mut run)) };
		if !self.push(Task::Call(job)) {
			rt::fail(what, "the JavaScript it calls into has exited");
		}
		// A home runs meanwhile what the JavaScript it calls asks of the values it holds, and
		// a waiter that is no home each call into Rust the JavaScript makes, as a Rust
		// callback's would run on its caller.
		match submitted.wait() {
			Outcome::Completed => {
				// SAFETY: the job is completed only once it ran.
				unsafe { result.assume_init() }
			}
			Outcome::Abandoned => rt::fail(what, "the JavaScript it calls into has exited"),
		}
	}

	/// Lend `run` to the waiter of the job this thread runs, if it is no home, else to a
	/// worker, which calls it once, and run each task queued for JavaScript's thread until it
	/// returns. Not generic, so every call shares this code.
	///
	/// # Safety
	/// On JavaScript's thread, and `run` makes only calls through the C ABI.
	#[inline(never)]
	unsafe fn serve_relays(&'static self, run: Run) {
		let done = AtomicUsize::new(0);
		let holder = rt::Carry::new();
		let lent = Lent {
			run,
			done: &raw const done,
			acting: rt::thread(),
			home: self,
			holder: &raw const holder,
		};
		// SAFETY: the caller's contract.
		let waited = unsafe { *self.waited.get() };
		// The waiter takes it from here, so it lives until the waiter is done with `lent`.
		let mut perform;
		match waited.is_null() {
			// SAFETY: the caller's contract; this waits below until the worker is done with `lent`.
			true => unsafe { self.lend(&raw const lent) },
			false => {
				let call = &raw const lent;
				// SAFETY: this waits below until the waiter is done with `lent`.
				perform = ManuallyDrop::new(move || unsafe { Lent::perform(call) });
				// SAFETY: the job runs, its waiter waiting, until this returns, which waits
				// below until the waiter is done with `lent`, so `perform` outlives its use.
				unsafe { (*waited).lend(Run::new(&mut perform)) }
			}
		}
		// The worker is this thread now, so what this one runs meanwhile but a job the worker
		// waits on, which acts as the worker, acts as another.
		let stand = rt::Stand::default();
		// SAFETY: this thread alone uses the stand-in until the worker returns.
		let mut acting = Some(unsafe { ActingGuard::enter(stand.id()) });
		// Once `run` returns, run only what was queued by then, which `done` counts: such as a
		// free its call made, which Rust ran before it returned. What is queued later the
		// event loop was told of, so a steady producer can't hold this thread.
		let queued = || self.pushed.load(Ordering::Acquire) != self.popped.load(Ordering::Acquire);
		loop {
			let woke = spin(|| (done.load(Ordering::Acquire) != 0 || queued()).then_some(()));
			let end = done.load(Ordering::Acquire);
			if end != 0 {
				drop(acting.take());
				while self.popped.load(Ordering::Acquire) < end - 1 {
					let Some(task) = self.pop() else { break };
					// SAFETY: the caller's contract.
					unsafe { self.run(task) };
				}
				if waited.is_null() {
					// SAFETY: on JavaScript's thread, whose nested calls each ended by now.
					unsafe { self.workers.get().depth -= 1 };
				}
				holder.give();
				break;
			}
			if let Some(task) = self.pop() {
				// SAFETY: the caller's contract.
				unsafe { self.run(task) };
				continue;
			}
			if woke.is_none() {
				let mut tasks = self.lock();
				// Against the worker's store of `done` and load of `parked`, so one sees the other's.
				self.parked.store(true, Ordering::SeqCst);
				if done.load(Ordering::SeqCst) == 0 && tasks.is_empty() {
					tasks = self.ready.wait(tasks).unwrap_or_else(|e| e.into_inner());
				}
				self.parked.store(false, Ordering::Relaxed);
				drop(tasks);
			}
		}
	}
}

impl Home {
	/// Run `f`, a call from JavaScript, at once if JavaScript holds no token, since then
	/// nothing it waits on can call into JavaScript, and runs no job whose waiter is no home.
	/// Else run it on that waiter, as a Rust callback's call would run on its caller, or on a
	/// [`Worker`], while JavaScript's thread runs each task queued until `f` returns. What runs
	/// it acts as this thread does for the handles `f` borrows, as does this one for each
	/// job's.
	///
	/// # Safety
	/// A call from JavaScript of this home's environment, and `f` is a call through the C
	/// ABI, which, with what it captures and returns, may run on a worker while this thread
	/// waits; this thread may then receive, use, and drop what `f` returned. `R` is not bound
	/// by `Send` because a C value, such as a handle's pointer, is not.
	#[inline]
	unsafe fn serve<R>(&'static self, f: impl FnOnce() -> R) -> R {
		let mut out = MaybeUninit::uninit();
		let mut run = ManuallyDrop::new(|| {
			out.write(f());
		});
		// SAFETY: the caller's contract, and `serve_run` returns once `run` returned.
		unsafe { self.serve_run(Run::new(&mut run)) };
		// SAFETY: as above.
		unsafe { out.assume_init() }
	}

	/// [`Home::serve`]'s run of `run`, apart from each call, so each stub holds its call
	/// once: inlined into both of its ways to run, each call was there twice, 1.1 MiB of
	/// moq's addon.
	///
	/// # Safety
	/// As [`Home::serve`]'s.
	#[inline(never)]
	unsafe fn serve_run(&'static self, run: Run) {
		// Only this thread makes a token, so none appears before `run` returns. A job's
		// waiter that is no home runs the call, whose JavaScript waits on it.
		// SAFETY: the caller's contract.
		match unsafe { self.relays() == 0 && self.waited.get().is_null() } {
			// SAFETY: the caller's contract.
			true => unsafe { run.run() },
			// SAFETY: as above.
			false => unsafe { self.serve_relays(run) },
		}
		if rt::Thread::made() {
			// SAFETY: as above.
			unsafe { self.drains() };
		}
	}

	/// Give JavaScript's thread a wake that queues a drain, once: a value it made that is not
	/// `Send` is then freed on it, though another thread drops it.
	///
	/// # Safety
	/// On JavaScript's thread.
	#[cold]
	unsafe fn drains(&'static self) {
		// SAFETY: the caller's contract.
		let draining = unsafe { self.draining.get() };
		if !std::mem::replace(draining, true) {
			// SAFETY: a home `register` made.
			let home = unsafe { self.arc() };
			rt::Thread::wake_here(Arc::new(move || {
				home.push(Task::Drain);
			}));
		}
	}

	/// Run `call` on the worker of the depth of the calls JavaScript's thread waits on, or a
	/// new one.
	///
	/// # Safety
	/// On JavaScript's thread, which waits until `call` is done before it returns.
	unsafe fn lend(&self, call: *const Lent) {
		// SAFETY: the caller's contract.
		let workers = unsafe { self.workers.get() };
		if workers.depth == workers.all.len() {
			let worker = Arc::new(Worker {
				call: AtomicPtr::new(null_mut()),
				stopped: AtomicBool::new(false),
				parked: AtomicBool::new(false),
				lock: Mutex::new(()),
				ready: Condvar::new(),
			});
			let parked = worker.clone();
			let thread = std::thread::spawn(move || parked.park());
			workers.all.push((worker, thread));
		}
		let worker = &workers.all[workers.depth].0;
		workers.depth += 1;
		// Against `next`'s store of `parked` and load of `call`, so one of them sees the other's.
		worker.call.store(call.cast_mut(), Ordering::SeqCst);
		worker.wake();
	}
}

struct Workers {
	/// The workers, one for each depth of the calls JavaScript's thread waits on, which nest:
	/// a spawn per call costs about three times a handoff to one.
	all: Vec<(Arc<Worker>, std::thread::JoinHandle<()>)>,
	/// How many calls JavaScript's thread waits on.
	depth: usize,
}

/// A thread that runs a call from JavaScript while JavaScript's thread serves.
struct Worker {
	/// The call lent to it, which its lender keeps alive until the call's done, or null.
	call: AtomicPtr<Lent>,
	/// Whether its environment was torn down, so it ends.
	stopped: AtomicBool,
	/// Whether it waits on `ready`, under `lock`: else it spins, and nothing need wake it.
	parked: AtomicBool,
	lock: Mutex<()>,
	ready: Condvar,
}

/// A call lent by `home`'s JavaScript thread to a worker, or to the waiter of a job it runs,
/// which acts as `acting` while `run` runs, and tells it once `run` returned by setting `done`
/// to 1 more than how many tasks were queued.
struct Lent {
	run: Run,
	done: *const AtomicUsize,
	acting: usize,
	home: &'static Home,
	/// The status holder `run` left, as its status reaches JavaScript's thread.
	holder: *const rt::Carry,
}

impl Worker {
	/// Wake it if it parked, to take what changed.
	fn wake(&self) {
		if self.parked.load(Ordering::SeqCst) {
			let _lock = self.lock.lock().unwrap_or_else(|e| e.into_inner());
			self.ready.notify_one();
		}
	}

	/// End it, between calls.
	fn stop(&self) {
		self.stopped.store(true, Ordering::SeqCst);
		self.wake();
	}

	/// The next call lent, spinning for it a while before parking, or none once stopped.
	fn next(&self) -> Option<*const Lent> {
		let take = || {
			let call = self.call.swap(null_mut(), Ordering::SeqCst);
			match call.is_null() {
				false => Some(Some(call.cast_const())),
				true => self.stopped.load(Ordering::SeqCst).then_some(None),
			}
		};
		if let Some(call) = spin(take) {
			return call;
		}
		let mut lock = self.lock.lock().unwrap_or_else(|e| e.into_inner());
		self.parked.store(true, Ordering::SeqCst);
		loop {
			if let Some(call) = take() {
				self.parked.store(false, Ordering::Relaxed);
				return call;
			}
			lock = self.ready.wait(lock).unwrap_or_else(|e| e.into_inner());
		}
	}

	/// Run each call lent to this worker, idle between them, until it is stopped.
	fn park(self: Arc<Self>) {
		while let Some(call) = self.next() {
			// SAFETY: its lender waits until it is done.
			unsafe { Lent::perform(call) };
		}
	}
}

impl Lent {
	/// Run `call` on this thread, acting as its lender meanwhile, then tell the lender,
	/// touching nothing of `call` after.
	///
	/// # Safety
	/// Its lender waits until it is done.
	unsafe fn perform(call: *const Lent) {
		// SAFETY: its lender waits until `done`, which this sets last.
		let Lent {
			run,
			done,
			acting,
			home,
			holder,
		} = unsafe { call.read() };
		{
			// SAFETY: the lender uses a stand-in until this call finishes.
			let _acting = unsafe { ActingGuard::enter(acting) };
			// A panic here would leave JavaScript's thread waiting forever, so it aborts, as
			// one through the C ABI would.
			// SAFETY: the lending thread waits until `done`.
			if std::panic::catch_unwind(AssertUnwindSafe(|| unsafe { run.run() })).is_err() {
				rt::fail("node", "a call from JavaScript panicked");
			}
		}
		// SAFETY: the lender is alive until `done`.
		unsafe { (*holder).keep() };
		// SAFETY: the lender is alive until this, after which this touches none of it.
		unsafe { (*done).store(home.pushed.load(Ordering::SeqCst) + 1, Ordering::SeqCst) };
		if home.parked.load(Ordering::SeqCst) {
			// Under the lock its wait holds until it waits, so this wakes it.
			let _tasks = home.lock();
			home.ready.notify_all();
		}
	}
}

/// Run `f`, a call from JavaScript, as [`Home::serve`] does for the environment whose
/// JavaScript runs on this thread.
///
/// # Safety
/// As [`Home::serve`]'s.
#[inline]
pub unsafe fn serve<R>(f: impl FnOnce() -> R) -> R {
	match here() {
		// SAFETY: the caller's contract.
		Some(home) => unsafe { home.serve(f) },
		None => rt::fail("node", "a call from JavaScript off JavaScript's thread"),
	}
}

/// Run what a home queued for JavaScript's thread while it waited on the home's call, if
/// this is that thread: a wake a poll there made runs before the call returns, as one on
/// JavaScript's own thread does at once, so a future progresses only as JavaScript awaits,
/// as on the web, rather than when the event loop next serves its queue.
fn waited() {
	if let Some(home) = here()
		&& home.pushed.load(Ordering::Acquire) != home.popped.load(Ordering::Acquire)
	{
		// SAFETY: on JavaScript's thread, in a call from it.
		unsafe { home.run_queued() };
	}
}

/// The thread-safe function's finalizer, as the environment is torn down and before Node frees
/// it: no thread calls it after, and what is queued then or later is abandoned. It lets go of
/// the hold of its home, `home`, it had.
unsafe extern "C" fn on_freed(_: Env, home: *mut c_void, _: *mut c_void) {
	// SAFETY: `register` gave the thread-safe function a hold of the home.
	let home = unsafe { Arc::from_raw(home.cast_const().cast::<Home>()) };
	{
		let _telling = home.telling.lock().unwrap_or_else(|e| e.into_inner());
		home.tsfn.store(null_mut(), Ordering::Release);
	}
	home.exit();
}

/// The event loop's run of what other threads queued for `home`, as the thread-safe function
/// calls it.
unsafe extern "C" fn on_loop(env: Env, _: Value, home: *mut c_void, _: *mut c_void) {
	// A null environment is Node emptying the queue after the finalizer, which may have let
	// go of the last hold of the home and already told each waiting call it was abandoned.
	if env.is_null() {
		return;
	}
	// SAFETY: the thread-safe function holds its home until its finalizer, before which it
	// calls this only with an environment.
	let home = unsafe { &*home.cast_const().cast::<Home>() };
	// SAFETY: a non-null environment calls on JavaScript's thread.
	if unsafe { *home.gone.get() } {
		home.exit();
		return;
	}
	home.told.store(false, Ordering::Release);
	// SAFETY: the queue drains on the environment thread.
	// The home is its environment's, which is alive, so it outlives the call.
	unsafe {
		let home: &'static Home = &*std::ptr::from_ref(home);
		// A terminating worker can still supply an environment after V8
		// has stopped accepting calls, before the cleanup hook runs.
		if *home.initialized.get() && !Cx::new(home).callable() {
			return;
		}
		home.run_queued();
	}
}
unsafe extern "C" fn rust2_wake(data: *mut c_void) {
	token(0, data);
}

unsafe extern "C" fn rust2_waker_drop(data: *mut c_void) {
	token(1, data);
}

pub unsafe extern "C" fn free(data: *mut c_void) {
	token(2, data);
}

/// Call import `import` with the token `data` on the JavaScript thread of its environment,
/// which nothing waits on: at once there, or else once it runs what this queues.
fn token(import: usize, data: *mut c_void) {
	match route(data as usize) {
		Route::Here(home) => {
			// SAFETY: on JavaScript's thread.
			let out = unsafe { Out::new(home) };
			out.notify(import, data as usize);
		}
		Route::Away(home) => {
			home.push(Task::Token(import, data as usize));
		}
		// One JavaScript has exited has nothing left to wake or close.
		Route::Gone => {}
	}
}
unsafe fn call<R>(data: *mut c_void, what: &str, f: impl FnOnce(&mut Out) -> R) -> R {
	match route(data as usize) {
		Route::Here(home) => {
			// SAFETY: on JavaScript's thread.
			let mut out = unsafe { Out::new(home) };
			f(&mut out)
		}
		Route::Away(home) => {
			// SAFETY: this holds the home until its job ran.
			let held: &'static Home = unsafe { &*Arc::as_ptr(&home) };
			held.wait(what, f)
		}
		Route::Gone => rt::fail(what, "the JavaScript it calls into has exited"),
	}
}

pub unsafe fn register(env: Env, exports: Value) -> Value {
	let api = API.get_or_init(resolve);
	if here().is_some() {
		// SAFETY: the caller's contract.
		unsafe {
			(api.throw_error)(
				env,
				null(),
				c"the addon is loaded already in an environment on this thread: load it once".as_ptr(),
			)
		};
		return null_mut();
	}
	let home = Arc::new(Home::new(env));
	let at = Arc::as_ptr(&home);
	HERE.set(at);
	relay::on_wait(Some(waited));
	let natives: [(&CStr, Callback); 1] = [(c"$init", native_init)];
	// runs after its own, and holds the home until then, as the thread-safe function does
	// until its finalizer.
	unsafe {
		ok(
			(api.add_env_cleanup_hook)(env, on_teardown, Arc::into_raw(home.clone()).cast_mut().cast()),
			"the environment's cleanup hook",
		);
		for (name, f) in &natives {
			let mut function = null_mut();
			ok(
				(api.create_function)(env, name.as_ptr(), usize::MAX, *f, at.cast_mut().cast(), &mut function),
				"a function",
			);
			ok(
				(api.set_named_property)(env, exports, name.as_ptr(), function),
				"an export",
			);
		}
		let mut name = null_mut();
		let label = c"rust2";
		ok(
			(api.create_string_utf8)(env, label.as_ptr(), usize::MAX, &mut name),
			"a name",
		);
		let held = Arc::into_raw(home.clone()).cast_mut().cast();
		let mut tsfn = null_mut();
		ok(
			(api.create_threadsafe_function)(
				env,
				null_mut(),
				null_mut(),
				name,
				0,
				1,
				held,
				Some(on_freed),
				held,
				Some(on_loop),
				&mut tsfn,
			),
			"the thread-safe function",
		);
		ok(
			(api.unref_threadsafe_function)(env, tsfn),
			"the thread-safe function's reference",
		);
		home.tsfn.store(tsfn, Ordering::Release);
	}
	exports
}

/// The environment's cleanup hook, as it is torn down: let go of its home, `home`.
unsafe extern "C" fn on_teardown(home: *mut c_void) {
	// SAFETY: `register` gave the hook a hold of the home, and Node runs it on JavaScript's
	// thread once JavaScript can no longer run.
	unsafe {
		let home = Arc::from_raw(home.cast_const().cast::<Home>());
		home.teardown();
	}
}

// Errors are handles, with no pending exception. Destructors may themselves call JS.
pub type JsResult<T> = Result<T, Value>;
struct Root(Env, Ref);
impl Root {
	fn new(env: Env, v: Value) -> Self {
		let mut r = null_mut();
		// SAFETY: callers root only objects, functions and symbols of this environment.
		unsafe { ok((api().create_reference)(env, v, 1, &mut r), "root") };
		Self(env, r)
	}
	fn value(&self) -> Value {
		let mut v = null_mut();
		// SAFETY: on the environment thread.
		unsafe { ok((api().get_reference_value)(self.0, self.1, &mut v), "root value") };
		v
	}
}
impl Drop for Root {
	fn drop(&mut self) {
		// SAFETY: local state is drained before the environment exits.
		unsafe {
			(api().delete_reference)(self.0, self.1);
		}
	}
}
/// A `Copy` value owns nothing, so JavaScript holds it outright, as the words of a BigInt in
/// a private field, with no table to fill nor finalizer to run. The environment signs the
/// words and their type with a key of its own, and takes back only what it signed: no
/// caller, sibling addon or substituted `@rust2/std` makes a value of bytes Rust did not.
#[repr(C)]
union Sealed<T: Copy> {
	value: MaybeUninit<T>,
	/// The value's words, then its seal.
	words: MaybeUninit<(T, [u64; 2])>,
}
impl<T: Copy + 'static> Sealed<T> {
	/// How many words the value takes, before its seal.
	const WORDS: usize = size_of::<T>().div_ceil(8);
	const FITS: () = assert!(size_of::<Self>() >= (Self::WORDS + 1) * 8);

	fn new(cx: &Cx, value: T) -> JsResult<Value> {
		let () = Self::FITS;
		let mut raw = Self {
			words: MaybeUninit::zeroed(),
		};
		// An opaque value has no padding, so every byte stays initialized.
		raw.value = MaybeUninit::new(value);
		let words = (&raw mut raw).cast::<u64>();
		// SAFETY: initialized, and as many words as `FITS` proved.
		unsafe {
			words.add(Self::WORDS).write(Self::seal(cx, words));
		}
		cx.words(words, Self::WORDS + 1)
	}

	/// The value of the BigInt `v`, if this environment sealed it as a `T`.
	fn open(cx: &Cx, v: Value) -> Option<T> {
		let () = Self::FITS;
		let mut raw = Self {
			words: MaybeUninit::zeroed(),
		};
		let words = (&raw mut raw).cast::<u64>();
		cx.read_words(v, words, Self::WORDS + 1)?;
		// SAFETY: zeroed, and as many words as `FITS` proved. The seal shows `new` read these
		// words of a `T`.
		unsafe { (words.add(Self::WORDS).read() == Self::seal(cx, words)).then(|| raw.value.assume_init()) }
	}

	/// # Safety
	/// `words` points to the value's initialized words.
	unsafe fn seal(cx: &Cx, words: *const u64) -> u64 {
		// SAFETY: the caller's contract.
		let words = unsafe { std::slice::from_raw_parts(words, Self::WORDS) };
		cx.local(|l| l.seal.hash_one((std::any::TypeId::of::<T>(), words)))
	}
}
/// Spreads ids over a table: each is handed out once and in order, never chosen by a caller.
#[derive(Default)]
struct Id(u64);
impl Hasher for Id {
	fn finish(&self) -> u64 {
		self.0
	}
	fn write(&mut self, _: &[u8]) {
		unreachable!("an id is one usize")
	}
	fn write_usize(&mut self, n: usize) {
		// Fibonacci hashing, folded so the low bits, which pick the bucket, take in the rest.
		let n = (self.0 ^ n as u64).wrapping_mul(0x9e37_79b9_7f4a_7c15);
		self.0 = n ^ n >> 32;
	}
}
type Ids<T> = HashMap<usize, T, BuildHasherDefault<Id>>;
/// What an object JavaScript holds by its id stands for.
#[derive(Clone)]
enum Object {
	Handle(Rc<Handle>),
	Bytes(Rc<Bytes>),
	Loan(Rc<Loan>),
	Waker(Rc<Wake>),
}
/// The fields of an object, in order: each environment makes the function that builds or
/// reads one, once, by this static's address.
pub struct Shape {
	pub names: &'static [&'static CStr],
	/// How `@rust2/std`'s `reader` or `maker` passes each: as it is, if this doesn't say.
	pub how: &'static [u8],
}
// Keep the helper names, their typed indices and the size of the table together.
// Only initialization looks up a property by name.
macro_rules! helpers {
	($($local:ident),+; $($key:ident: $name:literal),+; $($bound:ident: $member:literal),+ $(,)?) => {
		#[derive(Clone, Copy)]
		pub enum Key { $($local,)* $($key,)* $($bound,)* }
		impl Key {
			const STD: &'static [(Self, &'static CStr)] = &[$((Self::$key, $name),)*];
			/// The members of what its `addonMake` returns.
			const ADDON: &'static [(Self, &'static CStr)] = &[$((Self::$bound, $member),)*];
			const LEN: usize = [$(Self::$local,)* $(Self::$key,)* $(Self::$bound,)*].len();
		}
		struct Cache([Option<Root>; Key::LEN]);
		impl Default for Cache {
			fn default() -> Self {
				Self(std::array::from_fn(|_| None))
			}
		}
	};
}
helpers! {
	Error, RangeError, TypeError, String, Map, Set, QueueMicrotask, From, TypedSet, StrText, Snapshot, Noop, Exports, Resume;
	Str: c"str",
	CharCode: c"charCode",
	CharOf: c"charOf",
	NonZero: c"nonZero",
	NonZeroGet: c"nonZeroGet",
	BytesFromCopy: c"bytesFromCopy",
	AddonMake: c"addonMake",
	CallCancel: c"callCancel",
	Ready: c"ready",
	Failed: c"failed",
	StrUtf8Length: c"strUtf8Length",
	StrUtf8Into: c"strUtf8Into",
	StaticStrLength: c"staticStrLength",
	StaticStrInto: c"staticStrInto",
	StaticBytesLength: c"staticBytesLength",
	StaticBytesInto: c"staticBytesInto",
	StatusError: c"statusError",
	Ok: c"Ok",
	Err: c"Err",
	Some: c"Some",
	None: c"None",
	UnitError: c"UnitError",
	I128Of: c"i128Of",
	I128Words: c"i128Words",
	Cancelled: c"Cancelled";
	Opaque: c"opaque",
	Handle: c"handle",
	Lent: c"lent",
	Id: c"id",
	Bytes: c"bytes",
	Copied: c"copied",
	BytesArg: c"bytesArg",
	Tagged: c"tagged",
	Waker: c"waker",
	Subscribe: c"subscribe",
	Pend: c"pend",
	Settled: c"settled",
	Stream: c"stream",
	Maker: c"maker",
	Reader: c"reader",
	Done: c"done",
}
/// Takes the arguments `@rust2/std` passes [`sink`].
type Take<'a> = dyn FnMut(Info) -> JsResult<()> + 'a;
#[derive(Default)]
struct Local {
	cache: Cache,
	/// The function that builds each [`Shape`], by its address, and the one that reads it.
	makers: Ids<Root>,
	readers: Ids<Root>,
	/// What borrows as each tag, and what makes a reference to one, by the tag's address and
	/// length.
	tags: HashMap<(usize, usize), (Root, Root), BuildHasherDefault<Id>>,
	/// What JavaScript's objects stand for.
	objects: Ids<Object>,
	last_object: usize,
	/// What Rust may call into JavaScript by, from any thread.
	tokens: Ids<Rc<Entry>>,
	/// Wakers, apart from `tokens`: a wake only queues a microtask, which no thread waits on.
	wakers: Ids<Rc<Entry>>,
	/// The last token handed out, of a waker or a pending call too.
	last_token: usize,
	/// The empty lists of calls that returned, each for a later call's holds.
	holds: Vec<Vec<Hold>>,
	pending: Ids<Rc<Pending>>,
	/// The pending calls woken, each to poll in the microtask its wake queued.
	woken: VecDeque<usize>,
	/// What takes the arguments of the next [`sink`] call.
	take: Option<*mut Take<'static>>,
	/// The key [`Sealed`] values are signed with.
	seal: RandomState,
}
/// What a call keeps until it returns.
#[expect(dead_code, reason = "held for their drops")]
enum Hold {
	Handle(Rc<Handle>),
	/// A handle whose value the call borrows, so it must still be open as the call starts.
	Borrowed(Rc<Handle>),
	/// A reference the call borrows through, which turns [`Hold::Active`] as the call starts.
	Loan(Rc<Loan>),
	Active(Active),
	Bytes(Rc<Bytes>),
	/// A buffer the call takes as it starts.
	Transfer(Buffer),
	Copy(Vec<u8>),
	Items(Box<dyn Any>),
}
pub struct Cx {
	home: &'static Home,
	env: Env,
	this: Value,
	holds: RefCell<Vec<Hold>>,
	taking: Cell<bool>,
	staged: RefCell<Vec<(usize, Token)>>,
	/// The handles lent to JavaScript for this callback alone.
	lent: RefCell<Vec<usize>>,
	receiver: Cell<Receiver>,
}
/// What a call borrows as its receiver, which the read of a record after it borrows too,
/// saving a call into JavaScript.
#[derive(Clone, Copy)]
enum Receiver {
	None,
	Next(Value, Borrow),
	Borrowed(rt::Ref),
}
/// How a call borrows an argument.
#[derive(Clone, Copy)]
pub struct Borrow {
	pub tag: &'static str,
	/// What its handles are, if it has any.
	pub kind: Option<Kind>,
	pub exclusive: bool,
}
impl Cx {
	fn new(home: &'static Home) -> Self {
		// SAFETY: constructed on the home thread while it owns the environment.
		Self {
			home,
			env: unsafe { *home.env.get() },
			this: null_mut(),
			holds: Default::default(),
			taking: Cell::new(false),
			staged: Default::default(),
			lent: Default::default(),
			receiver: Cell::new(Receiver::None),
		}
	}
	fn local<T>(&self, f: impl FnOnce(&mut Local) -> T) -> T {
		// SAFETY: only synchronous table access, no reentry or destruction inside f.
		unsafe { f(self.home.local.get()) }
	}
	fn hold(&self, v: Hold) {
		let mut holds = self.holds.borrow_mut();
		if holds.capacity() == 0 {
			// One an earlier call is done with saves an allocation, and Drop gives it back.
			*holds = self.local(|l| l.holds.pop()).unwrap_or_default();
		}
		holds.push(v)
	}
	// Only inline fields of a by-value argument transfer a Bytes owner. The C
	// ABI borrows list elements, views, value nodes and shared receivers.
	pub fn argument<T>(&self, f: impl FnOnce() -> JsResult<T>) -> JsResult<T> {
		let old = self.taking.replace(true);
		let result = f();
		self.taking.set(old);
		result
	}
	pub fn commit(&self) -> JsResult<()> {
		// Getters may retire an owner while converting other arguments. Once Rust takes the
		// borrow, reentrant disposal must fail instead.
		for hold in self.holds.borrow_mut().iter_mut() {
			match hold {
				Hold::Borrowed(h) => h.open(self)?,
				Hold::Loan(loan) => {
					if loan.closed.get() {
						return self.error("Ref is closed");
					}
					loan.active.set(loan.active.get() + 1);
					*hold = Hold::Active(Active(loan.clone()));
				}
				_ => {}
			}
		}
		// A custom then can reject synchronously while another argument is
		// still being converted. Only a rejection Rust accepted is fatal.
		for &(id, kind) in self.staged.borrow().iter() {
			if matches!(kind, Token::Promise(_)) {
				let entry = self.find(id);
				entry.accepted.set(true);
				if let Some((Settlement::Fatal, reason)) = &*entry.result.borrow() {
					self.abort("a future given to Rust", self.at(reason.value(), 0)?)
				}
			}
		}
		// Rust owns these from here.
		let transfer = |hold: &mut Hold| matches!(hold, Hold::Transfer(_));
		self.holds.borrow_mut().extract_if(.., transfer).for_each(std::mem::forget);
		self.staged.borrow_mut().retain(|(_, k)| matches!(k, Token::Lent));
		Ok(())
	}
	fn status(&self, s: Status) -> JsResult<()> {
		if s == 0 {
			return Ok(());
		}
		let mut e = null_mut();
		// SAFETY: on the JS thread, capture and clear any exception before unwinding.
		unsafe { ok((api().get_and_clear_last_exception)(self.env, &mut e), "exception") };
		// JavaScript can throw undefined. It is also what Node returns
		// when a failing operation left no exception to clear.
		if e.is_null() || (s != NAPI_PENDING_EXCEPTION && self.absent(e)) {
			self.range("invalid Node-API argument")
		} else {
			Err(e)
		}
	}
	fn type_error<T>(&self, msg: &str) -> JsResult<T> {
		Err(self.construct(self.cached(Key::TypeError), &[self.str(msg)])?)
	}
	fn error<T>(&self, msg: &str) -> JsResult<T> {
		Err(self.construct(self.cached(Key::Error), &[self.str(msg)])?)
	}
	pub fn range<T>(&self, msg: &str) -> JsResult<T> {
		Err(self.construct(self.cached(Key::RangeError), &[self.str(msg)])?)
	}
	pub fn on(&self, mask: u64, name: &str) -> JsResult<()> {
		if mask & (1 << TARGET) == 0 {
			self.error(&format!("{name}: the library's target lacks it"))
		} else {
			Ok(())
		}
	}
	pub fn check(&self, status: i32, name: &str) -> JsResult<()> {
		if status == 0 {
			return Ok(());
		}
		let holder = super::holder().map_or_else(|| self.undefined(), |s| self.str(&s));
		Err(self.std(Key::StatusError, &[self.int32(status), self.str(name), holder])?)
	}
	fn put(&self, k: Key, v: Value) {
		let r = Root::new(self.env, v);
		drop(self.local(|l| l.cache.0[k as usize].replace(r)))
	}
	pub fn cached(&self, k: Key) -> Value {
		self.local(|l| l.cache.0[k as usize].as_ref().unwrap().value())
	}
	pub fn std(&self, k: Key, args: &[Value]) -> JsResult<Value> {
		self.call(self.undefined(), self.cached(k), args)
	}
	pub fn apply(&self, v: Value, method: Option<&CStr>, args: &[Value]) -> JsResult<Value> {
		match method {
			Some(k) => self.call(v, self.get(v, k)?, args),
			None => self.call(self.undefined(), v, args),
		}
	}
	fn call(&self, this: Value, f: Value, args: &[Value]) -> JsResult<Value> {
		let mut v = null_mut();
		// SAFETY: the argument slice lives through the synchronous call.
		self.status(unsafe { (api().call_function)(self.env, this, f, args.len(), args.as_ptr(), &mut v) })?;
		Ok(v)
	}
	fn construct(&self, f: Value, args: &[Value]) -> JsResult<Value> {
		let mut v = null_mut();
		// SAFETY: all arguments belong to this invocation.
		self.status(unsafe { (api().new_instance)(self.env, f, args.len(), args.as_ptr(), &mut v) })?;
		Ok(v)
	}
	pub fn get(&self, v: Value, k: &CStr) -> JsResult<Value> {
		let mut out = null_mut();
		// SAFETY: the property is nul-terminated.
		self.status(unsafe { (api().get_named_property)(self.env, v, k.as_ptr(), &mut out) })?;
		Ok(out)
	}
	pub fn set(&self, v: Value, k: &CStr, x: Value) -> JsResult<()> {
		// SAFETY: property and value are live through this call.
		self.status(unsafe { (api().set_named_property)(self.env, v, k.as_ptr(), x) })
	}
	fn plain(&self) -> Value {
		let mut v = null_mut();
		// SAFETY: writes a fresh handle in the enclosing scope.
		unsafe { ok((api().create_object)(self.env, &mut v), "object") };
		v
	}
	/// The function `key` makes for `shape`, kept in the table `of` picks.
	fn shape(&self, shape: &'static Shape, key: Key, of: fn(&mut Local) -> &mut Ids<Root>) -> JsResult<Value> {
		let at = std::ptr::from_ref(shape).addr();
		if let Some(f) = self.local(|l| of(l).get(&at).map(Root::value)) {
			return Ok(f);
		}
		let names = shape.names.iter().map(|n| self.str(&n.to_string_lossy())).collect::<Vec<_>>();
		let how = shape.how.iter().map(|&h| self.uint32(h.into())).collect::<Vec<_>>();
		let f = self.std(key, &[self.array(&names)?, self.array(&how)?])?;
		let root = Root::new(self.env, f);
		self.local(|l| of(l).insert(at, root));
		Ok(f)
	}
	/// An object of the fields `values`. One call into JavaScript builds it, a third of what
	/// setting each property from here costs.
	pub fn object<const N: usize>(&self, shape: &'static Shape, values: [Value; N]) -> JsResult<Value> {
		if N == 0 {
			return Ok(self.plain());
		}
		self.call(self.undefined(), self.shape(shape, Key::Maker, |l| &mut l.makers)?, &values)
	}
	/// What `read` makes of the fields of `v`, all read before it runs. It gives no [`Value`]
	/// of its own, whose scope ends with it.
	pub fn fields<T, const N: usize>(
		&self,
		v: Value,
		shape: &'static Shape,
		read: impl FnOnce([Value; N]) -> JsResult<T>,
	) -> JsResult<T> {
		if N == 0 {
			return read([null_mut(); N]);
		}
		let f = self.shape(shape, Key::Reader, |l| &mut l.readers)?;
		let (out, _) = match self.receiver.get() {
			Receiver::Next(receiver, how) => {
				let borrow = self.tagged(how.tag, |(borrow, _)| borrow)?;
				let read = |args: Received<N>| {
					let borrowed = self.borrowed_node(args.receiver, how.tag)?;
					self.receiver.set(Receiver::Borrowed(self.borrowed_as(borrowed, how)?));
					read(args.fields)
				};
				self.sunk(read, f, &[v, borrow, receiver])?
			}
			_ => self.sunk(read, f, &[v])?,
		};
		out.ok_or(self.undefined())
	}
	/// Borrow the receiver `v`, by [`Cx::receiver`], as the call reads the record after it.
	pub fn receive(&self, v: Value, how: Borrow) {
		self.receiver.set(Receiver::Next(v, how))
	}
	/// The receiver [`Cx::receive`] named.
	pub fn receiver(&self) -> JsResult<rt::Ref> {
		match self.receiver.replace(Receiver::None) {
			Receiver::Borrowed(r) => Ok(r),
			Receiver::Next(v, how) => self.borrow(v, how),
			Receiver::None => self.error("a call without its receiver"),
		}
	}
	/// Call `f` with `args`: it passes [`sink`] what it reads of them, which `read` takes, and
	/// returns the rest.
	fn sunk<T, A: Arguments>(
		&self,
		read: impl FnOnce(A) -> JsResult<T>,
		f: Value,
		args: &[Value],
	) -> JsResult<(Option<T>, Value)> {
		let (mut read, mut out) = (Some(read), None);
		let mut take = |info| {
			let args = arguments(self.env, info, null_mut());
			if let Some(read) = read.take() {
				out = Some(read(args)?);
			}
			Ok(())
		};
		let take: *mut Take<'_> = &raw mut take;
		// SAFETY: only the lifetime changes. It is taken back below, before `take` ends.
		let take = unsafe { std::mem::transmute::<*mut Take<'_>, *mut Take<'static>>(take) };
		// A getter `f` runs may make calls of its own, each of which puts this back.
		let was = self.local(|l| l.take.replace(take));
		let result = self.call(self.undefined(), f, args);
		self.local(|l| l.take = was);
		Ok((out, result?))
	}
	pub fn at(&self, v: Value, i: u32) -> JsResult<Value> {
		let mut out = null_mut();
		// SAFETY: an indexed read returns a handle of this scope.
		self.status(unsafe { (api().get_element)(self.env, v, i, &mut out) })?;
		Ok(out)
	}
	pub fn array(&self, items: &[Value]) -> JsResult<Value> {
		let mut v = null_mut();
		// SAFETY: writes only initialized elements to a fresh array.
		unsafe {
			self.status((api().create_array_with_length)(self.env, items.len(), &mut v))?;
			for (i, &item) in items.iter().enumerate() {
				self.status((api().set_element)(self.env, v, i as u32, item))?;
			}
		}
		Ok(v)
	}
	fn ty(&self, v: Value) -> i32 {
		let mut t = 0;
		// SAFETY: v is live in this scope.
		unsafe { ok((api().typeof_)(self.env, v, &mut t), "type") };
		t
	}
	pub fn absent(&self, v: Value) -> bool {
		self.ty(v) == 0
	}
	pub fn none(&self, v: Value) -> JsResult<bool> {
		let mut equal = false;
		// SAFETY: compares two live handles.
		self.status(unsafe { (api().strict_equals)(self.env, v, self.cached(Key::None), &mut equal) })?;
		Ok(equal)
	}
	pub fn unit_error(&self) -> JsResult<Value> {
		self.construct(self.cached(Key::UnitError), &[])
	}
	pub fn str(&self, s: &str) -> Value {
		let mut v = null_mut();
		// SAFETY: the host copies exactly the supplied bytes.
		unsafe {
			ok(
				(api().create_string_utf8)(self.env, s.as_ptr().cast(), s.len(), &mut v),
				"string",
			)
		};
		v
	}
	pub fn string(&self, v: Value) -> JsResult<String> {
		let mut len = 0;
		// SAFETY: size queried for this immutable string, including space for NUL.
		unsafe {
			self.status((api().get_value_string_utf8)(self.env, v, null_mut(), 0, &mut len))?;
			let mut b = vec![0; len + 1];
			self.status((api().get_value_string_utf8)(
				self.env,
				v,
				b.as_mut_ptr().cast(),
				b.len(),
				&mut len,
			))?;
			b.truncate(len);
			Ok(String::from_utf8_lossy(&b).into_owned())
		}
	}
}
macro_rules! make {
	($name:ident, $method:ident $(, $p:ident: $t:ty)*) => {
		pub fn $name(&self, $($p: $t),*) -> Value {
			let mut v = null_mut();
			// SAFETY: a primitive is allocated in the current handle scope.
			unsafe { ok((api().$method)(self.env, $($p,)* &mut v), stringify!($method)) };
			v
		}
	};
}
macro_rules! integer {
	($($t:ident),*) => {$(
		pub fn $t(&self, v: Value) -> JsResult<$t> {
			let n = self.double(v)?;
			if n.fract() != 0. || n < ($t::MIN as f64) || n > ($t::MAX as f64) {
				return self.range(&format!("{n} is no {}", stringify!($t)));
			}
			Ok(n as $t)
		}
	)*};
}
impl Cx {
	make!(undefined, get_undefined);
	make!(global, get_global);
	make!(boolean, get_boolean, b: bool);
	make!(int32, create_int32, n: i32);
	make!(uint32, create_uint32, n: u32);
	make!(number, create_double, n: f64);
	make!(big, create_bigint_int64, n: i64);
	integer!(u8, i8, u16, i16, u32, i32);
	pub fn bool(&self, v: Value) -> JsResult<bool> {
		let mut b = false;
		// SAFETY: the host checks the primitive's type before it writes.
		self.status(unsafe { (api().get_value_bool)(self.env, v, &mut b) })?;
		Ok(b)
	}
	fn double(&self, v: Value) -> JsResult<f64> {
		let mut n = 0.;
		// SAFETY: as for bool.
		self.status(unsafe { (api().get_value_double)(self.env, v, &mut n) })?;
		Ok(n)
	}
	fn bits(&self, v: Value) -> JsResult<i64> {
		let mut n = 0;
		let mut lossless = false;
		// SAFETY: the caller wants the low 64 bits.
		self.status(unsafe { (api().get_value_bigint_int64)(self.env, v, &mut n, &mut lossless) })?;
		Ok(n)
	}
	/// `v`, if it is a number: asking the host for one says so, for less than its type does.
	fn numeric(&self, v: Value) -> Option<f64> {
		let mut n = 0.;
		// SAFETY: writes a stack scalar.
		let status = unsafe { (api().get_value_double)(self.env, v, &mut n) };
		(status == 0).then_some(n)
	}
	/// The id `v` is, if it is one.
	fn numbered(&self, v: Value) -> Option<usize> {
		self.numeric(v).map(|n| n as usize)
	}
	pub fn u64(&self, v: Value) -> JsResult<u64> {
		if let Some(n) = self.numeric(v) {
			if n.fract() != 0. || !(0. ..=9007199254740991.).contains(&n) {
				return self.range("invalid u64");
			}
			return Ok(n as u64);
		}
		let hi = self.u32(self.get(v, c"hi")?)?;
		let lo = self.u32(self.get(v, c"lo")?)?;
		if hi < 0x200000 {
			return self.range("invalid u64 limbs");
		}
		Ok((hi as u64) << 32 | lo as u64)
	}
	pub fn i64(&self, v: Value) -> JsResult<i64> {
		if let Some(n) = self.numeric(v) {
			if n.fract() != 0. || n.abs() > 9007199254740991. {
				return self.range("invalid i64");
			}
			return Ok(n as i64);
		}
		let hi = self.i32(self.get(v, c"hi")?)?;
		let lo = self.u32(self.get(v, c"lo")?)?;
		let n = (hi as i64) << 32 | lo as i64;
		if n.unsigned_abs() <= 9007199254740991 {
			return self.range("invalid i64 limbs");
		}
		Ok(n)
	}
	pub fn usize(&self, v: Value) -> JsResult<usize> {
		self.u64(v).map(|n| n as usize)
	}
	pub fn isize(&self, v: Value) -> JsResult<isize> {
		self.i64(v).map(|n| n as isize)
	}
	pub fn u64v(&self, n: u64) -> Value {
		if n <= 9007199254740991 {
			self.number(n as f64)
		} else {
			self.limbs(self.uint32((n >> 32) as u32), n as u32)
		}
	}
	pub fn i64v(&self, n: i64) -> Value {
		if n.unsigned_abs() <= 9007199254740991 {
			self.number(n as f64)
		} else {
			self.limbs(self.int32((n >> 32) as i32), n as u32)
		}
	}
	fn limbs(&self, hi: Value, lo: u32) -> Value {
		// Without JavaScript, which a terminating worker refuses to run.
		let v = self.plain();
		for (k, n) in [(c"hi", hi), (c"lo", self.uint32(lo))] {
			self.set(v, k, n).unwrap_or_else(|_| rt::fail("node", "integer limbs"))
		}
		v
	}
	pub fn wide(&self, v: Value, signed: bool) -> JsResult<rt::U128> {
		if signed {
			let a = self.std(Key::I128Words, &[v])?;
			let half = |i| -> JsResult<u64> {
				Ok(self.u32(self.at(a, i)?)? as u64 | ((self.u32(self.at(a, i + 1)?)? as u64) << 32))
			};
			return Ok(rt::U128 {
				lo: half(0)?,
				hi: half(2)?,
			});
		}
		if self.ty(v) == 3 {
			return Ok(rt::U128 {
				lo: self.u64(v)?,
				hi: 0,
			});
		}
		let word = |k| self.u32(self.get(v, k)?).map(u64::from);
		let hi = word(c"hi")? << 32 | word(c"w2")?;
		let lo = word(c"w1")? << 32 | word(c"lo")?;
		if hi == 0 && lo <= 9007199254740991 {
			return self.range("invalid u128 limbs");
		}
		Ok(rt::U128 { hi, lo })
	}
	pub fn wide_value(&self, n: rt::U128, signed: bool) -> JsResult<Value> {
		let hi = (n.hi >> 32) as u32;
		let mid = self.uint32(n.hi as u32);
		let low = self.uint32((n.lo >> 32) as u32);
		let end = self.uint32(n.lo as u32);
		if signed {
			return self.std(Key::I128Of, &[self.int32(hi as i32), mid, low, end]);
		}
		if n.hi == 0 && n.lo <= 9007199254740991 {
			return Ok(self.number(n.lo as f64));
		}
		self.object(
			&Shape {
				names: &[c"hi", c"w2", c"w1", c"lo"],
				how: &[],
			},
			[self.uint32(hi), mid, low, end],
		)
	}
	pub fn f32(&self, v: Value) -> JsResult<f32> {
		if let Some(n) = self.numeric(v) {
			if n.is_nan() {
				return Ok(f32::NAN);
			}
			if n as f32 as f64 == n {
				return Ok(n as f32);
			}
		} else {
			let n = f32::from_bits(self.u32(self.get(v, c"bits")?)?);
			if n.is_nan() && n.to_bits() != f32::NAN.to_bits() {
				return Ok(n);
			}
		}
		self.range("invalid f32")
	}
	pub fn f64(&self, v: Value) -> JsResult<f64> {
		if let Some(n) = self.numeric(v) {
			return Ok(if n.is_nan() { f64::NAN } else { n });
		}
		let n = f64::from_bits(((self.u32(self.get(v, c"hi")?)? as u64) << 32) | self.u32(self.get(v, c"lo")?)? as u64);
		if n.is_nan() && n.to_bits() != f64::NAN.to_bits() {
			return Ok(n);
		}
		self.range("invalid f64")
	}
}

/// What a function takes: only [`Value`]s, in order.
///
/// # Safety
/// It is laid out as an array of them.
unsafe trait Arguments {}
// SAFETY: an array of them.
unsafe impl<const N: usize> Arguments for [Value; N] {}
/// A record's fields, and the receiver borrowed with them.
#[repr(C)]
struct Received<const N: usize> {
	fields: [Value; N],
	receiver: Value,
}
// SAFETY: `repr(C)` lays out N values, then one more.
unsafe impl<const N: usize> Arguments for Received<N> {}

fn arguments<A: Arguments>(env: Env, info: Info, this: *mut Value) -> A {
	let mut args = MaybeUninit::<A>::uninit();
	let mut len = size_of::<A>() / size_of::<Value>();
	// SAFETY: the host writes as many arguments as `A` holds, missing ones as undefined.
	unsafe {
		ok(
			(api().get_cb_info)(env, info, &mut len, args.as_mut_ptr().cast(), this, null_mut()),
			"arguments",
		);
		args.assume_init()
	}
}
pub unsafe fn entry<const N: usize>(env: Env, info: Info, f: impl FnOnce(&Cx, [Value; N]) -> JsResult<Value>) -> Value {
	let Some(home) = here() else { return null_mut() };
	let mut cx = Cx::new(home);
	if cx.env != env {
		return null_mut();
	}
	let args = arguments(env, info, &mut cx.this);
	let result = f(&cx, args);
	drop(cx);
	match result {
		Ok(v) => v,
		Err(e) => {
			// SAFETY: errors are rooted in this scope until this return.
			unsafe { (api().throw)(env, e) };
			null_mut()
		}
	}
}
pub unsafe fn invoke<R>(direct: bool, f: impl FnOnce() -> R) -> R {
	// SAFETY: no leaf runs here while another thread is lending this one its stack.
	unsafe {
		if direct && PROVEN && here().is_some_and(|h| h.waited.get().is_null()) {
			f()
		} else {
			serve(f)
		}
	}
}
impl Drop for Cx {
	fn drop(&mut self) {
		let holds = self.holds.get_mut();
		if holds.capacity() != 0 {
			// Dropping one may call back into the binding, which takes another list.
			let mut holds = std::mem::take(holds);
			holds.clear();
			self.local(|l| l.holds.push(holds))
		}
		for (id, kind) in std::mem::take(self.staged.get_mut()) {
			let entry = self.local(|l| l.table(kind).remove(&id));
			drop(entry)
		}
		for id in std::mem::take(self.lent.get_mut()) {
			self.forget(id)
		}
	}
}
struct Out {
	cx: Cx,
	_scope: Scope,
}
// Field order keeps all arguments live through the frame’s release callbacks.
struct Scope(Env, *mut c_void);
impl std::ops::Deref for Out {
	type Target = Cx;
	fn deref(&self) -> &Cx {
		&self.cx
	}
}
impl Out {
	unsafe fn new(home: &'static Home) -> Self {
		let cx = Cx::new(home);
		Self {
			_scope: Scope::open(cx.env),
			cx,
		}
	}
}
impl Scope {
	fn open(env: Env) -> Self {
		let mut scope = null_mut();
		// SAFETY: this thread owns the environment and closes the nested scope on drop.
		unsafe { ok((api().open_handle_scope)(env, &mut scope), "callback scope") };
		Self(env, scope)
	}
}
impl Drop for Scope {
	fn drop(&mut self) {
		// SAFETY: the nested scope opened in new is innermost.
		unsafe { ok((api().close_handle_scope)(self.0, self.1), "callback scope") }
	}
}
/// A function of the addon's own, which `f` handles.
macro_rules! native {
	($cx:expr, $f:expr) => {{
		unsafe extern "C" fn call(env: Env, info: Info) -> Value {
			// SAFETY: the host supplies callback info for this invocation.
			unsafe { entry(env, info, $f) }
		}
		$cx.function(call)
	}};
}
/// Passes what `@rust2/std` read for [`Cx::sunk`] to it, within the read's own scope.
unsafe extern "C" fn sink(env: Env, info: Info) -> Value {
	let Some(home) = here() else { return null_mut() };
	// SAFETY: on JavaScript's thread. Taken, so what this calls finds only its own.
	if let Some(take) = unsafe { home.local.get().take.take() } {
		// SAFETY: `sunk` holds it until the call that calls this returns.
		if let Err(e) = unsafe { (*take)(info) } {
			// SAFETY: the error lives in this scope until the return.
			unsafe { (api().throw)(env, e) };
		}
	}
	null_mut()
}
/// The byte at an index of a lent buffer, by its id: a loop reads many, so it makes no
/// [`Cx`] but to fail.
unsafe extern "C" fn byte(env: Env, info: Info) -> Value {
	let Some(home) = here() else { return null_mut() };
	let [id, i]: [_; 2] = arguments(env, info, null_mut());
	let (mut n, mut at, mut v) = (0., 0., null_mut());
	// SAFETY: on JavaScript's thread, reading numbers. No JavaScript runs until after the read
	// of the buffer, which the table holds.
	unsafe {
		if (api().get_value_double)(env, id, &mut n) == 0
			&& (api().get_value_double)(env, i, &mut at) == 0
			&& let Some(Object::Bytes(b)) = home.local.get().objects.get(&(n as usize))
			&& let Some(&x) = b.0.bytes("at").get(at as usize)
			&& (api().create_uint32)(env, x.into(), &mut v) == 0
		{
			return v;
		}
		entry::<0>(env, info, |cx, []| cx.error("Bytes is closed"))
	}
}
impl Cx {
	fn function(&self, f: Callback) -> JsResult<Value> {
		let mut v = null_mut();
		// SAFETY: a static callback, which reads no data.
		self.status(unsafe { (api().create_function)(self.env, c"rust2".as_ptr(), usize::MAX, f, null_mut(), &mut v) })?;
		Ok(v)
	}
	/// Keep `object` for the one `make` gives JavaScript, by the id it takes.
	fn keep(&self, object: Object, make: impl FnOnce(Value) -> JsResult<Value>) -> JsResult<Value> {
		let id = self.local(|l| {
			l.last_object += 1;
			l.objects.insert(l.last_object, object);
			l.last_object
		});
		make(self.number(id as f64)).inspect_err(|_| self.forget(id))
	}
	fn lookup(&self, id: usize) -> Option<Object> {
		self.local(|l| l.objects.get(&id).cloned())
	}
	/// Drop what the object `id` holds, unless something else holds it too.
	fn forget(&self, id: usize) {
		// Dropped outside the table, as it may call back into it.
		let object = self.local(|l| l.objects.remove(&id));
		drop(object)
	}
	/// Dispose the object `id`, as its `[Symbol.dispose]` does: one already disposed is gone.
	fn close(&self, id: usize) -> JsResult<()> {
		match self.lookup(id) {
			Some(Object::Handle(h)) => {
				if h.closed.get() || h.lent {
					return Ok(());
				}
				h.close(self)?
			}
			Some(Object::Loan(loan)) => {
				if loan.active.get() != 0 {
					return self.error("Ref is already borrowed");
				}
				loan.closed.set(true)
			}
			Some(Object::Bytes(_) | Object::Waker(_)) => {}
			None => return Ok(()),
		}
		self.forget(id);
		Ok(())
	}
	/// What `@rust2/std` does for this addon, given what this does for it.
	fn addon(&self) -> JsResult<Value> {
		let ops = self.plain();
		for (name, f) in [
			(c"close", native!(self, |cx, [id]| {
				cx.close(cx.usize(id)?)?;
				Ok(cx.undefined())
			})?),
			(c"free", native!(self, |cx, [id]| {
				cx.forget(cx.usize(id)?);
				Ok(cx.undefined())
			})?),
			(c"at", self.function(byte)?),
			(c"slice", native!(self, |cx, [id, from, to]| {
				let b = cx.buffer(cx.usize(id)?)?;
				let range = cx.usize(from)?..cx.usize(to)?;
				// SAFETY: held here throughout.
				match unsafe { b.0.bytes("slice") }.get(range) {
					Some(b) => cx.uint8(b),
					None => cx.range("byte range"),
				}
			})?),
			(c"clone", native!(self, |cx, [id]| {
				let b = cx.buffer(cx.usize(id)?)?;
				cx.return_bytes(cx.owned_buffer(b.0))
			})?),
			(c"readBytes", native!(self, |cx, [node, at, len]| {
				let raw = cx.raw_bytes(node, at, len)?;
				// SAFETY: the range and provenance were checked against a loan of this binding.
				match unsafe { rt::ref_bytes(rt::BytesRef { raw }, "readBytes") } {
					Ok(b) => cx.copy(b),
					Err(s) => {
						cx.check(s as i32, "readBytes")?;
						Ok(cx.undefined())
					}
				}
			})?),
			(c"wake", native!(self, |cx, [id]| {
				let Some(Object::Waker(wake)) = cx.lookup(cx.usize(id)?) else {
					return cx.error("Waker is closed");
				};
				if let Some(w) = wake.0.get() {
					// SAFETY: held here until the wake returns.
					unsafe { serve(|| w.wake()) }
				}
				Ok(cx.undefined())
			})?),
			(c"settle", native!(self, |cx, [id, rejected, result]| {
				cx.settle(cx.usize(id)?, cx.bool(rejected)?, result)?;
				Ok(cx.undefined())
			})?),
			(c"cancel", native!(self, |cx, [id, reason]| {
				let id = cx.usize(id)?;
				if let Some(p) = cx.local(|l| l.pending.get(&id).cloned())
					&& p.reason.borrow().is_none()
				{
					let reason = Root::new(cx.env, cx.array(&[reason])?);
					*p.reason.borrow_mut() = Some(reason);
					p.cancel(cx)?;
				}
				Ok(cx.undefined())
			})?),
			(c"sink", self.function(sink)?),
		] {
			self.set(ops, name, f)?
		}
		self.std(Key::AddonMake, &[ops])
	}
	/// The id of `v`, an object this addon made, or undefined for any other value.
	fn id(&self, v: Value) -> JsResult<Value> {
		self.std(Key::Id, &[v])
	}
	/// A BigInt of the `n` words at `words`.
	fn words(&self, words: *const u64, n: usize) -> JsResult<Value> {
		let mut v = null_mut();
		// SAFETY: the callers' words, which the host copies.
		self.status(unsafe { (api().create_bigint_words)(self.env, 0, n, words, &mut v) })?;
		Ok(v)
	}
	/// Read the BigInt `v` into the `n` zeroed words at `words`, unless it is negative, longer
	/// or no BigInt. The host drops a BigInt's leading zero words.
	fn read_words(&self, v: Value, words: *mut u64, n: usize) -> Option<()> {
		let (mut sign, mut len) = (0, n);
		// SAFETY: the callers' words, of which the host writes up to `n`.
		let status = unsafe { (api().get_value_bigint_words)(self.env, v, &mut sign, &mut len, words) };
		(status == 0 && sign == 0 && len <= n).then_some(())
	}
	pub fn make_opaque<T: Copy + 'static>(&self, v: T) -> JsResult<Value> {
		self.std(Key::Opaque, &[self.sealed(v)?])
	}
	/// What the maker of a [`Shape`] makes an opaque value of.
	pub fn sealed<T: Copy + 'static>(&self, v: T) -> JsResult<Value> {
		Sealed::new(self, v)
	}
	/// The opaque value of the id [`Cx::fields`] read.
	pub fn opened_opaque<T: Copy + 'static>(&self, id: Value) -> JsResult<T> {
		match Sealed::open(self, id) {
			Some(x) => Ok(x),
			None => self.range("expected an opaque Rust value"),
		}
	}
	pub fn opaque<T: Copy + 'static>(&self, v: Value) -> JsResult<T> {
		self.opened_opaque(self.id(v)?)
	}
}
#[derive(Clone, Copy)]
pub struct Kind {
	pub name: &'static str,
	pub tag: &'static str,
	pub free: unsafe extern "C" fn(*const c_void),
	pub drop: Option<unsafe extern "C" fn(*const c_void, *mut i32)>,
}
/// What a handle in JavaScript stands for, which each call borrowing it holds too.
struct Handle {
	kind: Kind,
	ptr: *const c_void,
	closed: Cell<bool>,
	/// Whether it is Rust's own, lent to a callback until it returns.
	lent: bool,
}
impl Handle {
	fn open(&self, cx: &Cx) -> JsResult<()> {
		if self.closed.get() {
			cx.error(&format!("{} is closed", self.kind.name))
		} else {
			Ok(())
		}
	}
	/// Drop its value, which its last hold then frees. The caller holds it beside the table.
	fn close(self: &Rc<Self>, cx: &Cx) -> JsResult<()> {
		if self.kind.drop.is_none() && Rc::strong_count(self) > 2 {
			return cx.error(&format!("{}: a handle is already borrowed", self.kind.name));
		}
		self.closed.set(true);
		if let Some(drop) = self.kind.drop {
			let mut s = 0;
			// SAFETY: the allocation stays live through reentry. Rust checks exclusivity.
			unsafe { serve(|| drop(self.ptr, &mut s)) };
			if s != 0 {
				self.closed.set(false);
				return cx.check(s, &format!("{}[Symbol.dispose]", self.kind.name));
			}
		}
		Ok(())
	}
}
impl Drop for Handle {
	fn drop(&mut self) {
		if self.lent {
			return;
		}
		// SAFETY: the final hold releases the original allocation, including a moved-out shell.
		unsafe {
			if here().is_some() {
				serve(|| (self.kind.free)(self.ptr))
			} else {
				(self.kind.free)(self.ptr)
			}
		}
	}
}
impl Cx {
	fn make_handle(&self, ptr: *const c_void, kind: Kind, lent: bool) -> JsResult<Value> {
		let h = Rc::new(Handle {
			ptr,
			kind,
			lent,
			closed: Cell::new(false),
		});
		self.keep(Object::Handle(h), |id| {
			if lent {
				self.lent.borrow_mut().push(self.usize(id)?)
			}
			self.std(if lent { Key::Lent } else { Key::Handle }, &[id])
		})
	}
	pub fn owned(&self, p: *const c_void, k: Kind) -> JsResult<Value> {
		self.make_handle(p, k, false)
	}
	pub fn lent(&self, p: *const c_void, k: Kind) -> JsResult<Value> {
		self.make_handle(p, k, true)
	}
	/// The open handle of `kind` that `object`, an id's, is: a closed one's is gone.
	fn open_handle(&self, object: Option<Object>, kind: Kind) -> JsResult<Rc<Handle>> {
		match object {
			Some(Object::Handle(h)) if h.kind.tag == kind.tag => {
				h.open(self)?;
				Ok(h)
			}
			None => self.error(&format!("{} is closed", kind.name)),
			Some(_) => self.type_error(&format!("expected {} from this binding", kind.name)),
		}
	}
	/// The handle of the id [`Cx::fields`] read.
	pub fn opened_handle(&self, id: Value, kind: Kind) -> JsResult<*const c_void> {
		let Some(id) = self.numbered(id) else {
			return self.type_error(&format!("expected {} from this binding", kind.name));
		};
		let h = self.open_handle(self.lookup(id), kind)?;
		let p = h.ptr;
		self.hold(Hold::Handle(h));
		Ok(p)
	}
	pub fn handle(&self, v: Value, kind: Kind) -> JsResult<*const c_void> {
		self.opened_handle(self.id(v)?, kind)
	}
}

fn array_kind(name: &str) -> i32 {
	match name {
		"Int8Array" => 0,
		"Uint8Array" => 1,
		"Int16Array" => 3,
		"Uint16Array" => 4,
		"Int32Array" => 5,
		"Uint32Array" => 6,
		"Float32Array" => 7,
		"Float64Array" => 8,
		"BigInt64Array" => 9,
		"BigUint64Array" => 10,
		_ => unreachable!(),
	}
}
/// A returned buffer up to this long is copied, as keeping one costs more.
const COPIED: usize = 64;
struct Buffer(rt::Buf);
impl Drop for Buffer {
	fn drop(&mut self) {
		// SAFETY: the addon owns exactly one copy of the returned buffer.
		unsafe { self.0.free() }
	}
}
/// A buffer of Rust's that JavaScript or a call holds, which the collector is told of.
struct Bytes(rt::Buf);
impl Bytes {
	fn new(env: Env, b: rt::Buf) -> Rc<Self> {
		Self::account(env, b.len as i64);
		Rc::new(Self(b))
	}
	fn account(env: Env, amount: i64) {
		let mut total = 0;
		// SAFETY: called on the owning environment thread while the environment is live.
		unsafe { ok((api().adjust_external_memory)(env, amount, &mut total), "lent bytes") }
	}
}
impl Drop for Bytes {
	fn drop(&mut self) {
		if let Some(home) = here() {
			// SAFETY: teardown clears HERE before draining the objects.
			Self::account(unsafe { *home.env.get() }, -(self.0.len as i64));
		}
		// SAFETY: the last hold of the one copy of the buffer.
		unsafe { self.0.free() }
	}
}
impl Cx {
	fn typed(&self, v: Value) -> JsResult<bool> {
		let mut b = false;
		// SAFETY: a live handle on the environment thread.
		self.status(unsafe { (api().is_typedarray)(self.env, v, &mut b) })?;
		Ok(b)
	}
	fn info(&self, v: Value, name: &str) -> JsResult<(*mut u8, usize)> {
		let (p, len, private) = self.array_data(v, name)?;
		if private {
			return Ok((p, len));
		}
		// SharedArrayBuffer can change on another thread. Ask the host to
		// snapshot the elements with JS shared-memory semantics before Rust reads.
		let kind = array_kind(name);
		let width = match kind {
			0 | 1 => 1,
			3 | 4 => 2,
			5..=7 => 4,
			_ => 8,
		};
		let (copy, _) = self.allocate(len, width, kind)?;
		self.call(copy, self.cached(Key::TypedSet), &[v])?;
		let (p, actual, private) = self.array_data(copy, name)?;
		if !private || len != actual {
			return self.type_error("invalid typed array snapshot");
		}
		Ok((p, len))
	}
	fn array_data(&self, v: Value, name: &str) -> JsResult<(*mut u8, usize, bool)> {
		let (mut k, mut len, mut ptr, mut buffer, mut offset) = (0, 0, null_mut(), null_mut(), 0);
		// SAFETY: data is used only up to the next JS call.
		let status = unsafe {
			(api().get_typedarray_info)(self.env, v, &mut k, &mut len, &mut ptr, &mut buffer, &mut offset)
		};
		if status != 0 {
			return self.type_error("expected a typed array");
		}
		if k != array_kind(name) || len > 0 && ptr.is_null() {
			return self.type_error(&format!("expected {name}"));
		}
		let mut private = false;
		// SAFETY: the host supplied the view’s backing buffer. This check executes no JS.
		self.status(unsafe { (api().is_arraybuffer)(self.env, buffer, &mut private) })?;
		Ok((ptr.cast(), len, private))
	}
	fn allocate(&self, len: usize, size: usize, k: i32) -> JsResult<(Value, *mut u8)> {
		let (mut buffer, mut ptr, mut view) = (null_mut(), null_mut(), null_mut());
		// SAFETY: an exact-size, host-owned ArrayBuffer; never expose native memory to V8.
		unsafe {
			self.status((api().create_arraybuffer)(self.env, len * size, &mut ptr, &mut buffer))?;
			self.status((api().create_typedarray)(self.env, k, len, buffer, 0, &mut view))?
		}
		Ok((view, ptr.cast()))
	}
	pub fn uint8(&self, b: &[u8]) -> JsResult<Value> {
		let (v, p) = self.allocate(b.len(), 1, 1)?;
		// SAFETY: the new array has exactly b.len() bytes.
		if !b.is_empty() {
			unsafe { std::ptr::copy_nonoverlapping(b.as_ptr(), p, b.len()) }
		}
		Ok(v)
	}
	fn copied(&self, v: Value) -> JsResult<Vec<u8>> {
		let (p, n) = self.info(v, "Uint8Array")?;
		if n == 0 {
			return Ok(Vec::new());
		}
		// SAFETY: no JS call can detach the array before this copy.
		Ok(unsafe { std::slice::from_raw_parts(p, n) }.to_vec())
	}
	pub fn fixed<const N: usize>(&self, v: Value) -> JsResult<[u8; N]> {
		match self.copied(v)?.try_into() {
			Ok(b) => Ok(b),
			Err(_) => self.range(&format!("expected {N} bytes")),
		}
	}
	fn view_buf(&self, b: Vec<u8>) -> rt::Buf {
		let buf = rt::Buf::view(&b);
		self.hold(Hold::Copy(b));
		buf
	}

	pub fn str_view(&self, v: Value) -> JsResult<rt::Buf> {
		// The private-field check belongs to std. Read its immutable string with
		// Node-API so even a direct call to the addon's $init with a substitute
		// helper cannot supply unchecked bytes as a Rust str.
		let len = self.usize(self.std(Key::StrUtf8Length, &[v])?)?;
		let text = self.call(v, self.cached(Key::StrText), &[])?;
		let mut bytes = vec![0; len.checked_add(1).ok_or(self.undefined())?];
		let mut written = 0;
		// SAFETY: Node-API encodes a JS string as UTF-8, excluding the final NUL
		// from written. This private allocation lives through the whole call.
		let buf = unsafe {
			self.status((api().get_value_string_utf8)(
				self.env,
				text,
				bytes.as_mut_ptr().cast(),
				bytes.len(),
				&mut written,
			))?;
			if written != len {
				return self.range("inconsistent Str length");
			}
			rt::Buf::text(std::str::from_utf8_unchecked(&bytes[..written]))
		};
		self.hold(Hold::Copy(bytes));
		Ok(buf)
	}

	pub fn snapshot(&self, v: Value, length: Key, into: Key) -> JsResult<rt::Buf> {
		let n = self.usize(self.std(length, &[v])?)?;
		let array = if n <= 1024 {
			self.cached(Key::Snapshot)
		} else {
			self.allocate(n, 1, 1)?.0
		};
		self.std(into, &[v, array, self.uint32(0)])?;
		let (ptr, len) = self.info(array, "Uint8Array")?;
		if n > len {
			return self.range("short snapshot");
		}
		let mut b = vec![0; n];
		// SAFETY: copy the private snapshot before any reentrant operation.
		if n != 0 {
			unsafe { std::ptr::copy_nonoverlapping(ptr, b.as_mut_ptr(), n) }
		}
		Ok(self.view_buf(b))
	}
	pub fn bytes(&self, v: Value) -> JsResult<rt::Buf> {
		if self.typed(v)? {
			return Ok(self.view_buf(self.copied(v)?));
		}
		self.opened_bytes(self.std(Key::BytesArg, &[v])?)
	}
	/// The bytes of what [`Cx::fields`] read: an id this addon lent, or else an array.
	pub fn opened_bytes(&self, v: Value) -> JsResult<rt::Buf> {
		let Some(id) = self.numbered(v) else {
			if self.ty(v) == OBJECT {
				return Ok(self.view_buf(self.copied(v)?));
			}
			return self.type_error("expected a Uint8Array or std.Bytes");
		};
		let b = self.buffer(id)?;
		if self.taking.get() {
			let shared = self.owned_buffer(b.0);
			self.hold(Hold::Transfer(Buffer(shared)));
			return Ok(shared);
		}
		let buf = b.0;
		self.hold(Hold::Bytes(b));
		Ok(buf)
	}
	/// The buffer lent as `id`.
	fn buffer(&self, id: usize) -> JsResult<Rc<Bytes>> {
		match self.lookup(id) {
			Some(Object::Bytes(b)) => Ok(b),
			_ => self.error("Bytes is closed"),
		}
	}
	pub fn owned_buffer(&self, b: rt::Buf) -> rt::Buf {
		// SAFETY: the source is a held lender's buffer or a call-local view.
		unsafe {
			if b.owner.is_null() || b.owner.addr() & 1 != 0 {
				rt::Buf::vec(b.bytes("callback").to_vec())
			} else {
				b.share("callback")
			}
		}
	}
	pub fn copy(&self, b: rt::Buf) -> JsResult<Value> {
		let guard = Buffer(b);
		// SAFETY: the returned buffer stays live until guard drops.
		self.uint8(unsafe { guard.0.bytes("bytes") })
	}
	pub fn text(&self, b: rt::Buf, sealed: bool) -> JsResult<Value> {
		let guard = Buffer(b);
		// SAFETY: Rust returned UTF-8, held through the host copy.
		let s = unsafe { std::str::from_utf8_unchecked(guard.0.bytes("text")) };
		let v = self.str(s);
		if sealed { self.std(Key::Str, &[v]) } else { Ok(v) }
	}
	pub fn return_bytes(&self, b: rt::Buf) -> JsResult<Value> {
		let len = self.number(b.len as f64);
		if b.len <= COPIED || b.owner.is_null() {
			let guard = Buffer(b);
			// SAFETY: the returned buffer stays live until guard drops.
			let bytes = unsafe { guard.0.bytes("bytes") };
			let scratch = self.cached(Key::Snapshot);
			let (p, room, _) = self.array_data(scratch, "Uint8Array")?;
			if bytes.len() > room {
				return self.std(Key::BytesFromCopy, &[self.uint8(bytes)?]);
			}
			// SAFETY: the runtime's own array has the room, and no JavaScript runs until the
			// copy, which that call makes at once.
			unsafe { std::ptr::copy_nonoverlapping(bytes.as_ptr(), p, bytes.len()) }
			return self.std(Key::Copied, &[scratch, len]);
		}
		self.keep(Object::Bytes(Bytes::new(self.env, b)), |id| {
			self.std(Key::Bytes, &[id, len])
		})
	}
	fn list_view<T: Copy + 'static>(&self, items: Vec<T>) -> rt::List<T> {
		let v = rt::List {
			ptr: items.as_ptr(),
			len: items.len(),
			owner: null_mut(),
		};
		self.hold(Hold::Items(Box::new(items)));
		v
	}
	pub fn block<T: Copy + 'static>(&self, v: Value, k: &str, n: Option<usize>) -> JsResult<rt::List<T>> {
		if !self.typed(v)? {
			return Err(self.construct(self.cached(Key::TypeError), &[self.str("expected a typed array")])?);
		}
		let (p, len) = self.info(v, k)?;
		if n.is_some_and(|n| n != len) {
			return self.range("wrong array length");
		}
		let mut items = Vec::<T>::with_capacity(len);
		// SAFETY: generated only for numeric blocks, all bit patterns valid, width fixed by k.
		unsafe {
			if len != 0 {
				std::ptr::copy_nonoverlapping(p, items.as_mut_ptr().cast(), len * size_of::<T>())
			}
			items.set_len(len)
		}
		Ok(self.list_view(items))
	}
	pub fn block_value<T: Copy>(&self, v: rt::List<T>, k: &str) -> JsResult<Value> {
		let (view, p) = self.allocate(v.len, size_of::<T>(), array_kind(k))?;
		// SAFETY: consecutive initialized numeric elements with no padding.
		if v.len != 0 {
			unsafe { std::ptr::copy_nonoverlapping(v.ptr.cast(), p, v.len * size_of::<T>()) }
		}
		Ok(view)
	}
	pub fn list<T: Copy + 'static>(
		&self,
		v: Value,
		class: Option<Key>,
		n: Option<usize>,
		mut read: impl FnMut(Value) -> JsResult<T>,
	) -> JsResult<rt::List<T>> {
		let v = if let Some(class) = class {
			let mut yes = false;
			// SAFETY: cached standard constructors belong to the current realm.
			self.status(unsafe { (api().instanceof)(self.env, v, self.cached(class), &mut yes) })?;
			if !yes {
				return Err(self.construct(self.cached(Key::TypeError), &[self.str("expected a collection")])?);
			}
			self.std(Key::From, &[v])?
		} else {
			v
		};
		if self.ty(v) != 6 {
			return Err(self.construct(self.cached(Key::TypeError), &[self.str("expected an array")])?);
		}
		let len = self.u32(self.get(v, c"length")?)?;
		if n.is_some_and(|n| n != len as usize) {
			return self.range("wrong array length");
		}
		let mut items = Vec::new();
		for i in 0..len {
			let old = self.taking.replace(false);
			let item = read(self.at(v, i)?);
			self.taking.set(old);
			items.push(item?)
		}
		Ok(self.list_view(items))
	}
	pub fn list_value<T: Copy>(&self, v: rt::List<T>, mut lift: impl FnMut(T) -> JsResult<Value>) -> JsResult<Value> {
		let mut a = Vec::new();
		// SAFETY: generated glue holds the list allocation through conversion.
		for &x in unsafe { v.items("array") } {
			a.push(lift(x)?)
		}
		self.array(&a)
	}
	pub fn collection(&self, k: Key, items: Value) -> JsResult<Value> {
		self.construct(self.cached(k), &[items])
	}
	pub fn bound<T: Default>(&self, v: Value, f: impl FnOnce(Value) -> JsResult<T>) -> JsResult<rt::Bound<T>> {
		let kind = match self.string(self.get(v, c"tag")?)?.as_str() {
			"Included" => 1,
			"Excluded" => 2,
			"Unbounded" => 0,
			_ => return self.range("invalid bound"),
		};
		Ok(rt::Bound {
			kind,
			value: if kind == 0 {
				T::default()
			} else {
				f(self.get(v, c"_0")?)?
			},
		})
	}
	pub fn bound_value(&self, kind: i32, v: Value) -> JsResult<Value> {
		if kind == 0 {
			let tag = &Shape {
				names: &[c"tag"],
				how: &[],
			};
			return self.object(tag, [self.str("Unbounded")]);
		}
		let bound = &Shape {
			names: &[c"tag", c"_0"],
			how: &[],
		};
		self.object(bound, [self.str(if kind == 1 { "Included" } else { "Excluded" }), v])
	}
}

// The four words never become JavaScript addresses: what a borrow keeps is sealed, or an id.
// A reference box offsets its pointer for subarrays, so it starts at 0, and each use checks
// the range before applying it.
struct Loan {
	raw: rt::Ref,
	tag: &'static str,
	_owner: Rc<dyn Any>,
	closed: Cell<bool>,
	active: Cell<usize>,
}
struct Active(Rc<Loan>);
impl Drop for Active {
	fn drop(&mut self) {
		self.0.active.set(self.0.active.get() - 1);
	}
}
struct ValueOwner(rt::Ref, unsafe extern "C" fn(rt::Ref));
impl Drop for ValueOwner {
	fn drop(&mut self) {
		// SAFETY: only the original value node has this owner.
		unsafe {
			if here().is_some() {
				serve(|| (self.1)(self.0))
			} else {
				(self.1)(self.0)
			}
		}
	}
}
enum Borrowed {
	/// The object of an id: a closed one's is gone.
	Object(Option<Object>),
	Loan(rt::Ref),
	/// Another addon's reference.
	Foreign,
	Other,
}
pub enum View {
	Plain(Value),
	Loan(rt::Ref),
}
impl Cx {
	/// The function of `tag` that `pick` picks: what borrows as it, or makes a reference.
	fn tagged(&self, tag: &'static str, pick: fn(&(Root, Root)) -> &Root) -> JsResult<Value> {
		let key = (tag.as_ptr().addr(), tag.len());
		if let Some(f) = self.local(|l| l.tags.get(&key).map(|made| pick(made).value())) {
			return Ok(f);
		}
		let made = self.std(Key::Tagged, &[self.str(tag)])?;
		let roots = (
			Root::new(self.env, self.at(made, 0)?),
			Root::new(self.env, self.at(made, 1)?),
		);
		let f = pick(&roots).value();
		self.local(|l| l.tags.insert(key, roots));
		Ok(f)
	}
	fn ref_box(&self, node: Value, r: rt::Ref, tag: &'static str, keep: Value, length: usize) -> JsResult<Value> {
		let refer = self.tagged(tag, |(_, refer)| refer)?;
		let args = [node, self.number(r.len as f64), self.number(length as f64), keep];
		self.call(self.undefined(), refer, &args)
	}
	fn loaned(&self, r: rt::Ref, tag: &'static str, owner: Rc<dyn Any>, length: usize) -> JsResult<Value> {
		let loan = Rc::new(Loan {
			raw: r,
			tag,
			_owner: owner,
			active: Cell::new(0),
			closed: Cell::new(false),
		});
		self.keep(Object::Loan(loan), |id| {
			self.ref_box(id, r, tag, self.undefined(), length)
		})
	}
	pub fn reference(&self, r: rt::Ref, tag: &'static str, keep: Value) -> JsResult<Value> {
		self.ref_box(Sealed::new(self, (r, tag))?, r, tag, keep, r.len)
	}
	pub fn owned_ref(
		&self,
		r: rt::Ref,
		tag: &'static str,
		free: unsafe extern "C" fn(rt::Ref),
		length: usize,
	) -> JsResult<Value> {
		self.loaned(r, tag, Rc::new(ValueOwner(r, free)), length)
	}
	pub fn owned_bytes(&self, v: Value, text: bool) -> JsResult<Value> {
		let b = if text { self.str_view(v)? } else { self.bytes(v)? };
		// SAFETY: copy the input while held, and keep the owning buffer behind its reference.
		unsafe {
			let buf = rt::Buf::vec(b.bytes("ref").to_vec());
			let raw = buf.lend("ref").raw;
			self.loaned(
				raw,
				if text { "str" } else { "bytes" },
				Rc::new(Buffer(buf)),
				raw.len,
			)
		}
	}
	/// What the reference `node` borrows, and as which tag: its id's loan, or the one in it.
	fn loan(&self, node: Value) -> JsResult<(rt::Ref, &'static str)> {
		if let Some(id) = self.numbered(node) {
			return match self.lookup(id) {
				Some(Object::Loan(loan)) => Ok(self.on_loan(loan)),
				_ => self.error("Ref is closed"),
			};
		}
		match Sealed::open(self, node) {
			Some(pair) => Ok(pair),
			None => self.error("foreign reference"),
		}
	}
	fn on_loan(&self, loan: Rc<Loan>) -> (rt::Ref, &'static str) {
		let raw = (loan.raw, loan.tag);
		self.hold(Hold::Loan(loan));
		raw
	}
	/// The bytes from `offset` for `length` of what `node` borrows.
	fn raw_bytes(&self, node: Value, offset: Value, length: Value) -> JsResult<rt::Ref> {
		let (offset, len) = (self.usize(offset)?, self.usize(length)?);
		let (mut r, kind) = self.loan(node)?;
		if !matches!(kind, "bytes" | "str") {
			return self.error("wrong reference type");
		}
		if offset > r.len || len > r.len - offset {
			return self.range("byte range");
		}
		r.ptr = r.ptr.cast::<u8>().wrapping_add(offset).cast();
		r.len = len;
		Ok(r)
	}
	/// What the borrow `v` is.
	fn borrowed(&self, v: Value, tag: &'static str) -> JsResult<Borrowed> {
		let borrow = self.tagged(tag, |(borrow, _)| borrow)?;
		let node = if tag == "bytes" {
			// A reference to bytes may narrow what its node borrows.
			let (r, node) = self.sunk(|[node, at, len]: [_; 3]| self.raw_bytes(node, at, len), borrow, &[v])?;
			if let Some(r) = r {
				return Ok(Borrowed::Loan(r));
			}
			node
		} else {
			self.call(self.undefined(), borrow, &[v])?
		};
		self.borrowed_node(node, tag)
	}
	/// What the borrow is that `@rust2/std` read as `node`, which no reference narrows.
	fn borrowed_node(&self, node: Value, tag: &'static str) -> JsResult<Borrowed> {
		let (r, kind) = if let Some(id) = self.numbered(node) {
			match self.lookup(id) {
				Some(Object::Loan(loan)) => self.on_loan(loan),
				object => return Ok(Borrowed::Object(object)),
			}
		} else if let Some(pair) = Sealed::open(self, node) {
			pair
		} else if self.ty(node) == NULL {
			return Ok(Borrowed::Foreign);
		} else {
			return Ok(Borrowed::Other);
		};
		if kind != tag {
			return self.error("wrong reference type");
		}
		Ok(Borrowed::Loan(r))
	}
	pub fn view(&self, v: Value, tag: &'static str) -> JsResult<View> {
		// Only call-scoped views can copy a foreign loan. Revalidate text
		// through std.Str even if a caller overrides the wrapper's toString.
		match (self.borrowed(v, tag)?, tag) {
			(Borrowed::Loan(r), _) => Ok(View::Loan(r)),
			(Borrowed::Foreign, "bytes") => Ok(View::Plain(self.apply(v, Some(c"slice"), &[])?)),
			(Borrowed::Foreign, "str") => Ok(View::Plain(
				self.std(Key::Str, &[self.apply(v, Some(c"toString"), &[])?])?,
			)),
			(Borrowed::Foreign, _) => self.foreign_borrow(),
			_ => Ok(View::Plain(v)),
		}
	}
	fn foreign_borrow<T>(&self) -> JsResult<T> {
		self.error("a borrow from another instance cannot cross as a reference")
	}
	pub fn borrow(&self, v: Value, how: Borrow) -> JsResult<rt::Ref> {
		self.borrowed_as(self.borrowed(v, how.tag)?, how)
	}
	fn borrowed_as(&self, borrowed: Borrowed, how: Borrow) -> JsResult<rt::Ref> {
		match (borrowed, how.kind) {
			(Borrowed::Object(object), Some(kind)) => {
				let h = self.open_handle(object, kind)?;
				let ptr = h.ptr;
				self.hold(Hold::Borrowed(h));
				Ok(rt::Ref {
					ptr,
					epoch_and_kind: if how.exclusive { rt::OWNED_MUT } else { 0 },
					..rt::Ref::none()
				})
			}
			(Borrowed::Loan(r), _) => Ok(r),
			(Borrowed::Foreign, _) => self.foreign_borrow(),
			_ => self.type_error("expected a Rust reference"),
		}
	}
	pub fn read<T: Convert>(&self, v: Value) -> JsResult<T> {
		T::read(self, v)
	}
	pub fn write<T: Convert>(&self, x: T) -> JsResult<Value> {
		x.write(self)
	}
}
pub trait Convert: Sized {
	fn read(cx: &Cx, v: Value) -> JsResult<Self>;
	fn write(self, cx: &Cx) -> JsResult<Value>;
}
impl Convert for f32 {
	fn read(cx: &Cx, v: Value) -> JsResult<Self> {
		cx.f32(v)
	}
	fn write(self, cx: &Cx) -> JsResult<Value> {
		if self.is_nan() && self.to_bits() != f32::NAN.to_bits() {
			let bits = &Shape {
				names: &[c"bits"],
				how: &[],
			};
			cx.object(bits, [cx.uint32(self.to_bits())])
		} else {
			Ok(cx.number(self as f64))
		}
	}
}
impl Convert for f64 {
	fn read(cx: &Cx, v: Value) -> JsResult<Self> {
		cx.f64(v)
	}
	fn write(self, cx: &Cx) -> JsResult<Value> {
		if self.is_nan() && self.to_bits() != f64::NAN.to_bits() {
			Ok(cx.limbs(cx.uint32((self.to_bits() >> 32) as u32), self.to_bits() as u32))
		} else {
			Ok(cx.number(self))
		}
	}
}
impl Convert for rt::Duration {
	fn read(cx: &Cx, v: Value) -> JsResult<Self> {
		let duration = &Shape {
			names: &[c"secs", c"nanos"],
			how: &[0, 0],
		};
		cx.fields(v, duration, |[secs, nanos]| {
			let (secs, nanos) = (cx.u64(secs)?, cx.u32(nanos)?);
			if nanos >= 1000000000 {
				return cx.range("invalid duration");
			}
			Ok(Self { secs, nanos })
		})
	}
	fn write(self, cx: &Cx) -> JsResult<Value> {
		let duration = &Shape {
			names: &[c"secs", c"nanos"],
			how: &[],
		};
		cx.object(duration, [cx.u64v(self.secs), cx.uint32(self.nanos)])
	}
}
macro_rules! address {
	($ip:ident, $socket:ident $(, $field:ident: $name:literal)*) => {
		impl Convert for rt::$ip {
			fn read(cx: &Cx, v: Value) -> JsResult<Self> {
				Ok(Self { octets: cx.fixed(cx.get(v, c"octets")?)? })
			}
			fn write(self, cx: &Cx) -> JsResult<Value> {
				let ip = &Shape {
					names: &[c"octets"],
					how: &[],
				};
				cx.object(ip, [cx.uint8(&self.octets)?])
			}
		}
		impl Convert for rt::$socket {
			fn read(cx: &Cx, v: Value) -> JsResult<Self> {
				Ok(Self {
					ip: cx.read(cx.get(v, c"ip")?)?,
					port: cx.u16(cx.get(v, c"port")?)?,
					$($field: cx.u32(cx.get(v, $name)?)?),*
				})
			}
			fn write(self, cx: &Cx) -> JsResult<Value> {
				let socket = &Shape {
					names: &[c"ip", c"port" $(, $name)*],
					how: &[],
				};
				cx.object(socket, [cx.write(self.ip)?, cx.uint32(self.port.into()) $(, cx.uint32(self.$field))*])
			}
		}
	};
}
address!(Ipv4Addr, SocketAddrV4);
address!(Ipv6Addr, SocketAddrV6, flowinfo: c"flowinfo", scope_id: c"scopeId");
macro_rules! either {
	($ty:ident,$field:ident,$union:ident) => {
		impl Convert for rt::$ty {
			fn read(cx: &Cx, v: Value) -> JsResult<Self> {
				let t = cx.string(cx.get(v, c"tag")?)?;
				let inner = cx.get(v, c"_0")?;
				match t.as_str() {
					"V4" => Ok(Self {
						v6: false,
						$field: rt::$union { v4: cx.read(inner)? },
					}),
					"V6" => Ok(Self {
						v6: true,
						$field: rt::$union { v6: cx.read(inner)? },
					}),
					_ => cx.range("invalid address"),
				}
			}
			fn write(self, cx: &Cx) -> JsResult<Value> {
				// SAFETY: Rust initialized exactly the arm selected by v6.
				let (tag, item) = unsafe {
					if self.v6 {
						("V6", cx.write(self.$field.v6)?)
					} else {
						("V4", cx.write(self.$field.v4)?)
					}
				};
				let either = &Shape {
					names: &[c"tag", c"_0"],
					how: &[],
				};
				cx.object(either, [cx.str(tag), item])
			}
		}
	};
}
either!(IpAddr, ip, Ip);
either!(SocketAddr, addr, Socket);

#[derive(Clone, Copy)]
pub enum Token {
	Lent,
	Owned,
	Callback,
	Wake,
	/// A promise given to Rust, and whether a call takes how it settles, a rejection too.
	Promise(bool),
}
#[derive(Clone, Copy)]
enum Settlement {
	Value,
	Rejected,
	Fatal,
}
struct Entry {
	value: Root,
	kind: Token,
	waker: Cell<Option<rt::Waker>>,
	accepted: Cell<bool>,
	result: RefCell<Option<(Settlement, Root)>>,
}
impl Drop for Entry {
	fn drop(&mut self) {
		// SAFETY: each poll transfers one waker, taken at most once.
		if let Some(w) = self.waker.take() {
			unsafe { w.release() }
		}
	}
}
impl Local {
	/// The table of the tokens of `kind`.
	fn table(&mut self, kind: Token) -> &mut Ids<Rc<Entry>> {
		match kind {
			Token::Wake => &mut self.wakers,
			_ => &mut self.tokens,
		}
	}
}
impl Cx {
	fn insert(&self, v: Value, kind: Token) -> usize {
		let e = Rc::new(Entry {
			value: Root::new(self.env, v),
			kind,
			waker: Cell::new(None),
			accepted: Cell::new(false),
			result: Default::default(),
		});
		let id = self.next_token();
		self.local(|l| l.table(kind).insert(id, e));
		id
	}
	/// A token no other call or wake goes by, which any thread finds this environment by.
	fn next_token(&self) -> usize {
		self.local(|l| {
			l.last_token += 1;
			if l.last_token.is_multiple_of(TOKENS as usize) || l.last_token == 1 {
				let mut blocks = blocks();
				let b = blocks.next;
				blocks.next += 1;
				// SAFETY: the JS thread alone issues tokens, with a strong hold until teardown.
				unsafe {
					blocks.owners.insert(b, self.home.arc());
					self.home.blocks.get().push(b)
				}
				l.last_token = (b * TOKENS) as usize;
			}
			l.last_token
		})
	}
	pub fn token(&self, v: Value, kind: Token) -> JsResult<*mut c_void> {
		if !matches!(self.ty(v), 6 | 7) {
			return self.range("expected a callback");
		}
		let id = self.insert(v, kind);
		self.staged.borrow_mut().push((id, kind));
		Ok(id as *mut c_void)
	}
	fn find(&self, id: usize) -> Rc<Entry> {
		self.local(|l| l.tokens.get(&id).cloned())
			.unwrap_or_else(|| rt::fail("node", "missing callback"))
	}
	// A failed no-op distinguishes termination from an exception in user
	// code. Avoid constructing a JS error while JS cannot run.
	fn callable(&self) -> bool {
		let mut out = null_mut();
		// SAFETY: only the environment thread probes the initialized addon.
		unsafe {
			if (api().call_function)(self.env, self.undefined(), self.cached(Key::Noop), 0, null(), &mut out) == 0 {
				return true;
			}
			(api().get_and_clear_last_exception)(self.env, &mut out);
			*self.home.gone.get() = true;
			self.home.exit();
		}
		false
	}
	fn notify(&self, op: usize, id: usize) {
		if op == 0
			&& let Some(p) = self.local(|l| l.pending.get(&id).cloned())
		{
			// Polled in a microtask, once however often it is woken until then.
			if !p.woken.replace(true) {
				self.local(|l| l.woken.push_back(id));
				self.notified(self.std(Key::QueueMicrotask, &[self.cached(Key::Resume)]).map(drop))
			}
			return;
		}
		let entry = self.local(|l| match op {
			0 => l.wakers.get(&id).cloned(),
			1 => l.wakers.remove(&id),
			_ => l.tokens.remove(&id),
		});
		let Some(e) = entry else { return };
		let v = e.value.value();
		let result = (|| {
			if op == 0 {
				self.std(Key::QueueMicrotask, &[v])?;
			} else if matches!(e.kind, Token::Callback) {
				let close = self.get(v, c"close")?;
				if !self.absent(close) {
					self.call(v, close, &[])?;
				}
			} else if matches!(e.kind, Token::Promise(_)) && e.result.borrow().is_none() {
				let cancel = self.std(Key::CallCancel, &[v])?;
				if !self.absent(cancel) {
					self.apply(cancel, None, &[])?;
				}
			}
			Ok(())
		})();
		self.notified(result)
	}
	fn notified(&self, result: JsResult<()>) {
		// Termination may also interrupt a notification already in progress.
		if let Err(e) = result
			&& self.callable()
		{
			self.abort("a drop", e)
		}
	}
	fn abort(&self, what: &str, e: Value) -> ! {
		let mut s = null_mut();
		// SAFETY: the error belongs to this callback scope.
		if unsafe { (api().coerce_to_string)(self.env, e, &mut s) } == 0
			&& let Ok(msg) = self.string(s)
		{
			rt::fail(what, &format!("a call into JavaScript threw {msg}"))
		}
		rt::fail("JavaScript", "a callback threw")
	}
	pub fn waker(&self, v: Value) -> JsResult<rt::Waker> {
		Ok(rt::Waker {
			wake: Some(rust2_wake),
			drop: Some(rust2_waker_drop),
			data: self.token(v, Token::Wake)?,
		})
	}
	pub fn waker_value(&self, w: rt::Waker) -> JsResult<Value> {
		self.keep(Object::Waker(Rc::new(Wake(Cell::new(Some(w))))), |id| {
			self.std(Key::Waker, &[id])
		})
	}
	pub fn promise(&self, v: Value, payload: bool) -> JsResult<*mut c_void> {
		let data = self.token(v, Token::Promise(payload))?;
		let id = self.number(data as usize as f64);
		self.std(Key::Subscribe, &[v, id])?;
		Ok(data)
	}
	/// Keep how the promise of the token `id` settled, unless Rust has let go of it.
	fn settle(&self, id: usize, rejected: bool, result: Value) -> JsResult<()> {
		let Some(e) = self.local(|l| l.tokens.get(&id).cloned()) else {
			return Ok(());
		};
		if e.result.borrow().is_some() {
			return Ok(());
		}
		let outcome = if !rejected {
			Settlement::Value
		} else if matches!(e.kind, Token::Promise(true)) {
			Settlement::Rejected
		} else {
			let mut cancelled = false;
			// SAFETY: registered Cancelled belongs to the same JS environment.
			self.status(unsafe {
				(api().instanceof)(self.env, result, self.cached(Key::Cancelled), &mut cancelled)
			})?;
			if cancelled {
				Settlement::Rejected
			} else if e.accepted.get() {
				self.abort("a future given to Rust", result)
			} else {
				Settlement::Fatal
			}
		};
		let value = Root::new(self.env, self.array(&[result])?);
		*e.result.borrow_mut() = Some((outcome, value));
		// The latest poll handed over its waker.
		if let Some(w) = e.waker.take() {
			// SAFETY: taken, so woken and released once.
			unsafe {
				serve(|| {
					w.wake();
					w.release()
				})
			}
		}
		Ok(())
	}
	pub fn foreign(&self, v: Value, payload: bool) -> JsResult<rt::ForeignFuture> {
		Ok(rt::ForeignFuture {
			poll: Some(future_poll),
			free: Some(free),
			data: self.promise(v, payload)?,
		})
	}
	pub fn payload(&self, data: *mut c_void) -> JsResult<Value> {
		let e = self
			.local(|l| l.tokens.remove(&(data as usize)))
			.unwrap_or_else(|| rt::fail("payload", "foreign payload"));
		let (failed, r) = e
			.result
			.borrow_mut()
			.take()
			.unwrap_or_else(|| rt::fail("payload", "missing result"));
		let v = self.at(r.value(), 0)?;
		if matches!(failed, Settlement::Value) {
			Ok(v)
		} else {
			Err(v)
		}
	}
	pub fn reader(&self, v: Value) -> JsResult<rt::ForeignReader> {
		Ok(rt::ForeignReader {
			read: Some(read),
			seek: Some(seek),
			data: self.token(v, Token::Lent)?,
		})
	}
	fn io_error(&self, e: Value) -> rt::Buf {
		let mut error = false;
		// SAFETY: the exception belongs to this callback's handle scope.
		let msg = self
			.status(unsafe { (api().is_error)(self.env, e, &mut error) })
			.and_then(|()| if error { self.get(e, c"message") } else { Ok(e) })
			.and_then(|v| self.std(Key::String, &[v]))
			.and_then(|v| self.string(v))
			.unwrap_or_else(|_| "reader failed".into());
		rt::Buf::vec(msg.into_bytes())
	}
}
struct Wake(Cell<Option<rt::Waker>>);
impl Drop for Wake {
	fn drop(&mut self) {
		if let Some(w) = self.0.take() {
			// SAFETY: the last owner releases once. While the environment
			// is live the destructor can join a thread calling back into JS.
			unsafe {
				if here().is_some() {
					serve(|| w.release())
				} else {
					w.release()
				}
			}
		}
	}
}
pub unsafe fn callback<R>(data: *mut c_void, what: &str, f: impl FnOnce(&Cx, Value) -> JsResult<R>) -> R {
	// SAFETY: calls are synchronous. The originating Rust stack stays live until return.
	unsafe {
		call(data, what, |cx| {
			let e = cx.find(data as usize);
			f(cx, e.value.value()).unwrap_or_else(|err| cx.abort(what, err))
		})
	}
}
unsafe extern "C" fn read(data: *mut c_void, buf: *mut u8, len: usize, n: *mut usize, err: *mut rt::Buf) -> bool {
	// SAFETY: Rust lends the destination and outputs until the synchronous callback returns.
	unsafe {
		callback(data, "callback", |cx, v| {
			let a = cx.allocate(len, 1, 1)?.0;
			match cx.apply(v, Some(c"read"), &[a]) {
				Ok(count) => {
					let count = cx.usize(count)?;
					let (p, available) = cx.info(a, "Uint8Array")?;
					if count > 0 && count <= len && count <= available {
						std::ptr::copy_nonoverlapping(p, buf, count)
					}
					n.write(if count > available { usize::MAX } else { count });
					Ok(true)
				}
				Err(e) => {
					err.write(cx.io_error(e));
					Ok(false)
				}
			}
		})
	}
}
unsafe extern "C" fn seek(data: *mut c_void, whence: i32, offset: i64, pos: *mut u64, err: *mut rt::Buf) -> bool {
	// SAFETY: one of the two outputs is initialized before returning.
	unsafe {
		callback(data, "callback", |cx, v| {
			let from = cx.str(match whence {
				0 => "Start",
				1 => "Current",
				_ => "End",
			});
			let off = if whence == 0 {
				cx.u64v(offset as u64)
			} else {
				cx.i64v(offset)
			};
			match cx.apply(v, Some(c"seek"), &[off, from]) {
				Ok(p) => {
					pos.write(cx.u64(p)?);
					Ok(true)
				}
				Err(e) => {
					err.write(cx.io_error(e));
					Ok(false)
				}
			}
		})
	}
}
unsafe extern "C" fn future_poll(data: *mut c_void, w: rt::Waker) -> bool {
	// SAFETY: the slotless future transfers its waker, retaining its result for payload().
	unsafe { poll_inner(data, w, None::<fn(&Cx, Value) -> JsResult<()>>) }
}
pub unsafe fn poll(data: *mut c_void, w: rt::Waker, set: impl FnOnce(&Cx, Value) -> JsResult<()>) -> bool {
	// SAFETY: the setter's output slot lives through this call.
	unsafe { poll_inner(data, w, Some(set)) }
}
unsafe fn poll_inner(data: *mut c_void, w: rt::Waker, set: Option<impl FnOnce(&Cx, Value) -> JsResult<()>>) -> bool {
	// SAFETY: Rust transfers one waker per poll; replace or release it exactly once.
	unsafe {
		callback(data, "callback", |cx, _| {
			let e = cx.find(data as usize);
			if let Some(old) = e.waker.take() {
				old.release()
			}
			let result = e.result.borrow().as_ref().map(|(failed, r)| (*failed, r.value()));
			if let Some((failed, r)) = result {
				w.release();
				if let Some(set) = set {
					let value = cx.at(r, 0)?;
					if !matches!(failed, Settlement::Value) {
						return Err(value);
					}
					set(cx, value)?
				}
				Ok(true)
			} else {
				e.waker.set(Some(w));
				Ok(false)
			}
		})
	}
}

type Poll = fn(&Cx, *mut rt::Future, rt::Waker) -> JsResult<Option<Value>>;
// A queued wake or a saved cancel function can outlive its call, whose id then finds nothing.
unsafe extern "C" fn resume(env: Env, info: Info) -> Value {
	// SAFETY: the host calls this with its own callback info.
	unsafe {
		entry::<0>(env, info, |cx, _| {
			let woken = cx.local(|l| l.woken.pop_front().and_then(|id| l.pending.get(&id).cloned()));
			if let Some(p) = woken {
				p.woken.set(false);
				p.step(cx)?;
			}
			Ok(cx.undefined())
		})
	}
}
struct Pending {
	id: usize,
	future: Cell<Option<*mut rt::Future>>,
	free: unsafe extern "C" fn(*mut rt::Future),
	poll: Poll,
	deferred: *mut c_void,
	promise: Root,
	polling: Cell<bool>,
	/// Whether a microtask is queued to poll it.
	woken: Cell<bool>,
	reason: RefCell<Option<Root>>,
}
impl Drop for Pending {
	fn drop(&mut self) {
		// SAFETY: only at teardown if a call has not yet released the future.
		if let Some(f) = self.future.take() {
			unsafe { (self.free)(f) }
		}
	}
}
impl Pending {
	fn step(&self, cx: &Cx) -> JsResult<()> {
		let Some(future) = self.future.get() else { return Ok(()) };
		if self.polling.replace(true) {
			return Ok(());
		}
		// The call's id, which owns nothing to drop. Rust compares each poll's waker with the
		// last, and keeps one that is the same.
		let waker = rt::Waker {
			wake: Some(rust2_wake),
			drop: None,
			data: self.id as *mut c_void,
		};
		let result = (self.poll)(cx, future, waker);
		self.polling.set(false);
		match result {
			Ok(None) => self.cancel(cx),
			Ok(Some(v)) => self.finish(cx, Ok(v)),
			Err(e) => self.finish(cx, Err(e)),
		}
	}
	fn cancel(&self, cx: &Cx) -> JsResult<()> {
		if self.polling.get() {
			return Ok(());
		}
		let reason = self.reason.borrow_mut().take();
		if let Some(r) = reason {
			cx.apply(self.promise.value(), Some(c"catch"), &[cx.cached(Key::Noop)])?;
			self.finish(cx, Err(cx.at(r.value(), 0)?))?
		}
		Ok(())
	}
	fn finish(&self, cx: &Cx, result: JsResult<Value>) -> JsResult<()> {
		let Some(future) = self.future.take() else {
			return Ok(());
		};
		let last = cx.local(|l| {
			l.pending.remove(&self.id);
			l.pending.is_empty()
		});
		// SAFETY: this was the final poll or cancellation. The deferred settles once.
		unsafe {
			if last {
				ok(
					(api().unref_threadsafe_function)(cx.env, cx.home.tsfn.load(Ordering::Acquire)),
					"unref",
				)
			}
			serve(|| (self.free)(future));
			cx.std(Key::Settled, &[self.promise.value()])?;
			cx.status(match result {
				Ok(v) => (api().resolve_deferred)(cx.env, self.deferred, v),
				Err(e) => (api().reject_deferred)(cx.env, self.deferred, e),
			})
		}
	}
}
impl Cx {
	pub fn pending(
		&self,
		future: *mut rt::Future,
		free: unsafe extern "C" fn(*mut rt::Future),
		poll: Poll,
	) -> JsResult<Value> {
		let (mut deferred, mut promise) = (null_mut(), null_mut());
		// SAFETY: the host creates both handles in this environment.
		self.status(unsafe { (api().create_promise)(self.env, &mut deferred, &mut promise) })?;
		let id = self.next_token();
		self.std(Key::Pend, &[promise, self.number(id as f64)])?;
		let p = Rc::new(Pending {
			id,
			future: Cell::new(Some(future)),
			free,
			poll,
			deferred,
			promise: Root::new(self.env, promise),
			woken: Cell::new(false),
			polling: Cell::new(false),
			reason: Default::default(),
		});
		if self.local(|l| {
			l.pending.insert(id, p.clone());
			l.pending.len() == 1
		}) {
			// SAFETY: keep the event loop alive until the last pending call settles.
			unsafe {
				ok(
					(api().ref_threadsafe_function)(self.env, self.home.tsfn.load(Ordering::Acquire)),
					"ref",
				)
			}
		}
		p.step(self)?;
		Ok(promise)
	}
	pub fn ready(&self, value: impl FnOnce() -> JsResult<Value>) -> JsResult<Value> {
		match value() {
			Ok(v) => self.std(Key::Ready, &[v]),
			Err(e) => self.std(Key::Failed, &[e]),
		}
	}
	pub fn stream(&self, v: Value, key: &'static CStr, none: bool, fallible: bool) -> JsResult<Value> {
		self.std(
			Key::Stream,
			&[
				self.get(self.cached(Key::Exports), key)?,
				v,
				if none { self.cached(Key::None) } else { self.undefined() },
				self.boolean(fallible),
			],
		)
	}
}
unsafe extern "C" fn native_init(env: Env, info: Info) -> Value {
	// SAFETY: called by the host synchronously during ESM evaluation.
	unsafe {
		entry::<2>(env, info, |cx, [glue, std]| {
			let global = cx.global();
			if !*cx.home.initialized.get() {
				for (k, name) in [
					(Key::Error, c"Error"),
					(Key::RangeError, c"RangeError"),
					(Key::TypeError, c"TypeError"),
					(Key::String, c"String"),
					(Key::Map, c"Map"),
					(Key::Set, c"Set"),
					(Key::QueueMicrotask, c"queueMicrotask"),
				] {
					cx.put(k, cx.get(global, name)?)
				}
			}
			if cx.bits(glue)? as u64 != super::GLUE || !super::compatible() {
				return cx.error("the addon and binding disagree");
			}
			if *cx.home.initialized.get() {
				return cx.error("the addon is loaded already in this environment: load it once");
			}
			cx.put(Key::From, cx.get(cx.get(global, c"Array")?, c"from")?);
			let bytes = cx.get(cx.get(global, c"Uint8Array")?, c"prototype")?;
			cx.put(Key::TypedSet, cx.get(bytes, c"set")?);
			for &(k, name) in Key::STD {
				let f = cx.get(std, name)?;
				if !matches!(cx.ty(f), 5 | 7) {
					return cx.error("incompatible @rust2/std");
				}
				cx.put(k, f)
			}
			let str_proto = cx.get(cx.get(std, c"Str")?, c"prototype")?;
			cx.put(Key::StrText, cx.get(str_proto, c"toString")?);
			cx.put(Key::Snapshot, cx.allocate(1024, 1, 1)?.0);
			cx.put(Key::Noop, native!(cx, |cx, []| Ok(cx.undefined()))?);
			cx.put(Key::Resume, cx.function(resume)?);
			let addon = cx.addon()?;
			for &(k, name) in Key::ADDON {
				cx.put(k, cx.get(addon, name)?)
			}
			let exports = cx.plain();
			for &(name, callback) in super::CALLS {
				let mut f = null_mut();
				ok(
					(api().create_function)(env, name.as_ptr(), usize::MAX, callback, null_mut(), &mut f),
					"binding function",
				);
				cx.set(exports, name, f)?;
			}
			cx.put(Key::Exports, exports);
			cx.set(cx.this, c"$exports", exports)?;
			*cx.home.initialized.get() = true;
			Ok(exports)
		})
	}
}
