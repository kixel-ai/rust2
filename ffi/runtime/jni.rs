//! The runtime the Kotlin glue's JNI functions share: the codec values cross in, the
//! thread a call into Kotlin runs on, and the wakers a Kotlin future parks on.
//!
//! A value Kotlin passes is a JNI scalar, a handle as a `long`, its bytes as a `byte[]`,
//! or composite returns constructed by a Kotlin factory over scoped native memory.
//! The codec (also used for parameters) is little-endian, field by field, as the C
//! struct holds it, with a buffer as its length (-1 for none) and its bytes, and an array
//! as its length (-1 for none) and its elements; a record passed or returned directly
//! crosses its scalars as parameters, or through Kotlin's `long[]` slots, apart from the
//! rest. Bytes Rust returns cross copied when short,
//! and otherwise as their owner, which a Kotlin `Bytes` reads through a call each until the
//! GC collects it.

use std::cell::Cell;
use std::ffi::{CStr, c_void};
use std::mem::MaybeUninit;
use std::sync::OnceLock;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};

pub use jni_sys::*;

use crate::rt;

/// The JVM, and the global reference to the class holding the native methods and the
/// Kotlin functions Rust calls, set by the class's first native call.
static VM: OnceLock<usize> = OnceLock::new();
static CLASS: OnceLock<usize> = OnceLock::new();

/// Register [`std_natives`] on `std`, the `rust2.std` package's `Natives`, which every
/// export's library registers alike, as each of them reads and frees through the buffer's
/// owner and lender. The class's initializer calls it only once its contract and both std ABI
/// checks pass, so a library of another std ABI never replaces the natives another export's
/// `Bytes` read through. Leaves the JVM's `NoSuchMethodError` pending, which the initializer
/// throws, when `std` lacks one: a std package from another build, or a shrinker dropping one.
///
/// # Safety
/// `env` is this thread's, and `std` the std package's `Natives`.
pub unsafe fn register_std(env: *mut JNIEnv, std: jclass) {
	// SAFETY: the caller's contract, and each of `std_natives` is a function of the signature it names.
	unsafe {
		register(env, std, &std_natives());
	}
}

/// Register `natives` on `class`, or else return false with the JVM's exception pending.
///
/// # Safety
/// `env` is this thread's, and each of `natives` a function of the signature it names.
unsafe fn register(env: *mut JNIEnv, class: jclass, natives: &[JNINativeMethod]) -> bool {
	// SAFETY: the caller's contract.
	unsafe {
		if ((**env).v1_2.RegisterNatives)(env, class, natives.as_ptr(), natives.len() as jint) == JNI_OK {
			return true;
		}
		if !((**env).v1_2.ExceptionCheck)(env) {
			fail(env, "load", "registering the native methods failed with no exception");
		}
		false
	}
}

/// Note the JVM and `class`, from its first native call, which its initializer makes, and
/// register `natives` on it: the `@FastNative` methods, which ART binds by their names only
/// from Android 12. The library defines no `JNI_OnLoad`, so the crate it exports may define
/// its own.
///
/// Returns false, with the JVM's `NoSuchMethodError` pending, when `class` lacks one of
/// `natives`: a Kotlin file from another build, or a shrinker dropping a method the rules
/// keep. The caller returns at once, so the class's initializer throws it.
///
/// # Safety
/// `env` is this thread's, `class` the native class, and each of `natives` a function of
/// the signature it names.
pub unsafe fn load(env: *mut JNIEnv, class: jclass, natives: &[JNINativeMethod]) -> bool {
	// SAFETY: `env` is this thread's, as the caller's contract says.
	unsafe {
		let mut vm: *mut JavaVM = std::ptr::null_mut();
		if ((**env).v1_2.GetJavaVM)(env, &mut vm) != JNI_OK {
			fail(env, "load", "the JVM is missing");
		}
		if !natives.is_empty() && !register(env, class, natives) {
			return false;
		}
		let _ = VM.set(vm as usize);
		CLASS.get_or_init(|| ((**env).v1_2.NewGlobalRef)(env, class) as usize);
		// JNI permits a VM without direct-buffer access. Refuse it while loading,
		// before a call can hand over values that its return factory cannot read.
		let mut probe = 0u8;
		let buffer = ((**env).v1_4.NewDirectByteBuffer)(env, (&mut probe as *mut u8).cast(), 1);
		if buffer.is_null() {
			fail(env, "load", "the JVM does not support native return buffers");
		}
		((**env).v1_2.DeleteLocalRef)(env, buffer);
		// HotSpot has no such class, which FindClass throws for.
		let art = ((**env).v1_2.FindClass)(env, c"dalvik/system/VMRuntime".as_ptr());
		match art.is_null() {
			true => ((**env).v1_2.ExceptionClear)(env),
			false => {
				((**env).v1_2.DeleteLocalRef)(env, art);
				ART.store(true, Ordering::Relaxed);
				ARMED.store(true, Ordering::Relaxed);
			}
		}
	}
	// Looked up now, before a leaf can run: a `@FastNative` call refusing its borrow or an
	// argument must not wait on another thread's lookup, which a collection pending on the
	// leaf would stall.
	method(env, &REFUSED, REFUSED_METHOD.0, REFUSED_METHOD.1);
	method(env, &INVALID, INVALID_METHOD.0, INVALID_METHOD.1);
	true
}

/// The class holding the Kotlin functions Rust calls.
pub fn class() -> jclass {
	*CLASS.get().expect("the library is loaded") as jclass
}

thread_local! {
	/// Whether Rust attached this thread, so it detaches when the thread exits.
	static ATTACHED: Attached = const { Attached(Cell::new(false)) };
}

struct Attached(Cell<bool>);

impl Drop for Attached {
	fn drop(&mut self) {
		if self.0.get() {
			let vm = *VM.get().expect("attached") as *mut JavaVM;
			// SAFETY: this thread attached itself, and nothing on it calls Kotlin now.
			unsafe { ((**vm).v1_4.DetachCurrentThread)(vm) };
		}
	}
}

/// This thread's JNI environment, attaching it as a daemon until it exits if the JVM
/// does not know it, as a thread Rust spawned.
pub fn env() -> *mut JNIEnv {
	attach().unwrap_or_else(|| rt::fail("jni", "a thread cannot attach to the JVM"))
}

/// [`env`], or none where the JVM refuses to attach this thread, which JNI allows.
fn attach() -> Option<*mut JNIEnv> {
	let vm = *VM.get().expect("the library is loaded") as *mut JavaVM;
	let mut env: *mut c_void = std::ptr::null_mut();
	// SAFETY: `vm` is the JVM, which outlives every thread calling into it.
	unsafe {
		if ((**vm).v1_4.GetEnv)(vm, &mut env, JNI_VERSION_1_6) == JNI_OK {
			return Some(env.cast());
		}
		if ((**vm).v1_4.AttachCurrentThreadAsDaemon)(vm, &mut env, std::ptr::null_mut()) != JNI_OK {
			return None;
		}
	}
	ATTACHED.with(|attached| attached.0.set(true));
	Some(env.cast())
}

/// Whether the Rust a native method called left a Java exception pending, which the
/// native method then returns with, unread, for Kotlin to throw, as any native method's
/// caller would.
pub fn pending(env: *mut JNIEnv) -> bool {
	// SAFETY: `env` is this thread's.
	unsafe { ((**env).v1_2.ExceptionCheck)(env) }
}

/// Abort for `what`, printing the Kotlin exception pending, if any.
pub fn fail(env: *mut JNIEnv, what: &str, msg: &str) -> ! {
	// SAFETY: `env` is this thread's.
	unsafe {
		if ((**env).v1_2.ExceptionCheck)(env) {
			((**env).v1_2.ExceptionDescribe)(env);
		}
	}
	rt::fail(what, msg)
}

static REFUSED: OnceLock<usize> = OnceLock::new();
const REFUSED_METHOD: (&CStr, &CStr) = (c"__refused", c"(Ljava/lang/String;)Ljava/lang/Throwable;");

/// Throw the `_Native.__Refused`, an `IllegalStateException`, a call of `what` raises once
/// its check failed with `status`, returning a zeroed value Kotlin never reads, as JNI's
/// pending exception throws once the native method returns. Its own class tells Kotlin
/// the call moved nothing.
#[cold]
pub fn refuse<R>(env: *mut JNIEnv, status: i32, what: &str) -> R {
	let mut message = match rt::Status::of(status) {
		Some(status) => format!("{what}: {}", status.message()),
		None => format!("{what}: an unknown status {status}"),
	};
	if let Some(holder) = super::holder() {
		message = format!("{message} by {holder}");
	}
	let message = std::ffi::CString::new(message).expect("no NUL in a message");
	let id = method(env, &REFUSED, REFUSED_METHOD.0, REFUSED_METHOD.1);
	// SAFETY: `env` is this thread's, and `__refused` takes the message.
	unsafe {
		let text = ((**env).v1_2.NewStringUTF)(env, message.as_ptr());
		if text.is_null() {
			fail(env, what, "a message did not fit");
		}
		let args = [jvalue { l: text }];
		let refused = ((**env).v1_2.CallStaticObjectMethodA)(env, class(), id, args.as_ptr());
		if refused.is_null() || ((**env).v1_2.ExceptionCheck)(env) {
			fail(env, what, "a call into Kotlin threw");
		}
		((**env).v1_2.Throw)(env, refused);
		std::mem::zeroed()
	}
}

static INVALID: OnceLock<usize> = OnceLock::new();
const INVALID_METHOD: (&CStr, &CStr) = (c"__invalid", c"(Ljava/lang/String;)Ljava/lang/Throwable;");

/// Throw the `_Native.__Invalid`, an `IllegalArgumentException`, an argument holding a
/// value its Rust type cannot raises, which the native method then returns with, as
/// [`raised`] does. Its own class tells Kotlin the call moved nothing.
#[cold]
fn invalid(env: *mut JNIEnv, message: &CStr) {
	let id = method(env, &INVALID, INVALID_METHOD.0, INVALID_METHOD.1);
	// SAFETY: `env` is this thread's, and `__invalid` takes the message.
	unsafe {
		let text = ((**env).v1_2.NewStringUTF)(env, message.as_ptr());
		if text.is_null() {
			fail(env, "jni", "a message did not fit");
		}
		let args = [jvalue { l: text }];
		let invalid = ((**env).v1_2.CallStaticObjectMethodA)(env, class(), id, args.as_ptr());
		if invalid.is_null() || ((**env).v1_2.ExceptionCheck)(env) {
			fail(env, "jni", "a call into Kotlin threw");
		}
		((**env).v1_2.Throw)(env, invalid);
	}
}

/// What a native method returns once it threw, which Kotlin never reads: zeroed, as a
/// JNI scalar or a null reference is.
pub fn raised<R>() -> R {
	// SAFETY: a native method returns only JNI scalars and references, all valid zeroed.
	unsafe { std::mem::zeroed() }
}

/// Run `f` calling into Kotlin on this thread, freeing the local references it makes, and
/// abort if what it calls throws, unless `f` unwinds it with [`unwinds`].
pub fn upcall<R>(what: &str, f: impl FnOnce(*mut JNIEnv) -> R) -> R {
	let env = env();
	// SAFETY: `env` is this thread's.
	if unsafe { ((**env).v1_2.PushLocalFrame)(env, 8) } != JNI_OK {
		fail(env, what, "a call into Kotlin is out of memory");
	}
	// Popped however `f` ends, unwinding included.
	UPCALLS.with(|n| n.set(n.get() + 1));
	let frame = Frame(env);
	let result = f(env);
	threw(env, what);
	drop(frame);
	result
}

thread_local! {
	/// How many [`upcall`]s this thread is in. On a thread Rust attached, a native method is
	/// below a call into Kotlin only through an outer one, which called into Kotlin first.
	static UPCALLS: Cell<u32> = const { Cell::new(0) };
}

/// The local frame an [`upcall`] pushed, popped once dropped.
struct Frame(*mut JNIEnv);

impl Drop for Frame {
	fn drop(&mut self) {
		UPCALLS.with(|n| n.set(n.get() - 1));
		// SAFETY: the frame's thread pushed it, and no exception is pending: `threw`
		// aborts on one, and `unwinds` clears what it unwinds with.
		unsafe { ((**self.0).v1_2.PopLocalFrame)(self.0, std::ptr::null_mut()) };
	}
}

/// Check the call into a closure or callback Kotlin implements: if Kotlin refused what it
/// returned with `_Native.__Invalid`, as a value its Rust type cannot hold, or a call it
/// made threw `_Native.__Unwound`, unwind the Rust frames between to the native method
/// below, which throws `__Unwound` to the Kotlin call that reached the closure, as Rust's
/// own closure panicking unwinds them. Anything else thrown aborts, as [`threw`] does.
pub fn unwinds(env: *mut JNIEnv, what: &str) {
	if pending(env) {
		unwind(env, what);
		fail(env, what, "a call into Kotlin threw");
	}
}

static UNWOUND: OnceLock<usize> = OnceLock::new();

/// Unwind with the `__Unwound` of the exception pending if it is the binding's `__Invalid`
/// or `__Unwound`, aborting if no native method is below to throw it, as on a thread Rust
/// attached that no outer [`upcall`] called into Kotlin on, or if a library built to abort
/// on a panic cannot unwind. Any other stays pending.
#[cold]
fn unwind(env: *mut JNIEnv, what: &str) {
	// SAFETY: `env` is this thread's, and an exception is pending.
	unsafe {
		let thrown = ((**env).v1_2.ExceptionOccurred)(env);
		((**env).v1_2.ExceptionClear)(env);
		let id = method(env, &UNWOUND, c"__unwound", c"(Ljava/lang/Throwable;)Ljava/lang/Throwable;");
		let args = [jvalue { l: thrown }];
		let unwound = ((**env).v1_2.CallStaticObjectMethodA)(env, class(), id, args.as_ptr());
		if ((**env).v1_2.ExceptionCheck)(env) {
			fail(env, what, "a call into Kotlin threw");
		}
		if unwound.is_null() {
			((**env).v1_2.Throw)(env, thrown);
			return;
		}
		let below = !ATTACHED.with(|attached| attached.0.get()) || UPCALLS.with(Cell::get) > 1;
		if cfg!(not(panic = "unwind")) || !below {
			((**env).v1_2.Throw)(env, unwound);
			fail(env, what, "a closure's value has no Rust type to be, and no Kotlin call to throw to");
		}
		let global = ((**env).v1_2.NewGlobalRef)(env, unwound);
		if global.is_null() {
			fail(env, what, "a call into Kotlin is out of memory");
		}
		std::panic::resume_unwind(Box::new(Unwound(global)))
	}
}

/// What a closure's failed check unwinds Rust with: a global reference to the
/// `__Unwound` the native method below throws.
struct Unwound(jobject);

// SAFETY: a global reference is valid on every thread.
unsafe impl Send for Unwound {}

impl Drop for Unwound {
	fn drop(&mut self) {
		// SAFETY: made by `unwind`, and deleted once. A `catch_unwind` of Rust's own that
		// took it drops it as Rust drops any panic it caught.
		let env = env();
		unsafe { ((**env).v1_2.DeleteGlobalRef)(env, self.0) };
	}
}

/// Run a native method's glue `f`, throwing to Kotlin the exception a closure's failed
/// check unwound with, as [`unwinds`] says. A Rust panic goes on, aborting at the native
/// method's boundary.
#[inline(always)]
pub fn entry<R>(env: *mut JNIEnv, f: impl FnOnce() -> R) -> R {
	match std::panic::catch_unwind(std::panic::AssertUnwindSafe(f)) {
		Ok(result) => result,
		Err(payload) => caught_unwind(env, payload),
	}
}

#[cold]
fn caught_unwind<R>(env: *mut JNIEnv, payload: Box<dyn std::any::Any + Send>) -> R {
	match payload.downcast::<Unwound>() {
		Ok(unwound) => {
			// SAFETY: `env` is this thread's, and nothing is pending: `unwind` cleared it.
			unsafe { ((**env).v1_2.Throw)(env, unwound.0) };
			raised()
		}
		Err(panic) => std::panic::resume_unwind(panic),
	}
}

/// Abort if the call into Kotlin `f` just made threw: JNI allows no other call while an
/// exception is pending, so a call whose result is read checks this first.
pub fn threw(env: *mut JNIEnv, what: &str) {
	// SAFETY: `env` is this thread's.
	if unsafe { ((**env).v1_2.ExceptionCheck)(env) } {
		fail(env, what, "a call into Kotlin threw");
	}
}

/// The static method `name` of the native class, whose type is `sig`, cached in `cache`.
pub fn method(env: *mut JNIEnv, cache: &OnceLock<usize>, name: &CStr, sig: &CStr) -> jmethodID {
	*cache.get_or_init(|| {
		// SAFETY: `env` is this thread's, and the class is a global reference.
		let id = unsafe { ((**env).v1_2.GetStaticMethodID)(env, class(), name.as_ptr(), sig.as_ptr()) };
		if id.is_null() {
			fail(env, "jni", "a Kotlin function the library calls is missing");
		}
		id as usize
	}) as jmethodID
}

/// A `byte[]`'s bytes, copied, or none for null.
pub fn bytes(env: *mut JNIEnv, array: jbyteArray) -> Option<Vec<u8>> {
	if array.is_null() {
		return None;
	}
	// SAFETY: `array` is a live `byte[]` the call was given.
	unsafe {
		let len = ((**env).v1_2.GetArrayLength)(env, array);
		let mut bytes = Vec::<u8>::with_capacity(len as usize);
		((**env).v1_2.GetByteArrayRegion)(env, array, 0, len, bytes.as_mut_ptr().cast());
		bytes.set_len(len as usize);
		Some(bytes)
	}
}

/// A number Kotlin holds in the primitive array of its width, which crosses JNI whole.
pub trait Prim: Copy {
	/// Copy `len` of `array`'s numbers into `into`.
	///
	/// # Safety
	/// `array` is a live array of this width holding `len`, and `into` has room for them.
	unsafe fn get(env: *mut JNIEnv, array: jarray, len: jsize, into: *mut Self);

	/// A new array of `len` numbers.
	///
	/// # Safety
	/// `env` is this thread's.
	unsafe fn new(env: *mut JNIEnv, len: jsize) -> jarray;

	/// Copy `len` numbers from `from` into `array`.
	///
	/// # Safety
	/// `array` is a live array of this width holding `len`, and `from` holds them.
	unsafe fn set(env: *mut JNIEnv, array: jarray, len: jsize, from: *const Self);
}

macro_rules! prim {
	($($t:ty: $get:ident, $new:ident, $set:ident;)*) => {$(
		impl Prim for $t {
			unsafe fn get(env: *mut JNIEnv, array: jarray, len: jsize, into: *mut Self) {
				// SAFETY: the caller's contract.
				unsafe { ((**env).v1_2.$get)(env, array, 0, len, into.cast()) }
			}

			unsafe fn new(env: *mut JNIEnv, len: jsize) -> jarray {
				// SAFETY: the caller's contract.
				unsafe { ((**env).v1_2.$new)(env, len) }
			}

			unsafe fn set(env: *mut JNIEnv, array: jarray, len: jsize, from: *const Self) {
				// SAFETY: the caller's contract.
				unsafe { ((**env).v1_2.$set)(env, array, 0, len, from.cast()) }
			}
		}
	)*};
}

prim! {
	i8: GetByteArrayRegion, NewByteArray, SetByteArrayRegion;
	u16: GetShortArrayRegion, NewShortArray, SetShortArrayRegion;
	i16: GetShortArrayRegion, NewShortArray, SetShortArrayRegion;
	u32: GetIntArrayRegion, NewIntArray, SetIntArrayRegion;
	i32: GetIntArrayRegion, NewIntArray, SetIntArrayRegion;
	u64: GetLongArrayRegion, NewLongArray, SetLongArrayRegion;
	i64: GetLongArrayRegion, NewLongArray, SetLongArrayRegion;
	f32: GetFloatArrayRegion, NewFloatArray, SetFloatArrayRegion;
	f64: GetDoubleArrayRegion, NewDoubleArray, SetDoubleArrayRegion;
}

/// A primitive array's numbers, copied in one call.
pub fn block<T: Prim>(env: *mut JNIEnv, array: jarray) -> Vec<T> {
	if array.is_null() {
		rt::fail("jni", "a primitive array is null");
	}
	// SAFETY: `array` is a live array of `T`'s width the call was given.
	unsafe {
		let len = ((**env).v1_2.GetArrayLength)(env, array);
		let mut items = Vec::<T>::with_capacity(len as usize);
		T::get(env, array, len, items.as_mut_ptr());
		items.set_len(len as usize);
		items
	}
}

/// `items` as the C array a call takes, which keeps them.
pub fn list<T: Copy>(items: &[T]) -> rt::List<T> {
	rt::List {
		ptr: items.as_ptr(),
		len: items.len(),
		owner: std::ptr::null_mut(),
	}
}

/// A new primitive array of the numbers Rust returned, which it frees once copied.
pub fn new_block<T: Prim>(env: *mut JNIEnv, list: rt::List<T>) -> jarray {
	// SAFETY: an array Rust returned, freed here once copied.
	unsafe {
		let items = list.items("jni");
		let Ok(len) = jsize::try_from(items.len()) else {
			rt::fail("jni", "an array is too long for a Kotlin array")
		};
		let array = T::new(env, len);
		if array.is_null() {
			fail(env, "jni", "a primitive array is out of memory");
		}
		T::set(env, array, len, items.as_ptr());
		list.free("jni", |_| {});
		array
	}
}

/// A `String`'s UTF-8, encoded once, or none for null; or else, for one holding a lone
/// surrogate, which UTF-8 has no form of, none at all, having thrown.
pub fn text(env: *mut JNIEnv, text: jstring) -> Option<Option<Vec<u8>>> {
	match text.is_null() {
		true => Some(None),
		false => utf8(env, text).map(Some),
	}
}

/// Bytes Rust takes, or none.
pub fn buf(bytes: Option<Vec<u8>>) -> rt::Buf {
	bytes.map_or(rt::Buf::NONE, rt::Buf::vec)
}

/// A live `String`'s UTF-8, or none for one holding a lone surrogate, having thrown. JNI's
/// own UTF-8 is modified, which differs for NUL and past the BMP, so the UTF-16 is read a
/// chunk at a time and encoded here, checked as it is.
fn utf8(env: *mut JNIEnv, text: jstring) -> Option<Vec<u8>> {
	const CHUNK: usize = 1024;
	// SAFETY: `text` is a live `String` the call was given.
	let len = unsafe { ((**env).v1_2.GetStringLength)(env, text) } as usize;
	let mut out = Vec::with_capacity(len);
	let mut chunk = [0u16; CHUNK];
	let mut at = 0;
	while at < len {
		let n = (len - at).min(CHUNK);
		// SAFETY: `at + n` is within the string, and `chunk` holds `n`.
		unsafe { ((**env).v1_2.GetStringRegion)(env, text, at as jint, n as jint, chunk.as_mut_ptr()) };
		let mut units = &chunk[..n];
		// A pair split across chunks is read whole with the next.
		if at + n < len && (0xD800..0xDC00).contains(&units[n - 1]) {
			units = &units[..n - 1];
		}
		at += units.len();
		for c in char::decode_utf16(units.iter().copied()) {
			match c {
				Ok(c) if c.is_ascii() => out.push(c as u8),
				Ok(c) => out.extend_from_slice(c.encode_utf8(&mut [0; 4]).as_bytes()),
				Err(_) => {
					invalid(env, c"a String with a lone surrogate has no UTF-8, as Rust's text is");
					return None;
				}
			}
		}
	}
	Some(out)
}

/// `len` bytes of a live `byte[]` from `start`, copied, failing loud past its end, which
/// Kotlin's `Bytes` checks first.
fn region(env: *mut JNIEnv, array: jbyteArray, start: jint, len: jint) -> Vec<u8> {
	let Ok(n) = usize::try_from(len) else {
		rt::fail("jni", "bytes passed have a negative length")
	};
	let mut bytes = Vec::<u8>::with_capacity(n);
	// SAFETY: `array` is a live `byte[]`; JNI checks the range, throwing past its end.
	unsafe {
		((**env).v1_2.GetByteArrayRegion)(env, array, start, len, bytes.as_mut_ptr().cast());
		if ((**env).v1_2.ExceptionCheck)(env) {
			fail(env, "jni", "bytes passed are past their array's end");
		}
		bytes.set_len(n);
	}
	bytes
}

/// The owner Kotlin passes for a `Bytes` over a direct `ByteBuffer`, which no buffer Rust
/// lends has, as `rust2.std.Bytes.DIRECT`.
const DIRECT_OWNER: jlong = -1;

/// The memory of a live direct `ByteBuffer` from `start`, `len` long, failing loud past its
/// capacity, which Kotlin checks first.
fn direct_range(env: *mut JNIEnv, buffer: jobject, start: jint, len: jint) -> *mut u8 {
	// SAFETY: `buffer` is a live direct `ByteBuffer`, which `load` checked the JVM supports.
	let (base, capacity) = unsafe {
		(
			((**env).v1_4.GetDirectBufferAddress)(env, buffer).cast::<u8>(),
			((**env).v1_4.GetDirectBufferCapacity)(env, buffer),
		)
	};
	match (usize::try_from(start), usize::try_from(len), usize::try_from(capacity)) {
		(Ok(start), Ok(len), Ok(capacity)) if start <= capacity && len <= capacity - start => match base.is_null() {
			// An empty buffer may have no memory at all.
			true if len == 0 => std::ptr::NonNull::dangling().as_ptr(),
			true => rt::fail("jni", "a direct buffer has no memory"),
			// SAFETY: within the buffer's memory, as just checked.
			false => unsafe { base.add(start) },
		},
		_ => rt::fail("jni", "bytes passed are past their direct buffer's end"),
	}
}

/// `len` bytes of a live direct `ByteBuffer` from `start`, copied once from its memory.
fn direct(env: *mut JNIEnv, buffer: jobject, start: jint, len: jint) -> Vec<u8> {
	let from = direct_range(env, buffer, start, len);
	let n = len as usize;
	let mut bytes = Vec::<u8>::with_capacity(n);
	// SAFETY: `from` reaches `n` bytes, and `bytes` has room for them. Nothing writes them
	// meanwhile: `Bytes(ByteBuffer)` documents a write during the call as the caller's race.
	unsafe {
		std::ptr::copy_nonoverlapping(from, bytes.as_mut_ptr(), n);
		bytes.set_len(n);
	}
	bytes
}

/// Bytes Kotlin passes as a `Bytes` holds them, for Rust to take: none where `len` is -1,
/// else those from `start` of what an `owner` Rust lent holds, shared without a copy, or of
/// the direct `ByteBuffer` or the `byte[]` `held`, copied once.
///
/// # Safety
/// A non-zero `owner` came from [`hand`], and `held` keeps it from being freed.
pub unsafe fn passed(env: *mut JNIEnv, held: jobject, owner: jlong, start: jint, len: jint) -> rt::Buf {
	if len == -1 {
		return rt::Buf::NONE;
	}
	if owner == DIRECT_OWNER {
		return rt::Buf::vec(direct(env, held, start, len));
	}
	if owner != 0 {
		// SAFETY: the caller's contract.
		let bytes = unsafe { range(owner, start, len) };
		let buf = rt::Buf {
			ptr: bytes.as_ptr(),
			len: bytes.len(),
			owner: owner as usize as _,
		};
		// SAFETY: as above.
		return unsafe { buf.share("jni") };
	}
	rt::Buf::vec(region(env, held, start, len))
}

/// A new `byte[]` holding `bytes`.
pub fn array(env: *mut JNIEnv, bytes: &[u8]) -> jbyteArray {
	// SAFETY: `bytes` holds its length in bytes.
	unsafe { raw_array(env, bytes.as_ptr(), bytes.len()) }
}

/// A new `byte[]` of the `len` bytes at `bytes`, which JNI copies as they are, so any may
/// be uninitialized.
///
/// # Safety
/// `bytes` reaches `len` bytes.
unsafe fn raw_array(env: *mut JNIEnv, bytes: *const u8, len: usize) -> jbyteArray {
	let Ok(len) = jsize::try_from(len) else {
		rt::fail("jni", "a buffer is too long for a byte[]")
	};
	// SAFETY: `env` is this thread's, and `bytes` reaches `len` bytes.
	unsafe {
		let array = ((**env).v1_2.NewByteArray)(env, len);
		if array.is_null() {
			fail(env, "jni", "a byte[] is out of memory");
		}
		((**env).v1_2.SetByteArrayRegion)(env, array, 0, len, bytes.cast());
		array
	}
}

/// The longest bytes Rust returns that cross copied, freed at once: a lent buffer costs a
/// cleaner registration, and a call per read, which copying up to about this many bytes
/// undercuts.
const COPIED: usize = 1024;

/// The most bytes lent to Kotlin at once, freed or not. The GC sees none of them, so a
/// program making little garbage of its own would never collect the `Bytes` holding them;
/// past this, bytes cross copied into Kotlin's heap, whose garbage the GC does see.
const LENT_MAX: usize = 64 << 20;

/// The bytes lent to Kotlin and not yet freed.
static LENT_BYTES: AtomicUsize = AtomicUsize::new(0);

/// On ART, the lent bytes at which Rust asks the GC to collect, so it frees the `Bytes`
/// no longer reached before [`LENT_MAX`] is: past that, ART puts each copy of 12 KiB or
/// more in a mapping of its own, which costs several lends.
const COLLECT_AT: usize = LENT_MAX / 2;

/// Whether the JVM is ART, which [`load`] finds by its `dalvik.system.VMRuntime`. HotSpot
/// copies into its young generation cheaply, and collects all at once when asked.
static ART: AtomicBool = AtomicBool::new(false);

/// Whether reaching [`COLLECT_AT`] asks ART to collect: cleared on asking, and set again
/// once the lent bytes fall under half of it, so bytes a program keeps reachable
/// never make it collect over and over.
static ARMED: AtomicBool = AtomicBool::new(false);

/// Whether `len` bytes cross lent rather than copied: longer than [`COPIED`], and within
/// [`LENT_MAX`], which they then count against until freed. A call racing another past
/// the limit may copy where it could have lent, never the reverse.
fn lends(len: usize) -> bool {
	if len <= COPIED {
		return false;
	}
	let lent = LENT_BYTES.fetch_add(len, Ordering::Relaxed) + len;
	if lent <= LENT_MAX {
		if lent >= COLLECT_AT && ARMED.load(Ordering::Relaxed) && ARMED.swap(false, Ordering::SeqCst) {
			// A free since `lent` was read may have taken the bytes under half of
			// `COLLECT_AT` and seen `ARMED` still set: `SeqCst` here and in [`unlend`]
			// makes one side see the other, so that free's arming is never lost.
			if LENT_BYTES.load(Ordering::SeqCst) < COLLECT_AT / 2 {
				ARMED.store(true, Ordering::Relaxed);
			} else {
				collect();
			}
		}
		return true;
	}
	unlend(len);
	false
}

/// Take `len` bytes off [`LENT_BYTES`], a freed lend's or a refused one's, and on ART arm
/// [`collect`] again once under half of [`COLLECT_AT`] are left.
fn unlend(len: usize) {
	let left = LENT_BYTES.fetch_sub(len, Ordering::SeqCst) - len;
	if left < COLLECT_AT / 2 && ART.load(Ordering::Relaxed) && !ARMED.load(Ordering::SeqCst) {
		ARMED.store(true, Ordering::Relaxed);
	}
}

/// Ask the GC to collect, on a thread of its own, since a collection takes a while that
/// the call lending bytes need not wait for. The request is only a hint: a thread that
/// can't start, as when the process is out of them, or that the JVM won't attach, skips
/// it, and the reads past the budget copy as they would without it until frees arm it
/// again.
fn collect() {
	let _ = std::thread::Builder::new().name("rust2-ffi collect".into()).spawn(|| {
		if attach().is_none() {
			return;
		}
		upcall("collect", |env| {
			// SAFETY: `env` is this thread's, and each name and signature is
			// `java.lang.Runtime`'s, which every JVM has.
			unsafe {
				let class = ((**env).v1_2.FindClass)(env, c"java/lang/Runtime".as_ptr());
				threw(env, "collect");
				let get = ((**env).v1_2.GetStaticMethodID)(env, class, c"getRuntime".as_ptr(), c"()Ljava/lang/Runtime;".as_ptr());
				threw(env, "collect");
				let gc = ((**env).v1_2.GetMethodID)(env, class, c"gc".as_ptr(), c"()V".as_ptr());
				threw(env, "collect");
				let runtime = ((**env).v1_2.CallStaticObjectMethodA)(env, class, get, std::ptr::null());
				threw(env, "collect");
				// Not `System.gc()`, which ART skips unless finalization ran since its last call.
				((**env).v1_2.CallVoidMethodA)(env, runtime, gc, std::ptr::null());
			}
		})
	});
}

/// A buffer Rust returned or lent, as Kotlin's `_Native.owned` takes it: null for none, a
/// `byte[]` copy, freeing the buffer, or where it [`lends`] a `long[]` holding the owner it
/// lends them through and their length.
///
/// # Safety
/// `buf` is a buffer Rust returned or lent, freed by nothing else.
pub unsafe fn hand(env: *mut JNIEnv, buf: rt::Buf) -> jobject {
	if buf.is_none() {
		return std::ptr::null_mut();
	}
	if !lends(buf.len) {
		// SAFETY: the caller's contract.
		return unsafe {
			let array = array(env, buf.bytes("jni"));
			buf.free();
			array
		};
	}
	let len = lent_len(&buf);
	// SAFETY: the caller's contract.
	let lent = [unsafe { self::owner(buf) }, len.into()];
	// SAFETY: `env` is this thread's.
	unsafe {
		let array = ((**env).v1_2.NewLongArray)(env, 2);
		if array.is_null() {
			fail(env, "jni", "a long[] is out of memory");
		}
		((**env).v1_2.SetLongArrayRegion)(env, array, 0, 2, lent.as_ptr());
		array
	}
}

/// The length of a buffer handed to Kotlin, whose `Bytes` counts in an `Int`.
fn lent_len(buf: &rt::Buf) -> i32 {
	match i32::try_from(buf.len) {
		Ok(len) => len,
		Err(_) => rt::fail("jni", "a buffer is too long for Bytes"),
	}
}

/// The owner of a buffer Rust returned, handed to Kotlin uncopied: a view, which Rust lent
/// only for a call, is copied into an owned buffer.
///
/// # Safety
/// `buf` is a buffer Rust returned or lent, not none, and freed by nothing else.
unsafe fn owner(buf: rt::Buf) -> jlong {
	let buf = match buf.owner.is_null() {
		// SAFETY: the caller's contract.
		true => rt::Buf::owned(bytes::Bytes::copy_from_slice(unsafe { buf.bytes("jni") })),
		false => buf,
	};
	buf.owner as usize as jlong
}

/// The bytes `owner` holds from `start`, `len` long, failing loud past their end, which
/// Kotlin checks first.
///
/// # Safety
/// `owner` came from [`hand`], and is not yet freed.
unsafe fn range<'a>(owner: jlong, start: jint, len: jint) -> &'a [u8] {
	// SAFETY: the caller's contract; the owner holds the bytes until freed.
	let bytes = unsafe {
		let buf = rt::Buf::of_owner(owner as usize as _);
		std::slice::from_raw_parts(buf.ptr, buf.len)
	};
	match (usize::try_from(start), usize::try_from(len)) {
		(Ok(start), Ok(len)) if start <= bytes.len() && len <= bytes.len() - start => &bytes[start..start + len],
		_ => rt::fail("jni", "a read is past a lent buffer's end"),
	}
}

/// The byte at `index` of those `owner` holds.
///
/// # Safety
/// As [`range`].
unsafe fn byte_at(owner: jlong, index: jint) -> jbyte {
	// SAFETY: the caller's contract.
	unsafe { range(owner, index, 1)[0] as jbyte }
}

/// Copy the bytes `owner` holds from `start`, `len` long, into `array` at `at`.
///
/// # Safety
/// As [`range`], and `array` is a live `byte[]`.
unsafe fn copy(env: *mut JNIEnv, owner: jlong, start: jint, len: jint, array: jbyteArray, at: jint) {
	// SAFETY: the caller's contract; JNI throws if `array` is too short.
	unsafe {
		let bytes = range(owner, start, len);
		((**env).v1_2.SetByteArrayRegion)(env, array, at, len, bytes.as_ptr().cast());
	}
}

/// Copy the bytes `owner` holds from `start`, `len` long, into the memory of `buffer`, a
/// direct `ByteBuffer`, at `at`.
///
/// # Safety
/// As [`range`], and `buffer` is a live direct `ByteBuffer`.
unsafe fn copy_direct(env: *mut JNIEnv, owner: jlong, start: jint, len: jint, buffer: jobject, at: jint) {
	let to = direct_range(env, buffer, at, len);
	// SAFETY: the caller's contract, and `to` reaches `len` bytes; Rust's never overlap Java's,
	// and nothing touches them meanwhile, as `Bytes.copyInto(ByteBuffer)` documents.
	unsafe {
		let bytes = range(owner, start, len);
		std::ptr::copy_nonoverlapping(bytes.as_ptr(), to, bytes.len());
	}
}

/// Free the bytes `owner` holds, which this library lent, and take them off its lends. A
/// `Bytes` frees through whichever library registered the std package's natives last, which
/// calls this library's through the address [`lender`] gives.
///
/// # Safety
/// `owner` came from this library's [`hand`], and is freed once.
unsafe extern "C" fn free_lent(owner: jlong) {
	// SAFETY: the caller's contract.
	let buf = unsafe { rt::Buf::of_owner(owner as usize as _) };
	let len = buf.len;
	// SAFETY: the caller's contract.
	unsafe { buf.free() };
	unlend(len);
}

/// What frees the bytes this library lends, as a `Bytes` it lent holds it: the address of
/// [`free_lent`], which stays mapped as long as the library, which the JVM never unloads
/// while its class is live.
pub fn lender() -> jlong {
	free_lent as unsafe extern "C" fn(jlong) as usize as jlong
}

/// The std package's `Natives`, which [`load`] registers: each reads through the owner of
/// the bytes, whichever library made it, and frees through the lender's [`free_lent`].
fn std_natives() -> [JNINativeMethod; 4] {
	[
		JNINativeMethod {
			name: c"get".as_ptr() as _,
			signature: c"(Lrust2/std/Lent;JI)B".as_ptr() as _,
			fnPtr: std_get as *mut c_void,
		},
		JNINativeMethod {
			name: c"copy".as_ptr() as _,
			signature: c"(Lrust2/std/Lent;JII[BI)V".as_ptr() as _,
			fnPtr: std_copy as *mut c_void,
		},
		JNINativeMethod {
			name: c"copyDirect".as_ptr() as _,
			signature: c"(Lrust2/std/Lent;JIILjava/nio/ByteBuffer;I)V".as_ptr() as _,
			fnPtr: std_copy_direct as *mut c_void,
		},
		JNINativeMethod {
			name: c"free".as_ptr() as _,
			signature: c"(JJ)V".as_ptr() as _,
			fnPtr: std_free as *mut c_void,
		},
	]
}

/// `Natives.get`: the byte at `index` of those `owner` holds, which `lent` keeps from being
/// freed.
unsafe extern "system" fn std_get(_: *mut JNIEnv, _: jclass, _: jobject, owner: jlong, index: jint) -> jbyte {
	// SAFETY: a `Lent`'s owner, live while the call holds it.
	unsafe { byte_at(owner, index) }
}

/// `Natives.copy`, as [`copy`].
unsafe extern "system" fn std_copy(
	env: *mut JNIEnv,
	_: jclass,
	_: jobject,
	owner: jlong,
	start: jint,
	len: jint,
	destination: jbyteArray,
	at: jint,
) {
	// SAFETY: as `std_get`, and `destination` is a live `byte[]`.
	unsafe { copy(env, owner, start, len, destination, at) }
}

/// `Natives.copyDirect`, as [`copy_direct`].
unsafe extern "system" fn std_copy_direct(
	env: *mut JNIEnv,
	_: jclass,
	_: jobject,
	owner: jlong,
	start: jint,
	len: jint,
	destination: jobject,
	at: jint,
) {
	// SAFETY: as `std_get`, and `destination` is a live direct `ByteBuffer`.
	unsafe { copy_direct(env, owner, start, len, destination, at) }
}

/// `Natives.free`: free the bytes `owner` holds through `lender`, the [`free_lent`] of the
/// library that lent them.
unsafe extern "system" fn std_free(_: *mut JNIEnv, _: jclass, owner: jlong, lender: jlong) {
	// SAFETY: a `Lent` holds its lender's `lender()`, a function of this signature, and frees
	// its owner once.
	unsafe {
		let free = std::mem::transmute::<usize, unsafe extern "C" fn(jlong)>(lender as usize);
		free(owner)
	}
}

/// A buffer Rust returned as a `byte[]`, or null for none, freeing it.
///
/// # Safety
/// `buf` is a buffer Rust returned, freed by nothing else.
pub unsafe fn owned(env: *mut JNIEnv, buf: rt::Buf) -> jbyteArray {
	if buf.is_none() {
		return std::ptr::null_mut();
	}
	// SAFETY: the caller's contract.
	unsafe {
		let array = array(env, buf.bytes("jni"));
		buf.free();
		array
	}
}

/// A buffer Rust lent for a call as a `byte[]`, or null for none.
///
/// # Safety
/// `buf` is a buffer Rust lent for the call.
pub unsafe fn lent(env: *mut JNIEnv, buf: rt::Buf) -> jbyteArray {
	match buf.is_none() {
		true => std::ptr::null_mut(),
		// SAFETY: the caller's contract.
		false => array(env, unsafe { buf.bytes("jni") }),
	}
}

/// Set the first of Kotlin's `long[]` `slots` to `values`: a returned record's scalars,
/// which cross with no `byte[]` to allocate and decode. Slots shorter than `values` throw.
pub fn slots(env: *mut JNIEnv, slots: jlongArray, values: &[i64]) {
	// SAFETY: `env` is this thread's, `slots` a live `long[]` the call was given, and
	// `values` holds `values.len()` longs, which a record's few scalars fit a `jsize`.
	unsafe { ((**env).v1_2.SetLongArrayRegion)(env, slots, 0, values.len() as jsize, values.as_ptr()) }
}

/// Which Kotlin `__Handle` reference [`Closing`] holds, if any.
enum ClosingHandle {
	/// A close that frees nothing.
	Empty,
	/// A local reference on `env`, valid for this thread's close alone.
	Local { env: *mut JNIEnv, handle: jobject },
	/// A global reference created on `env`, valid from any thread (such as a home) and
	/// deleted when [`Closing`] drops.
	Global { env: *mut JNIEnv, handle: jobject },
}

/// Kotlin's `__Handle` a close drops the value of in one crossing, or [`ClosingHandle::Empty`]
/// for a close that frees nothing: a global reference for a value that is not `Send`, whose
/// drop commits on its home. Once the drop commits, dropping this frees the native handle with
/// `free`, however the drop then ends, as a `Drop` that unwinds would skip a free after it.
pub struct Closing<F: FnOnce()> {
	handle: ClosingHandle,
	committed: AtomicBool,
	free: Option<F>,
}

static STATE: OnceLock<usize> = OnceLock::new();

impl<F: FnOnce()> Closing<F> {
	/// Of a value whose drop commits on this thread.
	pub fn here(env: *mut JNIEnv, handle: jobject, free: F) -> Self {
		let handle = match handle.is_null() {
			true => ClosingHandle::Empty,
			false => ClosingHandle::Local { env, handle },
		};
		Self {
			handle,
			committed: AtomicBool::new(false),
			free: Some(free),
		}
	}

	/// Of a value that is not `Send`, whose drop may commit on its home.
	pub fn anywhere(env: *mut JNIEnv, handle: jobject, free: F) -> Self {
		let handle = match handle.is_null() {
			true => ClosingHandle::Empty,
			false => ClosingHandle::Global {
				env,
				handle: global(env, handle).cast(),
			},
		};
		Self {
			handle,
			committed: AtomicBool::new(false),
			free: Some(free),
		}
	}

	/// What a drop's commit calls, with what, or nothing for a close that frees nothing.
	pub fn signal(&self) -> (Option<unsafe extern "C" fn(*mut c_void)>, *mut c_void) {
		match self.handle {
			ClosingHandle::Empty => (None, std::ptr::null_mut()),
			ClosingHandle::Local { .. } | ClosingHandle::Global { .. } => {
				(Some(Self::committed), std::ptr::from_ref(self).cast_mut().cast())
			}
		}
	}

	/// Store the handle's state closed, no longer closing, once its drop can no longer fail:
	/// so a close waiting on it returns, before any `Drop` runs.
	///
	/// # Safety
	/// `data` is a live [`Closing`] [`Self::signal`] gave, on its thread unless global.
	unsafe extern "C" fn committed(data: *mut c_void) {
		// SAFETY: the caller's contract.
		let closing = unsafe { &*data.cast::<Self>() };
		let (env, handle) = match closing.handle {
			ClosingHandle::Local { env, handle } => (env, handle),
			ClosingHandle::Global { handle, .. } => (env(), handle),
			ClosingHandle::Empty => unreachable!("signal returns None for Empty"),
		};
		let id = *STATE.get_or_init(|| {
			// SAFETY: `env` is this thread's, and `handle` a live `__Handle`.
			unsafe {
				let class = ((**env).v1_2.GetObjectClass)(env, handle);
				let id = ((**env).v1_2.GetFieldID)(env, class, c"state".as_ptr(), c"J".as_ptr());
				if id.is_null() {
					fail(env, "jni", "a Kotlin field the library sets is missing");
				}
				((**env).v1_2.DeleteLocalRef)(env, class);
				id as usize
			}
		}) as jfieldID;
		// SAFETY: as above; `state` is a `long`, and 1 its `CLOSED`.
		unsafe { ((**env).v1_2.SetLongField)(env, handle, id, 1) };
		// Read once the drop returns or unwinds, after the home, if any, ran it.
		closing.committed.store(true, Ordering::Release);
	}
}

/// `rt::close_drain`, for Kotlin's close, raising what a `Drop` it runs unwinds with.
pub fn close_drain(env: *mut JNIEnv, raw: jlong) -> jboolean {
	entry(env, || rt::close_drain(raw as usize as _)).into()
}

impl<F: FnOnce()> Drop for Closing<F> {
	fn drop(&mut self) {
		if let ClosingHandle::Global { env, handle } = self.handle {
			// SAFETY: `anywhere` made it on this thread, and it is deleted once.
			unsafe { ((**env).v1_2.DeleteGlobalRef)(env, handle) };
		}
		if self.committed.load(Ordering::Acquire)
			&& let Some(free) = self.free.take()
		{
			free();
		}
	}
}

/// A global reference to a Kotlin value, which Rust may hold on any thread.
pub fn global(env: *mut JNIEnv, value: jobject) -> *mut c_void {
	if value.is_null() {
		rt::fail("jni", "a Kotlin value is null");
	}
	// SAFETY: `env` is this thread's, and `value` a live reference.
	let global = unsafe { ((**env).v1_2.NewGlobalRef)(env, value) };
	// Null only once the JVM ran out of memory, which no caller could recover from.
	if global.is_null() {
		fail(env, "jni", "the JVM made no global reference");
	}
	global.cast()
}

/// Delete a global reference [`global`] made, from any thread.
///
/// # Safety
/// `data` is a global reference, deleted once.
pub unsafe extern "C" fn free_global(data: *mut c_void) {
	let env = env();
	// SAFETY: the caller's contract.
	unsafe { ((**env).v1_2.DeleteGlobalRef)(env, data.cast()) };
}

static FREE: OnceLock<usize> = OnceLock::new();

/// Let go of a Kotlin implementation of a trait, from any thread: closed first if it is
/// `AutoCloseable`.
///
/// # Safety
/// `data` is a global reference, deleted once.
pub unsafe extern "C" fn free_callback(data: *mut c_void) {
	upcall("free", |env| {
		let id = method(env, &FREE, c"__free", c"(Ljava/lang/Object;)V");
		let args = [jvalue { l: data.cast() }];
		// SAFETY: `__free` takes the implementation.
		unsafe { ((**env).v1_2.CallStaticVoidMethodA)(env, class(), id, args.as_ptr()) };
	});
	// SAFETY: the caller's contract.
	unsafe { free_global(data) };
}

/// A global reference for the length of a call.
pub struct Global(pub *mut c_void);

impl Global {
	pub fn new(env: *mut JNIEnv, value: jobject) -> Self {
		Self(global(env, value))
	}
}

impl Drop for Global {
	fn drop(&mut self) {
		// SAFETY: made by `new`, and dropped once.
		unsafe { free_global(self.0) };
	}
}

/// A Kotlin `Waker`, counted: Rust holds one reference per waker it was given, and Kotlin
/// one while it polls a future with it.
pub struct Node {
	waker: *mut c_void,
	refs: AtomicUsize,
}

/// A node holding one reference, for a `Waker`.
pub fn node(env: *mut JNIEnv, waker: jobject) -> *mut Node {
	Box::into_raw(Box::new(Node {
		waker: global(env, waker),
		refs: AtomicUsize::new(1),
	}))
}

/// Drop a reference to `node`, freeing it with the last.
///
/// # Safety
/// The caller holds a reference to `node`.
pub unsafe extern "C" fn unref(node: *mut c_void) {
	let node = node.cast::<Node>();
	// SAFETY: the caller's contract.
	if unsafe { &*node }.refs.fetch_sub(1, Ordering::AcqRel) == 1 {
		// SAFETY: that was the last reference.
		let node = unsafe { Box::from_raw(node) };
		// SAFETY: the node made the global reference.
		unsafe { free_global(node.waker) };
	}
}

static WAKE: OnceLock<usize> = OnceLock::new();

unsafe extern "C" fn wake(node: *mut c_void) {
	// SAFETY: Rust holds a reference to the node while it may wake it.
	let waker = unsafe { &*node.cast::<Node>() }.waker;
	upcall("wake", |env| {
		let id = method(env, &WAKE, c"__wake", c"(Ljava/lang/Object;)V");
		let args = [jvalue { l: waker.cast() }];
		// SAFETY: `wake` takes the waker.
		unsafe { ((**env).v1_2.CallStaticVoidMethodA)(env, class(), id, args.as_ptr()) };
	});
}

/// `node` as a waker that borrows its reference: a poll given it again reuses it rather
/// than dropping it.
pub fn lend(node: *mut Node) -> rt::Waker {
	rt::Waker {
		wake: Some(wake),
		drop: Some(unref),
		data: node.cast(),
	}
}

/// `node` as a waker holding a new reference, which Rust drops.
///
/// # Safety
/// The caller holds a reference to `node`.
pub unsafe fn give(node: *mut Node) -> rt::Waker {
	// SAFETY: the caller's contract.
	unsafe { &*node }.refs.fetch_add(1, Ordering::Relaxed);
	lend(node)
}

/// Poll a future with a waker, writing its result into the writer if it finished, or a
/// failed check's status into the last, for a future that is not `Send`.
pub type Poll = unsafe fn(*mut c_void, rt::Waker, &mut Writer, &mut i32) -> bool;

/// Poll the future just made, and free it if it finished: the call and its first poll are
/// one crossing. Its writer holds a bool, true when finished, then the result, or else the
/// future and the waker node made for `signal`, which Kotlin polls and frees.
///
/// # Safety
/// `future` is a live future that `poll` and `free` take, and `signal` a Kotlin `Waker`.
/// None once a poll's check failed, which throws as the native method returns.
pub unsafe fn start(
	env: *mut JNIEnv,
	future: *mut c_void,
	signal: jobject,
	poll: Poll,
	free: unsafe fn(*mut c_void),
	what: &str,
) -> Option<Writer> {
	let mut w = Writer::default();
	w.put(true);
	// Most futures are ready at once, so the first poll takes no waker: a node costs a
	// global reference, and two crossings to free it.
	let none = rt::Waker {
		wake: None,
		drop: None,
		data: std::ptr::null_mut(),
	};
	let mut status = 0;
	// A poll that unwinds frees what Kotlin has no handle yet to free.
	let starting = Starting::new(future, free);
	// SAFETY: the caller's contract.
	let ready = unsafe { poll(future, none, &mut w, &mut status) };
	if ready || status != 0 {
		drop(starting);
		return match status {
			0 => Some(w),
			_ => {
				refuse::<()>(env, status, what);
				None
			}
		};
	}
	// Pending, so polled again with the waker it parks on, which replaces the first.
	let node = node(env, signal);
	let starting = starting.bind(node);
	// SAFETY: as above, and `node` holds a reference for this.
	let ready = unsafe { poll(future, give(node), &mut w, &mut status) };
	if ready {
		drop(starting);
		return Some(w);
	}
	starting.disarm();
	let mut w = Writer::default();
	w.put(false);
	w.put(future);
	w.put(node.cast::<c_void>());
	Some(w)
}

/// Typestate unwind guard for [`start`]: starts [`Unbound`] (frees only `future` on drop)
/// and transitions via [`Starting::bind`] to [`Bound`] (frees `future` and `node` on drop)
/// until [`Starting::disarm`] transfers ownership to Kotlin.
struct Starting<S: StartingState> {
	future: *mut c_void,
	free: unsafe fn(*mut c_void),
	state: S,
}

trait StartingState {
	unsafe fn drop_extra(&mut self);
}

struct Unbound;
struct Bound(*mut Node);

impl StartingState for Unbound {
	unsafe fn drop_extra(&mut self) {}
}

impl StartingState for Bound {
	unsafe fn drop_extra(&mut self) {
		// SAFETY: `start` created `self.0` and never handed it to Kotlin.
		unsafe { unref(self.0.cast()) };
	}
}

impl Starting<Unbound> {
	fn new(future: *mut c_void, free: unsafe fn(*mut c_void)) -> Self {
		Self {
			future,
			free,
			state: Unbound,
		}
	}

	fn bind(self, node: *mut Node) -> Starting<Bound> {
		let future = self.future;
		let free = self.free;
		std::mem::forget(self);
		Starting {
			future,
			free,
			state: Bound(node),
		}
	}
}

impl Starting<Bound> {
	fn disarm(self) {
		std::mem::forget(self);
	}
}

impl<S: StartingState> Drop for Starting<S> {
	fn drop(&mut self) {
		// SAFETY: `start`'s contract; Kotlin got neither, so this is their only free.
		unsafe {
			(self.free)(self.future);
			self.state.drop_extra();
		}
	}
}

/// Poll `future` again with `node`, whose reference Rust holds from the first poll that
/// pended: its result, or null while pending.
///
/// # Safety
/// `future` is a live future that `poll` takes, and Rust holds a reference to `node`.
/// A failed check throws as the native method returns, which ignores its null.
pub unsafe fn poll(env: *mut JNIEnv, future: *mut c_void, node: *mut Node, poll: Poll, what: &str) -> Option<Writer> {
	let mut w = Writer::default();
	let mut status = 0;
	// SAFETY: the caller's contract.
	match unsafe { poll(future, lend(node), &mut w, &mut status) } {
		true => Some(w),
		false if status != 0 => {
			refuse::<()>(env, status, what);
			None
		}
		false => None,
	}
}

static POLL: OnceLock<usize> = OnceLock::new();

/// A Kotlin `Pollable` as the future Rust polls, which Rust closes once it drops it.
pub fn future(env: *mut JNIEnv, pollable: jobject) -> rt::ForeignFuture {
	rt::ForeignFuture {
		poll: Some(poll_future),
		free: Some(free_callback),
		data: global(env, pollable),
	}
}

/// What tells a payload this library's Kotlin made from any other before its data is read,
/// where Rust may hand back one of another producer: its address, writable so no linker
/// folds it into another's.
static TAG: std::sync::atomic::AtomicU8 = std::sync::atomic::AtomicU8::new(0);

fn tag() -> *const c_void {
	(&raw const TAG).cast()
}

/// A Kotlin `Pollable` as the future of a payload, which a function generic over its input
/// future's output takes: once it ends, its payload holds a global reference to its
/// `__Outcome`, what it returned or threw.
pub fn payload_future(env: *mut JNIEnv, pollable: jobject) -> crate::PayloadFuture {
	crate::PayloadFuture {
		poll: Some(poll_payload_future),
		free: Some(free_callback),
		data: global(env, pollable),
	}
}

static OUTCOME: OnceLock<usize> = OnceLock::new();
static SET: OnceLock<usize> = OnceLock::new();

/// Poll a Kotlin `Pollable` of a value, of the glue's `__settable_` wrapping, as
/// [`poll_future`] does: once it is ready, Kotlin's `__Setter` it ended with sets what it
/// ended with in `slot`, Rust's slot of `S`, through the output's setter, on this thread, as
/// the JVM lets any thread lower a value. Anything it throws aborts, as no caller awaits the
/// poll to throw to.
///
/// # Safety
/// As [`poll_future`]'s, and `slot` is the slot Rust lent the poll.
pub unsafe extern "C" fn poll_value<S>(data: *mut c_void, waker: rt::Waker, slot: *mut S) -> bool {
	// SAFETY: the caller's contract.
	let ready = unsafe { poll_future(data, waker) };
	if ready {
		upcall("poll", |env| {
			let id = method(env, &SET, c"__set", c"(Ljava/lang/Object;J)V");
			let args = [jvalue { l: data.cast() }, jvalue { j: slot as usize as jlong }];
			// SAFETY: `__set` takes the `Pollable`, which has ended, and the slot's pointer.
			unsafe { ((**env).v1_2.CallStaticVoidMethodA)(env, class(), id, args.as_ptr()) };
			threw(env, "poll");
		});
	}
	ready
}

/// Poll a Kotlin `Pollable` as [`poll_future`] does, writing its outcome's payload once it
/// is ready.
unsafe extern "C" fn poll_payload_future(data: *mut c_void, waker: rt::Waker, out: *mut crate::Payload) -> bool {
	// SAFETY: the foreign future's contract, as Rust polls this one.
	let ready = unsafe { poll_future(data, waker) };
	if ready {
		let outcome = upcall("poll", |env| {
			let id = method(env, &OUTCOME, c"__outcome", c"(Ljava/lang/Object;)Ljava/lang/Object;");
			let args = [jvalue { l: data.cast() }];
			// SAFETY: `__outcome` takes the `Pollable`, which has ended.
			let local = unsafe { ((**env).v1_2.CallStaticObjectMethodA)(env, class(), id, args.as_ptr()) };
			threw(env, "poll");
			global(env, local)
		});
		// SAFETY: a ready poll writes the payload Rust reads. Rust releases the global
		// reference once, from any thread, unless it hands it back.
		unsafe {
			out.write(crate::Payload {
				data: outcome.cast(),
				free: Some(free_global),
				tag: tag(),
			})
		};
	}
	ready
}

/// The payload Rust hands back, as the global reference to the `__Outcome` Kotlin takes
/// with [`payload_take`]: one this library's Kotlin made, or the call aborts before
/// reading data another producer owns.
pub fn payload_out(payload: crate::Payload) -> jlong {
	if payload.tag != tag() || payload.data.is_null() {
		rt::fail("payload", "a payload Kotlin did not make reached Kotlin");
	}
	payload.data as usize as jlong
}

/// The `__Outcome` the global reference `raw`, which [`payload_out`] gave, holds: as a
/// local reference, the global one deleted.
///
/// # Safety
/// `raw` is a global reference [`payload_out`] gave, taken once.
pub unsafe fn payload_take(env: *mut JNIEnv, raw: jlong) -> jobject {
	let global: jobject = raw as usize as _;
	// SAFETY: the caller's contract.
	unsafe {
		let local = ((**env).v1_2.NewLocalRef)(env, global);
		((**env).v1_2.DeleteGlobalRef)(env, global);
		local
	}
}

/// Poll a Kotlin `Pollable`, from any thread, handing it Rust's waker as [`returned`]
/// boxes it.
unsafe extern "C" fn poll_future(data: *mut c_void, waker: rt::Waker) -> bool {
	let waker = returned(waker);
	upcall("poll", |env| {
		let id = method(env, &POLL, c"__poll", c"(Ljava/lang/Object;J)Z");
		let args = [jvalue { l: data.cast() }, jvalue { j: waker }];
		// SAFETY: `__poll` takes the `Pollable` and the waker's pointer.
		unsafe { ((**env).v1_2.CallStaticBooleanMethodA)(env, class(), id, args.as_ptr()) }
	})
}

static READ: OnceLock<usize> = OnceLock::new();
static SEEK: OnceLock<usize> = OnceLock::new();
static IO_ERROR: OnceLock<usize> = OnceLock::new();
static ERROR: OnceLock<usize> = OnceLock::new();

/// A Kotlin `SeekableByteChannel`, held by the global reference `channel`, as the reader
/// Rust reads for the call.
pub fn reader(channel: *mut c_void) -> rt::ForeignReader {
	rt::ForeignReader {
		read: Some(read_channel),
		seek: Some(seek_channel),
		data: channel,
	}
}

/// Read a Kotlin channel into `buf`, from any thread: as many bytes as one `read` gives,
/// copied out of the `byte[]` Kotlin fills, so Kotlin never sees Rust's memory.
unsafe extern "C" fn read_channel(data: *mut c_void, buf: *mut u8, len: usize, n: *mut usize, err: *mut rt::Buf) -> bool {
	upcall("SeekableByteChannel.read", |env| {
		let id = method(env, &READ, c"__read", c"(Ljava/lang/Object;I)[B");
		let asked = len.min(jint::MAX as usize);
		let args = [jvalue { l: data.cast() }, jvalue { i: asked as jint }];
		// SAFETY: `__read` takes the channel and how many bytes to read.
		let array = unsafe { ((**env).v1_2.CallStaticObjectMethodA)(env, class(), id, args.as_ptr()) };
		if let Some(error) = caught(env, "SeekableByteChannel.read", &IO_ERROR, c"__io_error") {
			// SAFETY: C's contract: `err` is writable.
			unsafe { err.write(rt::Buf::vec(error)) };
			return false;
		}
		// SAFETY: `__read` returned a `byte[]` of at most `asked` bytes, which `buf` holds.
		unsafe {
			let read = ((**env).v1_2.GetArrayLength)(env, array).clamp(0, asked as jint);
			((**env).v1_2.GetByteArrayRegion)(env, array, 0, read, buf.cast());
			n.write(read as usize);
		}
		true
	})
}

/// Seek a Kotlin channel, from any thread.
unsafe extern "C" fn seek_channel(data: *mut c_void, whence: std::ffi::c_int, offset: i64, position: *mut u64, err: *mut rt::Buf) -> bool {
	upcall("SeekableByteChannel.position", |env| {
		let id = method(env, &SEEK, c"__seek", c"(Ljava/lang/Object;IJ)J");
		let args = [jvalue { l: data.cast() }, jvalue { i: whence }, jvalue { j: offset }];
		// SAFETY: `__seek` takes the channel, where to seek from, and how far.
		let at = unsafe { ((**env).v1_2.CallStaticLongMethodA)(env, class(), id, args.as_ptr()) };
		if let Some(error) = caught(env, "SeekableByteChannel.position", &IO_ERROR, c"__io_error") {
			// SAFETY: C's contract: `err` is writable.
			unsafe { err.write(rt::Buf::vec(error)) };
			return false;
		}
		// SAFETY: C's contract: `position` is writable. Its bits, unsigned, as `__seek` returns
		// a position past `Long.MAX_VALUE`.
		unsafe { position.write(at.cast_unsigned()) };
		true
	})
}

/// The error of the exception a closure threw, cleared, if it is the binding's own
/// exception of a `String`, as a closure returning a `Result` fails. A value its Rust type
/// cannot hold unwinds, as [`unwinds`] says.
pub fn thrown(env: *mut JNIEnv, what: &str) -> Option<Vec<u8>> {
	if pending(env) {
		unwind(env, what);
	}
	caught(env, what, &ERROR, c"__error")
}

/// The error of the exception pending, cleared, if the Kotlin function `name` takes it
/// as one Rust returns; none if nothing threw. Any other aborts, as [`upcall`] does.
fn caught(env: *mut JNIEnv, what: &str, cache: &OnceLock<usize>, name: &CStr) -> Option<Vec<u8>> {
	// SAFETY: `env` is this thread's, and `thrown` a live reference.
	unsafe {
		let thrown = ((**env).v1_2.ExceptionOccurred)(env);
		if thrown.is_null() {
			return None;
		}
		((**env).v1_2.ExceptionClear)(env);
		let id = method(env, cache, name, c"(Ljava/lang/Throwable;)[B");
		let args = [jvalue { l: thrown }];
		let error = ((**env).v1_2.CallStaticObjectMethodA)(env, class(), id, args.as_ptr());
		if error.is_null() && !((**env).v1_2.ExceptionCheck)(env) {
			((**env).v1_2.Throw)(env, thrown);
		}
		if ((**env).v1_2.ExceptionCheck)(env) {
			fail(env, what, "a call into Kotlin threw");
		}
		bytes(env, error)
	}
}

static FAILED: OnceLock<usize> = OnceLock::new();

/// Raise the error a function returned, encoded in `w`, as the `_Native.__Failed` Kotlin turns
/// into its exception: a call's success path then returns its value with no `byte[]`.
pub fn raise(env: *mut JNIEnv, w: Writer) {
	let id = method(env, &FAILED, c"__failed", c"([B)Ljava/lang/Throwable;");
	let args = [jvalue { l: w.array(env) }];
	// SAFETY: `env` is this thread's, and `__failed` takes the error's bytes.
	unsafe {
		let failed = ((**env).v1_2.CallStaticObjectMethodA)(env, class(), id, args.as_ptr());
		if failed.is_null() || ((**env).v1_2.ExceptionCheck)(env) {
			fail(env, "jni", "a call into Kotlin threw");
		}
		((**env).v1_2.Throw)(env, failed);
	}
}

/// A Kotlin `Waker` passed by value: Rust holds its only reference.
pub fn waker(env: *mut JNIEnv, waker: jobject) -> rt::Waker {
	lend(node(env, waker))
}

/// A waker a function returned, boxed for Kotlin to hold as a `long`.
pub fn returned(waker: rt::Waker) -> jlong {
	Box::into_raw(Box::new(waker)) as usize as jlong
}

/// Wake a waker [`returned`] boxed.
///
/// # Safety
/// `raw` is one [`returned`] made, not yet dropped.
pub unsafe fn wake_returned(raw: jlong) {
	// SAFETY: the caller's contract.
	unsafe { (*(raw as usize as *const rt::Waker)).wake() };
}

/// Drop a waker [`returned`] boxed.
///
/// # Safety
/// `raw` is one [`returned`] made, dropped only here.
pub unsafe fn drop_returned(raw: jlong) {
	// SAFETY: the caller's contract.
	unsafe { Box::from_raw(raw as usize as *mut rt::Waker).release() };
}

/// Encoded values, read in the order they were written, with the arrays read, which the
/// arrays' views point into until the reader drops.
pub struct Reader<'a> {
	bytes: &'a [u8],
	arrays: Vec<Box<dyn std::any::Any>>,
	/// The call's thread, and the arrays the encoding names by place.
	env: *mut JNIEnv,
	refs: jobjectArray,
	/// The UTF-8 of each text the encoding names, in order, and how many it has read.
	texts: Vec<Vec<u8>>,
	read: usize,
	/// Whether the value read is one Rust takes, so Rust's own bytes in it, outside an
	/// array, cross as a second owner of them rather than a view.
	take: bool,
}

impl<'a> Reader<'a> {
	/// A reader of a value Rust only reads, as through a pointer, whose encoding names
	/// the objects of `refs` by place, with the place of each text after it; or none,
	/// having thrown, if a text holds a lone surrogate. Each text is encoded before any of
	/// the value is read, so nothing read needs freeing when one throws.
	pub fn new(env: *mut JNIEnv, bytes: &'a [u8], refs: jobjectArray) -> Option<Self> {
		let mut r = Self::plain(bytes);
		if refs.is_null() {
			return Some(r);
		}
		(r.env, r.refs) = (env, refs);
		let count = r.trailer(1)[0];
		let places = r.trailer(count as usize);
		r.texts = Vec::with_capacity(places.len());
		for place in places {
			let text = r.object(place, |env, text| utf8(env, text))?;
			r.texts.push(text);
		}
		Some(r)
	}

	/// A reader of a value passed by value, which Rust takes.
	pub fn taking(env: *mut JNIEnv, bytes: &'a [u8], refs: jobjectArray) -> Option<Self> {
		Self::new(env, bytes, refs).map(|r| Self { take: true, ..r })
	}

	/// A reader of a value that names no object, as a callback's return.
	pub fn plain(bytes: &'a [u8]) -> Self {
		Self {
			bytes,
			arrays: Vec::new(),
			env: std::ptr::null_mut(),
			refs: std::ptr::null_mut(),
			texts: Vec::new(),
			read: 0,
			take: false,
		}
	}

	/// The last `n` `i32`s of the encoding, taken off its end.
	fn trailer(&mut self, n: usize) -> Vec<i32> {
		let Some(at) = self.bytes.len().checked_sub(4 * n) else {
			rt::fail("jni", "an encoded value is truncated");
		};
		let (head, tail) = self.bytes.split_at(at);
		self.bytes = head;
		tail.chunks_exact(4)
			.map(|b| i32::from_le_bytes(b.try_into().expect("4 bytes")))
			.collect()
	}

	/// What `make` makes of the object at `at` of `refs`.
	fn object<T>(&mut self, at: i32, make: impl FnOnce(*mut JNIEnv, jobject) -> T) -> T {
		if self.refs.is_null() {
			rt::fail("jni", "an encoded value names an object, but none were passed");
		}
		let env = self.env;
		// SAFETY: `refs` is the live `Object[]` the call was given; JNI throws past its end.
		let object = unsafe { ((**env).v1_2.GetObjectArrayElement)(env, self.refs, at) };
		// SAFETY: as above.
		if object.is_null() || unsafe { ((**env).v1_2.ExceptionCheck)(env) } {
			fail(env, "jni", "an encoded value names no object");
		}
		let made = make(env, object);
		// SAFETY: a local reference made here.
		unsafe { ((**env).v1_2.DeleteLocalRef)(env, object) };
		made
	}

	/// The next text the encoding names, as [`Self::kept`] keeps it.
	fn text(&mut self) -> rt::Buf {
		let Some(text) = self.texts.get_mut(self.read) else {
			rt::fail("jni", "an encoded value names more text than it has");
		};
		self.read += 1;
		match self.take {
			true => rt::Buf::vec(std::mem::take(text)),
			// The vector's heap block, which the view reads, stays put until the reader drops.
			false => rt::Buf::view(text),
		}
	}

	/// Bytes made once by `make` from the object at `at` of `refs`: taken where the reader
	/// takes, else kept until it drops and read in place.
	fn referred(&mut self, at: i32, make: impl FnOnce(*mut JNIEnv, jobject) -> Vec<u8>) -> rt::Buf {
		let bytes = self.object(at, make);
		if self.take {
			return rt::Buf::vec(bytes);
		}
		let view = rt::Buf::view(&bytes);
		// The vector's heap block, which the view reads, stays put as the box moves.
		self.arrays.push(Box::new(bytes));
		view
	}

	fn take(&mut self, n: usize) -> &'a [u8] {
		if self.bytes.len() < n {
			rt::fail("jni", "an encoded value is truncated");
		}
		let (head, rest) = self.bytes.split_at(n);
		self.bytes = rest;
		head
	}

	pub fn get<T: Wire>(&mut self) -> T {
		T::read(self)
	}
}

thread_local! {
	/// The native codec buffer, kept between calls and lent only while a return factory runs.
	static SCRATCH: Cell<Vec<MaybeUninit<u8>>> = const { Cell::new(Vec::new()) };
}

/// Values encoded into a `byte[]` for Kotlin. It holds `MaybeUninit` bytes, the units an
/// opaque value's C struct is made of, and hands JNI them by pointer.
pub struct Writer(Vec<MaybeUninit<u8>>);

impl Default for Writer {
	fn default() -> Self {
		Self(SCRATCH.try_with(Cell::take).unwrap_or_default())
	}
}

impl Drop for Writer {
	fn drop(&mut self) {
		let mut buf = std::mem::take(&mut self.0);
		// A large one is let go, so no thread keeps the biggest value it ever returned.
		if buf.capacity() <= 4096 {
			buf.clear();
			let _ = SCRATCH.try_with(|scratch| scratch.set(buf));
		}
	}
}

impl Writer {
	pub fn put<T: Wire>(&mut self, value: T) {
		value.write(self);
	}

	pub fn array(self, env: *mut JNIEnv) -> jbyteArray {
		// SAFETY: the vector holds its length in bytes, which JNI copies as they are.
		unsafe { raw_array(env, self.0.as_ptr().cast(), self.0.len()) }
	}

	fn extend(&mut self, bytes: &[u8]) {
		// SAFETY: a `u8` is a `MaybeUninit<u8>`.
		self.0.extend_from_slice(unsafe { &*(std::ptr::from_ref(bytes) as *const [MaybeUninit<u8>]) });
	}

	/// Construct a Kotlin value while this writer's native buffer is alive. The generated
	/// factory reads it completely and retains neither the buffer nor its reader.
	pub fn value(self, env: *mut JNIEnv, cache: &OnceLock<usize>, name: &CStr, back: jobject) -> jobject {
		let id = method(env, cache, name, c"(Ljava/nio/ByteBuffer;[Ljava/lang/Object;)Ljava/lang/Object;");
		let len = i32::try_from(self.0.len()).unwrap_or_else(|_| rt::fail("jni", "a value is too large for a ByteBuffer"));
		// SAFETY: this writer owns the allocation through the synchronous factory call.
		// Even an empty Vec has a non-null aligned pointer. Kotlin cannot retain the view.
		unsafe {
			let buffer = ((**env).v1_4.NewDirectByteBuffer)(env, self.0.as_ptr() as *mut c_void, len as jlong);
			if buffer.is_null() {
				fail(env, "jni", "cannot make a return buffer");
			}
			let args = [jvalue { l: buffer }, jvalue { l: back }];
			let result = ((**env).v1_2.CallStaticObjectMethodA)(env, class(), id, args.as_ptr());
			// A declared Rust error is thrown by the factory, after applying writebacks.
			// Leave it pending for the JVM, including a null success such as Option::None.
			((**env).v1_2.DeleteLocalRef)(env, buffer);
			result
		}
	}
}

/// An opaque value's C struct from the `W` `long`s Kotlin holds it in: its bytes, in the
/// words' order, as [`to_words`] put them.
pub fn from_words<T: Copy, const W: usize>(words: [jlong; W]) -> T {
	const { assert!(size_of::<T>() <= W * size_of::<jlong>()) };
	let mut value = std::mem::MaybeUninit::<T>::zeroed();
	// SAFETY: `T` is a struct of `MaybeUninit` units, any bytes of which are one.
	unsafe {
		std::ptr::copy_nonoverlapping(words.as_ptr().cast::<u8>(), value.as_mut_ptr().cast::<u8>(), size_of::<T>());
		value.assume_init()
	}
}

/// The `W` `long`s Kotlin holds an opaque value's C struct in: its bytes, then zeros.
/// Kotlin compares a value class of one by it.
pub fn to_words<T: Copy, const W: usize>(value: T) -> [jlong; W] {
	const { assert!(size_of::<T>() <= W * size_of::<jlong>()) };
	let mut words = [0; W];
	// SAFETY: an opaque value's C struct initializes every byte, as the glue makes it.
	unsafe { std::ptr::copy_nonoverlapping((&raw const value).cast::<u8>(), words.as_mut_ptr().cast::<u8>(), size_of::<T>()) };
	words
}

/// An opaque value's C struct as it crosses encoded: the `W` words Kotlin holds it in,
/// whose little-endian bytes are its own on a little-endian target.
pub fn read_words<T: Copy, const W: usize>(r: &mut Reader<'_>) -> T {
	const { assert!(size_of::<T>() <= W * size_of::<jlong>() && cfg!(target_endian = "little")) };
	let bytes = r.take(W * size_of::<jlong>());
	let mut value = std::mem::MaybeUninit::<T>::zeroed();
	// SAFETY: `T` is a struct of `MaybeUninit` units, any bytes of which are one.
	unsafe {
		std::ptr::copy_nonoverlapping(bytes.as_ptr(), value.as_mut_ptr().cast::<u8>(), size_of::<T>());
		value.assume_init()
	}
}

/// Encode an opaque value's C struct as the `W` words Kotlin holds it in: its bytes, then
/// zeros.
pub fn write_words<T: Copy, const W: usize>(w: &mut Writer, value: T) {
	const { assert!(size_of::<T>() <= W * size_of::<jlong>() && cfg!(target_endian = "little")) };
	let n = W * size_of::<jlong>();
	w.0.reserve(n);
	let start = w.0.len();
	// SAFETY: the vector has room for `n` more bytes, each written before its length grows.
	unsafe {
		let at = w.0.as_mut_ptr().add(start).cast::<u8>();
		std::ptr::write_bytes(at, 0, n);
		std::ptr::copy_nonoverlapping((&raw const value).cast::<u8>(), at, size_of::<T>());
		w.0.set_len(start + n);
	}
}

/// A C value as it crosses encoded: Kotlin writes one Rust reads, and Rust writes one it
/// owns, freeing what it holds once copied.
pub trait Wire: Sized {
	fn read(r: &mut Reader<'_>) -> Self;
	fn write(self, w: &mut Writer);
}

macro_rules! scalar {
	($($t:ty),*) => {$(
		impl Wire for $t {
			fn read(r: &mut Reader<'_>) -> Self {
				Self::from_le_bytes(r.take(size_of::<Self>()).try_into().expect("taken"))
			}

			fn write(self, w: &mut Writer) {
				w.extend(&self.to_le_bytes());
			}
		}
	)*};
}

scalar!(u8, u16, u32, u64, i8, i16, i32, i64, f32, f64);

impl<const N: usize> Wire for [u8; N] {
	fn read(r: &mut Reader<'_>) -> Self {
		r.take(N).try_into().expect("taken")
	}

	fn write(self, w: &mut Writer) {
		w.extend(&self);
	}
}

impl Wire for bool {
	fn read(r: &mut Reader<'_>) -> Self {
		r.get::<u8>() != 0
	}

	fn write(self, w: &mut Writer) {
		w.put(u8::from(self));
	}
}

/// What crosses as 64 bits, at the target's width: on a 32-bit target, a value past it
/// has no `usize` or `isize` to be, which Kotlin's `__usize` and `__isize` throw on before
/// it crosses, so this never fails for a value Kotlin passes.
pub fn narrow<T: TryFrom<W>, W>(wide: W) -> T {
	match T::try_from(wide) {
		Ok(v) => v,
		Err(_) => rt::fail("jni", "a value is too wide for this target's usize or isize"),
	}
}

impl Wire for usize {
	fn read(r: &mut Reader<'_>) -> Self {
		narrow(r.get::<u64>())
	}

	fn write(self, w: &mut Writer) {
		w.put(self as u64);
	}
}

impl Wire for isize {
	fn read(r: &mut Reader<'_>) -> Self {
		narrow(r.get::<i64>())
	}

	fn write(self, w: &mut Writer) {
		w.put(self as i64);
	}
}

impl Wire for *const c_void {
	fn read(r: &mut Reader<'_>) -> Self {
		narrow::<usize, _>(r.get::<u64>()) as Self
	}

	fn write(self, w: &mut Writer) {
		w.put(self as usize as u64);
	}
}

impl Wire for *mut c_void {
	fn read(r: &mut Reader<'_>) -> Self {
		narrow::<usize, _>(r.get::<u64>()) as Self
	}

	fn write(self, w: &mut Writer) {
		w.put(self as usize as u64);
	}
}

/// A returned waker, as [`returned`] boxes it.
impl Wire for rt::Waker {
	fn read(r: &mut Reader<'_>) -> Self {
		// SAFETY: `write` boxed it, and Kotlin read it back once.
		*unsafe { Box::from_raw(narrow::<usize, _>(r.get::<u64>()) as *mut rt::Waker) }
	}

	fn write(self, w: &mut Writer) {
		w.put(returned(self));
	}
}

impl Wire for rt::Buf {
	/// A view of the encoded bytes, or after [`LENT`] of those Rust lent Kotlin, in place,
	/// either of which outlives the call.
	fn read(r: &mut Reader<'_>) -> Self {
		match r.get::<i32>() {
			LENT => {
				let owner = r.get::<i64>();
				let (start, len) = (r.get::<i32>(), r.get::<i32>());
				// SAFETY: an owner Kotlin keeps from being freed until the call returns.
				let bytes = unsafe { range(owner, start, len) };
				let view = rt::Buf::view(bytes);
				match r.take {
					false => view,
					// SAFETY: as above.
					true => unsafe {
						rt::Buf {
							owner: owner as usize as _,
							..view
						}
						.share("jni")
					},
				}
			}
			KOTLIN => {
				let at = r.get::<i32>();
				let (start, len) = (r.get::<i32>(), r.get::<i32>());
				r.referred(at, |env, array| region(env, array, start, len))
			}
			DIRECT => {
				let at = r.get::<i32>();
				let (start, len) = (r.get::<i32>(), r.get::<i32>());
				r.referred(at, |env, buffer| direct(env, buffer, start, len))
			}
			TEXT => r.text(),
			len => match usize::try_from(len) {
				Ok(len) => rt::Buf::view(r.take(len)),
				Err(_) => rt::Buf::NONE,
			},
		}
	}

	fn write(self, w: &mut Writer) {
		if self.is_none() {
			w.put(-1i32);
			return;
		}
		// SAFETY: a buffer Rust returned, freed here once copied.
		let bytes = unsafe { self.bytes("jni") };
		let Ok(len) = i32::try_from(bytes.len()) else {
			rt::fail("jni", "a buffer is too long for a byte[]")
		};
		w.put(len);
		w.extend(bytes);
		// SAFETY: as above.
		unsafe { self.free() };
	}
}

/// Bytes Rust returns, or an array of them, each crossing as [`hand`] hands it over.
pub struct Owned<T>(pub T);

/// What precedes a lent buffer's owner where an encoded one's length would.
const LENT: i32 = -2;

/// What precedes the place in a call's objects of Kotlin's `byte[]`, then where its bytes
/// start and how many, where an encoded buffer's length would.
const KOTLIN: i32 = -3;

/// What precedes the place in a call's objects of a direct `ByteBuffer`, then where its bytes
/// start and how many, where an encoded buffer's length would.
const DIRECT: i32 = -5;

/// What marks the next of a call's texts, which its objects hold, where an encoded buffer's
/// length would.
const TEXT: i32 = -4;

impl Wire for Owned<rt::Buf> {
	fn read(_: &mut Reader<'_>) -> Self {
		rt::fail("jni", "Kotlin passes bytes, never their owner")
	}

	// None as -1, bytes it [`lends`] as [`LENT`], their owner, and their length, and others
	// as their length and a copy.
	fn write(self, w: &mut Writer) {
		let buf = self.0;
		if buf.is_none() {
			w.put(-1i32);
			return;
		}
		let len = lent_len(&buf);
		if lends(buf.len) {
			w.put(LENT);
			// SAFETY: a buffer Rust returned or lent, handed over here.
			w.put(unsafe { owner(buf) });
			w.put(len);
		} else {
			w.put(len);
			// SAFETY: a buffer Rust returned or lent, freed here once copied.
			unsafe {
				w.extend(buf.bytes("jni"));
				buf.free();
			}
		}
	}
}

impl<T: Copy + 'static> Wire for Owned<rt::List<T>>
where
	Owned<T>: Wire,
{
	fn read(_: &mut Reader<'_>) -> Self {
		rt::fail("jni", "Kotlin passes bytes, never their owner")
	}

	fn write(self, w: &mut Writer) {
		let list = self.0;
		if list.is_none() {
			w.put(-1i32);
			return;
		}
		let Ok(len) = i32::try_from(list.len) else {
			rt::fail("jni", "an array is too long for a List")
		};
		w.put(len);
		// SAFETY: an array Rust returned, whose elements move into the writer, so it is
		// freed without them.
		unsafe {
			list.items("jni").iter().for_each(|&item| w.put(Owned(item)));
			rt::List { len: 0, ..list }.free("jni", |_| {});
		}
	}
}

impl Wire for rt::U128 {
	fn read(r: &mut Reader<'_>) -> Self {
		Self { lo: r.get(), hi: r.get() }
	}

	fn write(self, w: &mut Writer) {
		w.put(self.lo);
		w.put(self.hi);
	}
}

impl Wire for rt::Duration {
	fn read(r: &mut Reader<'_>) -> Self {
		Self {
			secs: r.get(),
			nanos: r.get(),
		}
	}

	fn write(self, w: &mut Writer) {
		w.put(self.secs);
		w.put(self.nanos);
	}
}

impl Wire for rt::Ipv4Addr {
	fn read(r: &mut Reader<'_>) -> Self {
		Self {
			octets: std::array::from_fn(|_| r.get()),
		}
	}

	fn write(self, w: &mut Writer) {
		self.octets.into_iter().for_each(|b| w.put(b));
	}
}

impl Wire for rt::Ipv6Addr {
	fn read(r: &mut Reader<'_>) -> Self {
		Self {
			octets: std::array::from_fn(|_| r.get()),
		}
	}

	fn write(self, w: &mut Writer) {
		self.octets.into_iter().for_each(|b| w.put(b));
	}
}

/// Whether it is IPv6, then the address of its family.
impl Wire for rt::IpAddr {
	fn read(r: &mut Reader<'_>) -> Self {
		match r.get::<bool>() {
			true => Self::lower(r.get::<rt::Ipv6Addr>().lift().into()),
			false => Self::lower(r.get::<rt::Ipv4Addr>().lift().into()),
		}
	}

	fn write(self, w: &mut Writer) {
		w.put(self.v6);
		// SAFETY: Kotlin receives only what Rust lowered, with the member its `v6` names.
		match unsafe { self.lift() } {
			std::net::IpAddr::V4(ip) => w.put(rt::Ipv4Addr::lower(ip)),
			std::net::IpAddr::V6(ip) => w.put(rt::Ipv6Addr::lower(ip)),
		}
	}
}

impl Wire for rt::SocketAddrV4 {
	fn read(r: &mut Reader<'_>) -> Self {
		Self {
			ip: r.get(),
			port: r.get(),
		}
	}

	fn write(self, w: &mut Writer) {
		w.put(self.ip);
		w.put(self.port);
	}
}

impl Wire for rt::SocketAddrV6 {
	fn read(r: &mut Reader<'_>) -> Self {
		Self {
			ip: r.get(),
			port: r.get(),
			flowinfo: r.get(),
			scope_id: r.get(),
		}
	}

	fn write(self, w: &mut Writer) {
		w.put(self.ip);
		w.put(self.port);
		w.put(self.flowinfo);
		w.put(self.scope_id);
	}
}

/// Whether it is IPv6, then the address of its family.
impl Wire for rt::SocketAddr {
	fn read(r: &mut Reader<'_>) -> Self {
		match r.get::<bool>() {
			true => Self::lower(r.get::<rt::SocketAddrV6>().lift().into()),
			false => Self::lower(r.get::<rt::SocketAddrV4>().lift().into()),
		}
	}

	fn write(self, w: &mut Writer) {
		w.put(self.v6);
		// SAFETY: Kotlin receives only what Rust lowered, with the member its `v6` names.
		match unsafe { self.lift() } {
			std::net::SocketAddr::V4(addr) => w.put(rt::SocketAddrV4::lower(addr)),
			std::net::SocketAddr::V6(addr) => w.put(rt::SocketAddrV6::lower(addr)),
		}
	}
}

impl<T: Wire + Copy + 'static> Wire for rt::List<T> {
	/// A view of the elements, as their length, or -1 for none, then each element, which
	/// the reader keeps.
	fn read(r: &mut Reader<'_>) -> Self {
		let Ok(len) = usize::try_from(r.get::<i32>()) else {
			return Self::NONE;
		};
		// Rust only reads an array's items.
		let take = std::mem::replace(&mut r.take, false);
		let items: Box<[T]> = (0..len).map(|_| r.get()).collect();
		r.take = take;
		let list = Self {
			ptr: items.as_ptr(),
			len,
			owner: std::ptr::null_mut(),
		};
		r.arrays.push(Box::new(items));
		list
	}

	fn write(self, w: &mut Writer) {
		if self.is_none() {
			w.put(-1i32);
			return;
		}
		let Ok(len) = i32::try_from(self.len) else {
			rt::fail("jni", "an array is too long for a List")
		};
		w.put(len);
		// SAFETY: an array Rust returned, whose elements move into the writer, so it is
		// freed without them.
		unsafe {
			self.items("jni").iter().for_each(|&item| w.put(item));
			Self { len: 0, ..self }.free("jni", |_| {});
		}
	}
}

impl<T: Wire> Wire for rt::Range<T> {
	fn read(r: &mut Reader<'_>) -> Self {
		Self {
			start: r.get(),
			end: r.get(),
		}
	}

	fn write(self, w: &mut Writer) {
		w.put(self.start);
		w.put(self.end);
	}
}

impl<T: Wire> Wire for rt::Bound<T> {
	fn read(r: &mut Reader<'_>) -> Self {
		Self {
			kind: r.get(),
			value: r.get(),
		}
	}

	fn write(self, w: &mut Writer) {
		w.put(self.kind);
		w.put(self.value);
	}
}

impl<T: Wire> Wire for rt::Bounds<T> {
	fn read(r: &mut Reader<'_>) -> Self {
		Self {
			start: r.get(),
			end: r.get(),
		}
	}

	fn write(self, w: &mut Writer) {
		w.put(self.start);
		w.put(self.end);
	}
}
