//! A dependency's global allocator, whose methods every allocation runs.

use std::alloc::{GlobalAlloc, Layout, System};

struct Counted;

// SAFETY: every method forwards to the system's allocator.
unsafe impl GlobalAlloc for Counted {
	unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
		#[cfg(feature = "panics")]
		assert!(layout.size() < 1 << 20, "too large");
		#[cfg(feature = "clock")]
		let _ = std::time::Instant::now();
		// SAFETY: the caller's contract is the same.
		unsafe { System.alloc(layout) }
	}

	unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
		// SAFETY: as above.
		unsafe { System.dealloc(ptr, layout) }
	}
}

#[global_allocator]
static ALLOCATOR: Counted = Counted;
