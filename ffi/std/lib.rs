//! `rust2-std`, the runtime every export shares: buffers, handles, lent functions, wakers, and
//! futures across the C ABI. The glue rust2-ffi generates depends on it from crates.io, where
//! its version is `0.<ABI>.x`, so Cargo's compatible line is [`ABI`]. A library holds one
//! borrow table, one set of thread ids, and one future executor while every glue crate it
//! links depends on the same line.
//!
//! It is not an API for code of your own: only the glue calls it. A function whose soundness
//! rests on what the C side gave it, such as a handle, a buffer, or a callback, is `unsafe`,
//! and its `# Safety` section states the contract of the C ABI the glue upholds at each call.
//!
//! A buffer crosses between two libraries in one process, such as two rust2 exports',
//! through its owner's [`Vtable`]: each library frees, shares, and reads only its own
//! owners directly, and any other through that owner's vtable, whose layout [`ABI`] numbers.
//!
//! A handle borrowed or moved in a way Rust's rules forbid fails the call with a
//! [`Status`], before any Rust code runs, which a binding raises as its language's own
//! error. Any other broken contract across the ABI (a null handle, invalid UTF-8, a future
//! polled after it finished) aborts with a message naming the C function: no binding
//! makes one, and there is no Rust caller to return an error to.

#![allow(unused_unsafe, reason = "each unsafe call is in its own block, nested or not")]
#![allow(dead_code, reason = "the runtime serves every API and binding feature")]
#![allow(
	clippy::new_ret_no_self,
	clippy::result_unit_err,
	clippy::missing_transmute_annotations,
	clippy::type_complexity,
	reason = "the generated glue is its one caller, under the contracts of the C ABI it serves"
)]

use std::cell::{Cell, UnsafeCell};
use std::ffi::{CStr, c_char, c_void};
use std::mem::MaybeUninit;
use std::ops::{Deref, DerefMut};
use std::pin::Pin;
use std::sync::Arc;
use std::sync::atomic::{self, AtomicBool, AtomicPtr, AtomicUsize, Ordering};
use std::task::Poll;

#[cfg(target_os = "android")]
mod android;
mod borrow;
mod lend;
mod refs;
pub use lend::Lend;
use lend::{Live, Node};
pub use refs::{BytesRef, OWNED_MUT, Ref, Roots, StrRef, Use};

/// How many derived nodes the pool of `refs.rs` has made, which a test reads to see it reuse
/// them.
#[cfg(test)]
pub fn derived() -> usize {
	refs::made()
}

/// Hold the lender nodes' shared pool for good, as a thread ended holding it would, and count
/// the nodes it holds.
#[cfg(test)]
pub use lend::{jam as jam_nodes, pooled};
#[cfg(feature = "node")]
pub mod relay;
use borrow::{Borrow, EXCLUSIVE, RESERVED, TAKEN, Table};
mod thread;
use thread::Dropped;
#[cfg(test)]
pub use thread::act;
pub use thread::{Raised, Thread};
mod future;
#[allow(
	unused_imports,
	reason = "the runtime serves every API, and an API may poll no future"
)]
pub use future::{ERROR, Future, PENDING, READY, Returned, Waker};
// What thread.rs builds on beside the imports above, which its loom model swaps for
// loom's: a lock in a static apart, since loom makes one anew each run.
use std::sync::Mutex as StaticMutex;
use std::sync::{Mutex, MutexGuard, OnceLock};
use std::thread as os;

/// `value`'s `Hash`, through std's hasher with its fixed keys, so a value hashes alike on
/// every call.
pub fn hash<T: std::hash::Hash + ?Sized>(value: &T) -> u64 {
	std::hash::BuildHasher::hash_one(
		&std::hash::BuildHasherDefault::<std::hash::DefaultHasher>::default(),
		value,
	)
}

/// `a`'s `PartialOrd` against `b`, as C reads it: -1 less, 0 equal, 1 greater, or 2 when
/// they are unordered.
pub fn partial_cmp<T: PartialOrd + ?Sized>(a: &T, b: &T) -> i8 {
	match a.partial_cmp(b) {
		Some(ordering) => ordering as i8,
		None => 2,
	}
}

/// `a`'s `Ord` against `b`: -1 less, 0 equal, or 1 greater.
pub fn cmp<T: Ord + ?Sized>(a: &T, b: &T) -> i8 {
	a.cmp(b) as i8
}

/// Abort with a message naming the C function whose contract was broken.
#[cold]
pub fn fail(what: &str, msg: &str) -> ! {
	eprintln!("{what}: {msg}");
	#[cfg(target_os = "android")]
	android::report(&format!("{what}: {msg}"));
	std::process::abort()
}

/// Why a call's check of a handle failed: a borrow or move Rust's borrow checker would
/// refuse. The call returns before any Rust code runs, so every value is as it was, though a
/// direct use the call checked before it failed may have ended a `&mut` borrow lent from its
/// value, as any use of the value ends it in Rust.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i32)]
pub enum Status {
	/// The handle's value was moved out, or the handle closed.
	Moved = 1,
	/// Another call or future borrows the value exclusively.
	Exclusive = 2,
	/// Another call or future borrows the value, so it cannot be borrowed exclusively or
	/// moved out.
	Borrowed = 3,
	/// A value that is not `Sync` is borrowed on another thread.
	Thread = 4,
	/// A handle a call lent is borrowed exclusively or moved out, or a shared borrow is used
	/// as a `&mut` one.
	Lent = 5,
	/// A handle or borrow lent from another is invalid: the other was borrowed exclusively,
	/// moved out, or freed since.
	Outlived = 6,
	/// A value that is not `Send` is used on another thread than the one that made it.
	NotSend = 7,
}

impl Status {
	/// Every status, by its number less one.
	pub const ALL: [Self; 7] = [
		Self::Moved,
		Self::Exclusive,
		Self::Borrowed,
		Self::Thread,
		Self::Lent,
		Self::Outlived,
		Self::NotSend,
	];

	/// What broke, as a binding's error says it after the function's name.
	pub fn message(self) -> &'static str {
		self.c_message().to_str().expect("ASCII")
	}

	fn c_message(self) -> &'static std::ffi::CStr {
		match self {
			Self::Moved => c"a handle's value was moved out",
			Self::Exclusive => c"a handle is borrowed exclusively",
			Self::Borrowed => c"a handle is already borrowed",
			Self::Thread => c"a handle is borrowed on another thread",
			Self::Lent => c"a handle a call lent is borrowed exclusively or moved out, or a shared borrow is used as a &mut one",
			Self::Outlived => {
				c"a handle or borrow lent from another is invalid, as the other was borrowed exclusively, moved out, or freed since: get it from the other again"
			}
			Self::NotSend => c"a value that is not Send is used on another thread than the one that made it",
		}
	}

	/// The message of the status numbered `n`, for `<prefix>_status_message`.
	pub fn text(n: i32) -> &'static std::ffi::CStr {
		Self::of(n).map_or(c"an unknown status", Self::c_message)
	}

	/// The status numbered `n`, as a function wrote it.
	pub fn of(n: i32) -> Option<Self> {
		Self::ALL.get(usize::try_from(n).ok()?.checked_sub(1)?).copied()
	}

	/// The holder of the borrow this met, as a check on this thread just failed with it: none
	/// for a status that met no borrow, whatever an earlier check left.
	pub fn holder(self) -> Option<&'static CStr> {
		status_holder().filter(|_| matches!(self, Self::Exclusive | Self::Borrowed))
	}

	/// Abort, naming the function `what`, and the holder of the borrow this met if it is
	/// known, where no caller can take the status.
	#[cold]
	pub fn fail(self, what: &str) -> ! {
		match self.holder() {
			Some(holder) => fail(what, &format!("{} by {}", self.message(), holder.to_string_lossy())),
			None => fail(what, self.message()),
		}
	}
}

/// The value of a check, or an abort naming `what` where no caller can take its status.
pub fn check<T>(checked: Result<T, Status>, what: &str) -> T {
	checked.unwrap_or_else(|status| status.fail(what))
}

thread_local! {
	/// The C function whose call, future, or returned value held the borrow this thread's
	/// last failed status met, as a guard's `held_by` named it: null if none did, or none is
	/// known.
	static HOLDER: Cell<*const c_char> = const { Cell::new(std::ptr::null()) };
}

/// What `<prefix>_status_holder` returns: the C function whose call, future, or returned
/// value held the borrow this thread's last failed status met, if one is known, as only a
/// [`Status::Exclusive`] or [`Status::Borrowed`] may.
pub fn status_holder() -> Option<&'static CStr> {
	let holder = HOLDER.get();
	// SAFETY: only `held_by` names a holder, with a C string that is `'static`.
	(!holder.is_null()).then(|| unsafe { CStr::from_ptr(holder) })
}

/// [`status_holder`] as C takes it: null for none.
pub fn status_holder_ptr() -> *const c_char {
	HOLDER.get()
}

/// The [`status_holder`] a call lent to another thread leaves there, which the lending
/// thread takes as its own with the status the call wrote.
#[derive(Default)]
pub struct Carry(AtomicPtr<c_char>);

impl Carry {
	/// Start with no borrow holder.
	pub const fn new() -> Self {
		Self(AtomicPtr::new(std::ptr::null_mut()))
	}

	/// Keep this thread's holder: on the thread that ran the call, before it tells the
	/// lending thread the call returned.
	pub fn keep(&self) {
		self.0.store(HOLDER.get().cast_mut(), Ordering::Relaxed);
	}

	/// Make the kept holder this thread's: on the lending thread, once told.
	pub fn give(&self) {
		HOLDER.set(self.0.load(Ordering::Relaxed));
	}
}

/// Fail a C function with `status`: write it through the function's `out`, returning a
/// zeroed value the caller ignores, or abort naming `what` if `out` is null, as a C caller
/// that takes no status passes.
///
/// # Safety
/// `out` is null or points where an `int32_t` goes, and a zeroed `R` is a valid value.
#[cold]
pub unsafe fn failed<R>(out: *mut i32, status: Status, what: &str) -> R {
	// Only a check meeting another's borrow names its holder, which it just did.
	if !matches!(status, Status::Exclusive | Status::Borrowed) {
		HOLDER.set(std::ptr::null());
	}
	if out.is_null() {
		status.fail(what);
	}
	// SAFETY: the caller's contract.
	unsafe {
		out.write(status as i32);
		std::mem::zeroed()
	}
}

/// `s` for as long as the program runs, for a parameter that must be `'static`: each
/// distinct string is leaked once and lent to every later call with equal content, so the
/// strings held grow only with the distinct ones passed.
pub fn intern(s: &str) -> &'static str {
	static INTERNED: std::sync::Mutex<std::collections::BTreeSet<&'static str>> =
		std::sync::Mutex::new(std::collections::BTreeSet::new());
	let mut interned = INTERNED.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
	if let Some(&s) = interned.get(s) {
		return s;
	}
	let s: &'static str = Box::leak(Box::from(s));
	interned.insert(s);
	s
}

/// `b` for as long as the program runs, as [`intern`] keeps a string: keyed by its
/// contents, never by the caller's pointer, which the caller may free or reuse.
pub fn intern_bytes(b: &[u8]) -> &'static [u8] {
	static INTERNED: std::sync::Mutex<std::collections::BTreeSet<&'static [u8]>> =
		std::sync::Mutex::new(std::collections::BTreeSet::new());
	let mut interned = INTERNED.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
	if let Some(&b) = interned.get(b) {
		return b;
	}
	let b: &'static [u8] = Box::leak(Box::from(b));
	interned.insert(b);
	b
}

/// An `Arc` of another crate's type, held erased behind a handle with none of its API, so
/// the export names neither the type nor its crate. Rust takes it back as the `Arc` it
/// gave, and a handle of another such type aborts. A clone clones the `Arc` itself, so
/// Rust counts each handle as an owner.
pub struct Opaque(Box<dyn Held>);

/// An `Arc<T>` of any `T`, a trait object's too, erased.
trait Held: Send + Sync {
	fn any(&self) -> &dyn std::any::Any;
	fn clone_box(&self) -> Box<dyn Held>;
}

impl<T: ?Sized + Send + Sync + 'static> Held for Arc<T> {
	fn any(&self) -> &dyn std::any::Any {
		self
	}

	fn clone_box(&self) -> Box<dyn Held> {
		Box::new(Arc::clone(self))
	}
}

impl Clone for Opaque {
	fn clone(&self) -> Self {
		Self(self.0.clone_box())
	}
}

impl Opaque {
	pub fn new<T: ?Sized + Send + Sync + 'static>(value: Arc<T>) -> Self {
		Self(Box::new(value))
	}

	/// The `Arc` it holds, lent.
	pub fn get<T: ?Sized + Send + Sync + 'static>(&self, what: &str) -> &Arc<T> {
		(self.0.any().downcast_ref()).unwrap_or_else(|| fail(what, "an opaque handle holds another type"))
	}

	/// A clone of the `Arc` it holds.
	pub fn arc<T: ?Sized + Send + Sync + 'static>(&self, what: &str) -> Arc<T> {
		Arc::clone(self.get(what))
	}
}

/// An argument a future borrows, kept in place on the heap until the future is dropped.
pub struct Pinned<T>(std::ptr::NonNull<T>);

// It owns its `T`, as a `Box` does.
unsafe impl<T: Send> Send for Pinned<T> {}
unsafe impl<T: Sync> Sync for Pinned<T> {}

impl<T> Pinned<T> {
	pub fn new(value: T) -> Self {
		Self(std::ptr::NonNull::from(Box::leak(Box::new(value))))
	}

	/// The value, lent past this borrow of its holder.
	///
	/// # Safety
	///
	/// Called once, and the borrow ends before the holder drops, as [`Holding`] ensures.
	pub unsafe fn get(&self) -> &'static mut T {
		unsafe { &mut *self.0.as_ptr() }
	}
}

impl<T> Drop for Pinned<T> {
	fn drop(&mut self) {
		drop(unsafe { Box::from_raw(self.0.as_ptr()) });
	}
}

/// A future and the arguments it borrows, which drop after it: fields drop in order.
pub struct Holding<F, H> {
	future: F,
	_held: H,
}

impl<F, H> Holding<F, H> {
	pub fn new(future: F, held: H) -> Self {
		Self { future, _held: held }
	}
}

impl<F: std::future::Future, H> std::future::Future for Holding<F, H> {
	type Output = F::Output;

	fn poll(self: std::pin::Pin<&mut Self>, cx: &mut std::task::Context<'_>) -> std::task::Poll<F::Output> {
		// The future is pinned with its holder and never moves out; the held values are
		// never pinned.
		unsafe { self.map_unchecked_mut(|holding| &mut holding.future) }.poll(cx)
	}
}

/// Another crate's value, held erased by its handle, which the glue never names.
pub struct Owned(Box<dyn std::any::Any + Send + Sync>);

impl Owned {
	pub fn new<T: Send + Sync + 'static>(value: T) -> Self {
		Self(Box::new(value))
	}

	/// The value it holds, lent.
	pub fn get<T: 'static>(&self, what: &str) -> &T {
		(self.0.downcast_ref()).unwrap_or_else(|| fail(what, "an opaque handle holds another type"))
	}

	/// The value it holds, lent exclusively.
	pub fn get_mut<T: 'static>(&mut self, what: &str) -> &mut T {
		(self.0.downcast_mut()).unwrap_or_else(|| fail(what, "an opaque handle holds another type"))
	}

	/// The value it holds, taken back.
	pub fn take<T: 'static>(self, what: &str) -> T {
		*(self.0.downcast()).unwrap_or_else(|_| fail(what, "an opaque handle holds another type"))
	}
}

/// The number of `rust2-std`'s ABI: the layout of every type it shares between libraries and of
/// [`Vtable`], and their contracts, with what an export's binding relies on of its language's std
/// package. Each library returns it from `<prefix>_std_abi`, which a binding checks once as it
/// loads; a breaking change to any of them bumps it.
pub const ABI: u32 = 2;

/// What every owner of a returned [`Buf`] points at first: the functions of the library
/// that made it, through which any other library in the process frees, shares, or reads
/// it. Each is safe to call on any thread, as a library's own `buf_free` is.
#[repr(C)]
pub struct Vtable {
	/// The [`ABI`] the owning library was built with; the only field a library of another
	/// ABI may read.
	pub abi: u32,
	/// Free the owner, as its library's `buf_free` does.
	pub free: unsafe extern "C" fn(owner: *mut c_void),
	/// A second owner of the same bytes, as its library's `buf_clone` makes.
	pub share: unsafe extern "C" fn(owner: *mut c_void) -> *mut c_void,
	/// The whole buffer the owner holds, still owned by it.
	pub view: unsafe extern "C" fn(owner: *mut c_void) -> Buf,
}

/// This library's owner of a returned buffer: its vtable, then the bytes, and once a
/// `std_ref` borrows them, the lender node that borrow names.
#[repr(C)]
struct Owner {
	vtable: &'static Vtable,
	bytes: bytes::Bytes,
	/// Made by the first `<prefix>_buf_as_ref`, so a buffer no borrow names takes no node.
	node: OnceLock<&'static Node>,
}

/// This library's vtable, a `static` so that its address, which tells an owner of this
/// library from another's, is one.
static VTABLE: Vtable = Vtable {
	abi: ABI,
	free: owner_free,
	share: owner_share,
	view: owner_view,
};

impl Owner {
	fn new(bytes: bytes::Bytes) -> *mut c_void {
		Box::into_raw(Box::new(Self {
			vtable: &VTABLE,
			bytes,
			node: OnceLock::new(),
		}))
		.cast()
	}

	/// The node a borrow of its bytes names. Its bytes never change while it lives, so only
	/// its drop, as the buffer is freed or moved into a call, ends a borrow.
	fn node(&self) -> &'static Node {
		self.node.get_or_init(|| Node::make(0, 0, Live::default()))
	}

	/// The owner `owner` points at, if this library made it; else its library's vtable.
	///
	/// # Safety
	/// `owner` came from some library's `Buf`, and is not yet freed.
	unsafe fn of<'a>(owner: *mut c_void, what: &str) -> Result<&'a Self, &'static Vtable> {
		if owner.addr() & 1 != 0 {
			fail(what, "a copy-only string cannot be shared, lent or taken");
		}
		// SAFETY: the caller's contract: every owner starts with a pointer to its vtable.
		let vtable = unsafe { *owner.cast::<*const Vtable>() };
		if std::ptr::eq(vtable, &VTABLE) {
			// SAFETY: this library's, so an `Owner`.
			return Ok(unsafe { &*owner.cast::<Self>() });
		}
		// Only the ABI number is read before it matches: another ABI's vtable may be shorter.
		// SAFETY: every ABI's vtable starts with its number.
		let abi = unsafe { vtable.cast::<u32>().read() };
		if abi != ABI {
			fail(
				what,
				&format!("a buffer's library has std ABI {abi}, and this one {ABI}"),
			);
		}
		// SAFETY: a vtable of this ABI, which lives as long as its library.
		Err(unsafe { &*vtable })
	}
}

impl Drop for Owner {
	fn drop(&mut self) {
		if let Some(node) = self.node.get() {
			// No use holds the bytes as their owner goes, as none races a free.
			if node.borrow.take(&TABLE, TAKEN).is_err() {
				fail(
					"a buffer's owner",
					"it was freed or moved into a call while a use of a std_ref of it held it",
				);
			}
			// SAFETY: the lock is taken, and the owner going was the node's one holder.
			unsafe { node.free() };
		}
	}
}

unsafe extern "C" fn owner_free(owner: *mut c_void) {
	// SAFETY: the vtable's contract: an owner of this library, freed once.
	drop(unsafe { Box::from_raw(owner.cast::<Owner>()) });
}

unsafe extern "C" fn owner_share(owner: *mut c_void) -> *mut c_void {
	// SAFETY: the vtable's contract: an owner of this library, not yet freed.
	Owner::new(unsafe { &*owner.cast::<Owner>() }.bytes.clone())
}

/// Where an empty buffer or array Rust hands a caller points: a real address, never the
/// dangling one an empty slice has, which a garbage collector scanning the caller's stack, as
/// Go's does, rejects as no pointer at all. Aligned for any element.
#[repr(align(16))]
struct Empty([u8; 16]);

static EMPTY: Empty = Empty([0; 16]);

/// The address of `items` that Rust hands a caller: [`EMPTY`]'s where there are none.
fn address<T>(items: &[T]) -> *const T {
	match items.is_empty() {
		true => (&raw const EMPTY).cast(),
		false => items.as_ptr(),
	}
}

unsafe extern "C" fn owner_view(owner: *mut c_void) -> Buf {
	// SAFETY: the vtable's contract: an owner of this library, not yet freed.
	let bytes = &unsafe { &*owner.cast::<Owner>() }.bytes;
	Buf {
		ptr: address(bytes),
		len: bytes.len(),
		owner,
	}
}

/// Another library's owner, held by a `Bytes` that frees it through its vtable once the
/// last of them drops.
struct Foreign {
	owner: *mut c_void,
	free: unsafe extern "C" fn(*mut c_void),
	ptr: *const u8,
	len: usize,
}

// SAFETY: a vtable's functions run on any thread, and the bytes never change while owned.
unsafe impl Send for Foreign {}

impl AsRef<[u8]> for Foreign {
	fn as_ref(&self) -> &[u8] {
		match self.len {
			0 => &[],
			// SAFETY: the owner's bytes, which live until it is freed.
			len => unsafe { std::slice::from_raw_parts(self.ptr, len) },
		}
	}
}

impl Drop for Foreign {
	fn drop(&mut self) {
		// SAFETY: the owner is this one's, freed once.
		unsafe { (self.free)(self.owner) }
	}
}

/// Bytes across the ABI. Returned, an owned buffer the caller frees once. Passed in by
/// value, one with an owner is Rust's, which it takes without a copy, through the owner's
/// [`Vtable`] when another library made it, and one without is a view it copies or borrows
/// for the call; behind a pointer, as an array's items are, it is only read. A null `ptr`
/// is `None`. A binding-only [`Buf::copied_string`] is opaque except for its
/// bytes and must be freed intact by its producing library.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Buf {
	pub ptr: *const u8,
	pub len: usize,
	pub owner: *mut c_void,
}

/// What a [`Buf::text`] view's `owner` points at: no owner, but the mark that its bytes are
/// UTF-8, which no C caller can name, as no library exports it.
static TEXT: u16 = 0;

impl Buf {
	pub const NONE: Self = Self {
		ptr: std::ptr::null(),
		len: 0,
		owner: std::ptr::null_mut(),
	};

	pub fn is_none(&self) -> bool {
		self.ptr.is_null()
	}

	/// A view of `text`, for the call alone, which this library's glue reads as text without
	/// checking it again: what a binding's own entry points, which no C caller reaches, pass
	/// for text its runtime checked once, where it was made.
	pub fn text(text: &str) -> Self {
		Self {
			ptr: address(text.as_bytes()),
			len: text.len(),
			owner: (&raw const TEXT).cast_mut().cast(),
		}
	}

	/// Whether it is a [`Self::text`] view, whose bytes are UTF-8.
	fn is_text(&self) -> bool {
		std::ptr::eq(self.owner.cast_const().cast(), &raw const TEXT)
	}

	/// Whether it has an owner, which a view, [`Self::text`]'s included, has not.
	fn has_owner(&self) -> bool {
		!self.owner.is_null() && !self.is_text()
	}

	/// The bytes a caller passed in, which it keeps, borrowed no longer than the buffer
	/// is, so nothing kept past the call can hold them.
	///
	/// # Safety
	/// `ptr` points at `len` readable bytes while `self` lives.
	pub unsafe fn bytes(&self, what: &str) -> &[u8] {
		match (self.ptr.is_null(), self.len) {
			(_, 0) => &[],
			(true, _) => fail(what, "a buffer has a length but no pointer"),
			// SAFETY: the caller's contract.
			(false, len) => unsafe { std::slice::from_raw_parts(self.ptr, len) },
		}
	}

	/// Take an owned buffer or share its range when the caller keeps it. Copy a view.
	///
	/// # Safety
	/// As [`Self::bytes`]. Any non-null owner other than [`Self::text`]'s marker came
	/// from a library's [`Self::owned`] and is live for the call. With `take`, nothing
	/// else frees that owner.
	pub unsafe fn bytes_in(self, what: &str, take: bool) -> bytes::Bytes {
		if !self.has_owner() {
			// SAFETY: the caller lends readable bytes for the call.
			return bytes::Bytes::copy_from_slice(unsafe { self.bytes(what) });
		}
		if take {
			// SAFETY: the caller transfers this owner.
			return unsafe { self.take(what) };
		}
		// SAFETY: the caller keeps the owner live through this read.
		self.range(unsafe { self.shared(what) }, what)
	}

	/// As [`Self::bytes_in`], as a `Vec`, which reuses an owner's allocation it alone holds.
	///
	/// # Safety
	/// As [`Self::bytes_in`].
	pub unsafe fn vec_in(self, what: &str, take: bool) -> Vec<u8> {
		match take && self.has_owner() {
			// SAFETY: the caller's contract.
			true => Vec::from(unsafe { self.take(what) }),
			// SAFETY: the caller's contract.
			false => unsafe { self.bytes(what) }.to_vec(),
		}
	}

	/// As [`Self::vec_in`], checked to be UTF-8.
	///
	/// # Safety
	/// As [`Self::bytes_in`].
	pub unsafe fn string_in(self, what: &str, take: bool) -> String {
		let text = self.is_text();
		// SAFETY: the caller's contract.
		let bytes = unsafe { self.vec_in(what, take) };
		if text {
			// SAFETY: a text view's bytes are UTF-8.
			return unsafe { String::from_utf8_unchecked(bytes) };
		}
		match String::from_utf8(bytes) {
			Ok(s) => s,
			Err(_) => fail(what, "a string is not UTF-8"),
		}
	}

	/// As [`Self::vec_in`], as a path: its bytes as the OS holds them on Unix and WASI, WTF-8 on
	/// Windows, else UTF-8.
	///
	/// # Safety
	/// As [`Self::bytes_in`].
	pub unsafe fn path_in(self, what: &str, take: bool) -> std::path::PathBuf {
		// SAFETY: the caller's contract.
		let bytes = unsafe { self.vec_in(what, take) };
		#[cfg(any(unix, target_os = "wasi"))]
		{
			use bytes_os::OsStringExt;
			std::path::PathBuf::from(std::ffi::OsString::from_vec(bytes))
		}
		#[cfg(not(any(unix, target_os = "wasi")))]
		match String::from_utf8(bytes) {
			Ok(s) => std::path::PathBuf::from(s),
			Err(err) => decoded(err.as_bytes(), what),
		}
	}

	/// A path a caller passed in for the call alone, as [`Self::hold`] holds its bytes.
	///
	/// # Safety
	/// As [`Self::hold`].
	pub unsafe fn hold_path<'a>(self, what: &str) -> HeldPath<'a> {
		// SAFETY: the caller's contract.
		let held = unsafe { self.hold(what) };
		#[cfg(not(any(unix, target_os = "wasi")))]
		if std::str::from_utf8(held.bytes()).is_err() {
			return HeldPath::Decoded(decoded(held.bytes(), what));
		}
		HeldPath::Held(held)
	}

	/// The bytes a caller passed in for the call alone: taken where it has an owner, which
	/// they free after, else borrowed.
	///
	/// # Safety
	/// As [`Self::bytes_in`] taking.
	pub unsafe fn hold<'a>(self, what: &str) -> Hold<'a> {
		match self.has_owner() {
			// SAFETY: the caller's contract; a view lives as long as the call.
			false if self.is_text() => Hold::Text(unsafe {
				std::str::from_utf8_unchecked(std::slice::from_raw_parts(self.bytes(what).as_ptr(), self.len))
			}),
			// SAFETY: the caller's contract; a view lives as long as the call.
			false => Hold::Lent(unsafe { std::slice::from_raw_parts(self.bytes(what).as_ptr(), self.len) }),
			// SAFETY: the caller's contract.
			true => Hold::Owned(unsafe { self.take(what) }),
		}
	}

	/// The bytes an owned buffer holds, taken from its owner: `ptr` and `len` may be any
	/// range of them, as a caller slices a buffer Rust returned. Another library's stay in
	/// place, freed through its vtable once the last `Bytes` sharing them drops.
	///
	/// # Safety
	/// `owner` came from some library's [`Self::owned`], and is freed by nothing else.
	unsafe fn take(self, what: &str) -> bytes::Bytes {
		// SAFETY: the caller's contract.
		let bytes = match unsafe { Owner::of(self.owner, what) } {
			// SAFETY: this library's, taken once.
			Ok(_) => std::mem::take(&mut unsafe { Box::from_raw(self.owner.cast::<Owner>()) }.bytes),
			Err(vtable) => {
				// SAFETY: the caller's contract.
				let whole = unsafe { (vtable.view)(self.owner) };
				bytes::Bytes::from_owner(Foreign {
					owner: self.owner,
					free: vtable.free,
					ptr: whole.ptr,
					len: whole.len,
				})
			}
		};
		self.range(bytes, what)
	}

	/// The caller may have narrowed the buffer while its owner still spans all the bytes.
	fn range(self, bytes: bytes::Bytes, what: &str) -> bytes::Bytes {
		let start = (self.ptr as usize).wrapping_sub(bytes.as_ptr() as usize);
		match self.len {
			0 => bytes::Bytes::new(),
			// Whole, as is: a slice of bytes made from a `Vec` would allocate to share them.
			len if start == 0 && len == bytes.len() => bytes,
			_ if start <= bytes.len() && self.len <= bytes.len() - start => bytes.slice(start..start + self.len),
			_ => fail(what, "a buffer's bytes are not its owner's"),
		}
	}

	/// A second owner of an owned buffer's bytes, sharing them: what a caller passes Rust
	/// while it keeps the buffer.
	///
	/// # Safety
	/// `owner` came from some library's [`Self::owned`], and is not yet freed.
	pub unsafe fn share(self, what: &str) -> Self {
		if !self.has_owner() {
			fail(what, "a buffer has no owner to share");
		}
		// SAFETY: the caller's contract.
		let owner = match unsafe { Owner::of(self.owner, what) } {
			Ok(owner) => Owner::new(owner.bytes.clone()),
			// SAFETY: the caller's contract.
			Err(vtable) => unsafe { (vtable.share)(self.owner) },
		};
		Self { owner, ..self }
	}

	/// The whole of the bytes an owned buffer's owner holds, shared with it, which stays the
	/// caller's.
	///
	/// # Safety
	/// As [`Self::share`].
	pub unsafe fn shared(&self, what: &str) -> bytes::Bytes {
		// SAFETY: the caller's contract.
		match unsafe { Owner::of(self.owner, what) } {
			Ok(owner) => owner.bytes.clone(),
			// SAFETY: the caller's contract; the second owner is the `Bytes`'.
			Err(_) => unsafe { Self::of_owner(self.share(what).owner).take(what) },
		}
	}

	/// The string a caller passed in, which it keeps.
	///
	/// # Safety
	/// As [`Self::bytes`].
	pub unsafe fn str(&self, what: &str) -> &str {
		// SAFETY: the caller's contract.
		let bytes = unsafe { self.bytes(what) };
		if self.is_text() {
			// SAFETY: a text view's bytes are UTF-8.
			return unsafe { std::str::from_utf8_unchecked(bytes) };
		}
		match std::str::from_utf8(bytes) {
			Ok(s) => s,
			Err(_) => fail(what, "a string is not UTF-8"),
		}
	}

	/// A view of bytes Rust keeps, for a callback to read during its call.
	pub fn view(bytes: &[u8]) -> Self {
		Self {
			ptr: address(bytes),
			len: bytes.len(),
			owner: std::ptr::null_mut(),
		}
	}

	/// Bytes handed to the caller, which frees them.
	pub fn owned(bytes: bytes::Bytes) -> Self {
		let ptr = address(&bytes);
		let len = bytes.len();
		let owner = Owner::new(bytes);
		Self { ptr, len, owner }
	}

	pub fn string(string: String) -> Self {
		Self::owned(string.into())
	}

	/// UTF-8 for a binding that copies the whole return and calls this library's
	/// `free` once. Never lend, share, narrow or pass this back as an input.
	pub fn copied_string(string: String) -> Self {
		if string.capacity() == 0 {
			return Self::view(&[]);
		}
		let mut bytes = std::mem::ManuallyDrop::new(string.into_bytes());
		// A byte allocation is at most isize::MAX. The low bit distinguishes its
		// capacity from every aligned vtable owner and TEXT. Complement the word
		// so small capacities never look like invalid low pointers to Go's GC.
		Self {
			ptr: bytes.as_mut_ptr(),
			len: bytes.len(),
			owner: std::ptr::without_provenance_mut(!(bytes.capacity() << 1)),
		}
	}

	#[cfg_attr(not(feature = "web"), allow(unused_mut, reason = "only the web shrinks it"))]
	pub fn vec(mut vec: Vec<u8>) -> Self {
		// The web binding budgets the bytes it holds lent by their length, so their buffer
		// keeps no spare capacity; wasi-libc's allocator shrinks it in place.
		#[cfg(feature = "web")]
		vec.shrink_to_fit();
		Self::owned(vec.into())
	}

	/// A path handed to the caller: its bytes as the OS holds them on Unix and WASI, else as
	/// Rust encodes them: WTF-8 on Windows, which is UTF-8 for any path that has a UTF-8
	/// form.
	pub fn path_buf(path: std::path::PathBuf) -> Self {
		Self::vec(path.into_os_string().into_encoded_bytes())
	}

	/// The buffer `owner` holds, as [`Self::owned`] returned it.
	///
	/// # Safety
	/// `owner` came from some library's [`Self::owned`], and is not yet freed.
	pub unsafe fn of_owner(owner: *mut c_void) -> Self {
		// SAFETY: the caller's contract.
		match unsafe { Owner::of(owner, "of_owner") } {
			Ok(own) => Self {
				ptr: address(&own.bytes),
				len: own.bytes.len(),
				owner,
			},
			// SAFETY: the caller's contract.
			Err(vtable) => unsafe { (vtable.view)(owner) },
		}
	}

	/// The string in a buffer C returned Rust, as `<prefix>_buf_copy` made it, which Rust
	/// now owns.
	///
	/// # Safety
	/// `owner` is null or came from some library's [`Self::owned`], and is not yet freed.
	pub unsafe fn take_string(self, what: &str) -> String {
		if !self.has_owner() {
			fail(what, "a returned buffer is not one buf_copy made");
		}
		// SAFETY: the caller's contract.
		unsafe { self.string_in(what, true) }
	}

	/// A `&[u8]` of an owned buffer's bytes, `ptr` and `len` any range of them as a caller
	/// slices one, naming its owner, so a use after the buffer is freed or moved into a call
	/// fails with [`Status::Outlived`]: what `<prefix>_buf_as_ref` makes.
	///
	/// # Safety
	/// `owner` is null or came from some library's [`Self::owned`], and is not yet freed.
	pub unsafe fn lend(self, what: &str) -> BytesRef {
		if !self.has_owner() {
			fail(
				what,
				"a buffer with no owner lends no std_ref: copy it with buf_copy first",
			);
		}
		// SAFETY: the caller's contract.
		let Ok(owner) = (unsafe { Owner::of(self.owner, what) }) else {
			fail(
				what,
				"a buffer another library made lends no std_ref here: copy it with buf_copy first",
			)
		};
		let start = (self.ptr as usize).wrapping_sub(owner.bytes.as_ptr() as usize);
		let ptr = match self.len {
			0 => address::<u8>(&[]),
			len if start <= owner.bytes.len() && len <= owner.bytes.len() - start => self.ptr,
			_ => fail(what, "a buffer's bytes are not its owner's"),
		};
		BytesRef {
			raw: Ref::new(ptr.cast(), self.len, &[Lend::owned(owner.node(), false)]),
		}
	}

	/// A `&str` of an owned buffer's bytes, as [`Self::lend`] makes a `&[u8]`, checked to be
	/// UTF-8 here, once, so no use checks them again: what `<prefix>_str_as_ref` makes.
	///
	/// # Safety
	/// As [`Self::lend`].
	pub unsafe fn lend_str(self, what: &str) -> StrRef {
		// SAFETY: the caller's contract.
		let bytes = unsafe { self.lend(what) };
		// SAFETY: `lend` checked the range is the owner's, which the caller's contract keeps.
		let text = unsafe { std::slice::from_raw_parts(bytes.raw.ptr.cast::<u8>(), bytes.raw.len) };
		if std::str::from_utf8(text).is_err() {
			fail(what, "a string is not UTF-8");
		}
		StrRef { bytes }
	}

	/// Free a buffer Rust returned, through its library's vtable; a view or `None` frees
	/// nothing.
	///
	/// # Safety
	/// An unmodified [`Self::copied_string`] from this library, a view, or a buffer
	/// from some library's [`Self::owned`]. Each allocation is freed once.
	pub unsafe fn free(self) {
		if !self.has_owner() {
			return;
		}
		if self.owner.addr() & 1 != 0 {
			let capacity = !self.owner.addr() >> 1;
			// SAFETY: only copied_string sets the tag. It kept the allocation's
			// original pointer even when empty and transferred it to this free.
			drop(unsafe { Vec::from_raw_parts(self.ptr.cast_mut(), self.len, capacity) });
			return;
		}
		// SAFETY: the caller's contract.
		match unsafe { Owner::of(self.owner, "buf_free") } {
			// SAFETY: the caller's contract.
			Ok(_) => drop(unsafe { Box::from_raw(self.owner.cast::<Owner>()) }),
			// SAFETY: the caller's contract.
			Err(vtable) => unsafe { (vtable.free)(self.owner) },
		}
	}
}

/// Bytes passed in for a call: a view borrowed for it, a [`Buf::text`] view, or a buffer Rust
/// took, freed after.
pub enum Hold<'a> {
	Lent(&'a [u8]),
	Text(&'a str),
	Owned(bytes::Bytes),
}

impl Hold<'_> {
	pub fn bytes(&self) -> &[u8] {
		match self {
			Self::Lent(bytes) => bytes,
			Self::Text(text) => text.as_bytes(),
			Self::Owned(bytes) => bytes,
		}
	}

	pub fn str(&self, what: &str) -> &str {
		if let Self::Text(text) = self {
			return text;
		}
		match std::str::from_utf8(self.bytes()) {
			Ok(s) => s,
			Err(_) => fail(what, "a string is not UTF-8"),
		}
	}
}

/// The `OsStr` extensions of a platform whose paths are any bytes, as Unix's and WASI's are.
#[cfg(unix)]
use std::os::unix::ffi as bytes_os;
#[cfg(target_os = "wasi")]
use std::os::wasi::ffi as bytes_os;

/// A path passed in for a call: the bytes [`Hold`] holds, or on a platform whose paths
/// are not bytes, what they decode to where they are not UTF-8.
pub enum HeldPath<'a> {
	Held(Hold<'a>),
	#[cfg(not(any(unix, target_os = "wasi")))]
	Decoded(std::path::PathBuf),
}

impl HeldPath<'_> {
	pub fn path(&self) -> &std::path::Path {
		match self {
			#[cfg(any(unix, target_os = "wasi"))]
			Self::Held(held) => {
				use bytes_os::OsStrExt;
				std::path::Path::new(std::ffi::OsStr::from_bytes(held.bytes()))
			}
			// UTF-8, or else decoded.
			#[cfg(not(any(unix, target_os = "wasi")))]
			Self::Held(held) => std::path::Path::new(std::str::from_utf8(held.bytes()).unwrap_or_default()),
			#[cfg(not(any(unix, target_os = "wasi")))]
			Self::Decoded(path) => path,
		}
	}
}

/// The path a caller's bytes encode that are not UTF-8: on Windows, WTF-8, as Rust
/// encodes a name that is not UTF-16, any other aborting; elsewhere, none.
#[cfg(not(any(unix, target_os = "wasi")))]
#[cold]
fn decoded(bytes: &[u8], what: &str) -> std::path::PathBuf {
	#[cfg(windows)]
	if let Some(wide) = wtf8(bytes) {
		use std::os::windows::ffi::OsStringExt;
		return std::ffi::OsString::from_wide(&wide).into();
	}
	let _ = bytes;
	fail(what, "a path is not as this platform encodes one")
}

/// The UTF-16 units of WTF-8 `bytes`, if they are: UTF-8 but for a surrogate alone,
/// encoded on its own as UTF-8 would a scalar, but never a lead and a trail together,
/// which WTF-8 encodes as the scalar they make.
pub fn wtf8(bytes: &[u8]) -> Option<Vec<u16>> {
	let mut wide = Vec::with_capacity(bytes.len());
	let (mut rest, mut lead) = (bytes, false);
	loop {
		let (text, after) = match std::str::from_utf8(rest) {
			Ok(text) => (text, &[][..]),
			Err(err) => {
				let (valid, after) = rest.split_at(err.valid_up_to());
				// SAFETY: UTF-8 up to there.
				(unsafe { std::str::from_utf8_unchecked(valid) }, after)
			}
		};
		if !text.is_empty() {
			wide.extend(text.encode_utf16());
			lead = false;
		}
		let [0xED, b @ 0xA0..=0xBF, c @ 0x80..=0xBF, ..] = *after else {
			return after.is_empty().then_some(wide);
		};
		let unit = 0xD000 | u16::from(b & 0x3F) << 6 | u16::from(c & 0x3F);
		let trail = unit >= 0xDC00;
		if trail && lead {
			return None;
		}
		wide.push(unit);
		lead = !trail;
		rest = &after[3..];
	}
}

/// `u128`, as its two halves.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct U128 {
	pub lo: u64,
	pub hi: u64,
}

impl U128 {
	pub fn lift(self) -> u128 {
		u128::from(self.hi) << 64 | u128::from(self.lo)
	}

	pub fn lower(v: u128) -> Self {
		Self {
			lo: v as u64,
			hi: (v >> 64) as u64,
		}
	}
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Duration {
	pub secs: u64,
	pub nanos: u32,
}

impl Duration {
	pub fn lift(self, what: &str) -> std::time::Duration {
		if self.nanos >= 1_000_000_000 {
			fail(what, "a duration has a billion nanoseconds or more");
		}
		std::time::Duration::new(self.secs, self.nanos)
	}

	pub fn lower(duration: std::time::Duration) -> Self {
		Self {
			secs: duration.as_secs(),
			nanos: duration.subsec_nanos(),
		}
	}
}

/// `std::net::Ipv4Addr`, in network order.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Ipv4Addr {
	pub octets: [u8; 4],
}

impl Ipv4Addr {
	pub fn lift(self) -> std::net::Ipv4Addr {
		self.octets.into()
	}

	pub fn lower(ip: std::net::Ipv4Addr) -> Self {
		Self { octets: ip.octets() }
	}
}

/// `std::net::Ipv6Addr`, in network order.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Ipv6Addr {
	pub octets: [u8; 16],
}

impl Ipv6Addr {
	pub fn lift(self) -> std::net::Ipv6Addr {
		self.octets.into()
	}

	pub fn lower(ip: std::net::Ipv6Addr) -> Self {
		Self { octets: ip.octets() }
	}
}

/// An [`IpAddr`]'s address, of the family its `v6` names.
#[repr(C)]
#[derive(Clone, Copy)]
pub union Ip {
	pub v4: Ipv4Addr,
	pub v6: Ipv6Addr,
}

/// `std::net::IpAddr`: `ip.v6` if `v6`, else `ip.v4`.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct IpAddr {
	pub v6: bool,
	pub ip: Ip,
}

impl IpAddr {
	/// # Safety
	///
	/// `ip`'s member that `v6` names is initialized: a C caller wrote it, or [`lower`](Self::lower) did.
	pub unsafe fn lift(self) -> std::net::IpAddr {
		// SAFETY: `v6` names an initialized member, as the caller guarantees.
		match self.v6 {
			true => unsafe { self.ip.v6 }.lift().into(),
			false => unsafe { self.ip.v4 }.lift().into(),
		}
	}

	pub fn lower(ip: std::net::IpAddr) -> Self {
		// The other family's bytes are zero, not uninitialized, for a caller copying them.
		let mut c = Self {
			v6: ip.is_ipv6(),
			ip: Ip {
				v6: Ipv6Addr { octets: [0; 16] },
			},
		};
		match ip {
			std::net::IpAddr::V4(v4) => c.ip.v4 = Ipv4Addr::lower(v4),
			std::net::IpAddr::V6(v6) => c.ip.v6 = Ipv6Addr::lower(v6),
		}
		c
	}
}

/// `std::net::SocketAddrV4`, its port in the host's order.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SocketAddrV4 {
	pub ip: Ipv4Addr,
	pub port: u16,
}

impl SocketAddrV4 {
	pub fn lift(self) -> std::net::SocketAddrV4 {
		std::net::SocketAddrV4::new(self.ip.lift(), self.port)
	}

	pub fn lower(addr: std::net::SocketAddrV4) -> Self {
		Self {
			ip: Ipv4Addr::lower(*addr.ip()),
			port: addr.port(),
		}
	}
}

/// `std::net::SocketAddrV6`, its port in the host's order.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SocketAddrV6 {
	pub ip: Ipv6Addr,
	pub port: u16,
	pub flowinfo: u32,
	pub scope_id: u32,
}

impl SocketAddrV6 {
	pub fn lift(self) -> std::net::SocketAddrV6 {
		std::net::SocketAddrV6::new(self.ip.lift(), self.port, self.flowinfo, self.scope_id)
	}

	pub fn lower(addr: std::net::SocketAddrV6) -> Self {
		Self {
			ip: Ipv6Addr::lower(*addr.ip()),
			port: addr.port(),
			flowinfo: addr.flowinfo(),
			scope_id: addr.scope_id(),
		}
	}
}

/// A [`SocketAddr`]'s address, of the family its `v6` names.
#[repr(C)]
#[derive(Clone, Copy)]
pub union Socket {
	pub v4: SocketAddrV4,
	pub v6: SocketAddrV6,
}

/// `std::net::SocketAddr`: `addr.v6` if `v6`, else `addr.v4`.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SocketAddr {
	pub v6: bool,
	pub addr: Socket,
}

impl SocketAddr {
	/// # Safety
	///
	/// `addr`'s member that `v6` names is initialized: a C caller wrote it, or [`lower`](Self::lower) did.
	pub unsafe fn lift(self) -> std::net::SocketAddr {
		// SAFETY: `v6` names an initialized member, as the caller guarantees.
		match self.v6 {
			true => unsafe { self.addr.v6 }.lift().into(),
			false => unsafe { self.addr.v4 }.lift().into(),
		}
	}

	pub fn lower(addr: std::net::SocketAddr) -> Self {
		// The other family's bytes are zero, not uninitialized, for a caller copying them.
		let mut c = Self {
			v6: addr.is_ipv6(),
			addr: Socket {
				v6: SocketAddrV6::lower(std::net::SocketAddrV6::new(std::net::Ipv6Addr::UNSPECIFIED, 0, 0, 0)),
			},
		};
		match addr {
			std::net::SocketAddr::V4(v4) => c.addr.v4 = SocketAddrV4::lower(v4),
			std::net::SocketAddr::V6(v6) => c.addr.v6 = SocketAddrV6::lower(v6),
		}
		c
	}
}

/// `Vec<T>` across the ABI, as an array of its elements' C values. Passed in, a view Rust
/// copies each element out of and never frees. Returned, an array the caller frees once,
/// with what its first `len` elements hold. A null `ptr` is `None`.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct List<T> {
	pub ptr: *const T,
	pub len: usize,
	pub owner: *mut c_void,
}

impl<T: Copy> List<T> {
	pub const NONE: Self = Self {
		ptr: std::ptr::null(),
		len: 0,
		owner: std::ptr::null_mut(),
	};

	pub fn is_none(&self) -> bool {
		self.ptr.is_null()
	}

	/// The elements a caller passed in, which it keeps.
	///
	/// # Safety
	/// `ptr` points at `len` readable elements while `self` lives.
	pub unsafe fn items(&self, what: &str) -> &[T] {
		match (self.ptr.is_null(), self.len) {
			(_, 0) => &[],
			(true, _) => fail(what, "an array has a length but no pointer"),
			// SAFETY: the caller's contract.
			(false, len) => unsafe { std::slice::from_raw_parts(self.ptr, len) },
		}
	}

	/// Elements handed to the caller, which frees them.
	pub fn owned(items: Vec<T>) -> Self {
		let items = Box::new(items);
		Self {
			ptr: address(&items),
			len: items.len(),
			owner: Box::into_raw(items).cast(),
		}
	}

	/// Free an array Rust returned, after `each` frees what each of its first `len`
	/// elements holds: a binding that took the elements frees the array with `len` 0.
	///
	/// # Safety
	/// `owner` is null or came from [`Self::owned`], and is freed once.
	pub unsafe fn free(self, what: &str, each: impl Fn(T)) {
		if self.owner.is_null() {
			return;
		}
		// SAFETY: the caller's contract.
		let items = unsafe { Box::from_raw(self.owner.cast::<Vec<T>>()) };
		if !std::ptr::eq(self.ptr, address(&items)) || self.len > items.len() {
			fail(what, "an array is not as Rust returned it");
		}
		items[..self.len].iter().copied().for_each(each);
	}
}

/// `std::ops::Range`.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Range<T> {
	pub start: T,
	pub end: T,
}

impl<T> Range<T> {
	pub fn lift(self) -> std::ops::Range<T> {
		self.start..self.end
	}

	pub fn lower(range: std::ops::Range<T>) -> Self {
		Self {
			start: range.start,
			end: range.end,
		}
	}
}

/// `std::ops::Bound`: its kind, and the value of an included or excluded bound.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Bound<T> {
	pub kind: i32,
	pub value: T,
}

const UNBOUNDED: i32 = 0;
const INCLUDED: i32 = 1;
const EXCLUDED: i32 = 2;

impl<T: Default> Bound<T> {
	pub fn lift(self, what: &str) -> std::ops::Bound<T> {
		match self.kind {
			UNBOUNDED => std::ops::Bound::Unbounded,
			INCLUDED => std::ops::Bound::Included(self.value),
			EXCLUDED => std::ops::Bound::Excluded(self.value),
			_ => fail(what, "a bound's kind is invalid"),
		}
	}

	pub fn lower(bound: std::ops::Bound<T>) -> Self {
		let (kind, value) = match bound {
			std::ops::Bound::Unbounded => (UNBOUNDED, T::default()),
			std::ops::Bound::Included(value) => (INCLUDED, value),
			std::ops::Bound::Excluded(value) => (EXCLUDED, value),
		};
		Self { kind, value }
	}
}

/// `(Bound<T>, Bound<T>)`, the form a `RangeBounds<T>` parameter takes.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Bounds<T> {
	pub start: Bound<T>,
	pub end: Bound<T>,
}

impl<T: Default> Bounds<T> {
	pub fn lift(self, what: &str) -> (std::ops::Bound<T>, std::ops::Bound<T>) {
		(self.start.lift(what), self.end.lift(what))
	}

	pub fn lower((start, end): (std::ops::Bound<T>, std::ops::Bound<T>)) -> Self {
		Self {
			start: Bound::lower(start),
			end: Bound::lower(end),
		}
	}
}

pub fn char(code: u32, what: &str) -> char {
	char::from_u32(code).unwrap_or_else(|| fail(what, "a char is not a Unicode scalar value"))
}

/// Columns of [`TABLE`]: threads borrowing at once before two share one.
const COLUMNS: usize = 64;
/// Rows of [`TABLE`]: handles one thread borrows at once before two share a slot.
const ROWS: usize = 64;

#[repr(align(64))]
struct Slots([AtomicUsize; COLUMNS * ROWS]);

static SLOTS: Slots = Slots([const { AtomicUsize::new(0) }; COLUMNS * ROWS]);
/// Where shared borrows of contended handles go instead of their counts.
static TABLE: Table<'static> = Table::new(&SLOTS.0, ROWS);

/// Wait for another thread to finish a step of a handle's borrow check, which runs no code
/// but the check's: spinning briefly, then yielding in case that thread is descheduled.
fn relax(spins: &mut u32) {
	match *spins < 64 {
		true => std::hint::spin_loop(),
		false => std::thread::yield_now(),
	}
	*spins += 1;
}

/// How many lender nodes a thread takes from the shared pool at once, which it makes as many
/// of when the pool is empty.
const NODES: usize = 32;

/// A [`Ticket`]'s column before a borrow of it asked for one.
const NO_COLUMN: usize = usize::MAX;

/// This thread's column of [`TABLE`]: threads take them in turn, so no two of the first
/// [`COLUMNS`] share one. A thread past its thread locals' teardown takes the first.
fn column() -> usize {
	static NEXT: AtomicUsize = AtomicUsize::new(0);
	thread_local!(static COLUMN: std::cell::Cell<usize> = const { std::cell::Cell::new(usize::MAX) });
	COLUMN
		.try_with(|column| {
			if column.get() == usize::MAX {
				column.set(NEXT.fetch_add(1, Ordering::Relaxed) % COLUMNS);
			}
			column.get()
		})
		.unwrap_or(0)
}

/// An unchecked Copy handle with no escaping borrows. Keep even a returned
/// Arc's allocation alive while skipping the lender and its synchronization.
pub struct Plain<T>(std::marker::PhantomData<T>);

impl<T: Copy + Send + Sync + 'static> Plain<T> {
	/// Own a copy until the caller frees its handle.
	pub fn new(value: T) -> *const c_void {
		Self::of_arc(Arc::new(value))
	}

	/// Transfer one strong count to the caller.
	pub fn of_arc(value: Arc<T>) -> *const c_void {
		Arc::into_raw(value).cast()
	}

	/// Read a live handle for this call.
	///
	/// # Safety
	/// The handle came from this type and stays live for the borrow.
	pub unsafe fn peek<'a>(handle: *const c_void, what: &str) -> Peek<'a, T> {
		if handle.is_null() {
			fail(what, "a handle is null");
		}
		// SAFETY: the caller keeps this Arc count alive.
		Peek(unsafe { &*handle.cast::<T>() })
	}

	/// No operation holds a conflicting borrow of this type.
	///
	/// # Safety
	/// As [`Self::peek`].
	pub unsafe fn borrowed(handle: *const c_void, what: &str) -> bool {
		// SAFETY: the caller's contract.
		let _ = unsafe { Self::peek(handle, what) };
		false
	}

	/// Release the caller's count.
	///
	/// # Safety
	/// The handle is null or a live handle of this type, released once.
	pub unsafe fn free(handle: *const c_void) {
		if !handle.is_null() {
			// SAFETY: the caller returns the count from of_arc exactly once.
			drop(unsafe { Arc::from_raw(handle.cast::<T>()) });
		}
	}
}

/// A value behind a handle: shared through an `Arc`, and borrowed as Rust borrows it, with
/// the borrow checked at run time by its [`Node`], which says how. A value that is not
/// `Sync` is shared on one thread at a time: its lock is that thread's id, and the node's
/// `depth` counts its borrows, which only that thread touches.
pub struct Object<T> {
	/// The value's borrow state, which outlives the handle, so a borrow lent from the value
	/// fails once it is gone rather than reading it.
	node: &'static Node,
	/// The value a lent handle points at, where Rust lent it, or null if it owns `value`.
	lent: *mut T,
	value: UnsafeCell<MaybeUninit<T>>,
	/// For a handle a call returned lent from another's value, that handle, which keeps the
	/// value this one points into until this one is freed.
	lender: Option<Arc<dyn Send + Sync>>,
	/// For a value a call returned borrowing another handle's value exclusively, that borrow,
	/// given back only once the value dropped, wherever it drops. Touched only by what
	/// holds the value as [`TAKEN`], or by the last reference's drop.
	loan: UnsafeCell<Option<Loan>>,
	/// Whether `loan` started out holding a borrow, so moving the value out fails but into a
	/// call that ends the value with the borrow: never changes.
	held: bool,
	/// Whether the value is an `Arc`'s, which `loan` holds a count of and `lent` points into:
	/// shared, as an `Arc` lends it, so borrowing it exclusively or moving it out fails, and
	/// a close drops the count. Never changes.
	arced: bool,
}

/// An exclusive borrow of another handle's value, which a value Rust returned borrowing it
/// holds: given back once the last value sharing it drops, as clones of a borrowing value
/// share their borrow in Rust.
#[derive(Clone)]
pub struct Loan(#[expect(dead_code, reason = "held for its drop")] Arc<dyn Send + Sync>);

impl<T: Send + 'static> ExclusiveArc<T> {
	/// The value, borrowed for as long as the loan it becomes lives.
	///
	/// # Safety
	/// What the returned reference lends outlives neither this nor the [`Loan`] it becomes.
	pub unsafe fn lend<'a>(&mut self) -> &'a mut T {
		self.changed = true;
		// SAFETY: the exclusive borrow is held, for as long as the caller's contract says.
		unsafe { &mut *self.object.value() }
	}

	/// This borrow, held by the value a call returned borrowing it.
	pub fn loan(self) -> Loan {
		Loan(Arc::new(self))
	}
}

/// A value that is not `Send`, held by a handle that keeps it on the thread that made it:
/// every borrow, move, and drop of it checks it is on that thread, or for a drop, queues
/// it there. So a handle to it may cross threads, which the type says to the runtime.
/// Code reaches one only through `Object`'s unsafe functions, whose caller keeps it, and any
/// clone of it, on that thread: it is `Send` for the runtime alone.
#[repr(transparent)]
pub struct Unsent<T>(T);

// SAFETY: only an `Object` holds one, made by `Object::unsent` and its kin, whose every use
// of it runs on its owner's thread, or for a drop, queues it there, and any other code
// keeps it there, as the type says.
unsafe impl<T> Send for Unsent<T> {}

impl Unsent<()> {
	/// The name of `U`, an `Unsent`, as the value it holds.
	fn named<U>() -> &'static str {
		let name = std::any::type_name::<U>();
		let inner = name
			.split_once("Unsent<")
			.and_then(|(_, inner)| inner.strip_suffix('>'));
		inner.unwrap_or(name)
	}
}

impl<T> Unsent<T> {
	/// The value, moved out on its thread.
	pub fn into_inner(self) -> T {
		self.0
	}

	/// A borrowed value, as a borrowed `Unsent` of it.
	fn from_ref(value: &T) -> &Self {
		// SAFETY: `repr(transparent)`.
		unsafe { &*std::ptr::from_ref(value).cast() }
	}

	fn from_mut(value: &mut T) -> &mut Self {
		// SAFETY: `repr(transparent)`.
		unsafe { &mut *std::ptr::from_mut(value).cast() }
	}
}

impl<T: Clone> Clone for Unsent<T> {
	fn clone(&self) -> Self {
		Self(self.0.clone())
	}
}

impl<T: Copy> Copy for Unsent<T> {}

impl<T> Deref for Unsent<T> {
	type Target = T;

	fn deref(&self) -> &T {
		&self.0
	}
}

impl<T> DerefMut for Unsent<T> {
	fn deref_mut(&mut self) -> &mut T {
		&mut self.0
	}
}

/// The handle a returned borrow was lent from, and its state then: the borrow lives while
/// the state stands, and each use holds the handle. A value that is not `Sync` is held on
/// the using thread for a use of a handle that is not `Sync` either, and otherwise pinned,
/// as the `Sync` handle's use may move to or be shared with any thread.
pub struct Lender {
	/// The lender's handle, which keeps its value as long as the borrow's handle lives.
	keep: Arc<dyn Send + Sync>,
	lend: Lend,
}

impl Node {
	/// Borrow the value for a use of a handle lent from it, if it still stands at `state`, as
	/// the `level`th handle a borrow on the thread in `column` holds, pinning a value that is
	/// not `Sync` if `pin`.
	fn hold(&self, state: u64, local: bool, pin: bool, column: &mut usize, level: u32) -> Result<u64, Status> {
		if self.state() != state {
			return Err(Status::Outlived);
		}
		let listed = match (local, pin) {
			(true, true) => self.acquire_pin(column, level),
			(true, false) => self.acquire_local(column, level),
			(false, _) => self.acquire(column, level),
		}
		// A lender moved out or dropped since outlived this handle, whose own value is not
		// the one gone.
		.map_err(|status| match status {
			Status::Moved => Status::Outlived,
			status => status,
		})?;
		if self.state() != state {
			self.unhold(local, pin, *column, level, listed);
			return Err(Status::Outlived);
		}
		Ok(listed)
	}

	/// End what [`Self::hold`] took.
	fn unhold(&self, local: bool, pin: bool, column: usize, level: u32, listed: u64) {
		match (local, pin) {
			(true, true) => self.release_pin(column, level, listed),
			(true, false) => self.release_local(column, level, listed),
			(false, _) => self.release(column, level, listed),
		}
	}
}

/// What a shared borrow of a handle took, to give back: which of the handle and the chain
/// of handles it was lent from went to the table, a bit each from the lowest, below the
/// column of the thread that put them there. One word, so a borrow comes back in registers.
#[derive(Clone, Copy)]
pub struct Ticket(u64);

/// The bits of a [`Ticket`] below its column: past as many nested lenders, which no export
/// makes, the count holds the rest.
const LEVELS: u32 = u64::BITS - COLUMNS.trailing_zeros();

impl Ticket {
	fn new(column: usize, listed: u64) -> Self {
		Self(listed | ((column % COLUMNS) as u64) << LEVELS)
	}

	fn column(self) -> usize {
		(self.0 >> LEVELS) as usize
	}

	fn listed(self) -> u64 {
		self.0 & ((1 << LEVELS) - 1)
	}
}

/// This thread's id for [`Object::borrow_local`]: the address of a 2-aligned slot no other
/// thread, live or exited, ever takes ([`os_thread`]), so it is neither 0 nor a sentinel,
/// and even, as the lock's exclusive marks are odd and `refs.rs` tags the low bit. A home
/// running a call, or a worker a binding's runtime hands a call to,
/// takes the id of the thread it acts for, which meanwhile takes a stand-in id but in a job
/// the worker waits on, so no two running threads share an id.
pub fn thread() -> usize {
	if let Some(id) = thread::acting() {
		return id;
	}
	#[cfg(feature = "node")]
	if let Some(id) = crate::relay::acting() {
		return id;
	}
	os_thread()
}

/// This OS thread's own [`thread`] id, whatever it acts as: a value that is not `Send` is
/// used on its thread alone, so its borrows there share one id, as Rust's do. The id is the
/// address of the thread's [`IdSlot`].
fn os_thread() -> usize {
	std::ptr::from_ref(id_slot()).addr()
}

thread_local!(static ID: Cell<Option<&'static IdSlot>> = const { Cell::new(None) });

/// This OS thread's [`IdSlot`], which it takes once from chunks never freed, so no later
/// thread takes it, as one would a thread-local's, and a borrow that outlives its thread, as
/// a derived node's tag does, passes no check on another.
fn id_slot() -> &'static IdSlot {
	/// Id slots per chunk.
	const CHUNK: usize = 64;
	/// Every chunk of id slots, the last with how many it has handed out: kept in a static,
	/// as the node pools keep theirs, so leak checkers reach them.
	static IDS: StaticMutex<(Vec<&'static [IdSlot]>, usize)> = StaticMutex::new((Vec::new(), CHUNK));
	ID.with(|id| match id.get() {
		None => {
			let mut ids = IDS.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
			let (chunks, used) = &mut *ids;
			if *used == CHUNK {
				chunks.push(Box::leak((0..CHUNK).map(|_| IdSlot::default()).collect()));
				*used = 0;
			}
			let chunk = chunks.last().expect("a chunk was just made");
			let mine = &chunk[*used];
			*used += 1;
			id.set(Some(mine));
			if Thread::homed() {
				let home = Thread::here();
				// SAFETY: Thread::serve keeps its record forever. A borrow must not
				// add a strong count, which would keep the home out of the idle pool.
				let _ = mine.home.set(unsafe { &*Arc::as_ptr(&home) });
			}
			// The thread's record marks the slot exited as it drops.
			Thread::watch_exit();
			mine
		}
		Some(mine) => mine,
	})
}

/// A thread's id slot, whose address is its [`os_thread`] id: 2-aligned, so the id is even.
#[derive(Default)]
#[repr(align(2))]
pub(crate) struct IdSlot {
	/// The home serving this slot, if Rust owns the thread.
	home: OnceLock<&'static Thread>,
	/// Set once the thread's record ran what other threads queued for it, in its thread
	/// locals' teardown.
	exited: AtomicBool,
}

impl IdSlot {
	/// Whether the thread exited: what stays on it is then used nowhere but in the rest of
	/// its own teardown.
	pub(crate) fn exited(&self) -> bool {
		self.exited.load(Ordering::Acquire)
	}
}

/// Whether the process is exiting on Windows, whose `ExitProcess` ends every other thread,
/// wherever it was, before running the exiting thread's thread-local destructors: a lock one
/// of those threads held stays held, so that teardown takes none. Not as a library unloads,
/// nor as a thread exits alone, whose teardown cleans up as ever.
#[cfg(windows)]
fn exiting() -> bool {
	// raw-dylib, so a static library of the export names no system library std's do not.
	// x86 imports it by its bare name, as ntdll exports it, not stdcall's decorated one.
	#[cfg_attr(not(target_arch = "x86"), link(name = "ntdll", kind = "raw-dylib"))]
	#[cfg_attr(
		target_arch = "x86",
		link(name = "ntdll", kind = "raw-dylib", import_name_type = "undecorated")
	)]
	unsafe extern "system" {
		/// True once `ExitProcess` began the loader's shutdown, as a `DLL_PROCESS_DETACH`
		/// whose reserved argument is not null says.
		fn RtlDllShutdownInProgress() -> u8;
	}
	// SAFETY: it takes nothing, and only reads the loader's state.
	unsafe { RtlDllShutdownInProgress() != 0 }
}

/// Whether the process is exiting where its other threads may have ended holding a lock:
/// never here, where no exit ends a thread before another's teardown.
#[cfg(not(windows))]
#[inline(always)]
const fn exiting() -> bool {
	false
}

/// Mark this thread exited, if it took an id, as its record's teardown ends.
fn exit_thread() {
	let _ = ID.try_with(|id| id.get().map(|mine| mine.exited.store(true, Ordering::Release)));
}

/// A [`thread`] id no thread holds, for one whose id another thread acts as meanwhile, as a
/// worker it lent a call to or a home its call waits on: the address of this, on its stack,
/// which no thread's own id slot shares and which is even. A borrow taken under it ends within the call that made it, so before it.
#[derive(Default)]
pub struct Stand(u16);

impl Stand {
	/// Its id, which stays its own while it is neither moved nor dropped.
	pub fn id(&self) -> usize {
		std::ptr::from_ref(&self.0) as usize
	}
}

// SAFETY: the value moves between threads only by `take` or an exclusive borrow, and is
// shared across threads only by `borrow` and `borrow_arc`, which require `Sync`.
unsafe impl<T: Send> Send for Object<T> {}
// SAFETY: as above.
unsafe impl<T: Send> Sync for Object<T> {}

impl Node {
	/// Borrow the value shared, as the `level`th handle of a borrow on the thread in
	/// `column`, or [`NO_COLUMN`] until a borrow needs it: the bits of the handles that went
	/// to the table, from `level` on.
	fn acquire(&self, column: &mut usize, level: u32) -> Result<u64, Status> {
		let table = (level < LEVELS).then_some(&TABLE);
		let listed = (self.borrow)
			.share(table, || {
				if *column == NO_COLUMN {
					*column = self::column();
				}
				*column
			})
			.map_err(|status| self.met(status))?;
		let listed = u64::from(listed) << level.min(LEVELS - 1);
		// This value is `Sync`, so its lenders are pinned.
		self.hold_lender(column, level + 1, true)
			.map(|lenders| listed | lenders)
			.inspect_err(|_| self.borrow.unshare(&TABLE, *column, listed != 0))
	}

	/// End a shared borrow [`Self::acquire`] took.
	fn release(&self, column: usize, level: u32, listed: u64) {
		self.release_lender(column, level + 1, listed, true);
		self.borrow
			.unshare(&TABLE, column, level < LEVELS && listed >> level & 1 != 0);
	}

	/// Borrow a value that is not `Sync` shared: any number of times on one thread, as
	/// Rust allows, and on no other thread meanwhile.
	fn acquire_local(&self, column: &mut usize, level: u32) -> Result<u64, Status> {
		self.own()?;
		self.borrow.local(self.me()).map_err(|status| self.met(status))?;
		// SAFETY: only the thread in the state touches `depth`.
		unsafe { *self.depth.get() += 1 };
		self.hold_lender(column, level + 1, false)
			.inspect_err(|_| self.unlocal())
	}

	/// End a shared borrow [`Self::acquire_local`] took, on its thread.
	fn release_local(&self, column: usize, level: u32, listed: u64) {
		self.release_lender(column, level + 1, listed, false);
		self.unlocal();
	}

	/// Pin a value that is not `Sync` for a use of a `Sync` handle lent from it, which may
	/// cross threads: no reference to this value is made, so pins from any threads coexist, and
	/// with one thread's local borrows.
	fn acquire_pin(&self, column: &mut usize, level: u32) -> Result<u64, Status> {
		// Only the owner drains queued drops. A pin elsewhere touches no value.
		if self.made().owner.as_ref().is_some_and(|owner| owner.is_here()) {
			Thread::drain_here();
		}
		self.borrow.pin().map_err(|status| self.met(status))?;
		self.hold_lender(column, level + 1, true)
			.inspect_err(|_| self.borrow.unpin())
	}

	/// End a pin [`Self::acquire_pin`] took, on any thread.
	fn release_pin(&self, column: usize, level: u32, listed: u64) {
		self.release_lender(column, level + 1, listed, true);
		self.borrow.unpin();
	}

	/// What its maker set, which the value holding it keeps live.
	fn made(&self) -> &Live {
		// SAFETY: every caller is a use of the value this belongs to, or of one lent from it,
		// which keeps its lender's handle.
		unsafe { self.live() }
	}

	/// [`Self::acquire`], as a [`Ticket`]: inlined, for a handle no other lent, as far as
	/// taking the count when no borrow contends for it. A direct use of the value, so it ends
	/// the value's `&mut` loan, as using a lender does under Rust's non-lexical lifetimes.
	#[inline(always)]
	fn shared(&self) -> Result<Ticket, Status> {
		if self.made().lender.is_none() && self.borrow.count() {
			let ticket = Ticket::new(NO_COLUMN, 0);
			if !self.loaned() {
				return Ok(ticket);
			}
			return self.end_loan(ticket);
		}
		self.shared_slow()
	}

	/// [`Self::shared`]'s count `ticket` of a value lent mutably: end the loan, or give the
	/// count back. Out of line, so each export's borrow inlines only a load to see no loan.
	#[cold]
	#[inline(never)]
	fn end_loan(&self, ticket: Ticket) -> Result<Ticket, Status> {
		match self.touch() {
			Ok(_) => Ok(ticket),
			Err(status) => {
				self.unshared(ticket);
				Err(unnamed(status))
			}
		}
	}

	#[inline(never)]
	fn shared_slow(&self) -> Result<Ticket, Status> {
		let mut column = NO_COLUMN;
		let listed = self.acquire(&mut column, 0)?;
		self.touch()
			.map_err(unnamed)
			.inspect_err(|_| self.release(column, 0, listed))?;
		Ok(Ticket::new(column, listed))
	}

	/// End a shared borrow [`Self::shared`] took.
	#[inline(always)]
	fn unshared(&self, ticket: Ticket) {
		if self.made().lender.is_some() {
			self.release_lender(ticket.column(), 1, ticket.listed(), true);
		}
		self.borrow.unshare(&TABLE, ticket.column(), ticket.listed() & 1 != 0);
	}

	/// The [`Ticket`] of a borrow [`Self::acquire_local`] takes, a direct use as
	/// [`Self::shared`]'s.
	fn local(&self) -> Result<Ticket, Status> {
		let mut column = NO_COLUMN;
		let listed = self.acquire_local(&mut column, 0)?;
		self.touch()
			.map_err(unnamed)
			.inspect_err(|_| self.release_local(column, 0, listed))?;
		Ok(Ticket::new(column, listed))
	}

	/// Count down this thread's borrows, letting go of the value at the last.
	fn unlocal(&self) {
		// SAFETY: this thread is the one in the state, so `depth` is its own.
		let depth = unsafe { &mut *self.depth.get() };
		*depth -= 1;
		if *depth == 0 {
			self.borrow.set(0);
		}
	}

	/// For a handle lent from another, hold that one for a use of this one.
	fn hold_lender(&self, column: &mut usize, level: u32, pin: bool) -> Result<u64, Status> {
		match self.made().lender.and_then(|lend| Some((lend.node()?, lend.state))) {
			Some(((node, local), state)) => node.hold(state, local, pin, column, level),
			None => Ok(0),
		}
	}

	fn release_lender(&self, column: usize, level: u32, listed: u64, pin: bool) {
		if let Some((node, local)) = self.made().lender.and_then(Lend::node) {
			node.unhold(local, pin, column, level, listed);
		}
	}

	/// The id this thread borrows the value by: the one it acts as, unless the value is not
	/// `Send`, which only its own thread uses.
	fn me(&self) -> usize {
		match self.made().owner {
			None => thread(),
			Some(_) => os_thread(),
		}
	}

	/// Whether this thread may use the value: any may, unless it is not `Send`.
	#[inline(always)]
	fn own(&self) -> Result<(), Status> {
		match &self.made().owner {
			None => Ok(()),
			Some(owner) => owner.own(),
		}
	}

	/// `status`, which a check of this value failed with, reported with the holder of the
	/// borrow it met, for `<prefix>_status_holder` to name.
	#[cold]
	fn met(&self, status: Status) -> Status {
		if matches!(status, Status::Exclusive | Status::Borrowed) {
			HOLDER.set(self.holder.load(Ordering::Relaxed));
		}
		status
	}
}

/// `status`, which a check met a borrow with that no node names the holder of, as a use
/// through a `&mut` loan or of a `RefMut` is: so `<prefix>_status_holder` names none rather
/// than an earlier failure's.
#[cold]
fn unnamed(status: Status) -> Status {
	if matches!(status, Status::Exclusive | Status::Borrowed) {
		HOLDER.set(std::ptr::null());
	}
	status
}

impl<T> Object<T> {
	/// A new handle owning `value`, which may outlive any borrow, so `value` holds none.
	pub fn new(value: T) -> *const c_void
	where
		T: 'static,
	{
		Self::owning(value, None)
	}

	fn owning(value: T, owner: Option<Arc<Thread>>) -> *const c_void
	where
		T: 'static,
	{
		Self::holding_by(value, None, owner)
	}

	/// A new handle owning `value`, which holds `loan`, the exclusive borrow of another
	/// handle's value it was returned borrowing: given back once `value` drops, and never
	/// carried out with the value but by a call that ends it, as [`Self::reserve_ending`]
	/// lets one.
	pub fn holding(value: T, loan: Option<Loan>) -> *const c_void
	where
		T: 'static,
	{
		Self::holding_by(value, loan, None)
	}

	fn holding_by(value: T, loan: Option<Loan>, owner: Option<Arc<Thread>>) -> *const c_void
	where
		T: 'static,
	{
		Arc::into_raw(Arc::new(Self {
			node: Node::make(0, 0, Live { owner, lender: None }),
			lent: std::ptr::null_mut(),
			value: UnsafeCell::new(MaybeUninit::new(value)),
			lender: None,
			held: loan.is_some(),
			arced: false,
			loan: UnsafeCell::new(loan),
		}))
		.cast()
	}

	/// A handle sharing the `Arc` a call returned: its value is borrowed shared, as an `Arc`
	/// lends it, until the handle is closed or freed, which drops its count.
	pub fn of_arc(value: Arc<T>) -> *const c_void
	where
		T: Send + Sync + 'static,
	{
		let lent = Arc::as_ptr(&value).cast_mut();
		Arc::into_raw(Arc::new(Self {
			node: Node::make(
				0,
				0,
				Live {
					owner: None,
					lender: None,
				},
			),
			lent,
			value: UnsafeCell::new(MaybeUninit::uninit()),
			lender: None,
			loan: UnsafeCell::new(Some(Loan(value))),
			held: false,
			arced: true,
		}))
		.cast()
	}

	/// A count of the `Arc` an [`Self::of_arc`] handle holds.
	///
	/// # Safety
	/// `self` is such a handle, its value not yet closed.
	unsafe fn arc_count(&self) -> Arc<T> {
		// SAFETY: `lent` is the pointer of the `Arc` its loan holds a count of, which keeps it.
		unsafe {
			Arc::increment_strong_count(self.lent);
			Arc::from_raw(self.lent)
		}
	}

	/// The `Arc` a call takes of a handle: a count of the one it shares, or a new one its
	/// owned value moves into, as `Arc::new` takes it, leaving the handle to be freed.
	///
	/// # Safety
	/// As [`Self::borrow`].
	pub unsafe fn arc_of(handle: *const c_void, what: &str) -> Result<Arc<T>, Status>
	where
		T: Send + Sync + 'static,
	{
		// SAFETY: the caller's contract.
		let object = unsafe { Self::get(handle, what) };
		if !object.arced {
			// SAFETY: as above.
			return Ok(Arc::new(unsafe { Self::take(handle, what) }?));
		}
		// A shared borrow, which fails once the handle was closed.
		let ticket = object.node.shared()?;
		// SAFETY: the borrow keeps the count the loan holds.
		let arc = unsafe { object.arc_count() };
		object.node.unshared(ticket);
		Ok(arc)
	}

	/// [`Self::reserve`] of the `Arc` [`Self::arc_of`] takes: an owned value is reserved to
	/// move out, and a shared one borrowed until `takes` drops, so [`Self::taken_arc`] takes
	/// its count once every check passed.
	///
	/// # Safety
	/// As [`Self::reserve`].
	pub unsafe fn reserve_arc<'a>(handle: *const c_void, takes: &mut Takes<'a>, what: &str) -> Result<(), Status>
	where
		T: Send + Sync + 'static,
	{
		// SAFETY: the caller's contract.
		match unsafe { Self::get(handle, what) }.arced {
			// SAFETY: as above.
			true => unsafe { Self::hold(handle, takes, what) },
			// SAFETY: as above.
			false => unsafe { Self::reserve(handle, takes, what) },
		}
	}

	/// The `Arc` [`Self::reserve_arc`] reserved, for a call whose `Takes` committed.
	///
	/// # Safety
	/// It did so for `handle`, and no other read moves its value out.
	pub unsafe fn taken_arc(handle: *const c_void) -> Arc<T>
	where
		T: Send + Sync + 'static,
	{
		// SAFETY: the caller's contract.
		let object = unsafe { &*handle.cast::<Self>() };
		match object.arced {
			// SAFETY: the hold keeps the count the loan holds.
			true => unsafe { object.arc_count() },
			// SAFETY: the caller's contract.
			false => Arc::new(unsafe { Self::taken(handle) }),
		}
	}

	/// A handle to `value`, which a call returned lent from `lender`'s value: shared, as a
	/// returned `&T` is, and borrowed as its own type is, until that value is borrowed
	/// exclusively, moved out, or freed, after which a use fails. It is never borrowed
	/// exclusively nor moved out itself.
	pub fn lent(value: &T, lender: Lender) -> *const c_void {
		Self::lent_by(value, lender, None)
	}

	fn lent_by(value: &T, lender: Lender, owner: Option<Arc<Thread>>) -> *const c_void {
		Arc::into_raw(Arc::new(Self {
			node: Node::make(
				0,
				0,
				Live {
					owner,
					lender: Some(lender.lend),
				},
			),
			lent: std::ptr::from_ref(value).cast_mut(),
			value: UnsafeCell::new(MaybeUninit::uninit()),
			lender: Some(lender.keep),
			loan: UnsafeCell::new(None),
			held: false,
			arced: false,
		}))
		.cast()
	}

	/// The handle a call borrowing it shared returns a borrow lent from, as a [`Lender`].
	///
	/// # Safety
	/// `handle` is a live handle of this type.
	pub unsafe fn lender(handle: *const c_void, what: &str) -> Lender
	where
		T: Send + Sync + 'static,
	{
		// SAFETY: the caller's contract.
		unsafe { Self::lender_of(handle, false, what) }
	}

	/// [`Self::lender`] of a value that is not `Sync`, held on one thread at a time.
	///
	/// # Safety
	/// As [`Self::lender`]. The local borrow being lent is held until publication.
	pub unsafe fn lender_local(handle: *const c_void, what: &str) -> Lender
	where
		T: Send + 'static,
	{
		// SAFETY: the caller's contract.
		unsafe { Self::lender_of(handle, true, what) }
	}

	/// # Safety
	/// As [`Self::lender`].
	unsafe fn lender_of(handle: *const c_void, local: bool, what: &str) -> Lender
	where
		T: Send + 'static,
	{
		// SAFETY: the caller's contract.
		let object = unsafe { Self::arc(handle, what) };
		let lend = Lend::owned(object.node, local);
		Lender { keep: object, lend }
	}

	/// The value: its own, or the one it was lent.
	fn value(&self) -> *mut T {
		match self.lent.is_null() {
			true => self.value.get().cast(),
			false => self.lent,
		}
	}

	/// # Safety
	/// `handle` is null or a live handle of this type.
	unsafe fn get<'a>(handle: *const c_void, what: &str) -> &'a Self {
		if handle.is_null() {
			fail(what, "a handle is null");
		}
		// SAFETY: the caller's contract.
		unsafe { &*handle.cast::<Self>() }
	}

	/// Take the value from no borrow to `to`, as an exclusive borrow or a move does. A value
	/// holding an exclusive lend moves out only as `ending` lets it, as the call it moves
	/// into then ends it with the lend.
	fn acquire_from_zero(&self, to: usize) -> Result<(), Status> {
		self.acquire_ending(to, false)
	}

	fn acquire_ending(&self, to: usize, ending: bool) -> Result<(), Status> {
		self.node.own()?;
		let moved = matches!(to, TAKEN | RESERVED);
		if self.lender.is_some() || self.arced || (moved && (!self.lent.is_null() || (self.held && !ending))) {
			return Err(Status::Lent);
		}
		self.node
			.borrow
			.take(&TABLE, to)
			.map_err(|status| self.node.met(status))
	}

	/// Borrow the value shared for a call.
	///
	/// # Safety
	/// `handle` is a live handle of this type, kept alive through the borrow.
	#[inline(always)]
	pub unsafe fn borrow<'a>(handle: *const c_void, what: &str) -> Result<Shared<'a, T>, Status>
	where
		T: Sync,
	{
		// SAFETY: the caller's contract.
		let object = unsafe { Self::get(handle, what) };
		let ticket = object.node.shared()?;
		Ok(Shared { object, ticket })
	}

	/// Borrow the value shared for a call, uncounted: no export borrows a value of its type
	/// exclusively, moves it out, or lends it, and it is `Sync`, so no borrow can conflict
	/// with this one, which costs no atomic operation.
	///
	/// # Safety
	/// As [`Self::borrow`], for such a type alone.
	pub unsafe fn peek<'a>(handle: *const c_void, what: &str) -> Peek<'a, T>
	where
		T: Sync,
	{
		// SAFETY: the caller's contract.
		Peek(unsafe { &*Self::get(handle, what).value() })
	}

	/// Borrow a value that is not `Sync` shared for a call: any number of times on one
	/// thread, as Rust allows, and on no other thread meanwhile.
	///
	/// # Safety
	/// As [`Self::borrow`].
	pub unsafe fn borrow_local<'a>(handle: *const c_void, what: &str) -> Result<Local<'a, T>, Status> {
		// SAFETY: the caller's contract.
		let object = unsafe { Self::get(handle, what) };
		let ticket = object.node.local()?;
		Ok(Local { object, ticket })
	}

	/// Borrow the value exclusively for a call.
	///
	/// # Safety
	/// As [`Self::borrow`].
	pub unsafe fn borrow_mut<'a>(handle: *const c_void, what: &str) -> Result<Exclusive<'a, T>, Status> {
		// SAFETY: the caller's contract.
		let object = unsafe { Self::get(handle, what) };
		object.acquire_from_zero(EXCLUSIVE)?;
		Ok(ExclusiveGuard::new(object))
	}

	/// Borrow the value shared for as long as a future runs, keeping the handle alive.
	///
	/// # Safety
	/// `handle` is a live handle of this type.
	pub unsafe fn borrow_arc(handle: *const c_void, what: &str) -> Result<SharedArc<T>, Status>
	where
		T: Sync,
	{
		// SAFETY: the caller's contract.
		let object = unsafe { Self::get(handle, what) };
		let ticket = object.node.shared()?;
		// SAFETY: as above.
		Ok(SharedArc {
			object: unsafe { Self::arc(handle, what) },
			ticket,
			holder: None,
		})
	}

	/// Borrow the value exclusively for as long as a future runs.
	///
	/// # Safety
	/// As [`Self::borrow_arc`].
	pub unsafe fn borrow_mut_arc(handle: *const c_void, what: &str) -> Result<ExclusiveArc<T>, Status> {
		// SAFETY: the caller's contract.
		let object = unsafe { Self::get(handle, what) };
		object.acquire_from_zero(EXCLUSIVE)?;
		// SAFETY: as above.
		let guard = ExclusiveGuard::new(unsafe { Self::arc(handle, what) });
		// A direct use, which ends the value's `&mut` loan, as a shared one does: a future
		// holding a value that is not `Sync` exclusively may never change it. Held alone, no
		// use through the loan is in progress.
		object.node.touch().map_err(unnamed)?;
		Ok(guard)
	}

	/// # Safety
	/// `handle` is a live handle of this type.
	unsafe fn arc(handle: *const c_void, what: &str) -> Arc<Self> {
		// SAFETY: the caller's contract.
		unsafe { Self::get(handle, what) };
		let ptr = handle.cast::<Self>();
		// SAFETY: a live handle holds a count, so one more keeps it alive.
		unsafe {
			Arc::increment_strong_count(ptr);
			Arc::from_raw(ptr)
		}
	}

	/// Lend `value` to C as a handle while `f` runs, shared as `&T` lends it.
	pub fn lend<R>(value: &T, what: &str, f: impl FnOnce(*const c_void) -> R) -> R
	where
		T: Sync,
	{
		Self::lending(std::ptr::from_ref(value).cast_mut(), 1, 0, None, what, f)
	}

	/// Lend a value that is not `Sync` shared, as [`Self::lend`], on this thread alone.
	pub fn lend_local<R>(value: &T, what: &str, f: impl FnOnce(*const c_void) -> R) -> R {
		Self::lending(std::ptr::from_ref(value).cast_mut(), thread(), 1, None, what, f)
	}

	/// Lend `value` exclusively, as `&mut T` lends it.
	pub fn lend_mut<R>(value: &mut T, what: &str, f: impl FnOnce(*const c_void) -> R) -> R {
		Self::lending(std::ptr::from_mut(value), 0, 0, None, what, f)
	}

	/// Lend the value at `ptr` to C as a handle while `f` runs, holding the borrow `state`
	/// and `depth` describe, if any, so C borrows it no further than Rust lent it. C may
	/// neither move it out, nor free the handle, nor keep a borrow past `f`.
	fn lending<R>(
		ptr: *mut T,
		state: usize,
		depth: usize,
		owner: Option<Arc<Thread>>,
		what: &str,
		f: impl FnOnce(*const c_void) -> R,
	) -> R {
		let object = Arc::new(Self {
			node: Node::make(state, depth, Live { owner, lender: None }),
			lent: ptr,
			value: UnsafeCell::new(MaybeUninit::uninit()),
			lender: None,
			loan: UnsafeCell::new(None),
			held: false,
			arced: false,
		});
		// A second count, which a free by C would take, so the handle outlives it.
		let spare = Arc::clone(&object);
		// Checked however `f` ends, so a closure unwinding with a failed check of what it
		// returned cannot keep the handle past the value either.
		let lent = Lent { object, state, what };
		let result = f(Arc::as_ptr(&lent.object).cast());
		drop(lent);
		drop(spare);
		result
	}

	/// Whether a call or a future borrows the value, so moving it out would fail. A value
	/// moved out is not, so the move fails as moved.
	///
	/// # Safety
	/// As [`Self::borrow`].
	pub unsafe fn borrowed(handle: *const c_void, what: &str) -> bool {
		// SAFETY: the caller's contract.
		let object = unsafe { Self::get(handle, what) };
		object.node.borrow.borrowed(&TABLE)
	}

	/// Move the value out, leaving the handle to be freed.
	///
	/// # Safety
	/// As [`Self::borrow`].
	pub unsafe fn take(handle: *const c_void, what: &str) -> Result<T, Status> {
		// SAFETY: the caller's contract.
		unsafe { Self::get(handle, what) }.acquire_from_zero(TAKEN)?;
		// SAFETY: as above, and the value is reserved.
		Ok(unsafe { Self::taken(handle) })
	}

	/// Reserve the value to move out once every other check of the call passed, which
	/// [`Self::taken`] then does: `takes` gives it back if the call fails first.
	///
	/// # Safety
	/// As [`Self::borrow`], kept alive until `takes` commits or drops.
	pub unsafe fn reserve<'a>(handle: *const c_void, takes: &mut Takes<'a>, what: &str) -> Result<(), Status> {
		// SAFETY: the caller's contract.
		let object = unsafe { Self::get(handle, what) };
		object.acquire_from_zero(RESERVED)?;
		// SAFETY: the state outlives `takes`, by the caller's contract; a pointer to it,
		// so the value's type need not.
		takes.push(&object.node.borrow);
		Ok(())
	}

	/// [`Self::reserve`] for a call the value ends in, as its lifetimes name nothing else
	/// the call takes or returns: a value holding an exclusive lend may move out into it,
	/// and [`Self::end`] gives the lend back once the call returns.
	///
	/// # Safety
	/// As [`Self::reserve`].
	pub unsafe fn reserve_ending<'a>(handle: *const c_void, takes: &mut Takes<'a>, what: &str) -> Result<(), Status> {
		// SAFETY: the caller's contract.
		let object = unsafe { Self::get(handle, what) };
		object.acquire_ending(RESERVED, true)?;
		takes.push(&object.node.borrow);
		Ok(())
	}

	/// Give back the exclusive lend a value moved out by [`Self::reserve_ending`] held, now
	/// that the call it moved into returned, and the value with it.
	///
	/// # Safety
	/// `handle` is a live handle of this type whose value such a call moved out.
	pub unsafe fn end(handle: *const c_void) {
		// SAFETY: the caller's contract: TAKEN excludes every other use of the loan.
		drop(unsafe { (*(*handle.cast::<Self>()).loan.get()).take() });
	}

	/// Fail a call whose signature would carry a borrow out of the value, or let the value
	/// outlive it, if the value holds an exclusive lend, whose borrow lasts only as long as
	/// the value.
	///
	/// # Safety
	/// `handle` is null or a live handle of this type.
	pub unsafe fn unheld(handle: *const c_void, what: &str) -> Result<(), Status> {
		// SAFETY: the caller's contract; `held` never changes.
		match !handle.is_null() && unsafe { Self::get(handle, what) }.held {
			true => Err(Status::Lent),
			false => Ok(()),
		}
	}

	/// Borrow a `Copy` value shared until `takes` drops, so [`Self::held`] copies it out
	/// once the call's moves commit, and no check after them can fail.
	///
	/// # Safety
	/// As [`Self::reserve`].
	pub unsafe fn hold<'a>(handle: *const c_void, takes: &mut Takes<'a>, what: &str) -> Result<(), Status>
	where
		T: Sync,
	{
		// SAFETY: the caller's contract.
		let object = unsafe { Self::get(handle, what) };
		let ticket = object.node.shared()?;
		takes.held.push((handle, ticket, Self::unhold));
		Ok(())
	}

	/// [`Self::hold`], for a value that is not `Sync`.
	///
	/// # Safety
	/// As [`Self::reserve`].
	pub unsafe fn hold_local<'a>(handle: *const c_void, takes: &mut Takes<'a>, what: &str) -> Result<(), Status> {
		// SAFETY: the caller's contract.
		let object = unsafe { Self::get(handle, what) };
		let ticket = object.node.local()?;
		takes.held.push((handle, ticket, Self::unhold_local));
		Ok(())
	}

	/// # Safety
	/// [`Self::hold`] borrowed `handle`'s value, and this ends that borrow.
	unsafe fn unhold(handle: *const c_void, ticket: Ticket) {
		// SAFETY: the caller's contract.
		unsafe { &*handle.cast::<Self>() }.node.unshared(ticket);
	}

	/// # Safety
	/// [`Self::hold_local`] borrowed `handle`'s value, and this ends that borrow.
	unsafe fn unhold_local(handle: *const c_void, ticket: Ticket) {
		// SAFETY: the caller's contract.
		unsafe { &*handle.cast::<Self>() }
			.node
			.release_local(ticket.column(), 0, ticket.listed());
	}

	/// A copy of the value [`Self::hold`] or [`Self::hold_local`] borrowed.
	///
	/// # Safety
	/// One of them borrowed `handle`'s value into a `Takes` not yet dropped.
	pub unsafe fn held(handle: *const c_void) -> T
	where
		T: Copy,
	{
		// SAFETY: the caller's contract: the borrow excludes every write.
		unsafe { *(*handle.cast::<Self>()).value() }
	}

	/// Move out the value [`Self::take`] took, or [`Self::reserve`] reserved for a call whose
	/// `Takes` committed, leaving the handle to be freed.
	///
	/// # Safety
	/// One of them did so for `handle`'s value, and no other read moves it out.
	pub unsafe fn taken(handle: *const c_void) -> T {
		// SAFETY: the caller's contract.
		let object = unsafe { &*handle.cast::<Self>() };
		object.node.bump();
		// SAFETY: TAKEN excludes every other access, and the value is never read again.
		unsafe { (*object.value.get()).assume_init_read() }
	}

	/// Drop the value now, as a move out would, leaving the handle to be freed: what a
	/// binding's close does, so a later use fails as moved, as Rust refuses a use after a
	/// drop. It fails, changing nothing, while a call or future borrows the value or a call
	/// reserved it to move out, as Rust refuses a drop under a borrow, and does nothing once
	/// the value is gone. A handle a call returned lent from another's value only stops
	/// lending it; one lent to C for a call fails, as Rust lent it. A value that is not
	/// `Send`, closed on another thread than its own, drops there later, as a free does.
	///
	/// A binding's close that claimed the handle closed, so that another close meeting it
	/// waits for its outcome, passes `commit`, which runs unless this fails, once it no
	/// longer can, before the value's `Drop`. Until then this runs none of the program's
	/// code, not even the drops other threads left this thread: so no code the waiting
	/// close may itself wait on, such as a `Drop` that hands it to a thread and joins that,
	/// runs before it returns. Those drops run after the value's own. One that would have
	/// let this pass runs only as the binding, refused, drains them and closes again, as
	/// [`close_drain`] has it do.
	///
	/// # Safety
	/// As [`Self::borrow`].
	pub unsafe fn close(handle: *const c_void, what: &str, commit: Option<impl FnOnce()>) -> Result<(), Status> {
		// SAFETY: the caller's contract.
		let object = unsafe { Self::get(handle, what) };
		let owner = &object.node.made().owner;
		let away = owner.as_ref().filter(|owner| !owner.is_here());
		// Off its own thread, a value that is not `Send` has nothing to drain here.
		let claimed = commit.is_some();
		let (first, after) = (away.is_none() && !claimed, away.is_none() && claimed);
		if first {
			object.node.own()?;
		}
		// A drop other threads left this one may have ended the borrow that refuses it. Each
		// refusal of a claimed close sets it, so the binding's `close_drain` right after reads
		// this attempt's, never an earlier one's.
		let refused = |status| {
			if claimed {
				SKIPPED.set(match after && owner.is_some() {
					true => handle,
					false => std::ptr::null(),
				});
			}
			Err(status)
		};
		if !object.lent.is_null() && object.lender.is_none() && !object.arced {
			return refused(Status::Lent);
		}
		match object.node.borrow.take(&TABLE, TAKEN) {
			Ok(()) => {}
			Err(Status::Moved) => {
				if let Some(commit) = commit {
					commit();
				}
				return Ok(());
			}
			Err(status) => return refused(object.node.met(status)),
		}
		object.node.bump();
		if let Some(commit) = commit {
			commit();
		}
		if object.lent.is_null() {
			// SAFETY: TAKEN excludes every other access to the loan.
			let loan = unsafe { (*object.loan.get()).take() };
			match away {
				Some(owner) => {
					// SAFETY: as below; the value moves out to drop on its own thread, before
					// the lend it holds is given back.
					let value = unsafe { (*object.value.get()).assume_init_read() };
					// SAFETY: the value is the owner's.
					unsafe { Dropped::new((value, loan), owner.clone(), Unsent::<()>::named::<T>()) }.send();
				}
				None => {
					// SAFETY: TAKEN excludes every other access, and `Drop` skips a taken value.
					unsafe { (*object.value.get()).assume_init_drop() };
					drop(loan);
				}
			}
		} else if object.arced {
			// SAFETY: TAKEN excludes every other access to the loan, the `Arc`'s count.
			drop(unsafe { (*object.loan.get()).take() });
		}
		if after {
			// The drops the check skipped, after the value's own, so none that unwinds skips
			// it.
			let _ = object.node.own();
		}
		Ok(())
	}

	/// The value of a handle a closure C implements returned Rust, which copies it out and
	/// frees the handle.
	///
	/// # Safety
	/// `handle` is a live handle of this type, which C gives up.
	pub unsafe fn returned(handle: *const c_void, what: &str) -> T
	where
		T: Copy,
	{
		// SAFETY: the caller's contract.
		let value = *check(unsafe { Self::borrow_local(handle, what) }, what);
		// SAFETY: as above; the borrow ended.
		unsafe { Self::free(handle) };
		value
	}

	/// Release the caller's handle.
	///
	/// # Safety
	/// `handle` is null or a live handle of this type, released once.
	pub unsafe fn free(handle: *const c_void) {
		if !handle.is_null() {
			// SAFETY: the caller's contract.
			let object = unsafe { Arc::from_raw(handle.cast::<Self>()) };
			// A future may still hold the value, but no handle lent from it outlives C's.
			object.node.bump();
			drop(object);
		}
	}
}

impl<T> Drop for Object<T> {
	fn drop(&mut self) {
		let node = self.node;
		if !self.lent.is_null() && self.lender.is_none() {
			// A handle lent for a call keeps the lock its lend left, which `Lent` found as lent:
			// the lend is over, and no use holds it.
			node.borrow.set(0);
		}
		// Whether the value is its own and still here: not lent, closed, or moved out. No use
		// holds it as its last handle goes, as none races a free.
		let here = match node.borrow.take(&TABLE, TAKEN) {
			Ok(()) => self.lent.is_null(),
			Err(Status::Moved) => false,
			Err(_) => fail(std::any::type_name::<T>(), "a handle was freed while a use held it"),
		};
		// SAFETY: the lock is taken, and this handle was the node's last holder.
		let mut owner = unsafe { node.free() };
		// Given back only once the value dropped, wherever it drops.
		let loan = self.loan.get_mut().take();
		if here {
			let value = self.value.get_mut();
			match owner.take_if(|owner| !owner.is_here()) {
				// A value that is not `Send` drops on its own thread.
				Some(owner) => {
					// SAFETY: as below; the value moves out to drop there, and nothing reads it here again.
					let value = unsafe { value.assume_init_read() };
					// SAFETY: the value is the owner's.
					unsafe { Dropped::new((value, loan), owner, Unsent::<()>::named::<T>()) }.send();
				}
				None => {
					// SAFETY: the last reference is gone, and the value is its own and never taken.
					unsafe { value.assume_init_drop() };
					drop(loan);
				}
			}
		} else {
			drop(loan);
		}
		// A handle whose value dropped already, as one closed or lent, may hold the last
		// record of its home but the home's own: letting go wakes the home to see so.
		if let Some(owner) = owner {
			Thread::let_go(owner);
		}
	}
}

impl<T> Object<Unsent<T>> {
	/// A new handle owning `value`, which is not `Send`, so stays on this thread: a use on
	/// another fails, and a free there drops it here.
	pub fn unsent(value: T) -> *const c_void
	where
		T: 'static,
	{
		Self::owning(Unsent(value), Some(Thread::here()))
	}

	/// [`Self::holding`] of a value that is not `Send`, on this thread.
	pub fn holding_unsent(value: T, loan: Option<Loan>) -> *const c_void
	where
		T: 'static,
	{
		Self::holding_by(Unsent(value), loan, Some(Thread::here()))
	}

	/// [`Self::lent`] of a value that is not `Send`, on this thread.
	pub fn lent_unsent(value: &T, lender: Lender) -> *const c_void {
		Self::lent_by(Unsent::from_ref(value), lender, Some(Thread::here()))
	}

	/// [`Self::lend_local`] of a value that is not `Send`, on this thread.
	pub fn lend_unsent<R>(value: &T, what: &str, f: impl FnOnce(*const c_void) -> R) -> R {
		let ptr = std::ptr::from_ref(Unsent::from_ref(value)).cast_mut();
		Self::lending(ptr, os_thread(), 1, Some(Thread::here()), what, f)
	}

	/// [`Self::lend_mut`] of a value that is not `Send`, on this thread.
	pub fn lend_mut_unsent<R>(value: &mut T, what: &str, f: impl FnOnce(*const c_void) -> R) -> R {
		Self::lending(
			std::ptr::from_mut(Unsent::from_mut(value)),
			0,
			0,
			Some(Thread::here()),
			what,
			f,
		)
	}
}

thread_local! {
	/// The handle whose claimed close [`Object::close`] last refused on this thread, if it
	/// did so without draining it first, as one unclaimed would have. A close run on a home
	/// for another thread skips nothing that matters: every drop queued before its job ran
	/// first, as the home's queue is first in, first out.
	static SKIPPED: std::cell::Cell<*const c_void> = const { std::cell::Cell::new(std::ptr::null()) };
}

/// What a binding's close runs as it waits on another close's undecided drop, with a null
/// `handle`, or once [`Object::close`] refused its own close of `handle`: what other
/// threads left this thread, which may be the close it waits on, queued for its home, or
/// a drop ending the borrow that refused it, which runs only if that refusal skipped the
/// drain. Whether it ran any then, so the close tries again, as one that drained first
/// would have passed or been refused after it.
pub fn close_drain(handle: *const c_void) -> bool {
	(handle.is_null() || SKIPPED.replace(std::ptr::null()) == handle) && Thread::drained_here()
}

impl<T> Object<T> {
	/// The thread `handle`'s value stays on, unless it is null: a call borrowing or moving
	/// it runs there if that is a home elsewhere, as the thread that made it.
	///
	/// # Safety
	/// `handle` is null or a live handle of this type, kept alive through the call.
	pub unsafe fn owner<'a>(handle: *const c_void) -> Option<&'a Thread> {
		if handle.is_null() {
			return None;
		}
		// SAFETY: the caller's contract; `owner` never changes while the handle lives.
		let object = unsafe { &*handle.cast::<Self>() };
		object.node.made().owner.as_deref()
	}

	/// The home of a typed borrow, if any. The actual use still checks the loan and thread.
	///
	/// # Safety
	/// As for [`Object::used_local`].
	pub unsafe fn ref_owner<'a>(r: Ref) -> Option<&'a Thread> {
		if r.is_owned() {
			// SAFETY: the caller keeps this handle alive during dispatch.
			unsafe { Self::owner(r.ptr) }
		} else {
			// SAFETY: the caller passes a borrow Rust made.
			unsafe { r.slot() }?.home.get().copied()
		}
	}
}

/// The values a call reserved to move out, given back unless it commits: so a call whose
/// later check fails moved nothing. A call's first few allocate nothing. It also holds the
/// `Copy` values the call copies out borrowed until it drops, after they are copied.
#[derive(Default)]
pub struct Takes<'a> {
	first: [Option<&'a Borrow>; 2],
	rest: Vec<&'a Borrow>,
	held: Vec<(*const c_void, Ticket, unsafe fn(*const c_void, Ticket))>,
}

impl<'a> Takes<'a> {
	fn push(&mut self, state: &'a Borrow) {
		match self.first.iter_mut().find(|slot| slot.is_none()) {
			Some(slot) => *slot = Some(state),
			None => self.rest.push(state),
		}
	}

	/// Mark every value reserved moved out, for the call to move out.
	pub fn commit(&mut self) {
		for state in self
			.first
			.iter_mut()
			.filter_map(Option::take)
			.chain(self.rest.drain(..))
		{
			state.set(TAKEN);
		}
	}
}

impl Drop for Takes<'_> {
	fn drop(&mut self) {
		for state in self.first.iter().flatten().chain(&self.rest) {
			state.set(0);
		}
		for (handle, ticket, unhold) in self.held.drain(..) {
			// SAFETY: `hold` or `hold_local` borrowed it, for this to end.
			unsafe { unhold(handle, ticket) };
		}
	}
}

/// Frees the buffers C handed Rust in arguments a call has not lifted yet, unless the call
/// lifts them: so a call a check refuses leaks none of what it was given.
pub struct Unlifted<F: FnOnce()>(Option<F>);

impl<F: FnOnce()> Unlifted<F> {
	pub fn new(release: F) -> Self {
		Self(Some(release))
	}

	/// The call passed its checks and lifts the arguments, which then own the buffers.
	pub fn lifted(mut self) {
		self.0 = None;
	}
}

impl<F: FnOnce()> Drop for Unlifted<F> {
	fn drop(&mut self) {
		if let Some(release) = self.0.take() {
			release();
		}
	}
}

/// What a call runs if a closure's failed check unwinds out of it, once dropped: ending what it
/// moved and writing back what it changed, as returning would.
pub struct Unwinding<F: FnOnce()>(::std::mem::ManuallyDrop<F>);

impl<F: FnOnce()> Unwinding<F> {
	pub fn new(after: F) -> Self {
		Self(::std::mem::ManuallyDrop::new(after))
	}

	/// The call returned, which runs what follows it itself.
	pub fn returned(self) {
		let mut this = ::std::mem::ManuallyDrop::new(self);
		// SAFETY: taken once, and `this` never drops.
		drop(unsafe { ::std::mem::ManuallyDrop::take(&mut this.0) });
	}
}

impl<F: FnOnce()> Drop for Unwinding<F> {
	fn drop(&mut self) {
		// SAFETY: taken once: `returned` never drops it.
		let after = unsafe { ::std::mem::ManuallyDrop::take(&mut self.0) };
		after();
	}
}

/// A value [`Object::lending`] lent, which checks once dropped that C gave the handle
/// back as it was lent.
struct Lent<'a, T> {
	object: Arc<Object<T>>,
	state: usize,
	what: &'a str,
}

impl<T> Drop for Lent<'_, T> {
	fn drop(&mut self) {
		match Arc::strong_count(&self.object) {
			2 if self.object.node.borrow.is(&TABLE, self.state) => {}
			1 => fail(self.what, "a lent handle was freed"),
			_ => fail(self.what, "a lent handle is still borrowed"),
		}
	}
}

pub struct Shared<'a, T> {
	object: &'a Object<T>,
	ticket: Ticket,
}

impl<T> Shared<'_, T> {
	/// The exclusive lend the value holds, for a clone of it to share.
	pub fn loan(&self) -> Option<Loan> {
		// SAFETY: the shared borrow excludes the TAKEN that alone changes the hold.
		unsafe { (*self.object.loan.get()).clone() }
	}

	/// The lender a `&T` this call returns lent from the value names: its node as this borrow
	/// left it.
	pub fn lends(&self) -> Lend {
		Lend::owned(self.object.node, false)
	}
}

impl<T> Deref for Shared<'_, T> {
	type Target = T;
	fn deref(&self) -> &T {
		// SAFETY: a shared borrow is held.
		unsafe { &*self.object.value() }
	}
}

impl<T> Drop for Shared<'_, T> {
	fn drop(&mut self) {
		self.object.node.unshared(self.ticket);
	}
}

/// [`Object::peek`]'s borrow, which ends with nothing to release.
pub struct Peek<'a, T>(&'a T);

impl<T> Deref for Peek<'_, T> {
	type Target = T;
	fn deref(&self) -> &T {
		self.0
	}
}

pub struct Local<'a, T> {
	object: &'a Object<T>,
	ticket: Ticket,
}

impl<T> Local<'_, T> {
	/// The exclusive lend the value holds, for a clone of it to share.
	pub fn loan(&self) -> Option<Loan> {
		// SAFETY: the shared borrow excludes the TAKEN that alone changes the hold.
		unsafe { (*self.object.loan.get()).clone() }
	}

	/// [`Shared::lends`], of a value held on one thread.
	pub fn lends(&self) -> Lend {
		Lend::owned(self.object.node, true)
	}
}

impl<T> Deref for Local<'_, T> {
	type Target = T;
	fn deref(&self) -> &T {
		// SAFETY: this thread holds the value shared.
		unsafe { &*self.object.value() }
	}
}

impl<T> Drop for Local<'_, T> {
	fn drop(&mut self) {
		(self.object.node).release_local(self.ticket.column(), 0, self.ticket.listed());
	}
}

/// An exclusive borrow, which once used to change the value ends every handle lent from it:
/// of an object by reference ([`Exclusive`]) or, for as long as a future runs, by `Arc`
/// ([`ExclusiveArc`]).
pub struct ExclusiveGuard<O: Deref<Target = Object<T>>, T> {
	object: O,
	changed: bool,
	/// The state this call lent the value mutably at, once it has.
	loan: Option<u64>,
	_ty: std::marker::PhantomData<fn() -> T>,
}

pub type Exclusive<'a, T> = ExclusiveGuard<&'a Object<T>, T>;
/// [`Exclusive`], for as long as a future runs.
pub type ExclusiveArc<T> = ExclusiveGuard<Arc<Object<T>>, T>;

impl<O: Deref<Target = Object<T>>, T> ExclusiveGuard<O, T> {
	fn new(object: O) -> Self {
		Self {
			object,
			changed: false,
			loan: None,
			_ty: std::marker::PhantomData,
		}
	}

	/// The lender a `&mut T`, or a `&T` through it, this call returns lent from the value
	/// names: its node lent mutably, which ends every borrow lent from it before, and which a
	/// direct use of the value ends in turn. One loan for every such borrow the call returns,
	/// as Rust lends them all from its one `&mut self`. `local` if the value is not `Sync`.
	pub fn lends_mut(&mut self, local: bool) -> Lend {
		// The loan moves the state on in place of the change the borrow ends with.
		self.changed = false;
		let node = self.object.node;
		let state = *self.loan.get_or_insert_with(|| node.lend_mut());
		Lend {
			state,
			..Lend::owned(node, local)
		}
	}

	/// This borrow, held by a call, a future, or a returned value the C function `holder`
	/// made, which a check it refuses meanwhile reports through `<prefix>_status_holder`.
	pub fn held_by(self, holder: &'static CStr) -> Self {
		self.object
			.node
			.holder
			.store(holder.as_ptr().cast_mut(), Ordering::Relaxed);
		self
	}
}

impl<O: Deref<Target = Object<T>>, T> Deref for ExclusiveGuard<O, T> {
	type Target = T;
	fn deref(&self) -> &T {
		// SAFETY: the exclusive borrow is held.
		unsafe { &*self.object.value() }
	}
}

impl<O: Deref<Target = Object<T>>, T> DerefMut for ExclusiveGuard<O, T> {
	fn deref_mut(&mut self) -> &mut T {
		self.changed = true;
		// SAFETY: the exclusive borrow is held.
		unsafe { &mut *self.object.value() }
	}
}

impl<O: Deref<Target = Object<T>>, T> Drop for ExclusiveGuard<O, T> {
	fn drop(&mut self) {
		let node = self.object.node;
		if self.changed {
			node.bump();
		}
		// Before the borrow ends, so it never names the next holder's borrow.
		node.holder.store(std::ptr::null_mut(), Ordering::Relaxed);
		node.borrow.set(0);
	}
}

/// A call's shared borrow of a value C passes as a `std_ref`: of an owned handle, which the
/// call borrows as it would the handle, or of a borrow Rust lent, whose lenders it holds.
#[expect(
	clippy::large_enum_variant,
	reason = "a guard on one call's stack, which boxing its roots would make allocate on every call"
)]
pub enum Used<'a, T> {
	Shared(Shared<'a, T>),
	Local(Local<'a, T>),
	/// A borrow Rust lent, of the value at the pointer, held shared as its lenders say.
	Lent(Roots, *const T),
}

/// A call's exclusive borrow of a value C passes as a `std_ref`, as [`Used`] is a shared one.
pub enum UsedMut<'a, T> {
	Exclusive(Exclusive<'a, T>),
	/// A `&mut` borrow Rust lent, of the value at the pointer, held exclusively as its
	/// lenders say.
	Lent(Roots, *mut T),
}

impl<T> Object<T> {
	/// Borrow the value of `r` shared for a call.
	///
	/// # Safety
	/// `r` is an owned handle's `std_ref` of this type, which [`Self::borrow`]'s contract
	/// covers, or a borrow Rust lent of a `T`, which [`Ref::hold`]'s does.
	pub unsafe fn used<'a>(r: Ref, what: &str) -> Result<Used<'a, T>, Status>
	where
		T: Sync,
	{
		Ok(match r.is_owned() {
			// SAFETY: the caller's contract.
			true => Used::Shared(unsafe { Self::borrow(r.ptr, what) }?),
			// SAFETY: as above.
			false => Used::Lent(unsafe { r.hold(Use::Shared { sync: true }) }?, r.ptr.cast()),
		})
	}

	/// [`Self::used`], of a value that is not `Sync`, shared on this thread alone.
	///
	/// # Safety
	/// As [`Self::used`].
	pub unsafe fn used_local<'a>(r: Ref, what: &str) -> Result<Used<'a, T>, Status> {
		Ok(match r.is_owned() {
			// SAFETY: the caller's contract.
			true => Used::Local(unsafe { Self::borrow_local(r.ptr, what) }?),
			// SAFETY: as above.
			false => Used::Lent(unsafe { r.hold(Use::Shared { sync: false }) }?, r.ptr.cast()),
		})
	}

	/// Borrow the value of `r` exclusively for a call: a `&T`, an owned handle's
	/// `<T>_as_ref` made or one Rust lent, fails with [`Status::Lent`].
	///
	/// # Safety
	/// As [`Self::used`].
	pub unsafe fn used_mut<'a>(r: Ref, what: &str) -> Result<UsedMut<'a, T>, Status> {
		Ok(match r.is_owned() {
			true if !r.is_owned_mut() => return Err(Status::Lent),
			// SAFETY: the caller's contract.
			true => UsedMut::Exclusive(unsafe { Self::borrow_mut(r.ptr, what) }?),
			// SAFETY: as above.
			false => UsedMut::Lent(unsafe { r.hold(Use::Exclusive) }?, r.ptr.cast_mut().cast()),
		})
	}
}

/// A future owns its handle guard or holds every root of a borrow Rust lent.
enum FutureLoan<G, T> {
	Owned(G),
	Lent { _roots: Box<Roots>, ptr: *mut T },
}

// SAFETY: constructed only for a shared Sync referent or an exclusive Send one.
// Both modes make Ref::hold pin local roots and enter ancestors with sync=true.
// Drop uses the saved table column, atomic unshare/unpin, leave(true) or unlock,
// never a thread-local release. Freeing a held root aborts before freeing its value.
unsafe impl<G: Send, T: Send> Send for FutureLoan<G, T> {}

impl<G: Deref<Target = T>, T> Deref for FutureLoan<G, T> {
	type Target = T;
	fn deref(&self) -> &T {
		match self {
			Self::Owned(g) => g,
			// SAFETY: the roots keep this borrow valid.
			Self::Lent { ptr, .. } => unsafe { &**ptr },
		}
	}
}

impl<G: DerefMut<Target = T>, T> DerefMut for FutureLoan<G, T> {
	fn deref_mut(&mut self) -> &mut T {
		match self {
			Self::Owned(g) => g,
			// SAFETY: only an exclusive loan has a DerefMut guard.
			Self::Lent { ptr, .. } => unsafe { &mut **ptr },
		}
	}
}

impl<T: Send + 'static> Object<T> {
	/// Hold a shared borrow until the future drops.
	///
	/// # Safety
	/// As [`Self::used`].
	pub unsafe fn used_arc(
		r: Ref,
		what: &str,
		holder: &'static CStr,
	) -> Result<impl Deref<Target = T> + Send + 'static, Status>
	where
		T: Sync,
	{
		Ok(if r.is_owned() {
			// SAFETY: an owned borrow names a live handle of this type.
			FutureLoan::Owned(unsafe { Self::borrow_arc(r.ptr, what) }?.held_by(holder))
		} else {
			// SAFETY: a lent borrow of this type, held shared across threads.
			let roots = unsafe { r.hold(Use::Shared { sync: true }) }?;
			FutureLoan::Lent {
				_roots: Box::new(roots),
				ptr: r.ptr.cast_mut().cast(),
			}
		})
	}

	/// Hold an exclusive borrow until the future drops.
	///
	/// # Safety
	/// As [`Self::used_mut`].
	pub unsafe fn used_mut_arc(
		r: Ref,
		what: &str,
		holder: &'static CStr,
	) -> Result<impl DerefMut<Target = T> + Send + 'static, Status> {
		Ok(if r.is_owned() {
			if !r.is_owned_mut() {
				return Err(Status::Lent);
			}
			// SAFETY: an owned mutable borrow names a live handle of this type.
			FutureLoan::Owned(unsafe { Self::borrow_mut_arc(r.ptr, what) }?.held_by(holder))
		} else {
			// SAFETY: hold checks it is a mutable loan and locks it exclusively.
			let roots = unsafe { r.hold(Use::Exclusive) }?;
			FutureLoan::Lent {
				_roots: Box::new(roots),
				ptr: r.ptr.cast_mut().cast(),
			}
		})
	}
}

impl<T> Used<'_, T> {
	/// The lender a `&T` this call returns lent from the value names.
	pub fn lends(&self) -> Lend {
		match self {
			Used::Shared(shared) => shared.lends(),
			Used::Local(local) => local.lends(),
			Used::Lent(roots, _) => roots.lends(),
		}
	}
}

impl<T> UsedMut<'_, T> {
	/// Record what holds an exclusive borrow, for a check that meets it meanwhile to report.
	pub fn held_by(self, holder: &'static CStr) -> Self {
		match self {
			UsedMut::Exclusive(exclusive) => UsedMut::Exclusive(exclusive.held_by(holder)),
			UsedMut::Lent(roots, ptr) => UsedMut::Lent(roots, ptr),
		}
	}

	/// The lender a `&mut T`, or a `&T` through it, this call returns lent from the value
	/// names: `local` if the value is not `Sync`.
	pub fn lends_mut(&mut self, local: bool) -> Lend {
		match self {
			UsedMut::Exclusive(exclusive) => exclusive.lends_mut(local),
			UsedMut::Lent(roots, _) => roots.lends_mut(),
		}
	}
}

impl<T> Deref for Used<'_, T> {
	type Target = T;
	fn deref(&self) -> &T {
		match self {
			Used::Shared(shared) => shared,
			Used::Local(local) => local,
			// SAFETY: its lenders are held, so the value stands.
			Used::Lent(_, ptr) => unsafe { &**ptr },
		}
	}
}

impl<T> Deref for UsedMut<'_, T> {
	type Target = T;
	fn deref(&self) -> &T {
		match self {
			UsedMut::Exclusive(exclusive) => exclusive,
			// SAFETY: its lenders are held, so the value stands.
			UsedMut::Lent(_, ptr) => unsafe { &**ptr },
		}
	}
}

impl<T> DerefMut for UsedMut<'_, T> {
	fn deref_mut(&mut self) -> &mut T {
		match self {
			UsedMut::Exclusive(exclusive) => exclusive,
			// SAFETY: held exclusively, as only `used_mut` holds a `RefMut`'s node.
			UsedMut::Lent(_, ptr) => unsafe { &mut **ptr },
		}
	}
}

/// A checked slice of a converted vector or of storage lent by another call.
pub struct UsedSlice<T>(SliceLoan<T>);

#[expect(
	clippy::large_enum_variant,
	reason = "keep synchronous slice reborrows allocation-free like Used"
)]
enum SliceLoan<T> {
	Owned(SharedArc<Vec<T>>),
	Lent(Roots, *const [T]),
}

// SAFETY: only shared Sync uses enter these roots, which can release on any thread.
// The owned case additionally needs Send to drop the last vector.
unsafe impl<T: Send + Sync> Send for UsedSlice<T> {}

impl<T: Send + Sync + 'static> UsedSlice<T> {
	/// Hold a slice and its lenders until the call or future ends.
	///
	/// # Safety
	/// The conversion owns a live Object<Vec<T>>, or the borrow names a slice of
	/// exactly T with the lifetime and free rules of [Ref::hold].
	pub unsafe fn of(r: Ref, what: &str) -> Result<Self, Status> {
		Ok(Self(if r.is_owned() {
			// SAFETY: the owning conversion made a vector of this exact type.
			SliceLoan::Owned(unsafe { Object::borrow_arc(r.ptr, what) }?)
		} else {
			// SAFETY: the caller supplies a slice from a checked borrow of T.
			let roots = unsafe { r.hold(Use::Shared { sync: true }) }?;
			SliceLoan::Lent(roots, std::ptr::slice_from_raw_parts(r.ptr.cast(), r.len))
		}))
	}

	/// The lender of a borrow returned from this slice.
	pub fn lends(&self) -> Lend {
		match &self.0 {
			SliceLoan::Owned(shared) => Lend::owned(shared.object.node, false),
			SliceLoan::Lent(roots, _) => roots.lends(),
		}
	}
}

impl<T> Deref for UsedSlice<T> {
	type Target = [T];

	fn deref(&self) -> &[T] {
		match &self.0 {
			SliceLoan::Owned(shared) => shared,
			// SAFETY: the guard keeps the slice live and immutable.
			SliceLoan::Lent(_, ptr) => unsafe { &**ptr },
		}
	}
}

/// A call's shared borrow of the bytes of a `&str` or `&[u8]` C passes as a `std_ref`, whose
/// lenders it holds.
pub struct UsedBytes<'a> {
	roots: Roots,
	bytes: &'a [u8],
}

/// A call's shared borrow of a `&str` C passes as a `std_str_ref`, whose lenders it holds.
pub struct UsedStr<'a> {
	roots: Roots,
	text: &'a str,
}

// SAFETY: both constructors hold only shared Sync roots and immutable bytes.
// The roots release through the saved table column even on a different thread.
unsafe impl Send for UsedBytes<'_> {}
// SAFETY: UsedStr takes the same guard as UsedBytes and borrows UTF-8 bytes.
unsafe impl Send for UsedStr<'_> {}

impl UsedBytes<'_> {
	/// Borrow the bytes `r` names for a call.
	///
	/// # Safety
	/// `r` is a borrow Rust lent of `r.raw.len` bytes, as [`Ref::hold`]'s contract says.
	pub unsafe fn of(r: BytesRef, what: &str) -> Result<Self, Status> {
		let r = r.raw;
		if r.is_owned() {
			fail(
				what,
				"a borrow of bytes names no lender, as no `_ref` function or buf_as_ref returns",
			);
		}
		// SAFETY: the caller's contract.
		let roots = unsafe { r.hold(Use::Shared { sync: true }) }?;
		// SAFETY: held, its lenders stand, so the bytes do.
		let bytes = unsafe { std::slice::from_raw_parts(r.ptr.cast::<u8>(), r.len) };
		Ok(Self { roots, bytes })
	}

	/// The lender a `&[u8]` this call returns lent from the bytes names.
	pub fn lends(&self) -> Lend {
		self.roots.lends()
	}
}

impl UsedStr<'_> {
	/// Borrow the text `r` names for a call, checked to be UTF-8 as it was made, not here.
	///
	/// # Safety
	/// As [`UsedBytes::of`], and `r` is a `std_str_ref` `<prefix>_str_as_ref` or a `_ref`
	/// function returning a `&str` made, so its bytes are UTF-8.
	pub unsafe fn of(r: StrRef, what: &str) -> Result<Self, Status> {
		// SAFETY: the caller's contract.
		let UsedBytes { roots, bytes } = unsafe { UsedBytes::of(r.bytes, what) }?;
		// SAFETY: the caller's contract: checked as it was made, and a lender's bytes never
		// change while it stands, which holding it keeps.
		let text = unsafe { std::str::from_utf8_unchecked(bytes) };
		Ok(Self { roots, text })
	}

	/// The lender a `&str` this call returns lent from the text names.
	pub fn lends(&self) -> Lend {
		self.roots.lends()
	}
}

impl Deref for UsedBytes<'_> {
	type Target = [u8];
	fn deref(&self) -> &[u8] {
		self.bytes
	}
}

impl Deref for UsedStr<'_> {
	type Target = str;
	fn deref(&self) -> &str {
		self.text
	}
}

/// A copy of the bytes a `Ref<str>` or `Ref<[u8]>` borrows, as `to_string` or `to_vec` makes.
///
/// # Safety
/// `r` is a borrow Rust lent of `r.raw.len` bytes, as [`Ref::hold`]'s contract says.
pub unsafe fn ref_bytes(r: BytesRef, what: &str) -> Result<Buf, Status> {
	// SAFETY: the caller's contract.
	Ok(Buf::vec(unsafe { UsedBytes::of(r, what) }?.to_vec()))
}

pub struct SharedArc<T> {
	object: Arc<Object<T>>,
	ticket: Ticket,
	/// The holder [`Self::held_by`] named.
	holder: Option<&'static CStr>,
}

impl<T> SharedArc<T> {
	/// This borrow, held by a future the C function `holder` made, which a check it refuses
	/// meanwhile reports through `<prefix>_status_holder`, until this ends or another
	/// future names itself: never one that ended.
	pub fn held_by(mut self, holder: &'static CStr) -> Self {
		self.holder = Some(holder);
		(self.object.node.holder).store(holder.as_ptr().cast_mut(), Ordering::Relaxed);
		self
	}
}

impl<T> Deref for SharedArc<T> {
	type Target = T;
	fn deref(&self) -> &T {
		// SAFETY: a shared borrow is held.
		unsafe { &*self.object.value() }
	}
}

impl<T> Drop for SharedArc<T> {
	fn drop(&mut self) {
		if let Some(holder) = self.holder {
			// Only if still named, as another future may hold it on.
			let _ = (self.object.node.holder).compare_exchange(
				holder.as_ptr().cast_mut(),
				std::ptr::null_mut(),
				Ordering::Relaxed,
				Ordering::Relaxed,
			);
		}
		self.object.node.unshared(self.ticket);
	}
}

/// A future C implements, of `()`: Rust polls it with a waker of its own each time, from
/// any thread, until `poll` returns true, and calls `free` once it drops the future, done
/// or not. `free` may be null.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ForeignFuture {
	pub poll: Option<unsafe extern "C" fn(*mut c_void, Waker) -> bool>,
	pub free: Option<unsafe extern "C" fn(*mut c_void)>,
	pub data: *mut c_void,
}

impl ForeignFuture {
	/// The Rust future around it, which frees it when dropped.
	///
	/// # Safety
	/// It is a future C owns, not yet freed: `poll` and `free` may be called with `data`
	/// from any thread, one call at a time, and the Rust future now owns it, so neither it
	/// nor any copy of it is used again.
	pub unsafe fn lift(self, what: &str) -> Pin<Box<dyn std::future::Future<Output = ()> + Send>> {
		let poll = self.poll.unwrap_or_else(|| fail(what, "a future's poll is null"));
		// SAFETY: the caller's contract.
		unsafe {
			owned(self.free, self.data, move |data, waker| {
				// SAFETY: the foreign future's contract; C owns the waker it is given.
				match unsafe { poll(data, waker) } {
					true => Poll::Ready(()),
					false => Poll::Pending,
				}
			})
		}
	}
}

/// A future C implements whose ready poll writes its output, a `C`, to the slot it is given.
/// It crosses no C boundary yet, so it is not `#[repr(C)]` and not in the ABI.
#[derive(Clone, Copy)]
pub struct ForeignOutput<C> {
	pub poll: Option<unsafe extern "C" fn(*mut c_void, Waker, *mut C) -> bool>,
	pub free: Option<unsafe extern "C" fn(*mut c_void)>,
	pub data: *mut c_void,
}

impl<C: 'static> ForeignOutput<C> {
	/// The Rust future around it, lifting the output C writes on readiness with `lift` and
	/// leaving a pending poll's slot unread, which frees it when dropped.
	///
	/// # Safety
	/// As [`ForeignFuture::lift`], and a ready poll initializes the slot with an output whose
	/// ownership passes to Rust.
	pub unsafe fn lift<T>(
		self,
		what: &str,
		lift: impl Fn(C) -> T + Send + 'static,
	) -> Pin<Box<dyn std::future::Future<Output = T> + Send>> {
		let poll = self.poll.unwrap_or_else(|| fail(what, "a future's poll is null"));
		// SAFETY: the caller's contract.
		unsafe {
			owned(self.free, self.data, move |data, waker| {
				let mut output = MaybeUninit::uninit();
				// SAFETY: the caller's contract. C owns the waker even on a pending poll.
				if unsafe { poll(data, waker, output.as_mut_ptr()) } {
					// SAFETY: a ready poll initialized the slot and handed the value to Rust.
					Poll::Ready(lift(unsafe { output.assume_init() }))
				} else {
					Poll::Pending
				}
			})
		}
	}
}

/// Where a foreign closure or a future's ready poll sets its output once before returning,
/// through the setter the header declares beside it. C sees an opaque type per output.
pub struct Slot<T> {
	value: Option<T>,
}

impl<T> Slot<T> {
	/// Lend a fresh slot for one synchronous closure call and take its owned output.
	pub fn call(what: &str, invoke: impl FnOnce(*mut Self)) -> T {
		let mut slot = Self { value: None };
		invoke(&raw mut slot);
		slot.value.unwrap_or_else(|| fail(what, "a closure set no output"))
	}

	/// Set the output of the closure or poll `slot` is lent to.
	///
	/// # Safety
	/// `slot` is null or a slot lent exclusively to the caller for this call, of exactly
	/// this output type. The caller must finish writing before returning.
	pub unsafe fn set(slot: *mut Self, value: T, what: &str) {
		// SAFETY: the caller's contract.
		let slot = unsafe { slot.as_mut() }.unwrap_or_else(|| fail(what, "an output slot is null"));
		if slot.value.is_some() {
			fail(what, "an output slot is set twice");
		}
		slot.value = Some(value);
	}
}

/// A future C implements whose ready poll sets its output in the slot it is lent, of C's
/// type `S`. Only its poll's slot differs by output, so it is not in the ABI.
pub struct ForeignSlot<S> {
	pub poll: Option<unsafe extern "C" fn(*mut c_void, Waker, *mut S) -> bool>,
	pub free: Option<unsafe extern "C" fn(*mut c_void)>,
	pub data: *mut c_void,
}

impl<S: 'static> ForeignSlot<S> {
	/// The Rust future around it, whose ready poll takes the output, a `T`, C set, which
	/// frees it when dropped. A ready poll that set nothing, or a pending one that set an
	/// output, aborts.
	///
	/// # Safety
	/// As [`ForeignFuture::lift`], `S` is the C slot of a `T`, and the slot is set as its
	/// setter's contract says.
	pub unsafe fn lift<T: 'static>(self, what: &'static str) -> Pin<Box<dyn std::future::Future<Output = T> + Send>> {
		let poll = self.poll.unwrap_or_else(|| fail(what, "a future's poll is null"));
		// SAFETY: the caller's contract.
		unsafe {
			owned(self.free, self.data, move |data, waker| {
				let mut slot = Slot::<T> { value: None };
				// SAFETY: the caller's contract. C owns the waker even on a pending poll.
				let ready = unsafe { poll(data, waker, (&raw mut slot).cast()) };
				match (ready, slot.value) {
					(true, Some(value)) => Poll::Ready(value),
					(true, None) => fail(what, "a future's ready poll set no output"),
					(false, Some(_)) => fail(what, "a future's pending poll set an output"),
					(false, None) => Poll::Pending,
				}
			})
		}
	}
}

/// A future polling `data` through `call` with a waker of each poll's own, which frees `data`
/// through `free` when dropped, polled or not.
///
/// # Safety
/// As [`ForeignFuture::lift`].
unsafe fn owned<T>(
	free: Option<unsafe extern "C" fn(*mut c_void)>,
	data: *mut c_void,
	mut call: impl FnMut(*mut c_void, Waker) -> Poll<T> + Send + 'static,
) -> Pin<Box<dyn std::future::Future<Output = T> + Send>> {
	// SAFETY: the caller's contract.
	let owner = unsafe { Kept::new(data, free) };
	Box::pin(std::future::poll_fn(move |cx| {
		call(owner.get(), Waker::lower(cx.waker().clone()))
	}))
}

/// The data of a function C lends for a call, which Rust only passes back to it.
#[derive(Clone, Copy)]
pub struct Data(*mut c_void);

// SAFETY: the lent function's contract: it may be called from any thread.
unsafe impl Send for Data {}
// SAFETY: as above.
unsafe impl Sync for Data {}

impl Data {
	pub fn new(data: *mut c_void) -> Self {
		Self(data)
	}

	/// The pointer, through a method so a closure captures `Data` whole, not its field.
	pub fn get(self) -> *mut c_void {
		self.0
	}
}

/// A foreign-owned payload and the function Rust calls once when it drops the payload.
pub struct Kept {
	data: *mut c_void,
	free: Option<unsafe extern "C" fn(*mut c_void)>,
}

// SAFETY: Rust only hands the pointer back to the foreign implementation, including
// when dropping it. The implementation supplies a free callable from any thread.
unsafe impl Send for Kept {}
// SAFETY: as above.
unsafe impl Sync for Kept {}

impl Kept {
	/// # Safety
	/// `data` is a foreign-owned payload, such as a kept function's or a future's, which
	/// `free`, if any, releases: the `Kept` now owns it, so it frees it once it drops, from
	/// any thread, and nothing else frees it.
	pub unsafe fn new(data: *mut c_void, free: Option<unsafe extern "C" fn(*mut c_void)>) -> Self {
		Self { data, free }
	}

	pub fn get(&self) -> *mut c_void {
		self.data
	}

	/// Transfer the payload and its release hook back to its foreign owner.
	pub fn into_parts(mut self) -> (*mut c_void, Option<unsafe extern "C" fn(*mut c_void)>) {
		(self.data, self.free.take())
	}
}

impl Drop for Kept {
	fn drop(&mut self) {
		if let Some(free) = self.free {
			// SAFETY: the kept function's contract; Rust drops it once.
			unsafe { free(self.data) };
		}
	}
}

/// A reader C implements, which Rust reads and seeks during the call it is lent to.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ForeignReader {
	pub read: Option<unsafe extern "C" fn(*mut c_void, *mut u8, usize, *mut usize, *mut Buf) -> bool>,
	pub seek: Option<unsafe extern "C" fn(*mut c_void, std::ffi::c_int, i64, *mut u64, *mut Buf) -> bool>,
	pub data: *mut c_void,
}

impl ForeignReader {
	/// The Rust reader around it.
	///
	/// # Safety
	/// It is a reader C lent: `read` and `seek` may be called with `data` from any thread,
	/// one call at a time, until the [`Reader`] drops, and a failed call writes a buffer
	/// `<prefix>_buf_copy` made, or none.
	pub unsafe fn lift(self, what: &'static str) -> Reader {
		let (Some(read), Some(seek)) = (self.read, self.seek) else {
			fail(what, "a reader's function is null");
		};
		Reader {
			read,
			seek,
			data: self.data,
			what,
		}
	}
}

/// A [`ForeignReader`] whose functions are not null.
pub struct Reader {
	read: unsafe extern "C" fn(*mut c_void, *mut u8, usize, *mut usize, *mut Buf) -> bool,
	seek: unsafe extern "C" fn(*mut c_void, std::ffi::c_int, i64, *mut u64, *mut Buf) -> bool,
	data: *mut c_void,
	what: &'static str,
}

// SAFETY: the reader's contract: it may be called from any thread, one call at a time.
unsafe impl Send for Reader {}
// SAFETY: as above; every call takes `&mut self`.
unsafe impl Sync for Reader {}

impl Reader {
	/// The error a failed call wrote, as its message.
	fn error(&self, err: Buf) -> std::io::Error {
		// SAFETY: the reader's contract: a buffer `<prefix>_buf_copy` made.
		std::io::Error::other(unsafe { err.take_string(self.what) })
	}
}

impl std::io::Read for Reader {
	fn read(&mut self, buf: &mut [u8]) -> std::io::Result<usize> {
		let mut n = 0;
		let mut err = Buf::NONE;
		// SAFETY: the reader's contract.
		match unsafe { (self.read)(self.data, buf.as_mut_ptr(), buf.len(), &mut n, &mut err) } {
			true if n <= buf.len() => Ok(n),
			true => fail(self.what, "a reader read more than it was asked"),
			false => Err(self.error(err)),
		}
	}
}

impl std::io::Seek for Reader {
	fn seek(&mut self, pos: std::io::SeekFrom) -> std::io::Result<u64> {
		// C's `whence`, which every platform numbers alike.
		let (whence, offset) = match pos {
			// Its bits, which the reader reads back unsigned, so a start past `i64::MAX`
			// reaches it as Rust's own readers such as `Cursor` take one.
			std::io::SeekFrom::Start(offset) => (0, offset.cast_signed()),
			std::io::SeekFrom::Current(offset) => (1, offset),
			std::io::SeekFrom::End(offset) => (2, offset),
		};
		let mut position = 0;
		let mut err = Buf::NONE;
		// SAFETY: the reader's contract.
		match unsafe { (self.seek)(self.data, whence, offset, &mut position, &mut err) } {
			true => Ok(position),
			false => Err(self.error(err)),
		}
	}
}

/// Write `value` through `out` if the caller wants it, or drop it.
///
/// # Safety
/// `out` is null or points where a `T` goes.
pub unsafe fn write<T>(out: *mut c_void, value: impl FnOnce() -> T) {
	if !out.is_null() {
		// SAFETY: the caller's contract.
		unsafe { out.cast::<T>().write(value()) };
	}
}
