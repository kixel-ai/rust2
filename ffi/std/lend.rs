//! Lender nodes: the borrow state of every value a borrow may name, in memory that never
//! returns to the allocator. A borrow names its lender's node and the node's state when it
//! lent, an epoch beside a bit for a mutable loan, and each use checks the state, holds the
//! node's lock, and checks the state again. A node's address stays a node's for the life of
//! the process, so a borrow outliving its lender reads only a node, whose epoch moved on as
//! the lender went: [`Node::free`] bumps it before the node is reused, and a reused node's
//! state never repeats one an earlier lender lent at, so the use fails before it locks.
//!
//! A use racing the free may still hold the node once another value took it. Within one
//! mode of lock, a `Sync` value's count or a value held on one thread, it only refuses the
//! next value meanwhile, as `ffi/tests/lend.rs` models; across modes it would corrupt the
//! next value's lock. So a node goes free only where no use races it: a handle's at its
//! last free, which no use of it may race.
//!
//! A use through a value's `&mut` loan holds its lock shared, as a direct shared use does, so
//! the lock cannot tell them apart. It also enters the loan, counted in the state beside the
//! epoch, and a direct use ends the loan only while none is in progress, else it fails with
//! [`Status::Exclusive`], as Rust refuses to use a value while it is mutably lent.
//!
//! The runtime compiles this beside `lib.rs`, and `ffi/tests/lend.rs` under loom, each with
//! its own `atomic`, `Arc`, `Thread`, `StaticMutex`, and `thread_local!`.

use std::cell::UnsafeCell;
use std::ffi::c_char;

use super::atomic::Ordering::{AcqRel, Acquire, Relaxed, Release};
use super::atomic::{AtomicPtr, AtomicU64};
use super::borrow::{Borrow, TAKEN};
use super::{Arc, StaticMutex, Status, Thread, exiting};

/// The bit of a node's state set while it is lent mutably, which a direct use of it ends, as
/// using a lender ends its `&mut` loan under Rust's non-lexical lifetimes.
pub(crate) const LENT_MUT: u64 = 1;
/// Set while a `RefMut`'s use holds its derived node alone (`refs.rs`).
pub(crate) const EXCL: u64 = 2;
/// Set while a use of a referent that is not `Sync` holds a `RefMut`'s derived node, which keeps
/// such uses on its thread until the last of them leaves (`refs.rs`).
pub(crate) const ONE: u64 = 4;
/// One use in progress through a borrow lent from the node: through its `&mut` loan, for a
/// value's own node, which a direct use waits out before it ends the loan.
pub(crate) const USER: u64 = 8;
/// The bits counting uses in progress, up to 1023 at once.
pub(crate) const USERS: u64 = 0x3FF * USER;
/// The bits of a state saying who holds the node now, which a borrow lent from it never names.
pub(crate) const HELD: u64 = EXCL | ONE | USERS;
/// On a value's own node (never held exclusively through this word), a shared
/// loan names this epoch. Like EXCL, this is invisible to borrowers.
const PUBLISHED: u64 = EXCL;
/// One epoch, in a node's state, where the epoch sits above the rest: 51 bits, which no
/// process bumps one node through.
pub(crate) const EPOCH: u64 = USERS + USER;

/// What a borrow lent at `state` names of it: its epoch and loan, not who holds it.
#[inline(always)]
pub(crate) const fn lent(state: u64) -> u64 {
	state & !HELD
}

/// The tag of a lender's address naming a derived node (`refs.rs`), not a value's own.
pub(crate) const DERIVED: usize = 1;
/// The tag of a value's own node whose value is not `Sync`, so a use holds it on one thread,
/// or pins it for a `Sync` referent or a `RefMut`'s own use.
pub(crate) const LOCAL: usize = 2;
/// The bits of a lender's address its tags take: every node is 8-aligned.
pub(crate) const TAGS: usize = 7;

/// A lender and its state when it lent, which a borrow lent from it names: the borrow stands
/// while the state does. The lender is a value's own node or a derived one, its address
/// tagged as [`DERIVED`] and [`LOCAL`] say; either begins with its state.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Lend {
	pub(crate) at: *const (),
	pub(crate) state: u64,
}

impl Lend {
	/// What a `'static` borrow names: no node, which nothing ends.
	pub(crate) const STATIC: Self = Self {
		at: std::ptr::without_provenance(DERIVED),
		state: 0,
	};

	/// A borrow of the value whose node is `node`, now: held on one thread if `local`.
	#[inline(always)]
	pub fn owned(node: &'static Node, local: bool) -> Self {
		Self {
			at: std::ptr::from_ref(node)
				.cast::<()>()
				.map_addr(|at| at | if local { LOCAL } else { 0 }),
			state: node.publish(local),
		}
	}

	/// The value's own node it names, and whether that value is held on one thread: none for
	/// a derived node.
	#[inline(always)]
	pub fn node(self) -> Option<(&'static Node, bool)> {
		// SAFETY: an untagged address is a node's, whose memory stays a node's.
		(self.at.addr() & DERIVED == 0).then(|| {
			(
				unsafe { &*self.at.map_addr(|at| at & !TAGS).cast::<Node>() },
				self.at.addr() & LOCAL != 0,
			)
		})
	}

	/// Whether the lender is still as it was when it lent.
	#[inline(always)]
	pub fn stands(self) -> bool {
		let at = self.at.map_addr(|at| at & !TAGS);
		// SAFETY: every node, a value's or a derived one, begins with its state, in memory
		// that stays a node's.
		at.is_null() || lent(unsafe { &*at.cast::<AtomicU64>() }.load(Acquire)) == self.state
	}
}

/// The borrow state of one value, an owned handle's or a lent one's.
#[repr(C)]
pub struct Node {
	/// The epoch, shifted above [`LENT_MUT`] and the count of [`USERS`]. A published
	/// epoch ends on mutation, move, drop, handle release or node recycling.
	/// First, as a derived node's is, so a [`Lend`] reads either alike.
	state: AtomicU64,
	/// The value's lock.
	pub borrow: Borrow,
	/// For a value that is not `Sync`, its thread's count of local borrows: touched only by
	/// the thread the lock names.
	pub depth: UnsafeCell<usize>,
	/// The C function whose call, future, or returned value holds the value exclusively, or
	/// borrows it shared for a future, as a refused check reports: the last to take it that
	/// still holds it, or null if none is known.
	pub holder: AtomicPtr<c_char>,
	/// What its maker set as it took the node, which holds while the node is live: written
	/// only while the lock is [`TAKEN`], which no use passes, and published by the store that
	/// gives the lock out.
	live: UnsafeCell<Live>,
}

// SAFETY: `depth` is touched only by the thread the lock names, and `live` only while the lock
// is taken, or read by a use that holds it.
unsafe impl Sync for Node {}

/// What a value's maker sets of its node.
#[derive(Default)]
pub struct Live {
	/// For a value that is not `Send`, the thread it stays on, which alone borrows, moves, or
	/// drops it.
	pub owner: Option<Arc<Thread>>,
	/// For a handle lent from another value, that value's node, whose tag says whether a use
	/// holds it on one thread, as a value that is not `Sync` is held.
	pub lender: Option<Lend>,
}

/// How many nodes a thread takes from or gives back to the shared pool at once.
const BATCH: usize = super::NODES;
/// How many nodes a thread keeps for its next values before it gives a batch back.
const CACHE: usize = 2 * BATCH;

/// The nodes no value holds, past those threads keep.
static FREE: StaticMutex<Vec<&'static Node>> = StaticMutex::new(Vec::new());

thread_local!(
	/// The nodes this thread keeps for its next values, given back as it exits.
	static KEPT: Kept = const { Kept(std::cell::RefCell::new(Vec::new())) }
);

struct Kept(std::cell::RefCell<Vec<&'static Node>>);

impl Drop for Kept {
	fn drop(&mut self) {
		// A process exiting may have ended a thread holding the pool's lock: the nodes go
		// with the process.
		if exiting() {
			return;
		}
		let kept = std::mem::take(self.0.get_mut());
		pool().extend(kept);
	}
}

/// Hold the shared pool's lock for good, as a thread ended holding it would: for a test of
/// what then still runs.
#[cfg(test)]
pub fn jam() {
	std::mem::forget(pool());
}

/// How many nodes the shared pool holds, past those threads keep.
#[cfg(test)]
pub fn pooled() -> usize {
	pool().len()
}

/// The shared pool, whose lock no code holding it can poison.
fn pool() -> impl std::ops::DerefMut<Target = Vec<&'static Node>> {
	FREE.lock().unwrap_or_else(std::sync::PoisonError::into_inner)
}

impl Node {
	fn new() -> Self {
		Self {
			state: AtomicU64::new(0),
			borrow: Borrow::new(TAKEN),
			depth: UnsafeCell::new(0),
			holder: AtomicPtr::new(std::ptr::null_mut()),
			live: UnsafeCell::new(Live::default()),
		}
	}

	/// A free node for a new value, whose lock starts at `lock` with `depth` local borrows:
	/// the node's state is one no borrow names.
	pub fn make(lock: usize, depth: usize, live: Live) -> &'static Self {
		let node = Self::pooled();
		// SAFETY: a free node's lock is taken, so no use reads these, and this thread alone
		// holds the node until the store below publishes it.
		unsafe {
			*node.live.get() = live;
			*node.depth.get() = depth;
		}
		node.holder.store(std::ptr::null_mut(), Relaxed);
		node.borrow.pinnable.store(false, Relaxed);
		node.borrow.set(lock);
		node
	}

	/// A node no value holds: one this thread kept, or a batch from the pool, or new ones.
	fn pooled() -> &'static Self {
		let kept = KEPT.try_with(|kept| {
			let mut kept = kept.0.borrow_mut();
			if kept.is_empty() {
				let mut free = pool();
				let from = free.len().saturating_sub(BATCH);
				kept.extend(free.drain(from..));
			}
			if kept.is_empty() {
				// Nodes are never freed, so their memory stays a node's.
				let chunk: &'static [Node] = Box::leak((0..BATCH).map(|_| Self::new()).collect());
				kept.extend(chunk);
			}
			kept.pop()
		});
		match kept {
			Ok(Some(node)) => node,
			// Past this thread's teardown, one from the pool, or a new one.
			_ => pool().pop().unwrap_or_else(|| Box::leak(Box::new(Self::new()))),
		}
	}

	/// Give the node back once its value is gone: its epoch moves on, so every borrow naming
	/// it fails, and its owner, if any, goes back to the caller.
	///
	/// # Safety
	/// The caller took the lock, [`TAKEN`], as the value's last holder, and no value holds the
	/// node from here on.
	pub unsafe fn free(&'static self) -> Option<Arc<Thread>> {
		debug_assert_eq!(self.borrow.state.load(Relaxed), TAKEN);
		self.bump();
		// SAFETY: the lock is taken, so no use reads it, and no value holds the node.
		let live = std::mem::take(unsafe { &mut *self.live.get() });
		let kept = KEPT.try_with(|kept| {
			let mut kept = kept.0.borrow_mut();
			kept.push(self);
			if kept.len() > CACHE {
				let from = kept.len() - BATCH;
				pool().extend(kept.drain(from..));
			}
		});
		// Past this thread's teardown: to the pool, unless the process is exiting, as
		// `Kept`'s drop says, when it goes with the process.
		if kept.is_err() && !exiting() {
			pool().push(self);
		}
		live.owner
	}

	/// What its maker set, while a value holds it.
	///
	/// # Safety
	/// The caller holds the lock, or the value it belongs to, which keeps the node live.
	#[inline(always)]
	pub unsafe fn live(&self) -> &Live {
		// SAFETY: the caller's contract: `live` changes only while the lock is taken, and
		// then by no value's holder.
		unsafe { &*self.live.get() }
	}

	/// The state a borrow lent now names: the epoch, above [`LENT_MUT`].
	#[inline(always)]
	pub fn state(&self) -> u64 {
		lent(self.state.load(Acquire))
	}

	/// Only a local lender can be pinned. Publish that fact under its lock, before
	/// the loan escapes. Even a handle release with a future still holding the
	/// value must not clear it: it lasts until the node is recycled.
	fn publish(&self, local: bool) -> u64 {
		if local {
			self.borrow.pinnable.store(true, Relaxed);
		}
		let now = self.state.load(Acquire);
		if now & (PUBLISHED | LENT_MUT) != 0 {
			return lent(now);
		}
		lent(self.state.fetch_or(PUBLISHED, AcqRel))
	}

	/// End the current epoch only if a borrow could still name it.
	#[inline]
	pub fn bump(&self) {
		if self.state.load(Acquire) & (PUBLISHED | LENT_MUT) != 0 {
			advance(&self.state, false, PUBLISHED);
		}
	}

	/// Move to the next epoch lent mutably, as a call lending the value as `&mut` does: the
	/// state a borrow of that loan names.
	#[inline]
	pub fn lend_mut(&self) -> u64 {
		advance(&self.state, true, PUBLISHED)
	}

	/// Whether the value is lent mutably now, which [`Self::touch`] would end.
	#[inline(always)]
	pub fn loaned(&self) -> bool {
		self.state.load(Acquire) & LENT_MUT != 0
	}

	/// End the value's mutable loan, if any, as a direct use of it does, which holds its lock:
	/// the state a borrow lent by that use names, or [`Status::Exclusive`] while a use through
	/// the loan runs.
	#[inline(always)]
	pub fn touch(&self) -> Result<u64, Status> {
		touch(&self.state)
	}

	/// Enter a use through the value's `&mut` loan at `lent`, holding the value's lock shared:
	/// until [`Self::leave`], no direct use ends the loan.
	pub fn enter(&self, lent: u64) -> Result<(), Status> {
		let mut now = self.state.load(Acquire);
		loop {
			if self::lent(now) != lent {
				return Err(Status::Outlived);
			}
			if now & USERS == USERS {
				return Err(Status::Borrowed);
			}
			match self.state.compare_exchange_weak(now, now + USER, Acquire, Acquire) {
				Ok(_) => return Ok(()),
				Err(was) => now = was,
			}
		}
	}

	/// End a use [`Self::enter`] began.
	pub fn leave(&self) {
		self.state.fetch_sub(USER, Release);
	}
}

/// Publish a derived mutable loan without clearing its exclusive hold.
pub fn lend_derived(state: &AtomicU64) -> u64 {
	advance(state, true, 0)
}

#[inline(never)]
fn advance(state: &AtomicU64, lent_mut: bool, clear: u64) -> u64 {
	let mut now = state.load(Relaxed);
	loop {
		// Handle release and a future finishing a write can both pass the
		// fast check. Only the first to retire their publication advances it.
		if !lent_mut && now & (PUBLISHED | LENT_MUT) == 0 {
			return lent(now);
		}
		let next = ((now & !(LENT_MUT | clear)) + EPOCH) | if lent_mut { LENT_MUT } else { 0 };
		match state.compare_exchange_weak(now, next, Release, Relaxed) {
			Ok(_) => return lent(next),
			Err(was) => now = was,
		}
	}
}

/// End `state`'s mutable loan, if any, by moving it to its next epoch, unless a use through
/// the loan is in progress: what a borrow lent after names. Direct uses may race, so the first
/// to see the loan ends it, and the rest read what it left.
#[inline(always)]
pub fn touch(state: &AtomicU64) -> Result<u64, Status> {
	let mut now = state.load(Acquire);
	while now & LENT_MUT != 0 {
		if now & USERS != 0 {
			return Err(Status::Exclusive);
		}
		let next = (now & !LENT_MUT) + EPOCH;
		match state.compare_exchange_weak(now, next, AcqRel, Acquire) {
			Ok(_) => return Ok(lent(next)),
			Err(was) => now = was,
		}
	}
	Ok(lent(now))
}
