//! Borrows C holds between calls, `&T` and `&mut T`, each one C value, [`Ref`], which every
//! use checks against what lent it. A borrow names its lenders, each a node and its state when
//! it lent ([`Lend`]): a value's own node, or a derived one of this module, which a borrow of
//! several lenders, a `&mut T` (`RefMut`), or a `&T` of a value that is not `Sync` takes. A
//! use walks the derived nodes up to the values' own, its roots, holds the roots for the call,
//! then checks every state it passed again, so a borrow whose lender changed through `&mut`,
//! moved out, or dropped fails with [`Status::Outlived`] before the call reads it.
//!
//! A derived node dies once a lender it names moves on, which is final, as a state never
//! returns. No value owns one and none is freed by C: a scan of every derived node gives the
//! dead ones back once the free ones run out, and the pool grows by what it has whenever a
//! scan frees fewer than half, so it never holds more than twice as many as ever lived at
//! once. A use may read a derived node as the scan frees it, so a node's fields are atomics,
//! read as a sequence lock is: a read stands only if the node's state, which its free moves
//! on, is the one the borrow named after it. A use never locks a derived node, only the
//! roots a node it checked named, which no free races, as no use may race its roots' frees.
//!
//! The runtime compiles this beside `lib.rs`, and `ffi/tests/refs.rs` under loom.

use std::ffi::c_void;
use std::mem::MaybeUninit;

use super::atomic::Ordering::{Acquire, Relaxed, Release};
use super::atomic::{AtomicU64, AtomicUsize, fence};
use super::borrow::EXCLUSIVE;
use super::lend::{self, DERIVED, Lend, Node, TAGS};
use super::{NO_COLUMN, StaticMutex, Status, TABLE, thread};

/// The tag of a `RefMut`'s [`Ref::node`]: its own derived node, at its generation rather than
/// at a state, as what it lends moves the state on.
pub(crate) const OWN: usize = 4;

/// `std_ref`: a borrow C holds, `&T` or `&mut T`, as a value with nothing to free. `node`
/// names what lent it, tagged as [`Lend`]'s address is: null for a borrow of an owned handle,
/// whose `ptr` is the handle itself, as `<T>_as_ref` makes; a value's own node or a derived
/// one at the state `epoch_and_kind` it lent at; or for a `RefMut`, its own derived node,
/// tagged [`OWN`], at its generation. `len` is a `str`'s or a slice's length, 0 for others.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Ref {
	pub ptr: *const c_void,
	pub len: usize,
	pub node: *const c_void,
	pub epoch_and_kind: u64,
}

// SAFETY: a `Ref` is checked on each use against its lenders, whose locks hold a value that
// is not `Sync` on one thread at a time, and whose derived node names the one thread a `&T`
// of a value that is not `Sync` stays on.
unsafe impl Send for Ref {}
// SAFETY: as above.
unsafe impl Sync for Ref {}

/// A use of a borrow: shared, of a referent `Sync` or not, or exclusive.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Use {
	/// `&T`, where `sync` says whether `T` is `Sync`: a root that is not `Sync` is pinned for
	/// a `Sync` referent, which any thread may share, and held on this thread for one that is
	/// not.
	Shared { sync: bool },
	/// `&mut T`.
	Exclusive,
}

/// A node no value owns: a borrow's join of two lenders, a `RefMut`'s own, or a `&T` of a
/// value that is not `Sync`, which names the thread it stays on.
#[repr(C)]
pub struct Derived {
	/// The epoch, shifted above [`lend::LENT_MUT`], as a value's own node's: moved on by a
	/// `&mut` use through a `RefMut`, which ends what it lent, and as the node goes free, and
	/// never repeated. First, as a value's own node's is, so a [`Lend`] reads either alike.
	state: AtomicU64,
	/// Even while some borrow holds the node, odd while it is free: a `RefMut` names its own
	/// node by it, as its state moves on with each `&mut` use.
	generation: AtomicU64,
	/// What it was lent from, which must stand for it to: up to two, a third through a join.
	/// An address of 0 is none.
	parents: [Parent; 2],
	/// The [`thread`] a `&T` of a value that is not `Sync` stays on, [`GONE`] once that
	/// thread exits, or 0 for any.
	thread: AtomicUsize,
}

struct Parent {
	at: AtomicUsize,
	state: AtomicU64,
}

impl Parent {
	fn none() -> Self {
		Self {
			at: AtomicUsize::new(0),
			state: AtomicU64::new(0),
		}
	}

	fn get(&self) -> Option<Lend> {
		match self.at.load(Relaxed) {
			0 => None,
			at => Some(Lend {
				at,
				state: self.state.load(Relaxed),
			}),
		}
	}

	fn set(&self, lend: Option<Lend>) {
		let lend = lend.unwrap_or(Lend { at: 0, state: 0 });
		self.at.store(lend.at, Relaxed);
		self.state.store(lend.state, Relaxed);
	}
}

/// The [`Derived::thread`] of a home node whose thread exited.
const GONE: usize = usize::MAX;

/// How many derived nodes the pool first makes, and the least it grows by.
const BATCH: usize = super::NODES;

/// The derived nodes: every one ever made, in the chunks they were made in, which a scan
/// reads, and those no borrow holds.
#[derive(Default)]
struct Pool {
	chunks: Vec<&'static [Derived]>,
	free: Vec<&'static Derived>,
}

static POOL: StaticMutex<Pool> = StaticMutex::new(Pool {
	chunks: Vec::new(),
	free: Vec::new(),
});

/// The pool, whose lock no code holding it can poison.
fn pool() -> impl std::ops::DerefMut<Target = Pool> {
	POOL.lock().unwrap_or_else(std::sync::PoisonError::into_inner)
}

impl Pool {
	/// Free every dead node, then make more if fewer than half of them were: under the pool's
	/// lock, which a thread wanting a node meanwhile waits on, as it would for the scan.
	fn refill(&mut self) {
		let made: usize = self.chunks.iter().map(|chunk| chunk.len()).sum();
		let dead = self
			.chunks
			.iter()
			.flat_map(|chunk| chunk.iter())
			.filter(|node| node.reclaim());
		self.free.extend(dead);
		if self.free.len() < made / 2 || self.free.is_empty() {
			// Nodes are never freed to the allocator, so their memory stays a node's.
			let chunk: &'static [Derived] = Box::leak((0..made.max(BATCH)).map(|_| Derived::new()).collect());
			self.chunks.push(chunk);
			self.free.extend(chunk);
		}
	}
}

impl Derived {
	fn new() -> Self {
		Self {
			state: AtomicU64::new(0),
			generation: AtomicU64::new(1),
			parents: [Parent::none(), Parent::none()],
			thread: AtomicUsize::new(0),
		}
	}

	/// A node lent from `parents`, staying on `thread` unless 0: its state is one no borrow
	/// names.
	pub fn make(parents: [Option<Lend>; 2], thread: usize) -> &'static Self {
		let node = {
			let mut pool = pool();
			if pool.free.is_empty() {
				pool.refill();
			}
			pool.free.pop().expect("a refill leaves a free node")
		};
		// A use reading these past its first check of the state, which this node's free moved
		// on before, sees that free by its fence, so its second check fails.
		fence(Release);
		node.parents[0].set(parents[0]);
		node.parents[1].set(parents[1]);
		node.thread.store(thread, Relaxed);
		let generation = node.generation.load(Relaxed);
		node.generation.store(generation + 1, Release);
		node
	}

	/// Free this node if a lender it names moved on, or its thread exited: whether it did.
	/// Only a scan frees, under the pool's lock, so a node live here stays so until this
	/// returns.
	fn reclaim(&'static self) -> bool {
		let generation = self.generation.load(Acquire);
		if generation & 1 == 1 {
			return false;
		}
		let dead =
			self.thread.load(Relaxed) == GONE || self.parents.iter().filter_map(Parent::get).any(|lend| !lend.stands());
		if !dead {
			return false;
		}
		self.generation.store(generation + 1, Relaxed);
		// Every borrow naming the node, and every `RefMut` its own, fails from here on.
		lend::bump(&self.state, false);
		true
	}

	/// What this was lent from, and the thread it stays on, as of `state`: none if it moved
	/// on meanwhile, as read past it they may be another borrow's.
	#[inline(always)]
	fn read(&self, state: impl Fn() -> bool) -> Option<([Option<Lend>; 2], usize)> {
		let read = (
			[self.parents[0].get(), self.parents[1].get()],
			self.thread.load(Relaxed),
		);
		fence(Acquire);
		state().then_some(read)
	}

	/// The address a [`Lend`] of this node holds.
	fn at(&'static self) -> usize {
		std::ptr::from_ref(self) as usize | DERIVED
	}

	/// A borrow of this node as it is now.
	fn lend(&'static self) -> Lend {
		Lend {
			at: self.at(),
			state: self.state.load(Relaxed),
		}
	}
}

/// The roots one use holds inline, past which it allocates.
const INLINE: usize = 4;

/// A few values, inline up to [`INLINE`], as a use's walk keeps them.
struct Few<T: Copy> {
	len: usize,
	inline: [MaybeUninit<T>; INLINE],
	more: Vec<T>,
}

impl<T: Copy> Few<T> {
	const fn new() -> Self {
		Self {
			len: 0,
			inline: [const { MaybeUninit::uninit() }; INLINE],
			more: Vec::new(),
		}
	}

	fn push(&mut self, value: T) {
		match self.len < INLINE {
			true => {
				self.inline[self.len].write(value);
			}
			false => self.more.push(value),
		}
		self.len += 1;
	}

	fn pop(&mut self) -> Option<T> {
		if self.len == 0 {
			return None;
		}
		self.len -= 1;
		match self.len < INLINE {
			// SAFETY: the first `len` inline values are written.
			true => Some(unsafe { self.inline[self.len].assume_init() }),
			false => self.more.pop(),
		}
	}

	fn iter(&self) -> impl Iterator<Item = T> + '_ {
		let inline = &self.inline[..self.len.min(INLINE)];
		// SAFETY: as in `pop`.
		inline
			.iter()
			.map(|value| unsafe { value.assume_init() })
			.chain(self.more.iter().copied())
	}
}

/// How a use holds one root, and what of its chain of lent handles went to the table.
#[derive(Clone, Copy)]
enum How {
	Shared(u64),
	Local(u64),
	Pin(u64),
	Exclusive,
}

/// The roots a use of a borrow holds, given back as it drops.
pub struct Roots {
	column: usize,
	roots: Few<(&'static Node, How)>,
}

impl Roots {
	fn new() -> Self {
		Self {
			column: NO_COLUMN,
			roots: Few::new(),
		}
	}

	/// Hold `node`, unless this does already, as `how` asks: `local` if its value is not
	/// `Sync`.
	fn add(&mut self, node: &'static Node, local: bool, how: Use) -> Result<(), Status> {
		if self.roots.iter().any(|(held, _)| std::ptr::eq(held, node)) {
			return Ok(());
		}
		let how = match (how, local) {
			(Use::Exclusive, _) => {
				node.own()?;
				node.borrow.take(&TABLE, EXCLUSIVE).map_err(|status| node.met(status))?;
				How::Exclusive
			}
			(Use::Shared { .. }, false) => How::Shared(node.acquire(&mut self.column, 0)?),
			(Use::Shared { sync: true }, true) => How::Pin(node.acquire_pin(&mut self.column, 0)?),
			(Use::Shared { sync: false }, true) => How::Local(node.acquire_local(&mut self.column, 0)?),
		};
		self.roots.push((node, how));
		Ok(())
	}
}

impl Drop for Roots {
	fn drop(&mut self) {
		while let Some((node, how)) = self.roots.pop() {
			match how {
				How::Shared(listed) => node.release(self.column, 0, listed),
				How::Local(listed) => node.release_local(self.column, 0, listed),
				How::Pin(listed) => node.release_pin(self.column, 0, listed),
				How::Exclusive => node.borrow.set(0),
			}
		}
	}
}

impl Ref {
	/// A `&T` of `ptr`, `len` long, lent from `lends`: from none, a `'static` one; from more
	/// than one, through a join.
	pub fn new(ptr: *const c_void, len: usize, lends: &[Lend]) -> Self {
		let lend = join(lends);
		Self {
			ptr,
			len,
			node: lend.at as *const c_void,
			epoch_and_kind: lend.state,
		}
	}

	/// A `&T` of a value that is not `Sync`, which stays on this thread: through a node of its
	/// own naming `lends`, or, from none, this thread's home node.
	pub fn new_local(ptr: *const c_void, len: usize, lends: &[Lend]) -> Self {
		let lend = match lends {
			[] => home(),
			lends => Derived::make(pair(lends), thread()).lend(),
		};
		Self::new(ptr, len, &[lend])
	}

	/// A `&mut T` of `ptr`, `len` long, lent from `lends`, with a node of its own, from which
	/// what a call lends through it is lent.
	pub fn new_mut(ptr: *const c_void, len: usize, lends: &[Lend]) -> Self {
		let node = Derived::make(pair(lends), 0);
		Self {
			ptr,
			len,
			node: (node.at() | OWN) as *const c_void,
			epoch_and_kind: node.generation.load(Relaxed),
		}
	}

	/// The derived node and generation of a `RefMut`, if this is one.
	fn own(self) -> Option<(&'static Derived, u64)> {
		let at = self.node as usize;
		// SAFETY: a `RefMut`'s node is a derived one, whose memory stays a node's.
		(at & OWN != 0).then(|| (unsafe { &*((at & !TAGS) as *const Derived) }, self.epoch_and_kind))
	}

	/// The lender this names, unless it is a `RefMut` or an owned handle's.
	fn lend(self) -> Option<Lend> {
		let at = self.node as usize;
		(at != 0 && at & OWN == 0).then_some(Lend {
			at,
			state: self.epoch_and_kind,
		})
	}

	/// Whether this borrows an owned handle, `ptr`, with no lender, which a use checks as the
	/// handle.
	pub fn is_owned(self) -> bool {
		self.node.is_null()
	}

	/// Hold what this borrow was lent from for a use `how` asks: its roots held, and every
	/// node on the way checked to stand once they are. A `RefMut` used shared ends what was
	/// lent mutably from it, and used exclusively, everything lent from it.
	///
	/// # Safety
	/// This is a borrow Rust made, not an owned handle's, and no use races the free of a value
	/// it was lent from.
	pub unsafe fn hold(self, how: Use) -> Result<Roots, Status> {
		let mut held = Roots::new();
		// Most borrows name one value's own node, which needs no walk.
		if let Some((lend, (node, local))) = self.lend().and_then(|lend| Some((lend, lend.node()?))) {
			if !lend.stands() {
				return Err(Status::Outlived);
			}
			held.add(node, local, how)?;
			return match lend.stands() {
				true => Ok(held),
				false => Err(Status::Outlived),
			};
		}
		let mut checks: Few<Lend> = Few::new();
		let mut walk: Few<Lend> = Few::new();
		let own = self.own();
		match (own, self.lend()) {
			(Some((node, generation)), _) => {
				let stands = || node.generation.load(Relaxed) == generation;
				if node.generation.load(Acquire) != generation {
					return Err(Status::Outlived);
				}
				let (parents, _) = node.read(stands).ok_or(Status::Outlived)?;
				parents.into_iter().flatten().for_each(|lend| walk.push(lend));
			}
			(None, Some(lend)) => walk.push(lend),
			(None, None) => unreachable!("an owned handle's borrow is checked as the handle"),
		}
		while let Some(lend) = walk.pop() {
			if !lend.stands() {
				return Err(Status::Outlived);
			}
			checks.push(lend);
			match lend.node() {
				Some((node, local)) => held.add(node, local, how)?,
				None if lend == Lend::STATIC => {}
				None => {
					// SAFETY: a tagged address is a derived node's, whose memory stays one.
					let node = unsafe { &*((lend.at & !TAGS) as *const Derived) };
					let (parents, on) = node.read(|| lend.stands()).ok_or(Status::Outlived)?;
					if on != 0 && on != thread() {
						return Err(Status::Thread);
					}
					parents.into_iter().flatten().for_each(|lend| walk.push(lend));
				}
			}
		}
		if !checks.iter().all(Lend::stands) {
			return Err(Status::Outlived);
		}
		if let Some((node, generation)) = own {
			if node.generation.load(Relaxed) != generation {
				return Err(Status::Outlived);
			}
			match how {
				Use::Shared { .. } => {
					lend::touch(&node.state);
				}
				Use::Exclusive => {
					lend::bump(&node.state, false);
				}
			}
		}
		Ok(held)
	}

	/// The lender a `&T` lent from this one names, during a use that holds it: a `Ref`'s own,
	/// as `&T` is `Copy`, and a `RefMut`'s own node, as a reborrow names it.
	pub fn lends(self) -> Lend {
		match (self.own(), self.lend()) {
			(Some((node, _)), _) => node.lend(),
			(None, Some(lend)) => lend,
			(None, None) => unreachable!("an owned handle's borrow lends as the handle"),
		}
	}

	/// The lender a `&mut T` lent from this `RefMut` names, during an exclusive use that
	/// holds it: its own node, lent mutably, so a shared use through it ends the loan.
	pub fn lends_mut(self) -> Lend {
		let (node, _) = self.own().expect("only a `RefMut` lends mutably");
		Lend {
			at: node.at(),
			state: lend::bump(&node.state, true),
		}
	}
}

/// One lender standing for all of `lends`: none for a `'static` borrow, the one itself, or
/// a join of them.
pub fn join(lends: &[Lend]) -> Lend {
	match lends {
		[] => Lend::STATIC,
		[lend] => *lend,
		lends => Derived::make(pair(lends), 0).lend(),
	}
}

/// A derived node's two parents standing for `lends`: the rest past the first through a join.
fn pair(lends: &[Lend]) -> [Option<Lend>; 2] {
	match lends {
		[] => [None, None],
		[a] => [Some(*a), None],
		[a, b] => [Some(*a), Some(*b)],
		[a, rest @ ..] => [Some(*a), Some(join(rest))],
	}
}

/// This thread's home node, which a `&T` of a value that is not `Sync` with no lender names,
/// and which its thread's exit ends.
fn home() -> Lend {
	struct Home(&'static Derived);
	impl Drop for Home {
		fn drop(&mut self) {
			lend::bump(&self.0.state, false);
			self.0.thread.store(GONE, Relaxed);
		}
	}
	thread_local!(static HOME: Home = Home(Derived::make([None, None], thread())));
	HOME.try_with(|home| home.0.lend())
		// Past this thread's teardown, a node of its own, which the thread outlives.
		.unwrap_or_else(|_| Derived::make([None, None], thread()).lend())
}

/// How many derived nodes the pool has made, which a test reads to see it reclaim them.
#[cfg(test)]
pub fn made() -> usize {
	pool().chunks.iter().map(|chunk| chunk.len()).sum()
}
