//! The runtime the Python glue's extension functions share: the conversions between
//! Python's values and the C ABI's, the handles objects own, and the queue a future's
//! and a waker's wakes reach the event loop through.
//!
//! A thread is attached while it may touch Python: it holds the GIL, as a call from Python
//! does. The glue is attached only while it touches Python: it detaches around each call
//! into the C ABI, so Rust may call Python back from any thread, as a lent closure or a
//! trait method, while the caller waits. A wake never attaches: it queues a token and writes a byte to a
//! socket the event loop reads, and the loop does the rest. A wake on the loop's own
//! thread, during a call, writes nothing: the call schedules the loop's dispatch once it
//! returns.
//!
//! The runtime never relies on the GIL for its own state: what threads share is atomic,
//! behind a lock no Python runs under, or set once. The `python` feature builds it on the
//! stable ABI, `abi3`, for CPython 3.11 and later with a GIL.

use std::cell::{Cell, RefCell, UnsafeCell};
use std::ffi::{CStr, c_char, c_int, c_void};
use std::io::{Read, Write};
use std::ptr::{NonNull, null, null_mut};
use std::sync::atomic::{AtomicBool, AtomicI64, AtomicPtr, AtomicU8, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, OnceLock};

pub use pyo3_ffi::*;

use crate::rt;

/// A Python exception is set, for the caller to return null with.
pub struct Raised;

pub type R<T> = Result<T, Raised>;

/// A table Python reads for the process's life, such as a method's: shared, as Python only
/// reads it once it is made.
pub struct Table<T, const N: usize>(pub UnsafeCell<[T; N]>);

// SAFETY: Python reads it, and nothing writes it once made.
unsafe impl<T, const N: usize> Sync for Table<T, N> {}

impl<T, const N: usize> Table<T, N> {
	pub const fn new(items: [T; N]) -> Self {
		Self(UnsafeCell::new(items))
	}

	pub const fn ptr(&self) -> *mut T {
		self.0.get().cast()
	}
}

/// A method table.
pub type Methods<const N: usize> = Table<PyMethodDef, N>;

/// A strong reference, released when dropped.
pub struct Obj(NonNull<PyObject>);

impl Obj {
	/// A new reference a call returned, or the exception it raised.
	///
	/// # Safety
	/// `ptr` is null with an exception set, or a new reference, and the thread is attached.
	pub unsafe fn new(ptr: *mut PyObject) -> R<Self> {
		NonNull::new(ptr).map(Self).ok_or(Raised)
	}

	/// A new reference to `ptr`, which the caller borrows.
	///
	/// # Safety
	/// `ptr` is a live object, and the thread is attached.
	pub unsafe fn borrowed(ptr: *mut PyObject) -> Self {
		// SAFETY: the caller's contract.
		unsafe { Py_IncRef(ptr) };
		Self(NonNull::new(ptr).expect("a live object"))
	}

	pub fn ptr(&self) -> *mut PyObject {
		self.0.as_ptr()
	}

	/// The reference, for a caller that steals it.
	pub fn into_ptr(self) -> *mut PyObject {
		let ptr = self.ptr();
		std::mem::forget(self);
		ptr
	}
}

impl Drop for Obj {
	fn drop(&mut self) {
		// SAFETY: a strong reference, dropped attached, as every `Obj` is.
		unsafe { Py_DecRef(self.ptr()) };
	}
}

/// Raise `exc` with `msg`.
pub fn raise<T>(exc: *mut PyObject, msg: &str) -> R<T> {
	// SAFETY: the thread is attached, and `exc` is an exception type.
	unsafe {
		let msg = PyUnicode_FromStringAndSize(msg.as_ptr().cast(), msg.len() as Py_ssize_t);
		if !msg.is_null() {
			PyErr_SetObject(exc, msg);
			Py_DecRef(msg);
		}
	}
	Err(Raised)
}

/// Warn of a call of a deprecated item, as `msg` says: a `DeprecationWarning` at the caller
/// `level` frames up, which raises where warnings are errors.
pub fn deprecated(msg: &CStr, level: isize) -> R<()> {
	// SAFETY: the thread is attached, and the category is a static warning type.
	match unsafe { PyErr_WarnEx(PyExc_DeprecationWarning, msg.as_ptr(), level) } {
		0 => Ok(()),
		_ => Err(Raised),
	}
}

/// Raise for a call of `what`, or a value of it crossing in, which the library's target
/// lacks: the binding serves other targets, which have it.
pub fn missing<T>(what: &str) -> R<T> {
	// SAFETY: a static exception type.
	raise(
		unsafe { PyExc_NotImplementedError },
		&format!("{what}: it is not on this library's target"),
	)
}

pub fn type_error<T>(msg: &str) -> R<T> {
	// SAFETY: a static exception type.
	raise(unsafe { PyExc_TypeError }, msg)
}

pub fn value_error<T>(msg: &str) -> R<T> {
	// SAFETY: a static exception type.
	raise(unsafe { PyExc_ValueError }, msg)
}

fn overflow<T>(msg: &str) -> R<T> {
	// SAFETY: a static exception type.
	raise(unsafe { PyExc_OverflowError }, msg)
}

/// Run an extension function's body, returning null once it raised.
pub fn wrap(f: impl FnOnce() -> R<Obj>) -> *mut PyObject {
	match f() {
		Ok(obj) => obj.into_ptr(),
		Err(Raised) => null_mut(),
	}
}

/// The `n` arguments of a fast call of `name`.
///
/// # Safety
/// `args` points at `nargs` live objects.
pub unsafe fn args<'a>(args: *mut *mut PyObject, nargs: Py_ssize_t, n: usize, name: &str) -> R<&'a [*mut PyObject]> {
	if nargs as usize != n {
		return type_error(&format!("{name}() takes {n} arguments ({nargs} given)"));
	}
	match n {
		0 => Ok(&[]),
		// SAFETY: the caller's contract.
		n => Ok(unsafe { std::slice::from_raw_parts(args, n) }),
	}
}

/// The arguments of a call of `name`, a function Python calls directly whose parameters
/// are `names`, in their order after `this`, its `self` if it is a method: `n`
/// positional ones at `a`, then one for each name in `kw`. A wrong call raises as Python
/// raises for a `def` with these parameters.
///
/// # Safety
/// `a` points at `n` live objects, then one for each name in `kw`, a tuple of `str` or
/// null.
pub unsafe fn params<const N: usize>(
	this: Option<*mut PyObject>,
	a: *const *mut PyObject,
	n: Py_ssize_t,
	kw: *mut PyObject,
	names: &[&str],
	name: &str,
) -> R<[*mut PyObject; N]> {
	let mut out = [null_mut(); N];
	let skip = match this {
		Some(this) => {
			out[0] = this;
			1
		}
		None => 0,
	};
	let n = n as usize;
	if n > names.len() {
		let (takes, given) = (names.len() + skip, n + skip);
		let s = if takes == 1 { "" } else { "s" };
		let was = if given == 1 { "was" } else { "were" };
		return type_error(&format!("{name}() takes {takes} positional argument{s} but {given} {was} given"));
	}
	// SAFETY: the caller's contract; `a` may be null when it points at nothing.
	unsafe {
		if n != 0 {
			out[skip..skip + n].copy_from_slice(std::slice::from_raw_parts(a, n));
		}
		if !kw.is_null() {
			for k in 0..PyTuple_Size(kw) {
				let mut len = 0;
				let key = PyUnicode_AsUTF8AndSize(PyTuple_GetItem(kw, k), &mut len);
				if key.is_null() {
					return Err(Raised);
				}
				let key = std::slice::from_raw_parts(key.cast::<u8>(), len as usize);
				let key = String::from_utf8_lossy(key);
				let Some(p) = names.iter().position(|name| *name == key) else {
					return type_error(&format!("{name}() got an unexpected keyword argument '{key}'"));
				};
				if !out[skip + p].is_null() {
					return type_error(&format!("{name}() got multiple values for argument '{key}'"));
				}
				out[skip + p] = *a.add(n + k as usize);
			}
		}
	}
	let missing: Vec<String> = names
		.iter()
		.zip(&out[skip..])
		.filter(|(_, arg)| arg.is_null())
		.map(|(name, _)| format!("'{name}'"))
		.collect();
	if let Some((last, rest)) = missing.split_last() {
		let (s, list) = match rest.len() {
			0 => ("", last.clone()),
			1 => ("s", format!("{} and {last}", rest[0])),
			_ => ("s", format!("{}, and {last}", rest.join(", "))),
		};
		return type_error(&format!(
			"{name}() missing {} required positional argument{s}: {list}",
			missing.len()
		));
	}
	Ok(out)
}

/// Call into the C ABI detached, the GIL released, so Rust may call Python back from any
/// thread while this one waits, then resume what it woke on this thread's loop.
pub fn call<T>(f: impl FnOnce() -> T) -> T {
	detached(false, f)
}

/// Callback-free calls still release the GIL, but cannot wake a waiter inline.
pub fn detached<T>(no_foreign_callback: bool, f: impl FnOnce() -> T) -> T {
	// A call inside another keeps its loop: none starts on a thread one runs on.
	let outer = RUNNING.get();
	if !(crate::PROVEN && no_foreign_callback)
		&& outer == 0
		&& WAITS.with_borrow(|waits| waits.as_ref().is_some_and(|w| w.load(Ordering::Relaxed) != 0))
	{
		RUNNING.set(waited_loop());
	}
	// SAFETY: this thread is attached, and touches no Python object until it attaches again.
	let state = unsafe { PyEval_SaveThread() };
	let result = f();
	// SAFETY: released just above.
	unsafe { PyEval_RestoreThread(state) };
	RUNNING.set(outer);
	// First, as a drain it queues at once may be one to resume.
	if rt::Thread::made() {
		drains();
	}
	if !RESUMES.with_borrow(Vec::is_empty) {
		resume();
	}
	result
}

/// The event loop running here, forgetting what waited once none runs: [`call`]'s branch for
/// a thread something waits on a loop from, kept out of line so every extension function
/// that inlines `call` doesn't carry it (3.4% of the extension's code).
#[cold]
#[inline(never)]
fn waited_loop() -> usize {
	let running = running_loop();
	if running == 0 {
		// Until a loop polls or takes here again, which it does once it runs.
		WAITS.take();
	}
	running
}

/// Call a leaf, as `Abi::leaf` proves it, attached, keeping any GIL, which nothing in it waits on, when
/// the build runs the bodies the proof saw and each borrow is `owned`, a handle's own, whose
/// check it covers; else as [`call`] calls any other.
#[inline]
pub fn leaf<T>(owned: bool, f: impl FnOnce() -> T) -> T {
	match crate::PROVEN && owned {
		true => f(),
		false => call(f),
	}
}

/// The token of a drain, which no future or `Waker` takes.
const DRAIN: i64 = 0;

/// A call made a value that is not `Send`: give this thread a wake that queues a drain on
/// the event loop running here, if one is, so a free on another thread reaches an idle
/// loop, which its `Queue.drain` then runs.
#[cold]
fn drains() {
	// SAFETY: the thread is attached. An exception the caller has set is kept aside while Python
	// runs, and put back after.
	unsafe {
		let (mut kind, mut value, mut trace) = (null_mut(), null_mut(), null_mut());
		PyErr_Fetch(&mut kind, &mut value, &mut trace);
		// With no loop running here, the thread drains at its next call instead.
		let running = running_loop();
		let woken = DRAINS.with_borrow(|drains| {
			drains.upgrade().is_some_and(|queue| queue.event_loop == running && !queue.closed.load(Ordering::Relaxed))
		});
		if running != 0 && !woken {
			match Obj::new(PyObject_CallNoArgs(ty(T_DRAINS))).and_then(|queue| queue_of(queue.ptr())) {
				Ok(queue) => drain_on(&queue),
				// The thread drains at its next call instead, and an interrupt its Python ran
				// into is raised again at the thread's next chance.
				Err(Raised) if PyErr_ExceptionMatches(PyExc_KeyboardInterrupt) != 0 => {
					PyErr_Clear();
					PyErr_SetInterrupt();
				}
				Err(Raised) => PyErr_WriteUnraisable(ty(T_DRAINS)),
			}
		}
		PyErr_Restore(kind, value, trace);
	}
}

/// Wake this thread through `queue` for each drain.
fn drain_on(queue: &Arc<Queue>) {
	let weak = Arc::downgrade(queue);
	DRAINS.set(weak.clone());
	rt::Thread::wake_here(Arc::new(move || {
		if let Some(queue) = weak.upgrade() {
			queue.push(DRAIN);
		}
	}));
}

/// `drain()`, on the thread running its loop: drop what other threads freed of the
/// thread's values that are not `Send`.
unsafe extern "C" fn queue_drain(_: *mut PyObject, _: *mut PyObject) -> *mut PyObject {
	call(rt::Thread::drain_here);
	wrap(none)
}

thread_local! {
	/// The count of what waits on the event loop that last polled or took on this thread,
	/// until a call finds none running: a call looks for the loop running only while
	/// something waits, as only then may it wake something on the loop.
	static WAITS: RefCell<Option<Arc<AtomicUsize>>> = const { RefCell::new(None) };
	/// The address of the event loop running on this thread, during a call, else `0`.
	static RUNNING: Cell<usize> = const { Cell::new(0) };
	/// The queues woken on their loop's thread during the calls it is in.
	static RESUMES: RefCell<Vec<Arc<Queue>>> = const { RefCell::new(Vec::new()) };
	/// The queue this thread's wake queues a drain on.
	static DRAINS: RefCell<std::sync::Weak<Queue>> = const { RefCell::new(std::sync::Weak::new()) };
}

static GET_RUNNING_LOOP: Class = OnceLock::new();

/// The address of the event loop running on this thread, or `0`: none is while an
/// exception is set, which a call must not run Python over.
fn running_loop() -> usize {
	// SAFETY: the thread is attached, and `asyncio._get_running_loop` neither raises nor runs
	// Python code.
	unsafe {
		if !PyErr_Occurred().is_null() {
			return 0;
		}
		let get = GET_RUNNING_LOOP.get().expect("loaded").ptr();
		let Ok(running) = Obj::new(PyObject_CallNoArgs(get)) else {
			PyErr_Clear();
			return 0;
		};
		match is_none(running.ptr()) {
			true => 0,
			false => running.ptr() as usize,
		}
	}
}

/// Schedule the dispatch of each queue a call woke on its loop's thread, as the loop's
/// next callback, or else through its socket as a wake from another thread is.
#[cold]
fn resume() {
	let woken = RESUMES.with_borrow_mut(std::mem::take);
	let resume = ty(T_RESUME);
	// SAFETY: the thread is attached. An exception the caller has set is kept aside while Python
	// runs, and put back after.
	unsafe {
		let (mut kind, mut value, mut trace) = (null_mut(), null_mut(), null_mut());
		PyErr_Fetch(&mut kind, &mut value, &mut trace);
		let running = match Obj::new(PyObject_CallNoArgs(resume)) {
			Ok(queue) => is_type(queue.ptr(), &QUEUE).then(|| queue_of(queue.ptr()).ok()).flatten(),
			Err(Raised) => {
				// Nothing is lost: each queue's socket signals it instead, and an interrupt
				// its Python ran into is raised again at the thread's next chance.
				if PyErr_ExceptionMatches(PyExc_KeyboardInterrupt) != 0 {
					PyErr_Clear();
					PyErr_SetInterrupt();
				} else {
					PyErr_WriteUnraisable(resume);
				}
				None
			}
		};
		for queue in woken {
			if !running.as_ref().is_some_and(|running| Arc::ptr_eq(running, &queue)) {
				queue.signal();
			}
		}
		PyErr_Restore(kind, value, trace);
	}
}

/// Run `f` calling into Python, from whatever thread Rust calls on, attached; an
/// exception it raises aborts with what it was, since Rust has nowhere to unwind it to.
pub fn upcall<T>(what: &str, f: impl FnOnce() -> R<T>) -> T {
	// SAFETY: any thread may attach.
	let gil = unsafe { PyGILState_Ensure() };
	match f() {
		Ok(value) => {
			// SAFETY: taken above.
			unsafe { PyGILState_Release(gil) };
			value
		}
		Err(Raised) => {
			// SAFETY: the thread is attached, and an exception is set.
			unsafe { PyErr_Print() };
			rt::fail(what, "a call into Python raised")
		}
	}
}

/// A Python string interned once, such as a field's name.
pub struct Key(&'static CStr, AtomicPtr<PyObject>);

impl Key {
	pub const fn new(name: &'static CStr) -> Self {
		Self(name, AtomicPtr::new(null_mut()))
	}

	/// The string, which lives as long as the interpreter. Threads that race to intern it
	/// get the same string.
	pub fn get(&self) -> R<*mut PyObject> {
		let ptr = self.1.load(Ordering::Acquire);
		if !ptr.is_null() {
			return Ok(ptr);
		}
		// SAFETY: the thread is attached.
		let ptr = unsafe { PyUnicode_InternFromString(self.0.as_ptr()) };
		if ptr.is_null() {
			return Err(Raised);
		}
		self.1.store(ptr, Ordering::Release);
		Ok(ptr)
	}
}

/// What a call borrows from Python until it returns: the objects and copies whose memory
/// it reads, the lent handles it holds, and what it gives Rust, taken back if the call
/// never happens.
#[derive(Default)]
pub struct Scope {
	keep: Vec<Obj>,
	arrays: Vec<Box<dyn std::any::Any>>,
	/// The lent handles held. Inline, as a call holds few, so holding one allocates nothing.
	held: smallvec::SmallVec<[Obj; 4]>,
	/// The objects Rust lends a callback, ended once it returns.
	lent: Vec<Obj>,
	/// Python implementations and wakers given to Rust, taken back unless the call
	/// happens.
	given: Vec<Obj>,
	nodes: Vec<rt::Waker>,
	/// Awaitables given to Rust, freed unless the call happens.
	futures: Vec<rt::ForeignFuture>,
	/// Buffers handed to Rust, which takes them, freed unless the call happens.
	bufs: Vec<rt::Buf>,
}

impl Scope {
	/// Keep `obj` until the call returns, returning it borrowed.
	pub fn keep(&mut self, obj: Obj) -> *mut PyObject {
		let ptr = obj.ptr();
		self.keep.push(obj);
		ptr
	}

	/// Note that the call happened: what it was given is Rust's.
	pub fn done(&mut self) {
		self.given();
	}

	/// Raise for the call of `what` unless its `status` is zero: a run-time check failed,
	/// so Rust moved nothing out, though it took and dropped what it was given.
	pub fn status(&mut self, status: i32, what: &str) -> R<()> {
		if status == 0 {
			return Ok(());
		}
		self.given();
		check_status(status, what)
	}

	/// Note that what the call was given is Rust's.
	fn given(&mut self) {
		while let Some(given) = self.given.pop() {
			given.into_ptr();
		}
		self.nodes.clear();
		self.futures.clear();
		self.bufs.clear();
	}

	/// The handles held, which a future keeps until it ends.
	pub fn take_held(&mut self) -> Vec<Obj> {
		self.held.drain(..).collect()
	}
}

/// Raise for `what` unless its `status` is zero, as [`Scope::status`] does: a poll's.
pub fn check_status(status: i32, what: &str) -> R<()> {
	if status == 0 {
		return Ok(());
	}
	let mut message = format!("{what}: {}", rt::Status::text(status).to_string_lossy());
	if let Some(holder) = super::holder() {
		message = format!("{message} by {holder}");
	}
	// A value moved out or outlived is as a closed one, and any other check is a misuse.
	// SAFETY: static exception types.
	let exc = match rt::Status::of(status) {
		Some(rt::Status::Moved | rt::Status::Outlived) => unsafe { PyExc_ValueError },
		_ => unsafe { PyExc_RuntimeError },
	};
	raise(exc, &message)
}

// Popping rather than draining, as each call drops a scope whose lists are mostly empty.
impl Drop for Scope {
	fn drop(&mut self) {
		while let Some(buf) = self.bufs.pop() {
			// SAFETY: a buffer the call never took.
			unsafe { buf.free() };
		}
		while let Some(waker) = self.nodes.pop() {
			// SAFETY: a waker the call never took.
			unsafe { waker.release() };
		}
		if !self.futures.is_empty() {
			// SAFETY: the thread is attached. The exception that failed the call is kept aside
			// while the frees run Python, and put back after.
			unsafe {
				let (mut kind, mut value, mut trace) = (null_mut(), null_mut(), null_mut());
				PyErr_Fetch(&mut kind, &mut value, &mut trace);
				while let Some(future) = self.futures.pop() {
					// An awaitable the call never took, so a supplied future the caller still owns.
					pollable_discard(future.data);
				}
				PyErr_Restore(kind, value, trace);
			}
		}
		while let Some(lent) = self.lent.pop() {
			// SAFETY: an object [`lent`] or [`lent_ref`] made.
			unsafe { end(lent.ptr()) };
		}
		while let Some(held) = self.held.pop() {
			// SAFETY: a handle this scope holds.
			unsafe { release(held.ptr()) };
		}
	}
}

/// What the generated Python registers: the classes, by the index the glue names each with,
/// the runtime's then the API's, and the plain enums' members, each read once.
struct Registry {
	types: Box<[Obj]>,
	members: Box<[OnceLock<Vec<(i64, Obj)>>]>,
}

// SAFETY: its objects live for the process, and only threads attached to the interpreter
// touch them.
unsafe impl Send for Registry {}
// SAFETY: as above; each set of members is set once.
unsafe impl Sync for Registry {}

/// The latest registry: a module loaded again registers its classes anew, and the one it
/// replaces is kept, as another thread may still read it.
static REGISTRY: AtomicPtr<Registry> = AtomicPtr::new(null_mut());

fn registry() -> &'static Registry {
	// SAFETY: a leaked registry, set before any glue function runs.
	unsafe { REGISTRY.load(Ordering::Acquire).as_ref() }.expect("the module registered its classes")
}

/// The runtime's entries, at the start of the registry: the awaitable a pending future
/// is, the runtime's `Duration`, `_resume`, which schedules the running loop's dispatch,
/// `Waker`, `_Pollable`, which runs an awaitable Rust polls, `ipaddress`'s two classes,
/// `_drains`, which returns the running loop's queue, and the runtime's `Str`, `Scalar`, and
/// `NonZero`.
pub const T_FUTURE: usize = 0;
const T_DURATION: usize = 1;
const T_RESUME: usize = 2;
const T_WAKER: usize = 3;
const T_POLLABLE: usize = 4;
const T_IPV4: usize = 5;
const T_IPV6: usize = 6;
const T_DRAINS: usize = 7;
const T_STR: usize = 8;
const T_SCALAR: usize = 9;
const T_NONZERO: usize = 10;
const T_STATIC_STR: usize = 11;
const T_STATIC_BYTES: usize = 12;

/// The class registered at `index`.
pub fn ty(index: usize) -> *mut PyObject {
	registry().types[index].ptr()
}

/// `_register(*classes)`: note the classes the glue makes values of, and set the glue's
/// members on them, in the main interpreter alone: a legacy subinterpreter before 3.15
/// shares the module `PyInit_` made, and its classes would replace the process's.
unsafe extern "C" fn register(_: *mut PyObject, args: *mut *mut PyObject, nargs: Py_ssize_t) -> *mut PyObject {
	wrap(|| {
		// SAFETY: the thread is attached; the main interpreter's ID is 0.
		if unsafe { PyInterpreterState_GetID(PyInterpreterState_Get()) } != 0 {
			// SAFETY: a static exception type.
			return raise(unsafe { PyExc_ImportError }, "the module loads only in the main interpreter");
		}
		// SAFETY: Python's call.
		let args = unsafe { std::slice::from_raw_parts(args, nargs as usize) };
		let registry: &'static Registry = Box::leak(Box::new(Registry {
			// SAFETY: each argument a live class.
			types: args.iter().map(|&class| unsafe { Obj::borrowed(class) }).collect(),
			members: args.iter().map(|_| OnceLock::new()).collect(),
		}));
		REGISTRY.store(std::ptr::from_ref(registry).cast_mut(), Ordering::Release);
		// SAFETY: the thread is attached, and each member's index one `_register` was passed.
		unsafe { install(registry) }?;
		none()
	})
}

/// A definition Python takes by a mutable pointer, though it only reads it.
fn mutable<T>(def: &T) -> *mut T {
	(def as *const T).cast_mut()
}

/// Set each of the glue's members on its class in `registry`, which another load may
/// replace meanwhile: a method as a method descriptor, which CPython calls without binding
/// it, as it does a builtin type's.
unsafe fn install(registry: &Registry) -> R<()> {
	let ty = |index: usize| registry.types[index].ptr();
	let install = INSTALL.get().expect("set as the module loaded");
	// SAFETY: the glue's table, which Python reads for the process's life; a descriptor
	// takes its entry's address, which it only reads.
	unsafe {
		let mut staticmethod = None;
		for n in 0..install.1 {
			let member = &*install.0.add(n);
			let (class, name, value) = match member {
				Member::Method(class, def) => (*class, def.ml_name, PyDescr_NewMethod(ty(*class).cast(), mutable(def))),
				Member::Get(class, def) => (*class, def.name, PyDescr_NewGetSet(ty(*class).cast(), mutable(def))),
				Member::Static(class, def) => {
					let f = Obj::new(PyCMethod_New(mutable(def), null_mut(), null_mut(), null_mut()));
					if staticmethod.is_none() {
						let builtins = Obj::new(PyImport_ImportModule(c"builtins".as_ptr()))?;
						staticmethod = Some(Obj::new(PyObject_GetAttrString(builtins.ptr(), c"staticmethod".as_ptr()))?);
					}
					let wrap = staticmethod.as_ref().expect("just set").ptr();
					(*class, def.ml_name, call_py(wrap, vec![f]).map_or(null_mut(), Obj::into_ptr))
				}
			};
			let value = Obj::new(value)?;
			if PyObject_SetAttrString(ty(class), name, value.ptr()) != 0 {
				return Err(Raised);
			}
		}
	}
	Ok(())
}

pub fn none() -> R<Obj> {
	// SAFETY: `None` is immortal; a reference to it is still counted on older versions.
	Ok(unsafe { Obj::borrowed(Py_None()) })
}

pub fn is_none(obj: *mut PyObject) -> bool {
	// SAFETY: comparing addresses.
	obj == unsafe { Py_None() }
}

/// Whether `obj` is an instance of the class registered at `index`.
pub fn is(obj: *mut PyObject, index: usize) -> bool {
	// SAFETY: the thread is attached, and `obj` is live.
	unsafe { PyObject_TypeCheck(obj, ty(index).cast()) != 0 }
}

/// A `TypeError` naming the class registered at `index` and what came instead.
fn expected<T>(obj: *mut PyObject, index: usize) -> R<T> {
	expected_named(obj, &type_name(ty(index)))
}

fn expected_named<T>(obj: *mut PyObject, want: &str) -> R<T> {
	// SAFETY: `obj` is live.
	let got = type_name(unsafe { Py_TYPE(obj) }.cast());
	type_error(&format!("expected {want}, got {got}"))
}

/// A class's name, for an error.
fn type_name(class: *mut PyObject) -> String {
	// SAFETY: the thread is attached, and `class` is a type.
	unsafe {
		let Ok(name) = Obj::new(PyType_GetName(class.cast())) else {
			PyErr_Clear();
			return "?".to_string();
		};
		let mut len = 0;
		let ptr = PyUnicode_AsUTF8AndSize(name.ptr(), &mut len);
		if ptr.is_null() {
			PyErr_Clear();
			return "?".to_string();
		}
		String::from_utf8_lossy(std::slice::from_raw_parts(ptr.cast(), len as usize)).into_owned()
	}
}

/// The value the `Mut` `obj` holds, which a call takes `&mut`, kept for the call.
pub fn mut_value(obj: *mut PyObject, index: usize, s: &mut Scope) -> R<*mut PyObject> {
	field(obj, index, &VALUE, s)
}

/// Write `value`, what a call left in a value it took `&mut`, back into the `Mut` `obj`.
pub fn set_mut(obj: *mut PyObject, value: R<Obj>) -> R<()> {
	let value = value?;
	// SAFETY: the thread is attached, and `obj` and `value` are live.
	match unsafe { PyObject_SetAttr(obj, VALUE.get()?, value.ptr()) } {
		0 => Ok(()),
		_ => Err(Raised),
	}
}

/// The attribute `key` of `obj`, kept for the call.
pub fn attr(obj: *mut PyObject, key: &Key, s: &mut Scope) -> R<*mut PyObject> {
	// SAFETY: the thread is attached, and `obj` is live.
	let value = unsafe { Obj::new(PyObject_GetAttr(obj, key.get()?)) }?;
	Ok(s.keep(value))
}

pub fn bool_in(obj: *mut PyObject) -> R<bool> {
	// SAFETY: comparing addresses.
	unsafe {
		if obj == Py_True() {
			Ok(true)
		} else if obj == Py_False() {
			Ok(false)
		} else {
			expected_named(obj, "bool")
		}
	}
}

pub fn bool_out(value: bool) -> R<Obj> {
	// SAFETY: the thread is attached.
	unsafe { Obj::new(PyBool_FromLong(value as _)) }
}

/// An integer of Rust's type `T`, from any `int` or object with `__index__` in its range.
pub fn int_in<T: TryFrom<i128>>(obj: *mut PyObject) -> R<T> {
	// SAFETY: the thread is attached, and `obj` is live.
	let value = unsafe {
		let index = Obj::new(PyNumber_Index(obj))?;
		let mut overflow = 0;
		let v = PyLong_AsLongLongAndOverflow(index.ptr(), &mut overflow);
		match overflow {
			0 if v == -1 && !PyErr_Occurred().is_null() => return Err(Raised),
			0 => v as i128,
			// Past `i64`: the `u64`s above it, or out of every range.
			_ => {
				let v = PyLong_AsUnsignedLongLong(index.ptr());
				if v == u64::MAX && !PyErr_Occurred().is_null() {
					PyErr_Clear();
					return overflow_int::<T>();
				}
				v as i128
			}
		}
	};
	T::try_from(value).or_else(|_| overflow_int::<T>())
}

/// A `NonZero<T>`'s integer, from the runtime's `NonZero`, as `int_in`: one made bypassing
/// its constructor, which checks it, raises `ValueError` for a zero still.
pub fn nonzero_in<T: TryFrom<i128> + Default + PartialEq>(obj: *mut PyObject) -> R<T> {
	if !is(obj, T_NONZERO) {
		return expected(obj, T_NONZERO);
	}
	let value = int_in::<T>(obj)?;
	match value == T::default() {
		true => value_error("a NonZero is zero"),
		false => Ok(value),
	}
}

/// The runtime's `NonZero` of a nonzero `int` Rust returned, made by `int`'s own
/// constructor, which skips `NonZero`'s Python `__new__`, whose check a `NonZero<T>` passes.
pub fn nonzero_out(int: R<Obj>) -> R<Obj> {
	let args = tuple(vec![int])?;
	// SAFETY: the thread is attached; `int`'s `tp_new` takes a subclass and, as `int(x)`
	// does, its arguments.
	unsafe {
		let new: newfunc = std::mem::transmute(PyType_GetSlot(&raw mut PyLong_Type, Py_tp_new));
		Obj::new(new(ty(T_NONZERO).cast(), args.ptr(), null_mut()))
	}
}

fn overflow_int<T>() -> R<T> {
	let name = std::any::type_name::<T>();
	overflow(&format!("int out of range for Rust's {name}"))
}

pub fn int_out(value: i64) -> R<Obj> {
	// SAFETY: the thread is attached.
	unsafe { Obj::new(PyLong_FromLongLong(value)) }
}

pub fn uint_out(value: u64) -> R<Obj> {
	// SAFETY: the thread is attached.
	unsafe { Obj::new(PyLong_FromUnsignedLongLong(value)) }
}

/// A `u128`, from any `int` or object with `__index__` in its range.
pub fn u128_in(obj: *mut PyObject) -> R<rt::U128> {
	// SAFETY: the thread is attached, and `obj` is live.
	unsafe {
		let index = Obj::new(PyNumber_Index(obj))?;
		let shift = uint_out(64)?;
		let high = Obj::new(PyNumber_Rshift(index.ptr(), shift.ptr()))?;
		// A negative int's high half is negative, which raises here as one past `u64` does.
		let hi = PyLong_AsUnsignedLongLong(high.ptr());
		if hi == u64::MAX && !PyErr_Occurred().is_null() {
			PyErr_Clear();
			return overflow("int out of range for Rust's u128");
		}
		let lo = PyLong_AsUnsignedLongLongMask(index.ptr());
		if lo == u64::MAX && !PyErr_Occurred().is_null() {
			return Err(Raised);
		}
		Ok(rt::U128 { lo, hi })
	}
}

pub fn u128_out(value: rt::U128) -> R<Obj> {
	let lo = uint_out(value.lo)?;
	if value.hi == 0 {
		return Ok(lo);
	}
	// SAFETY: the thread is attached, and each operand is live.
	unsafe {
		let high = Obj::new(PyNumber_Lshift(uint_out(value.hi)?.ptr(), uint_out(64)?.ptr()))?;
		Obj::new(PyNumber_Or(high.ptr(), lo.ptr()))
	}
}

/// An `i128`'s two's complement bits, from any `int` or object with `__index__` in its range.
pub fn i128_in(obj: *mut PyObject) -> R<rt::U128> {
	// SAFETY: the thread is attached, and `obj` is live.
	unsafe {
		let index = Obj::new(PyNumber_Index(obj))?;
		let shift = uint_out(64)?;
		// `>>` floors, so an `i128`'s high half is an `i64`, its sign included.
		let high = Obj::new(PyNumber_Rshift(index.ptr(), shift.ptr()))?;
		let mut over = 0;
		let hi = PyLong_AsLongLongAndOverflow(high.ptr(), &mut over);
		if over != 0 {
			return overflow("int out of range for Rust's i128");
		}
		if hi == -1 && !PyErr_Occurred().is_null() {
			return Err(Raised);
		}
		// The low 64 bits of its two's complement, which a negative int has too.
		let lo = PyLong_AsUnsignedLongLongMask(index.ptr());
		if lo == u64::MAX && !PyErr_Occurred().is_null() {
			return Err(Raised);
		}
		Ok(rt::U128 { lo, hi: hi as u64 })
	}
}

/// An `i128` of the two's complement bits `value`.
pub fn i128_out(value: rt::U128) -> R<Obj> {
	match value.hi as i64 {
		0 => uint_out(value.lo),
		-1 if (value.lo as i64) < 0 => int_out(value.lo as i64),
		hi => {
			// SAFETY: the thread is attached, and each operand is live; `|` of a negative
			// int takes its two's complement, so the low bits are `lo`'s.
			unsafe {
				let high = Obj::new(PyNumber_Lshift(int_out(hi)?.ptr(), uint_out(64)?.ptr()))?;
				Obj::new(PyNumber_Or(high.ptr(), uint_out(value.lo)?.ptr()))
			}
		}
	}
}

/// A wide `NonZero`'s bits, which `bits` reads of `obj`, raising `TypeError` unless it is the
/// runtime's `NonZero` and `ValueError` if they are zero.
pub fn nonzero_wide(obj: *mut PyObject, bits: fn(*mut PyObject) -> R<rt::U128>) -> R<rt::U128> {
	if !is(obj, T_NONZERO) {
		return expected(obj, T_NONZERO);
	}
	let bits = bits(obj)?;
	match bits.lo == 0 && bits.hi == 0 {
		true => value_error("a NonZero is zero"),
		false => Ok(bits),
	}
}

/// A `[T; n]`'s items, which `list` read, raising `ValueError` unless there are `n`.
pub fn sized<T>(list: R<rt::List<T>>, n: usize) -> R<rt::List<T>> {
	let list = list?;
	match list.len == n {
		true => Ok(list),
		false => value_error(&format!("expected an array of {n} items, got {}", list.len)),
	}
}

/// `()`, which only `None` is.
pub fn unit_in(obj: *mut PyObject) -> R<()> {
	match is_none(obj) {
		true => Ok(()),
		false => expected_named(obj, "None"),
	}
}

pub fn float_in(obj: *mut PyObject) -> R<f64> {
	// SAFETY: the thread is attached, and `obj` is live.
	let value = unsafe { PyFloat_AsDouble(obj) };
	// SAFETY: as above.
	if value == -1.0 && !unsafe { PyErr_Occurred() }.is_null() {
		return Err(Raised);
	}
	Ok(value)
}

pub fn float_out(value: f64) -> R<Obj> {
	// SAFETY: the thread is attached.
	unsafe { Obj::new(PyFloat_FromDouble(value)) }
}

/// An `f32`, from a `float` that [`f32_out`] widened: a NaN narrowed by its bits, keeping
/// its sign, its quiet bit, and its payload's top 23 bits, as CPython's `struct` packs one,
/// where the hardware's narrowing would set the quiet bit.
pub fn f32_in(obj: *mut PyObject) -> R<f32> {
	let value = float_in(obj)?;
	if !value.is_nan() {
		return Ok(value as f32);
	}
	let bits = value.to_bits();
	let mut payload = (bits >> 29) as u32 & 0x7f_ffff;
	// A payload only in the low bits would narrow to infinity: quieted instead, as the
	// hardware does.
	if payload == 0 {
		payload = 1 << 22;
	}
	Ok(f32::from_bits((bits >> 32) as u32 & 1 << 31 | 0x7f80_0000 | payload))
}

/// A `float` of an `f32`: a NaN widened by its bits, its payload shifted up and its quiet
/// bit kept, as CPython's `struct` unpacks one, so [`f32_in`] narrows it back exactly.
pub fn f32_out(value: f32) -> R<Obj> {
	if !value.is_nan() {
		return float_out(value as f64);
	}
	let bits = u64::from(value.to_bits());
	float_out(f64::from_bits((bits & 1 << 31) << 32 | 0x7ff0_0000_0000_0000 | (bits & 0x7f_ffff) << 29))
}

/// A `char`, from the runtime's `Scalar`: one made bypassing its constructor, which checks
/// it, raises still for what is not one Unicode scalar value.
pub fn char_in(obj: *mut PyObject) -> R<u32> {
	// SAFETY: the thread is attached, and `obj` is live.
	unsafe {
		if !is(obj, T_SCALAR) || PyUnicode_GetLength(obj) != 1 {
			return expected(obj, T_SCALAR);
		}
		let code = PyUnicode_ReadChar(obj, 0);
		match char::from_u32(code) {
			Some(_) => Ok(code),
			None => value_error("a surrogate is no Rust char"),
		}
	}
}

pub fn char_out(code: u32) -> R<Obj> {
	// SAFETY: the thread is attached.
	let text = unsafe { Obj::new(PyUnicode_FromOrdinal(code as c_int)) }?;
	of_str(text, T_SCALAR)
}

/// `text` as the runtime's subclass of `str` registered at `index`, made by `str`'s own
/// constructor, which skips the subclass's Python `__new__`, whose check Rust's text passes.
fn of_str(text: Obj, index: usize) -> R<Obj> {
	let args = tuple(vec![Ok(text)])?;
	// SAFETY: the thread is attached; `str`'s `tp_new` takes a subclass and, as `str(text)`
	// does, its arguments.
	unsafe {
		let new: newfunc = std::mem::transmute(PyType_GetSlot(&raw mut PyUnicode_Type, Py_tp_new));
		Obj::new(new(ty(index).cast(), args.ptr(), null_mut()))
	}
}

/// A view of the runtime's `Str`'s UTF-8, which Python caches in the string, so it lives as
/// long as `obj`: the caller keeps `obj` for the call. CPython's UTF-8 of a `str` is UTF-8,
/// raising for a lone surrogate in one made bypassing `Str`'s constructor, so the glue reads
/// it as text unchecked.
pub fn str_in(obj: *mut PyObject) -> R<rt::Buf> {
	if !is(obj, T_STR) {
		return expected(obj, T_STR);
	}
	Ok(rt::Buf::text(utf8(obj)?))
}

static STATIC_VALUE: Key = Key::new(c"_value");

/// Only the explicit wrappers opt in to permanent storage.
pub fn static_str(obj: *mut PyObject, s: &mut Scope) -> R<rt::Buf> {
	if !is(obj, T_STATIC_STR) {
		return expected(obj, T_STATIC_STR);
	}
	str_in(attr(obj, &STATIC_VALUE, s)?)
}

/// Keep the snapshot in scope while Rust borrows it.
pub fn static_bytes(obj: *mut PyObject, s: &mut Scope) -> R<rt::Buf> {
	if !is(obj, T_STATIC_BYTES) {
		return expected(obj, T_STATIC_BYTES);
	}
	bytes_in(attr(obj, &STATIC_VALUE, s)?, s, false)
}

/// A view of any `str`'s UTF-8, as text an awaitable produces or raises, which Python hands
/// back rather than passing to a call: the caller keeps `obj` for the view.
pub fn text_in(obj: *mut PyObject) -> R<rt::Buf> {
	Ok(rt::Buf::text(utf8(obj)?))
}

/// A `str`'s UTF-8, of any `str`, as the runtime reads a socket address's host or an
/// exception's message: it lives as long as `obj`, which the caller keeps.
fn utf8<'a>(obj: *mut PyObject) -> R<&'a str> {
	// SAFETY: the thread is attached, and `obj` is live.
	unsafe {
		if PyUnicode_Check(obj) == 0 {
			return expected_named(obj, "str");
		}
		let mut len = 0;
		let ptr = PyUnicode_AsUTF8AndSize(obj, &mut len);
		if ptr.is_null() {
			return Err(Raised);
		}
		// SAFETY: CPython's UTF-8 of a `str`, raising above for a lone surrogate, which lives
		// as long as `obj`.
		Ok(std::str::from_utf8_unchecked(std::slice::from_raw_parts(ptr.cast::<u8>(), len as usize)))
	}
}

/// The runtime's `Str` of a buffer of UTF-8 Rust returned, freeing it.
pub fn str_out(buf: rt::Buf) -> R<Obj> {
	// SAFETY: a buffer Rust returned, freed once copied.
	let text = unsafe {
		let text = Obj::new(PyUnicode_FromStringAndSize(buf.ptr.cast(), buf.len as Py_ssize_t));
		buf.free();
		text
	}?;
	of_str(text, T_STR)
}

/// A `str` of a buffer of UTF-8 Rust returned, freeing it: text Python reads alone, as an
/// object's `__str__` and `__repr__` are.
pub fn text_out(buf: rt::Buf) -> R<Obj> {
	// SAFETY: a buffer Rust returned, freed once copied.
	unsafe {
		let str = Obj::new(PyUnicode_FromStringAndSize(buf.ptr.cast(), buf.len as Py_ssize_t));
		buf.free();
		str
	}
}

/// The bytes of `bytes`, or of a `memoryview` of Rust's, read in place, or of any other
/// object with the buffer protocol, such as a `bytearray`, copied: the call runs without
/// the GIL, so another thread could write storage that is not immutable while Rust reads
/// it. Where Rust takes the buffer, `take`, Rust's bytes cross shared and a copy crosses
/// as Rust's own, so neither is copied again.
pub fn bytes_in(obj: *mut PyObject, s: &mut Scope, take: bool) -> R<rt::Buf> {
	// SAFETY: the thread is attached, and `obj` is live.
	unsafe {
		if PyBytes_Check(obj) != 0 {
			let mut ptr: *mut c_char = null_mut();
			let mut len = 0;
			if PyBytes_AsStringAndSize(obj, &mut ptr, &mut len) != 0 {
				return Err(Raised);
			}
			// A `bytes` never changes, and the caller keeps it for the call.
			return Ok(rt::Buf {
				ptr: ptr.cast_const().cast(),
				len: len as usize,
				owner: null_mut(),
			});
		}
		// SAFETY: `Py_buffer` is plain data, which the call fills. Its format, which a
		// `memoryview` passes on, marks Rust's bytes.
		let mut view: Py_buffer = std::mem::zeroed();
		if PyObject_GetBuffer(obj, &mut view, PyBUF_FORMAT | PyBUF_ND) != 0 {
			return Err(Raised);
		}
		let ptr = view.buf.cast_const().cast::<u8>();
		let len = view.len as usize;
		let buf = match (std::ptr::eq(view.format, RUST_FORMAT.as_ptr()), take) {
			// Rust's, which never change, read in place: a second owner of them kept for
			// the call, since releasing `obj`, a view, mid-call could free them.
			(true, false) => {
				s.arrays.push(Box::new((*bytes_of(view.internal.cast())).buf.shared("python")));
				rt::Buf {
					ptr,
					len,
					owner: null_mut(),
				}
			}
			(true, true) => {
				let shared = (*bytes_of(view.internal.cast())).buf.share("python");
				s.bufs.push(shared);
				rt::Buf { ptr, len, ..shared }
			}
			(false, _) => {
				let mut copy = Vec::with_capacity(len);
				// The GIL keeps every Python writer out.
				std::ptr::copy_nonoverlapping(ptr, copy.as_mut_ptr(), len);
				copy.set_len(len);
				match take {
					true => {
						let owned = rt::Buf::vec(copy);
						s.bufs.push(owned);
						owned
					}
					false => {
						let buf = rt::Buf {
							ptr: copy.as_ptr(),
							len: copy.len(),
							owner: null_mut(),
						};
						s.arrays.push(Box::new(copy));
						buf
					}
				}
			}
		};
		PyBuffer_Release(&mut view);
		Ok(buf)
	}
}

/// The format of a view of Rust's bytes: unsigned bytes, at an address no other exporter
/// uses, which marks them, its `internal` then their owner.
static RUST_FORMAT: [c_char; 2] = [b'B' as c_char, 0];

/// Bytes Rust returned, as a read-only `memoryview` that lends them without a copy until
/// it and every view of it are released.
pub fn bytes_out(buf: rt::Buf) -> R<Obj> {
	// A view Rust lent only for a call is copied into a buffer of its own.
	let buf = match buf.owner.is_null() {
		// SAFETY: a buffer Rust lent for the call.
		true => rt::Buf::owned(bytes::Bytes::copy_from_slice(unsafe { buf.bytes("python") })),
		false => buf,
	};
	// SAFETY: the thread is attached, and the owner type's slots are this module's.
	unsafe {
		let owner = PyType_GenericAlloc(BYTES.get().expect("loaded").ptr().cast(), 0);
		let Ok(owner) = Obj::new(owner) else {
			buf.free();
			return Err(Raised);
		};
		(*bytes_of(owner.ptr())).buf = buf;
		Obj::new(PyMemoryView_FromObject(owner.ptr()))
	}
}

/// A number whose lists cross as one block: an `array.array` of the typecode `CODE`,
/// whose C type CPython's `array` checks at load is exactly as wide, and which a buffer's
/// format matches by its `KIND` of number and width.
pub trait Number: Copy + 'static {
	const CODE: &'static CStr;
	const KIND: Kind;
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Kind {
	Signed,
	Unsigned,
	Float,
}

macro_rules! number {
	($($ty:ty => $code:literal $kind:ident),*) => {
		$(impl Number for $ty {
			const CODE: &'static CStr = $code;
			const KIND: Kind = Kind::$kind;
		})*

		/// Each number's typecode and width, which the module checks as it loads.
		const NUMBERS: &[(&CStr, usize)] = &[$(($code, size_of::<$ty>())),*];
	};
}

number!(
	u8 => c"B" Unsigned, u16 => c"H" Unsigned, u32 => c"I" Unsigned, u64 => c"Q" Unsigned,
	i8 => c"b" Signed, i16 => c"h" Signed, i32 => c"i" Signed, i64 => c"q" Signed,
	f32 => c"f" Float, f64 => c"d" Float
);

/// `array.array`, and its `frombytes`.
static ARRAY: OnceLock<(Static, Static)> = OnceLock::new();

/// The kind of number a buffer's `struct` format holds, if a single native one: its byte
/// order the host's, its width the buffer's own `itemsize`.
fn kind(format: &[u8]) -> Option<Kind> {
	let native: &[u8] = match cfg!(target_endian = "little") {
		true => b"@=<",
		false => b"@=>!",
	};
	let code = match format {
		[order, code] if native.contains(order) => *code,
		[code] => *code,
		_ => return None,
	};
	match code {
		b'b' | b'h' | b'i' | b'l' | b'q' | b'n' => Some(Kind::Signed),
		b'B' | b'H' | b'I' | b'L' | b'Q' | b'N' => Some(Kind::Unsigned),
		b'f' | b'd' => Some(Kind::Float),
		_ => None,
	}
}

/// The numbers of any object with the buffer protocol whose items are exactly `T`s, one
/// dimension and C-contiguous, such as an `array.array`, a `memoryview` cast to their
/// format, or a numpy array: copied once, as the call runs without the GIL and another
/// thread could write them while Rust reads.
pub fn block_in<T: Number>(obj: *mut PyObject, s: &mut Scope) -> R<rt::List<T>> {
	// SAFETY: the thread is attached, and `obj` is live.
	unsafe {
		// SAFETY: `Py_buffer` is plain data, which the call fills.
		let mut view: Py_buffer = std::mem::zeroed();
		if PyObject_GetBuffer(obj, &mut view, PyBUF_C_CONTIGUOUS | PyBUF_FORMAT) != 0 {
			return Err(Raised);
		}
		let format: &[u8] = match view.format.is_null() {
			true => b"B",
			false => CStr::from_ptr(view.format).to_bytes(),
		};
		let exact = view.ndim == 1 && kind(format) == Some(T::KIND) && view.itemsize as usize == size_of::<T>();
		if !exact {
			let format = String::from_utf8_lossy(format).into_owned();
			let (ndim, itemsize) = (view.ndim, view.itemsize);
			PyBuffer_Release(&mut view);
			return type_error(&format!(
				"expected a buffer of '{}', got {ndim} dimensions of '{format}' {itemsize} bytes wide",
				T::CODE.to_string_lossy()
			));
		}
		let len = view.len as usize / size_of::<T>();
		let mut items = Vec::<T>::with_capacity(len);
		// A byte copy, as the buffer need not be aligned for `T`; the GIL keeps every Python
		// writer out.
		std::ptr::copy_nonoverlapping::<u8>(
			view.buf.cast_const().cast(),
			items.as_mut_ptr().cast(),
			len * size_of::<T>(),
		);
		items.set_len(len);
		PyBuffer_Release(&mut view);
		let items = Box::new(items);
		let list = rt::List {
			ptr: items.as_ptr(),
			len: items.len(),
			owner: null_mut(),
		};
		s.arrays.push(items);
		Ok(list)
	}
}

/// Numbers Rust returned, as an `array.array` of their typecode, filled in one copy.
pub fn block_out<T: Number>(list: rt::List<T>) -> R<Obj> {
	let out = (|| {
		let (array, frombytes) = ARRAY.get().expect("loaded");
		// SAFETY: the thread is attached.
		let code = unsafe { Obj::new(PyUnicode_FromString(T::CODE.as_ptr())) };
		let out = call_py(array.ptr(), vec![code])?;
		if list.len > 0 {
			// SAFETY: an array Rust returned, live until it is freed below.
			let view = unsafe {
				Obj::new(PyMemoryView_FromMemory(
					list.ptr.cast_mut().cast(),
					(list.len * size_of::<T>()) as Py_ssize_t,
					PyBUF_READ,
				))
			};
			// SAFETY: the thread is attached, and `out` is live.
			call_py(frombytes.ptr(), vec![Ok(unsafe { Obj::borrowed(out.ptr()) }), view])?;
		}
		Ok(out)
	})();
	// SAFETY: an array Rust returned, of numbers, which hold nothing.
	unsafe { list.free("python", |_| {}) };
	out
}

/// Note `array.array`, failing unless each number's typecode is exactly as wide.
unsafe fn arrays() -> R<()> {
	// SAFETY: the thread is attached.
	unsafe {
		let module = Obj::new(PyImport_ImportModule(c"array".as_ptr()))?;
		let array = Obj::new(PyObject_GetAttrString(module.ptr(), c"array".as_ptr()))?;
		let frombytes = Obj::new(PyObject_GetAttrString(array.ptr(), c"frombytes".as_ptr()))?;
		for &(code, size) in NUMBERS {
			let empty = call_py(array.ptr(), vec![Obj::new(PyUnicode_FromString(code.as_ptr()))])?;
			let width = Obj::new(PyObject_GetAttrString(empty.ptr(), c"itemsize".as_ptr()))?;
			let width = PyLong_AsSsize_t(width.ptr());
			if width != size as Py_ssize_t {
				return raise(
					PyExc_ImportError,
					&format!(
						"array typecode '{}' is {width} bytes wide here, not {size}",
						code.to_string_lossy()
					),
				);
			}
		}
		let _ = ARRAY.set((Static(array), Static(frombytes)));
	}
	Ok(())
}

/// A `[u8; N]`, from `bytes` of exactly `N`, as its class holds them.
pub fn array_in<const N: usize>(obj: *mut PyObject) -> R<[u8; N]> {
	// SAFETY: the thread is attached, and `obj` is live.
	unsafe {
		if PyBytes_Check(obj) == 0 {
			return expected_named(obj, "bytes");
		}
		let mut ptr: *mut c_char = null_mut();
		let mut len = 0;
		if PyBytes_AsStringAndSize(obj, &mut ptr, &mut len) != 0 {
			return Err(Raised);
		}
		match <[u8; N]>::try_from(std::slice::from_raw_parts(ptr.cast_const().cast::<u8>(), len as usize)) {
			Ok(items) => Ok(items),
			Err(_) => value_error(&format!("{len} bytes, not {N}")),
		}
	}
}

/// A `[u8; N]` as its class, `bytes` of exactly `N`, registered at `index`.
pub fn array_out(items: &[u8], index: usize) -> R<Obj> {
	// SAFETY: the thread is attached.
	let bytes = unsafe { Obj::new(PyBytes_FromStringAndSize(items.as_ptr().cast(), items.len() as Py_ssize_t)) };
	call_py(ty(index), vec![bytes])
}

/// A `Value`'s data, before its bytes.
#[repr(C)]
struct ValueHead {
	/// The weak references to it, which `weakref` keeps.
	weaklist: *mut PyObject,
	/// The class registered at this index made it: Python can reassign `__class__`, to
	/// any class of `Value`'s layout, whose bytes may be fewer or another type's.
	index: usize,
}

/// The `Copy` value a `Value` of the class registered at `index` holds, which only Rust
/// made: Python makes none, as `Value` disallows it.
pub fn value_in<T: Copy>(obj: *mut PyObject, index: usize) -> R<T> {
	if !is(obj, index) {
		return expected(obj, index);
	}
	// SAFETY: the thread is attached, and `obj` a `Value`; once its index matches, one
	// `value_out` made of a `T`, which its class always holds; `T` is a struct of
	// `MaybeUninit` units.
	unsafe {
		if (*value_head(obj)).index != index {
			return expected(obj, index);
		}
		Ok(value_bytes(obj).cast::<T>().read_unaligned())
	}
}

/// A new `Value` of the class registered at `index`, holding `value` in place.
pub fn value_out<T: Copy>(index: usize, value: T) -> R<Obj> {
	let class = ty(index);
	// SAFETY: the thread is attached, `class` subclasses `Value`, whose items are its bytes, and
	// the object is `size_of::<T>()` of them past its header.
	unsafe {
		let alloc: allocfunc = std::mem::transmute(PyType_GetSlot(class.cast(), Py_tp_alloc));
		let obj = Obj::new(alloc(class.cast(), size_of::<T>() as Py_ssize_t))?;
		(*value_head(obj.ptr())).weaklist = null_mut();
		(*value_head(obj.ptr())).index = index;
		value_bytes(obj.ptr()).cast::<T>().write_unaligned(value);
		Ok(obj)
	}
}

/// The data of `obj`, a `Value`.
///
/// # Safety
/// `obj` is a live `Value`.
unsafe fn value_head(obj: *mut PyObject) -> *mut ValueHead {
	// SAFETY: the caller's contract.
	unsafe { obj.byte_add(VALUE_DATA).cast() }
}

/// The bytes of `obj`, a `Value`, which end it, past its data, as its class keeps no fields
/// of its own.
///
/// # Safety
/// `obj` is a live `Value`.
unsafe fn value_bytes(obj: *mut PyObject) -> *mut u8 {
	// SAFETY: the caller's contract.
	unsafe { value_head(obj).add(1).cast() }
}

/// Bytes Rust lends a callback for its call, copied into `bytes`.
pub fn lent_bytes(buf: rt::Buf) -> R<Obj> {
	// SAFETY: the thread is attached, and a buffer Rust lent for the call.
	unsafe {
		let bytes = buf.bytes("python");
		Obj::new(PyBytes_FromStringAndSize(bytes.as_ptr().cast(), bytes.len() as Py_ssize_t))
	}
}

/// A path's bytes, from a `str`, `bytes`, or `os.PathLike`, as `os.fsencode` encodes it,
/// so a name a Unix path holds that is not UTF-8 crosses as it came, and so does a NUL,
/// which a Rust path holds and `PyUnicode_FSConverter` refuses.
pub fn path_in(obj: *mut PyObject, s: &mut Scope) -> R<rt::Buf> {
	// SAFETY: the thread is attached, and `obj` is live; each call returns a new reference.
	unsafe {
		let path = s.keep(Obj::new(PyOS_FSPath(obj))?);
		let encoded = match PyBytes_Check(path) != 0 {
			true => path,
			false => s.keep(Obj::new(PyUnicode_EncodeFSDefault(path))?),
		};
		let mut ptr: *mut c_char = null_mut();
		let mut len = 0;
		if PyBytes_AsStringAndSize(encoded, &mut ptr, &mut len) != 0 {
			return Err(Raised);
		}
		// Windows' file system encoding passes a surrogate through, but a lead and a trail
		// written apart are no path, which WTF-8 writes as the scalar they make.
		#[cfg(windows)]
		{
			let bytes = std::slice::from_raw_parts(ptr.cast::<u8>(), len as usize);
			if std::str::from_utf8(bytes).is_err() && rt::wtf8(bytes).is_none() {
				return value_error("a str with a surrogate pair apart is no Windows path");
			}
		}
		Ok(rt::Buf {
			ptr: ptr.cast_const().cast(),
			len: len as usize,
			owner: null_mut(),
		})
	}
}

/// A path Rust returned, as a `str` `os.fsdecode` decodes, freeing it.
pub fn path_out(buf: rt::Buf) -> R<Obj> {
	// SAFETY: a buffer Rust returned, freed once decoded.
	unsafe {
		let path = Obj::new(PyUnicode_DecodeFSDefaultAndSize(buf.ptr.cast(), buf.len as Py_ssize_t));
		buf.free();
		path
	}
}

/// A `Duration`, from the runtime's `Duration`: seconds a `u64` holds, and nanoseconds below
/// a billion, else `OverflowError` or `ValueError`.
pub fn duration_in(obj: *mut PyObject) -> R<rt::Duration> {
	if !is(obj, T_DURATION) {
		return expected(obj, T_DURATION);
	}
	// SAFETY: the thread is attached, and `obj` a `Duration`, a tuple of its two fields.
	let (secs, nanos) = unsafe { (PyTuple_GetItem(obj, 0), PyTuple_GetItem(obj, 1)) };
	let duration = rt::Duration {
		secs: int_in(secs)?,
		nanos: int_in(nanos)?,
	};
	match duration.nanos < 1_000_000_000 {
		true => Ok(duration),
		false => value_error("a Duration's nanos are below a billion"),
	}
}

/// The runtime's `Duration`, made by `tuple`'s own constructor, which (unlike a bare
/// allocation) marks the hash CPython 3.14+ caches as not yet computed, and skips the
/// `NamedTuple`'s Python `__new__`.
pub fn duration_out(duration: rt::Duration) -> R<Obj> {
	let items = tuple(vec![uint_out(duration.secs), uint_out(duration.nanos.into())]);
	let args = tuple(vec![items])?;
	// SAFETY: the thread is attached; `tuple`'s `tp_new` takes a subclass and, as `tuple(items)`
	// does, its arguments.
	unsafe {
		let new: newfunc = std::mem::transmute(PyType_GetSlot(&raw mut PyTuple_Type, Py_tp_new));
		Obj::new(new(ty(T_DURATION).cast(), args.ptr(), null_mut()))
	}
}

/// Which addresses a socket address type holds.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Family {
	Any,
	V4,
	V6,
}

/// A socket address, from a tuple as Python's `socket` module writes one: `(host, port)`,
/// or for IPv6, `(host, port, flowinfo, scope_id)`, its host a numeric address.
pub fn addr_in(obj: *mut PyObject) -> R<rt::SocketAddr> {
	socket_in(obj, Family::Any).map(rt::SocketAddr::lower)
}

/// An IPv4 socket address, as [`addr_in`] takes one.
pub fn addr_v4_in(obj: *mut PyObject) -> R<rt::SocketAddrV4> {
	match socket_in(obj, Family::V4)? {
		std::net::SocketAddr::V4(addr) => Ok(rt::SocketAddrV4::lower(addr)),
		std::net::SocketAddr::V6(_) => unreachable!("checked IPv4"),
	}
}

/// An IPv6 socket address, as [`addr_in`] takes one.
pub fn addr_v6_in(obj: *mut PyObject) -> R<rt::SocketAddrV6> {
	match socket_in(obj, Family::V6)? {
		std::net::SocketAddr::V6(addr) => Ok(rt::SocketAddrV6::lower(addr)),
		std::net::SocketAddr::V4(_) => unreachable!("checked IPv6"),
	}
}

/// A socket address of `family`, as [`addr_in`] takes one.
fn socket_in(obj: *mut PyObject, family: Family) -> R<std::net::SocketAddr> {
	// SAFETY: the thread is attached, and `obj` is live.
	let len = unsafe {
		if PyTuple_Check(obj) == 0 {
			return expected_named(obj, "a (host, port) tuple");
		}
		PyTuple_Size(obj)
	};
	if len != 2 && len != 4 {
		return value_error("a socket address is (host, port) or (host, port, flowinfo, scope_id)");
	}
	// SAFETY: in range.
	let item = |n| unsafe { PyTuple_GetItem(obj, n) };
	let host = utf8(item(0))?;
	let Ok(ip) = host.parse::<std::net::IpAddr>() else {
		return value_error(&format!("{host:?} is no numeric IP address"));
	};
	let port: u16 = int_in(item(1))?;
	let (flowinfo, scope_id) = match len {
		4 => (int_in::<u32>(item(2))?, int_in::<u32>(item(3))?),
		_ => (0, 0),
	};
	let addr = match ip {
		std::net::IpAddr::V4(_) if len == 4 => return value_error("an IPv4 address takes no flowinfo or scope_id"),
		std::net::IpAddr::V4(ip) => std::net::SocketAddr::from((ip, port)),
		std::net::IpAddr::V6(ip) => std::net::SocketAddrV6::new(ip, port, flowinfo, scope_id).into(),
	};
	match (family, addr) {
		(Family::V4, std::net::SocketAddr::V6(_)) => value_error("an IPv6 address has no Rust SocketAddrV4"),
		(Family::V6, std::net::SocketAddr::V4(_)) => value_error("an IPv4 address has no Rust SocketAddrV6"),
		_ => Ok(addr),
	}
}

pub fn addr_v4_out(addr: rt::SocketAddrV4) -> R<Obj> {
	socket_out(addr.lift().into())
}

pub fn addr_v6_out(addr: rt::SocketAddrV6) -> R<Obj> {
	socket_out(addr.lift().into())
}

pub fn addr_out(addr: rt::SocketAddr) -> R<Obj> {
	// SAFETY: Rust handed it over, as `lower` writes it, with the member its `v6` names.
	socket_out(unsafe { addr.lift() })
}

/// A socket address as Python's `socket` module writes one.
fn socket_out(addr: std::net::SocketAddr) -> R<Obj> {
	let text = |ip: &dyn std::fmt::Display| {
		let text = ip.to_string();
		// SAFETY: the thread is attached.
		unsafe { Obj::new(PyUnicode_FromStringAndSize(text.as_ptr().cast(), text.len() as Py_ssize_t)) }
	};
	match addr {
		std::net::SocketAddr::V4(v4) => tuple(vec![text(v4.ip()), uint_out(v4.port().into())]),
		std::net::SocketAddr::V6(v6) => tuple(vec![
			text(v6.ip()),
			uint_out(v6.port().into()),
			uint_out(v6.flowinfo().into()),
			uint_out(v6.scope_id().into()),
		]),
	}
}

static PACKED: Key = Key::new(c"packed");
static SCOPE_ID: Key = Key::new(c"scope_id");

/// An IP address, from an `ipaddress.IPv4Address` or an `IPv6Address` without a scope,
/// which Rust's `IpAddr` has no room for.
pub fn ip_in(obj: *mut PyObject) -> R<rt::IpAddr> {
	address_in(obj, Family::Any).map(rt::IpAddr::lower)
}

/// An IPv4 address, from an `ipaddress.IPv4Address`.
pub fn ipv4_in(obj: *mut PyObject) -> R<rt::Ipv4Addr> {
	match address_in(obj, Family::V4)? {
		std::net::IpAddr::V4(ip) => Ok(rt::Ipv4Addr::lower(ip)),
		std::net::IpAddr::V6(_) => unreachable!("checked IPv4"),
	}
}

/// An IPv6 address, from an `ipaddress.IPv6Address` without a scope.
pub fn ipv6_in(obj: *mut PyObject) -> R<rt::Ipv6Addr> {
	match address_in(obj, Family::V6)? {
		std::net::IpAddr::V6(ip) => Ok(rt::Ipv6Addr::lower(ip)),
		std::net::IpAddr::V4(_) => unreachable!("checked IPv6"),
	}
}

/// An IP address of `family`, as [`ip_in`] takes one.
fn address_in(obj: *mut PyObject, family: Family) -> R<std::net::IpAddr> {
	let v6 = match (is(obj, T_IPV4), is(obj, T_IPV6)) {
		(true, _) if family == Family::V6 => return value_error("an IPv4 address has no Rust Ipv6Addr"),
		(_, true) if family == Family::V4 => return value_error("an IPv6 address has no Rust Ipv4Addr"),
		(true, _) => false,
		(_, true) => true,
		_ if family == Family::V4 => return expected(obj, T_IPV4),
		_ if family == Family::V6 => return expected(obj, T_IPV6),
		_ => return expected_named(obj, "an IPv4Address or IPv6Address"),
	};
	let mut s = Scope::default();
	if v6 && !is_none(attr(obj, &SCOPE_ID, &mut s)?) {
		return value_error("an IPv6 address with a scope has no Rust IpAddr");
	}
	let packed = attr(obj, &PACKED, &mut s)?;
	Ok(match v6 {
		true => std::net::Ipv6Addr::from(array_in::<16>(packed)?).into(),
		false => std::net::Ipv4Addr::from(array_in::<4>(packed)?).into(),
	})
}

pub fn ip_out(ip: rt::IpAddr) -> R<Obj> {
	// SAFETY: Rust handed it over, as `lower` writes it, with the member its `v6` names.
	address_out(unsafe { ip.lift() })
}

pub fn ipv4_out(ip: rt::Ipv4Addr) -> R<Obj> {
	address_out(ip.lift().into())
}

pub fn ipv6_out(ip: rt::Ipv6Addr) -> R<Obj> {
	address_out(ip.lift().into())
}

/// An `ipaddress.IPv4Address` or `IPv6Address`.
fn address_out(ip: std::net::IpAddr) -> R<Obj> {
	let (class, packed) = match ip {
		std::net::IpAddr::V4(v4) => (T_IPV4, v4.octets().to_vec()),
		std::net::IpAddr::V6(v6) => (T_IPV6, v6.octets().to_vec()),
	};
	// SAFETY: the thread is attached.
	let packed = unsafe { Obj::new(PyBytes_FromStringAndSize(packed.as_ptr().cast(), packed.len() as Py_ssize_t)) };
	call_py(ty(class), vec![packed])
}

static START: Key = Key::new(c"start");
static STOP: Key = Key::new(c"stop");
static STEP: Key = Key::new(c"step");

/// A `Range`, from a `range` of step 1.
pub fn range_in<T: TryFrom<i128>>(obj: *mut PyObject) -> R<rt::Range<T>> {
	// SAFETY: the thread is attached, and `obj` is live.
	if unsafe { PyObject_TypeCheck(obj, &raw mut PyRange_Type) } == 0 {
		return expected_named(obj, "range");
	}
	let mut s = Scope::default();
	if int_in::<i64>(attr(obj, &STEP, &mut s)?)? != 1 {
		return value_error("a range of a step other than 1 has no Rust Range");
	}
	Ok(rt::Range {
		start: int_in(attr(obj, &START, &mut s)?)?,
		end: int_in(attr(obj, &STOP, &mut s)?)?,
	})
}

pub fn range_out(start: R<Obj>, end: R<Obj>) -> R<Obj> {
	let args = tuple(vec![start, end])?;
	// SAFETY: the thread is attached.
	unsafe { Obj::new(PyObject_CallObject((&raw mut PyRange_Type).cast(), args.ptr())) }
}

/// A tuple of `items`, each made before any error is returned, so each frees what Rust
/// handed over.
pub fn tuple(items: Vec<R<Obj>>) -> R<Obj> {
	// SAFETY: the thread is attached.
	unsafe {
		let tuple = Obj::new(PyTuple_New(items.len() as Py_ssize_t));
		let mut raised = false;
		for (n, item) in items.into_iter().enumerate() {
			match (&tuple, item) {
				(Ok(tuple), Ok(item)) => {
					PyTuple_SetItem(tuple.ptr(), n as Py_ssize_t, item.into_ptr());
				}
				(_, Err(Raised)) => raised = true,
				(Err(Raised), Ok(_)) => {}
			}
		}
		match raised {
			true => Err(Raised),
			false => tuple,
		}
	}
}

/// The item `n` of a tuple of `len`, or a `TypeError`.
pub fn tuple_item(obj: *mut PyObject, n: usize, len: usize) -> R<*mut PyObject> {
	// SAFETY: the thread is attached, and `obj` is live.
	unsafe {
		if PyTuple_Check(obj) == 0 || PyTuple_Size(obj) != len as Py_ssize_t {
			return expected_named(obj, &format!("a tuple of {len}"));
		}
		Ok(PyTuple_GetItem(obj, n as Py_ssize_t))
	}
}

/// A `Vec` of the items any iterable yields, each read by `each`, held for the call.
pub fn list_in<T: Copy + 'static>(
	obj: *mut PyObject,
	s: &mut Scope,
	mut each: impl FnMut(*mut PyObject, &mut Scope) -> R<T>,
) -> R<rt::List<T>> {
	// SAFETY: the thread is attached, and `obj` is live.
	unsafe {
		// A str iterates its characters, which no Rust list of strings means.
		if PyUnicode_Check(obj) != 0 {
			return expected_named(obj, "a list");
		}
		let iter = Obj::new(PyObject_GetIter(obj))?;
		let mut items = Vec::new();
		loop {
			let item = PyIter_Next(iter.ptr());
			if item.is_null() {
				if !PyErr_Occurred().is_null() {
					return Err(Raised);
				}
				break;
			}
			let item = s.keep(Obj::new(item)?);
			items.push(each(item, s)?);
		}
		let items = Box::new(items);
		let list = rt::List {
			ptr: items.as_ptr(),
			len: items.len(),
			owner: null_mut(),
		};
		s.arrays.push(items);
		Ok(list)
	}
}

/// A `list` of the elements of an array Rust returned, each made by `each`, which frees
/// what it holds, before the array is freed.
pub fn list_out<T: Copy + 'static>(list: rt::List<T>, mut each: impl FnMut(T) -> R<Obj>) -> R<Obj> {
	// SAFETY: an array Rust returned, whose elements `each` takes.
	let items: Vec<R<Obj>> = unsafe { list.items("python") }.iter().map(|&item| each(item)).collect();
	// SAFETY: as above, with its elements taken.
	unsafe { rt::List { len: 0, ..list }.free("python", |_| {}) };
	// SAFETY: the thread is attached.
	unsafe {
		let out = Obj::new(PyList_New(items.len() as Py_ssize_t));
		let mut raised = false;
		for (n, item) in items.into_iter().enumerate() {
			match (&out, item) {
				(Ok(out), Ok(item)) => {
					PyList_SetItem(out.ptr(), n as Py_ssize_t, item.into_ptr());
				}
				(_, Err(Raised)) => raised = true,
				(Err(Raised), Ok(_)) => {}
			}
		}
		match raised {
			true => Err(Raised),
			false => out,
		}
	}
}

/// The `(key, value)` pairs of any mapping, each read by `each` as a tuple of two, held for
/// the call: a native `HashMap`, whose keys the mapping holds apart as Rust's `Eq` does.
pub fn map_in<T: Copy + 'static>(
	obj: *mut PyObject,
	s: &mut Scope,
	each: impl FnMut(*mut PyObject, &mut Scope) -> R<T>,
) -> R<rt::List<T>> {
	// SAFETY: the thread is attached, and `obj` is live.
	unsafe {
		// A list of pairs has no `items`, which `PyMapping_Items` would raise as an
		// `AttributeError`, no `TypeError`.
		if PyDict_Check(obj) == 0 && PyObject_HasAttrString(obj, c"items".as_ptr()) == 0 {
			return expected_named(obj, "a mapping");
		}
		let items = s.keep(Obj::new(PyMapping_Items(obj))?);
		list_in(items, s, each)
	}
}

/// A `dict` of the pairs of an array Rust returned, each made a tuple of two by `each`, as
/// `list_out` makes them.
pub fn dict_out<T: Copy + 'static>(list: rt::List<T>, each: impl FnMut(T) -> R<Obj>) -> R<Obj> {
	let pairs = list_out(list, each)?;
	// SAFETY: the thread is attached, and `pairs` a list of tuples of two.
	unsafe {
		let dict = Obj::new(PyDict_New())?;
		match PyDict_MergeFromSeq2(dict.ptr(), pairs.ptr(), 1) {
			0 => Ok(dict),
			_ => Err(Raised),
		}
	}
}

/// A `set` of the items of an array Rust returned, each made by `each`, as `list_out` makes
/// them.
pub fn set_out<T: Copy + 'static>(list: rt::List<T>, each: impl FnMut(T) -> R<Obj>) -> R<Obj> {
	let items = list_out(list, each)?;
	// SAFETY: the thread is attached, and `items` a list.
	unsafe { Obj::new(PySet_New(items.ptr())) }
}

/// An instance of the class registered at `index` with `fields` set, each made before
/// any error is returned, so each frees what Rust handed over. Made as `object.__new__`
/// makes one and set as `object.__setattr__` sets, so no `__init__` runs.
pub fn record(index: usize, fields: Vec<(&Key, R<Obj>)>) -> R<Obj> {
	let class = ty(index);
	// SAFETY: the thread is attached, and `class` a class of the generated Python.
	unsafe {
		let alloc: allocfunc = std::mem::transmute(PyType_GetSlot(class.cast(), Py_tp_alloc));
		let obj = Obj::new(alloc(class.cast(), 0));
		let mut raised = false;
		for (key, value) in fields {
			match (&obj, value, key.get()) {
				(Ok(obj), Ok(value), Ok(key)) => {
					raised |= PyObject_GenericSetAttr(obj.ptr(), key, value.ptr()) != 0;
				}
				_ => raised = true,
			}
		}
		match raised {
			true => Err(Raised),
			false => obj,
		}
	}
}

/// The field `key` of a record or variant, after checking `obj` is of the class
/// registered at `index`.
pub fn field(obj: *mut PyObject, index: usize, key: &Key, s: &mut Scope) -> R<*mut PyObject> {
	match is(obj, index) {
		true => attr(obj, key, s),
		false => expected(obj, index),
	}
}

/// Check `obj` is of the class registered at `index`.
pub fn check(obj: *mut PyObject, index: usize) -> R<()> {
	match is(obj, index) {
		true => Ok(()),
		false => expected(obj, index),
	}
}

static VALUE: Key = Key::new(c"value");

/// The members of the plain enum registered at `index`, with their discriminants: read
/// once, though threads that race may each read them.
fn members(index: usize) -> R<&'static [(i64, Obj)]> {
	// One registry for both the class and its cell, as another load may replace it.
	let registry = registry();
	let cell = &registry.members[index];
	if cell.get().is_none() {
		let mut members = Vec::new();
		// SAFETY: the thread is attached, and an `Enum` class iterates its members.
		unsafe {
			let iter = Obj::new(PyObject_GetIter(registry.types[index].ptr()))?;
			loop {
				let member = PyIter_Next(iter.ptr());
				if member.is_null() {
					if !PyErr_Occurred().is_null() {
						return Err(Raised);
					}
					break;
				}
				let member = Obj::new(member)?;
				let value = Obj::new(PyObject_GetAttr(member.ptr(), VALUE.get()?))?;
				members.push((int_in::<i64>(value.ptr())?, member));
			}
		}
		let _ = cell.set(members);
	}
	Ok(cell.get().expect("set above"))
}

/// The member of the plain enum registered at `index` whose discriminant is `value`.
pub fn member(index: usize, value: i64) -> R<Obj> {
	match members(index)?.iter().find(|(v, _)| *v == value) {
		// SAFETY: a live member.
		Some((_, member)) => Ok(unsafe { Obj::borrowed(member.ptr()) }),
		None => rt::fail("python", "an enum's discriminant is invalid"),
	}
}

/// The discriminant of `obj`, a member of the plain enum registered at `index`.
pub fn member_in(obj: *mut PyObject, index: usize) -> R<i32> {
	match members(index)?.iter().find(|(_, m)| m.ptr() == obj) {
		Some((value, _)) => Ok(*value as i32),
		None => expected(obj, index),
	}
}

/// Raise the exception class registered at `index`, holding `error`: the subclass of its
/// variant, for an enum's, which the class makes.
pub fn raise_error<T>(index: usize, error: R<Obj>) -> R<T> {
	let args = tuple(vec![error])?;
	// SAFETY: the thread is attached, and the class an exception's.
	unsafe {
		let exc = Obj::new(PyObject_CallObject(ty(index), args.ptr()))?;
		PyErr_SetObject(Py_TYPE(exc.ptr()).cast(), exc.ptr());
	}
	Err(Raised)
}

/// Call `callable` with `args`, each made before any error is returned.
pub fn call_py(callable: *mut PyObject, args: Vec<R<Obj>>) -> R<Obj> {
	let args = tuple(args)?;
	// SAFETY: the thread is attached, and `callable` is live.
	unsafe { Obj::new(PyObject_CallObject(callable, args.ptr())) }
}

/// Call the method `key` of `obj` with `args`.
pub fn call_method(obj: *mut PyObject, key: &Key, args: Vec<R<Obj>>) -> R<Obj> {
	// SAFETY: the thread is attached, and `obj` is live.
	let method = unsafe { Obj::new(PyObject_GetAttr(obj, key.get()?)) }?;
	call_py(method.ptr(), args)
}

/// A Python implementation of a trait, an instance of the abstract class registered at
/// `index`, given to Rust: a reference Rust drops through [`free_callback`], or the scope
/// drops if the call never happens.
pub fn callback(obj: *mut PyObject, index: usize, s: &mut Scope) -> R<*mut c_void> {
	check(obj, index)?;
	// SAFETY: the thread is attached, and `obj` is live.
	let given = unsafe { Obj::borrowed(obj) };
	let ptr = given.ptr();
	s.given.push(given);
	Ok(ptr.cast())
}

/// A callable Rust calls only during the call, as a closure's data: the caller's reference
/// outlives it.
pub fn closure(obj: *mut PyObject) -> R<*mut c_void> {
	// SAFETY: the thread is attached, and `obj` is live.
	match unsafe { PyCallable_Check(obj) } {
		0 => expected_named(obj, "a callable"),
		_ => Ok(obj.cast()),
	}
}

/// A callable Rust keeps past the call, as a kept closure's data: a reference Rust drops
/// through [`free_closure`], or the scope drops if the call never happens.
pub fn kept(obj: *mut PyObject, s: &mut Scope) -> R<*mut c_void> {
	closure(obj)?;
	// SAFETY: the thread is attached, and `obj` is live.
	let given = unsafe { Obj::borrowed(obj) };
	let ptr = given.ptr();
	s.given.push(given);
	Ok(ptr.cast())
}

/// Let go of a callable [`kept`] gave Rust, from any thread.
///
/// # Safety
/// `data` is a reference [`kept`] gave Rust, freed once.
pub unsafe extern "C" fn free_closure(data: *mut c_void) {
	upcall("free", || {
		// SAFETY: the reference Rust held.
		drop(unsafe { Obj::new(data.cast()) }?);
		Ok(())
	})
}

/// A copy of any `str`'s UTF-8 that Rust owns, as `<prefix>_buf_copy` makes one: text a
/// closure returns, or an exception's message. Python hands it back rather than passing it
/// to a call, so a plain `str` does, its UTF-8 checked as CPython encodes it.
pub fn text_given(obj: *mut PyObject) -> R<rt::Buf> {
	Ok(rt::Buf::vec(utf8(obj)?.as_bytes().to_vec()))
}

static ERROR: Key = Key::new(c"error");

/// The message of the exception raised, if it is an instance of `class`, which it clears,
/// read by `message`: a copy Rust owns, as a closure or reader fails with one. An exception
/// of any other class stays raised.
fn caught(class: *mut PyObject, message: impl FnOnce(*mut PyObject) -> R<Obj>) -> R<rt::Buf> {
	// SAFETY: the thread is attached, and an exception is set.
	unsafe {
		if PyErr_ExceptionMatches(class) == 0 {
			return Err(Raised);
		}
		let (mut kind, mut value, mut trace) = (null_mut(), null_mut(), null_mut());
		PyErr_Fetch(&mut kind, &mut value, &mut trace);
		PyErr_NormalizeException(&mut kind, &mut value, &mut trace);
		let _ = (Obj::new(kind), Obj::new(trace));
		let value = Obj::new(value)?;
		let message = message(value.ptr())?;
		text_given(message.ptr())
	}
}

/// The error a closure failed with, an instance of the exception class registered at
/// `index`, which a Rust `String` error raises: its `error`.
pub fn closure_error(index: usize) -> R<rt::Buf> {
	caught(ty(index), |exc| {
		// SAFETY: the thread is attached, and `exc` is live.
		unsafe { Obj::new(PyObject_GetAttr(exc, ERROR.get()?)) }
	})
}

static READINTO: Key = Key::new(c"readinto");
static SEEK: Key = Key::new(c"seek");
static RELEASE: Key = Key::new(c"release");

/// A Python reader, lent to Rust for the call as its data: anything with `readinto` and
/// `seek`, as a binary file has, which the caller's reference outlives.
pub fn reader_in(obj: *mut PyObject) -> R<rt::ForeignReader> {
	// SAFETY: the thread is attached, and `obj` is live.
	let readable = unsafe { PyObject_HasAttr(obj, READINTO.get()?) == 1 && PyObject_HasAttr(obj, SEEK.get()?) == 1 };
	match readable {
		true => Ok(rt::ForeignReader {
			read: Some(reader_read),
			seek: Some(reader_seek),
			data: obj.cast(),
		}),
		false => expected_named(obj, "a reader with readinto and seek"),
	}
}

/// The `read` of a reader [`reader_in`] lent: `readinto` of a `memoryview` of Rust's
/// buffer, which a [`Lent`] exports for the read alone. A view of it kept past the read,
/// such as a slice, would write Rust's buffer once it is gone, so it aborts. An `OSError`
/// fails the read with its message.
unsafe extern "C" fn reader_read(data: *mut c_void, buf: *mut u8, len: usize, n: *mut usize, err: *mut rt::Buf) -> bool {
	upcall("read", || {
		let lent = lend(buf, len)?;
		// SAFETY: the thread is attached, and `lent` is live.
		let view = unsafe { Obj::new(PyMemoryView_FromObject(lent.ptr())) }?;
		// SAFETY: as above, for `view`.
		let read = match call_method(data.cast(), &READINTO, vec![Ok(unsafe { Obj::borrowed(view.ptr()) })]) {
			Ok(read) => Ok(read),
			// SAFETY: the thread is attached.
			Err(Raised) => Err(caught(unsafe { PyExc_OSError }, str_of)?),
		};
		let released = call_method(view.ptr(), &RELEASE, Vec::new());
		drop(view);
		// SAFETY: a live `Lent`, which exports nothing more once closed.
		let kept = unsafe { (*lent_of(lent.ptr())).exports.close() };
		if released.is_err() || kept {
			if released.is_err() {
				// SAFETY: the thread is attached, and an exception is set.
				unsafe { PyErr_Print() };
			}
			rt::fail("read", "a reader kept a view of its buffer past the read");
		}
		let read = match read {
			Ok(read) => read,
			Err(message) => {
				// SAFETY: Rust's out pointer, which it reads only on failure.
				unsafe { err.write(message) };
				return Ok(false);
			}
		};
		if is_none(read.ptr()) {
			// SAFETY: as above.
			unsafe { err.write(rt::Buf::string("a reader has no bytes ready".to_string())) };
			return Ok(false);
		}
		// SAFETY: Rust's out pointer.
		unsafe { n.write(int_in::<usize>(read.ptr())?) };
		Ok(true)
	})
}

/// The `seek` of a reader [`reader_in`] lent: `seek(offset, whence)`, whose `whence` is
/// Python's `os.SEEK_SET`, `SEEK_CUR`, or `SEEK_END` as it is C's. An `OSError` fails the
/// seek with its message.
unsafe extern "C" fn reader_seek(data: *mut c_void, whence: c_int, offset: i64, position: *mut u64, err: *mut rt::Buf) -> bool {
	upcall("seek", || {
		// From the start, the offset's bits are unsigned, as Python's int takes them.
		let offset = match whence {
			0 => uint_out(offset.cast_unsigned()),
			_ => int_out(offset),
		};
		let args = vec![offset, int_out(i64::from(whence))];
		match call_method(data.cast(), &SEEK, args) {
			Ok(at) => {
				// SAFETY: Rust's out pointer.
				unsafe { position.write(int_in::<u64>(at.ptr())?) };
				Ok(true)
			}
			Err(Raised) => {
				// SAFETY: the thread is attached.
				let message = caught(unsafe { PyExc_OSError }, str_of)?;
				// SAFETY: Rust's out pointer, which it reads only on failure.
				unsafe { err.write(message) };
				Ok(false)
			}
		}
	})
}

/// `str(obj)`.
fn str_of(obj: *mut PyObject) -> R<Obj> {
	// SAFETY: the thread is attached, and `obj` is live.
	unsafe { Obj::new(PyObject_Str(obj)) }
}

static CLOSE: Key = Key::new(c"close");
static DISCARD: Key = Key::new(c"discard");

/// Let go of a Python implementation of a trait, from any thread: closed first if it has
/// a `close` method.
///
/// # Safety
/// `data` is a reference [`callback`] gave Rust, freed once.
pub unsafe extern "C" fn free_callback(data: *mut c_void) {
	upcall("free", || {
		// SAFETY: the reference Rust held.
		let obj = unsafe { Obj::new(data.cast()) }?;
		// SAFETY: the thread is attached.
		if unsafe { PyObject_HasAttr(obj.ptr(), CLOSE.get()?) } == 1 {
			call_method(obj.ptr(), &CLOSE, Vec::new())?;
		}
		Ok(())
	})
}

/// What a call can hold: the start of the data of an `Object` and of a `Ref`.
#[repr(C)]
struct Holdable {
	/// The weak references to it, which `weakref` keeps.
	weaklist: *mut PyObject,
	/// The class registered at this index made it: Python can reassign `__class__`.
	index: usize,
	/// The calls holding a lent or scoped one, each of which it outlives.
	lend: Lend,
	/// Whether a `Loan` ends it, while Python names for it may remain.
	scoped: bool,
}

/// An object owning a handle Rust returned, or one Rust lends for a call: the data of an
/// instance of a class of the generated Python, which subclasses `Object`. An owned one is
/// freed once its last reference goes, which no call outlives: Rust's own check fails a use
/// after its value moved out. A lent one counts its calls, so its lend ends with none.
#[repr(C)]
pub struct Handle {
	head: Holdable,
	raw: *const c_void,
	/// What frees the handle: none for one Rust lends, or once freed.
	free: Option<unsafe extern "C" fn(*const c_void)>,
}

/// A borrow Rust checks on each use: the data of an instance of a class of the generated
/// Python, which subclasses `Ref`. One a call returned owns nothing, and Rust's check fails
/// a use of it once its lender moved on. One naming a handle Rust lends a callback ends with
/// the callback, and one a conversion made with its `Loan`, each once no call holds it.
#[repr(C)]
struct Reference {
	head: Holdable,
	raw: rt::Ref,
	/// The owner of what it borrows, or a tuple of them, or null.
	keep: *mut PyObject,
	/// What a conversion made, freed once.
	made: Option<Made>,
}

/// What a conversion made for its borrow to name.
#[derive(Clone, Copy)]
pub enum Made {
	/// A value in Rust storage, which this frees.
	Value(unsafe extern "C" fn(rt::Ref)),
	/// The bytes of a `str` or slice.
	Bytes(rt::Buf),
}

/// A count of what holds a lent thing, closed once its lend ends: twice the holds, plus one
/// once closed, so a hold and the end that would close it under it never both win.
#[repr(transparent)]
struct Lend(AtomicUsize);

impl Lend {
	/// Hold it, unless its lend ended.
	fn hold(&self) -> bool {
		(self.0.fetch_update(Ordering::Acquire, Ordering::Relaxed, |n| (n & 1 == 0).then_some(n + 2))).is_ok()
	}

	fn release(&self) {
		self.0.fetch_sub(2, Ordering::Release);
	}

	/// End the lend, returning whether anything still held it.
	fn close(&self) -> bool {
		self.0.fetch_or(1, Ordering::AcqRel) >> 1 != 0
	}
}

/// The handle data of `obj`, an instance of a class of `Object`.
///
/// # Safety
/// `obj` is live, and of a class that subclasses `Object`.
unsafe fn handle_of(obj: *mut PyObject) -> *mut Handle {
	// SAFETY: the caller's contract.
	unsafe { data(obj) }
}

/// A new object of the class registered at `index` owning `raw`, which `free` frees.
pub fn object(raw: *const c_void, index: usize, free: unsafe extern "C" fn(*const c_void)) -> R<Obj> {
	handle(raw, index, Some(free))
}

/// [`object`], or `None` for a null handle.
pub fn object_opt(raw: *const c_void, index: usize, free: unsafe extern "C" fn(*const c_void)) -> R<Obj> {
	match raw.is_null() {
		true => none(),
		false => object(raw, index, free),
	}
}

/// An object of the class registered at `index` for a handle Rust lends a callback,
/// ended once the scope `s` of the call ends.
pub fn lent(raw: *const c_void, index: usize, s: &mut Scope) -> R<Obj> {
	let obj = handle(raw, index, None)?;
	// SAFETY: `obj` is live.
	s.lent.push(unsafe { Obj::borrowed(obj.ptr()) });
	Ok(obj)
}

fn handle(raw: *const c_void, index: usize, free: Option<unsafe extern "C" fn(*const c_void)>) -> R<Obj> {
	let class = ty(index);
	// SAFETY: `class` subclasses `Object` with no fields of its own, and the allocation is
	// zeroed, which is an unheld lend and no weak references.
	unsafe {
		let obj = PyType_GenericAlloc(class.cast(), 0);
		let Ok(obj) = Obj::new(obj) else {
			if let Some(free) = free {
				free(raw);
			}
			return Err(Raised);
		};
		let handle = handle_of(obj.ptr());
		(*handle).head.index = index;
		(*handle).raw = raw;
		(*handle).free = free;
		Ok(obj)
	}
}

/// Wrap a freshly allocated guard before handing it to Python.
pub fn loan(obj: Obj, maker: usize) -> R<Obj> {
	// SAFETY: the generator only passes the fresh Object returned by a lends_mut call.
	unsafe { (*holdable(obj.ptr())).scoped = true };
	call_py(ty(maker), vec![Ok(obj)])
}

/// The start of the data of `obj`.
///
/// # Safety
/// `obj` is live, and of a class that subclasses `Object` or `Ref`.
unsafe fn holdable(obj: *mut PyObject) -> *mut Holdable {
	// SAFETY: the caller's contract; both start with it.
	unsafe { data(obj) }
}

/// End what a `Loan` holds once, even when Python retains the value bound by the with statement.
pub fn close_loan(obj: *mut PyObject) -> R<Obj> {
	if !is_kind(obj, &OBJECT) && !is_kind(obj, &REF) {
		return type_error("expected a Rust loan");
	}
	// SAFETY: its base is checked just above, even for direct calls.
	unsafe {
		let head = holdable(obj);
		if !(*head).scoped {
			return type_error("expected a scoped loan");
		}
		if (*head).lend.0.fetch_or(1, Ordering::AcqRel) == 0 {
			free_scoped(obj);
		}
	}
	none()
}

/// Free what a `Loan` ended.
///
/// # Safety
/// The caller won the transition to closed with no active calls and holds the object.
unsafe fn free_scoped(obj: *mut PyObject) {
	// SAFETY: only this transition frees it, including on repeated exit.
	unsafe {
		if is_kind(obj, &OBJECT) {
			let handle = handle_of(obj);
			let free = (*handle).free.expect("a guard owns its handle");
			let raw = (*handle).raw;
			call(|| free(raw));
		} else {
			let reference = data::<Reference>(obj);
			free_made((*reference).made.expect("a conversion owns its value"), (*reference).raw);
		}
	}
}

/// # Safety
/// `made` is what a conversion made for `raw`, not yet freed.
unsafe fn free_made(made: Made, raw: rt::Ref) {
	// SAFETY: the caller's contract.
	call(|| unsafe {
		match made {
			Made::Value(free) => free(raw),
			Made::Bytes(buf) => buf.free(),
		}
	});
}

/// Hold `obj` until the call returns, unless what lent it ended.
///
/// # Safety
/// `obj` is live, and of a class that subclasses `Object` or `Ref`.
unsafe fn hold_lent(obj: *mut PyObject, s: &mut Scope) -> R<()> {
	// SAFETY: the caller's contract. Each field is read through the pointer, as `weakref`
	// may write the weak list beside them meanwhile.
	unsafe {
		let head = holdable(obj);
		if !(*head).lend.hold() {
			return value_error(&format!("{} is closed", type_name(ty((*head).index))));
		}
		s.held.push(Obj::borrowed(obj));
	}
	Ok(())
}

/// The handle `obj` owns, an object of the class registered at `index`, for the call,
/// which the caller's reference keeps; a lent one held until the call returns.
pub fn hold(obj: *mut PyObject, index: usize, s: &mut Scope) -> R<*const c_void> {
	check(obj, index)?;
	// SAFETY: an object of a class that subclasses `Object`, whose index, handle, and
	// free change only as it is made and freed.
	unsafe {
		let handle = handle_of(obj);
		if (*handle).head.index != index {
			return expected(obj, index);
		}
		if (*handle).free.is_none() || (*handle).head.scoped {
			hold_lent(obj, s)?;
		}
		Ok((*handle).raw)
	}
}

/// The borrow `obj` is, if of the class registered at `shared`, or its subclass at
/// `exclusive`, for the call, or the future it starts, which keeps it, and so what it keeps
/// alive, and holds the loan it derives from, so leaving the `with` frees that only after.
pub fn loaned(obj: *mut PyObject, shared: usize, exclusive: usize, s: &mut Scope) -> R<Option<rt::Ref>> {
	if !is(obj, shared) {
		return Ok(None);
	}
	// SAFETY: a class that subclasses `Ref`, whose fields change only as it is made and freed.
	unsafe {
		let reference = data::<Reference>(obj);
		let index = (*reference).head.index;
		if index != shared && index != exclusive {
			return expected(obj, shared);
		}
		hold_lent(obj, s)?;
		for_owners((*reference).keep, |owner| match (*holdable(owner)).scoped {
			true => hold_lent(owner, s),
			false => Ok(()),
		})?;
		Ok(Some((*reference).raw))
	}
}

/// Call `f` on each owner in `keep`, one, a tuple of them, or null.
///
/// # Safety
/// `keep` is a [`Reference`]'s, live for the call.
unsafe fn for_owners(keep: *mut PyObject, mut f: impl FnMut(*mut PyObject) -> R<()>) -> R<()> {
	// SAFETY: the caller's contract; a tuple's items live as long as it does.
	unsafe {
		if keep.is_null() {
			return Ok(());
		}
		if PyTuple_Check(keep) == 0 {
			return f(keep);
		}
		(0..PyTuple_Size(keep)).try_for_each(|n| f(PyTuple_GetItem(keep, n)))
	}
}

/// [`loaned`], which `obj` must be.
pub fn borrow(obj: *mut PyObject, shared: usize, exclusive: usize, s: &mut Scope) -> R<rt::Ref> {
	match loaned(obj, shared, exclusive, s)? {
		Some(raw) => Ok(raw),
		None => expected(obj, shared),
	}
}

/// A borrow of an object of the class registered at `index`, `&mut` where `exclusive`: of its
/// handle, held as [`hold`] holds it, or the one `obj` is, if of a class of `refs`, a
/// borrow's own and its subclass.
pub fn object_ref(
	obj: *mut PyObject,
	index: usize,
	refs: Option<(usize, usize)>,
	exclusive: bool,
	s: &mut Scope,
) -> R<rt::Ref> {
	if let Some((own, subclass)) = refs
		&& !is(obj, index)
		&& let Some(raw) = loaned(obj, own, subclass, s)?
	{
		return Ok(raw);
	}
	Ok(direct(hold(obj, index, s)?, exclusive))
}

/// A borrow of the handle `raw` itself, `&mut` where `exclusive`, for the call.
pub fn direct(raw: *const c_void, exclusive: bool) -> rt::Ref {
	rt::Ref {
		ptr: raw,
		epoch_and_kind: match exclusive {
			true => rt::OWNED_MUT,
			false => 0,
		},
		..rt::Ref::none()
	}
}

/// A new instance of the `Ref` class registered at `index`.
fn reference_of(raw: rt::Ref, index: usize, keep: *mut PyObject, made: Option<Made>) -> R<Obj> {
	// SAFETY: `ty(index)` subclasses `Ref` with no fields of its own, whose zeroed data is
	// overwritten whole before any other code sees the object.
	unsafe {
		let obj = Obj::new(PyType_GenericAlloc(ty(index).cast(), 0))?;
		Py_IncRef(keep);
		let head = Holdable {
			weaklist: null_mut(),
			index,
			lend: Lend(AtomicUsize::new(0)),
			scoped: made.is_some(),
		};
		std::ptr::write(data(obj.ptr()), Reference { head, raw, keep, made });
		Ok(obj)
	}
}

/// The borrow `raw` a call returned, of the class registered at `index`, keeping alive what
/// `lenders`, the arguments it may borrow from, own: a borrow of a borrow keeps the first's
/// owner, not it, so a long chain of them keeps no more than its first.
pub fn reference(raw: rt::Ref, index: usize, lenders: &[*mut PyObject]) -> R<Obj> {
	let mut owners: smallvec::SmallVec<[*mut PyObject; 4]> = smallvec::SmallVec::new();
	let mut own = |obj| {
		if !owners.contains(&obj) {
			owners.push(obj);
		}
	};
	for &lender in lenders {
		if !is_kind(lender, &REF) {
			own(lender);
			continue;
		}
		// SAFETY: just checked, and live for the call.
		let (keep, scoped) = unsafe {
			let reference = data::<Reference>(lender);
			((*reference).keep, (*reference).head.scoped)
		};
		if scoped {
			own(lender);
		} else {
			// SAFETY: a live reference's.
			unsafe {
				for_owners(keep, |owner| {
					own(owner);
					Ok(())
				})?;
			}
		}
	}
	match owners[..] {
		[] => reference_of(raw, index, null_mut(), None),
		[one] => reference_of(raw, index, one, None),
		_ => {
			// SAFETY: each owner is live, kept by an argument of the call.
			let owners = tuple(owners.iter().map(|&obj| Ok(unsafe { Obj::borrowed(obj) })).collect())?;
			reference_of(raw, index, owners.ptr(), None)
		}
	}
}

/// [`reference`], or `None` for a null borrow.
pub fn reference_opt(raw: rt::Ref, index: usize, lenders: &[*mut PyObject]) -> R<Obj> {
	match raw.ptr.is_null() {
		true => none(),
		false => reference(raw, index, lenders),
	}
}

/// A borrow of the class registered at `index` of a handle Rust lends a callback, ended once
/// the scope `s` of the call ends.
pub fn lent_ref(raw: *const c_void, index: usize, exclusive: bool, s: &mut Scope) -> R<Obj> {
	let obj = reference_of(direct(raw, exclusive), index, null_mut(), None)?;
	// SAFETY: `obj` is live.
	s.lent.push(unsafe { Obj::borrowed(obj.ptr()) });
	Ok(obj)
}

/// The borrow `raw` a conversion made with `made`, of the class registered at `index`, in the
/// `Loan` that `maker` makes, which ends it.
pub fn converted(raw: rt::Ref, index: usize, made: Made, maker: usize) -> R<Obj> {
	match reference_of(raw, index, null_mut(), Some(made)) {
		Ok(obj) => call_py(ty(maker), vec![Ok(obj)]),
		Err(raised) => {
			// SAFETY: made just now, and nothing else frees it.
			unsafe { free_made(made, raw) };
			Err(raised)
		}
	}
}

/// [`converted`], of a copy of the bytes `view` reads.
pub fn converted_bytes(view: rt::Buf, index: usize, maker: usize) -> R<Obj> {
	// SAFETY: a view of bytes the caller keeps for the call, copied into a buffer that
	// outlives its borrow.
	let (buf, raw) = unsafe {
		let buf = rt::Buf::owned(bytes::Bytes::copy_from_slice(view.bytes("python")));
		(buf, buf.lend("python").raw)
	};
	converted(raw, index, Made::Bytes(buf), maker)
}

/// [`hold`], or a null handle for `None`.
pub fn hold_opt(obj: *mut PyObject, index: usize, s: &mut Scope) -> R<*const c_void> {
	match is_none(obj) {
		true => Ok(null()),
		false => hold(obj, index, s),
	}
}

/// Let go of a call's hold of `obj`.
///
/// # Safety
/// `obj` is live, of a class that subclasses `Object` or `Ref`, and held.
unsafe fn release(obj: *mut PyObject) {
	// SAFETY: the caller's contract.
	unsafe {
		let head = holdable(obj);
		// Exit bars new calls immediately. The last outstanding call frees what it ended.
		if (*head).lend.0.fetch_sub(2, Ordering::AcqRel) == 3 && (*head).scoped {
			free_scoped(obj);
		}
	}
}

/// End the lend of `obj`, closing its handle, which Rust frees next: a call still holding
/// it would reach the freed handle, so it fails loud, as Rust's own check does once a call
/// borrowed.
///
/// # Safety
/// `obj` is a live object [`lent`] or [`lent_ref`] made.
unsafe fn end(obj: *mut PyObject) {
	// SAFETY: the caller's contract.
	if unsafe { (*holdable(obj)).lend.close() } {
		// SAFETY: as above.
		let name = type_name(unsafe { Py_TYPE(obj) }.cast());
		rt::fail(&name, "a call still holds it when its lend ends");
	}
}

unsafe extern "C" fn handle_dealloc(obj: *mut PyObject) {
	// SAFETY: Python deallocates an `Object` once, and nothing holds it.
	unsafe {
		clear_weak(obj);
		let handle = handle_of(obj);
		if (*handle).head.scoped {
			if (*handle).head.lend.0.load(Ordering::Acquire) == 0 {
				free_scoped(obj);
			}
		} else if let Some(free) = (*handle).free.take() {
			let raw = std::mem::replace(&mut (*handle).raw, null());
			if crate::PROVEN && super::trivial_drop((*handle).head.index) {
				free(raw);
			} else {
				call(|| free(raw));
			}
		}
		dealloc(obj);
	}
}

unsafe extern "C" fn reference_dealloc(obj: *mut PyObject) {
	// SAFETY: Python deallocates a `Ref` once, and nothing holds it.
	unsafe {
		clear_weak(obj);
		let reference = data::<Reference>(obj);
		if (*reference).head.scoped && (*reference).head.lend.0.load(Ordering::Acquire) == 0 {
			free_scoped(obj);
		}
		Py_DecRef((*reference).keep);
		dealloc(obj);
	}
}

unsafe extern "C" fn value_dealloc(obj: *mut PyObject) {
	// SAFETY: Python deallocates a `Value` once.
	unsafe {
		clear_weak(obj);
		dealloc(obj);
	}
}

/// Clear the weak references to `obj`, as its dealloc must: Python's `subtype_dealloc`
/// leaves them to the base declaring the list. CPython reads the list, not Rust, as a
/// weak reference dying on another thread may write it meanwhile.
///
/// # Safety
/// `obj`, an `Object`, `Ref`, or `Value`, is being deallocated.
unsafe fn clear_weak(obj: *mut PyObject) {
	// SAFETY: the caller's contract.
	unsafe { PyObject_ClearWeakRefs(obj) };
}

/// The members of a type whose objects hold a list of weak references at `offset`, from
/// where [`DATA`] says: `__weaklistoffset__` alone, which `PyType_FromSpec` reads to let
/// `weakref` take them.
const fn weak_members(offset: usize) -> [PyMemberDef; 2] {
	[
		PyMemberDef {
			name: c"__weaklistoffset__".as_ptr(),
			type_code: Py_T_PYSSIZET,
			offset: offset as Py_ssize_t,
			flags: Py_READONLY,
			doc: null(),
		},
		PyMemberDef {
			name: null(),
			type_code: 0,
			offset: 0,
			flags: 0,
			doc: null(),
		},
	]
}

static OBJECT_MEMBERS: Table<PyMemberDef, 2> = Table::new(weak_members(DATA + std::mem::offset_of!(Holdable, weaklist)));
static VALUE_MEMBERS: Table<PyMemberDef, 2> = Table::new(weak_members(VALUE_DATA + std::mem::offset_of!(ValueHead, weaklist)));

/// A runtime type, made once per process, with the first module.
type Class = OnceLock<Static>;

/// The header of an object, before its type's data, where the stable ABI fixes its size.
#[repr(C)]
struct Embedded<H, T> {
	head: H,
	data: T,
}

/// Where a runtime type's data starts in an object: past its header, as the stable ABI
/// lays it out.
const DATA: usize = std::mem::offset_of!(Embedded<PyObject, Handle>, data);

/// [`DATA`] of `Value`, whose header varies in size by its items.
const VALUE_DATA: usize = std::mem::offset_of!(Embedded<PyVarObject, ValueHead>, data);

/// The spec's basic size of a runtime type whose data is a `T`.
const fn basicsize<T>() -> c_int {
	(DATA + size_of::<T>()) as c_int
}

/// The `T` a runtime type holds in `obj`.
///
/// # Safety
/// `obj` is live and an instance of a runtime type whose data is a `T`.
unsafe fn data<T>(obj: *mut PyObject) -> *mut T {
	// SAFETY: the caller's contract; every runtime type's data has a pointer's alignment.
	unsafe { obj.byte_add(DATA).cast() }
}

/// Free an instance of a heap type, and the reference to its type it held.
///
/// # Safety
/// `obj` is being deallocated.
unsafe fn dealloc(obj: *mut PyObject) {
	// SAFETY: the caller's contract.
	unsafe {
		let class = Py_TYPE(obj);
		let free: freefunc = std::mem::transmute(PyType_GetSlot(class, Py_tp_free));
		free(obj.cast());
		Py_DecRef(class.cast());
	}
}

/// The owner of bytes Rust returned, which a `memoryview` reads in place.
#[repr(C)]
struct Bytes {
	buf: rt::Buf,
}

/// The bytes `obj`, a `Bytes`, owns.
///
/// # Safety
/// `obj` is a live `Bytes`.
unsafe fn bytes_of(obj: *mut PyObject) -> *mut Bytes {
	// SAFETY: the caller's contract.
	unsafe { data(obj) }
}

static BYTES: Class = OnceLock::new();

/// A reference kept for the interpreter's life.
struct Static(Obj);

// SAFETY: touched only by threads attached to the interpreter, which hold the GIL.
unsafe impl Send for Static {}
// SAFETY: as above.
unsafe impl Sync for Static {}

impl Static {
	fn ptr(&self) -> *mut PyObject {
		self.0.ptr()
	}
}

/// The exporter of a buffer Rust lends a reader's `readinto`, writable until the read
/// ends, counting the views of it still open, which the reader may pass to other threads.
#[repr(C)]
struct Lent {
	buf: *mut u8,
	len: usize,
	exports: Lend,
}

static LENT: Class = OnceLock::new();

/// The buffer `obj`, a `Lent`, exports.
///
/// # Safety
/// `obj` is a live `Lent`.
unsafe fn lent_of(obj: *mut PyObject) -> *mut Lent {
	// SAFETY: the caller's contract.
	unsafe { data(obj) }
}

/// A [`Lent`] of Rust's `len` bytes at `buf`.
fn lend(buf: *mut u8, len: usize) -> R<Obj> {
	let class = LENT.get().expect("loaded").ptr();
	// SAFETY: the thread is attached, and `class` is `Lent`'s.
	unsafe {
		let obj = Obj::new(PyType_GenericAlloc(class.cast(), 0))?;
		let lent = lent_of(obj.ptr());
		(*lent).buf = buf;
		(*lent).len = len;
		Ok(obj)
	}
}

unsafe extern "C" fn lent_getbuffer(obj: *mut PyObject, view: *mut Py_buffer, flags: c_int) -> c_int {
	// SAFETY: Python asks a live `Lent` for a view.
	unsafe {
		let lent = &*lent_of(obj);
		if !lent.exports.hold() {
			PyErr_SetString(PyExc_ValueError, c"a reader's buffer is used past its read".as_ptr());
			return -1;
		}
		let filled = PyBuffer_FillInfo(view, obj, lent.buf.cast(), lent.len as Py_ssize_t, 0, flags);
		if filled != 0 {
			lent.exports.release();
		}
		filled
	}
}

unsafe extern "C" fn lent_releasebuffer(obj: *mut PyObject, _: *mut Py_buffer) {
	// SAFETY: Python releases a view of a live `Lent` it exported.
	unsafe { (*lent_of(obj)).exports.release() };
}

unsafe extern "C" fn lent_dealloc(obj: *mut PyObject) {
	// SAFETY: Python deallocates a `Lent` once no view of it is left.
	unsafe { dealloc(obj) };
}

unsafe extern "C" fn bytes_getbuffer(obj: *mut PyObject, view: *mut Py_buffer, flags: c_int) -> c_int {
	// SAFETY: Python asks a live `Bytes` for a view.
	unsafe {
		let buf = (*bytes_of(obj)).buf;
		let filled = PyBuffer_FillInfo(view, obj, buf.ptr.cast_mut().cast(), buf.len as Py_ssize_t, 1, flags);
		// A `memoryview` keeps both in each view of it, its slices included.
		if filled == 0 && !(*view).format.is_null() {
			(*view).format = RUST_FORMAT.as_ptr().cast_mut();
			(*view).internal = obj.cast();
		}
		filled
	}
}

unsafe extern "C" fn bytes_dealloc(obj: *mut PyObject) {
	// SAFETY: Python deallocates a `Bytes` once no view of it is left.
	unsafe {
		(*bytes_of(obj)).buf.free();
		dealloc(obj);
	}
}

/// What a wake does: queue a token for the event loop, and write a byte it reads, once
/// until it takes them; or, during a call on the thread running the loop, note the queue
/// for the call to resume once it returns.
pub struct Queue {
	tokens: Mutex<Vec<i64>>,
	signaled: AtomicBool,
	/// Whether a call holds the queue to resume, until it is taken.
	woken: AtomicBool,
	/// The address of its event loop, which [`RUNNING`] matches while it runs a call.
	event_loop: usize,
	/// Whether its `Queue` was deallocated, as it is once its loop goes, after which
	/// another loop may take the address.
	closed: AtomicBool,
	/// How many of its futures are parked and its `Waker`s alive, which a wake may queue.
	waits: Arc<AtomicUsize>,
	tx: Socket,
	rx: Socket,
}

#[cfg(unix)]
type Socket = std::os::unix::net::UnixStream;
#[cfg(windows)]
type Socket = std::net::TcpStream;

/// A connected pair of sockets that never block.
#[cfg(unix)]
fn socket_pair() -> std::io::Result<(Socket, Socket)> {
	let (tx, rx) = Socket::pair()?;
	tx.set_nonblocking(true)?;
	rx.set_nonblocking(true)?;
	Ok((tx, rx))
}

/// A connected pair of sockets that never block, over loopback TCP, as Python's own
/// `socket.socketpair` makes one on Windows.
#[cfg(windows)]
fn socket_pair() -> std::io::Result<(Socket, Socket)> {
	let listener = std::net::TcpListener::bind((std::net::Ipv4Addr::LOCALHOST, 0))?;
	let tx = Socket::connect(listener.local_addr()?)?;
	let (rx, _) = listener.accept()?;
	tx.set_nodelay(true)?;
	tx.set_nonblocking(true)?;
	rx.set_nonblocking(true)?;
	Ok((tx, rx))
}

impl Queue {
	fn push(self: &Arc<Self>, token: i64) {
		self.tokens.lock().unwrap_or_else(|e| e.into_inner()).push(token);
		// During a call on the thread running the loop, which runs nothing until it returns.
		if RUNNING.get() == self.event_loop {
			if !self.woken.swap(true, Ordering::SeqCst) {
				RESUMES.with_borrow_mut(|resumes| resumes.push(self.clone()));
			}
			return;
		}
		self.signal();
	}

	/// Note this thread as running the queue's loop, so its calls look for the loop while
	/// something on the queue waits.
	fn here(&self) {
		WAITS.with_borrow_mut(|waits| {
			if !waits.as_ref().is_some_and(|w| Arc::ptr_eq(w, &self.waits)) {
				*waits = Some(self.waits.clone());
			}
		});
	}

	fn signal(&self) {
		if !self.signaled.swap(true, Ordering::SeqCst) {
			// A full socket already signals.
			let _ = (&self.tx).write(&[1]);
		}
	}

	/// The tokens queued, each once, in the order first queued: the socket drained if
	/// `read`, as the loop does once it signals, then each signal reset, then the queue
	/// taken, so a token queued after is signaled again.
	fn take(&self, read: bool) -> Vec<i64> {
		self.here();
		if read {
			let mut sink = [0u8; 64];
			while matches!((&self.rx).read(&mut sink), Ok(n) if n > 0) {}
			self.signaled.store(false, Ordering::SeqCst);
		}
		self.woken.store(false, Ordering::SeqCst);
		let tokens = std::mem::take(&mut *self.tokens.lock().unwrap_or_else(|e| e.into_inner()));
		let mut seen = std::collections::HashSet::new();
		tokens.into_iter().filter(|t| seen.insert(*t)).collect()
	}
}

/// Wake state of a [`FutureNode`] polling on an event loop.
#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq)]
enum NodeState {
	Idle = 0,
	Polling = 1,
	Parked = 2,
	Woken = 3,
}

impl NodeState {
	fn from_raw(raw: u8) -> Self {
		match raw {
			0 => Self::Idle,
			1 => Self::Polling,
			2 => Self::Parked,
			3 => Self::Woken,
			_ => unreachable!("NodeState only stores valid discriminants"),
		}
	}
}

/// What a waker Rust holds wakes for a future polled on an event loop: latches wakes while
/// polling and queues its token once parked.
struct FutureNode {
	state: AtomicU8,
	token: i64,
	queue: Arc<Queue>,
}

/// What a waker Rust holds wakes for a Python `Waker`: every wake reaches the loop, and
/// dropping it queues its negative token so the loop knows it is gone.
struct WakerNode {
	token: i64,
	queue: Arc<Queue>,
}

static TOKENS: AtomicI64 = AtomicI64::new(1);

impl FutureNode {
	fn new(token: i64, queue: Arc<Queue>) -> Arc<Self> {
		Arc::new(Self {
			state: AtomicU8::new(NodeState::Idle as u8),
			token,
			queue,
		})
	}

	/// Move to `state`, returning the state it left: a node that leaves `Parked` no
	/// longer waits.
	fn enter(&self, state: NodeState) -> NodeState {
		let left = NodeState::from_raw(self.state.swap(state as u8, Ordering::AcqRel));
		if left == NodeState::Parked {
			self.queue.waits.fetch_sub(1, Ordering::Relaxed);
		}
		left
	}

	/// Park after a poll that pended, unless woken while it polled.
	fn park(&self) -> bool {
		// Counted first, so a wake that unparks it at once never takes the count below zero.
		self.queue.waits.fetch_add(1, Ordering::Relaxed);
		let parked = self
			.state
			.compare_exchange(
				NodeState::Polling as u8,
				NodeState::Parked as u8,
				Ordering::AcqRel,
				Ordering::Acquire,
			)
			.is_ok();
		if !parked {
			self.queue.waits.fetch_sub(1, Ordering::Relaxed);
		}
		parked
	}

	/// A C waker holding a new reference to the node.
	fn give(self: &Arc<Self>) -> rt::Waker {
		rt::Waker {
			wake: Some(future_node_wake),
			drop: Some(future_node_drop),
			data: Arc::into_raw(self.clone()).cast_mut().cast(),
		}
	}

	/// The C waker [`Self::give`] gave, again: the C ABI reuses the one it holds.
	fn lend(self: &Arc<Self>) -> rt::Waker {
		rt::Waker {
			wake: Some(future_node_wake),
			drop: Some(future_node_drop),
			data: Arc::as_ptr(self).cast_mut().cast(),
		}
	}
}

impl WakerNode {
	fn new(queue: Arc<Queue>) -> Arc<Self> {
		queue.waits.fetch_add(1, Ordering::Relaxed);
		Arc::new(Self {
			token: TOKENS.fetch_add(1, Ordering::Relaxed),
			queue,
		})
	}

	fn wake(&self) {
		self.queue.push(self.token);
	}

	/// A C waker holding a new reference to the node.
	fn give(self: &Arc<Self>) -> rt::Waker {
		rt::Waker {
			wake: Some(waker_node_wake),
			drop: Some(waker_node_drop),
			data: Arc::into_raw(self.clone()).cast_mut().cast(),
		}
	}
}

impl Drop for WakerNode {
	fn drop(&mut self) {
		self.queue.waits.fetch_sub(1, Ordering::Relaxed);
		self.queue.push(-self.token);
	}
}

/// A wake for a future, from any thread: latched while it polls, and queued once parked.
unsafe extern "C" fn future_node_wake(data: *mut c_void) {
	// SAFETY: Rust holds a reference to the node while it may wake it.
	let node = unsafe { &*data.cast::<FutureNode>() };
	if node.enter(NodeState::Woken) == NodeState::Parked {
		node.queue.push(node.token);
	}
}

unsafe extern "C" fn future_node_drop(data: *mut c_void) {
	// SAFETY: a reference `FutureNode::give` made, dropped once.
	drop(unsafe { Arc::from_raw(data.cast::<FutureNode>()) });
}

/// A wake for a Python `Waker`, from any thread: always reaches its loop.
unsafe extern "C" fn waker_node_wake(data: *mut c_void) {
	// SAFETY: Rust holds a reference to the node while it may wake it.
	unsafe { &*data.cast::<WakerNode>() }.wake();
}

unsafe extern "C" fn waker_node_drop(data: *mut c_void) {
	// SAFETY: a reference `WakerNode::give` made, dropped once.
	drop(unsafe { Arc::from_raw(data.cast::<WakerNode>()) });
}

/// `Queue(loop)`: the queue of one event loop, with its socket's file descriptor to read.
#[repr(C)]
struct QueueObj {
	queue: Option<Arc<Queue>>,
}

/// The queue `obj`, a `Queue`, holds until it is deallocated.
///
/// # Safety
/// `obj` is a live `Queue`.
unsafe fn queue_obj(obj: *mut PyObject) -> *mut QueueObj {
	// SAFETY: the caller's contract.
	unsafe { data(obj) }
}

unsafe extern "C" fn queue_new(class: *mut PyTypeObject, args: *mut PyObject, _: *mut PyObject) -> *mut PyObject {
	wrap(|| {
		let event_loop = tuple_item(args, 0, 1)? as usize;
		let (tx, rx) = match socket_pair() {
			Ok(pair) => pair,
			// SAFETY: a static exception type.
			Err(err) => return raise(unsafe { PyExc_OSError }, &err.to_string()),
		};
		// SAFETY: the thread is attached, and `class` is `Queue`.
		unsafe {
			let obj = Obj::new(PyType_GenericAlloc(class, 0))?;
			let queue = Queue {
				tokens: Mutex::new(Vec::new()),
				signaled: AtomicBool::new(false),
				woken: AtomicBool::new(false),
				event_loop,
				closed: AtomicBool::new(false),
				waits: Arc::new(AtomicUsize::new(0)),
				tx,
				rx,
			};
			std::ptr::write(&raw mut (*queue_obj(obj.ptr())).queue, Some(Arc::new(queue)));
			Ok(obj)
		}
	})
}

unsafe extern "C" fn queue_dealloc(obj: *mut PyObject) {
	// SAFETY: Python deallocates a `Queue` once.
	unsafe {
		if let Some(queue) = (*queue_obj(obj)).queue.take() {
			queue.closed.store(true, Ordering::Relaxed);
		}
		dealloc(obj);
	}
}

/// The queue a `Queue` holds.
fn queue_of(obj: *mut PyObject) -> R<Arc<Queue>> {
	if !is_type(obj, &QUEUE) {
		return expected_named(obj, "Queue");
	}
	// SAFETY: a `Queue`, which holds its queue until deallocated.
	Ok(unsafe { (*queue_obj(obj)).queue.clone() }.expect("a live queue"))
}

unsafe extern "C" fn queue_fileno(obj: *mut PyObject, _: *mut PyObject) -> *mut PyObject {
	// SAFETY: Python calls it on a `Queue`.
	let queue = unsafe { (*queue_obj(obj)).queue.as_ref() }.expect("a live queue");
	#[cfg(unix)]
	let fd = std::os::fd::AsRawFd::as_raw_fd(&queue.rx) as i64;
	#[cfg(windows)]
	let fd = std::os::windows::io::AsRawSocket::as_raw_socket(&queue.rx) as i64;
	int_out(fd).map_or(null_mut(), Obj::into_ptr)
}

/// `take(read)`: the tokens queued, the socket drained first if `read`.
unsafe extern "C" fn queue_take(obj: *mut PyObject, read: *mut PyObject) -> *mut PyObject {
	// SAFETY: Python calls it on a `Queue`.
	let queue = unsafe { (*queue_obj(obj)).queue.as_ref() }.expect("a live queue");
	// SAFETY: comparing addresses.
	let tokens = queue.take(read == unsafe { Py_True() });
	wrap(|| {
		let list = rt::List::owned(tokens);
		list_out(list, int_out)
	})
}

/// `signaled()`: whether a wake wrote a byte the loop has yet to take. The socket alone
/// cannot say, since a proactor loop's pending read takes the byte as it lands.
unsafe extern "C" fn queue_signaled(obj: *mut PyObject, _: *mut PyObject) -> *mut PyObject {
	// SAFETY: Python calls it on a `Queue`.
	let queue = unsafe { (*queue_obj(obj)).queue.as_ref() }.expect("a live queue");
	bool_out(queue.signaled.load(Ordering::SeqCst)).map_or(null_mut(), Obj::into_ptr)
}

/// `Node`: a Python `Waker`'s node, made on its loop's queue.
#[repr(C)]
struct NodeObj {
	node: Option<Arc<WakerNode>>,
}

/// The node `obj`, a `Node`, holds until it is deallocated.
///
/// # Safety
/// `obj` is a live `Node`.
unsafe fn node_obj(obj: *mut PyObject) -> *mut NodeObj {
	// SAFETY: the caller's contract.
	unsafe { data(obj) }
}

unsafe extern "C" fn node_new(class: *mut PyTypeObject, args: *mut PyObject, _: *mut PyObject) -> *mut PyObject {
	wrap(|| {
		let queue = queue_of(tuple_item(args, 0, 1)?)?;
		// SAFETY: the thread is attached, and `class` is `Node`.
		unsafe {
			let obj = Obj::new(PyType_GenericAlloc(class, 0))?;
			std::ptr::write(&raw mut (*node_obj(obj.ptr())).node, Some(WakerNode::new(queue)));
			Ok(obj)
		}
	})
}

unsafe extern "C" fn node_obj_dealloc(obj: *mut PyObject) {
	// SAFETY: Python deallocates a `Node` once.
	unsafe {
		drop((*node_obj(obj)).node.take());
		dealloc(obj);
	}
}

unsafe extern "C" fn node_wake_py(obj: *mut PyObject, _: *mut PyObject) -> *mut PyObject {
	// SAFETY: Python calls it on a `Node`.
	let node = unsafe { (*node_obj(obj)).node.as_ref() }.expect("a live node");
	node.wake();
	none().map_or(null_mut(), Obj::into_ptr)
}

unsafe extern "C" fn node_token(obj: *mut PyObject, _: *mut PyObject) -> *mut PyObject {
	// SAFETY: Python calls it on a `Node`.
	let node = unsafe { (*node_obj(obj)).node.as_ref() }.expect("a live node");
	int_out(node.token).map_or(null_mut(), Obj::into_ptr)
}

static NODE_ATTR: Key = Key::new(c"_node");

/// A Python `Waker` passed by value: Rust holds a new reference to its node, or a clone
/// of the waker it returned.
pub fn waker_in(obj: *mut PyObject, s: &mut Scope) -> R<rt::Waker> {
	let node = attr(obj, &NODE_ATTR, s)?;
	let waker = if is_type(node, &NODE) {
		// SAFETY: a `Node`, which holds its node until deallocated.
		let node = unsafe { (*node_obj(node)).node.clone() }.expect("a live node");
		node.give()
	} else if is_type(node, &RETURNED) {
		// SAFETY: a `Returned`, which holds its waker until deallocated.
		rt::Waker::lower(unsafe { (*returned_obj(node)).waker.clone() })
	} else {
		foreign_waker(obj, node)?
	};
	s.nodes.push(waker);
	Ok(waker)
}

static STD_WAKER_ATTR: Key = Key::new(c"std_waker");

/// The name of the capsule a `Waker`'s node gives from `std_waker()`, which every rust2
/// export's extension takes: a new C waker of the std ABI they share, which its taker owns.
const STD_WAKER: &CStr = c"rust2_std.waker";

/// The waker of `node`, another rust2 export's node of the `Waker` `obj`, taken from the
/// capsule its `std_waker()` gives, so it wakes through that export's library.
fn foreign_waker(obj: *mut PyObject, node: *mut PyObject) -> R<rt::Waker> {
	// SAFETY: the thread is attached, and `node` is live.
	let Ok(method) = (unsafe { Obj::new(PyObject_GetAttr(node, STD_WAKER_ATTR.get()?)) }) else {
		// SAFETY: the thread is attached, and the lookup raised.
		if unsafe { PyErr_ExceptionMatches(PyExc_AttributeError) } == 0 {
			return Err(Raised);
		}
		// SAFETY: the thread is attached.
		unsafe { PyErr_Clear() };
		return expected_named(obj, "Waker");
	};
	let capsule = call_py(method.ptr(), vec![])?;
	// SAFETY: the thread is attached, and `capsule` is live.
	let given = unsafe { PyCapsule_GetPointer(capsule.ptr(), STD_WAKER.as_ptr()) }.cast::<rt::Waker>();
	if given.is_null() {
		// SAFETY: the thread is attached.
		unsafe { PyErr_Clear() };
		return expected_named(obj, "Waker");
	}
	// Taken, leaving it without functions, so the capsule's destructor releases nothing.
	// SAFETY: the thread is attached, and `given` is the C waker `capsule` holds, which the GIL
	// keeps every other taker out of.
	let waker = unsafe {
		given.replace(rt::Waker {
			wake: None,
			drop: None,
			data: null_mut(),
		})
	};
	if waker.wake.is_none() {
		// Taken already: a no-op waker would leave its future pending for good.
		return expected_named(obj, "Waker");
	}
	Ok(waker)
}

/// `waker` in a capsule of the name [`STD_WAKER`], which releases it unless another export's
/// extension takes it first.
fn std_waker_out(waker: rt::Waker) -> *mut PyObject {
	let boxed = Box::into_raw(Box::new(waker));
	// SAFETY: the thread is attached; the capsule owns `boxed`, which its destructor frees.
	match unsafe { Obj::new(PyCapsule_New(boxed.cast(), STD_WAKER.as_ptr(), Some(std_waker_free))) } {
		Ok(capsule) => capsule.into_ptr(),
		Err(Raised) => {
			// SAFETY: no capsule took it.
			unsafe { Box::from_raw(boxed).release() };
			null_mut()
		}
	}
}

unsafe extern "C" fn std_waker_free(capsule: *mut PyObject) {
	// SAFETY: Python calls it once, on a capsule `std_waker_out` made.
	unsafe {
		let boxed = Box::from_raw(PyCapsule_GetPointer(capsule, STD_WAKER.as_ptr()).cast::<rt::Waker>());
		boxed.release();
	}
}

/// `std_waker()`: a new C waker of the node, in a capsule any rust2 export's extension takes.
unsafe extern "C" fn node_std_waker(obj: *mut PyObject, _: *mut PyObject) -> *mut PyObject {
	// SAFETY: Python calls it on a `Node`.
	let node = unsafe { (*node_obj(obj)).node.as_ref() }.expect("a live node");
	std_waker_out(node.give())
}

/// What an awaitable Rust polls shares with the callable its task calls once it ends.
struct Ended {
	done: AtomicBool,
	/// The latest poll's waker, which the end wakes.
	waker: Mutex<Option<rt::Waker>>,
	/// Whether its ready poll takes the awaitable's outcome, a raise included, as a payload's
	/// or a value's: else its output is nothing, and a raise aborts.
	kept: bool,
	/// A kept outcome, set before `done`, which its ready poll takes. Dropped only attached,
	/// as the capsule and the `Pollable` sharing it are.
	outcome: Mutex<Option<Outcome>>,
}

// SAFETY: a waker may be woken and dropped from any thread, and an outcome is dropped only
// attached, as the `Ended` holding it is.
unsafe impl Send for Ended {}
// SAFETY: as above, and the mutexes guard them.
unsafe impl Sync for Ended {}

/// What an awaitable whose outcome is kept produced: its value, or the exception it raised,
/// its traceback on it. A payload carries it through Rust and back.
pub enum Outcome {
	Value(Obj),
	Raised(Obj),
}

/// What tells this module's payloads from any other producer's, another module's of this
/// runtime included: its address, of a writable static, which no linker folds into another.
static PAYLOAD_TAG: AtomicU8 = AtomicU8::new(0);

fn payload_tag() -> *const c_void {
	(&raw const PAYLOAD_TAG).cast()
}

impl Ended {
	/// The latest poll's waker, taken out.
	fn take(&self) -> Option<rt::Waker> {
		self.waker.lock().unwrap_or_else(|e| e.into_inner()).take()
	}
}

/// A `_Pollable` Rust polls as a future: its first poll starts it.
struct Pollable {
	obj: Obj,
	ended: Arc<Ended>,
	started: bool,
}

static ENDED_METHODS: Methods<2> = Methods::new([onearg(c"ended", pollable_ended), END]);

/// An awaitable passed by value, as `_Pollable` runs it on the running event loop: Rust
/// polls it and frees it, or the scope does if the call never happens.
pub fn future_in(obj: *mut PyObject, s: &mut Scope) -> R<rt::ForeignFuture> {
	pollable_in(obj, false, s)
}

/// An awaitable as [`future_in`] takes one, whose outcome its ready poll takes if `kept`.
fn pollable_in(obj: *mut PyObject, kept: bool, s: &mut Scope) -> R<rt::ForeignFuture> {
	// SAFETY: the thread is attached, and `obj` is live.
	let obj = call_py(ty(T_POLLABLE), vec![Ok(unsafe { Obj::borrowed(obj) })])?;
	let pollable = Box::new(Pollable {
		obj,
		ended: Arc::new(Ended {
			done: AtomicBool::new(false),
			waker: Mutex::new(None),
			kept,
			outcome: Mutex::new(None),
		}),
		started: false,
	});
	let future = rt::ForeignFuture {
		poll: Some(pollable_poll),
		free: Some(pollable_free),
		data: Box::into_raw(pollable).cast(),
	};
	s.futures.push(future);
	Ok(future)
}

/// `obj`, an awaitable, as the future of the payload a function generic over its input
/// future's output takes: the awaitable's value, or the exception it raised.
pub fn payload_future_in(obj: *mut PyObject, s: &mut Scope) -> R<crate::PayloadFuture> {
	let future = pollable_in(obj, true, s)?;
	Ok(crate::PayloadFuture {
		poll: Some(pollable_poll_payload),
		free: future.free,
		data: future.data,
	})
}

/// The outcome of the awaitable of `data`, which a ready poll takes once.
///
/// # Safety
/// `data` is a live `Pollable` whose outcome is kept, which the poll calling this saw done.
unsafe fn outcome(data: *mut c_void) -> Outcome {
	// SAFETY: the caller's contract. The poll that saw it done reads the outcome set before
	// `done`.
	let pollable = unsafe { &*data.cast::<Pollable>() };
	let taken = pollable.ended.outcome.lock().unwrap_or_else(|e| e.into_inner()).take();
	taken.unwrap_or_else(|| rt::fail("poll", "an awaitable ended with no outcome"))
}

/// `obj`, an awaitable, as the future of a value: the glue's poll, [`poll_value`], sets its
/// value, or the error of the exception it raised, in the poll's slot.
pub fn value_future_in(obj: *mut PyObject, s: &mut Scope) -> R<rt::ForeignFuture> {
	pollable_in(obj, true, s)
}

/// Poll an awaitable [`value_future_in`] took as [`pollable_poll`] does, and once it is
/// ready, pass its outcome to `set`, which sets it in the poll's slot, attached, as Python
/// lets any thread lower a value: an exception `set` raises aborts, as no caller awaits the
/// poll to raise it in.
///
/// # Safety
/// As [`pollable_poll`]'s.
pub unsafe fn poll_value(data: *mut c_void, waker: rt::Waker, set: impl FnOnce(Outcome) -> R<()>) -> bool {
	// SAFETY: the caller's contract.
	if !unsafe { pollable_poll(data, waker) } {
		return false;
	}
	// SAFETY: as above, whose outcome `value_future_in` kept.
	let outcome = unsafe { outcome(data) };
	upcall("poll", || set(outcome));
	true
}

/// The error of `exc`, an exception an awaitable of a value raised, if it is an instance of
/// the class registered at `index`, the one its `Result`'s error raises: else `exc` raised
/// again, which aborts the poll.
pub fn raised_error(exc: Obj, index: usize) -> R<Obj> {
	// SAFETY: the thread is attached, and `exc` and the class are live.
	match unsafe { PyObject_IsInstance(exc.ptr(), ty(index)) } {
		1 => {
			// SAFETY: as above.
			unsafe { Obj::new(PyObject_GetAttr(exc.ptr(), ERROR.get()?)) }
		}
		0 => reraise(exc),
		_ => Err(Raised),
	}
}

/// Raise `exc` again, with its traceback.
pub fn reraise<T>(exc: Obj) -> R<T> {
	let exc = exc.into_ptr();
	// SAFETY: the thread is attached; the restore steals a reference to each.
	unsafe {
		let kind = Py_TYPE(exc).cast::<PyObject>();
		Py_IncRef(kind);
		PyErr_Restore(kind, exc, PyException_GetTraceback(exc));
	}
	Err(Raised)
}

/// Poll an awaitable as [`pollable_poll`] does, writing its outcome's payload once it is ready.
unsafe extern "C" fn pollable_poll_payload(data: *mut c_void, waker: rt::Waker, out: *mut crate::Payload) -> bool {
	// SAFETY: the foreign future's contract, as Rust polls this one.
	if !unsafe { pollable_poll(data, waker) } {
		return false;
	}
	// SAFETY: as above, a payload's, whose outcome is kept.
	let outcome = unsafe { outcome(data) };
	// SAFETY: a ready poll writes the payload Rust reads, which owns the outcome until
	// `payload_free` or `payload_out` takes it.
	unsafe {
		out.write(crate::Payload {
			data: Box::into_raw(Box::new(outcome)).cast(),
			free: Some(payload_free),
			tag: payload_tag(),
		})
	};
	true
}

/// Release the outcome of a payload Rust drops, from any thread.
unsafe extern "C" fn payload_free(data: *mut c_void) {
	upcall("free", || {
		// SAFETY: an outcome `pollable_poll_payload` boxed, released once.
		drop(unsafe { Box::from_raw(data.cast::<Outcome>()) });
		Ok(())
	})
}

/// The value of a payload Rust handed back, or its exception, raised again with its
/// traceback. Any other producer's payload aborts, as no value of it may be read.
pub fn payload_out(payload: crate::Payload) -> R<Obj> {
	if payload.tag != payload_tag() || payload.data.is_null() {
		rt::fail("payload", "a payload another producer made reached Python");
	}
	// SAFETY: this module's tag, so an outcome `pollable_poll_payload` boxed, which Rust handed
	// over.
	match *unsafe { Box::from_raw(payload.data.cast::<Outcome>()) } {
		Outcome::Value(value) => Ok(value),
		Outcome::Raised(exc) => reraise(exc),
	}
}

/// The exception raised, cleared, with its traceback on it.
///
/// # Safety
/// The thread is attached, and an exception is set.
unsafe fn raised() -> Obj {
	// SAFETY: the caller's contract; the fetch hands over a reference to each.
	unsafe {
		let (mut kind, mut value, mut trace) = (null_mut(), null_mut(), null_mut());
		PyErr_Fetch(&mut kind, &mut value, &mut trace);
		PyErr_NormalizeException(&mut kind, &mut value, &mut trace);
		// Before 3.12, the fetched traceback is not yet the exception's own.
		if !trace.is_null() {
			PyException_SetTraceback(value, trace);
			Py_DecRef(trace);
		}
		Py_DecRef(kind);
		Obj(NonNull::new(value).expect("a normalized exception"))
	}
}

/// Poll an awaitable from any thread: the first poll starts its task.
unsafe extern "C" fn pollable_poll(data: *mut c_void, waker: rt::Waker) -> bool {
	// SAFETY: Rust polls it one poll at a time, and frees it after the last.
	let pollable = unsafe { &mut *data.cast::<Pollable>() };
	if pollable.ended.done.load(Ordering::Acquire) {
		// SAFETY: a waker Rust gave, used no more.
		unsafe { waker.release() };
		return true;
	}
	let old = pollable.ended.waker.lock().unwrap_or_else(|e| e.into_inner()).replace(waker);
	if let Some(old) = old {
		// SAFETY: a waker Rust gave, used no more.
		unsafe { old.release() };
	}
	if !pollable.started {
		pollable.started = true;
		upcall("poll", || {
			let ended = Box::into_raw(Box::new(pollable.ended.clone()));
			// SAFETY: the thread is attached; the capsule owns `ended` until it is collected.
			let capsule = unsafe { Obj::new(PyCapsule_New(ended.cast(), null(), Some(ended_free))) }?;
			// SAFETY: as above; the method table lives for the interpreter's life.
			let ended = unsafe { Obj::new(PyCMethod_New(ENDED_METHODS.ptr(), capsule.ptr(), null_mut(), null_mut())) }?;
			call_method(pollable.obj.ptr(), &START, vec![Ok(ended)]).map(drop)
		});
	}
	// It may have ended before the waker was in place, which it then never woke.
	if pollable.ended.done.load(Ordering::Acquire) {
		if let Some(waker) = pollable.ended.take() {
			// SAFETY: a waker Rust gave, used no more.
			unsafe { waker.release() };
		}
		return true;
	}
	false
}

/// Free an awaitable Rust polled, from any thread, cancelling its task.
unsafe extern "C" fn pollable_free(data: *mut c_void) {
	// SAFETY: Rust frees it once.
	let pollable = unsafe { Box::from_raw(data.cast::<Pollable>()) };
	if let Some(waker) = pollable.ended.take() {
		// SAFETY: a waker Rust gave, used no more.
		unsafe { waker.release() };
	}
	upcall("free", || {
		call_method(pollable.obj.ptr(), &CLOSE, Vec::new())?;
		drop(pollable);
		Ok(())
	});
}

/// Let go of an awaitable a failed call never handed Rust, which leaves a supplied future alone.
unsafe fn pollable_discard(data: *mut c_void) {
	// SAFETY: the scope frees each untaken one once.
	let pollable = unsafe { Box::from_raw(data.cast::<Pollable>()) };
	upcall("free", || {
		call_method(pollable.obj.ptr(), &DISCARD, Vec::new())?;
		drop(pollable);
		Ok(())
	});
}

unsafe extern "C" fn ended_free(capsule: *mut PyObject) {
	// SAFETY: the capsule holds what `pollable_poll` boxed.
	drop(unsafe { Box::from_raw(PyCapsule_GetPointer(capsule, null()).cast::<Arc<Ended>>()) });
}

static RESULT: Key = Key::new(c"result");

/// `ended(task)`: the awaitable's task finished, on its loop, while Rust held it. A payload
/// awaitable's outcome is its value or the exception it raised, a cancel by anyone but Rust
/// included. Any other that raised aborts, as a callback that raises does.
unsafe extern "C" fn pollable_ended(capsule: *mut PyObject, task: *mut PyObject) -> *mut PyObject {
	// SAFETY: the capsule holds what `pollable_poll` boxed, until it is collected.
	let ended = unsafe { &*PyCapsule_GetPointer(capsule, null()).cast::<Arc<Ended>>() };
	let outcome = match call_method(task, &RESULT, Vec::new()) {
		Ok(value) => Outcome::Value(value),
		// SAFETY: the thread is attached, and an exception is set.
		Err(Raised) if ended.kept => Outcome::Raised(unsafe { raised() }),
		Err(Raised) => {
			// SAFETY: as above.
			unsafe { PyErr_Print() };
			rt::fail("ended", "a future Rust polls raised");
		}
	};
	if ended.kept {
		*ended.outcome.lock().unwrap_or_else(|e| e.into_inner()) = Some(outcome);
	}
	ended.done.store(true, Ordering::Release);
	if let Some(waker) = ended.take() {
		// SAFETY: the latest poll's waker, taken out once.
		unsafe {
			waker.wake();
			waker.release();
		}
	}
	none().map_or(null_mut(), Obj::into_ptr)
}

/// `Returned`: the node of a `Waker` Rust returned, which wakes through Rust.
#[repr(C)]
struct ReturnedObj {
	waker: std::task::Waker,
}

/// The waker `obj`, a `Returned`, holds until it is deallocated.
///
/// # Safety
/// `obj` is a live `Returned`.
unsafe fn returned_obj(obj: *mut PyObject) -> *mut ReturnedObj {
	// SAFETY: the caller's contract.
	unsafe { data(obj) }
}

/// A waker Rust returned, as a `Waker` whose node is a `Returned`.
///
/// # Safety
/// As [`rt::Waker::lift`]'s.
pub unsafe fn waker_out(waker: rt::Waker) -> R<Obj> {
	// SAFETY: the caller's contract.
	let waker = unsafe { waker.lift() };
	let returned = RETURNED.get().expect("made with the module").ptr().cast();
	// SAFETY: the thread is attached, `returned` is `Returned`, and `T_WAKER` the `Waker` class.
	unsafe {
		let node = Obj::new(PyType_GenericAlloc(returned, 0))?;
		std::ptr::write(&raw mut (*returned_obj(node.ptr())).waker, waker);
		let new = Obj::new(PyObject_GetAttrString((&raw mut PyBaseObject_Type).cast(), c"__new__".as_ptr()))?;
		let obj = Obj::new(PyObject_CallObject(new.ptr(), tuple(vec![Ok(Obj::borrowed(ty(T_WAKER)))])?.ptr()))?;
		if PyObject_SetAttr(obj.ptr(), NODE_ATTR.get()?, node.ptr()) != 0 {
			return Err(Raised);
		}
		Ok(obj)
	}
}

/// `std_waker()`: a new C waker of the waker Rust returned, as [`node_std_waker`] gives.
unsafe extern "C" fn returned_std_waker(obj: *mut PyObject, _: *mut PyObject) -> *mut PyObject {
	// SAFETY: Python calls it on a live `Returned`.
	std_waker_out(rt::Waker::lower(unsafe { (*returned_obj(obj)).waker.clone() }))
}

unsafe extern "C" fn returned_wake(obj: *mut PyObject, _: *mut PyObject) -> *mut PyObject {
	// SAFETY: Python calls it on a live `Returned`.
	unsafe { &(*returned_obj(obj)).waker }.wake_by_ref();
	none().map_or(null_mut(), Obj::into_ptr)
}

unsafe extern "C" fn returned_dealloc(obj: *mut PyObject) {
	// SAFETY: Python deallocates a `Returned` once.
	unsafe {
		std::ptr::drop_in_place(&raw mut (*returned_obj(obj)).waker);
		dealloc(obj);
	}
}

/// Poll a future once with a waker, returning its value once it finishes.
pub type Poll = unsafe fn(*mut c_void, rt::Waker) -> R<Option<Obj>>;

/// `Future`: a C ABI future its first poll left pending, which `__await__` polls on its
/// loop's queue until it finishes, and frees once it does or is closed, cancelling it.
pub struct Future {
	token: i64,
	/// Whether an `await` took it, after which another raises, as awaiting a coroutine
	/// twice does.
	claimed: AtomicBool,
	/// What a poll and a close share, which no Python runs under the lock of: a poll runs
	/// without the GIL while another thread may close it.
	state: Mutex<FutureState>,
}

/// Resources owned by a live (not yet ended) [`Future`].
struct LiveFuture {
	raw: *mut c_void,
	poll: Poll,
	free: unsafe fn(*mut c_void),
	/// The handles the call holds until the future ends.
	held: Vec<Obj>,
}

/// Where a [`Future`] is: idle, polled, closed while it polls, which that poll then ends, or
/// ended, which no poll reaches.
enum FutureState {
	Idle(IdleFuture),
	Polling(ActiveFuture),
	Closing(ActiveFuture),
	Ended,
}

struct IdleFuture {
	live: LiveFuture,
	node: Option<Arc<FutureNode>>,
}

/// A future a poll runs, with the node it wakes.
struct ActiveFuture {
	live: LiveFuture,
	node: Arc<FutureNode>,
}

/// What a future that ended lets go of, once out of its lock, as each may run Python.
struct Ending {
	free: (unsafe fn(*mut c_void), *mut c_void),
	node: Option<Arc<FutureNode>>,
	held: Vec<Obj>,
}

impl LiveFuture {
	fn into_ending(self, node: Option<Arc<FutureNode>>) -> Ending {
		Ending {
			free: (self.free, self.raw),
			node,
			held: self.held,
		}
	}
}

impl IdleFuture {
	fn start_poll(self, token: i64, queue: Arc<Queue>) -> (ActiveFuture, Poll, *mut c_void, Arc<FutureNode>) {
		let poll = self.live.poll;
		let raw = self.live.raw;
		let node = self.node.unwrap_or_else(|| FutureNode::new(token, queue));
		let next = ActiveFuture {
			live: self.live,
			node: node.clone(),
		};
		(next, poll, raw, node)
	}

	fn end(self) -> Ending {
		self.live.into_ending(self.node)
	}
}

impl ActiveFuture {
	fn end(self) -> Ending {
		self.live.into_ending(Some(self.node))
	}

	fn park(self) -> IdleFuture {
		IdleFuture {
			live: self.live,
			node: Some(self.node),
		}
	}
}

impl Ending {
	/// Free the C future, cancelling it unless it finished, wake it for good, so a wake Rust
	/// makes after queues nothing, and let go of its holds. A parked one is queued, as a
	/// wake would, so an `await` of it resumes to find it ended.
	fn finish(self) {
		let (free, raw) = self.free;
		// SAFETY: the future, which ended, is freed once.
		call(|| unsafe { free(raw) });
		if let Some(node) = self.node
			&& node.enter(NodeState::Woken) == NodeState::Parked
		{
			node.queue.push(node.token);
		}
		for held in self.held {
			// SAFETY: a handle the call held, which the future held since.
			unsafe { release(held.ptr()) };
		}
	}
}

/// The poll [`Future::begin_poll`] started, which alone moves `future` out of `Polling`, or
/// out of `Closing` once a close came meanwhile.
struct ActivePoll<'a> {
	future: &'a Future,
	poll: Poll,
	raw: *mut c_void,
	node: Arc<FutureNode>,
}

impl<'a> ActivePoll<'a> {
	fn drive(self) -> R<Obj> {
		self.node.queue.here();
		loop {
			let first = self.node.enter(NodeState::Polling) == NodeState::Idle;
			// The first poll with the node gives the C ABI a reference, which it keeps
			// while it reuses the waker.
			let waker = match first {
				true => self.node.give(),
				false => self.node.lend(),
			};
			// SAFETY: the live C future, which no close frees while this poll runs.
			let done = unsafe { (self.poll)(self.raw, waker) };
			let mut state = self.future.lock();
			match std::mem::replace(&mut *state, FutureState::Ended) {
				FutureState::Closing(closing) => {
					drop(state);
					closing.end().finish();
					// What the poll returned is dropped with the future.
					return value_error("the future was closed while it polled");
				}
				FutureState::Polling(polling) => {
					if let Some(done) = done.transpose() {
						drop(state);
						polling.end().finish();
						return done;
					}
					if self.node.park() {
						*state = FutureState::Idle(polling.park());
						drop(state);
						// SAFETY: a live object.
						return Ok(unsafe { Obj::borrowed(PENDING.get().expect("loaded").ptr()) });
					}
					// Woken while it polled: restore `Polling` and poll again.
					*state = FutureState::Polling(polling);
				}
				FutureState::Idle(_) | FutureState::Ended => {
					unreachable!("only the poll that started ends its future's poll");
				}
			}
		}
	}
}

impl Future {
	fn lock(&self) -> std::sync::MutexGuard<'_, FutureState> {
		self.state.lock().unwrap_or_else(|e| e.into_inner())
	}

	fn begin_poll(&self, queue: Arc<Queue>) -> Result<ActivePoll<'_>, Refused> {
		let mut state = self.lock();
		match std::mem::replace(&mut *state, FutureState::Ended) {
			FutureState::Ended => Err(Refused::Ended),
			FutureState::Polling(polling) => {
				*state = FutureState::Polling(polling);
				Err(Refused::Polling)
			}
			FutureState::Closing(closing) => {
				*state = FutureState::Closing(closing);
				Err(Refused::Polling)
			}
			FutureState::Idle(idle) => {
				let (polling, poll, raw, node) = idle.start_poll(self.token, queue);
				*state = FutureState::Polling(polling);
				Ok(ActivePoll {
					future: self,
					poll,
					raw,
					node,
				})
			}
		}
	}

	fn close(&self) {
		let ending = {
			let mut state = self.lock();
			match std::mem::replace(&mut *state, FutureState::Ended) {
				FutureState::Idle(idle) => Some(idle.end()),
				FutureState::Polling(polling) => {
					*state = FutureState::Closing(polling);
					None
				}
				FutureState::Closing(closing) => {
					*state = FutureState::Closing(closing);
					None
				}
				FutureState::Ended => None,
			}
		};
		if let Some(ending) = ending {
			ending.finish();
		}
	}
}

/// The future `obj`, a `Future`, holds.
///
/// # Safety
/// `obj` is a live `Future` [`start`] made.
unsafe fn future_of<'a>(obj: *mut PyObject) -> &'a Future {
	// SAFETY: the caller's contract.
	unsafe { &*data::<Future>(obj) }
}

static PENDING: Class = OnceLock::new();

/// A future the call `raw` made, polled at once unless `eager`, since a function that is
/// not `async` ran at the call and is polled when awaited: its value if ready, or else the
/// awaitable that polls it again, holding what the call held.
///
/// # Safety
/// `raw` is a live future that `poll` and `free` take.
pub unsafe fn start(raw: *mut c_void, poll: Poll, free: unsafe fn(*mut c_void), s: &mut Scope, eager: bool) -> R<Obj> {
	if !eager {
		let none = rt::Waker {
			wake: None,
			drop: None,
			data: null_mut(),
		};
		// SAFETY: the caller's contract.
		match unsafe { poll(raw, none) } {
			Ok(None) => {}
			done => {
				// SAFETY: as above, and finished or failed.
				call(|| unsafe { free(raw) });
				return done.map(|value| value.expect("ready"));
			}
		}
	}
	// SAFETY: the registered class subclasses `Future`, whose data is written before any
	// other code sees the object.
	unsafe {
		let obj = PyType_GenericAlloc(ty(T_FUTURE).cast(), 0);
		let Ok(obj) = Obj::new(obj) else {
			call(|| free(raw));
			return Err(Raised);
		};
		let future = Future {
			token: TOKENS.fetch_add(1, Ordering::Relaxed),
			claimed: AtomicBool::new(false),
			state: Mutex::new(FutureState::Idle(IdleFuture {
				live: LiveFuture {
					raw,
					poll,
					free,
					held: s.take_held(),
				},
				node: None,
			})),
		};
		std::ptr::write(data::<Future>(obj.ptr()), future);
		Ok(obj)
	}
}

/// Why a poll cannot start.
enum Refused {
	Ended,
	Polling,
}

/// `poll(queue)`: poll on the queue's loop, again at once if woken while polling: the
/// value, or `PENDING` once parked, after which a wake queues the future's token.
unsafe extern "C" fn future_poll(obj: *mut PyObject, args: *mut *mut PyObject, nargs: Py_ssize_t) -> *mut PyObject {
	// SAFETY: Python calls it on a `Future`, whose reference it holds for the call.
	let future = unsafe { future_of(obj) };
	wrap(|| {
		// SAFETY: Python's call.
		let args = unsafe { self::args(args, nargs, 1, "poll") }?;
		let queue = queue_of(args[0])?;
		match future.begin_poll(queue) {
			Ok(active) => active.drive(),
			Err(Refused::Ended) => value_error("the future ended"),
			// SAFETY: a static exception type.
			Err(Refused::Polling) => raise(unsafe { PyExc_RuntimeError }, "a Rust future is polled already"),
		}
	})
}

/// `claim()`: take the future for one `await`, returning the token its wakes queue.
unsafe extern "C" fn future_claim(obj: *mut PyObject, _: *mut PyObject) -> *mut PyObject {
	// SAFETY: Python calls it on a `Future`.
	let future = unsafe { future_of(obj) };
	wrap(|| match future.claimed.swap(true, Ordering::AcqRel) {
		// SAFETY: a static exception type.
		true => raise(unsafe { PyExc_RuntimeError }, "a Rust future is awaited already"),
		false => int_out(future.token),
	})
}

unsafe extern "C" fn future_close_py(obj: *mut PyObject, _: *mut PyObject) -> *mut PyObject {
	// SAFETY: Python calls it on a `Future`.
	unsafe { future_of(obj) }.close();
	none().map_or(null_mut(), Obj::into_ptr)
}

unsafe extern "C" fn future_dealloc(obj: *mut PyObject) {
	// SAFETY: Python deallocates a `Future` once, which no poll holds.
	unsafe {
		future_of(obj).close();
		std::ptr::drop_in_place(data::<Future>(obj));
		dealloc(obj);
	}
}

/// Whether `obj` is exactly the runtime's type in `slot`.
fn is_type(obj: *mut PyObject, slot: &Class) -> bool {
	// SAFETY: `obj` is live.
	slot.get().is_some_and(|t| unsafe { Py_TYPE(obj) }.cast() == t.ptr())
}

/// Whether `obj` is an instance of a subclass of the runtime type `slot` holds.
fn is_kind(obj: *mut PyObject, slot: &Class) -> bool {
	// SAFETY: `obj` is live.
	(slot.get()).is_some_and(|t| unsafe { PyObject_TypeCheck(obj, t.ptr().cast()) } != 0)
}

static OBJECT: Class = OnceLock::new();
static REF: Class = OnceLock::new();
static VALUE_BASE: Class = OnceLock::new();
static FUTURE: Class = OnceLock::new();
static QUEUE: Class = OnceLock::new();
static NODE: Class = OnceLock::new();
static RETURNED: Class = OnceLock::new();

/// A method table entry.
pub const fn method(name: &'static CStr, f: PyCFunctionFast) -> PyMethodDef {
	PyMethodDef {
		ml_name: name.as_ptr(),
		ml_meth: PyMethodDefPointer { PyCFunctionFast: f },
		ml_flags: METH_FASTCALL,
		ml_doc: null(),
	}
}

const fn noargs(name: &'static CStr, f: PyCFunction) -> PyMethodDef {
	PyMethodDef {
		ml_name: name.as_ptr(),
		ml_meth: PyMethodDefPointer { PyCFunction: f },
		ml_flags: METH_NOARGS,
		ml_doc: null(),
	}
}

const fn onearg(name: &'static CStr, f: PyCFunction) -> PyMethodDef {
	PyMethodDef {
		ml_name: name.as_ptr(),
		ml_meth: PyMethodDefPointer { PyCFunction: f },
		ml_flags: METH_O,
		ml_doc: null(),
	}
}

pub const END: PyMethodDef = PyMethodDef::zeroed();

/// A member the glue defines natively, which `_register` sets on the class registered
/// at its index, so Python calls into the extension with no frame of its own between.
pub enum Member {
	/// A method taking `self`.
	Method(usize, PyMethodDef),
	/// A static method.
	Static(usize, PyMethodDef),
	/// A read-only property.
	Get(usize, PyGetSetDef),
}

/// A method or function Python calls directly, by position or keyword, whose `doc`
/// starts with its signature, as `inspect.signature` reads it.
pub const fn function(name: &'static CStr, doc: &'static CStr, f: PyCFunctionFastWithKeywords) -> PyMethodDef {
	PyMethodDef {
		ml_name: name.as_ptr(),
		ml_meth: PyMethodDefPointer {
			PyCFunctionFastWithKeywords: f,
		},
		ml_flags: METH_FASTCALL | METH_KEYWORDS,
		ml_doc: doc.as_ptr(),
	}
}

/// A read-only property.
pub const fn property(name: &'static CStr, doc: Option<&'static CStr>, f: getter) -> PyGetSetDef {
	PyGetSetDef {
		name: name.as_ptr(),
		get: Some(f),
		set: None,
		doc: match doc {
			Some(doc) => doc.as_ptr(),
			None => null(),
		},
		closure: null_mut(),
	}
}

/// The glue's members, which `_register` sets on their classes: the same table each
/// time the module loads.
static INSTALL: OnceLock<Install> = OnceLock::new();

/// The glue's table of members, which Python reads for the process's life.
struct Install(*mut Member, usize);

// SAFETY: a static table Python only reads.
unsafe impl Send for Install {}
// SAFETY: as above.
unsafe impl Sync for Install {}

static FUTURE_METHODS: Methods<4> = Methods::new([
	method(c"poll", future_poll),
	noargs(c"claim", future_claim),
	noargs(c"close", future_close_py),
	END,
]);

static QUEUE_METHODS: Methods<5> = Methods::new([
	noargs(c"fileno", queue_fileno),
	onearg(c"take", queue_take),
	noargs(c"signaled", queue_signaled),
	noargs(c"drain", queue_drain),
	END,
]);

static NODE_METHODS: Methods<4> = Methods::new([
	noargs(c"token", node_token),
	noargs(c"wake", node_wake_py),
	noargs(c"std_waker", node_std_waker),
	END,
]);

static RETURNED_METHODS: Methods<3> = Methods::new([
	noargs(c"wake", returned_wake),
	noargs(c"std_waker", returned_std_waker),
	END,
]);

static REGISTER: Methods<2> = Methods::new([method(c"_register", register), END]);

/// Add the runtime type `cell` holds to `module` by its name: made from `slots` as the
/// first module loads, of objects `size` as [`basicsize`] gives it, and each `itemsize`
/// bytes longer per item. Threads that race may each make one, of which one is kept.
///
/// # Safety
/// `module` is the module being made.
unsafe fn add_type(
	module: *mut PyObject,
	cell: &Class,
	name: &CStr,
	(size, itemsize): (c_int, usize),
	flags: u64,
	slots: &mut [PyType_Slot],
) -> R<()> {
	if cell.get().is_none() {
		let qualified = format!("{}.{}\0", module_name(module), name.to_str().expect("ASCII"));
		// Python keeps the name for the type's life.
		let qualified: &'static str = Box::leak(qualified.into_boxed_str());
		let mut spec = PyType_Spec {
			name: qualified.as_ptr().cast(),
			basicsize: size,
			itemsize: itemsize as c_int,
			flags: (Py_TPFLAGS_DEFAULT as u64 | flags) as _,
			slots: slots.as_mut_ptr(),
		};
		// SAFETY: `spec` a valid spec.
		let class = unsafe { Obj::new(PyType_FromSpec(&mut spec)) }?;
		let _ = cell.set(Static(class));
	}
	let class = cell.get().expect("set above");
	// SAFETY: the caller's contract.
	match unsafe { PyModule_AddObjectRef(module, name.as_ptr(), class.ptr()) } {
		0 => Ok(()),
		_ => Err(Raised),
	}
}

fn module_name(module: *mut PyObject) -> String {
	// SAFETY: `module` a module.
	unsafe {
		let name = PyModule_GetName(module);
		CStr::from_ptr(name).to_string_lossy().into_owned()
	}
}

/// A slot of the module `PyModExport_` describes (PEP 793), as CPython 3.15 lays one out.
#[repr(C)]
struct Slot {
	id: u16,
	flags: u16,
	reserved: u32,
	value: SlotValue,
}

/// A slot's value, whose C union also holds a 64-bit integer, which widens it past a
/// pointer on a 32-bit target.
#[repr(C)]
union SlotValue {
	ptr: *mut c_void,
	_wide: u64,
}

const _: () = assert!(size_of::<Slot>() == 16, "CPython's PySlot is 16 bytes on every target");

/// The slots' IDs and flags, from CPython 3.15, which every later version keeps.
const MOD_ABI: u16 = 109;
const MOD_NAME: u16 = 100;
const MOD_METHODS: u16 = 103;
const MOD_EXEC: u16 = 85;
const MOD_MULTIPLE_INTERPRETERS: u16 = 86;
const SLOT_STATIC: u16 = 0x2;
const SLOT_INTPTR: u16 = 0x4;

/// The ABI a module was built for, which CPython checks before it runs any of it: one
/// built for its GIL alone fails to import in a free-threaded CPython, rather than crash.
#[repr(C)]
struct AbiInfo {
	major: u8,
	minor: u8,
	flags: u16,
	build: u32,
	abi: u32,
}

// SAFETY: plain data, never written.
unsafe impl Sync for AbiInfo {}

/// The stable ABI, for the GIL alone from 3.11.
static ABI: AbiInfo = AbiInfo {
	major: 1,
	minor: 0,
	flags: 0x1 | 0x2,
	build: 0x030b_0000,
	abi: 0x030b_0000,
};

/// The module `PyModExport_` returns, from CPython 3.15: its ABI, name, and functions, the
/// runtime's types, made as it executes, and that it loads in the main interpreter alone, as
/// its types are the process's.
pub struct Export([Slot; 6]);

// SAFETY: plain data Python only reads.
unsafe impl Sync for Export {}

impl Export {
	pub const fn new(name: &'static CStr, methods: *mut PyMethodDef) -> Self {
		const fn slot(id: u16, flags: u16, value: *mut c_void) -> Slot {
			Slot {
				id,
				flags,
				reserved: 0,
				value: SlotValue { ptr: value },
			}
		}
		Self([
			slot(MOD_ABI, SLOT_STATIC, (&raw const ABI).cast_mut().cast()),
			slot(MOD_NAME, SLOT_STATIC, name.as_ptr().cast_mut().cast()),
			slot(MOD_METHODS, SLOT_STATIC, methods.cast()),
			slot(MOD_EXEC, 0, exec as *mut c_void),
			slot(MOD_MULTIPLE_INTERPRETERS, SLOT_INTPTR, null_mut()),
			slot(0, 0, null_mut()),
		])
	}
}

/// The slots of the module `export` describes, whose executing sets the glue's `n`
/// `members` on their classes once `_register` names them.
///
/// # Safety
/// `members` is the glue's static table of `n` members.
pub unsafe fn export(export: &'static Export, members: *mut Member, n: usize) -> *mut c_void {
	let _ = INSTALL.set(Install(members, n));
	export.0.as_ptr().cast_mut().cast()
}

/// `Py_mod_exec`: add the runtime's types and functions to the module, beside the glue's.
unsafe extern "C" fn exec(module: *mut PyObject) -> c_int {
	// SAFETY: Python executes the module it made.
	match unsafe { runtime(module) } {
		Ok(()) => 0,
		Err(Raised) => -1,
	}
}

/// The module CPython before 3.15 makes from `PyInit_`.
static MODULE: Table<PyModuleDef, 1> = Table::new([PyModuleDef {
	m_base: PyModuleDef_HEAD_INIT,
	m_name: null(),
	m_doc: null(),
	m_size: -1,
	m_methods: null_mut(),
	m_slots: null_mut(),
	m_traverse: None,
	m_clear: None,
	m_free: None,
}]);

/// Make the extension module `name`, of the glue's `methods`, with the runtime's types
/// and functions beside them, as [`export`] describes it to a later CPython.
///
/// # Safety
/// Python calls the module's `PyInit_` with the GIL held, and `methods` and `members` are
/// the glue's static tables, of `n` members.
pub unsafe fn init(name: &'static CStr, methods: *mut PyMethodDef, members: *mut Member, n: usize) -> *mut PyObject {
	let _ = INSTALL.set(Install(members, n));
	// SAFETY: the caller's contract: the GIL guards the definition, which CPython writes.
	unsafe {
		let def = MODULE.ptr();
		(*def).m_name = name.as_ptr();
		(*def).m_methods = methods;
		let Ok(module) = Obj::new(PyModule_Create(def)) else {
			return null_mut();
		};
		match runtime(module.ptr()) {
			Ok(()) => module.into_ptr(),
			Err(Raised) => null_mut(),
		}
	}
}

/// Add the runtime's types and functions to `module`, made with the first module.
///
/// # Safety
/// `module` is the module being made.
unsafe fn runtime(module: *mut PyObject) -> R<()> {
	// SAFETY: as above.
	unsafe {
		if PyModule_AddFunctions(module, REGISTER.ptr()) != 0 {
			return Err(Raised);
		}
		let base = (Py_TPFLAGS_BASETYPE | Py_TPFLAGS_DISALLOW_INSTANTIATION) as u64;
		add_type(module, &OBJECT, c"Object", (basicsize::<Handle>(), 0), base, &mut [
			slot(Py_tp_dealloc, handle_dealloc as *mut c_void),
			slot(Py_tp_members, OBJECT_MEMBERS.ptr().cast()),
			slot(
				Py_tp_doc,
				c"An object owning a Rust value's handle, freed once the last reference to it goes.".as_ptr().cast_mut().cast(),
			),
			slot(0, null_mut()),
		])?;
		add_type(module, &REF, c"Borrow", (basicsize::<Reference>(), 0), base, &mut [
			slot(Py_tp_dealloc, reference_dealloc as *mut c_void),
			slot(Py_tp_members, OBJECT_MEMBERS.ptr().cast()),
			slot(
				Py_tp_doc,
				c"A borrow of a Rust value, which Rust checks on each use.".as_ptr().cast_mut().cast(),
			),
			slot(0, null_mut()),
		])?;
		// Its items are a value's bytes, past its data.
		add_type(module, &VALUE_BASE, c"Value", (value_size(), 1), base, &mut [
			slot(Py_tp_dealloc, value_dealloc as *mut c_void),
			slot(Py_tp_members, VALUE_MEMBERS.ptr().cast()),
			slot(
				Py_tp_doc,
				c"A Rust `Copy` value's bytes, which only Rust makes or reads.".as_ptr().cast_mut().cast(),
			),
			slot(0, null_mut()),
		])?;
		add_type(module, &FUTURE, c"Future", (basicsize::<Future>(), 0), base, &mut [
			slot(Py_tp_dealloc, future_dealloc as *mut c_void),
			slot(Py_tp_methods, FUTURE_METHODS.ptr().cast()),
			slot(0, null_mut()),
		])?;
		add_type(module, &QUEUE, c"Queue", (basicsize::<QueueObj>(), 0), 0, &mut [
			slot(Py_tp_new, queue_new as *mut c_void),
			slot(Py_tp_dealloc, queue_dealloc as *mut c_void),
			slot(Py_tp_methods, QUEUE_METHODS.ptr().cast()),
			slot(0, null_mut()),
		])?;
		add_type(module, &NODE, c"Node", (basicsize::<NodeObj>(), 0), 0, &mut [
			slot(Py_tp_new, node_new as *mut c_void),
			slot(Py_tp_dealloc, node_obj_dealloc as *mut c_void),
			slot(Py_tp_methods, NODE_METHODS.ptr().cast()),
			slot(0, null_mut()),
		])?;
		add_type(
			module,
			&RETURNED,
			c"Returned",
			(basicsize::<ReturnedObj>(), 0),
			Py_TPFLAGS_DISALLOW_INSTANTIATION as u64,
			&mut [
				slot(Py_tp_dealloc, returned_dealloc as *mut c_void),
				slot(Py_tp_methods, RETURNED_METHODS.ptr().cast()),
				slot(0, null_mut()),
			],
		)?;
		let bytes_slots = &mut [
			slot(Py_bf_getbuffer, bytes_getbuffer as *mut c_void),
			slot(Py_tp_dealloc, bytes_dealloc as *mut c_void),
			slot(0, null_mut()),
		];
		let bytes = (basicsize::<Bytes>(), 0);
		add_type(module, &BYTES, c"Bytes", bytes, Py_TPFLAGS_DISALLOW_INSTANTIATION as u64, bytes_slots)?;
		let lent_slots = &mut [
			slot(Py_bf_getbuffer, lent_getbuffer as *mut c_void),
			slot(Py_bf_releasebuffer, lent_releasebuffer as *mut c_void),
			slot(Py_tp_dealloc, lent_dealloc as *mut c_void),
			slot(0, null_mut()),
		];
		let lent = (basicsize::<Lent>(), 0);
		add_type(module, &LENT, c"Lent", lent, Py_TPFLAGS_DISALLOW_INSTANTIATION as u64, lent_slots)?;
		if PENDING.get().is_none() {
			// A plain `object()`, which nothing else is.
			let pending = Obj::new(PyObject_CallObject((&raw mut PyBaseObject_Type).cast(), null_mut()))?;
			let _ = PENDING.set(Static(pending));
		}
		if PyModule_AddObjectRef(module, c"PENDING".as_ptr(), PENDING.get().expect("set above").ptr()) != 0 {
			return Err(Raised);
		}
		if GET_RUNNING_LOOP.get().is_none() {
			let asyncio = Obj::new(PyImport_ImportModule(c"asyncio".as_ptr()))?;
			let get = Obj::new(PyObject_GetAttrString(asyncio.ptr(), c"_get_running_loop".as_ptr()))?;
			let _ = GET_RUNNING_LOOP.set(Static(get));
		}
		if ARRAY.get().is_none() {
			arrays()?;
		}
	}
	Ok(())
}

/// The spec's basic size of `Value`, whose header varies in size by its items.
const fn value_size() -> c_int {
	(VALUE_DATA + size_of::<ValueHead>()) as c_int
}

const fn slot(slot: c_int, pfunc: *mut c_void) -> PyType_Slot {
	PyType_Slot { slot, pfunc }
}

/// Component bytes for the path the caller keeps alive through this call.
pub fn path_components(obj: *mut PyObject, s: &mut Scope) -> R<Obj> {
	let buf = path_in(obj, s)?;
	// SAFETY: the encoded path is held by the caller's scope.
	let held = unsafe { buf.hold_path("PathKey") };
	lent_bytes(rt::Buf::view(&components(held.path())))
}

/// Preserve spelling and decode the comparison key before releasing Rust's buffer.
pub fn path_key(buf: rt::Buf, make: usize) -> R<Obj> {
	// SAFETY: Rust returned a valid path. A view leaves ownership with path_out.
	let held = unsafe { rt::Buf::view(buf.bytes("PathKey")).hold_path("PathKey") };
	let encoded = components(held.path());
	call_py(ty(make), vec![path_out(buf), lent_bytes(rt::Buf::view(&encoded))])
}

pub fn key_bytes(buf: rt::Buf) -> R<Obj> {
	let result = lent_bytes(buf);
	// SAFETY: Rust returned this buffer and the copy no longer borrows it.
	unsafe { buf.free() };
	result
}

pub fn key_input(obj: *mut PyObject, s: &mut Scope) -> R<rt::Buf> {
	// SAFETY: a live Python object on the attached thread.
	if unsafe { PyBytes_Check(obj) } == 0 {
		return type_error("expected immutable bytes");
	}
	bytes_in(obj, s, false)
}
