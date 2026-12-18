//! A buffer crossing between two libraries in one process, as two rust2 exports' do, through
//! its owner's vtable: the runtime, `std/lib.rs`, takes a buffer another library made
//! without a copy, and frees it once, through that library's `free`, when the last `Bytes`
//! sharing it drops. The other library here is a stand-in that counts its frees.

#[path = "../std/lib.rs"]
#[allow(
	clippy::all,
	unexpected_cfgs,
	reason = "the runtime is linted, and its features declared, as the glue's crate"
)]
pub mod rt;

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

/// A ready value held by the producer until the poll that writes it into Rust's slot.
struct Producer {
	buf: Option<rt::Buf>,
	pending: bool,
}

impl Drop for Producer {
	fn drop(&mut self) {
		if let Some(buf) = self.buf.take() {
			// SAFETY: a cancelled producer still owns its undelivered buffer.
			unsafe { buf.free() };
		}
	}
}

unsafe extern "C" fn produce(data: *mut c_void, waker: rt::Waker, out: *mut rt::Buf) -> bool {
	// SAFETY: a poll has exclusive access until it returns.
	let state = unsafe { &mut *data.cast::<Producer>() };
	let pending = std::mem::take(&mut state.pending);
	if pending {
		// SAFETY: this poll owns the waker until the release below.
		unsafe { waker.wake() };
	} else {
		// SAFETY: Rust supplies a writable result slot. Only this poll transfers the buffer.
		unsafe { out.write(state.buf.take().unwrap()) };
	}
	// SAFETY: the waker was given to this poll once.
	unsafe { waker.release() };
	!pending
}

unsafe extern "C" fn free_producer(data: *mut c_void) {
	// SAFETY: the future owns this box through its last poll.
	drop(unsafe { Box::from_raw(data.cast::<Producer>()) });
}

#[test]
fn foreign_poll_transfers_the_result_once_or_frees_it_on_cancel() {
	use std::task::{Context, Poll, Waker};

	let _serial = serial();
	let make = || {
		let state = Box::new(Producer {
			buf: Some(other(b"from another library")),
			pending: true,
		});
		let future = rt::ForeignOutput {
			poll: Some(produce as unsafe extern "C" fn(*mut c_void, rt::Waker, *mut rt::Buf) -> bool),
			free: Some(free_producer),
			data: Box::into_raw(state).cast(),
		};
		// SAFETY: produce writes exactly one owned buffer on readiness.
		unsafe { future.lift("test", |buf| buf.bytes_in("test", true)) }
	};
	let mut cx = Context::from_waker(Waker::noop());
	drop(make());
	assert_eq!(FREES.load(Ordering::SeqCst), 1);
	let mut cancelled = make();
	assert!(cancelled.as_mut().poll(&mut cx).is_pending());
	drop(cancelled);
	assert_eq!(FREES.load(Ordering::SeqCst), 2);
	let mut ready = make();
	assert!(ready.as_mut().poll(&mut cx).is_pending());
	let Poll::Ready(bytes) = ready.as_mut().poll(&mut cx) else {
		panic!("the second poll transfers the result");
	};
	drop(ready);
	assert_eq!(FREES.load(Ordering::SeqCst), 2);
	assert_eq!(&bytes[..], b"from another library");
	drop(bytes);
	assert_eq!(FREES.load(Ordering::SeqCst), 3);
}

#[test]
fn opaque_output_keeps_its_identity_and_transfers_its_release_hook() {
	let _serial = serial();
	let ptr = other(b"opaque").owner;
	// SAFETY: `other_free` frees this allocation once, and only the payload owns it.
	let payload = unsafe { rt::Kept::new(ptr, Some(other_free)) };
	let (data, free) = payload.into_parts();
	assert_eq!(data, ptr);
	assert_eq!(FREES.load(Ordering::SeqCst), 0);
	// SAFETY: the returned pointer and hook still own the allocation together.
	unsafe { free.unwrap()(data) };
	assert_eq!(FREES.load(Ordering::SeqCst), 1);

	// SAFETY: as above.
	drop(unsafe { rt::Kept::new(other(b"discarded").owner, Some(other_free)) });
	assert_eq!(FREES.load(Ordering::SeqCst), 2);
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
fn reading_an_owned_slice_shares_only_its_range() {
	let _serial = serial();
	for whole in [
		rt::Buf::owned(bytes::Bytes::from_static(b"0123456789")),
		other(b"0123456789"),
	] {
		let slice = rt::Buf {
			ptr: whole.ptr.wrapping_add(2),
			len: 5,
			..whole
		};
		// SAFETY: the owner lives through the read and its first five bytes after offset two are readable.
		let bytes = unsafe { slice.bytes_in("test", false) };
		assert_eq!(bytes.as_ptr(), slice.ptr);
		// SAFETY: the read left the original owner ours.
		unsafe { whole.free() };
		assert_eq!(&bytes[..], b"23456");
	}
	assert_eq!(SHARES.load(Ordering::SeqCst), 1);
	assert_eq!(FREES.load(Ordering::SeqCst), 2);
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

#[test]
fn copied_strings_keep_the_allocation_until_free() {
	for (text, capacity) in [("", 0), ("", 33), ("水", 3), ("a\0水", 71)] {
		let mut string = String::with_capacity(capacity);
		string.push_str(text);
		let ptr = string.as_ptr();
		let buf = rt::Buf::copied_string(string);
		assert!(!buf.is_none());
		if capacity != 0 {
			assert_eq!(buf.ptr, ptr);
		}
		// SAFETY: the original, unmodified return, read before its one free.
		unsafe {
			assert_eq!(buf.bytes("test"), text.as_bytes());
			buf.free();
		}
	}
	assert!(rt::Buf::NONE.is_none());
	// SAFETY: neither absence nor a checked input view owns an allocation.
	unsafe {
		rt::Buf::NONE.free();
		rt::Buf::text("貸").free();
	}
}
