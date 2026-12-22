//! The runtime the Python glue's extension functions share: the conversions between
//! Python's values and Rust's, the handles objects own, and the queue a future's and a
//! waker's wakes reach the event loop through.
//!
//! A thread is attached while it may touch Python: it holds the GIL, as a call from Python
//! does. The glue is attached only while it touches Python: it parses a call's arguments
//! attached, detaches for the call itself, with every check and move of its arguments, so
//! Rust may call Python back from any thread, as a lent closure or a trait method, while the
//! caller waits, and makes what it returned Python's attached again. No code of the API runs
//! attached but what `CallClass` proves waits on nothing: a value parsed or returned is
//! moved, never cloned, compared, or dropped. A wake never attaches: it queues a token and writes a byte to a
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

/// What a call may do while other threads wait on the GIL, as rust2-ffi's `CallClass` says.
#[derive(Clone, Copy)]
pub enum Region {
	/// Anything, so it is made detached.
	Open,
	/// Wait, but call nothing of Python's.
	Quiet,
	/// Neither, so it keeps the GIL.
	Bounded,
}

/// A function Python calls.
pub struct Call {
	/// Its Python name, which a wrong call's error and a failed check's name it by.
	pub name: &'static str,
	/// Its parameters' names, in order after its `self` if it is a method.
	pub names: &'static [&'static str],
	pub region: Region,
}

/// The arguments of a call, one for each of its [`Call::names`], live until it returns.
pub struct Args {
	/// Its `self`, if it is a method.
	pub this: *mut PyObject,
	args: *const *mut PyObject,
}

impl Args {
	/// Argument `n`, after any `self`.
	///
	/// # Safety
	/// The call has more than `n` parameters.
	#[inline(always)]
	pub unsafe fn at(&self, n: usize) -> *mut PyObject {
		// SAFETY: the caller's contract; [`entered`] counted them.
		unsafe { *self.args.add(n) }
	}
}

/// Run `then` with the arguments of a call of the function `of` describes: `n` positional
/// ones at `a`, then one for each name in `kw`. A wrong call raises as Python raises for a
/// `def` with these parameters.
///
/// # Safety
/// `a` points at `n` live objects, then one for each name in `kw`, a tuple of `str` or null.
#[inline]
pub unsafe fn entered(
	of: &'static Call,
	this: *mut PyObject,
	a: *const *mut PyObject,
	n: Py_ssize_t,
	kw: *mut PyObject,
	then: impl FnOnce(&Args) -> R<Obj>,
) -> *mut PyObject {
	let mut out: Vec<*mut PyObject>;
	let mut args = a;
	// Every argument by position, as most calls pass them, is read where the caller put it.
	if !kw.is_null() || n as usize != of.names.len() {
		out = vec![null_mut(); of.names.len()];
		// SAFETY: the caller's contract.
		if unsafe { named(&mut out, usize::from(!this.is_null()), a, n as usize, kw, of) }.is_err() {
			return null_mut();
		}
		args = out.as_ptr();
	}
	match then(&Args { this, args }) {
		Ok(obj) => obj.into_ptr(),
		Err(Raised) => null_mut(),
	}
}

/// Make a call of the function `of` describes, which every extension function that passes and
/// returns the same types shares: `parse` reads its arguments, holding in a [`Held`] what the
/// call must outlive; `body` makes the call, or fails a check, having moved nothing; and
/// `lower` makes the result Python's.
///
/// # Safety
/// As [`entered`]'s.
#[allow(improper_ctypes_definitions, reason = "only the glue calls it: `C` so no panic leaves it")]
pub unsafe extern "C" fn run<A, T>(
	of: &'static Call,
	this: *mut PyObject,
	a: *const *mut PyObject,
	n: Py_ssize_t,
	kw: *mut PyObject,
	parse: fn(&Args, &mut Held) -> R<A>,
	body: fn(A, &'static str) -> Result<T, rt::Status>,
	lower: fn(T, &Args) -> R<Obj>,
) -> *mut PyObject {
	// SAFETY: the caller's contract.
	unsafe {
		entered(of, this, a, n, kw, |args| {
			let mut held = Held::default();
			let parsed = parse(args, &mut held)?;
			let detached = enter(of.region, held.indirect);
			let result = body(parsed, of.name);
			detached.leave();
			match result {
				Ok(result) => lower(result, args),
				Err(status) => Err(failed(status, of.name)),
			}
		})
	}
}

/// [`run`], of one whose `body` makes a future of a `T`, which `finish`, given it, ends:
/// polled at once unless `eager`, as [`start`] says.
///
/// # Safety
/// As [`entered`]'s, and `body` returns a new future that `finish` ends.
#[allow(improper_ctypes_definitions, reason = "as `run`")]
pub unsafe extern "C" fn spawn<A, T>(
	of: &'static Call,
	this: *mut PyObject,
	a: *const *mut PyObject,
	n: Py_ssize_t,
	kw: *mut PyObject,
	parse: fn(&Args, &mut Held) -> R<A>,
	body: fn(A, &'static str, Finish<T>) -> Result<*mut rt::Future, rt::Status>,
	lower: fn(T) -> R<Obj>,
	eager: bool,
) -> *mut PyObject {
	// SAFETY: the caller's contract.
	unsafe {
		entered(of, this, a, n, kw, |args| {
			let mut held = Held::default();
			let parsed = parse(args, &mut held)?;
			let detached = enter(of.region, held.indirect);
			let result = body(parsed, of.name, finish::<T>);
			detached.leave();
			match result {
				Ok(raw) => start(raw, lower, of.name, held, eager),
				Err(status) => Err(failed(status, of.name)),
			}
		})
	}
}

/// A call into the API being made, detached or not: a panic of it aborts here, so nothing
/// unwinds past it unattached.
#[must_use]
struct Entered(Option<Detached>);

/// Enter a call of `region`, one of whose borrows is `indirect`, whose check the region does
/// not cover.
#[inline(never)]
fn enter(region: Region, indirect: bool) -> Entered {
	Entered(match region {
		// One the build runs the proven bodies of.
		Region::Bounded if crate::PROVEN && !indirect => None,
		Region::Quiet => Some(Detached::new(!indirect)),
		Region::Open | Region::Bounded => Some(Detached::new(false)),
	})
}

impl Entered {
	#[inline(never)]
	fn leave(mut self) {
		if let Some(detached) = self.0.take() {
			detached.attach();
		}
		std::mem::forget(self);
	}
}

impl Drop for Entered {
	#[cold]
	#[inline(never)]
	fn drop(&mut self) {
		std::process::abort();
	}
}

/// [`entered`]'s arguments into `out`, after a method's `self`, `skip` of them.
#[cold]
#[inline(never)]
unsafe fn named(
	out: &mut [*mut PyObject],
	skip: usize,
	a: *const *mut PyObject,
	n: usize,
	kw: *mut PyObject,
	of: &Call,
) -> R<()> {
	let Call { name, names, .. } = of;
	if n > names.len() {
		let (takes, given) = (names.len() + skip, n + skip);
		let s = if takes == 1 { "" } else { "s" };
		let was = if given == 1 { "was" } else { "were" };
		return type_error(&format!("{name}() takes {takes} positional argument{s} but {given} {was} given"));
	}
	// SAFETY: the caller's contract; `a` may be null when it points at nothing.
	unsafe {
		if n != 0 {
			out[..n].copy_from_slice(std::slice::from_raw_parts(a, n));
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
				if !out[p].is_null() {
					return type_error(&format!("{name}() got multiple values for argument '{key}'"));
				}
				out[p] = *a.add(n + k as usize);
			}
		}
	}
	let missing: Vec<String> = names
		.iter()
		.zip(out.iter())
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
	Ok(())
}

/// Call into the API detached, the GIL released, so Rust may call Python back from any
/// thread while this one waits, then resume what it woke on this thread's loop.
#[inline]
pub fn call<T>(f: impl FnOnce() -> T) -> T {
	let detached = enter(Region::Open, false);
	let result = f();
	detached.leave();
	result
}

/// This thread while a call into the API runs.
struct Detached {
	state: *mut PyThreadState,
	/// The loop an outer call runs on, as [`RUNNING`] held it.
	outer: usize,
}

impl Detached {
	/// Detach. Out of line, as [`Self::attach`] is, so an extension function carries only the
	/// two calls.
	#[inline(never)]
	fn new(no_foreign_callback: bool) -> Self {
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
		Self { state, outer }
	}

	#[inline(never)]
	fn attach(self) {
		// SAFETY: `new` released it on this thread.
		unsafe { PyEval_RestoreThread(self.state) };
		RUNNING.set(self.outer);
		// First, as a drain it queues at once may be one to resume.
		if rt::Thread::made() {
			drains();
		}
		if !RESUMES.with_borrow(Vec::is_empty) {
			resume();
		}
	}
}

/// The event loop running here, forgetting what waited once none runs: [`call`]'s branch for
/// a thread something waits on a loop from.
#[cold]
fn waited_loop() -> usize {
	let running = running_loop();
	if running == 0 {
		// Until a loop polls or takes here again, which it does once it runs.
		WAITS.take();
	}
	running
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

/// What a call holds of its arguments until it returns: a reference to each object nested in
/// one, whose handle it reads, and each lent handle and borrow, whose lend outlives it. Inline,
/// as a call holds few, so holding one allocates nothing.
#[derive(Default)]
pub struct Held {
	holds: std::mem::ManuallyDrop<smallvec::SmallVec<[Hold; 2]>>,
	/// Whether a borrow the call passes costs more to check than an owned handle does, as
	/// `rt::Ref::is_direct` says.
	indirect: bool,
}

impl Drop for Held {
	#[inline]
	fn drop(&mut self) {
		// `started` may have emptied a list that spilled to the heap.
		if !self.holds.is_empty() || self.holds.spilled() {
			// SAFETY: once, as it drops.
			unsafe { release_all(&mut self.holds) };
		}
	}
}

/// Drop `holds`, out of line, as most calls hold nothing.
///
/// # Safety
/// Nothing uses it again.
#[inline(never)]
unsafe fn release_all(holds: &mut std::mem::ManuallyDrop<smallvec::SmallVec<[Hold; 2]>>) {
	// SAFETY: the caller's contract.
	unsafe { std::mem::ManuallyDrop::drop(holds) };
}

struct Hold {
	obj: Obj,
	/// Whether `obj` is a `Holdable` whose lend this holds.
	lent: bool,
}

impl Held {
	/// Keep `obj`, an object nested in an argument, returning it borrowed.
	fn keep(&mut self, obj: Obj) -> *mut PyObject {
		let ptr = obj.ptr();
		self.holds.push(Hold { obj, lent: false });
		ptr
	}

	/// Hold `obj` too, unless what lent it ended.
	///
	/// # Safety
	/// `obj` is live, and of a class that subclasses `Object` or `Ref`.
	unsafe fn lend(&mut self, obj: *mut PyObject) -> R<()> {
		// SAFETY: the caller's contract. Each field is read through the pointer, as `weakref`
		// may write the weak list beside them meanwhile.
		unsafe {
			let head = holdable(obj);
			if !(*head).lend.hold() {
				return value_error(&format!("{} is closed", type_name(ty((*head).index))));
			}
			let obj = Obj::borrowed(obj);
			self.holds.push(Hold { obj, lent: true });
		}
		Ok(())
	}
}

impl Drop for Hold {
	fn drop(&mut self) {
		if self.lent {
			// SAFETY: a lent object this holds.
			unsafe { aside(|| release(self.obj.ptr())) };
		}
	}
}

/// The objects Rust lends a callback, each ended once the callback returns.
#[derive(Default)]
pub struct Lends(smallvec::SmallVec<[Obj; 2]>);

impl Drop for Lends {
	fn drop(&mut self) {
		for lent in &self.0 {
			// SAFETY: an object [`lent_ref`] made.
			unsafe { end(lent.ptr()) };
		}
	}
}

/// Raise the `status` a check of the call of `what` failed with: Rust moved nothing out.
#[cold]
#[inline(never)]
fn failed(status: rt::Status, what: &str) -> Raised {
	let mut message = format!("{what}: {}", status.message());
	if let Some(holder) = status.holder() {
		message = format!("{message} by {}", holder.to_string_lossy());
	}
	// A value moved out or outlived is as a closed one, and any other check is a misuse.
	// SAFETY: static exception types.
	let exc = match status {
		rt::Status::Moved | rt::Status::Outlived => unsafe { PyExc_ValueError },
		_ => unsafe { PyExc_RuntimeError },
	};
	match raise::<()>(exc, &message) {
		Ok(()) => unreachable!("raised"),
		Err(raised) => raised,
	}
}

/// Run `f` with the exception set, if one is, kept aside while it may run Python, and put back
/// after.
///
/// # Safety
/// The thread is attached.
unsafe fn aside(f: impl FnOnce()) {
	// SAFETY: the caller's contract.
	unsafe {
		let (mut kind, mut value, mut trace) = (null_mut(), null_mut(), null_mut());
		PyErr_Fetch(&mut kind, &mut value, &mut trace);
		f();
		PyErr_Restore(kind, value, trace);
	}
}

/// A parameter a call only reads for its length: a value it parsed, or a borrow of one Rust
/// holds.
pub enum View<V, L> {
	Value(V),
	Loan(L),
}

/// What the generated Python registers: the classes, by the index the glue names each with,
/// the runtime's then the API's, and the plain enums' members, each read once.
struct Registry {
	types: Box<[Obj]>,
	members: Box<[OnceLock<Vec<(i64, Obj)>>]>,
	/// Where each class of [`Fields`] keeps them.
	layouts: Box<[OnceLock<Layout>]>,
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
			layouts: args.iter().map(|_| OnceLock::new()).collect(),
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
					(*class, def.ml_name, call_py(wrap, [f]).map_or(null_mut(), Obj::into_ptr))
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

/// The value the `Mut` `obj` holds, which a call takes `&mut`.
pub fn mut_value(obj: *mut PyObject, index: usize) -> R<Obj> {
	field(obj, index, &VALUE)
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

/// The attribute `key` of `obj`.
pub fn attr(obj: *mut PyObject, key: &Key) -> R<Obj> {
	// SAFETY: the thread is attached, and `obj` is live.
	unsafe { Obj::new(PyObject_GetAttr(obj, key.get()?)) }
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

/// A `NonZero<T>`, from the runtime's `NonZero`, whose integer `read` reads: one made
/// bypassing its constructor, which checks it, raises `ValueError` for a zero still.
pub fn nonzero_in<T, N>(
	obj: *mut PyObject,
	read: fn(*mut PyObject) -> R<T>,
	of: fn(T) -> Option<N>,
) -> R<N> {
	check(obj, T_NONZERO)?;
	match of(read(obj)?) {
		Some(value) => Ok(value),
		None => value_error("a NonZero is zero"),
	}
}

/// The runtime's `NonZero` of a nonzero `int` Rust returned, made by `int`'s own
/// constructor, which skips `NonZero`'s Python `__new__`, whose check a `NonZero<T>` passes.
pub fn nonzero_out(int: R<Obj>) -> R<Obj> {
	subclassed(int, &raw mut PyLong_Type, T_NONZERO)
}

/// `value`, a `base`, as the class registered at `index`, which subclasses it, made by the
/// base's own constructor, which copies it and skips the subclass's Python `__new__`.
fn subclassed(value: R<Obj>, base: *mut PyTypeObject, index: usize) -> R<Obj> {
	let args = tuple([value])?;
	// SAFETY: the thread is attached; a builtin's `tp_new` takes a subclass and, as `int(x)`
	// does, its arguments.
	unsafe {
		let new: newfunc = std::mem::transmute(PyType_GetSlot(base, Py_tp_new));
		Obj::new(new(ty(index).cast(), args.ptr(), null_mut()))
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
pub fn u128_in(obj: *mut PyObject) -> R<u128> {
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
		Ok(u128::from(hi) << 64 | u128::from(lo))
	}
}

pub fn u128_out(value: u128) -> R<Obj> {
	let (lo, hi) = (uint_out(value as u64)?, (value >> 64) as u64);
	if hi == 0 {
		return Ok(lo);
	}
	// SAFETY: the thread is attached, and each operand is live.
	unsafe {
		let high = Obj::new(PyNumber_Lshift(uint_out(hi)?.ptr(), uint_out(64)?.ptr()))?;
		Obj::new(PyNumber_Or(high.ptr(), lo.ptr()))
	}
}

/// An `i128`, from any `int` or object with `__index__` in its range.
pub fn i128_in(obj: *mut PyObject) -> R<i128> {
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
		Ok(i128::from(hi) << 64 | i128::from(lo))
	}
}

pub fn i128_out(value: i128) -> R<Obj> {
	let lo = value as u64;
	match (value >> 64) as i64 {
		0 => uint_out(lo),
		-1 if (lo as i64) < 0 => int_out(lo as i64),
		hi => {
			// SAFETY: the thread is attached, and each operand is live; `|` of a negative
			// int takes its two's complement, so the low bits are `lo`.
			unsafe {
				let high = Obj::new(PyNumber_Lshift(int_out(hi)?.ptr(), uint_out(64)?.ptr()))?;
				Obj::new(PyNumber_Or(high.ptr(), uint_out(lo)?.ptr()))
			}
		}
	}
}

/// A `[T; N]`'s items, which `list` read, raising `ValueError` unless there are `N`.
pub fn sized<T, const N: usize>(list: R<Vec<T>>) -> R<[T; N]> {
	let list = counted(list, N)?;
	Ok(<[T; N]>::try_from(list).unwrap_or_else(|_| unreachable!("just counted")))
}

/// An array's `n` items, as [`sized`] checks them, which the call makes the array.
pub fn counted<T>(list: R<Vec<T>>, n: usize) -> R<Vec<T>> {
	let list = list?;
	match list.len() == n {
		true => Ok(list),
		false => value_error(&format!("expected an array of {n} items, got {}", list.len())),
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
pub fn char_in(obj: *mut PyObject) -> R<char> {
	// SAFETY: the thread is attached, and `obj` is live.
	unsafe {
		if !is(obj, T_SCALAR) || PyUnicode_GetLength(obj) != 1 {
			return expected(obj, T_SCALAR);
		}
		match char::from_u32(PyUnicode_ReadChar(obj, 0)) {
			Some(char) => Ok(char),
			None => value_error("a surrogate is no Rust char"),
		}
	}
}

pub fn char_out(char: char) -> R<Obj> {
	// SAFETY: the thread is attached.
	let text = unsafe { Obj::new(PyUnicode_FromOrdinal(u32::from(char) as c_int)) };
	subclassed(text, &raw mut PyUnicode_Type, T_SCALAR)
}

/// The runtime's `Str`'s UTF-8, which Python caches in the string, so it lives as long as
/// `obj`: the caller keeps `obj` for the call. CPython's UTF-8 of a `str` is UTF-8, raising
/// for a lone surrogate in one made bypassing `Str`'s constructor, so nothing scans it.
pub fn str_in<'a>(obj: *mut PyObject) -> R<&'a str> {
	check(obj, T_STR)?;
	utf8(obj)
}

/// [`str_in`]'s text as Rust's own.
pub fn string_in(obj: *mut PyObject) -> R<String> {
	str_in(obj).map(str::to_owned)
}

static STATIC_VALUE: Key = Key::new(c"_value");

/// Only the explicit wrappers opt in to permanent storage.
pub fn static_str(obj: *mut PyObject) -> R<String> {
	string_in(field(obj, T_STATIC_STR, &STATIC_VALUE)?.ptr())
}

pub fn static_bytes(obj: *mut PyObject) -> R<Vec<u8>> {
	vec_in(field(obj, T_STATIC_BYTES, &STATIC_VALUE)?.ptr())
}

/// Any `str`'s text, as an awaitable produces or raises and a closure returns, which Python
/// hands back rather than passing to a call.
pub fn text_in(obj: *mut PyObject) -> R<String> {
	utf8(obj).map(str::to_owned)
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

/// The runtime's `Str` of `text`.
pub fn str_out(text: &str) -> R<Obj> {
	subclassed(text_out(text), &raw mut PyUnicode_Type, T_STR)
}

/// A `str` of `text`: text Python reads alone, as an object's `__str__` and `__repr__` are.
pub fn text_out(text: &str) -> R<Obj> {
	// SAFETY: the thread is attached.
	unsafe { Obj::new(PyUnicode_FromStringAndSize(text.as_ptr().cast(), text.len() as Py_ssize_t)) }
}

/// Bytes a call reads: in place where nothing changes them, as another thread could write
/// any other buffer while the call runs without the GIL.
pub enum BytesIn<'a> {
	/// A `bytes`', which the caller keeps for the call.
	Borrowed(&'a [u8]),
	/// Rust's own, shared, since releasing the view of them mid-call could free them.
	Shared(bytes::Bytes),
	/// A copy of any other buffer's.
	Copied(Vec<u8>),
}

impl std::ops::Deref for BytesIn<'_> {
	type Target = [u8];

	fn deref(&self) -> &[u8] {
		match self {
			Self::Borrowed(bytes) => bytes,
			Self::Shared(bytes) => bytes,
			Self::Copied(bytes) => bytes,
		}
	}
}

/// The bytes of `bytes`, or of a `memoryview` of Rust's, read in place, or of any other
/// object with the buffer protocol, such as a `bytearray`, copied.
pub fn bytes_in<'a>(obj: *mut PyObject) -> R<BytesIn<'a>> {
	// SAFETY: the thread is attached, and `obj` is live.
	unsafe {
		if PyBytes_Check(obj) != 0 {
			return Ok(BytesIn::Borrowed(bytes_of_py(obj)?));
		}
		// SAFETY: `Py_buffer` is plain data, which the call fills. Its format, which a
		// `memoryview` passes on, marks Rust's bytes.
		let mut view: Py_buffer = std::mem::zeroed();
		if PyObject_GetBuffer(obj, &mut view, PyBUF_FORMAT | PyBUF_ND) != 0 {
			return Err(Raised);
		}
		// The GIL keeps every Python writer out.
		let bytes = match view.len {
			0 => &[],
			len => std::slice::from_raw_parts(view.buf.cast_const().cast::<u8>(), len as usize),
		};
		let read = match std::ptr::eq(view.format, RUST_FORMAT.as_ptr()) {
			true => BytesIn::Shared((*bytes_of(view.internal.cast())).bytes.slice_ref(bytes)),
			false => BytesIn::Copied(bytes.to_vec()),
		};
		PyBuffer_Release(&mut view);
		Ok(read)
	}
}

/// The bytes of `obj`, a `bytes`, which never change while it lives.
///
/// # Safety
/// The thread is attached, and `obj` a live `bytes`, which outlives `'a`.
unsafe fn bytes_of_py<'a>(obj: *mut PyObject) -> R<&'a [u8]> {
	let mut ptr: *mut c_char = null_mut();
	let mut len = 0;
	// SAFETY: the caller's contract; CPython's bytes pointer is never null.
	unsafe {
		if PyBytes_AsStringAndSize(obj, &mut ptr, &mut len) != 0 {
			return Err(Raised);
		}
		Ok(std::slice::from_raw_parts(ptr.cast_const().cast(), len as usize))
	}
}

/// [`bytes_in`]'s bytes as Rust's own.
pub fn vec_in(obj: *mut PyObject) -> R<Vec<u8>> {
	Ok(match bytes_in(obj)? {
		BytesIn::Borrowed(bytes) => bytes.to_vec(),
		BytesIn::Shared(bytes) => bytes.into(),
		BytesIn::Copied(bytes) => bytes,
	})
}

/// [`bytes_in`]'s bytes as a `Bytes`, sharing Rust's.
pub fn shared_in(obj: *mut PyObject) -> R<bytes::Bytes> {
	Ok(match bytes_in(obj)? {
		BytesIn::Borrowed(bytes) => bytes::Bytes::copy_from_slice(bytes),
		BytesIn::Shared(bytes) => bytes,
		BytesIn::Copied(bytes) => bytes.into(),
	})
}

/// The format of a view of Rust's bytes: unsigned bytes, at an address no other exporter
/// uses, which marks them, its `internal` then their owner.
static RUST_FORMAT: [c_char; 2] = [b'B' as c_char, 0];

/// Bytes Rust returned, as a read-only `memoryview` that lends them without a copy until
/// it and every view of it are released.
pub fn bytes_out(bytes: bytes::Bytes) -> R<Obj> {
	// SAFETY: the thread is attached, and the owner type's slots are this module's.
	unsafe {
		let owner = Obj::new(PyType_GenericAlloc(BYTES.get().expect("loaded").ptr().cast(), 0))?;
		std::ptr::write(&raw mut (*bytes_of(owner.ptr())).bytes, bytes);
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

/// An `array.array` of one zero of each of [`NUMBERS`], which [`block_out`] repeats.
static ARRAYS: OnceLock<Vec<Static>> = OnceLock::new();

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
pub fn block_in<T: Number>(obj: *mut PyObject) -> R<Vec<T>> {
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
		Ok(items)
	}
}

/// Numbers Rust returned, as an `array.array` of their typecode, filled in one copy.
pub fn block_out<T: Number>(items: &[T]) -> R<Obj> {
	let index = NUMBERS.iter().position(|(code, _)| *code == T::CODE).expect("each number is listed");
	// SAFETY: a number holds no padding.
	unsafe { array_of(index, items.len(), items.as_ptr().cast(), size_of_val(items)) }
}

static FROMBYTES: Key = Key::new(c"frombytes");

/// An `array.array` of the typecode at `index` of [`NUMBERS`] and `len` items, the `size` bytes
/// at `items`. The stable ABI makes no array without writing its storage, so a short one is a
/// cached array of one repeated, then filled through its buffer, and a long one grows from
/// empty by `frombytes`: two more calls, which cost less than writing it twice from about
/// 11 KB (measured on aarch64 with CPython 3.14).
///
/// # Safety
/// `items` points at `size` bytes, `len` items' of that typecode.
unsafe fn array_of(index: usize, len: usize, items: *const u8, size: usize) -> R<Obj> {
	let one = &ARRAYS.get().expect("loaded")[index];
	let long = size >= 16 << 10;
	// SAFETY: the thread is attached, nothing else holds the new array, and the view of `items`
	// is dropped before the call returns, kept by nothing `frombytes` runs.
	unsafe {
		let out = Obj::new(PySequence_Repeat(one.ptr(), if long { 0 } else { len as Py_ssize_t }))?;
		if long {
			let view = PyMemoryView_FromMemory(items.cast_mut().cast(), size as Py_ssize_t, PyBUF_READ);
			call_method(out.ptr(), &FROMBYTES, [Obj::new(view)])?;
		} else if size > 0 {
			let mut view: Py_buffer = std::mem::zeroed();
			if PyObject_GetBuffer(out.ptr(), &mut view, PyBUF_WRITABLE) != 0 {
				return Err(Raised);
			}
			assert_eq!(view.len as usize, size, "an array of {len} items");
			// SAFETY: as long as the bytes, and apart from them.
			std::ptr::copy_nonoverlapping(items, view.buf.cast::<u8>(), size);
			PyBuffer_Release(&mut view);
		}
		Ok(out)
	}
}

/// Make each of [`ARRAYS`], failing unless each number's typecode is exactly as wide.
unsafe fn arrays() -> R<()> {
	// SAFETY: the thread is attached.
	unsafe {
		let module = Obj::new(PyImport_ImportModule(c"array".as_ptr()))?;
		let array = Obj::new(PyObject_GetAttrString(module.ptr(), c"array".as_ptr()))?;
		let mut arrays = Vec::new();
		for &(code, size) in NUMBERS {
			let zero = tuple([int_out(0)]);
			let one = call_py(array.ptr(), [Obj::new(PyUnicode_FromString(code.as_ptr())), zero])?;
			let width = Obj::new(PyObject_GetAttrString(one.ptr(), c"itemsize".as_ptr()))?;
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
			arrays.push(Static(one));
		}
		let _ = ARRAYS.set(arrays);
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
		let bytes = bytes_of_py(obj)?;
		match <[u8; N]>::try_from(bytes) {
			Ok(items) => Ok(items),
			Err(_) => value_error(&format!("{} bytes, not {N}", bytes.len())),
		}
	}
}

/// A `[u8; N]` as its class, `bytes` of exactly `N`, registered at `index`.
pub fn array_out(items: &[u8], index: usize) -> R<Obj> {
	call_py(ty(index), [lent_bytes(items)])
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
	// `value_out` made of a `T`, which its class always holds.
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
	// the object is `size_of::<T>()` of them past its header. A class Python code defines
	// allocates by `PyType_GenericAlloc`, whatever its bases do.
	unsafe {
		let obj = Obj::new(PyType_GenericAlloc(class.cast(), size_of::<T>() as Py_ssize_t))?;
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

/// A `bytes` of `bytes`, such as those Rust lends a callback for its call.
pub fn lent_bytes(bytes: &[u8]) -> R<Obj> {
	// SAFETY: the thread is attached.
	unsafe { Obj::new(PyBytes_FromStringAndSize(bytes.as_ptr().cast(), bytes.len() as Py_ssize_t)) }
}

/// A path, from a `str`, `bytes`, or `os.PathLike`, as `os.fsencode` encodes it, so a name a
/// Unix path holds that is not UTF-8 crosses as it came, and so does a NUL, which a Rust path
/// holds and `PyUnicode_FSConverter` refuses.
pub fn path_in(obj: *mut PyObject) -> R<std::path::PathBuf> {
	// SAFETY: the thread is attached, and `obj` is live; each call returns a new reference.
	unsafe {
		let path = Obj::new(PyOS_FSPath(obj))?;
		let encoded = match PyBytes_Check(path.ptr()) != 0 {
			true => path,
			false => Obj::new(PyUnicode_EncodeFSDefault(path.ptr()))?,
		};
		path_of(bytes_of_py(encoded.ptr())?)
	}
}

#[cfg(unix)]
fn path_of(bytes: &[u8]) -> R<std::path::PathBuf> {
	Ok(<std::ffi::OsStr as std::os::unix::ffi::OsStrExt>::from_bytes(bytes).into())
}

/// The path of Windows' file system encoding, which passes a surrogate through, but a lead and
/// a trail written apart are no path, which WTF-8 writes as the scalar they make.
#[cfg(windows)]
fn path_of(bytes: &[u8]) -> R<std::path::PathBuf> {
	match std::str::from_utf8(bytes) {
		Ok(text) => Ok(text.into()),
		Err(_) => match rt::wtf8(bytes) {
			Some(units) => Ok(<std::ffi::OsString as std::os::windows::ffi::OsStringExt>::from_wide(&units).into()),
			None => value_error("a str with a surrogate pair apart is no Windows path"),
		},
	}
}

/// A path Rust returned, as a `str` `os.fsdecode` decodes.
pub fn path_out(path: &std::path::Path) -> R<Obj> {
	let bytes = path.as_os_str().as_encoded_bytes();
	// SAFETY: the thread is attached.
	unsafe { Obj::new(PyUnicode_DecodeFSDefaultAndSize(bytes.as_ptr().cast(), bytes.len() as Py_ssize_t)) }
}

/// A `Duration`, from the runtime's `Duration`: seconds a `u64` holds, and nanoseconds below
/// a billion, else `OverflowError` or `ValueError`.
pub fn duration_in(obj: *mut PyObject) -> R<std::time::Duration> {
	if !is(obj, T_DURATION) {
		return expected(obj, T_DURATION);
	}
	// SAFETY: the thread is attached, and `obj` a `Duration`, a tuple of its two fields.
	let (secs, nanos) = unsafe { (PyTuple_GetItem(obj, 0), PyTuple_GetItem(obj, 1)) };
	let (secs, nanos) = (int_in(secs)?, int_in(nanos)?);
	match nanos < 1_000_000_000 {
		true => Ok(std::time::Duration::new(secs, nanos)),
		false => value_error("a Duration's nanos are below a billion"),
	}
}

/// The runtime's `Duration`, made by `tuple`'s own constructor, which (unlike a bare
/// allocation) marks the hash CPython 3.14+ caches as not yet computed, and skips the
/// `NamedTuple`'s Python `__new__`.
pub fn duration_out(duration: std::time::Duration) -> R<Obj> {
	let items = tuple([uint_out(duration.as_secs()), uint_out(duration.subsec_nanos().into())]);
	subclassed(items, &raw mut PyTuple_Type, T_DURATION)
}

/// Which addresses a socket or IP address type holds.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Family {
	Any,
	V4,
	V6,
}

/// A socket address, from a tuple as Python's `socket` module writes one: `(host, port)`,
/// or for IPv6, `(host, port, flowinfo, scope_id)`, its host a numeric address.
pub fn addr_in(obj: *mut PyObject) -> R<std::net::SocketAddr> {
	socket_in(obj, Family::Any)
}

/// An IPv4 socket address, as [`addr_in`] takes one.
pub fn addr_v4_in(obj: *mut PyObject) -> R<std::net::SocketAddrV4> {
	match socket_in(obj, Family::V4)? {
		std::net::SocketAddr::V4(addr) => Ok(addr),
		std::net::SocketAddr::V6(_) => unreachable!("checked IPv4"),
	}
}

/// An IPv6 socket address, as [`addr_in`] takes one.
pub fn addr_v6_in(obj: *mut PyObject) -> R<std::net::SocketAddrV6> {
	match socket_in(obj, Family::V6)? {
		std::net::SocketAddr::V6(addr) => Ok(addr),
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

pub fn addr_v4_out(addr: std::net::SocketAddrV4) -> R<Obj> {
	addr_out(addr.into())
}

pub fn addr_v6_out(addr: std::net::SocketAddrV6) -> R<Obj> {
	addr_out(addr.into())
}

/// A socket address as Python's `socket` module writes one.
pub fn addr_out(addr: std::net::SocketAddr) -> R<Obj> {
	// The longest is an IPv4-mapped IPv6 one's 45 bytes.
	let mut text = [0; 46];
	let mut rest = &mut text[..];
	write!(rest, "{}", addr.ip()).expect("room for any address");
	let free = rest.len();
	let host = std::str::from_utf8(&text[..text.len() - free]).expect("ASCII");
	let (host, port) = (text_out(host), uint_out(addr.port().into()));
	match addr {
		std::net::SocketAddr::V4(_) => tuple([host, port]),
		std::net::SocketAddr::V6(v6) => tuple([
			host,
			port,
			uint_out(v6.flowinfo().into()),
			uint_out(v6.scope_id().into()),
		]),
	}
}

static SCOPE_ID: Key = Key::new(c"scope_id");

/// An IP address, from an `ipaddress.IPv4Address` or an `IPv6Address` without a scope,
/// which Rust's `IpAddr` has no room for.
pub fn ip_in(obj: *mut PyObject) -> R<std::net::IpAddr> {
	address_in(obj, Family::Any)
}

/// An IPv4 address, from an `ipaddress.IPv4Address`.
pub fn ipv4_in(obj: *mut PyObject) -> R<std::net::Ipv4Addr> {
	match address_in(obj, Family::V4)? {
		std::net::IpAddr::V4(ip) => Ok(ip),
		std::net::IpAddr::V6(_) => unreachable!("checked IPv4"),
	}
}

/// An IPv6 address, from an `ipaddress.IPv6Address` without a scope.
pub fn ipv6_in(obj: *mut PyObject) -> R<std::net::Ipv6Addr> {
	match address_in(obj, Family::V6)? {
		std::net::IpAddr::V6(ip) => Ok(ip),
		std::net::IpAddr::V4(_) => unreachable!("checked IPv6"),
	}
}

/// An IP address of `family`, as [`ip_in`] takes one: the integer it is.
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
	if v6 && !is_none(attr(obj, &SCOPE_ID)?.ptr()) {
		return value_error("an IPv6 address with a scope has no Rust IpAddr");
	}
	// SAFETY: the thread is attached, and `obj` is live.
	let int = unsafe { Obj::new(PyNumber_Long(obj)) }?;
	Ok(match v6 {
		true => std::net::Ipv6Addr::from_bits(u128_in(int.ptr())?).into(),
		false => std::net::Ipv4Addr::from_bits(int_in(int.ptr())?).into(),
	})
}

/// An `ipaddress.IPv4Address` or `IPv6Address`.
pub fn ip_out(ip: std::net::IpAddr) -> R<Obj> {
	match ip {
		std::net::IpAddr::V4(ip) => ipv4_out(ip),
		std::net::IpAddr::V6(ip) => ipv6_out(ip),
	}
}

pub fn ipv4_out(ip: std::net::Ipv4Addr) -> R<Obj> {
	call_py(ty(T_IPV4), [uint_out(ip.to_bits().into())])
}

pub fn ipv6_out(ip: std::net::Ipv6Addr) -> R<Obj> {
	call_py(ty(T_IPV6), [u128_out(ip.to_bits())])
}

static START: Key = Key::new(c"start");
static STOP: Key = Key::new(c"stop");
static STEP: Key = Key::new(c"step");

/// A `Range`, from a `range` of step 1.
pub fn range_in<T: TryFrom<i128>>(obj: *mut PyObject) -> R<std::ops::Range<T>> {
	// SAFETY: the thread is attached, and `obj` is live.
	if unsafe { PyObject_TypeCheck(obj, &raw mut PyRange_Type) } == 0 {
		return expected_named(obj, "range");
	}
	if int_in::<i64>(attr(obj, &STEP)?.ptr())? != 1 {
		return value_error("a range of a step other than 1 has no Rust Range");
	}
	Ok(int_in(attr(obj, &START)?.ptr())?..int_in(attr(obj, &STOP)?.ptr())?)
}

pub fn range_out(start: R<Obj>, end: R<Obj>) -> R<Obj> {
	call_py((&raw mut PyRange_Type).cast(), [start, end])
}

/// A `Bound`'s kind, a member of the class registered at `index`, and `value`, which an
/// unbounded one ignores.
pub fn bound_in<T>(kind: &Obj, index: usize, value: R<T>) -> R<std::ops::Bound<T>> {
	let (kind, value) = (member_in(kind.ptr(), index)?, value?);
	Ok(match kind {
		0 => std::ops::Bound::Unbounded,
		1 => std::ops::Bound::Included(value),
		_ => std::ops::Bound::Excluded(value),
	})
}

/// The kind of `bound`, a member of the class registered at `index`, and its value, or that
/// type's zero for an unbounded one.
pub fn bound_out<T: Default>(bound: std::ops::Bound<T>, index: usize) -> (R<Obj>, T) {
	let (kind, value) = match bound {
		std::ops::Bound::Unbounded => (0, T::default()),
		std::ops::Bound::Included(value) => (1, value),
		std::ops::Bound::Excluded(value) => (2, value),
	};
	(member(index, kind), value)
}

/// A tuple of `items`, each made before any error is returned, so what Rust handed over is
/// all Python's to free.
#[inline]
pub fn tuple<const N: usize>(mut items: [R<Obj>; N]) -> R<Obj> {
	tuple_of(&mut items)
}

#[inline(never)]
fn tuple_of(items: &mut [R<Obj>]) -> R<Obj> {
	if items.iter().any(Result::is_err) {
		return Err(Raised);
	}
	// SAFETY: the thread is attached; the new tuple takes each item.
	unsafe {
		let tuple = Obj::new(PyTuple_New(items.len() as Py_ssize_t))?;
		for (n, item) in items.iter_mut().enumerate() {
			let item = std::mem::replace(item, Err(Raised))?;
			PyTuple_SetItem(tuple.ptr(), n as Py_ssize_t, item.into_ptr());
		}
		Ok(tuple)
	}
}

/// The `N` items of a tuple of as many, which borrow from it, or a `TypeError`.
#[inline]
pub fn items<const N: usize>(obj: *mut PyObject) -> R<[*mut PyObject; N]> {
	let mut out = [null_mut(); N];
	items_of(obj, &mut out)?;
	Ok(out)
}

#[inline(never)]
fn items_of(obj: *mut PyObject, out: &mut [*mut PyObject]) -> R<()> {
	// SAFETY: the thread is attached, and `obj` is live.
	unsafe {
		if PyTuple_Check(obj) == 0 || PyTuple_Size(obj) != out.len() as Py_ssize_t {
			return expected_named(obj, &format!("a tuple of {}", out.len()));
		}
		for (n, item) in out.iter_mut().enumerate() {
			*item = PyTuple_GetItem(obj, n as Py_ssize_t);
		}
	}
	Ok(())
}

/// The items any iterable yields, each read by `each`, which keeps what it needs past its
/// return.
pub fn list_in<T>(obj: *mut PyObject, mut each: impl FnMut(*mut PyObject) -> R<T>) -> R<Vec<T>> {
	let iter = iterated(obj)?;
	let mut items = Vec::new();
	while let Some(item) = next(&iter)? {
		items.push(each(item.ptr())?);
	}
	Ok(items)
}

fn iterated(obj: *mut PyObject) -> R<Obj> {
	// SAFETY: the thread is attached, and `obj` is live.
	unsafe {
		// A str iterates its characters, which no Rust list of strings means.
		if PyUnicode_Check(obj) != 0 {
			return expected_named(obj, "a list");
		}
		Obj::new(PyObject_GetIter(obj))
	}
}

/// The next item of the iterator `iter`, or none once it ends.
fn next(iter: &Obj) -> R<Option<Obj>> {
	// SAFETY: the thread is attached, and `iter` a live iterator.
	unsafe {
		match NonNull::new(PyIter_Next(iter.ptr())) {
			Some(item) => Ok(Some(Obj(item))),
			None if PyErr_Occurred().is_null() => Ok(None),
			None => Err(Raised),
		}
	}
}

/// A `list` of `items`, each made by `each`. Every one is made before any error is returned,
/// so what Rust handed over is all Python's to free.
pub fn list_out<T>(items: impl ExactSizeIterator<Item = T>, mut each: impl FnMut(T) -> R<Obj>) -> R<Obj> {
	// SAFETY: the thread is attached; the new list takes each item, in range, as `items` tells
	// its own length.
	unsafe {
		let mut out = Obj::new(PyList_New(items.len() as Py_ssize_t));
		for (n, item) in items.enumerate() {
			let set = match (&out, each(item)) {
				(Ok(list), Ok(item)) => PyList_SetItem(list.ptr(), n as Py_ssize_t, item.into_ptr()) == 0,
				_ => false,
			};
			if !set {
				out = Err(Raised);
			}
		}
		out
	}
}

/// The `(key, value)` pairs of any mapping, each read by `each` as a tuple of two: a native
/// `HashMap`, whose keys the mapping holds apart as Rust's `Eq` does.
pub fn map_in<T>(obj: *mut PyObject, each: impl FnMut(*mut PyObject) -> R<T>) -> R<Vec<T>> {
	// SAFETY: the thread is attached, and `obj` is live.
	let items = unsafe {
		// A list of pairs has no `items`, which `PyMapping_Items` would raise as an
		// `AttributeError`, no `TypeError`.
		if PyDict_Check(obj) == 0 && PyObject_HasAttrString(obj, c"items".as_ptr()) == 0 {
			return expected_named(obj, "a mapping");
		}
		Obj::new(PyMapping_Items(obj))
	}?;
	list_in(items.ptr(), each)
}

/// A `dict` of `pairs`, each made a key and a value by `each`, as [`list_out`] makes items.
pub fn dict_out<T>(pairs: impl Iterator<Item = T>, mut each: impl FnMut(T) -> [R<Obj>; 2]) -> R<Obj> {
	// SAFETY: the thread is attached.
	unsafe {
		let mut out = Obj::new(PyDict_New());
		for pair in pairs {
			let set = match (&out, each(pair)) {
				(Ok(dict), [Ok(key), Ok(value)]) => PyDict_SetItem(dict.ptr(), key.ptr(), value.ptr()) == 0,
				_ => false,
			};
			if !set {
				out = Err(Raised);
			}
		}
		out
	}
}

/// A `set` of `items`, each made by `each`, as [`list_out`] makes them.
pub fn set_out<T>(items: impl Iterator<Item = T>, mut each: impl FnMut(T) -> R<Obj>) -> R<Obj> {
	// SAFETY: the thread is attached.
	unsafe {
		let mut out = Obj::new(PySet_New(null_mut()));
		for item in items {
			let added = match (&out, each(item)) {
				(Ok(set), Ok(item)) => PySet_Add(set.ptr(), item.ptr()) == 0,
				_ => false,
			};
			if !added {
				out = Err(Raised);
			}
		}
		out
	}
}

/// A record's or a variant's class, by its index in the registry, and its fields, in the
/// order the glue passes them.
pub struct Fields<const N: usize>(pub usize, pub [&'static Key; N]);

/// Where the instances of a class keep its [`Fields`], read once from the class: each field's
/// slot, from its object's address, or none for one that is no slot of the class's own, which
/// is read and set by name.
struct Layout(Box<[Option<usize>]>);

impl Layout {
	/// The layout of `class`, a class of the generated Python with `__slots__`.
	///
	/// # Safety
	/// The thread is attached, and `class` a live heap type.
	unsafe fn of(class: *mut PyObject, keys: &[&Key]) -> Self {
		// SAFETY: the caller's contract; a type's member table ends with a null name, and lives
		// as long as the type.
		unsafe {
			let class = class.cast();
			let mut slots = vec![None; keys.len()].into_boxed_slice();
			let mut member = PyType_GetSlot(class, Py_tp_members).cast::<PyMemberDef>();
			while !member.is_null() && !(*member).name.is_null() {
				let name = CStr::from_ptr((*member).name);
				// A slot Python declares holds an object, or null while unset.
				if (*member).type_code == Py_T_OBJECT_EX && (*member).flags == 0
					&& let Some(n) = keys.iter().position(|key| key.0 == name)
				{
					slots[n] = usize::try_from((*member).offset).ok();
				}
				member = member.add(1);
			}
			Self(slots)
		}
	}
}

/// An instance of the class of `of` with its fields `values`, each made before any error is
/// returned, so what Rust handed over is all Python's to free. Made as `object.__new__`
/// makes one, each field stored in its slot, so no `__init__` runs.
#[inline]
pub fn record<const N: usize>(of: &'static Fields<N>, mut values: [R<Obj>; N]) -> R<Obj> {
	record_of(of.0, &of.1, &mut values)
}

#[inline(never)]
fn record_of(index: usize, keys: &[&'static Key], values: &mut [R<Obj>]) -> R<Obj> {
	if values.iter().any(Result::is_err) {
		return Err(Raised);
	}
	let registry = registry();
	let class = registry.types[index].ptr();
	// SAFETY: the thread is attached, and `class` a class of the generated Python, which
	// allocates by `PyType_GenericAlloc` as each class Python code defines does, and whose new
	// instance's slots are null until written here, before any other code sees it.
	unsafe {
		let layout = registry.layouts[index].get_or_init(|| Layout::of(class, keys));
		let obj = Obj::new(PyType_GenericAlloc(class.cast(), 0))?;
		for ((slot, key), value) in layout.0.iter().zip(keys).zip(values) {
			let value = std::mem::replace(value, Err(Raised))?;
			match *slot {
				Some(at) => obj.ptr().byte_add(at).cast::<*mut PyObject>().write(value.into_ptr()),
				None if PyObject_GenericSetAttr(obj.ptr(), key.get()?, value.ptr()) != 0 => return Err(Raised),
				None => {}
			}
		}
		Ok(obj)
	}
}

/// The fields of `obj`, after checking it is of the class of `of`.
#[inline]
pub fn fields<const N: usize>(obj: *mut PyObject, of: &'static Fields<N>) -> R<[Obj; N]> {
	let mut out = [const { None }; N];
	fields_of(obj, of.0, &of.1, &mut out)?;
	// SAFETY: `fields_of` read each.
	Ok(out.map(|field| unsafe { field.unwrap_unchecked() }))
}

#[inline(never)]
fn fields_of(obj: *mut PyObject, index: usize, keys: &[&'static Key], out: &mut [Option<Obj>]) -> R<()> {
	let registry = registry();
	let class = registry.types[index].ptr();
	// A subclass may answer for a field itself, as a property.
	// SAFETY: `obj` is live.
	let exact = unsafe { Py_TYPE(obj) }.cast() == class;
	if !exact {
		check(obj, index)?;
	}
	// SAFETY: the thread is attached, and `class` a class of the generated Python.
	let layout = registry.layouts[index].get_or_init(|| unsafe { Layout::of(class, keys) });
	for ((slot, key), out) in layout.0.iter().zip(keys).zip(out) {
		let held = match *slot {
			// SAFETY: the slot of a live instance of `class`, which holds an object or null.
			Some(at) if exact => unsafe { obj.byte_add(at).cast::<*mut PyObject>().read() },
			_ => null_mut(),
		};
		*out = Some(match held.is_null() {
			// One never set, which raises as Python does.
			true => attr(obj, key)?,
			// SAFETY: a live object the slot holds.
			false => unsafe { Obj::borrowed(held) },
		});
	}
	Ok(())
}

/// The field `key` of `obj`, after checking it is of the class registered at `index`.
pub fn field(obj: *mut PyObject, index: usize, key: &Key) -> R<Obj> {
	check(obj, index)?;
	attr(obj, key)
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
		let iter = unsafe { Obj::new(PyObject_GetIter(registry.types[index].ptr())) }?;
		while let Some(member) = next(&iter)? {
			let value = attr(member.ptr(), &VALUE)?;
			members.push((int_in::<i64>(value.ptr())?, member));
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
pub fn member_in(obj: *mut PyObject, index: usize) -> R<i64> {
	match members(index)?.iter().find(|(_, m)| m.ptr() == obj) {
		Some((value, _)) => Ok(*value),
		None => expected(obj, index),
	}
}

/// Raise the exception class registered at `index`, holding `error`: the subclass of its
/// variant, for an enum's, which the class makes.
#[cold]
pub fn raise_error<T>(index: usize, error: R<Obj>) -> R<T> {
	let exc = call_py(ty(index), [error])?;
	// SAFETY: the thread is attached, and the class an exception's.
	unsafe { PyErr_SetObject(Py_TYPE(exc.ptr()).cast(), exc.ptr()) };
	Err(Raised)
}

/// Call `callable` with `args`, each made before any error is returned.
#[inline]
pub fn call_py<const N: usize>(callable: *mut PyObject, mut args: [R<Obj>; N]) -> R<Obj> {
	call_with(callable, &mut args)
}

#[inline(never)]
fn call_with(callable: *mut PyObject, args: &mut [R<Obj>]) -> R<Obj> {
	let args = tuple_of(args)?;
	// SAFETY: the thread is attached, and `callable` is live.
	unsafe { Obj::new(PyObject_CallObject(callable, args.ptr())) }
}

/// Call the method `key` of `obj` with `args`.
#[inline]
pub fn call_method<const N: usize>(obj: *mut PyObject, key: &Key, args: [R<Obj>; N]) -> R<Obj> {
	let method = attr(obj, key);
	// Dropped with `args` if there is none.
	let method = method?;
	call_py(method.ptr(), args)
}

/// A Python object Rust holds past the thread that gave it: whichever thread drops it
/// attaches to.
pub struct Kept(NonNull<PyObject>);

// SAFETY: only an attached thread touches the object.
unsafe impl Send for Kept {}
// SAFETY: as above.
unsafe impl Sync for Kept {}

impl Kept {
	/// `obj`, for Rust to hold.
	pub fn new(obj: Obj) -> Self {
		Self(NonNull::new(obj.into_ptr()).expect("a live object"))
	}

	/// The object, through a method so a closure captures the `Kept` whole.
	pub fn get(&self) -> *mut PyObject {
		self.0.as_ptr()
	}

	/// The reference, for an attached thread.
	fn into_obj(self) -> Obj {
		let obj = Obj(self.0);
		std::mem::forget(self);
		obj
	}
}

impl Drop for Kept {
	fn drop(&mut self) {
		let obj = self.0;
		attached(|| drop(Obj(obj)));
	}
}

/// Run `f` attached, which a drop may do from any thread, with the exception set here, if one
/// is, put back after.
fn attached(f: impl FnOnce()) {
	// SAFETY: any thread may attach.
	unsafe {
		let gil = PyGILState_Ensure();
		aside(f);
		PyGILState_Release(gil);
	}
}

/// A callable Rust calls only during the call, from any thread: the caller's reference
/// outlives it.
#[derive(Clone, Copy)]
pub struct Passed(*mut PyObject);

// SAFETY: only an attached thread touches the object.
unsafe impl Send for Passed {}
// SAFETY: as above.
unsafe impl Sync for Passed {}

impl Passed {
	/// The callable, through a method so a closure captures the `Passed` whole.
	pub fn get(&self) -> *mut PyObject {
		self.0
	}
}

/// What a call makes of `T`, once every check passed, by calling `F` with it.
pub struct Later<T, F>(T, F);

impl<T, U, F: FnOnce(T) -> U> Later<T, F> {
	pub fn lift(self, _: &str) -> U {
		(self.1)(self.0)
	}
}

/// A Python implementation of a trait, an instance of the abstract class registered at
/// `index`, given to Rust as what `make` wraps it in once the call is made.
pub fn callback<T, F: FnOnce(Given) -> T>(obj: *mut PyObject, index: usize, make: F) -> R<Later<Kept, impl FnOnce(Kept) -> T>> {
	check(obj, index)?;
	// SAFETY: the thread is attached, and `obj` is live.
	let given = Kept::new(unsafe { Obj::borrowed(obj) });
	Ok(Later(given, |given| make(Given(Some(given)))))
}

/// A Python implementation of a trait Rust owns, closed as Rust drops it, from any thread, if
/// it has a `close` method.
pub struct Given(Option<Kept>);

impl Given {
	pub fn get(&self) -> *mut PyObject {
		self.0.as_ref().expect("given until dropped").get()
	}
}

static CLOSE: Key = Key::new(c"close");
static DISCARD: Key = Key::new(c"discard");

impl Drop for Given {
	fn drop(&mut self) {
		let given = self.0.take().expect("given until dropped");
		upcall("free", || {
			let obj = given.into_obj();
			// SAFETY: the thread is attached.
			if unsafe { PyObject_HasAttr(obj.ptr(), CLOSE.get()?) } == 1 {
				call_method(obj.ptr(), &CLOSE, [])?;
			}
			Ok(())
		});
	}
}

/// A callable Rust calls only during the call.
pub fn closure(obj: *mut PyObject) -> R<Passed> {
	// SAFETY: the thread is attached, and `obj` is live.
	match unsafe { PyCallable_Check(obj) } {
		0 => expected_named(obj, "a callable"),
		_ => Ok(Passed(obj)),
	}
}

/// A callable Rust keeps past the call.
pub fn kept(obj: *mut PyObject) -> R<Kept> {
	closure(obj)?;
	// SAFETY: the thread is attached, and `obj` is live.
	Ok(Kept::new(unsafe { Obj::borrowed(obj) }))
}

static ERROR: Key = Key::new(c"error");

/// The message of the exception raised, if it is an instance of `class`, which it clears,
/// read by `message`, as a closure or reader fails with one. An exception of any other class
/// stays raised.
fn caught(class: *mut PyObject, message: impl FnOnce(*mut PyObject) -> R<Obj>) -> R<String> {
	// SAFETY: the thread is attached, and an exception is set.
	unsafe {
		if PyErr_ExceptionMatches(class) == 0 {
			return Err(Raised);
		}
		text_in(message(raised().ptr())?.ptr())
	}
}

/// The error a closure failed with, an instance of the exception class registered at
/// `index`, which a Rust `String` error raises: its `error`.
pub fn closure_error(index: usize) -> R<String> {
	caught(ty(index), |exc| attr(exc, &ERROR))
}

static READINTO: Key = Key::new(c"readinto");
static SEEK: Key = Key::new(c"seek");
static RELEASE: Key = Key::new(c"release");

/// A Python reader, lent to Rust for the call: anything with `readinto` and `seek`, as a
/// binary file has, which the caller's reference outlives.
pub fn reader_in(obj: *mut PyObject) -> R<Reading> {
	// SAFETY: the thread is attached, and `obj` is live.
	let readable = unsafe { PyObject_HasAttr(obj, READINTO.get()?) == 1 && PyObject_HasAttr(obj, SEEK.get()?) == 1 };
	match readable {
		true => Ok(Reading(Passed(obj))),
		false => expected_named(obj, "a reader with readinto and seek"),
	}
}

/// A reader [`reader_in`] lent, for the call to lift.
pub struct Reading(Passed);

impl Reading {
	/// Rust's reader, for the call of `what`.
	pub fn lift(self, what: &'static str) -> Reader {
		Reader(self.0, what)
	}
}

/// The reader [`reader_in`] lent. An `OSError` either call raises fails Rust's with its
/// message, and any other exception aborts.
pub struct Reader(Passed, &'static str);

impl std::io::Read for Reader {
	/// `readinto` of a `memoryview` of `buf`, which a [`Lent`] lends for the read alone. A
	/// view of it kept past the read, such as a slice, would write Rust's buffer once it is
	/// gone, so it aborts.
	fn read(&mut self, buf: &mut [u8]) -> std::io::Result<usize> {
		let len = buf.len();
		let read = upcall("read", || {
			let lent = lend(buf)?;
			// SAFETY: the thread is attached, and `lent` is live.
			let view = unsafe { Obj::new(PyMemoryView_FromObject(lent.ptr())) }?;
			// SAFETY: as above, for `view`.
			let read = match call_method(self.0.get(), &READINTO, [Ok(unsafe { Obj::borrowed(view.ptr()) })]) {
				Ok(read) => Ok(read),
				// SAFETY: a static exception type.
				Err(Raised) => Err(caught(unsafe { PyExc_OSError }, str_of)?),
			};
			let released = call_method(view.ptr(), &RELEASE, []);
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
			match read {
				Ok(read) if is_none(read.ptr()) => Ok(Err("a reader has no bytes ready".to_string())),
				Ok(read) => Ok(Ok(int_in::<usize>(read.ptr())?)),
				Err(message) => Ok(Err(message)),
			}
		});
		match read {
			Ok(n) if n > len => rt::fail(self.1, "a reader read more than it was asked"),
			read => read.map_err(std::io::Error::other),
		}
	}
}

impl std::io::Seek for Reader {
	/// `seek(offset, whence)`, whose `whence` is Python's `os.SEEK_SET`, `SEEK_CUR`, or
	/// `SEEK_END`.
	fn seek(&mut self, pos: std::io::SeekFrom) -> std::io::Result<u64> {
		let at = upcall("seek", || {
			let (offset, whence) = match pos {
				std::io::SeekFrom::Start(offset) => (uint_out(offset), 0),
				std::io::SeekFrom::Current(offset) => (int_out(offset), 1),
				std::io::SeekFrom::End(offset) => (int_out(offset), 2),
			};
			match call_method(self.0.get(), &SEEK, [offset, int_out(whence)]) {
				Ok(at) => Ok(Ok(int_in::<u64>(at.ptr())?)),
				// SAFETY: a static exception type.
				Err(Raised) => Ok(Err(caught(unsafe { PyExc_OSError }, str_of)?)),
			}
		});
		at.map_err(std::io::Error::other)
	}
}

/// `str(obj)`.
fn str_of(obj: *mut PyObject) -> R<Obj> {
	// SAFETY: the thread is attached, and `obj` is live.
	unsafe { Obj::new(PyObject_Str(obj)) }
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

/// What frees a handle or a value [`converted`] made, given its address.
pub type Free = unsafe fn(*const c_void);

/// An object owning a handle Rust returned, or one Rust lends for a call: the data of an
/// instance of a class of the generated Python, which subclasses `Object`. An owned one is
/// freed once its last reference goes, which no call outlives: Rust's own check fails a use
/// after its value moved out. A lent one counts its calls, so its lend ends with none.
#[repr(C)]
pub struct Handle {
	head: Holdable,
	raw: *const c_void,
	/// What frees the handle: none for one Rust lends, or once freed.
	free: Option<Free>,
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
	Value(Free),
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
pub fn object(raw: *const c_void, index: usize, free: Free) -> R<Obj> {
	handle(raw, index, Some(free))
}

/// [`object`] of a handle just made of a value that is not `Send`: the call that returned the
/// value attached before the handle was made, so its thread's wake is asked for here.
pub fn unsent(raw: *const c_void, index: usize, free: Free) -> R<Obj> {
	let obj = object(raw, index, free);
	if rt::Thread::made() {
		drains();
	}
	obj
}

/// An object of the class registered at `index` for a handle Rust lends a callback, ended
/// once `lends` drops.
pub fn lent(raw: *const c_void, index: usize, lends: &mut Lends) -> R<Obj> {
	let obj = handle(raw, index, None)?;
	// SAFETY: `obj` is live.
	lends.0.push(unsafe { Obj::borrowed(obj.ptr()) });
	Ok(obj)
}

fn handle(raw: *const c_void, index: usize, free: Option<Free>) -> R<Obj> {
	let class = ty(index);
	// SAFETY: `class` subclasses `Object` with no fields of its own, and the allocation is
	// zeroed, which is an unheld lend and no weak references.
	unsafe {
		let obj = PyType_GenericAlloc(class.cast(), 0);
		let Ok(obj) = Obj::new(obj) else {
			if let Some(free) = free {
				call(|| free(raw));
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
	call_py(ty(maker), [Ok(obj)])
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
			Made::Value(free) => free(raw.ptr),
			Made::Bytes(buf) => buf.free(),
		}
	});
}

/// The handle `obj` owns, a call's own argument of the class registered at `index`, for the
/// call, which the caller's reference keeps; a lent one held until `s` drops.
pub fn hold(obj: *mut PyObject, index: usize, s: &mut Held) -> R<*const c_void> {
	check(obj, index)?;
	// SAFETY: an object of a class that subclasses `Object`, whose index, handle, and
	// free change only as it is made and freed.
	unsafe {
		let handle = handle_of(obj);
		if (*handle).head.index != index {
			return expected(obj, index);
		}
		if (*handle).free.is_none() || (*handle).head.scoped {
			s.lend(obj)?;
		}
		Ok((*handle).raw)
	}
}

/// [`hold`], of an object nested in an argument, which `s` keeps too: what holds it may let go
/// of it meanwhile.
pub fn held(obj: *mut PyObject, index: usize, s: &mut Held) -> R<*const c_void> {
	let raw = hold(obj, index, s)?;
	// SAFETY: the thread is attached, and `obj` is live.
	s.keep(unsafe { Obj::borrowed(obj) });
	Ok(raw)
}

/// `read` of `obj`, [`hold`] or [`held`], or a null handle for `None`.
pub fn opt(obj: *mut PyObject, index: usize, s: &mut Held, read: fn(*mut PyObject, usize, &mut Held) -> R<*const c_void>) -> R<*const c_void> {
	match is_none(obj) {
		true => Ok(null()),
		false => read(obj, index, s),
	}
}

/// The borrow `obj` is, if of the class registered at `shared`, or its subclass at
/// `exclusive`, for the call, or the future it starts, which keeps it, and so what it keeps
/// alive, and holds the loan it derives from, so leaving the `with` frees that only after.
pub fn loaned(obj: *mut PyObject, shared: usize, exclusive: usize, s: &mut Held) -> R<Option<rt::Ref>> {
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
		s.lend(obj)?;
		s.indirect |= !(*reference).raw.is_direct();
		for_owners((*reference).keep, |owner| match (*holdable(owner)).scoped {
			true => s.lend(owner),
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
pub fn borrow(obj: *mut PyObject, shared: usize, exclusive: usize, s: &mut Held) -> R<rt::Ref> {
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
	s: &mut Held,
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
			let mut owners: Vec<R<Obj>> = owners.iter().map(|&obj| Ok(unsafe { Obj::borrowed(obj) })).collect();
			reference_of(raw, index, tuple_of(&mut owners)?.ptr(), None)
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
/// `lends` drops.
pub fn lent_ref(raw: *const c_void, index: usize, exclusive: bool, lends: &mut Lends) -> R<Obj> {
	let obj = reference_of(direct(raw, exclusive), index, null_mut(), None)?;
	// SAFETY: `obj` is live.
	lends.0.push(unsafe { Obj::borrowed(obj.ptr()) });
	Ok(obj)
}

/// The borrow `raw` a conversion made with `made`, of the class registered at `index`, in the
/// `Loan` that `maker` makes, which ends it.
pub fn converted(raw: rt::Ref, index: usize, made: Made, maker: usize) -> R<Obj> {
	match reference_of(raw, index, null_mut(), Some(made)) {
		Ok(obj) => call_py(ty(maker), [Ok(obj)]),
		Err(raised) => {
			// SAFETY: made just now, and nothing else frees it.
			unsafe { free_made(made, raw) };
			Err(raised)
		}
	}
}

/// [`converted`], of a copy of `bytes`.
pub fn converted_bytes(bytes: &[u8], index: usize, maker: usize) -> R<Obj> {
	let buf = rt::Buf::owned(bytes::Bytes::copy_from_slice(bytes));
	// SAFETY: a buffer that outlives its borrow.
	let raw = unsafe { buf.lend("python") }.raw;
	converted(raw, index, Made::Bytes(buf), maker)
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
	bytes: bytes::Bytes,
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

/// A [`Lent`] of `buf`.
fn lend(buf: &mut [u8]) -> R<Obj> {
	let class = LENT.get().expect("loaded").ptr();
	// SAFETY: the thread is attached, and `class` is `Lent`'s.
	unsafe {
		let obj = Obj::new(PyType_GenericAlloc(class.cast(), 0))?;
		let lent = lent_of(obj.ptr());
		(*lent).buf = buf.as_mut_ptr();
		(*lent).len = buf.len();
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
		let bytes = &(*bytes_of(obj)).bytes;
		let filled = PyBuffer_FillInfo(view, obj, bytes.as_ptr().cast_mut().cast(), bytes.len() as Py_ssize_t, 1, flags);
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
		std::ptr::drop_in_place(&raw mut (*bytes_of(obj)).bytes);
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

impl std::task::Wake for WakerNode {
	fn wake(self: Arc<Self>) {
		Self::wake(&self);
	}

	fn wake_by_ref(self: &Arc<Self>) {
		Self::wake(self);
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
		let [event_loop] = items(args)?;
		let event_loop = event_loop as usize;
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
	wrap(|| list_out(tokens.into_iter(), int_out))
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
		let [queue] = items(args)?;
		let queue = queue_of(queue)?;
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

/// A Python `Waker` passed by value: Rust holds its node, or a clone of the waker it
/// returned.
pub fn waker_in(obj: *mut PyObject) -> R<std::task::Waker> {
	let node = attr(obj, &NODE_ATTR)?;
	if is_type(node.ptr(), &NODE) {
		// SAFETY: a `Node`, which holds its node until deallocated.
		let node = unsafe { (*node_obj(node.ptr())).node.clone() }.expect("a live node");
		Ok(node.into())
	} else if is_type(node.ptr(), &RETURNED) {
		// SAFETY: a `Returned`, which holds its waker until deallocated.
		Ok(unsafe { (*returned_obj(node.ptr())).waker.clone() })
	} else {
		foreign_waker(obj, node.ptr())
	}
}

static STD_WAKER_ATTR: Key = Key::new(c"std_waker");

/// The name of the capsule a `Waker`'s node gives from `std_waker()`, which every rust2
/// export's extension takes: a new C waker of the std ABI they share, which its taker owns.
const STD_WAKER: &CStr = c"rust2_std.waker";

/// The waker of `node`, another rust2 export's node of the `Waker` `obj`, taken from the
/// capsule its `std_waker()` gives, so it wakes through that export's library.
fn foreign_waker(obj: *mut PyObject, node: *mut PyObject) -> R<std::task::Waker> {
	let Ok(method) = attr(node, &STD_WAKER_ATTR) else {
		// SAFETY: the thread is attached, and the lookup raised.
		if unsafe { PyErr_ExceptionMatches(PyExc_AttributeError) } == 0 {
			return Err(Raised);
		}
		// SAFETY: the thread is attached.
		unsafe { PyErr_Clear() };
		return expected_named(obj, "Waker");
	};
	let capsule = call_py(method.ptr(), [])?;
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
	// SAFETY: a C waker its capsule owned, taken just now, whose functions may be called from
	// any thread.
	Ok(unsafe { waker.lift() })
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
	let node = unsafe { (*node_obj(obj)).node.clone() }.expect("a live node");
	std_waker_out(node.give())
}

/// What an awaitable Rust polls shares with the callable its task calls once it ends.
struct Ended {
	done: AtomicBool,
	/// The latest poll's waker, which the end wakes.
	waker: Mutex<Option<std::task::Waker>>,
	/// Whether its ready poll takes the awaitable's outcome, a raise included, as a payload's
	/// or a value's: else its output is nothing, and a raise aborts.
	kept: bool,
	/// A kept outcome, set before `done`, which its ready poll takes.
	outcome: Mutex<Option<Outcome>>,
}

/// What an awaitable whose outcome is kept produced: its value, or the exception it raised,
/// its traceback on it. A payload carries it through Rust and back.
pub enum Outcome {
	Value(Kept),
	Raised(Kept),
}

/// A payload, whose type no other producer's is: another module of this runtime has its own.
pub type Payload = Box<dyn std::any::Any + Send + Sync>;

impl Ended {
	/// The latest poll's waker, taken out.
	fn take(&self) -> Option<std::task::Waker> {
		self.waker.lock().unwrap_or_else(|e| e.into_inner()).take()
	}
}

/// A `_Pollable` Rust polls as a future: its first poll starts it, and dropping it cancels its
/// task, or lets it alone where the call never took it.
struct Pollable {
	obj: Option<Kept>,
	ended: Arc<Ended>,
	started: bool,
	/// Whether the call took it.
	taken: bool,
}

static ENDED_METHODS: Methods<2> = Methods::new([onearg(c"ended", pollable_ended), END]);

impl Pollable {
	/// Whether it ended, else to wake `cx` once it does.
	fn poll(&mut self, cx: &std::task::Context<'_>) -> bool {
		if self.ended.done.load(Ordering::Acquire) {
			return true;
		}
		let old = self.ended.waker.lock().unwrap_or_else(|e| e.into_inner()).replace(cx.waker().clone());
		// Dropped past the lock, as it may run any code.
		drop(old);
		if !self.started {
			self.started = true;
			upcall("poll", || {
				let ended = Box::into_raw(Box::new(self.ended.clone()));
				// SAFETY: the thread is attached; the capsule owns `ended` until it is collected.
				let capsule = unsafe { Obj::new(PyCapsule_New(ended.cast(), null(), Some(ended_free))) }?;
				// SAFETY: as above; the method table lives for the interpreter's life.
				let ended = unsafe { Obj::new(PyCMethod_New(ENDED_METHODS.ptr(), capsule.ptr(), null_mut(), null_mut())) };
				let obj = self.obj.as_ref().expect("held until dropped").get();
				call_method(obj, &START, [ended]).map(drop)
			});
		}
		// It may have ended before the waker was in place, which it then never woke.
		if self.ended.done.load(Ordering::Acquire) {
			drop(self.ended.take());
			return true;
		}
		false
	}
}

impl Drop for Pollable {
	fn drop(&mut self) {
		drop(self.ended.take());
		let obj = self.obj.take().expect("held until dropped");
		let end = match self.taken {
			true => &CLOSE,
			false => &DISCARD,
		};
		// A call that failed may drop it with its exception set.
		attached(|| {
			let obj = obj.into_obj();
			upcall("free", || call_method(obj.ptr(), end, []).map(drop));
		});
	}
}

/// An awaitable a call takes, whose output `take` makes of its outcome, if it is kept.
pub struct Awaitable<T> {
	pollable: Pollable,
	take: fn(Option<Outcome>) -> T,
}

impl<T: 'static> Awaitable<T> {
	/// The future Rust polls, from any thread, and drops, once the call takes it.
	pub fn lift(mut self, _: &str) -> std::pin::Pin<Box<dyn std::future::Future<Output = T> + Send>> {
		self.pollable.taken = true;
		Box::pin(self)
	}
}

impl<T> std::future::Future for Awaitable<T> {
	type Output = T;

	fn poll(mut self: std::pin::Pin<&mut Self>, cx: &mut std::task::Context<'_>) -> std::task::Poll<T> {
		if !self.pollable.poll(cx) {
			return std::task::Poll::Pending;
		}
		let ended = &self.pollable.ended;
		// Set before `done`, which the poll saw.
		let outcome = ended.outcome.lock().unwrap_or_else(|e| e.into_inner()).take();
		if ended.kept && outcome.is_none() {
			rt::fail("poll", "an awaitable ended with no outcome");
		}
		std::task::Poll::Ready((self.take)(outcome))
	}
}

/// `obj`, an awaitable, as `_Pollable` runs it on the running event loop.
fn awaitable<T>(obj: *mut PyObject, kept: bool, take: fn(Option<Outcome>) -> T) -> R<Awaitable<T>> {
	// SAFETY: the thread is attached, and `obj` is live.
	let obj = call_py(ty(T_POLLABLE), [Ok(unsafe { Obj::borrowed(obj) })])?;
	let pollable = Pollable {
		obj: Some(Kept::new(obj)),
		ended: Arc::new(Ended {
			done: AtomicBool::new(false),
			waker: Mutex::new(None),
			kept,
			outcome: Mutex::new(None),
		}),
		started: false,
		taken: false,
	};
	Ok(Awaitable { pollable, take })
}

/// An awaitable passed by value, whose output is nothing.
pub fn future_in(obj: *mut PyObject) -> R<Awaitable<()>> {
	awaitable(obj, false, |_| ())
}

/// An awaitable as the future of the payload a function generic over its input future's output
/// takes: the awaitable's value, or the exception it raised.
pub fn payload_future_in(obj: *mut PyObject) -> R<Awaitable<Payload>> {
	awaitable(obj, true, |outcome| Box::new(outcome.expect("a kept outcome")))
}

/// An awaitable as the future of what `take` makes of its outcome, detached.
pub fn value_future_in<T>(obj: *mut PyObject, take: fn(Option<Outcome>) -> T) -> R<Awaitable<T>> {
	awaitable(obj, true, take)
}

/// The error of `exc`, an exception an awaitable of a value raised, if it is an instance of
/// the class registered at `index`, the one its `Result`'s error raises: else `exc` raised
/// again, which aborts the poll, as no caller awaits it to raise it in.
pub fn raised_error(exc: &Kept, index: usize) -> R<Obj> {
	// SAFETY: the thread is attached, and `exc` and the class are live.
	match unsafe { PyObject_IsInstance(exc.get(), ty(index)) } {
		1 => attr(exc.get(), &ERROR),
		0 => reraise(exc),
		_ => Err(Raised),
	}
}

/// Raise `exc` again, with its traceback.
pub fn reraise<T>(exc: &Kept) -> R<T> {
	// SAFETY: the thread is attached; the restore steals a reference to each.
	unsafe {
		let exc = Obj::borrowed(exc.get()).into_ptr();
		let kind = Py_TYPE(exc).cast::<PyObject>();
		Py_IncRef(kind);
		PyErr_Restore(kind, exc, PyException_GetTraceback(exc));
	}
	Err(Raised)
}

/// The value of a payload Rust handed back, or its exception, raised again with its
/// traceback.
pub fn payload_out(payload: Payload) -> R<Obj> {
	let Ok(outcome) = payload.downcast::<Outcome>() else {
		unreachable!("only an awaitable's outcome stands for an output a type parameter leaves free")
	};
	match *outcome {
		Outcome::Value(value) => Ok(value.into_obj()),
		Outcome::Raised(exc) => reraise(&exc),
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

unsafe extern "C" fn ended_free(capsule: *mut PyObject) {
	// SAFETY: the capsule holds what `Pollable::poll` boxed.
	drop(unsafe { Box::from_raw(PyCapsule_GetPointer(capsule, null()).cast::<Arc<Ended>>()) });
}

static RESULT: Key = Key::new(c"result");

/// `ended(task)`: the awaitable's task finished, on its loop, while Rust held it. A kept
/// outcome is its value or the exception it raised, a cancel by anyone but Rust included. Any
/// other that raised aborts, as a callback that raises does.
unsafe extern "C" fn pollable_ended(capsule: *mut PyObject, task: *mut PyObject) -> *mut PyObject {
	// SAFETY: the capsule holds what `Pollable::poll` boxed, until it is collected.
	let ended = unsafe { &*PyCapsule_GetPointer(capsule, null()).cast::<Arc<Ended>>() };
	let outcome = match call_method(task, &RESULT, []) {
		Ok(value) => Outcome::Value(Kept::new(value)),
		// SAFETY: the thread is attached, and an exception is set.
		Err(Raised) if ended.kept => Outcome::Raised(Kept::new(unsafe { raised() })),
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
		waker.wake();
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

/// What a function returning a waker returns: it, or a context of it.
pub trait Wakes {
	fn waker(self) -> std::task::Waker;
}

impl Wakes for std::task::Waker {
	fn waker(self) -> std::task::Waker {
		self
	}
}

impl Wakes for std::task::Context<'_> {
	fn waker(self) -> std::task::Waker {
		std::task::Context::waker(&self).clone()
	}
}

/// The waker of what a call returned.
pub fn waker(wakes: impl Wakes) -> std::task::Waker {
	wakes.waker()
}

/// A waker Rust returned, as a `Waker` whose node is a `Returned`.
pub fn waker_out(waker: std::task::Waker) -> R<Obj> {
	let returned = RETURNED.get().expect("made with the module").ptr().cast();
	// SAFETY: the thread is attached, `returned` is `Returned`, and `T_WAKER` the `Waker` class.
	unsafe {
		let node = Obj::new(PyType_GenericAlloc(returned, 0))?;
		std::ptr::write(&raw mut (*returned_obj(node.ptr())).waker, waker);
		let new = Obj::new(PyObject_GetAttrString((&raw mut PyBaseObject_Type).cast(), c"__new__".as_ptr()))?;
		let obj = call_py(new.ptr(), [Ok(Obj::borrowed(ty(T_WAKER)))])?;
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

/// What ends a future of a `T`: it hands the output to the poll that finished it.
pub type Finish<T> = fn(T, &[*mut c_void], *mut c_void) -> i32;

/// The [`Finish`] of a future whose polls are each a [`poll`].
fn finish<T>(output: T, outs: &[*mut c_void], _: *mut c_void) -> i32 {
	// SAFETY: `poll` passes its slot of a `T` alone.
	unsafe { outs[0].cast::<Option<T>>().write(Some(output)) };
	rt::READY
}

/// What polls a future of one output type, and makes its value Python's.
#[derive(Clone, Copy)]
struct Poll {
	/// [`poll`] of that type.
	poll: unsafe fn(&Self, *mut rt::Future, rt::Waker) -> R<Option<Obj>>,
	/// Its `fn(T) -> R<Obj>`.
	lower: *const (),
	/// The function that made it, as its Python name.
	what: &'static str,
}

/// Poll `future`, of a `T`, once with `waker`, returning its value once it finishes.
///
/// # Safety
/// `future` is live, ended by [`finish`] of `T`, and `of.lower` a `fn(T) -> R<Obj>`.
unsafe fn poll<T>(of: &Poll, future: *mut rt::Future, waker: rt::Waker) -> R<Option<Obj>> {
	let mut output = None::<T>;
	let mut status = 0;
	let out = (&raw mut output).cast();
	// SAFETY: the caller's contract; a ready poll writes its output through `out`.
	call(|| unsafe { rt::Future::poll(future, waker, &[out], null_mut(), &mut status, of.what) });
	if let Some(status) = rt::Status::of(status) {
		return Err(failed(status, of.what));
	}
	// SAFETY: the caller's contract.
	let lower = unsafe { std::mem::transmute::<*const (), fn(T) -> R<Obj>>(of.lower) };
	output.map(lower).transpose()
}

/// `Future`: a future its first poll left pending, which `__await__` polls on its loop's
/// queue until it finishes, and frees once it does or is closed, cancelling it.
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
	raw: *mut rt::Future,
	poll: Poll,
	/// What the call holds until the future ends.
	held: Held,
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
	raw: *mut rt::Future,
	node: Option<Arc<FutureNode>>,
	held: Held,
}

impl LiveFuture {
	fn into_ending(self, node: Option<Arc<FutureNode>>) -> Ending {
		Ending {
			raw: self.raw,
			node,
			held: self.held,
		}
	}
}

impl IdleFuture {
	fn start_poll(self, token: i64, queue: Arc<Queue>) -> (ActiveFuture, Poll, *mut rt::Future, Arc<FutureNode>) {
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
	/// Free the future, cancelling it unless it finished, wake it for good, so a wake Rust
	/// makes after queues nothing, and let go of its holds. A parked one is queued, as a
	/// wake would, so an `await` of it resumes to find it ended.
	fn finish(self) {
		let raw = self.raw;
		// SAFETY: the future, which ended, is freed once.
		call(|| unsafe { rt::Future::free(raw) });
		if let Some(node) = self.node
			&& node.enter(NodeState::Woken) == NodeState::Parked
		{
			node.queue.push(node.token);
		}
		drop(self.held);
	}
}

/// The poll [`Future::begin_poll`] started, which alone moves `future` out of `Polling`, or
/// out of `Closing` once a close came meanwhile.
struct ActivePoll<'a> {
	future: &'a Future,
	poll: Poll,
	raw: *mut rt::Future,
	node: Arc<FutureNode>,
}

impl<'a> ActivePoll<'a> {
	fn drive(self) -> R<Obj> {
		self.node.queue.here();
		loop {
			let first = self.node.enter(NodeState::Polling) == NodeState::Idle;
			// The first poll with the node gives the future a reference, which it keeps
			// while it reuses the waker.
			let waker = match first {
				true => self.node.give(),
				false => self.node.lend(),
			};
			// SAFETY: the live future, which no close frees while this poll runs.
			let done = unsafe { (self.poll.poll)(&self.poll, self.raw, waker) };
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

/// The future `raw` a call of `what` made, whose output `lower` makes Python's: polled at once
/// unless `eager`, since a function that is not `async` ran at the call and is polled when
/// awaited. Its value if ready, or else the awaitable that polls it again, holding the lends
/// `held` holds.
///
/// # Safety
/// `raw` is a new future that [`finish`] of this `T` ends.
unsafe fn start<T>(
	raw: *mut rt::Future,
	lower: fn(T) -> R<Obj>,
	what: &'static str,
	held: Held,
	eager: bool,
) -> R<Obj> {
	let poll = Poll {
		poll: poll::<T>,
		lower: lower as *const (),
		what,
	};
	// SAFETY: the caller's contract.
	unsafe { started(raw, poll, held, eager) }
}

/// # Safety
/// As [`start`]'s, of the type of `poll`.
unsafe fn started(raw: *mut rt::Future, poll: Poll, mut held: Held, eager: bool) -> R<Obj> {
	if !eager {
		let none = rt::Waker {
			wake: None,
			drop: None,
			data: null_mut(),
		};
		// SAFETY: the caller's contract.
		match unsafe { (poll.poll)(&poll, raw, none) } {
			Ok(None) => {}
			done => {
				// SAFETY: as above, and finished or failed.
				call(|| unsafe { rt::Future::free(raw) });
				return done.map(|value| value.expect("ready"));
			}
		}
	}
	held.holds.retain(|hold| hold.lent);
	// SAFETY: the registered class subclasses `Future`, whose data is written before any
	// other code sees the object.
	unsafe {
		let obj = PyType_GenericAlloc(ty(T_FUTURE).cast(), 0);
		let Ok(obj) = Obj::new(obj) else {
			call(|| rt::Future::free(raw));
			return Err(Raised);
		};
		let future = Future {
			token: TOKENS.fetch_add(1, Ordering::Relaxed),
			claimed: AtomicBool::new(false),
			state: Mutex::new(FutureState::Idle(IdleFuture {
				live: LiveFuture { raw, poll, held },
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
		if nargs != 1 {
			return type_error(&format!("poll() takes 1 arguments ({nargs} given)"));
		}
		// SAFETY: Python passed the one argument counted.
		let queue = queue_of(unsafe { *args })?;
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
		if ARRAYS.get().is_none() {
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

/// The components of the path `obj` is, as a `PathKey` compares them.
pub fn path_components(obj: *mut PyObject) -> R<Obj> {
	lent_bytes(&components(&path_in(obj)?))
}

/// The `PathKey` of `path`, which the class registered at `make` makes of its spelling and
/// components.
pub fn path_key(path: &std::path::Path, make: usize) -> R<Obj> {
	call_py(ty(make), [path_out(path), lent_bytes(&components(path))])
}

/// A key's bytes, which only `bytes` holds, as nothing changes them.
pub fn key_in(obj: *mut PyObject) -> R<Vec<u8>> {
	// SAFETY: the thread is attached, and `obj` is live.
	unsafe {
		match PyBytes_Check(obj) {
			0 => type_error("expected immutable bytes"),
			_ => Ok(bytes_of_py(obj)?.to_vec()),
		}
	}
}
