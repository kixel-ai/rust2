//! A buffer crossing between two libraries in one process, as two rust2 exports' do, through
//! its owner's vtable: the runtime, `runtime/std/lib.rs`, takes a buffer another library made
//! without a copy, and frees it once, through that library's `free`, when the last `Bytes`
//! sharing it drops. The other library here is a stand-in that counts its frees.

#[path = "../runtime/std/lib.rs"]
#[allow(dead_code, unused_imports, reason = "the test drives the buffers alone")]
#[allow(
	clippy::all,
	unexpected_cfgs,
	reason = "the runtime is linted, and its features declared, as the glue's crate"
)]
mod rt;

use std::ffi::c_void;
use std::sync::atomic::{AtomicUsize, Ordering};

/// Another library's owner: its vtable first, as every owner's, then what it owns, which a
/// second owner shares, as the vtable's `share` requires.
#[repr(C)]
struct Other {
	vtable: &'static rt::Vtable,
	bytes: std::sync::Arc<[u8]>,
}

static FREES: AtomicUsize = AtomicUsize::new(0);
static SHARES: AtomicUsize = AtomicUsize::new(0);

unsafe extern "C" fn other_free(owner: *mut c_void) {
	FREES.fetch_add(1, Ordering::SeqCst);
	drop(unsafe { Box::from_raw(owner.cast::<Other>()) });
}

unsafe extern "C" fn other_share(owner: *mut c_void) -> *mut c_void {
	SHARES.fetch_add(1, Ordering::SeqCst);
	let bytes = unsafe { &*owner.cast::<Other>() }.bytes.clone();
	Box::into_raw(Box::new(Other { vtable: &OTHER, bytes })).cast()
}

unsafe extern "C" fn other_view(owner: *mut c_void) -> rt::Buf {
	let bytes = &unsafe { &*owner.cast::<Other>() }.bytes;
	rt::Buf {
		ptr: bytes.as_ptr(),
		len: bytes.len(),
		owner,
	}
}

static OTHER: rt::Vtable = rt::Vtable {
	abi: rt::ABI,
	free: other_free,
	share: other_share,
	view: other_view,
};

/// A buffer the other library returns.
fn other(bytes: &[u8]) -> rt::Buf {
	let owner: *mut Other = Box::into_raw(Box::new(Other {
		vtable: &OTHER,
		bytes: bytes.into(),
	}));
	unsafe { other_view(owner.cast()) }
}

/// The tests share the counters, so each takes its turn.
fn serial() -> std::sync::MutexGuard<'static, ()> {
	static LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());
	let guard = LOCK.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
	FREES.store(0, Ordering::SeqCst);
	SHARES.store(0, Ordering::SeqCst);
	guard
}

#[test]
fn takes_another_librarys_buffer_without_a_copy_and_frees_it_through_its_owner() {
	let _serial = serial();
	let buf = other(b"crossing");
	let bytes = unsafe { buf.bytes_in("test", true) };
	assert_eq!(bytes.as_ptr(), buf.ptr, "taken in place");
	assert_eq!(&bytes[..], b"crossing");
	// Handed back out, as a function returning what it took does, still in place.
	let returned = rt::Buf::owned(bytes.clone());
	assert_eq!(returned.ptr, buf.ptr);
	assert_ne!(returned.owner, buf.owner, "returned through this library's own owner");
	drop(bytes);
	assert_eq!(FREES.load(Ordering::SeqCst), 0, "the returned buffer still shares it");
	unsafe { returned.free() };
	assert_eq!(FREES.load(Ordering::SeqCst), 1);
}

#[test]
fn a_slice_of_another_librarys_buffer_keeps_its_range() {
	let _serial = serial();
	let whole = other(b"0123456789");
	let slice = rt::Buf {
		ptr: unsafe { whole.ptr.add(2) },
		len: 5,
		..whole
	};
	let bytes = unsafe { slice.bytes_in("test", true) };
	assert_eq!(&bytes[..], b"23456");
	assert_eq!(bytes.as_ptr(), slice.ptr);
	drop(bytes);
	assert_eq!(FREES.load(Ordering::SeqCst), 1);
}

#[test]
fn shares_frees_and_reads_another_librarys_buffer_through_its_vtable() {
	let _serial = serial();
	let buf = other(b"kept");
	let shared = unsafe { buf.share("test") };
	assert_eq!(SHARES.load(Ordering::SeqCst), 1);
	assert_ne!(shared.owner, buf.owner);
	// The second owner holds the same bytes, which the shared buffer points into.
	let read = unsafe { rt::Buf::of_owner(shared.owner) };
	assert_eq!((shared.ptr, shared.len), (read.ptr, read.len));
	let kept = unsafe { buf.shared("test") };
	assert_eq!(&kept[..], b"kept");
	// Freed first, the original leaves the shared buffer readable.
	unsafe { buf.free() };
	assert_eq!(unsafe { shared.bytes("test") }, b"kept");
	unsafe { shared.free() };
	assert_eq!(FREES.load(Ordering::SeqCst), 2);
	drop(kept);
	assert_eq!(FREES.load(Ordering::SeqCst), 3, "the second owner `shared` made, too");
}

#[test]
fn a_copied_buffer_frees_another_librarys_at_once() {
	let _serial = serial();
	let buf = other(b"copied");
	let vec = unsafe { buf.vec_in("test", true) };
	assert_eq!(vec, b"copied");
	assert_eq!(FREES.load(Ordering::SeqCst), 1);
}

#[test]
fn its_own_buffers_never_reach_another_librarys_vtable() {
	let _serial = serial();
	let own = rt::Buf::owned(bytes::Bytes::from_static(b"own"));
	let shared = unsafe { own.share("test") };
	let taken = unsafe { own.bytes_in("test", true) };
	assert_eq!(&taken[..], b"own");
	unsafe { shared.free() };
	assert_eq!((FREES.load(Ordering::SeqCst), SHARES.load(Ordering::SeqCst)), (0, 0));
}
