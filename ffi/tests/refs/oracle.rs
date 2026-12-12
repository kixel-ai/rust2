//! `Ref::hold` against Rust's rules, row by row: two borrows of a value's cells, made as one
//! call's glue lends them, one held while the other is used, on one thread or two at once,
//! under each identity a thread may hold. Rust's rule says whether the use must be refused,
//! must run, or may do either, and every row the runtime answers otherwise fails the test.
//!
//! Each race is a deterministic pair of steps: the holder holds, a barrier lets the user try,
//! and a second barrier lets the holder go. Overlapping uses only read, so a race the runtime
//! lets through reads a cell from two threads at once, which is no data race.

use super::rt::{self, Lend, Object, Ref, Status, Use};
use super::{WHAT, with, with_mut};
use std::cell::Cell;
use std::ffi::c_void;
use std::sync::{Barrier, Mutex};

type Cells = Object<[Cell<u32>; 2]>;
type Locked = Object<Mutex<[Cell<u32>; 2]>>;
type Tag = Object<u32>;

/// An id no thread holds, which the maker acts as while a home acts as it.
const STAND_IN: usize = 6 << 20;

/// The value the cells are in: `[Cell<u32>; 2]`, `Send` but not `Sync`, or the same in a
/// `Mutex`, which is `Sync`.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Root {
	NotSync,
	Sync,
}

/// How the call reaches the cells: `&self` of the value, its `&mut self`, or a `&mut self` of
/// a `RefMut` of the value's whole pair, which a `&mut self` lent.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Path {
	Direct,
	Loan,
	ThroughMut,
}

/// What the call returns of one cell.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Kind {
	/// `&Cell<u32>`, `Send` as the glue says from its lenders.
	Cell,
	/// `&Cell<u32>` of `pick(cells, &tag)` with a `Sync` tag: on its thread itself.
	Tagged,
	/// `id(c)` of a `Cell`: a `&Cell<u32>` lent from a `&Cell<u32>`.
	Flat,
	/// `pick(c, &other)` of a `Cell` and another such value.
	Joined,
	/// `&mut Cell<u32>`.
	Mut,
	/// `&mut` of a cell that is not `Send`.
	MutLocal,
}

const KINDS: [Kind; 6] = [
	Kind::Cell,
	Kind::Tagged,
	Kind::Flat,
	Kind::Joined,
	Kind::Mut,
	Kind::MutLocal,
];

impl Kind {
	fn is_mut(self) -> bool {
		matches!(self, Kind::Mut | Kind::MutLocal)
	}
}

/// A use: `&self`, or `&mut self` of a `&mut`.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Act {
	Read,
	Write,
}

/// Who runs a step: the thread that made the borrows as itself, another thread as itself, a
/// home acting as the maker, or the maker under a stand-in id while a home acts as it.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Ctx {
	Maker,
	Other,
	Home,
	StandIn,
}

/// The holder's and the user's: nested on one thread, or on two at once.
const CTXS: [(Ctx, Ctx); 4] = [
	(Ctx::Maker, Ctx::Maker),
	(Ctx::Maker, Ctx::Other),
	(Ctx::Home, Ctx::StandIn),
	(Ctx::StandIn, Ctx::Home),
];

/// What Rust says of a step.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Want {
	Refuse,
	Allow,
	Either,
}

/// Where a borrow may be used: anywhere, as it is `Send`; on the thread that made it itself;
/// or as the id it was made under, which a home acting as it, and it under a stand-in, share.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Stays {
	Anywhere,
	Os,
	Id,
}

/// A row: two borrows of cells `at` of a fresh value, `x` held as `act[0]` by `ctx.0` while
/// `y` is used as `act[1]` by `ctx.1`.
#[derive(Clone, Copy, Debug)]
struct Row {
	root: Root,
	path: Path,
	kinds: [Kind; 2],
	at: [usize; 2],
	act: [Act; 2],
	ctx: (Ctx, Ctx),
}

impl Row {
	/// Every row Rust lets the two borrows coexist in.
	fn all() -> Vec<Row> {
		let mut rows = Vec::new();
		let paths = [
			(Root::NotSync, Path::Direct),
			(Root::NotSync, Path::Loan),
			(Root::NotSync, Path::ThroughMut),
			(Root::Sync, Path::Loan),
			(Root::Sync, Path::ThroughMut),
		];
		for (root, path) in paths {
			for kinds in KINDS.into_iter().flat_map(|x| KINDS.map(|y| [x, y])) {
				// A `&self` lends no `&mut`.
				if path == Path::Direct && kinds.iter().any(|kind| kind.is_mut()) {
					continue;
				}
				for at in [[0, 0], [0, 1]] {
					// A `&mut` overlaps nothing else one call lends.
					if at[0] == at[1] && kinds.iter().any(|kind| kind.is_mut()) {
						continue;
					}
					let acts = |kind: Kind| match kind.is_mut() {
						true => vec![Act::Read, Act::Write],
						false => vec![Act::Read],
					};
					for ax in acts(kinds[0]) {
						for ay in acts(kinds[1]) {
							for ctx in CTXS {
								rows.push(Row {
									root,
									path,
									kinds,
									at,
									act: [ax, ay],
									ctx,
								});
							}
						}
					}
				}
			}
		}
		rows
	}

	/// Whether the glue makes a `&Cell` of the path's lender `Send` with it: where no
	/// lender is `Sync`, as a `RefMut` of the pair is not.
	fn send(self) -> bool {
		self.path == Path::ThroughMut || self.root == Root::NotSync
	}

	fn stays(self, kind: Kind) -> Stays {
		match kind {
			Kind::Mut => Stays::Anywhere,
			Kind::MutLocal | Kind::Tagged => Stays::Os,
			Kind::Cell if !self.send() => Stays::Os,
			Kind::Cell | Kind::Flat | Kind::Joined => Stays::Id,
		}
	}

	/// What Rust says of the holder's hold, and of the use beside it.
	fn want(self) -> (Want, Want) {
		let may = |kind: Kind, ctx: Ctx| match (self.stays(kind), ctx) {
			(Stays::Anywhere, _) | (Stays::Os, Ctx::Maker | Ctx::StandIn) | (Stays::Id, Ctx::Maker) => Want::Allow,
			(Stays::Os, _) | (Stays::Id, Ctx::Other) => Want::Refuse,
			(Stays::Id, _) => Want::Either,
		};
		let (holder, user) = self.ctx;
		let overlap = self.at[0] == self.at[1];
		let used = match (holder, user) {
			(Ctx::Maker, Ctx::Maker) if overlap && self.act.contains(&Act::Write) => Want::Refuse,
			(Ctx::Maker, Ctx::Maker) => Want::Allow,
			// Two threads at once on a cell that is not `Sync`.
			_ if overlap => Want::Refuse,
			_ => match (may(self.kinds[0], holder), may(self.kinds[1], user)) {
				(_, Want::Refuse) => Want::Refuse,
				(Want::Allow, Want::Allow) => Want::Allow,
				_ => Want::Either,
			},
		};
		(may(self.kinds[0], holder), used)
	}

	/// The two borrows, as one call's glue on this thread lends them, and then, for `Flat` and
	/// `Joined`, a later call each lends from what that one lent.
	fn make(self) -> [Ref; 2] {
		let lent = self.call();
		[0, 1].map(|i| self.derive(lent[i], self.kinds[i]))
	}

	/// The borrows one call lends, a `&Cell` in place of each `Flat` or `Joined`.
	fn call(self) -> [Ref; 2] {
		let cells = [Cell::new(1), Cell::new(2)];
		let ptrs = |pair: &[Cell<u32>; 2]| pair.each_ref().map(|cell| std::ptr::from_ref(cell).cast::<c_void>());
		// SAFETY: each handle stays live, never freed, and each borrow points into its value.
		unsafe {
			match (self.root, self.path) {
				(Root::NotSync, Path::Direct) => {
					let value = Cells::borrow_local(Cells::new(cells), WHAT).unwrap();
					self.lend(value.lends(), ptrs(&value))
				}
				(Root::NotSync, Path::Loan) => {
					let mut value = Cells::borrow_mut(Cells::new(cells), WHAT).unwrap();
					let ptrs = ptrs(&value);
					self.lend(value.lends_mut(true), ptrs)
				}
				(Root::Sync, Path::Loan) => {
					let mut value = Locked::borrow_mut(Locked::new(Mutex::new(cells)), WHAT).unwrap();
					let ptrs = ptrs(value.get_mut().unwrap());
					self.lend(value.lends_mut(false), ptrs)
				}
				(root, Path::ThroughMut) => {
					let m = match root {
						Root::NotSync => {
							let mut value = Cells::borrow_mut(Cells::new(cells), WHAT).unwrap();
							let pair: *const [Cell<u32>; 2] = &*value;
							Ref::new_mut(pair.cast(), 0, &[value.lends_mut(true)], true)
						}
						Root::Sync => {
							let mut value = Locked::borrow_mut(Locked::new(Mutex::new(cells)), WHAT).unwrap();
							let pair: *const [Cell<u32>; 2] = value.get_mut().unwrap();
							Ref::new_mut(pair.cast(), 0, &[value.lends_mut(false)], true)
						}
					};
					let mut held = m.hold(Use::Exclusive).unwrap();
					let ptrs = ptrs(&*m.ptr.cast::<[Cell<u32>; 2]>());
					self.lend(held.lends_mut(), ptrs)
				}
				(Root::Sync, Path::Direct) => unreachable!("a `&Mutex` lends no `&Cell`"),
			}
		}
	}

	/// Both borrows, lent from `lend` of the cells at `ptrs`.
	fn lend(self, lend: Lend, ptrs: [*const c_void; 2]) -> [Ref; 2] {
		[0, 1].map(|i| self.lend_one(lend, ptrs[self.at[i]], self.kinds[i]))
	}

	fn lend_one(self, lend: Lend, cell: *const c_void, kind: Kind) -> Ref {
		// SAFETY: as in `call`.
		unsafe {
			match kind {
				Kind::Cell | Kind::Flat | Kind::Joined => Ref::new_local(cell, 0, &[lend], self.send()),
				Kind::Tagged => {
					let tag = Tag::borrow(Tag::new(0), WHAT).unwrap();
					Ref::new_local(cell, 0, &[lend, tag.lends()], false)
				}
				Kind::Mut => Ref::new_mut(cell, 0, &[lend], true),
				Kind::MutLocal => Ref::new_mut(cell, 0, &[lend], false),
			}
		}
	}

	/// `id(c)` or `pick(c, &other)` of `c`, as `kind` says, else `c`: lent from what `c` was,
	/// which `Roots::lends` gives.
	fn derive(self, c: Ref, kind: Kind) -> Ref {
		// SAFETY: as in `call`.
		unsafe {
			match kind {
				Kind::Flat => {
					let held = c.hold(Use::Shared { sync: false }).unwrap();
					Ref::new_local(c.ptr, 0, &[held.lends()], true)
				}
				Kind::Joined => {
					let held = c.hold(Use::Shared { sync: false }).unwrap();
					let other = Cells::borrow_local(Cells::new([Cell::new(3), Cell::new(4)]), WHAT).unwrap();
					Ref::new_local(c.ptr, 0, &[held.lends(), other.lends()], true)
				}
				_ => c,
			}
		}
	}

	/// The holder's hold, and the user's use beside it.
	fn run(self) -> (Result<(), Status>, Result<(), Status>) {
		let [x, y] = self.make();
		race((x, self.act[0], self.ctx.0), (y, self.act[1], self.ctx.1))
	}
}

fn how(act: Act) -> Use {
	match act {
		Act::Read => Use::Shared { sync: false },
		Act::Write => Use::Exclusive,
	}
}

/// One use of a borrow of a cell.
fn once(r: Ref, act: Act) -> Result<(), Status> {
	match act {
		Act::Read => with(r, false, |cell: &Cell<u32>| cell.get()).map(|_| ()),
		Act::Write => with_mut(r, |cell: &mut Cell<u32>| *cell.get_mut() += 1),
	}
}

/// Run `f` as `ctx`, for the thread whose id is `me`.
fn acting<R>(ctx: Ctx, me: usize, f: impl FnOnce() -> R) -> R {
	let id = match ctx {
		Ctx::Maker | Ctx::Other => return f(),
		Ctx::Home => me,
		Ctx::StandIn => STAND_IN,
	};
	let was = rt::act(id);
	let got = f();
	rt::act(was);
	got
}

/// Hold `x` as its context, then, while it holds, use `y` as its own: on this thread, which
/// made them, nested, or on two at once, a context of the maker running here and any other on
/// a thread of its own.
fn race(
	(x, held_as, holder): (Ref, Act, Ctx),
	(y, used_as, user): (Ref, Act, Ctx),
) -> (Result<(), Status>, Result<(), Status>) {
	let me = rt::thread();
	if (holder, user) == (Ctx::Maker, Ctx::Maker) {
		// SAFETY: no handle here is freed.
		let held = unsafe { x.hold(how(held_as)) };
		return (held.map(drop), once(y, used_as));
	}
	let (holding, done) = (Barrier::new(2), Barrier::new(2));
	let hold = || {
		acting(holder, me, || {
			// SAFETY: as above.
			let held = unsafe { x.hold(how(held_as)) };
			holding.wait();
			done.wait();
			held.map(drop)
		})
	};
	let used = || {
		holding.wait();
		let got = acting(user, me, || once(y, used_as));
		done.wait();
		got
	};
	let here = |ctx| matches!(ctx, Ctx::Maker | Ctx::StandIn);
	std::thread::scope(|scope| match (here(holder), here(user)) {
		(true, false) => {
			let other = scope.spawn(used);
			(hold(), other.join().unwrap())
		}
		(false, true) => {
			let other = scope.spawn(hold);
			let got = used();
			(other.join().unwrap(), got)
		}
		_ => unreachable!("one of the two runs here"),
	})
}

/// Whether `got` is what `want` asks.
fn meets(want: Want, got: Result<(), Status>) -> bool {
	match want {
		Want::Refuse => got.is_err(),
		Want::Allow => got.is_ok(),
		Want::Either => true,
	}
}

/// A row Rust refuses that the runtime still lets through: two `&Cell`s of one cell of a
/// `Sync` value's `&mut` loan, one made on its thread itself, as its lender is `Sync`, and
/// one lent from it on the id it acts as, which `Roots::lends` flattens back to the loan,
/// whose `Sync` value no use holds on one thread. See
/// `quest/m1/ffi-refs/sync-root-aliases.md`.
fn known_race(row: Row) -> bool {
	row.root == Root::Sync && row.path == Path::Loan && row.at[0] == row.at[1]
}

/// Every row's hold and use, as Rust's rule says.
#[test]
fn hold_matches_rust() {
	let mut wrong = Vec::new();
	let mut known = 0;
	let rows = Row::all();
	for &row in &rows {
		let (want_held, want_used) = row.want();
		let (held, used) = row.run();
		if !meets(want_held, held) {
			wrong.push(format!("{row:?}: hold {held:?}, want {want_held:?}"));
		} else if held.is_ok() && !meets(want_used, used) {
			match known_race(row) {
				true => known += 1,
				false => wrong.push(format!("{row:?}: use {used:?}, want {want_used:?}")),
			}
		}
	}
	assert!(
		wrong.is_empty(),
		"{} of {} rows:\n{}",
		wrong.len(),
		rows.len(),
		wrong.join("\n")
	);
	// The known race still reproduces, so its fix updates this test.
	assert!(known > 0);
}

/// The four races review found in earlier designs of #1645, each a pair of uses of one cell of
/// `cells: [Cell<u32>; 2]`, lent through a `&mut` loan, on two threads at once: refused.
#[test]
fn review_races_stay_refused() {
	let row = |path, kinds| Row {
		root: Root::NotSync,
		path,
		kinds,
		at: [0, 0],
		act: [Act::Read, Act::Read],
		ctx: (Ctx::Home, Ctx::StandIn),
	};
	let thread = Err(Status::Thread);
	// A `&Cell` held by a home acting as the maker, beside the maker under a stand-in id:
	// lent from the loan, through a `RefMut` of the pair, and `pick(c, &other)` of it.
	for (path, kinds) in [
		(Path::Loan, [Kind::Cell, Kind::Cell]),
		(Path::ThroughMut, [Kind::Cell, Kind::Cell]),
		(Path::Loan, [Kind::Cell, Kind::Joined]),
	] {
		assert_eq!(row(path, kinds).run(), (Ok(()), thread), "{path:?} {kinds:?}");
	}

	// `c1 = pick(&mut cells, &tag)` with a `Sync` tag, on its thread itself, and `c2 = id(c1)`:
	// a home acting as the maker holds `c2` while the maker, under a stand-in id, reads `c1`.
	let tagged = row(Path::Loan, [Kind::Tagged, Kind::Tagged]);
	let [c1, _] = tagged.make();
	let c2 = tagged.derive(c1, Kind::Flat);
	let (home, stand_in) = ((c2, Act::Read, Ctx::Home), (c1, Act::Read, Ctx::StandIn));
	assert_eq!(race(home, stand_in), (Ok(()), thread));

	// The same `c2` made while the maker acts as another caller, `b`, a thread of its own,
	// which holds it as itself while the maker reads `c1` as itself.
	let [c1, _] = tagged.make();
	let (holding, done) = (Barrier::new(2), Barrier::new(2));
	let ((send_b, b), (send_c2, c2)) = (std::sync::mpsc::channel(), std::sync::mpsc::channel::<Ref>());
	let got = std::thread::scope(|scope| {
		let (holding, done) = (&holding, &done);
		let other = scope.spawn(move || {
			send_b.send(rt::thread()).unwrap();
			let c2 = c2.recv().unwrap();
			// SAFETY: as in `race`.
			let held = unsafe { c2.hold(Use::Shared { sync: false }) };
			holding.wait();
			done.wait();
			held.map(drop)
		});
		let was = rt::act(b.recv().unwrap());
		send_c2.send(tagged.derive(c1, Kind::Flat)).unwrap();
		rt::act(was);
		holding.wait();
		let got = once(c1, Act::Read);
		done.wait();
		(other.join().unwrap(), got)
	});
	assert_eq!(got, (Ok(()), thread));
}

/// The maker's `&Cell` of a `&mut` loan, used alone by the maker under a stand-in id, as
/// while it waits on a call a home runs for it that holds nothing of the cells: as `main`
/// allows, though a home acting as the maker may use it too, as the races above refuse.
#[test]
fn stand_in_alone_uses_its_ref() {
	let row = Row {
		root: Root::NotSync,
		path: Path::Loan,
		kinds: [Kind::Cell, Kind::Cell],
		at: [0, 1],
		act: [Act::Read, Act::Read],
		ctx: (Ctx::Maker, Ctx::Maker),
	};
	let [c, _] = row.make();
	assert_eq!(acting(Ctx::StandIn, rt::thread(), || once(c, Act::Read)), Ok(()));
}
