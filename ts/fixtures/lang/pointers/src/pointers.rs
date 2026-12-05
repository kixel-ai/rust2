//! Address identity of arrays and of independently copied values.

use std::cell::Cell;
use std::rc::Rc;
use std::sync::Arc;
use std::{mem, ptr};

/// A struct nothing writes into, holding a pair nothing writes into either.
#[derive(Clone, Copy)]
struct Spot {
	at: (u16, u8),
	tag: u8,
}

/// A value of each that holds no copy of its own but is cloned by its parts.
#[derive(Clone)]
struct Named {
	spot: Spot,
	name: String,
}

const ORIGIN: (u16, u8) = (0, 1);

/// Whether pointers to copies of one value nothing writes into are equal: of a pair, a
/// struct, the pair it holds, and bytes, each allocated twice by `Arc`, `Rc`, `Box`, a
/// `Vec`, an `Option`, a constant, a clone, std's copies of each element of a run, a
/// `Cell`'s `get`, and moved out of one and allocated again, by hand or
/// by `make_mut`, of a slice of bytes too, as `ptr::eq`, `addr_eq`, and `as_ptr` compare
/// them; a clone of an `Arc` or `Rc` shares its value.
pub fn distinct(data: &[u8], out: &mut Vec<u8>) {
	for chunk in data.chunks(3) {
		let &[a, b, c] = chunk else {
			continue;
		};
		let pair = (u16::from(a) << 8 | u16::from(b), c);
		let spot = Spot { at: pair, tag: a ^ c };
		let bytes = [a, b, c];
		let (x, y) = (Arc::new(pair), Arc::new(pair));
		let same = Arc::clone(&x);
		let (p, q) = (Rc::new(spot), Rc::new(spot));
		let shared = Rc::clone(&p);
		let (m, n) = (Box::new(pair), Box::new(pair));
		let (k, l) = (Arc::new(bytes), Rc::new(bytes));
		let list = vec![pair; 2];
		let mut pushed = Vec::new();
		pushed.push(spot);
		pushed.push(spot);
		let held = [Some(pair), Some(pair)];
		let (origin, other) = (Box::new(ORIGIN), Box::new(ORIGIN));
		let named = Named {
			spot,
			name: String::from("a"),
		};
		let renamed = named.clone();
		out.extend([
			u8::from(ptr::eq(&*x, &*y)),
			u8::from(ptr::eq(&*x, &*same)),
			u8::from(Arc::as_ptr(&x) == Arc::as_ptr(&y)),
			u8::from(ptr::addr_eq(Arc::as_ptr(&x), Arc::as_ptr(&same))),
			u8::from(ptr::eq(&*x, &pair)),
			u8::from(ptr::eq(&*p, &*q)),
			u8::from(ptr::eq(&*p, &*shared)),
			u8::from(ptr::eq(&p.at, &q.at)),
			u8::from(ptr::eq(&p.at, &spot.at)),
			u8::from(ptr::addr_eq(Rc::as_ptr(&p), Rc::as_ptr(&shared))),
			u8::from(ptr::eq(&*m, &*n)),
			u8::from(ptr::eq(&*m, &*x)),
			u8::from(ptr::addr_eq(Arc::as_ptr(&k), Rc::as_ptr(&l))),
			u8::from(ptr::eq(&*k, &bytes)),
			u8::from(ptr::eq(&list[0], &list[1])),
			u8::from(ptr::eq(&pushed[0], &pushed[1])),
			u8::from(ptr::eq(&pushed[0].at, &spot.at)),
			u8::from(ptr::eq(held[0].as_ref().unwrap(), held[1].as_ref().unwrap())),
			u8::from(ptr::eq(&*origin, &*other)),
			u8::from(ptr::eq(&named.spot, &renamed.spot)),
			u8::from(ptr::eq(&named.spot.at, &renamed.spot.at)),
		]);
		// Moved out and allocated again.
		let moved = *m;
		let again = Box::new(moved);
		let swapped = Box::new(*n);
		let alone = Arc::into_inner(x).unwrap_or(ORIGIN);
		let unwrapped = Arc::new(alone);
		let inner = Rc::into_inner(q).map_or(spot, |s| s);
		let rewrapped = Rc::new(inner);
		out.extend([
			u8::from(ptr::eq(&*again, &*m)),
			u8::from(ptr::eq(&*again, &moved)),
			u8::from(ptr::eq(&*n, &*again)),
			u8::from(ptr::eq(&*swapped, &*n)),
			u8::from(ptr::eq(&*unwrapped, &*y)),
			u8::from(ptr::eq(&*unwrapped, &*same)),
			u8::from(ptr::addr_eq(Arc::as_ptr(&unwrapped), Arc::as_ptr(&y))),
			u8::from(ptr::eq(&*rewrapped, &*p)),
			u8::from(ptr::eq(&rewrapped.at, &p.at)),
			u8::from(Rc::strong_count(&p) as u8),
			swapped.1 ^ unwrapped.1 ^ rewrapped.tag ^ named.name.len() as u8,
		]);
		// Copied element by element by std.
		let repeated = [pair; 2].to_vec();
		let copied: Vec<(u16, u8)> = list.iter().copied().collect();
		let cloned: Vec<Spot> = pushed.iter().cloned().collect();
		let mut extended = list.to_vec();
		extended.extend_from_slice(&list);
		extended.push(pair);
		extended.push(pair);
		extended.extend(list.iter());
		let opted = held[0].as_ref().copied();
		let cell = Cell::new(pair);
		let (got, again_got) = (cell.get(), cell.get());
		out.extend([
			u8::from(ptr::eq(&repeated[0], &repeated[1])),
			u8::from(ptr::eq(&copied[0], &list[0])),
			u8::from(ptr::eq(&cloned[1].at, &pushed[1].at)),
			u8::from(ptr::eq(&extended[0], &list[0])),
			u8::from(ptr::eq(&extended[2], &list[0])),
			u8::from(ptr::eq(&extended[4], &extended[5])),
			u8::from(ptr::eq(&extended[6], &list[0])),
			u8::from(ptr::eq(opted.as_ref().unwrap(), held[0].as_ref().unwrap())),
			u8::from(ptr::eq(&got, &again_got)),
		]);
		// Moved to an allocation of its own by `make_mut` while a `Weak` alone shares it,
		// or cloned into one while another handle does.
		let mut maybe = Rc::new(Some(pair));
		let mut spotted = Arc::new(spot);
		let weak = (c & 1 != 0).then(|| (Rc::downgrade(&maybe), Arc::downgrade(&spotted)));
		let strong = (c & 2 != 0).then(|| (Rc::clone(&maybe), Arc::clone(&spotted)));
		let mut run: Arc<[u8]> = Arc::from(vec![a, b, c]);
		let run_weak = (c & 4 != 0).then(|| Arc::downgrade(&run));
		Arc::make_mut(&mut run)[0] ^= c;
		out.extend_from_slice(&run);
		drop(run_weak);
		let was: *const (u16, u8) = maybe.as_ref().as_ref().unwrap();
		let was_at: *const (u16, u8) = &spotted.at;
		let was_spot = Arc::as_ptr(&spotted);
		let now: *const (u16, u8) = Rc::make_mut(&mut maybe).as_ref().unwrap();
		let now_at: *const (u16, u8) = &Arc::make_mut(&mut spotted).at;
		out.extend([
			u8::from(was == now),
			u8::from(was_at == now_at),
			u8::from(ptr::eq(was_spot, &*spotted)),
			u8::from(weak.is_some_and(|(r, a)| r.upgrade().is_some() || a.upgrade().is_some())),
			u8::from(strong.is_some_and(|(r, a)| {
				ptr::eq(r.as_ref().as_ref().unwrap(), maybe.as_ref().as_ref().unwrap()) || ptr::eq(&a.at, &spotted.at)
			})),
		]);
	}
}

/// Pointers to arrays of other values than bytes, made of the array, of references to it
/// and its parts, by `first_chunk`, `split_first_chunk`, a subslice pattern, and
/// `array::from_mut`: compared where they point, and written through.
pub fn arrays(data: &[u8], out: &mut Vec<u8>) {
	for &n in data {
		let w = u32::from(n) * 257;
		let mut a = [w, w ^ 1, w ^ 2, w ^ 3];
		let b = a;
		let p: *const [u32; 4] = &a;
		let s: &[u32] = &a;
		let first: *const [u32; 2] = s.first_chunk().unwrap();
		let again: *const [u32; 2] = a[..3].first_chunk().unwrap();
		let (_, rest) = a.split_first_chunk::<1>().unwrap();
		let middle: *const [u32; 2] = rest.first_chunk().unwrap();
		out.extend([
			u8::from(ptr::eq(p, &a)),
			u8::from(ptr::eq(p, &b)),
			u8::from(ptr::eq(first, again)),
			u8::from(ptr::eq(first, middle)),
			u8::from(ptr::eq(p, ptr::null())),
		]);
		let chunk = a.first_chunk_mut::<2>().unwrap();
		chunk[1] ^= 0x8000;
		let made: *const [u32; 2] = chunk;
		out.push(u8::from(ptr::eq(made, first)) | u8::from(ptr::eq(made, middle)) << 1);
		if let [x, .., y] = &mut a {
			*x ^= 1;
			mem::swap(x, y);
		}
		let one = std::array::from_mut(&mut a[2]);
		one[0] ^= 0x10;
		let whole: &mut [u32; 4] = &mut a;
		let r: *const [u32; 4] = whole;
		out.push(u8::from(ptr::eq(r, p)));
		out.extend(a.iter().map(|&x| (x ^ x >> 8) as u8));
		// A copy of nested arrays, which can be mutated independently.
		let nested = [[w, 1], [2, 3]];
		let mut read = nested;
		read[0][0] ^= 0xff;
		out.extend([nested[0][0] as u8, read[0][0] as u8]);
		out.extend(runs(n));
		out.extend(lent(n));
	}
}

/// Pointers to arrays in a `Vec`, compared where they point.
fn runs(n: u8) -> [u8; 4] {
	let mut v = vec![
		[n, n ^ 1].map(|b| char::from(b).to_string()),
		[String::new(), String::from("x")],
	];
	let first: *const [String; 2] = &v[0];
	let last: *const [String; 2] = v.last().unwrap();
	v[1][0].push('y');
	[
		u8::from(ptr::eq(first, &v[0])),
		u8::from(ptr::eq(first, last)),
		u8::from(ptr::eq(last, &v[1])),
		v[1][0].len() as u8,
	]
}

/// Pointers to arrays each way the language and std lend one, the runs of a shared
/// slice's `as_chunks` and `as_rchunks` included, compared where they point.
fn lent(n: u8) -> Vec<u8> {
	let w = u32::from(n);
	let a = [w, w + 1, w + 2, w + 3];
	let v = vec![w, w + 1, w + 2, w + 3];
	let mut o = Vec::new();
	let (chunks, _) = a.as_chunks::<2>();
	o.push(u8::from(ptr::eq(
		chunks.first().unwrap(),
		a.first_chunk::<2>().unwrap(),
	)));
	let (_, back) = a.as_rchunks::<2>();
	o.push(u8::from(ptr::eq(back.last().unwrap(), a.last_chunk::<2>().unwrap())));
	let (vc, _) = v.as_chunks::<2>();
	o.push(u8::from(ptr::eq(
		vc.iter().nth(1).unwrap(),
		v.last_chunk::<2>().unwrap(),
	)));
	o.push(u8::from(ptr::eq(
		a[1..3].first_chunk::<2>().unwrap(),
		a[1..].first_chunk::<2>().unwrap(),
	)));
	o.push(u8::from(ptr::eq(
		v[1..3].first_chunk::<2>().unwrap(),
		v[1..].first_chunk::<2>().unwrap(),
	)));
	o.push(u8::from(ptr::eq(
		v.windows(2).nth(1).unwrap().first_chunk::<2>().unwrap(),
		v[1..].first_chunk::<2>().unwrap(),
	)));
	o.push(u8::from(ptr::eq(
		v.chunks(2).nth(1).unwrap().first_chunk::<2>().unwrap(),
		v.last_chunk::<2>().unwrap(),
	)));
	o.push(u8::from(ptr::eq(
		a.chunks_exact(2).next().unwrap().first_chunk::<2>().unwrap(),
		a.first_chunk::<2>().unwrap(),
	)));
	let (l, _) = a.split_at(2);
	o.push(u8::from(ptr::eq(
		l.first_chunk::<2>().unwrap(),
		a.first_chunk::<2>().unwrap(),
	)));
	let pairs = vec![[w, 1], [2, 3]];
	o.push(u8::from(ptr::eq(pairs.iter().next().unwrap(), pairs.first().unwrap())));
	let boxed = Box::new([w, 2]);
	o.push(u8::from(ptr::eq(&*boxed, &*boxed)));
	let opt = Some([w, 2]);
	o.push(u8::from(ptr::eq(opt.as_ref().unwrap(), opt.as_ref().unwrap())));
	let rc = Rc::new([w, 2]);
	let rc2 = Rc::clone(&rc);
	o.push(u8::from(ptr::eq(&*rc, &*rc2)));
	let cell = std::cell::RefCell::new([w, 2]);
	let p1: *const [u32; 2] = &*cell.borrow();
	let p2: *const [u32; 2] = &*cell.borrow();
	o.push(u8::from(ptr::eq(p1, p2)));
	let mut map = std::collections::HashMap::new();
	map.insert(1u8, [w, 2]);
	o.push(u8::from(ptr::eq(map.get(&1).unwrap(), map.get(&1).unwrap())));
	let st = Holder { arr: [w, 5] };
	o.push(u8::from(ptr::eq(&st.arr, &st.arr)));
	let held = Arc::new([w, 2]);
	let un: Arc<[u32]> = held.clone();
	o.push(u8::from(ptr::eq(un.first_chunk::<2>().unwrap(), &*held)));
	let nested = [[w, 1], [2, 3]];
	o.push(u8::from(ptr::eq(nested.last().unwrap(), nested.iter().nth(1).unwrap())));
	// Runs of equal elements a callback of std's tells apart only by where each is.
	let same = [w; 6];
	let (runs, _) = same.as_chunks::<2>();
	let last = runs.last().unwrap();
	o.push(runs.partition_point(|run| !ptr::eq(run, last)) as u8);
	let bytes = [n; 6];
	let (runs, _) = bytes[1..].as_chunks::<2>();
	o.push(runs.partition_point(|run| !ptr::eq(run, bytes[3..].first_chunk::<2>().unwrap())) as u8);
	let pairs = [[w; 2]; 4];
	let (runs, _) = pairs.as_chunks::<2>();
	o.push(runs.partition_point(|run| !ptr::eq(run, pairs.last_chunk::<2>().unwrap())) as u8);
	o
}

/// What holds an array in a field.
struct Holder {
	arr: [u32; 2],
}
