//! Times the model's uses against today's runtime, in ns per operation: the median of
//! `ROUNDS` rounds, each the mean over enough operations to take about 50 ms.

use refs_spike::{Obj, borrowing, borrowing_mut, lend, lend_mut, lend2, next_mut};
use rust2_std::Object;
use std::ffi::c_void;
use std::hint::black_box;
use std::time::Instant;

const ROUNDS: usize = 7;

#[derive(Clone)]
struct Entry {
	#[allow(dead_code, reason = "cloned, as a borrowed item crosses today")]
	name: String,
	id: u32,
}

struct Source {
	entries: Vec<Entry>,
}

fn source(n: u32) -> Source {
	Source {
		entries: (0..n)
			.map(|id| Entry {
				name: format!("track-{id}"),
				id,
			})
			.collect(),
	}
}

/// ns per operation of `op`, which runs `per` operations a call.
fn time(per: usize, op: impl FnMut()) -> f64 {
	time_upto(per, usize::MAX, op)
}

/// [`time`], running at most `most` operations a round, for a case that allocates a node
/// each, which the model never reclaims.
fn time_upto(per: usize, most: usize, mut op: impl FnMut()) -> f64 {
	let mut calls = 1;
	loop {
		let start = Instant::now();
		for _ in 0..calls {
			op();
		}
		if start.elapsed().as_millis() >= 50 || calls * 2 * per > most {
			break;
		}
		calls *= 2;
	}
	let mut rounds: Vec<f64> = (0..ROUNDS)
		.map(|_| {
			let start = Instant::now();
			for _ in 0..calls {
				op();
			}
			start.elapsed().as_nanos() as f64 / (calls * per) as f64
		})
		.collect();
	rounds.sort_by(f64::total_cmp);
	rounds[ROUNDS / 2]
}

fn row(case: &str, ns: f64) {
	println!("| {case} | {ns:.1} |");
}

fn main() {
	println!("| case | ns |");
	println!("|---|---|");

	// Today's runtime: an owned handle's shared borrow, and a lent handle's, which holds
	// its lender too.
	let owned: *const c_void = Object::new(source(4));
	// SAFETY: `owned` is live until freed below, and each borrow ends in its iteration.
	row(
		"today: owned handle, `&self` call",
		time(1, || unsafe {
			let s = Object::<Source>::borrow(black_box(owned), "bench").unwrap();
			black_box(s.entries.len());
		}),
	);
	// SAFETY: as above; the entry lives as long as the handle, and the lent handle checks it.
	let entry: &'static Entry = unsafe {
		let s = Object::<Source>::borrow(owned, "bench").unwrap();
		&*std::ptr::from_ref(&s.entries[0])
	};
	let lent = Object::<Entry>::lent(entry, unsafe { Object::<Source>::lender(owned, "bench") });
	// SAFETY: as above.
	row(
		"today: lent handle (`Object::lent`), `&self` call",
		time(1, || unsafe {
			let e = Object::<Entry>::borrow(black_box(lent), "bench").unwrap();
			black_box(e.id);
		}),
	);
	// SAFETY: as above.
	row(
		"today: lend a handle and free it (`&self -> &Entry`)",
		time(1, || unsafe {
			let s = Object::<Source>::borrow(black_box(owned), "bench").unwrap();
			let e = &*std::ptr::from_ref(&s.entries[0]);
			drop(s);
			let h = Object::<Entry>::lent(e, Object::<Source>::lender(owned, "bench"));
			black_box(h);
			Object::<Entry>::free(h);
		}),
	);
	// SAFETY: as above.
	row(
		"today: owned handle, `&mut self` call",
		time(1, || unsafe {
			let s = Object::<Source>::borrow_mut(black_box(owned), "bench").unwrap();
			black_box(s.entries.len());
		}),
	);

	// The model.
	let a = Obj::new(source(4), true);
	let b = Obj::new(source(4), true);
	row(
		"model: owned handle, `&self` call",
		time(1, || {
			black_box(black_box(a).with(|s| s.entries.len()).unwrap());
		}),
	);
	row(
		"model: owned handle, `&mut self` call",
		time(1, || {
			black_box(black_box(a).with_mut(|s| s.entries.len()).unwrap());
		}),
	);
	row(
		"model: lend a `Ref` (`&self -> &Entry`)",
		time(1, || {
			black_box(lend(&black_box(a), |s| &s.entries[0]).unwrap());
		}),
	);
	let r = lend(&a, |s| &s.entries[0]).unwrap();
	row(
		"model: `Ref`, 1 lender, `&self` call",
		time(1, || {
			black_box(black_box(r).with(|e| e.id).unwrap());
		}),
	);
	let r2 = lend2(&a, &b, |a, _| &a.entries[0]).unwrap();
	row(
		"model: `Ref`, 2 lenders, `&self` call",
		time(1, || {
			black_box(black_box(r2).with(|e| e.id).unwrap());
		}),
	);
	let all = lend(&a, |s| &s.entries).unwrap();
	let flat = lend(&all, |v| &v[1]).unwrap();
	row(
		"model: `Ref` lent from a `Ref`, `&self` call",
		time(1, || {
			black_box(black_box(flat).with(|e| e.id).unwrap());
		}),
	);
	let m = lend_mut(&a, |s| &mut s.entries[0]).unwrap();
	row(
		"model: `RefMut`, `&mut self` call",
		time(1, || {
			black_box(black_box(m).with_mut(|e| e.id).unwrap());
		}),
	);
	row(
		"model: `RefMut`, `&self` call",
		time(1, || {
			black_box(black_box(m).with(|e| e.id).unwrap());
		}),
	);
	let child = lend_mut(&m, |e| &mut e.name).unwrap();
	row(
		"model: `RefMut` reborrowed from a `RefMut`, `&mut self` call",
		time(1, || {
			black_box(black_box(child).with_mut(|n| n.len()).unwrap());
		}),
	);
	row(
		"model: lend a `RefMut` (`&mut self -> &mut Entry`)",
		time_upto(1, 1 << 15, || {
			black_box(lend_mut(&black_box(a), |s| &mut s.entries[0]).unwrap());
		}),
	);

	// Iterators: a filter keeping every other entry, per item it yields.
	println!();
	println!("| iterator, per yielded item | N=4 | N=16 | N=100 |");
	println!("|---|---|---|---|");
	let sizes = [4u32, 16, 100];
	let sources: Vec<Obj<Source>> = sizes.iter().map(|&n| Obj::new(source(n), true)).collect();
	let each = |f: &dyn Fn(Obj<Source>, usize) -> f64| -> Vec<f64> {
		sizes
			.iter()
			.zip(&sources)
			.map(|(&n, &src)| f(src, n as usize / 2))
			.collect()
	};
	let print = |case: &str, ns: Vec<f64>| {
		println!("| {case} | {:.1} | {:.1} | {:.1} |", ns[0], ns[1], ns[2]);
	};
	print(
		"today (`DRAINED`): collect, cloning each `&Entry`",
		each(&|src, yielded| {
			time(yielded, || {
				let v: Vec<Entry> = src
					.with(|s| s.entries.iter().filter(|e| e.id % 2 == 0).cloned().collect())
					.unwrap();
				black_box(v);
			})
		}),
	);
	print(
		"lazy: `next()` lending `Ref<Entry>`, until `None`",
		each(&|src, yielded| {
			time_upto(yielded, 1 << 15, || {
				let it = borrowing(&src, |s| s.entries.iter().filter(|e| e.id % 2 == 0)).unwrap();
				while let Some(e) = it.next_ref().unwrap() {
					black_box(e);
				}
				it.close().unwrap();
			})
		}),
	);
	print(
		"lazy: as above, reading `id` through each `Ref`",
		each(&|src, yielded| {
			time_upto(yielded, 1 << 15, || {
				let it = borrowing(&src, |s| s.entries.iter().filter(|e| e.id % 2 == 0)).unwrap();
				while let Some(e) = it.next_ref().unwrap() {
					black_box(e.with(|e| e.id).unwrap());
				}
				it.close().unwrap();
			})
		}),
	);
	print(
		"lazy: `next()` copying a `Copy` item (`.map(|e| e.id)`)",
		each(&|src, yielded| {
			time_upto(yielded, 1 << 15, || {
				let it = borrowing(&src, |s| s.entries.iter().filter(|e| e.id % 2 == 0).map(|e| e.id)).unwrap();
				while let Some(id) = it.next().unwrap() {
					black_box(id);
				}
				it.close().unwrap();
			})
		}),
	);
	print(
		"lazy: `iter_mut().step_by(2)` lending `RefMut<Entry>`",
		each(&|src, yielded| {
			time_upto(yielded, 1 << 15, || {
				let it = borrowing_mut(&src, |s| s.entries.iter_mut().step_by(2)).unwrap();
				while let Some(e) = next_mut(&it).unwrap() {
					black_box(e);
				}
				it.close().unwrap();
			})
		}),
	);
	println!();
	println!("slab nodes allocated: {}", refs_spike::nodes());

	// SAFETY: both live, each freed once.
	unsafe {
		Object::<Entry>::free(lent);
		Object::<Source>::free(owned);
	}
}
