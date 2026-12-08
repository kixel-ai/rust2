//! `Ref` and `RefMut` as the runtime, `runtime/std/refs.rs`, checks them: each test runs a
//! binding's sequence of calls through the glue's steps and checks the runtime accepts what
//! Rust's borrow checker accepts and fails, with `Outlived` or a lock's status, where it
//! refuses. The Rust program each mirrors is in its comment.

#[path = "../runtime/std/lib.rs"]
#[allow(dead_code, unused_imports, reason = "the test drives the borrows alone")]
#[allow(
	clippy::all,
	unexpected_cfgs,
	reason = "the runtime is linted, and its features declared, as the glue's crate"
)]
mod rt;

use rt::{Object, Ref, Status, Use};
use std::cell::Cell;
use std::ffi::c_void;

const WHAT: &str = "refs";

#[derive(Clone, Debug, PartialEq)]
struct Entry {
	name: String,
	id: u32,
}

/// `!Clone`, so only a lend or a move can hand it out.
#[derive(Debug, PartialEq)]
struct NonClone(u32);

struct Source {
	entries: Vec<Entry>,
	other: Entry,
	keys: Vec<NonClone>,
}

type Src = Object<Source>;

/// An owned handle, as a binding holds one.
#[derive(Clone, Copy)]
struct Handle(*const c_void);

fn source() -> Handle {
	let entries = (0..4)
		.map(|id| Entry {
			name: format!("e{id}"),
			id,
		})
		.collect();
	Handle(Src::new(Source {
		entries,
		other: Entry {
			name: "other".into(),
			id: 99,
		},
		keys: vec![NonClone(1), NonClone(2)],
	}))
}

impl Handle {
	/// A `&self` call.
	fn with<R>(self, f: impl FnOnce(&Source) -> R) -> Result<R, Status> {
		// SAFETY: each handle stays live for the test.
		let source = unsafe { Src::borrow(self.0, WHAT) }?;
		Ok(f(&source))
	}

	/// A `&mut self` call.
	fn with_mut<R>(self, f: impl FnOnce(&mut Source) -> R) -> Result<R, Status> {
		// SAFETY: as above.
		let mut source = unsafe { Src::borrow_mut(self.0, WHAT) }?;
		Ok(f(&mut source))
	}

	/// A close, which drops the value.
	fn close(self) -> Result<(), Status> {
		// SAFETY: as above.
		unsafe { Src::close(self.0, WHAT, None::<fn()>) }
	}

	/// The glue of `fn f<'a>(&'a self) -> &'a C`.
	fn lend<C>(self, f: impl FnOnce(&Source) -> &C) -> Result<Ref, Status> {
		// SAFETY: as above.
		let source = unsafe { Src::borrow(self.0, WHAT) }?;
		let ptr: *const C = f(&source);
		Ok(Ref::new(ptr.cast(), 0, &[source.lends()]))
	}

	/// The glue of `fn f<'a>(&'a self) -> &'a str`.
	fn lend_str(self, f: impl FnOnce(&Source) -> &str) -> Result<Ref, Status> {
		// SAFETY: as above.
		let source = unsafe { Src::borrow(self.0, WHAT) }?;
		let text = f(&source);
		Ok(Ref::new(text.as_ptr().cast(), text.len(), &[source.lends()]))
	}

	/// The glue of `fn f<'a>(&'a mut self) -> &'a mut C`.
	fn lend_mut<C>(self, f: impl FnOnce(&mut Source) -> &mut C) -> Result<Ref, Status> {
		// SAFETY: as above.
		let mut source = unsafe { Src::borrow_mut(self.0, WHAT) }?;
		let ptr: *mut C = f(&mut source);
		Ok(Ref::new_mut(ptr.cast_const().cast(), 0, &[source.lends_mut(false)]))
	}

	/// The glue of `fn f<'a>(&'a mut self) -> &'a C`: the `&mut` loan lasts as long as the
	/// shared result.
	fn lend_mut_shared<C>(self, f: impl FnOnce(&mut Source) -> &C) -> Result<Ref, Status> {
		// SAFETY: as above.
		let mut source = unsafe { Src::borrow_mut(self.0, WHAT) }?;
		let ptr: *const C = f(&mut source);
		Ok(Ref::new(ptr.cast(), 0, &[source.lends_mut(false)]))
	}
}

/// A `&self` call on a `Ref`'s or a `RefMut`'s referent, a `T`, which is `Sync` if `sync`.
fn with<T, R>(r: Ref, sync: bool, f: impl FnOnce(&T) -> R) -> Result<R, Status> {
	// SAFETY: no handle a test lends from is freed, and the borrow's referent is a `T`.
	let _held = unsafe { r.hold(Use::Shared { sync }) }?;
	Ok(f(unsafe { &*r.ptr.cast::<T>() }))
}

/// A `&mut self` call through a `RefMut`.
fn with_mut<T, R>(r: Ref, f: impl FnOnce(&mut T) -> R) -> Result<R, Status> {
	// SAFETY: as in `with`; an exclusive use holds the roots exclusively.
	let _held = unsafe { r.hold(Use::Exclusive) }?;
	Ok(f(unsafe { &mut *r.ptr.cast::<T>().cast_mut() }))
}

/// The glue of `fn f<'a>(&'a T) -> &'a C` on a `Ref` or a `RefMut`.
fn lend<T, C>(r: Ref, f: impl FnOnce(&T) -> &C) -> Result<Ref, Status> {
	// SAFETY: as in `with`.
	let _held = unsafe { r.hold(Use::Shared { sync: true }) }?;
	let ptr: *const C = f(unsafe { &*r.ptr.cast::<T>() });
	Ok(Ref::new(ptr.cast(), 0, &[r.lends()]))
}

/// The glue of `fn f<'a>(&'a mut T) -> &'a mut C` on a `RefMut`: a reborrow.
fn lend_mut<T, C>(r: Ref, f: impl FnOnce(&mut T) -> &mut C) -> Result<Ref, Status> {
	// SAFETY: as in `with_mut`.
	let _held = unsafe { r.hold(Use::Exclusive) }?;
	let ptr: *mut C = f(unsafe { &mut *r.ptr.cast::<T>().cast_mut() });
	Ok(Ref::new_mut(ptr.cast_const().cast(), 0, &[r.lends_mut()]))
}

fn id(r: Ref) -> Result<u32, Status> {
	with(r, true, |e: &Entry| e.id)
}

/// `let r = &src.entries[0]; src.len(); r.id; src.push(..); r.id // refused`
#[test]
fn shared_use_keeps_ref_mut_use_ends_it() {
	let src = source();
	let r = src.lend(|s| &s.entries[0]).unwrap();
	src.with(|s| s.entries.len()).unwrap();
	assert_eq!(id(r), Ok(0));
	src.with_mut(|s| s.entries.push(s.other.clone())).unwrap();
	assert_eq!(id(r), Err(Status::Outlived));
}

/// `let r = &src.entries[0]; drop(src); r.id // refused`
#[test]
fn close_ends_ref() {
	let src = source();
	let r = src.lend(|s| &s.entries[0]).unwrap();
	src.close().unwrap();
	assert_eq!(id(r), Err(Status::Outlived));
}

/// A `&NonClone` crosses as a `Ref`: no clone, no refusal; `&str` as a pointer and length.
#[test]
fn non_clone_lends() {
	let src = source();
	let k = src.lend(|s| &s.keys[1]).unwrap();
	assert_eq!(with(k, true, |k: &NonClone| k.0), Ok(2));
	let name = src.lend_str(|s| s.other.name.as_str()).unwrap();
	assert_eq!(name.len, 5);
	// SAFETY: the `Ref` is a `str`'s, `len` long.
	let text = with(name, true, |b: &u8| {
		unsafe { std::str::from_utf8(std::slice::from_raw_parts(b, name.len)) }
			.unwrap()
			.to_string()
	});
	assert_eq!(text.as_deref(), Ok("other"));
}

/// `fn pick<'a>(a: &'a Source, b: &'a Source) -> &'a Entry`: the result names both.
#[test]
fn two_lenders() {
	let (a, b) = (source(), source());
	let pick = |a: Handle, b: Handle| {
		// SAFETY: as in `Handle::with`.
		let (sa, sb) = unsafe { (Src::borrow(a.0, WHAT).unwrap(), Src::borrow(b.0, WHAT).unwrap()) };
		let ptr: *const Entry = &sb.other;
		Ref::new(ptr.cast(), 0, &[sa.lends(), sb.lends()])
	};
	let r = pick(a, b);
	assert_eq!(id(r), Ok(99));
	// Mutating the one it did not point into ends it too, as Rust's signature says.
	a.with_mut(|_| ()).unwrap();
	assert_eq!(id(r), Err(Status::Outlived));

	let r = pick(a, b);
	b.close().unwrap();
	assert_eq!(id(r), Err(Status::Outlived));
}

/// Past two lenders, joins stand for them all, and a lender's change anywhere ends it.
#[test]
fn three_lenders_join() {
	let (a, b, c) = (source(), source(), source());
	let lends = [a, b, c].map(|h| {
		// SAFETY: as in `Handle::with`.
		let s = unsafe { Src::borrow(h.0, WHAT) }.unwrap();
		s.lends()
	});
	let ptr = a.with(|s| std::ptr::from_ref(&s.other)).unwrap();
	let abc = Ref::new(ptr.cast(), 0, &lends);
	let ab = Ref::new(ptr.cast(), 0, &lends[..2]);
	assert_eq!(id(abc), Ok(99));
	c.with_mut(|_| ()).unwrap();
	assert_eq!(id(abc), Err(Status::Outlived));
	assert_eq!(id(ab), Ok(99));
}

/// `let all = &src.entries; let first = &all[0]; let _ = all; first.id`: a `Ref` lent
/// from a `Ref` names its lender, so it outlives the one it came from.
#[test]
fn ref_from_ref_flattens() {
	let src = source();
	let all = src.lend(|s| &s.entries).unwrap();
	let first = lend(all, |all: &Vec<Entry>| &all[0]).unwrap();
	assert_eq!(first.node, all.node);
	assert_eq!(id(first), Ok(0));
	src.with_mut(|_| ()).unwrap();
	assert_eq!(id(first), Err(Status::Outlived));
}

/// ```ignore
/// let m = &mut src.entries[0]; m.id = 7; m.id = 8;
/// src.len();      // ends m under NLL
/// m.id = 9;       // refused
/// ```
#[test]
fn ref_mut_ends_at_direct_use() {
	let src = source();
	let m = src.lend_mut(|s| &mut s.entries[0]).unwrap();
	with_mut(m, |e: &mut Entry| e.id = 7).unwrap();
	with_mut(m, |e: &mut Entry| e.id = 8).unwrap();
	assert_eq!(id(m), Ok(8));
	assert_eq!(src.with(|s| s.entries[0].id), Ok(8));
	assert_eq!(with_mut(m, |e: &mut Entry| e.id = 9), Err(Status::Outlived));

	// And at a direct `&mut self` use, and at another `&mut` loan.
	let m = src.lend_mut(|s| &mut s.entries[0]).unwrap();
	src.with_mut(|_| ()).unwrap();
	assert_eq!(id(m), Err(Status::Outlived));
	let m1 = src.lend_mut(|s| &mut s.entries[0]).unwrap();
	let m2 = src.lend_mut(|s| &mut s.entries[1]).unwrap();
	assert_eq!(id(m1), Err(Status::Outlived));
	assert_eq!(id(m2), Ok(1));
}

/// A call through a `RefMut` holds its lender exclusively for the call alone: a direct
/// use during it fails without ending the `RefMut`, and none is held between calls.
#[test]
fn ref_mut_locks_per_call() {
	let src = source();
	let m = src.lend_mut(|s| &mut s.entries[0]).unwrap();
	let during = with_mut(m, |_: &mut Entry| src.with(|s| s.entries.len())).unwrap();
	assert_eq!(during, Err(Status::Exclusive));
	assert_eq!(id(m), Ok(0));
	// A binding that drops the value, or whose collector never finalizes it, leaks no lock.
	let _forgotten = src.lend_mut(|s| &mut s.entries[1]).unwrap();
	assert_eq!(src.with_mut(|s| s.entries.len()), Ok(4));
}

/// ```ignore
/// let m: &mut Entry = &mut src.entries[0];
/// let name: &mut String = &mut m.name;   // reborrow
/// name.push('!');
/// m.id = 1;                               // ends name
/// name.push('?');                         // refused
/// ```
#[test]
fn reborrow_ends_at_parent_use() {
	let src = source();
	let m = src.lend_mut(|s| &mut s.entries[0]).unwrap();
	let name = lend_mut(m, |e: &mut Entry| &mut e.name).unwrap();
	with_mut(name, |n: &mut String| n.push('!')).unwrap();
	with_mut(m, |e: &mut Entry| e.id = 1).unwrap();
	assert_eq!(with_mut(name, |n: &mut String| n.push('?')), Err(Status::Outlived));
	assert_eq!(with(m, true, |e: &Entry| e.name.clone()), Ok("e0!".into()));

	// A reborrow lives on once its parent goes unused, as moving `m` into it would.
	let name = lend_mut(m, |e: &mut Entry| &mut e.name).unwrap();
	assert_eq!(with(name, true, String::len), Ok(3));
	// And ends with the root's next use.
	src.with(|_| ()).unwrap();
	assert_eq!(with(name, true, String::len), Err(Status::Outlived));
}

/// `let m = &mut src.entries[0]; let r: &String = &m.name; m.len(); r.len(); m.id = 1;
/// r.len() // refused`
#[test]
fn shared_reborrow_of_ref_mut() {
	let src = source();
	let m = src.lend_mut(|s| &mut s.entries[0]).unwrap();
	let r = lend(m, |e: &Entry| &e.name).unwrap();
	with(m, true, |e: &Entry| e.id).unwrap();
	assert_eq!(with(r, true, String::len), Ok(2));
	with_mut(m, |e: &mut Entry| e.id = 1).unwrap();
	assert_eq!(with(r, true, String::len), Err(Status::Outlived));
}

/// `fn first<'a>(s: &'a mut Source) -> &'a Entry`: the `&mut` loan lasts as long as the
/// shared result, so a direct `&self` use of the source ends it.
#[test]
fn mut_param_shared_result() {
	let src = source();
	let r = src.lend_mut_shared(|s| &s.entries[0]).unwrap();
	assert_eq!(id(r), Ok(0));
	assert_eq!(id(r), Ok(0));
	src.with(|_| ()).unwrap();
	assert_eq!(id(r), Err(Status::Outlived));
}

/// A `'static` borrow names no lender, so nothing ends it.
#[test]
fn static_lends_forever() {
	static ENTRY: Entry = Entry {
		name: String::new(),
		id: 5,
	};
	let r = Ref::new(std::ptr::from_ref(&ENTRY).cast(), 0, &[]);
	assert_eq!(id(r), Ok(5));
	assert_eq!(std::thread::spawn(move || id(r)).join().unwrap(), Ok(5));
}

/// `fn cell(&self) -> &Cell<u32>` of a `Sync` lender's leaked cell: a `&Cell` is not `Send`,
/// so its `Ref` stays on the thread that made it, as its own node says; one with no lender
/// names the thread's home node, which its thread's exit ends.
#[test]
fn not_sync_referent_stays_on_its_thread() {
	let cell: *const c_void = std::ptr::from_ref(Box::leak(Box::new(Cell::new(3u32)))).cast();
	let src = source();
	let lent = {
		// SAFETY: as in `Handle::with`.
		let s = unsafe { Src::borrow(src.0, WHAT) }.unwrap();
		Ref::new_local(cell, 0, &[s.lends()])
	};
	let get = |r: Ref| with(r, false, |c: &Cell<u32>| c.get());
	assert_eq!(get(lent), Ok(3));
	assert_eq!(
		std::thread::spawn(move || get(lent)).join().unwrap(),
		Err(Status::Thread)
	);
	src.with_mut(|_| ()).unwrap();
	assert_eq!(get(lent), Err(Status::Outlived));

	let lent = Ref::new_local(cell, 0, &[]);
	let (home, here) = std::thread::spawn(move || {
		let lent = lent;
		let home = Ref::new_local(lent.ptr, 0, &[]);
		(home, get(home))
	})
	.join()
	.unwrap();
	assert_eq!(here, Ok(3));
	assert_eq!(get(home), Err(Status::Outlived));
}

/// A `Ref` of a `Sync` referent lent from a value that is not `Sync` pins that value, from
/// any thread, while a direct use of it is refused meanwhile; one of a referent that is not
/// `Sync` holds it on one thread.
#[test]
fn not_sync_root_pins_or_holds() {
	type Cells = Object<(Cell<u32>, u32)>;
	let root = Cells::new((Cell::new(1), 7));
	let lent = |local: bool| {
		// SAFETY: as in `Handle::with`.
		let value = unsafe { Cells::borrow_local(root, WHAT) }.unwrap();
		match local {
			true => Ref::new_local(std::ptr::from_ref(&value.0).cast(), 0, &[value.lends()]),
			false => Ref::new(std::ptr::from_ref(&value.1).cast(), 0, &[value.lends()]),
		}
	};
	let field = lent(false);
	let read = move || with(field, true, |n: &u32| *n);
	assert_eq!(std::thread::spawn(read).join().unwrap(), Ok(7));
	// SAFETY: as above.
	let pinned = unsafe { field.hold(Use::Shared { sync: true }) }.unwrap();
	assert_eq!(std::thread::spawn(read).join().unwrap(), Ok(7));
	// SAFETY: as above.
	assert!(unsafe { Cells::borrow_mut(root, WHAT) }.is_err());
	drop(pinned);
	let cell = lent(true);
	// SAFETY: as above.
	let held = unsafe { cell.hold(Use::Shared { sync: false }) }.unwrap();
	assert_eq!(std::thread::spawn(read).join().unwrap(), Err(Status::Thread));
	drop(held);
	assert_eq!(with(cell, false, |c: &Cell<u32>| c.get()), Ok(1));
}

/// `RefMut`s whose lender moves on go back to the pool, so making one per call, each ending
/// the last, never grows it past what lives at once.
#[test]
fn dead_nodes_are_reused() {
	let src = source();
	for n in 0..10_000 {
		let m = src.lend_mut(|s| &mut s.entries[0]).unwrap();
		with_mut(m, |e: &mut Entry| e.id = n).unwrap();
	}
	assert_eq!(src.with(|s| s.entries[0].id), Ok(9_999));
	assert!(rt::derived() <= 256, "{} derived nodes", rt::derived());
}
