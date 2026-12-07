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

/// Compare addresses after both references have been obtained.
fn same_place<T>(left: &T, right: &T) -> bool {
	ptr::eq(left, right)
}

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
			u8::from(same_place(&*m, &*n)),
			u8::from(same_place(&*m, &*x)),
			u8::from(ptr::addr_eq(Arc::as_ptr(&k), Rc::as_ptr(&l))),
			u8::from(ptr::eq(&*k, &bytes)),
			u8::from(same_place(&list[0], &list[1])),
			u8::from(same_place(&pushed[0], &pushed[1])),
			u8::from(same_place(&pushed[0].at, &spot.at)),
			u8::from(same_place(held[0].as_ref().unwrap(), held[1].as_ref().unwrap())),
			u8::from(same_place(&*origin, &*other)),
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
			u8::from(same_place(&*again, &*m)),
			u8::from(same_place(&*again, &moved)),
			u8::from(same_place(&*n, &*again)),
			u8::from(same_place(&*swapped, &*n)),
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
			u8::from(same_place(&repeated[0], &repeated[1])),
			u8::from(same_place(&copied[0], &list[0])),
			u8::from(same_place(&cloned[1].at, &pushed[1].at)),
			u8::from(same_place(&extended[0], &list[0])),
			u8::from(same_place(&extended[2], &list[0])),
			u8::from(same_place(&extended[4], &extended[5])),
			u8::from(same_place(&extended[6], &list[0])),
			u8::from(same_place(opted.as_ref().unwrap(), held[0].as_ref().unwrap())),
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
		Rc::make_mut(&mut maybe);
		Arc::make_mut(&mut spotted);
		out.extend([
			u8::from(weak.is_some_and(|(r, a)| r.upgrade().is_some() || a.upgrade().is_some())),
			u8::from(strong.is_some_and(|(r, a)| {
				same_place(r.as_ref().as_ref().unwrap(), maybe.as_ref().as_ref().unwrap())
					|| same_place(&a.at, &spotted.at)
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
		let s: &[u32] = &a;
		let first = s.first_chunk::<2>().unwrap();
		let again = a[..3].first_chunk::<2>().unwrap();
		let (_, rest) = a.split_first_chunk::<1>().unwrap();
		let middle = rest.first_chunk::<2>().unwrap();
		out.extend([
			u8::from(ptr::eq(&a, &a)),
			u8::from(ptr::eq(&a, &b)),
			u8::from(ptr::eq(first, again)),
			u8::from(ptr::eq(first, middle)),
			u8::from(ptr::eq(&a, ptr::null())),
		]);
		let chunk = a.first_chunk_mut::<2>().unwrap();
		chunk[1] ^= 0x8000;
		let made = a.first_chunk::<2>().unwrap();
		let middle = a[1..].first_chunk::<2>().unwrap();
		out.push(u8::from(ptr::eq(made, middle)));
		if let [x, .., y] = &mut a {
			*x ^= 1;
			mem::swap(x, y);
		}
		let one = std::array::from_mut(&mut a[2]);
		one[0] ^= 0x10;
		let whole: &mut [u32; 4] = &mut a;
		out.push(u8::from(ptr::eq(&*whole, &*whole)));
		out.extend(a.iter().map(|&x| (x ^ x >> 8) as u8));
		// A copy of nested arrays, which can be mutated independently.
		let nested = [[w, 1], [2, 3]];
		let mut read = nested;
		read[0][0] ^= 0xff;
		out.extend([nested[0][0] as u8, read[0][0] as u8]);
		let original = if n == 0 { Payload::Empty } else { Payload::Value(n) };
		out.extend([mutate_parameter(original), payload_value(&original)]);
		out.extend(runs(n));
		out.extend(lent(n));
	}
}

#[derive(Clone, Copy)]
enum Payload {
	Value(u8),
	Empty,
}

fn set_payload(payload: &mut Payload) {
	match payload {
		Payload::Value(n) => *n ^= 0xff,
		Payload::Empty => *payload = Payload::Value(1),
	}
}

fn payload_value(payload: &Payload) -> u8 {
	match payload {
		Payload::Value(n) => *n,
		Payload::Empty => 0,
	}
}

fn mutate_parameter(mut payload: Payload) -> u8 {
	set_payload(&mut payload);
	payload_value(&payload)
}

/// Pointers to arrays in a `Vec`, compared where they point.
fn runs(n: u8) -> [u8; 4] {
	let mut v = vec![
		[n, n ^ 1].map(|b| char::from(b).to_string()),
		[String::new(), String::from("x")],
	];
	v[1][0].push('y');
	let first = &v[0];
	let last = v.last().unwrap();
	[
		u8::from(same_place(first, &v[0])),
		u8::from(ptr::eq(first, last)),
		u8::from(same_place(last, &v[1])),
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
	o.push(u8::from(same_place(
		chunks.first().unwrap(),
		a.first_chunk::<2>().unwrap(),
	)));
	let (_, back) = a.as_rchunks::<2>();
	o.push(u8::from(same_place(back.last().unwrap(), a.last_chunk::<2>().unwrap())));
	let (vc, _) = v.as_chunks::<2>();
	o.push(u8::from(same_place(
		vc.iter().nth(1).unwrap(),
		v.last_chunk::<2>().unwrap(),
	)));
	o.push(u8::from(same_place(
		a[1..3].first_chunk::<2>().unwrap(),
		a[1..].first_chunk::<2>().unwrap(),
	)));
	o.push(u8::from(same_place(
		v[1..3].first_chunk::<2>().unwrap(),
		v[1..].first_chunk::<2>().unwrap(),
	)));
	o.push(u8::from(same_place(
		v.windows(2).nth(1).unwrap().first_chunk::<2>().unwrap(),
		v[1..].first_chunk::<2>().unwrap(),
	)));
	o.push(u8::from(same_place(
		v.chunks(2).nth(1).unwrap().first_chunk::<2>().unwrap(),
		v.last_chunk::<2>().unwrap(),
	)));
	o.push(u8::from(same_place(
		a.chunks_exact(2).next().unwrap().first_chunk::<2>().unwrap(),
		a.first_chunk::<2>().unwrap(),
	)));
	let (l, _) = a.split_at(2);
	o.push(u8::from(same_place(
		l.first_chunk::<2>().unwrap(),
		a.first_chunk::<2>().unwrap(),
	)));
	let pairs = vec![[w, 1], [2, 3]];
	o.push(u8::from(same_place(
		pairs.iter().next().unwrap(),
		pairs.first().unwrap(),
	)));
	let boxed = Box::new([w, 2]);
	o.push(u8::from(same_place(&*boxed, &*boxed)));
	let opt = Some([w, 2]);
	o.push(u8::from(same_place(opt.as_ref().unwrap(), opt.as_ref().unwrap())));
	let rc = Rc::new([w, 2]);
	let rc2 = Rc::clone(&rc);
	o.push(u8::from(ptr::eq(&*rc, &*rc2)));
	let cell = std::cell::RefCell::new([w, 2]);
	let (borrowed, again) = (cell.borrow(), cell.borrow());
	o.push(u8::from(same_place(&*borrowed, &*again)));
	let mut map = std::collections::HashMap::new();
	map.insert(1u8, [w, 2]);
	o.push(u8::from(same_place(map.get(&1).unwrap(), map.get(&1).unwrap())));
	let st = Holder { arr: [w, 5] };
	o.push(u8::from(ptr::eq(&st.arr, &st.arr)));
	let held = Arc::new([w, 2]);
	let un: Arc<[u32]> = held.clone();
	o.push(u8::from(same_place(un.first_chunk::<2>().unwrap(), &*held)));
	let nested = [[w, 1], [2, 3]];
	o.push(u8::from(same_place(
		nested.last().unwrap(),
		nested.iter().nth(1).unwrap(),
	)));
	// Runs of equal elements a callback of std's tells apart only by where each is.
	let same = [w; 6];
	let (runs, _) = same.as_chunks::<2>();
	let last = runs.last().unwrap();
	o.push(runs.partition_point(|run| !ptr::eq(run, last)) as u8);
	let bytes = [n; 6];
	let (runs, _) = bytes[1..].as_chunks::<2>();
	let last = bytes[3..].first_chunk::<2>().unwrap();
	o.push(runs.partition_point(|run| !ptr::eq(run, last)) as u8);
	let pairs = [[w; 2]; 4];
	let (runs, _) = pairs.as_chunks::<2>();
	let last = pairs.last_chunk::<2>().unwrap();
	o.push(runs.partition_point(|run| !ptr::eq(run, last)) as u8);
	o
}

/// What holds an array in a field.
struct Holder {
	arr: [u32; 2],
}
