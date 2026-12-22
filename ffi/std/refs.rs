//! Borrows C holds between calls, `&T` and `&mut T`, each one C value, [`Ref`], which every
//! use checks against what lent it. A borrow names its lenders, each a node and its state when
//! it lent ([`Lend`]): a value's own node, or a derived one of this module, which a `&mut T`
//! (`RefMut`), a borrow of several lenders, or a `&T` of a value that is not `Sync` takes.
//!
//! A use walks the nodes it names up to the values' own and holds each on the way that guards
//! a referent: a value's own node shared, through its lock, and a `RefMut`'s through its
//! state, which counts the uses in progress through borrows lent from it beside its epoch. It
//! then checks every state it passed again, so a borrow whose lender changed through `&mut`,
//! moved out, or dropped fails with [`Status::Outlived`] before the call reads it. A use
//! through a `&mut` loan enters it, and a direct use of the lender, which ends the loan, fails
//! while one is in progress. A use of a `RefMut` itself holds its node last: alone for a `&mut`
//! use, beside others for a shared one, and on one thread for a referent that is not `Sync`.
//! It holds its lenders as a `Sync` use does, from any thread, as no other borrow in use
//! overlaps its referent but through its own node. A shared use of a referent that is not
//! `Sync` through any other borrow holds each lender on its way on one thread, under the id it
//! acts as: a value's own node, and a `RefMut`'s, which every alias of that referent passes
//! too, as a `&T` lent from a `&T` names what that one was lent from. So two `RefMut`s lent
//! from one value, as `split_at_mut`'s, are used at once, from two threads too, as Rust
//! allows, and one passed twice to one call is refused.
//!
//! A derived node dies once a lender it names moves on, which is final, as a state never
//! returns, or once the thread it stays on exits, unless a borrow another thread may use is
//! lent through it. No value owns one and none is freed by C: the pool
//! visits one fixed-size chunk at a time, scanning ahead of demand so a live chunk
//! does not force growth while earlier scans left spares. A thread
//! making the same join or `&T` of a value that is not `Sync` again, as a getter polled in a
//! loop does, gets the node it made before while that stands. A use may read a derived node as the scan frees it, so a node's fields
//! are atomics, read as a sequence lock is: a read stands only if the node's state, which its
//! free moves on, is the one the borrow named after it. A scan frees no node a use holds, and every hold of a node
//! changes its state only from one of the epoch it checked, so a use whose node was freed
//! never holds the next borrow's.
//!
//! The runtime compiles this beside `lib.rs`, and `ffi/tests/reclaim.rs` under loom.

use std::borrow::Cow;
use std::cell::Cell;
use std::ffi::c_void;
use std::marker::PhantomData;
use std::mem::MaybeUninit;

use super::atomic::Ordering::{AcqRel, Acquire, Relaxed, Release};
use super::atomic::{AtomicBool, AtomicPtr, AtomicU64, AtomicUsize, fence};
use super::lend::{self, DERIVED, EPOCH, EXCL, HELD, LENT_MUT, Lend, Node, ONE, TAGS, USER, USERS, lent};
use super::{IdSlot, NO_COLUMN, StaticMutex, Status, id_slot, os_thread, thread, unnamed};

/// The tag of a derived node's address naming a `RefMut`'s own node, which a use holds, not
/// one it only passes through.
pub(crate) const MUT: usize = 2;

/// The tag of a `RefMut`'s [`Ref::node`]: its own derived node, at its generation rather than
/// at a state, as what it lends moves the state on.
pub(crate) const OWN: usize = 4;

/// A derived node's state while a scan frees it, which no hold leaves.
const FREEING: u64 = EXCL | ONE;

/// [`Ref::epoch_and_kind`] of an owned handle's borrow that is a `&mut T`, as `<T>_as_mut`
/// makes: one without it, as `<T>_as_ref` makes, is a `&T`, which no `&mut` use takes.
pub const OWNED_MUT: u64 = 1;

/// `std_ref`: a borrow C holds, `&T` or `&mut T`, as a value with nothing to free. `node`
/// names what lent it, tagged as [`Lend`]'s address is: null for a borrow of an owned handle,
/// whose `ptr` is the handle itself, as `<T>_as_ref` makes, and whose `epoch_and_kind` is
/// [`OWNED_MUT`] for a `&mut T`, as `<T>_as_mut` makes, else 0; a value's own node or a derived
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

// As `std.h` lays out `std_ref`, whose epoch is 64 bits on every target, aligned as C aligns
// a `uint64_t` there: to 4 on i686.
const _: () =
	assert!(std::mem::offset_of!(Ref, epoch_and_kind) == (3 * size_of::<usize>()).next_multiple_of(align_of::<u64>()));

/// `std_bytes_ref`: a borrowed byte slice.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BytesRef {
	pub raw: Ref,
}

/// `std_str_ref`: a [`Ref`] of a `str`, whose bytes are UTF-8. Only `<prefix>_str_as_ref`,
/// which checks them once, and a `_ref` function returning a `&str` make one, so C's types
/// keep a `&[u8]` borrow from passing as a `&str`, and a use checks no bytes again.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct StrRef {
	pub bytes: BytesRef,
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
	/// `&T`, where `sync` says whether `T` is `Sync`: a lender that is not `Sync` is pinned for
	/// a `Sync` referent, which any thread may share, or for a `RefMut`'s own use, and held on
	/// this thread for any other.
	Shared { sync: bool },
	/// `&mut T`.
	Exclusive,
}

/// A node no value owns: a `RefMut`'s own, a borrow's join of two lenders, or a `&T` of a
/// value that is not `Sync`, which names the thread it stays on.
#[repr(C)]
pub struct Derived {
	/// The epoch, shifted above [`lend::HELD`]'s bits, as a value's own node's: moved on by a
	/// `&mut` use through a `RefMut`, which ends what it lent, and as the node goes free, and
	/// never repeated. A `RefMut`'s also counts the uses holding it. First, as a value's own
	/// node's is, so a [`Lend`] reads either alike.
	state: AtomicU64,
	/// Even while some borrow holds the node, odd while it is free: a `RefMut` names its own
	/// node by it, as its state moves on with each `&mut` use.
	generation: AtomicU64,
	/// What it was lent from, which must stand for it to: up to two, a third through a join.
	/// An address of 0 is none.
	parents: [Parent; 2],
	/// The [`thread`] a `&T` of a value that is not `Sync`, or a `RefMut` of one that is not
	/// `Send`, stays on, tagged [`ITSELF`] for no other acting as it, or 0 for any.
	thread: AtomicUsize,
	/// The slot of the thread a node tagged [`ITSELF`] stays on, which says when that thread
	/// exits, else null, as for one made in that thread's teardown past its exit.
	slot: AtomicPtr<IdSlot>,
	/// Whether a borrow another thread may use is lent through the node, which so stays past
	/// its thread's exit, as do its lenders, kept with it.
	kept: AtomicBool,
	/// The thread whose uses hold a `RefMut`'s node while its state has [`ONE`], else 0:
	/// written only by that thread.
	holder: AtomicUsize,
	/// How many uses of a referent that is not `Sync` hold the node on [`Self::holder`]'s
	/// thread, which alone touches it, so the last clears [`ONE`] whatever `Sync` uses remain.
	locals: AtomicUsize,
}

/// A node [`Derived::make`] made, with the generation and borrow it was made at.
struct Made {
	node: &'static Derived,
	generation: u64,
	lend: Lend,
}

struct Parent {
	at: AtomicPtr<()>,
	state: AtomicU64,
}

impl Parent {
	fn none() -> Self {
		Self {
			at: AtomicPtr::new(std::ptr::null_mut()),
			state: AtomicU64::new(0),
		}
	}

	fn get(&self) -> Option<Lend> {
		let at = self.at.load(Relaxed);
		(!at.is_null()).then(|| Lend {
			at,
			state: self.state.load(Relaxed),
		})
	}

	fn set(&self, lend: Option<Lend>) {
		let lend = lend.unwrap_or(Lend {
			at: std::ptr::null(),
			state: 0,
		});
		self.at.store(lend.at.cast_mut(), Relaxed);
		self.state.store(lend.state, Relaxed);
	}
}

/// The tag of a [`Derived::thread`] naming a thread itself, rather than whichever acts as it:
/// thread ids are even.
const ITSELF: usize = 1;

/// How many derived nodes the pool first makes, and the least it grows by.
const BATCH: usize = super::NODES;

/// The derived nodes: every one ever made, in the chunks they were made in, which a scan
/// reads, and those no borrow holds.
#[derive(Default)]
struct Pool {
	chunks: Vec<&'static [Derived]>,
	free: Vec<&'static Derived>,
	/// Next chunk in the sweep, and allocations left before its turn.
	next: usize,
	remaining: usize,
}

static POOL: StaticMutex<Pool> = StaticMutex::new(Pool {
	chunks: Vec::new(),
	free: Vec::new(),
	next: 0,
	remaining: 0,
});

/// The pool, whose lock no code holding it can poison.
fn pool() -> impl std::ops::DerefMut<Target = Pool> {
	POOL.lock().unwrap_or_else(std::sync::PoisonError::into_inner)
}

impl Pool {
	/// Scan twice as fast as we consume nodes, while fewer than half are free.
	/// Each visit is bounded even after a large burst. An odd generation excludes
	/// both free nodes and nodes still being initialized outside the pool lock.
	fn take(&mut self) -> &'static Derived {
		if self.remaining == 0 && self.free.len() * 2 < self.chunks.len() * BATCH {
			let chunk = self.chunks[self.next];
			self.free.extend(chunk.iter().filter(|node| node.reclaim()));
			self.next = (self.next + 1) % self.chunks.len();
			self.remaining = BATCH / 2;
		}
		if self.free.is_empty() {
			// Nodes are never freed to the allocator, so their memory stays a node's.
			let chunk: &'static [Derived] = Box::leak((0..BATCH).map(|_| Derived::new()).collect());
			self.chunks.push(chunk);
			self.free.extend(chunk);
		}
		self.remaining = self.remaining.saturating_sub(1);
		self.free.pop().expect("a fresh chunk is nonempty")
	}
}

impl Derived {
	fn new() -> Self {
		Self {
			state: AtomicU64::new(0),
			generation: AtomicU64::new(1),
			parents: [Parent::none(), Parent::none()],
			thread: AtomicUsize::new(0),
			slot: AtomicPtr::new(std::ptr::null_mut()),
			kept: AtomicBool::new(false),
			holder: AtomicUsize::new(0),
			locals: AtomicUsize::new(0),
		}
	}

	/// A node lent from `parents`, staying on `thread` unless 0: its state is one no borrow
	/// names, and no use holds it. Its generation and borrow are read before it goes live,
	/// as once it is, a parent moving on lets a scan free it and another thread reuse it.
	fn make(parents: [Option<Lend>; 2], thread: usize) -> Made {
		let node = pool().take();
		// A use reading these past its first check of the state, which this node's free moved
		// on before, sees that free by its fence, so its second check fails.
		fence(Release);
		node.parents[0].set(parents[0]);
		node.parents[1].set(parents[1]);
		node.thread.store(thread, Relaxed);
		// Only this thread makes a node that stays on it itself; one made in its teardown past
		// the exit is kept, as no slot names it.
		let slot = (thread & ITSELF != 0).then(id_slot).filter(|slot| !slot.exited());
		node.slot.store(
			slot.map_or(std::ptr::null_mut(), |slot| std::ptr::from_ref(slot).cast_mut()),
			Relaxed,
		);
		node.kept.store(false, Relaxed);
		let lend = node.lend(0);
		let generation = node.generation.load(Relaxed) + 1;
		node.generation.store(generation, Release);
		Made { node, generation, lend }
	}

	/// Free this node if a lender it names moved on, or it stays on a thread that exited and
	/// nothing keeps it, and no use holds it: whether it did. Only a scan frees, under the pool's
	/// lock, so a node live here stays so until this returns.
	fn reclaim(&'static self) -> bool {
		let generation = self.generation.load(Acquire);
		if generation & 1 == 1 {
			return false;
		}
		let moved = self.parents.iter().filter_map(Parent::get).any(|lend| !lend.stands());
		// A use holding it fails once it checks, and the next scan frees it; else none holds it
		// from here on. Read before `kept`, which a use holding it sets.
		let now = self.state.load(Acquire);
		if !moved && !self.exited() {
			return false;
		}
		if now & HELD != 0
			|| self
				.state
				.compare_exchange(now, now | FREEING, Acquire, Relaxed)
				.is_err()
		{
			return false;
		}
		// Before the state moves on, so a hold that reads the state after sees the generation.
		self.generation.store(generation + 1, Relaxed);
		// Every borrow naming the node, and every `RefMut` its own, fails from here on.
		self.state.store((now & !LENT_MUT) + EPOCH, Release);
		true
	}

	/// Whether the thread this stays on itself exited, and nothing keeps it past that: a
	/// `&T` lent from a `&T` or a `RefMut` staying on its thread names that one's node
	/// ([`Roots::lends`]), but one another thread may use names a `&T`'s lenders instead.
	fn exited(&self) -> bool {
		let slot = self.slot.load(Relaxed);
		// SAFETY: a slot is never freed.
		!slot.is_null() && unsafe { &*slot }.exited() && !self.kept.load(Relaxed)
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

	/// A borrow of this node as it is now, its address tagged `tag` and [`DERIVED`].
	fn lend(&'static self, tag: usize) -> Lend {
		Lend {
			at: std::ptr::from_ref(self).cast::<()>().map_addr(|at| at | DERIVED | tag),
			state: lent(self.state.load(Acquire)),
		}
	}

	/// A borrow of this node as it is now, if it is still the one of `generation` made from
	/// `parents` for `thread`.
	fn again(&'static self, generation: u64, parents: [Option<Lend>; 2], thread: usize) -> Option<Lend> {
		let state = self.state.load(Acquire);
		if state & FREEING == FREEING || self.generation.load(Acquire) != generation {
			return None;
		}
		let (made, on) = self.read(|| self.state.load(Relaxed) == state)?;
		(made == parents && on == thread).then(|| Lend {
			at: std::ptr::from_ref(self).cast::<()>().map_addr(|at| at | DERIVED),
			state: lent(state),
		})
	}

	/// Hold this `RefMut`'s own node, of `generation`, for a use `how` asks: alone for a `&mut`
	/// use, which ends every borrow lent from it; beside other shared ones for a shared use,
	/// which ends its `&mut` loan unless a use through that is in progress; and on one thread
	/// for a shared use of a referent that is not `Sync`.
	fn lock(&self, generation: u64, how: Use) -> Result<(), Status> {
		let mut now = self.state.load(Acquire);
		loop {
			// A freed node's generation moved on before its state did, and a reuse moves the
			// state again, so this holds no other borrow's node.
			if now & FREEING == FREEING || self.generation.load(Relaxed) != generation {
				return Err(Status::Outlived);
			}
			let next = match how {
				Use::Exclusive if now & HELD != 0 => return Err(self.met(now)),
				Use::Exclusive => ((now & !LENT_MUT) + EPOCH) | EXCL,
				Use::Shared { sync } => {
					let next = self.shared(now, sync)?;
					match now & LENT_MUT != 0 {
						true if now & USERS != 0 => return Err(unnamed(Status::Exclusive)),
						true => (next & !LENT_MUT) + EPOCH,
						false => next,
					}
				}
			};
			match self.state.compare_exchange_weak(now, next, AcqRel, Acquire) {
				Ok(_) => {
					if let Use::Shared { sync: false } = how {
						self.hold_here(now);
					}
					return Ok(());
				}
				Err(was) => now = was,
			}
		}
	}

	/// The state after a shared use joins those holding this node, now `now`. A use that is
	/// not `sync`, as one of a referent that is not `Sync` is, keeps such uses on its thread
	/// until the last of them leaves; a `sync` one, as one of a `Sync` part or a `&mut`
	/// child, runs beside them from any thread.
	fn shared(&self, now: u64, sync: bool) -> Result<u64, Status> {
		let one = now & ONE != 0;
		if now & EXCL != 0 || !sync && one && self.holder.load(Relaxed) != thread() {
			return Err(self.met(now));
		}
		match (now & USERS == USERS, sync) {
			(true, _) => Err(unnamed(Status::Borrowed)),
			(false, true) => Ok(now + USER),
			(false, false) => Ok((now + USER) | ONE),
		}
	}

	/// Why a use cannot hold this node, which another holds as `now` says.
	fn met(&self, now: u64) -> Status {
		unnamed(if now & EXCL != 0 {
			Status::Exclusive
		} else if now & ONE != 0 && self.holder.load(Relaxed) != thread() {
			Status::Thread
		} else {
			Status::Borrowed
		})
	}

	/// Enter a use through a borrow lent from this `RefMut`'s node at `state`, on this thread
	/// alone unless `sync`, as the `RefMut`'s own shared use is: until [`Self::leave`], the node
	/// stays as it lent, so no use of the `RefMut` ends what it lent, and no scan frees it.
	fn enter(&self, state: u64, sync: bool) -> Result<(), Status> {
		let mut now = self.state.load(Acquire);
		loop {
			if now & FREEING == FREEING || lent(now) != state {
				return Err(Status::Outlived);
			}
			let next = self.shared(now, sync)?;
			match self.state.compare_exchange_weak(now, next, Acquire, Acquire) {
				Ok(_) => {
					if !sync {
						self.hold_here(now);
					}
					return Ok(());
				}
				Err(was) => now = was,
			}
		}
	}

	/// Count a use that is not `sync` on this thread, which holds the node with [`ONE`] since
	/// the state `now` it joined.
	fn hold_here(&self, now: u64) {
		if now & ONE == 0 {
			self.holder.store(thread(), Relaxed);
		}
		self.locals.store(self.locals.load(Relaxed) + 1, Relaxed);
	}

	/// End a shared hold [`Self::lock`] or [`Self::enter`] took for a `sync` use or not, on
	/// its thread.
	fn leave(&self, sync: bool) {
		let last = !sync && {
			let locals = self.locals.load(Relaxed) - 1;
			self.locals.store(locals, Relaxed);
			locals == 0
		};
		if last {
			// The next to hold it on one thread names its own, once this clears `ONE`.
			self.holder.store(0, Relaxed);
		}
		let mut now = self.state.load(Relaxed);
		loop {
			let next = match last {
				true => (now - USER) & !ONE,
				false => now - USER,
			};
			match self.state.compare_exchange_weak(now, next, Release, Relaxed) {
				Ok(_) => return,
				Err(was) => now = was,
			}
		}
	}

	/// End a `&mut` use's hold [`Self::lock`] took.
	fn unlock(&self) {
		self.state.fetch_and(!EXCL, Release);
	}
}

/// A few values, `N` inline, past which it allocates, as a use's walk keeps them.
struct Few<T: Copy, const N: usize = 4> {
	len: usize,
	inline: [MaybeUninit<T>; N],
	more: Vec<T>,
}

impl<T: Copy, const N: usize> Few<T, N> {
	const fn new() -> Self {
		Self {
			len: 0,
			inline: [const { MaybeUninit::uninit() }; N],
			more: Vec::new(),
		}
	}

	fn push(&mut self, value: T) {
		match self.len < N {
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
		match self.len < N {
			// SAFETY: the first `len` inline values are written.
			true => Some(unsafe { self.inline[self.len].assume_init() }),
			false => self.more.pop(),
		}
	}

	/// The first value `find` picks, changed by `change`: whether one was.
	fn update(&mut self, find: impl Fn(&T) -> bool, change: impl FnOnce(&mut T)) -> bool {
		let inline = &mut self.inline[..self.len.min(N)];
		// SAFETY: as in `pop`.
		let inline = inline.iter_mut().map(|value| unsafe { value.assume_init_mut() });
		match inline.chain(self.more.iter_mut()).find(|value| find(value)) {
			Some(value) => {
				change(value);
				true
			}
			None => false,
		}
	}

	fn iter(&self) -> impl Iterator<Item = T> + '_ {
		let inline = &self.inline[..self.len.min(N)];
		// SAFETY: as in `pop`.
		inline
			.iter()
			.map(|value| unsafe { value.assume_init() })
			.chain(self.more.iter().copied())
	}
}

/// How a use holds a value's own node, and what of its chain of lent handles went to the
/// table.
#[derive(Clone, Copy)]
enum How {
	Shared(u64),
	Local(u64),
	Pin(u64),
}

/// A lender, as a [`Lend`] names it.
enum Lender {
	/// A value's own node, and whether the value is held on one thread.
	Value(&'static Node, bool),
	/// A `RefMut`'s own node.
	Mut(&'static Derived),
	/// A join, or a `&T` of a value that is not `Sync`, which a use passes through.
	Through(&'static Derived),
	/// None, for a `'static` borrow.
	Static,
}

fn lender(lend: Lend) -> Lender {
	if let Some((node, local)) = lend.node() {
		return Lender::Value(node, local);
	}
	let at = lend.at.map_addr(|at| at & !TAGS);
	if at.is_null() {
		return Lender::Static;
	}
	// SAFETY: a tagged address is a derived node's, whose memory stays one.
	let node = unsafe { &*at.cast::<Derived>() };
	match lend.at.addr() & MUT != 0 {
		true => Lender::Mut(node),
		false => Lender::Through(node),
	}
}

/// What one use of a borrow holds, given back as it drops.
pub struct Roots {
	column: usize,
	/// Values' own nodes held shared, pinned, or on one thread, each with whether the use
	/// entered its `&mut` loan.
	values: Few<(&'static Node, How, bool), 2>,
	/// `RefMut`s whose nodes the use entered through a borrow lent from them, each with
	/// whether it entered for a `Sync` use.
	entered: Few<(&'static Derived, bool), 2>,
	/// The `RefMut` this is a use of, held last.
	own: Option<Own>,
	/// What the borrow names, unless it is a `RefMut`.
	origin: Option<Lend>,
	/// A hold on one thread is let go on it.
	_thread: PhantomData<*const ()>,
}

/// A `RefMut`'s own node, held by a use of it: alone, for a `&mut` use, and then with the
/// state a call lent it mutably at, once it has.
struct Own {
	node: &'static Derived,
	how: Use,
	loan: Option<u64>,
}

impl Roots {
	#[inline(always)]
	fn new(origin: Option<Lend>) -> Self {
		Self {
			column: NO_COLUMN,
			values: Few::new(),
			entered: Few::new(),
			own: None,
			origin,
			_thread: PhantomData,
		}
	}

	/// Hold the value whose own node is `node`, lent as `lend` names, unless this does already:
	/// shared, or if `local` as its value is not `Sync`, pinned for a `sync` referent and on
	/// this thread for another. A `&mut` loan of it is entered, so no direct use ends it.
	#[inline(always)]
	fn add(&mut self, node: &'static Node, local: bool, lend: Lend, sync: bool) -> Result<(), Status> {
		let same = |(held, ..): &(&'static Node, How, bool)| std::ptr::eq(*held, node);
		let mut entered = false;
		if !self.values.update(same, |(.., was)| entered = *was) {
			// A use after the value's free fails here, before it takes a lock the node's next
			// value may hold in another mode.
			if !lend.stands() {
				return Err(Status::Outlived);
			}
			// A lender moved out meanwhile is gone, as its state says once it is checked.
			let gone = |status| match status {
				Status::Moved => Status::Outlived,
				status => status,
			};
			let how = match (local, sync) {
				(false, _) => How::Shared(node.acquire(&mut self.column, 0).map_err(gone)?),
				(true, true) => How::Pin(node.acquire_pin(&mut self.column, 0).map_err(gone)?),
				(true, false) => How::Local(node.acquire_local(&mut self.column, 0).map_err(gone)?),
			};
			self.values.push((node, how, false));
		}
		if lend.state & LENT_MUT != 0 && !entered {
			node.enter(lend.state).map_err(unnamed)?;
			self.values.update(same, |(.., entered)| *entered = true);
		}
		Ok(())
	}

	/// The lender a `&T` lent from the referent during this use names: this borrow's own, as
	/// `&T` is `Copy`, but for the thread a `&T` of a referent that is not `Sync` stays on as
	/// whichever acts as it, which [`Ref::new_local`] gives one of such a referent again; or a
	/// `RefMut`'s own node, as a reborrow names it. A `&T` staying on its thread itself is named
	/// as it is, so [`Ref::new_local`] keeps what is lent from it there too: its lenders may be
	/// `Sync`, which no use holds on one thread.
	pub fn lends(&self) -> Lend {
		match (&self.own, self.origin) {
			(Some(own), _) => own.node.lend(MUT),
			(None, Some(origin)) => match lender(origin) {
				// A scan frees it once its thread exits, held or not.
				Lender::Through(node) => match node.read(|| origin.stands()) {
					Some(([None, _], on)) if on != 0 => Lend::STATIC,
					Some((_, on)) if on & ITSELF != 0 => origin,
					Some(([Some(lend), None], on)) if on != 0 => lend,
					Some(([Some(a), Some(b)], on)) if on != 0 => join(&[a, b]),
					_ => origin,
				},
				_ => origin,
			},
			(None, None) => unreachable!("a use holds a borrow"),
		}
	}

	/// The lender a `&mut T`, or a `&T` through it, lent from this `RefMut` during its `&mut`
	/// use names: its own node lent mutably, once for every such borrow the call returns, as
	/// Rust lends them all from its one `&mut`, so a shared use of the `RefMut` ends them.
	pub fn lends_mut(&mut self) -> Lend {
		let own = (self.own.as_mut())
			.filter(|own| own.how == Use::Exclusive)
			.expect("only a `RefMut`'s `&mut` use lends mutably");
		let node = own.node;
		let state = *own.loan.get_or_insert_with(|| lend::lend_derived(&node.state));
		Lend {
			state,
			..node.lend(MUT)
		}
	}
}

impl Drop for Roots {
	#[inline(always)]
	fn drop(&mut self) {
		if let Some(own) = self.own.take() {
			match own.how {
				Use::Exclusive => own.node.unlock(),
				Use::Shared { sync } => own.node.leave(sync),
			}
		}
		while let Some((node, sync)) = self.entered.pop() {
			node.leave(sync);
		}
		while let Some((node, how, entered)) = self.values.pop() {
			if entered {
				node.leave();
			}
			match how {
				How::Shared(listed) => node.release(self.column, 0, listed),
				How::Local(listed) => node.release_local(self.column, 0, listed),
				How::Pin(listed) => node.release_pin(self.column, 0, listed),
			}
		}
	}
}

impl Ref {
	/// `None` of an `Option<&T>` a `_ref` function returns: a null `ptr`, which no use takes.
	pub fn none() -> Self {
		Self {
			ptr: std::ptr::null(),
			len: 0,
			node: std::ptr::null(),
			epoch_and_kind: 0,
		}
	}

	/// A `&T` of `ptr`, `len` long, lent from `lends`: from none, a `'static` one; from more
	/// than one, through a join.
	pub fn new(ptr: *const c_void, len: usize, lends: &[Lend]) -> Self {
		let lends = unbound(lends);
		keep(&lends);
		Self::lent(ptr, len, join(&lends))
	}

	/// A `&T` of `ptr`, `len` long, lent from `lend` alone.
	fn lent(ptr: *const c_void, len: usize, lend: Lend) -> Self {
		Self {
			ptr,
			len,
			node: lend.at.cast(),
			epoch_and_kind: lend.state,
		}
	}

	/// A `&T` of a value that is not `Sync`, which stays on its thread: the one this acts as if
	/// `send`, which only holds where the referent and every lender are `Send` and no lender is
	/// `Sync`, so the lenders' locks, which hold such a value on one thread, keep the referent
	/// off any other; else this thread itself, as also where a lender is a `&T` staying on its
	/// thread itself, whose own lenders may be `Sync`, so the two share one thread, and from
	/// that `&T` alone, its node. From no lender, this thread's home node, as nothing else
	/// keeps it.
	pub fn new_local(ptr: *const c_void, len: usize, lends: &[Lend], send: bool) -> Self {
		let itself = lends.iter().any(|&lend| on_itself(lend));
		let lend = match parents(lends) {
			[None, _] => home(),
			// So a chain of such `&T`s names one node, not one more at each step.
			[Some(lend), None] if itself => lend,
			parents if send && !itself => {
				keep(lends);
				derive(parents, thread())
			}
			parents => derive(parents, os_thread() | ITSELF),
		};
		Self::lent(ptr, len, lend)
	}

	/// A `&mut T` of `ptr`, `len` long, lent from `lends`, with a node of its own, which its uses
	/// hold and what a call lends through it names: one staying on this thread unless `send`,
	/// as `T` is `Send`.
	pub fn new_mut(ptr: *const c_void, len: usize, lends: &[Lend], send: bool) -> Self {
		let made = match send {
			true => {
				let lends = unbound(lends);
				keep(&lends);
				Derived::make(parents(&lends), 0)
			}
			false => Derived::make(parents(lends), os_thread() | ITSELF),
		};
		Self {
			ptr,
			len,
			node: std::ptr::from_ref(made.node).cast::<c_void>().map_addr(|at| at | OWN),
			epoch_and_kind: made.generation,
		}
	}

	/// The thread a returned local borrow stays on, for dispatch before a use.
	///
	/// # Safety
	/// As for [`Self::hold`]. Nodes and slots are never freed. A concurrent reuse
	/// can only change where the use fails its generation or epoch check.
	pub(super) unsafe fn slot(self) -> Option<&'static IdSlot> {
		let slot = if let Some((node, generation)) = self.own() {
			let slot = node.slot.load(Acquire);
			(node.generation.load(Acquire) == generation).then_some(slot)?
		} else {
			let lend = self.lend()?;
			let Lender::Through(node) = lender(lend) else {
				return None;
			};
			let slot = node.slot.load(Acquire);
			lend.stands().then_some(slot)?
		};
		// SAFETY: slots have static lifetime, including after thread exit.
		unsafe { slot.as_ref() }
	}

	/// The derived node and generation of a `RefMut`, if this is one.
	fn own(self) -> Option<(&'static Derived, u64)> {
		let at = self.node;
		// SAFETY: a `RefMut`'s node is a derived one, whose memory stays a node's.
		(at.addr() & OWN != 0).then(|| {
			(
				unsafe { &*at.map_addr(|at| at & !TAGS).cast::<Derived>() },
				self.epoch_and_kind,
			)
		})
	}

	/// The lender this names, unless it is a `RefMut` or an owned handle's.
	fn lend(self) -> Option<Lend> {
		let at = self.node;
		(!at.is_null() && at.addr() & OWN == 0).then_some(Lend {
			at: at.cast(),
			state: self.epoch_and_kind,
		})
	}

	/// `&*self`: a `&T` of a `RefMut`'s referent, naming the `RefMut`'s node as it stands now,
	/// so the `RefMut`'s next `&mut` use ends it, and making it ends any `&mut` lent from the
	/// `RefMut` before, as using a `RefMut` does. An owned handle's `&mut T` reborrows as its
	/// `&T`, and any other borrow is its own reborrow, as `&T` is `Copy`.
	///
	/// # Safety
	/// As [`Self::hold`]'s, for a `RefMut`.
	pub unsafe fn reborrow(self) -> Result<Ref, Status> {
		if self.is_owned() {
			return Ok(Self {
				epoch_and_kind: 0,
				..self
			});
		}
		if self.own().is_none() {
			return Ok(self);
		}
		// It reads nothing of the referent, so any thread may hold it, as a `Sync` use does.
		// SAFETY: the caller's.
		let held = unsafe { self.hold(Use::Shared { sync: true }) }?;
		Ok(Self::new(self.ptr, self.len, &[held.lends()]))
	}

	/// Whether this borrows an owned handle, `ptr`, with no lender, which a use checks as the
	/// handle.
	pub fn is_owned(self) -> bool {
		self.node.is_null()
	}

	/// Whether a use of this checks one value's own lock, as an owned handle's does: it is an
	/// owned handle's borrow, a `&T` naming the node of one `Sync` value, or a `'static` one. A
	/// use of any other may walk lenders as many as the caller made, allocate, or run the drops
	/// other threads queued to a thread its lender stays on.
	pub fn is_direct(self) -> bool {
		self.node.addr() & TAGS == 0 || self.node.addr() == Lend::STATIC.at.addr()
	}

	/// Whether this borrows an owned handle as `&mut T`, as `<T>_as_mut` makes.
	pub fn is_owned_mut(self) -> bool {
		self.is_owned() && self.epoch_and_kind & OWNED_MUT != 0
	}

	/// Hold what this borrow was lent from for a use `how` asks, then, for a `RefMut`, its own
	/// node, once every node on the way stands. A `&T` used as a `&mut T` fails with
	/// [`Status::Lent`].
	///
	/// # Safety
	/// This is a borrow Rust made, not an owned handle's, and no use races the free of a value
	/// it was lent from.
	pub unsafe fn hold(self, how: Use) -> Result<Roots, Status> {
		let (own, origin) = (self.own(), self.lend());
		let mut held = Roots::new(origin);
		if own.is_none() && how == Use::Exclusive {
			return Err(Status::Lent);
		}
		// A use of a `RefMut` itself pins a lender that is not `Sync`, and enters a `RefMut` it
		// was lent from beside uses on any thread, as `&mut T` needs only `Send`: its own node,
		// held last, keeps a referent that is not `Sync` on one thread.
		let sync = own.is_some() || how == Use::Shared { sync: true };
		// Most borrows name one value's own node, which needs no walk.
		if let Some((lend, (node, local))) = origin.and_then(|lend| Some((lend, lend.node()?))) {
			held.add(node, local, lend, sync)?;
			return match lend.stands() {
				true => Ok(held),
				false => Err(Status::Outlived),
			};
		}
		let mut walk: Few<Lend> = Few::new();
		match (own, origin) {
			(Some((node, generation)), _) => {
				let stands = || node.generation.load(Relaxed) == generation;
				let (parents, on) = node.read(stands).ok_or(Status::Outlived)?;
				if !here(on) {
					return Err(away(node));
				}
				parents.into_iter().flatten().for_each(|lend| walk.push(lend));
			}
			(None, Some(lend)) => walk.push(lend),
			(None, None) => unreachable!("an owned handle's borrow is checked as the handle"),
		}
		let mut checks: Few<Lend> = Few::new();
		while let Some(lend) = walk.pop() {
			if checks.iter().any(|seen| seen == lend) {
				continue;
			}
			checks.push(lend);
			let parents = match lender(lend) {
				Lender::Value(node, local) => {
					held.add(node, local, lend, sync)?;
					continue;
				}
				Lender::Static => continue,
				Lender::Mut(node) => {
					node.enter(lend.state, sync)?;
					held.entered.push((node, sync));
					// Entered, it stays as it lent, and so do its fields.
					node.read(|| true).map_or([None, None], |(parents, _)| parents)
				}
				Lender::Through(node) => {
					let (parents, on) = node.read(|| lend.stands()).ok_or(Status::Outlived)?;
					// A `&T` of a referent that is not `Sync` stays on its thread, though what
					// is lent from it need not.
					if on != 0 && Some(lend) == origin && !here(on) {
						return Err(away(node));
					}
					parents
				}
			};
			parents.into_iter().flatten().for_each(|lend| walk.push(lend));
		}
		if !checks.iter().all(Lend::stands) {
			return Err(Status::Outlived);
		}
		if let Some((node, generation)) = own {
			node.lock(generation, how)?;
			held.own = Some(Own { node, how, loan: None });
		}
		Ok(held)
	}
}

/// Whether a borrow staying on the thread `on`, or on any for 0, may be used here: on the
/// thread it names, or, unless it is tagged [`ITSELF`], acting as it.
fn here(on: usize) -> bool {
	match on {
		0 => true,
		itself if itself & ITSELF != 0 => itself & !ITSELF == os_thread(),
		on => on == thread() || on == os_thread(),
	}
}

/// Whether `lend` names a `&T` staying on its thread itself, as [`Roots::lends`] gives one: a
/// use of it held it on this thread, so the thread it names is this one.
fn on_itself(lend: Lend) -> bool {
	match lender(lend) {
		Lender::Through(node) => node.read(|| lend.stands()).is_some_and(|(_, on)| on & ITSELF != 0),
		_ => false,
	}
}

/// `lends`, each `&T` staying on its thread itself in place of its own lenders, as for a
/// borrow another thread may use, which so neither names that `&T`'s node nor keeps it past
/// its thread's exit.
fn unbound(lends: &[Lend]) -> Cow<'_, [Lend]> {
	if !lends.iter().any(|&lend| on_itself(lend)) {
		return Cow::Borrowed(lends);
	}
	let mut walk: Few<Lend> = Few::new();
	lends.iter().for_each(|&lend| walk.push(lend));
	let (mut seen, mut flat): (Few<Lend>, _) = (Few::new(), Vec::new());
	while let Some(lend) = walk.pop() {
		// Joins may share lenders, which a walk without this expands once per path.
		if seen.iter().any(|seen| seen == lend) {
			continue;
		}
		seen.push(lend);
		match lender(lend) {
			Lender::Through(node) => match node.read(|| lend.stands()) {
				Some((parents, on)) if on & ITSELF != 0 => {
					parents.into_iter().flatten().for_each(|lend| walk.push(lend))
				}
				// One moved on fails its use, as before.
				_ => flat.push(lend),
			},
			_ => flat.push(lend),
		}
	}
	Cow::Owned(flat)
}

/// Why a borrow staying on `node`'s thread may not be used here: it outlived that thread if
/// that thread itself exited, as a scan may free the node.
fn away(node: &Derived) -> Status {
	let slot = node.slot.load(Relaxed);
	// SAFETY: a slot is never freed; read past a free, it errs only in which refusal.
	match !slot.is_null() && unsafe { &*slot }.exited() {
		true => Status::Outlived,
		false => Status::Thread,
	}
}

/// Keep past their thread's exit the derived nodes a borrow another thread may use is lent
/// through, from `lends` up: else one staying on that thread, as a `RefMut`'s may, goes then.
fn keep(lends: &[Lend]) {
	let mut walk: Few<Lend> = Few::new();
	lends.iter().for_each(|&lend| walk.push(lend));
	while let Some(lend) = walk.pop() {
		let (Lender::Mut(node) | Lender::Through(node)) = lender(lend) else {
			continue;
		};
		// A node kept had its own lenders kept then, so each is walked once.
		if node.kept.load(Relaxed) {
			continue;
		}
		// Past a free, this keeps the node's next borrow, which only delays its reclaim.
		let Some((parents, _)) = node.read(|| lend.stands()) else {
			continue;
		};
		node.kept.store(true, Relaxed);
		parents.into_iter().flatten().for_each(|lend| walk.push(lend));
	}
}

/// One lender standing for all of `lends`: none for a `'static` borrow, the one itself, or
/// a join of them.
pub fn join(lends: &[Lend]) -> Lend {
	match parents(lends) {
		[None, _] => Lend::STATIC,
		[Some(lend), None] => lend,
		parents => derive(parents, 0),
	}
}

/// A derived node's two parents standing for `lends`, less `'static` ones and repeats: the
/// rest past the first through joins.
fn parents(lends: &[Lend]) -> [Option<Lend>; 2] {
	let mut distinct: Few<Lend> = Few::new();
	for &lend in lends {
		if lend != Lend::STATIC && !distinct.iter().any(|seen| seen == lend) {
			distinct.push(lend);
		}
	}
	let mut lends = distinct.iter();
	let (first, second) = (lends.next(), lends.next());
	match (second, lends.next()) {
		(Some(second), Some(third)) => {
			let rest = std::iter::once(third)
				.chain(lends)
				.fold(second, |joined, lend| derive([Some(joined), Some(lend)], 0));
			[first, Some(rest)]
		}
		_ => [first, second],
	}
}

/// A node a use passes through, lent from `parents` and staying on `thread` unless 0: the one
/// this thread made from the same last, while that stands, else a new one.
fn derive(parents: [Option<Lend>; 2], thread: usize) -> Lend {
	const SLOTS: usize = 64;
	thread_local!(
		static MADE: [Cell<Option<(&'static Derived, u64)>>; SLOTS] = const { [const { Cell::new(None) }; SLOTS] }
	);
	let key = (parents.iter().flatten()).fold(thread as u64, |key, lend| {
		(key ^ lend.at.addr() as u64).rotate_left(23) ^ lend.state
	});
	// Two ways a set, the last used first, so two borrows polled in turn never evict each
	// other, as an evicted node stays live until its lenders move on.
	let set = (key.wrapping_mul(0x9E37_79B9_7F4A_7C15) >> 59) as usize * 2;
	let again = MADE.try_with(|made| {
		let (first, second) = (&made[set], &made[set + 1]);
		if let Some(lend) = first
			.get()
			.and_then(|(node, generation)| node.again(generation, parents, thread))
		{
			return Some(lend);
		}
		let lend = second
			.get()
			.and_then(|(node, generation)| node.again(generation, parents, thread))?;
		second.swap(first);
		Some(lend)
	});
	if let Ok(Some(lend)) = again {
		return lend;
	}
	let Made { node, generation, lend } = Derived::make(parents, thread);
	let _ = MADE.try_with(|made| {
		made[set + 1].set(made[set].get());
		made[set].set(Some((node, generation)));
	});
	lend
}

/// This thread's home node, which a `&T` of a value that is not `Sync` with no lender names,
/// and which a scan frees once its thread exits.
fn home() -> Lend {
	let on = os_thread() | ITSELF;
	thread_local!(static HOME: Cell<Option<(&'static Derived, u64)>> = const { Cell::new(None) });
	let again = HOME
		.with(|home| home.get())
		.and_then(|(node, generation)| node.again(generation, [None, None], on));
	again.unwrap_or_else(|| {
		let Made { node, generation, lend } = Derived::make([None, None], on);
		HOME.with(|home| home.set(Some((node, generation))));
		lend
	})
}

/// How many derived nodes the pool has made, which a test reads to see it reclaim them.
#[cfg(test)]
pub fn made() -> usize {
	pool().chunks.len() * BATCH
}
