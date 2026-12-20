use std::alloc::{GlobalAlloc, Layout, System};
use std::sync::Mutex;
use std::sync::atomic::{AtomicUsize, Ordering};

#[global_allocator]
static ALLOC: Count = Count;
static LIVE: AtomicUsize = AtomicUsize::new(0);
struct Count;

// SAFETY: all allocations and frees use System with the original layout.
unsafe impl GlobalAlloc for Count {
	unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
		// SAFETY: the caller supplies a valid layout.
		let ptr = unsafe { System.alloc(layout) };
		if !ptr.is_null() {
			LIVE.fetch_add(1, Ordering::Relaxed);
		}
		ptr
	}
	unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
		LIVE.fetch_sub(1, Ordering::Relaxed);
		// SAFETY: the caller returns the original allocation and layout.
		unsafe { System.dealloc(ptr, layout) }
	}
}

/// Live Rust allocations, excluding the host's JavaScript heap.
pub fn live() -> usize {
	LIVE.load(Ordering::Relaxed)
}

/// Forward the payload once the number has been checked.
pub async fn forward<F: IntoFuture>(n: u32, future: F) -> F::Output {
	let _ = n;
	future.await
}

/// Write back a buffer and return its new length directly.
pub fn encode(output: &mut Vec<u8>) -> usize {
	output.push(7);
	output.len()
}

static HOOK: Mutex<Option<Box<dyn Fn() + Send>>> = Mutex::new(None);

/// Run a callback inside the next clone.
pub fn hook(f: impl Fn() + Send + 'static) {
	*HOOK.lock().unwrap() = Some(Box::new(f));
}

/// A value whose clone can reenter the binding.
pub struct Probe {
	pub value: u32,
}

impl Clone for Probe {
	fn clone(&self) -> Self {
		let hook = HOOK.lock().unwrap().take();
		if let Some(f) = hook {
			f();
		}
		Self { value: self.value }
	}
}

/// Read through the same borrow after attempting disposal.
pub fn read(probe: &Probe) -> u32 {
	probe.value
}
