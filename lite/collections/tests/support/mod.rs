//! Instrumented keys and values: every comparison, hash, clone, and drop is logged, and a
//! fuse panics at the Nth such event, so a differential test can compare `std`'s and the
//! erased collections' calls and their state after a panic at each point.

#![allow(dead_code, reason = "each test binary uses part of the support module")]

use std::borrow::Borrow;
use std::cell::{Cell, RefCell};
use std::cmp::Ordering;
use std::hash::{Hash, Hasher};
use std::panic::{AssertUnwindSafe, catch_unwind};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Event {
	Cmp(u8, u8),
	Eq(u8, u8),
	QueryCmp(u8, u8),
	QueryEq(u8, u8),
	Hash(u8),
	CloneKey(u8, u32),
	DropKey(u8, u32),
	CloneVal(u32),
	DropVal(u32),
}

thread_local! {
	static LOG: RefCell<Vec<Event>> = const { RefCell::new(Vec::new()) };
	static FUSE: Cell<Option<usize>> = const { Cell::new(None) };
	static FUSE_DROPS: Cell<bool> = const { Cell::new(true) };
	static LIVE: Cell<i64> = const { Cell::new(0) };
	static TAG: Cell<u32> = const { Cell::new(0) };
}

fn event(event: Event) {
	LOG.with(|log| log.borrow_mut().push(event));
	if !FUSE_DROPS.get() && matches!(event, Event::DropKey(..) | Event::DropVal(..)) {
		return;
	}
	match FUSE.get() {
		Some(0) => {
			FUSE.set(None);
			// A second panic while unwinding would abort the test, under either collection.
			if !std::thread::panicking() {
				panic!("fuse");
			}
		}
		Some(n) => FUSE.set(Some(n - 1)),
		None => {}
	}
}

/// Arm the fuse to panic at the `n`th event from now.
pub fn arm(n: Option<usize>) {
	FUSE.set(n);
	FUSE_DROPS.set(true);
}

/// Arm the fuse as `arm` does, counting no drop. A drop's panic can leak a function's
/// computed return value (rust-lang/rust#47949), in `std`'s maps as in these.
pub fn arm_sparing_drops(n: Option<usize>) {
	FUSE.set(n);
	FUSE_DROPS.set(false);
}

/// Take the events logged since the last call.
pub fn take_log() -> Vec<Event> {
	LOG.with(|log| std::mem::take(&mut *log.borrow_mut()))
}

/// How many keys and values are alive: zero once everything made has dropped.
pub fn live() -> i64 {
	LIVE.get()
}

/// Start a sequence afresh: no events logged, and key tags counted from zero.
pub fn reset() {
	take_log();
	TAG.set(0);
}

/// Run `f`, returning its result or its panic's message, which is silenced.
pub fn catch<R>(f: impl FnOnce() -> R) -> Result<R, String> {
	thread_local! {
		static CATCHING: Cell<bool> = const { Cell::new(false) };
	}
	static QUIET: std::sync::Once = std::sync::Once::new();
	QUIET.call_once(|| {
		let report = std::panic::take_hook();
		std::panic::set_hook(Box::new(move |info| {
			if !CATCHING.get() {
				report(info);
			}
		}));
	});
	CATCHING.set(true);
	let out = catch_unwind(AssertUnwindSafe(f));
	CATCHING.set(false);
	out.map_err(|payload| {
		(payload.downcast_ref::<&str>().map(|s| s.to_string()))
			.or_else(|| payload.downcast_ref::<String>().cloned())
			.unwrap_or_default()
	})
}

/// What a key is looked up by: its id alone.
#[repr(transparent)]
#[derive(Debug)]
pub struct Q(pub u8);

impl PartialEq for Q {
	fn eq(&self, other: &Self) -> bool {
		event(Event::QueryEq(self.0, other.0));
		self.0 == other.0
	}
}

impl Eq for Q {}

impl PartialOrd for Q {
	fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
		Some(self.cmp(other))
	}
}

impl Ord for Q {
	fn cmp(&self, other: &Self) -> Ordering {
		event(Event::QueryCmp(self.0, other.0));
		self.0.cmp(&other.0)
	}
}

impl Hash for Q {
	fn hash<H: Hasher>(&self, state: &mut H) {
		event(Event::Hash(self.0));
		state.write_u8(self.0);
	}
}

/// A key: an id that orders and hashes it, and a tag telling equal keys apart.
#[derive(Debug)]
pub struct K {
	pub q: Q,
	pub tag: u32,
}

impl K {
	pub fn new(id: u8) -> Self {
		LIVE.set(LIVE.get() + 1);
		let tag = TAG.get();
		TAG.set(tag + 1);
		Self { q: Q(id), tag }
	}

	pub fn id(&self) -> u8 {
		self.q.0
	}
}

impl Clone for K {
	fn clone(&self) -> Self {
		event(Event::CloneKey(self.id(), self.tag));
		Self::new(self.id())
	}
}

impl Drop for K {
	fn drop(&mut self) {
		LIVE.set(LIVE.get() - 1);
		event(Event::DropKey(self.id(), self.tag));
	}
}

impl PartialEq for K {
	fn eq(&self, other: &Self) -> bool {
		event(Event::Eq(self.id(), other.id()));
		self.id() == other.id()
	}
}

impl Eq for K {}

impl PartialOrd for K {
	fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
		Some(self.cmp(other))
	}
}

impl Ord for K {
	fn cmp(&self, other: &Self) -> Ordering {
		event(Event::Cmp(self.id(), other.id()));
		self.id().cmp(&other.id())
	}
}

impl Hash for K {
	fn hash<H: Hasher>(&self, state: &mut H) {
		self.q.hash(state);
	}
}

impl Borrow<Q> for K {
	fn borrow(&self) -> &Q {
		&self.q
	}
}

/// A value, numbered by what made it.
#[derive(Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct V(pub u32);

impl V {
	pub fn new(n: u32) -> Self {
		LIVE.set(LIVE.get() + 1);
		Self(n)
	}
}

impl Default for V {
	fn default() -> Self {
		Self::new(0)
	}
}

impl Clone for V {
	fn clone(&self) -> Self {
		event(Event::CloneVal(self.0));
		Self::new(self.0)
	}
}

impl Drop for V {
	fn drop(&mut self) {
		LIVE.set(LIVE.get() - 1);
		event(Event::DropVal(self.0));
	}
}

/// A small deterministic generator, so each seed replays the same operations.
pub struct Rng(u64);

impl Rng {
	pub fn new(seed: u64) -> Self {
		Self(seed.wrapping_mul(0x9e37_79b9_7f4a_7c15) | 1)
	}

	pub fn below(&mut self, n: u64) -> u64 {
		self.0 ^= self.0 << 13;
		self.0 ^= self.0 >> 7;
		self.0 ^= self.0 << 17;
		self.0 % n
	}

	/// A key id from a small range, so operations collide.
	pub fn id(&mut self) -> u8 {
		self.below(24) as u8
	}
}

/// How many random sequences and steps a differential test runs: fewer under Miri.
pub const SEEDS: u64 = if cfg!(miri) { 3 } else { 200 };
pub const STEPS: usize = if cfg!(miri) { 40 } else { 120 };
