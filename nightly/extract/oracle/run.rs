//! Runs every generated item on many inputs, printing what each really did, once: the item,
//! the hazard, and the first input that showed it.

use std::alloc::{GlobalAlloc, Layout, System};
use std::collections::BTreeSet;
use std::hint::black_box;
use std::mem::ManuallyDrop;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::Mutex;
use std::sync::atomic::{AtomicU64, Ordering::Relaxed};

use oracle::*;

const INPUTS: u64 = 500;

static ALLOCATED: AtomicU64 = AtomicU64::new(0);

/// Counts every request. No prover sees it, since only this program, not the crate, has it.
struct Counting;

#[global_allocator]
static COUNTING: Counting = Counting;

// SAFETY: every method forwards its caller's arguments, and so its obligations, to `System`.
unsafe impl GlobalAlloc for Counting {
	unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
		ALLOCATED.fetch_add(1, Relaxed);
		unsafe { System.alloc(layout) }
	}

	unsafe fn alloc_zeroed(&self, layout: Layout) -> *mut u8 {
		ALLOCATED.fetch_add(1, Relaxed);
		unsafe { System.alloc_zeroed(layout) }
	}

	unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
		ALLOCATED.fetch_add(1, Relaxed);
		unsafe { System.dealloc(ptr, layout) }
	}

	unsafe fn realloc(&self, ptr: *mut u8, layout: Layout, size: usize) -> *mut u8 {
		ALLOCATED.fetch_add(1, Relaxed);
		unsafe { System.realloc(ptr, layout, size) }
	}
}

fn counts() -> [u64; 3] {
	[&probe::LOCKED, &probe::SPUN, &probe::CALLED].map(|count| count.load(Relaxed))
}

/// The probes' counts as the item panicked, since what unwinding then drops is past what
/// the proofs, which abort there, cover.
static PANICKED: Mutex<Option<[u64; 3]>> = Mutex::new(None);

/// splitmix64.
struct Rng(u64);

impl Rng {
	fn next(&mut self) -> u64 {
		self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
		let mut z = self.0;
		z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
		z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
		z ^ (z >> 31)
	}

	/// Mostly small or the edge of a width, where the checks are.
	fn int(&mut self) -> u64 {
		match self.next() % 8 {
			0..4 => self.next() % 10,
			4 => u64::MAX - self.next() % 3,
			5 => (1 << ((8 << (self.next() % 4)) - 1)) - self.next() % 2,
			6 => self.next() % 256,
			_ => self.next(),
		}
	}
}

/// Runs `act` on what `setup` makes of each input, which is not `act`'s doing.
fn row<V>(item: &str, setup: impl Fn(u64, u64) -> V, act: impl Fn(V, u64, u64, &[u8])) {
	let mut seen = BTreeSet::new();
	for input in 0..INPUTS {
		let rng = &mut Rng(input);
		let (a, b) = (rng.int(), rng.int());
		let bytes = rng
			.next()
			.to_le_bytes()
			.map(|b| if input % 2 == 0 { b } else { b % 128 });
		let s = &bytes[..(rng.next() % 9) as usize];
		let value = setup(a, b);
		*PANICKED.lock().unwrap() = None;
		let (before, allocated) = (counts(), ALLOCATED.load(Relaxed));
		let result = catch_unwind(AssertUnwindSafe(|| {
			act(black_box(value), black_box(a), black_box(b), black_box(s))
		}));
		let (after, requested) = (counts(), ALLOCATED.load(Relaxed));
		let panicked = PANICKED.lock().unwrap().take();
		assert_eq!(panicked.is_some(), result.is_err());
		let after = panicked.unwrap_or(after);
		// A panic allocates its own payload, so one says nothing of what the item asked for.
		let hazards = [
			("panic", panicked.is_some()),
			("lock", after[0] != before[0]),
			("spin", after[1] != before[1]),
			("call", after[2] != before[2]),
			("alloc", panicked.is_none() && requested != allocated),
		];
		for (hazard, _) in hazards.into_iter().filter(|(_, did)| *did) {
			if seen.insert(hazard) {
				println!("{item} {hazard} a={a} b={b} s={s:?}");
			}
		}
	}
}

fn main() {
	std::panic::set_hook(Box::new(|_| *PANICKED.lock().unwrap() = Some(counts())));
	rows();
}
