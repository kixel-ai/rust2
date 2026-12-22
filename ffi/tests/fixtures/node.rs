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

/// A `Copy` value, which crosses as opaque words.
#[derive(Clone, Copy)]
pub struct Stamp {
	at: u64,
	id: u64,
}

impl Stamp {
	/// Stamp `id` at `at`.
	pub fn new(at: u64, id: u64) -> Self {
		Self { at, id }
	}
	/// The two fields' sum.
	pub fn sum(self) -> u64 {
		self.at + self.id
	}
}

/// Another `Copy` value of the same layout.
#[derive(Clone, Copy)]
pub struct Mark {
	at: u64,
	id: u64,
}

impl Mark {
	/// Mark `id` at `at`.
	pub fn new(at: u64, id: u64) -> Self {
		Self { at, id }
	}
	/// The two fields' difference.
	pub fn difference(self) -> u64 {
		self.at - self.id
	}
}

/// `n` bytes of `n`.
pub fn bytes(n: u8) -> Vec<u8> {
	vec![n; n.into()]
}

/// The sum of `bytes`.
pub fn sum(bytes: &[u8]) -> u32 {
	bytes.iter().map(|&b| u32::from(b)).sum()
}

/// Two numbers.
pub struct Pair {
	pub a: u32,
	pub b: u32,
}

/// A total only Rust reads.
pub struct Meter {
	total: u32,
}

impl Meter {
	/// Start from `total`.
	pub fn new(total: u32) -> Self {
		Self { total }
	}
	/// Add both numbers, and return the total.
	pub fn add(&mut self, pair: Pair) -> u32 {
		self.total += pair.a + pair.b;
		self.total
	}
}
