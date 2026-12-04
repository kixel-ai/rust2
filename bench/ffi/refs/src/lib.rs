//! A model of runtime-checked `Ref<T>` (`&T`), `RefMut<T>` (`&mut T`), and lazy borrowing
//! iterators for rust2-ffi, which [bench/ffi/refs.md](../../refs.md) reports on.
//!
//! Every lender, an owned handle or a `RefMut`, is a node in a slab: a borrow lock (the
//! runtime's own `borrow.rs`) and a state word, its epoch shifted left by one beside a
//! `LENT_MUT` bit. A `Ref` or `RefMut` is a plain value the binding copies freely, with no
//! free and no lock held between calls: a pointer and the `(slot, epoch, kind)` of each
//! lender its lifetime names. Each use locks the lenders' roots for the call (shared, or
//! on one thread for a value that is not `Sync`, or exclusively through a `RefMut`) and
//! checks every lender's epoch up the chain. Rust's NLL rules then fall out of when the
//! epoch moves:
//!
//! - a `&mut self` use of a lender bumps its epoch, ending every borrow lent from it;
//! - lending a `&mut` from it bumps it and sets `LENT_MUT`, and the next direct `&self`
//!   use bumps it again, ending the `&mut` loan as using the lender ends it in Rust;
//! - a use *through* a `RefMut` moves only the `RefMut`'s own node, so its own lender's
//!   other loans, such as `iter_mut`'s earlier items, stay valid.
//!
//! A derived `Ref` flattens its lenders through the `Ref`s it came from, as `&T` is `Copy`,
//! so dropping an intermediate one never ends it; a `RefMut` reborrowed from another names
//! that one, as Rust's reborrow does.
//!
//! Nodes are never reused here, so no read of a node's immutable lender lists races a
//! reuse; the report describes reclaiming them.

use std::cell::UnsafeCell;
use std::marker::PhantomData;
use std::sync::OnceLock;
use std::sync::atomic::{AtomicU32, AtomicU64, AtomicUsize, Ordering};

mod atomic {
	pub use std::sync::atomic::*;
}

fn relax(spins: &mut u32) {
	*spins += 1;
	match *spins < 64 {
		true => std::hint::spin_loop(),
		false => std::thread::yield_now(),
	}
}

/// Why a use failed, as the runtime's `Status` says.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Status {
	/// The value moved out or was closed.
	Moved,
	/// Another use holds it exclusively.
	Exclusive,
	/// Another use holds it shared, where this one wants it exclusively.
	Borrowed,
	/// Another thread holds a value that is not `Sync`.
	Thread,
	/// A lender was since changed, lent mutably again, used past a `&mut` loan, or closed.
	Outlived,
}

#[path = "../../../../ffi/runtime/std/borrow.rs"]
#[allow(dead_code, reason = "the model uses the count and the local borrow, not the table")]
mod borrow;

use borrow::{Borrow, EXCLUSIVE, TAKEN, Table};

static SLOTS: [AtomicUsize; 64 * 64] = [const { AtomicUsize::new(0) }; 64 * 64];
static TABLE: Table<'static> = Table::new(&SLOTS, 64);

/// This thread's id for a local borrow: the address of a thread local.
fn thread() -> usize {
	thread_local!(static ID: u8 = const { 0 });
	ID.with(|id| std::ptr::from_ref(id) as usize)
}

const LENT_MUT: u64 = 1;

/// How a borrow holds its lender, as the parameter it was lent through did.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
	/// `&'a T`: valid while the lender's epoch stands.
	Shared,
	/// `&'a mut T`: valid while the lender's epoch stands with `LENT_MUT` set.
	Mut,
}

#[derive(Clone, Copy, Debug)]
pub struct Lend {
	slot: Slot,
	kind: Kind,
	epoch: u64,
}

impl Lend {
	#[inline(always)]
	fn valid(self) -> bool {
		let node = node(self.slot);
		let state = node.state.load(Ordering::Acquire);
		let ok = match self.kind {
			Kind::Shared => state >> 1 == self.epoch,
			Kind::Mut => state == (self.epoch << 1 | LENT_MUT),
		};
		ok && node.stands()
	}
}

/// Inline lenders a value carries: past this many, a join node stands for them all.
const INLINE: usize = 2;

/// The lenders a borrow's lifetime names, deduplicated.
#[derive(Clone, Copy, Debug)]
pub struct Lends {
	len: u8,
	items: [Lend; INLINE],
}

const NO_LEND: Lend = Lend {
	slot: std::ptr::null(),
	kind: Kind::Shared,
	epoch: 0,
};

impl Lends {
	pub const NONE: Self = Self {
		len: 0,
		items: [NO_LEND; INLINE],
	};

	fn one(lend: Lend) -> Self {
		let mut lends = Self::NONE;
		lends.items[0] = lend;
		lends.len = 1;
		lends
	}

	fn iter(&self) -> impl Iterator<Item = Lend> + '_ {
		self.items[..self.len as usize].iter().copied()
	}

	/// The union of two borrows' lenders, as a borrow whose lifetime both name holds.
	fn union(self, other: Self) -> Self {
		let mut all: Vec<Lend> = self.iter().collect();
		for lend in other.iter() {
			if !all
				.iter()
				.any(|l| l.slot == lend.slot && l.kind == lend.kind && l.epoch == lend.epoch)
			{
				all.push(lend);
			}
		}
		if all.len() <= INLINE {
			let mut lends = Self::NONE;
			lends.items[..all.len()].copy_from_slice(&all);
			lends.len = all.len() as u8;
			return lends;
		}
		// A join: a node whose only state is its lenders', never bumped itself.
		let roots = roots_of(&all);
		let slot = alloc(|_| Node::new(true, Lends::NONE, all, roots));
		Self::one(Lend {
			slot,
			kind: Kind::Shared,
			epoch: 0,
		})
	}

	#[inline(always)]
	fn valid(&self) -> bool {
		self.iter().all(Lend::valid)
	}

	fn mutable(&self) -> bool {
		self.iter().any(|lend| lend.kind == Kind::Mut)
	}
}

/// The roots a use of a borrow locks, inline.
#[derive(Clone, Copy, Debug)]
struct Roots {
	len: u8,
	slots: [Slot; HELD],
}

impl Roots {
	fn one(slot: Slot) -> Self {
		let mut roots = Self {
			len: 0,
			slots: [std::ptr::null(); HELD],
		};
		roots.push(slot);
		roots
	}

	fn as_slice(&self) -> &[Slot] {
		&self.slots[..self.len as usize]
	}

	fn push(&mut self, slot: Slot) {
		if !self.as_slice().contains(&slot) {
			assert!((self.len as usize) < HELD, "the model holds at most {HELD} roots a use");
			self.slots[self.len as usize] = slot;
			self.len += 1;
		}
	}
}

fn roots_of(lends: &[Lend]) -> Roots {
	let mut roots = Roots {
		len: 0,
		slots: [std::ptr::null(); HELD],
	};
	for lend in lends {
		for &root in node(lend.slot).roots.as_slice() {
			roots.push(root);
		}
	}
	roots
}

/// A lender: a root handle, a `RefMut`, or a join of several.
struct Node {
	borrow: Borrow,
	/// This thread's count of local borrows, for a value that is not `Sync`.
	depth: UnsafeCell<usize>,
	/// The epoch, shifted left by one, beside `LENT_MUT`.
	state: AtomicU64,
	/// Whether a shared borrow may cross threads, or stays on one at a time.
	sync: bool,
	/// What this was lent from, which must stand for this to: never changes.
	parents: Lends,
	/// A join's lenders past the inline ones: never changes.
	joined: Vec<Lend>,
	/// The handles a use of this locks: a root names itself. Never changes.
	roots: Roots,
}

// SAFETY: `depth` is touched only by the thread a local borrow names in `borrow`.
unsafe impl Sync for Node {}

impl Node {
	fn new(sync: bool, parents: Lends, joined: Vec<Lend>, roots: Roots) -> Self {
		Self {
			borrow: Borrow::new(0),
			depth: UnsafeCell::new(0),
			state: AtomicU64::new(0),
			sync,
			parents,
			joined,
			roots,
		}
	}

	/// Whether everything this was lent from stands.
	#[inline(always)]
	fn stands(&self) -> bool {
		self.parents.valid() && self.joined.iter().all(|lend| lend.valid())
	}

	/// End every borrow lent from this, as a `&mut self` use does.
	#[inline(always)]
	fn bump(&self, lent_mut: bool) -> u64 {
		let epoch = (self.state.load(Ordering::Relaxed) >> 1) + 1;
		self.state
			.store(epoch << 1 | if lent_mut { LENT_MUT } else { 0 }, Ordering::Release);
		epoch
	}

	/// A direct `&self` use: ends a `&mut` loan, as using the lender ends it under NLL. Shared
	/// uses may race, so the first to see the bit takes it.
	#[inline(always)]
	fn touch(&self) -> u64 {
		let state = self.state.load(Ordering::Acquire);
		if state & LENT_MUT == 0 {
			return state >> 1;
		}
		let next = ((state >> 1) + 1) << 1;
		match self
			.state
			.compare_exchange(state, next, Ordering::AcqRel, Ordering::Acquire)
		{
			Ok(_) => next >> 1,
			Err(now) => now >> 1,
		}
	}

	fn epoch(&self) -> u64 {
		self.state.load(Ordering::Acquire) >> 1
	}
}

/// A node's address: the slab never returns its memory to the allocator, so the address
/// stays a node's, and the epoch says whose.
type Slot = *const Node;

const CHUNK: usize = 1 << 12;
const CHUNKS: usize = 1 << 12;

type Chunk = Box<[UnsafeCell<std::mem::MaybeUninit<Node>>]>;

struct Slab {
	chunks: Box<[OnceLock<Chunk>]>,
	next: AtomicU32,
}

// SAFETY: each node is written once, by the allocation that hands its slot out.
unsafe impl Sync for Slab {}
// SAFETY: as above.
unsafe impl Send for Slab {}

fn slab() -> &'static Slab {
	static SLAB: OnceLock<Slab> = OnceLock::new();
	SLAB.get_or_init(|| Slab {
		chunks: (0..CHUNKS).map(|_| OnceLock::new()).collect(),
		next: AtomicU32::new(0),
	})
}

fn alloc(make: impl FnOnce(Slot) -> Node) -> Slot {
	let slab = slab();
	let index = slab.next.fetch_add(1, Ordering::Relaxed) as usize;
	let chunk = slab.chunks[index / CHUNK].get_or_init(|| {
		(0..CHUNK)
			.map(|_| UnsafeCell::new(std::mem::MaybeUninit::uninit()))
			.collect()
	});
	let slot: *mut Node = chunk[index % CHUNK].get().cast();
	// SAFETY: this allocation alone hands out `index`, and its node is published by the
	// value that carries its address.
	unsafe { slot.write(make(slot)) };
	slot
}

/// The number of nodes allocated so far.
pub fn nodes() -> u32 {
	slab().next.load(Ordering::Relaxed)
}

#[inline(always)]
fn node(slot: Slot) -> &'static Node {
	// SAFETY: every slot a value carries came from `alloc`, whose memory is never freed.
	unsafe { &*slot }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Mode {
	Shared,
	Exclusive,
}

#[derive(Clone, Copy)]
enum How {
	Count,
	Local,
	Exclusive,
}

const HELD: usize = 4;

/// Roots a use holds, released when it drops: one, the common case, in two words.
pub enum Held {
	One(#[allow(dead_code, reason = "held for its drop")] One),
	Many(#[allow(dead_code, reason = "held for its drop")] Many),
}

impl Held {
	#[inline(always)]
	fn lock(roots: &[Slot], mode: Mode) -> Result<Self, Status> {
		match roots {
			[root] => One::hold(*root, mode).map(Self::One),
			roots => Many::lock(roots, mode).map(Self::Many),
		}
	}

	#[inline(always)]
	fn lends(lends: &Lends, mode: Mode) -> Result<Self, Status> {
		match One::sole(lends) {
			Some(root) => One::hold(root, mode).map(Self::One),
			None => Many::lends(lends, mode).map(Self::Many),
		}
	}
}

pub struct Many {
	len: usize,
	roots: [(Slot, How); HELD],
}

impl Many {
	const NONE: Self = Self {
		len: 0,
		roots: [(std::ptr::null(), How::Count); HELD],
	};

	#[inline(always)]
	fn lock(roots: &[Slot], mode: Mode) -> Result<Self, Status> {
		let mut held = Self::NONE;
		for &root in roots {
			held.add(root, mode)?;
		}
		Ok(held)
	}

	/// Lock the roots of every lender in `lends`, without allocating.
	#[inline(always)]
	fn lends(lends: &Lends, mode: Mode) -> Result<Self, Status> {
		let mut held = Self::NONE;
		for lend in lends.iter() {
			for &root in node(lend.slot).roots.as_slice() {
				held.add(root, mode)?;
			}
		}
		Ok(held)
	}

	#[inline(always)]
	fn add(&mut self, root: Slot, mode: Mode) -> Result<(), Status> {
		if self.roots[..self.len].iter().any(|&(held, _)| held == root) {
			return Ok(());
		}
		let how = hold(node(root), mode).map_err(|status| match status {
			Status::Moved => Status::Outlived,
			status => status,
		})?;
		self.roots[self.len] = (root, how);
		self.len += 1;
		Ok(())
	}
}

impl Drop for Many {
	#[inline(always)]
	fn drop(&mut self) {
		for &(root, how) in self.roots[..self.len].iter().rev() {
			release(node(root), how);
		}
	}
}

#[inline(always)]
fn release(node: &Node, how: How) {
	match how {
		How::Count => node.borrow.unshare(&TABLE, 0, false),
		How::Exclusive => node.borrow.set(0),
		How::Local => {
			// SAFETY: this thread holds the local borrow.
			let depth = unsafe { &mut *node.depth.get() };
			*depth -= 1;
			if *depth == 0 {
				node.borrow.set(0);
			}
		}
	}
}

/// One root held, the common case, in two words: as today's runtime's `Ticket` is one.
pub struct One {
	node: &'static Node,
	how: How,
}

impl One {
	#[inline(always)]
	fn hold(slot: Slot, mode: Mode) -> Result<Self, Status> {
		let node = node(slot);
		let how = hold(node, mode).map_err(|status| match status {
			Status::Moved => Status::Outlived,
			status => status,
		})?;
		Ok(Self { node, how })
	}

	/// The sole root of `lends`, if one: what most borrows have.
	#[inline(always)]
	fn sole(lends: &Lends) -> Option<Slot> {
		match lends.len {
			1 => {
				let roots = &node(lends.items[0].slot).roots;
				(roots.len == 1).then(|| roots.slots[0])
			}
			_ => None,
		}
	}
}

impl Drop for One {
	#[inline(always)]
	fn drop(&mut self) {
		release(self.node, self.how);
	}
}

#[inline(always)]
fn hold(node: &Node, mode: Mode) -> Result<How, Status> {
	match mode {
		Mode::Exclusive => node.borrow.take(&TABLE, EXCLUSIVE).map(|()| How::Exclusive),
		Mode::Shared if node.sync => node.borrow.share(None, || 0).map(|_| How::Count),
		Mode::Shared => {
			node.borrow.local(thread())?;
			// SAFETY: this thread holds the local borrow.
			unsafe { *node.depth.get() += 1 };
			Ok(How::Local)
		}
	}
}

/// An owned handle: what a binding holds for an object today.
pub struct Obj<T> {
	slot: Slot,
	value: *mut T,
	_value: PhantomData<T>,
}

impl<T> Clone for Obj<T> {
	fn clone(&self) -> Self {
		*self
	}
}
impl<T> Copy for Obj<T> {}

// SAFETY: a model of a binding's handle, which any thread may use as the lock allows.
unsafe impl<T: Send> Send for Obj<T> {}
// SAFETY: as above.
unsafe impl<T: Send> Sync for Obj<T> {}

impl<T> Obj<T> {
	/// A handle owning `value`, which a shared borrow holds on one thread at a time unless
	/// `sync`.
	pub fn new(value: T, sync: bool) -> Self {
		let slot = alloc(|slot| Node::new(sync, Lends::NONE, Vec::new(), Roots::one(slot)));
		Self {
			slot,
			value: Box::into_raw(Box::new(value)),
			_value: PhantomData,
		}
	}

	/// A `&self` call.
	#[inline(always)]
	pub fn with<R>(&self, f: impl FnOnce(&T) -> R) -> Result<R, Status> {
		let _held = One::hold(self.slot, Mode::Shared)?;
		node(self.slot).touch();
		// SAFETY: the shared borrow is held.
		Ok(f(unsafe { &*self.value }))
	}

	/// A `&mut self` call.
	#[inline(always)]
	pub fn with_mut<R>(&self, f: impl FnOnce(&mut T) -> R) -> Result<R, Status> {
		let _held = One::hold(self.slot, Mode::Exclusive)?;
		node(self.slot).bump(false);
		// SAFETY: the exclusive borrow is held.
		Ok(f(unsafe { &mut *self.value }))
	}

	/// Drop the value: ends every borrow lent from it.
	pub fn close(&self) -> Result<(), Status> {
		let node = node(self.slot);
		match node.borrow.take(&TABLE, TAKEN) {
			Ok(()) => {}
			Err(Status::Moved) => return Ok(()),
			Err(status) => return Err(status),
		}
		node.bump(false);
		// SAFETY: TAKEN excludes every other access, and the value is dropped once.
		drop(unsafe { Box::from_raw(self.value) });
		Ok(())
	}

	pub fn epoch(&self) -> u64 {
		node(self.slot).epoch()
	}
}

/// What a call borrowing a value shared takes: the held roots, the value, and the
/// lenders of a borrow it returns.
pub trait Lender<T: ?Sized> {
	fn share(&self) -> Result<(Held, *const T, Lends), Status>;
}

/// What a call borrowing a value mutably takes, as [`Lender`] does.
pub trait LenderMut<T: ?Sized> {
	fn share_mut(&self) -> Result<(Held, *mut T, Lends), Status>;
}

impl<T> Lender<T> for Obj<T> {
	#[inline(always)]
	fn share(&self) -> Result<(Held, *const T, Lends), Status> {
		let held = Held::lock(&[self.slot], Mode::Shared)?;
		let epoch = node(self.slot).touch();
		let lend = Lend {
			slot: self.slot,
			kind: Kind::Shared,
			epoch,
		};
		Ok((held, self.value, Lends::one(lend)))
	}
}

impl<T> LenderMut<T> for Obj<T> {
	#[inline(always)]
	fn share_mut(&self) -> Result<(Held, *mut T, Lends), Status> {
		let held = Held::lock(&[self.slot], Mode::Exclusive)?;
		let epoch = node(self.slot).bump(true);
		let lend = Lend {
			slot: self.slot,
			kind: Kind::Mut,
			epoch,
		};
		Ok((held, self.value, Lends::one(lend)))
	}
}

/// `&T`, checked on each use: a value the binding copies, with nothing to free.
pub struct Ref<T: ?Sized> {
	ptr: *const T,
	lends: Lends,
}

impl<T: ?Sized> Clone for Ref<T> {
	fn clone(&self) -> Self {
		*self
	}
}
impl<T: ?Sized> Copy for Ref<T> {}

// SAFETY: every use checks its lenders' locks, which hold a value that is not `Sync` on
// one thread at a time.
unsafe impl<T: ?Sized> Send for Ref<T> {}
// SAFETY: as above.
unsafe impl<T: ?Sized> Sync for Ref<T> {}

impl<T: ?Sized> Ref<T> {
	/// A `&self` call on the referent.
	#[inline(always)]
	pub fn with<R>(&self, f: impl FnOnce(&T) -> R) -> Result<R, Status> {
		if let Some(root) = One::sole(&self.lends) {
			let _held = One::hold(root, Mode::Shared)?;
			if !self.lends.valid() {
				return Err(Status::Outlived);
			}
			// SAFETY: the lender is held and stands, so the referent does.
			return Ok(f(unsafe { &*self.ptr }));
		}
		let (_held, value, _) = self.share()?;
		// SAFETY: every lender is held and stands, so the referent does.
		Ok(f(unsafe { &*value }))
	}

	pub fn lenders(&self) -> usize {
		self.lends.len as usize
	}
}

impl<T: ?Sized> Lender<T> for Ref<T> {
	#[inline(always)]
	fn share(&self) -> Result<(Held, *const T, Lends), Status> {
		let held = Held::lends(&self.lends, Mode::Shared)?;
		if !self.lends.valid() {
			return Err(Status::Outlived);
		}
		Ok((held, self.ptr, self.lends))
	}
}

/// `&mut T`, checked on each use: a value too, naming a node of its own for what is
/// reborrowed from it.
pub struct RefMut<T: ?Sized> {
	ptr: *mut T,
	slot: Slot,
}

impl<T: ?Sized> Clone for RefMut<T> {
	fn clone(&self) -> Self {
		*self
	}
}
impl<T: ?Sized> Copy for RefMut<T> {}

// SAFETY: `&mut T` is `Send` where `T` is, and each use holds its roots exclusively.
unsafe impl<T: ?Sized + Send> Send for RefMut<T> {}
// SAFETY: as above.
unsafe impl<T: ?Sized + Send> Sync for RefMut<T> {}

impl<T: ?Sized> RefMut<T> {
	fn new(ptr: *mut T, lends: Lends) -> Self {
		let mut roots = roots_of(&[]);
		for lend in lends.iter() {
			for &root in node(lend.slot).roots.as_slice() {
				roots.push(root);
			}
		}
		let slot = alloc(|_| Node::new(true, lends, Vec::new(), roots));
		Self { ptr, slot }
	}

	#[inline(always)]
	fn lock(&self, mode: Mode) -> Result<Held, Status> {
		let node = node(self.slot);
		let held = Held::lock(node.roots.as_slice(), mode)?;
		if !node.stands() {
			return Err(Status::Outlived);
		}
		Ok(held)
	}

	/// A `&self` call on the referent: ends a `&mut` reborrowed from this.
	#[inline(always)]
	pub fn with<R>(&self, f: impl FnOnce(&T) -> R) -> Result<R, Status> {
		let _held = self.lock(Mode::Shared)?;
		node(self.slot).touch();
		// SAFETY: the roots are held and every lender stands.
		Ok(f(unsafe { &*self.ptr }))
	}

	/// A `&mut self` call on the referent: ends every borrow reborrowed from this.
	#[inline(always)]
	pub fn with_mut<R>(&self, f: impl FnOnce(&mut T) -> R) -> Result<R, Status> {
		let node = node(self.slot);
		if node.roots.len == 1 {
			let _held = One::hold(node.roots.slots[0], Mode::Exclusive)?;
			if !node.stands() {
				return Err(Status::Outlived);
			}
			node.bump(false);
			// SAFETY: the root is held exclusively and every lender stands.
			return Ok(f(unsafe { &mut *self.ptr }));
		}
		let _held = self.lock(Mode::Exclusive)?;
		node.bump(false);
		// SAFETY: the roots are held exclusively and every lender stands.
		Ok(f(unsafe { &mut *self.ptr }))
	}
}

impl<T: ?Sized> Lender<T> for RefMut<T> {
	#[inline(always)]
	fn share(&self) -> Result<(Held, *const T, Lends), Status> {
		// Shared, so two `RefMut`s lent together, as `iter_mut`'s items are, each read at
		// once; a `&mut` use of either holds them exclusively.
		let held = self.lock(Mode::Shared)?;
		let epoch = node(self.slot).touch();
		let lend = Lend {
			slot: self.slot,
			kind: Kind::Shared,
			epoch,
		};
		Ok((held, self.ptr, Lends::one(lend)))
	}
}

impl<T: ?Sized> LenderMut<T> for RefMut<T> {
	#[inline(always)]
	fn share_mut(&self) -> Result<(Held, *mut T, Lends), Status> {
		let held = self.lock(Mode::Exclusive)?;
		let epoch = node(self.slot).bump(true);
		let lend = Lend {
			slot: self.slot,
			kind: Kind::Mut,
			epoch,
		};
		Ok((held, self.ptr, Lends::one(lend)))
	}
}

/// The glue of `fn f<'a>(&'a A) -> &'a C`. `f` stands in for the export, whose lifetime
/// the glue erases as it does today.
pub fn lend<A: ?Sized + 'static, C: ?Sized + 'static>(
	a: &impl Lender<A>,
	f: impl FnOnce(&'static A) -> &'static C,
) -> Result<Ref<C>, Status> {
	let (_held, a, lends) = a.share()?;
	// SAFETY: held for the call; the result lives while its lenders stand.
	let ptr = f(unsafe { &*a });
	Ok(Ref { ptr, lends })
}

/// The glue of `fn f<'a>(&'a A, &'a B) -> &'a C`.
pub fn lend2<A: ?Sized + 'static, B: ?Sized + 'static, C: ?Sized + 'static>(
	a: &impl Lender<A>,
	b: &impl Lender<B>,
	f: impl FnOnce(&'static A, &'static B) -> &'static C,
) -> Result<Ref<C>, Status> {
	let (_a, pa, la) = a.share()?;
	let (_b, pb, lb) = b.share()?;
	// SAFETY: as in `lend`.
	let ptr = f(unsafe { &*pa }, unsafe { &*pb });
	Ok(Ref {
		ptr,
		lends: la.union(lb),
	})
}

/// The glue of `fn f<'a>(&'a mut A) -> &'a mut C`.
pub fn lend_mut<A: ?Sized + 'static, C: ?Sized + 'static>(
	a: &impl LenderMut<A>,
	f: impl FnOnce(&'static mut A) -> &'static mut C,
) -> Result<RefMut<C>, Status> {
	let (_held, a, lends) = a.share_mut()?;
	// SAFETY: held exclusively for the call; the result lives while its lenders stand.
	let ptr = f(unsafe { &mut *a });
	Ok(RefMut::new(ptr, lends))
}

/// The glue of `fn f<'a>(&'a mut A) -> &'a C`: the `&mut` loan lasts as long as the result.
pub fn lend_mut_shared<A: ?Sized + 'static, C: ?Sized + 'static>(
	a: &impl LenderMut<A>,
	f: impl FnOnce(&'static mut A) -> &'static C,
) -> Result<Ref<C>, Status> {
	let (_held, a, lends) = a.share_mut()?;
	// SAFETY: as in `lend_mut`.
	let ptr = f(unsafe { &mut *a });
	Ok(Ref { ptr, lends })
}

/// A borrowing struct returned by value, such as an iterator or a guard, behind an owned
/// handle: `lends` are what the struct holds, and `item` the lenders of the lifetime its
/// items borrow. A struct with drop glue holds its lenders for its whole life, so its
/// `Drop` never meets a changed or freed lender; one without holds them only per call.
pub struct Borrowing<I> {
	obj: Obj<I>,
	lends: Lends,
	item: Lends,
	life: Option<Held>,
}

// SAFETY: the model takes the struct to be `Send` modulo its lenders (refs.md): the
// generator proves that, or homes the handle to a thread.
unsafe impl<I> Send for Borrowing<I> {}
// SAFETY: every call locks the handle's own node.
unsafe impl<I> Sync for Borrowing<I> {}

impl<I> Borrowing<I> {
	/// The glue returning what `make` makes, which holds what `lends` names and lends its
	/// items from what `item` names, while the call holds `call`. A struct with drop glue
	/// takes its life lock before it is made, holding a lender that is not `Sync`
	/// exclusively, so its holder may move and drop on any thread.
	fn new<C>(call: C, make: impl FnOnce() -> I, lends: Lends, item: Lends) -> Result<Self, Status> {
		let life = match std::mem::needs_drop::<I>() {
			false => None,
			true => {
				drop(call);
				let exclusive = lends.mutable()
					|| lends
						.iter()
						.any(|lend| node(lend.slot).roots.as_slice().iter().any(|&root| !node(root).sync));
				let mode = if exclusive { Mode::Exclusive } else { Mode::Shared };
				let life = Held::lends(&lends, mode)?;
				if !lends.valid() {
					return Err(Status::Outlived);
				}
				Some(life)
			}
		};
		Ok(Self {
			obj: Obj::new(make(), true),
			lends,
			item,
			life,
		})
	}

	/// A `&mut self` call on the struct, holding its lenders unless its life does.
	#[inline(always)]
	pub fn with_mut<R>(&self, f: impl FnOnce(&mut I) -> R) -> Result<R, Status> {
		if let (None, Some(root)) = (&self.life, One::sole(&self.lends)) {
			let mode = if self.lends.mutable() {
				Mode::Exclusive
			} else {
				Mode::Shared
			};
			let _lender = One::hold(root, mode)?;
			if !self.lends.valid() {
				return Err(Status::Outlived);
			}
			return self.obj.with_mut(f);
		}
		let _lenders = match self.life {
			Some(_) => None,
			None => {
				let mode = if self.lends.mutable() {
					Mode::Exclusive
				} else {
					Mode::Shared
				};
				let held = Held::lends(&self.lends, mode)?;
				if !self.lends.valid() {
					return Err(Status::Outlived);
				}
				Some(held)
			}
		};
		self.obj.with_mut(f)
	}

	/// Drop the struct, then let go of its lenders.
	pub fn close(mut self) -> Result<(), Status> {
		self.obj.close()?;
		drop(self.life.take());
		Ok(())
	}
}

impl<I: Iterator> Borrowing<I> {
	/// `next()` moving an owned item out.
	pub fn next(&self) -> Result<Option<I::Item>, Status> {
		self.with_mut(Iterator::next)
	}
}

impl<T: ?Sized + 'static, I: Iterator<Item = &'static T>> Borrowing<I> {
	/// `next()` lending a `&'a T` item from the lenders its lifetime names.
	pub fn next_ref(&self) -> Result<Option<Ref<T>>, Status> {
		let item = self.item;
		Ok(self.next()?.map(|ptr| Ref { ptr, lends: item }))
	}
}

/// `next()` lending a `&'a mut T` item.
pub fn next_mut<T: ?Sized + 'static, I: Iterator<Item = &'static mut T>>(
	iter: &Borrowing<I>,
) -> Result<Option<RefMut<T>>, Status> {
	let item = iter.item;
	Ok(iter.next()?.map(|ptr| RefMut::new(ptr, item)))
}

/// The glue of `fn f<'a>(&'a A) -> I<'a>`, an iterator or a guard.
pub fn borrowing<A: 'static, I>(a: &impl Lender<A>, f: impl FnOnce(&'static A) -> I) -> Result<Borrowing<I>, Status> {
	let (held, a, lends) = a.share()?;
	// SAFETY: as in `lend`; the struct holds its lenders as `Borrowing::new` says.
	Borrowing::new(held, || f(unsafe { &*a }), lends, lends)
}

/// The glue of `fn f<'a>(&'a mut A) -> I<'a>`, such as `iter_mut`.
pub fn borrowing_mut<A: 'static, I>(
	a: &impl LenderMut<A>,
	f: impl FnOnce(&'static mut A) -> I,
) -> Result<Borrowing<I>, Status> {
	let (held, a, lends) = a.share_mut()?;
	// SAFETY: as in `lend_mut`.
	Borrowing::new(held, || f(unsafe { &mut *a }), lends, lends)
}

/// The glue of `fn f<'a, 'b>(&'a R, &'b E) -> I<'a, 'b>` yielding `&'b` items: the
/// iterator holds both lenders, and its items only `E`'s.
pub fn borrowing2<R: 'static, E: 'static, I>(
	r: &impl Lender<R>,
	e: &impl Lender<E>,
	f: impl FnOnce(&'static R, &'static E) -> I,
) -> Result<Borrowing<I>, Status> {
	let (held_r, pr, lr) = r.share()?;
	let (held_e, pe, le) = e.share()?;
	// SAFETY: as in `lend2`.
	Borrowing::new(
		(held_r, held_e),
		|| f(unsafe { &*pr }, unsafe { &*pe }),
		lr.union(le),
		le,
	)
}

#[cfg(test)]
mod tests;
