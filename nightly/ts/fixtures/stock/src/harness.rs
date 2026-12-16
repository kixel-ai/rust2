//! The entry point both sides of the differential test run. The first byte picks a
//! case and the rest is its input.

use bytes::Bytes;
use std::convert::Infallible;

use rand::{Rng, RngExt, TryRng};

/// What a case runs on the rest of the input.
type Case = fn(&[u8], &mut Vec<u8>);

/// Each case's name and what it runs. The first byte picks one modulo their count, so a
/// case added at the end moves no other.
fn cases() -> Vec<(&'static str, Case)> {
	vec![
		("slices", slices),
		("made", made),
		("events", events),
		("random", random),
		("buf::bytes_mut", crate::buf::bytes_mut),
		("buf::reads", crate::buf::reads),
		("buf::writes", crate::buf::writes),
		("buf::edits", crate::buf::edits),
		("buf::far", crate::buf::far),
		("buf::dyns", crate::buf::dyns),
		("maps::map", crate::maps::map),
		("maps::table", crate::maps::table),
		("maps::capacity", crate::maps::capacity),
		("maps::linked", crate::maps::linked),
		("maps::linked_iters", crate::maps::linked_iters),
		("buf::chains", crate::buf::chains),
		("maps::nested", crate::maps::nested),
		("buf::late", crate::buf::late),
		("maps::own_hasher", crate::maps::own_hasher),
		("maps::own_from_iter", crate::maps::own_from_iter),
		("maps::equal", crate::maps::equal),
		("maps::default_hasher", crate::maps::default_hasher),
		("buf::reclaims", crate::buf::reclaims),
		("buf::vec_spares", crate::buf::vec_spares),
		("buf::chunks", crate::buf::chunks),
		("buf::owners", crate::buf::owners),
		("buf::strings", crate::buf::strings),
		("ranges", crate::ranges::ranges),
		("buf::deques", crate::buf::deques),
		("buf::vectored", crate::buf::vectored),
		("fixed::strings", crate::fixed::strings),
		("buf::slices", crate::buf::slices),
		("small::ops", crate::small::ops),
		("small::copies", crate::small::copies),
		("small::zero", crate::small::zero),
		("small::waiters", crate::small::waiters),
		("buf::scalar_encodes", crate::buf::scalar_encodes),
		("seeded", seeded),
		("fixed::copies", crate::fixed::copies),
		("cast::casts", crate::cast::casts),
	]
}

/// Run one case.
pub fn run(input: &[u8]) -> Vec<u8> {
	let mut out = Vec::new();
	let Some((&op, data)) = input.split_first() else {
		return out;
	};
	let cases = cases();
	let (_, case) = cases[usize::from(op) % cases.len()];
	case(data, &mut out);
	out
}

/// The first byte that picks the case named `name`, which `caller.ts` targets by.
pub fn op(name: &str) -> u8 {
	match cases().iter().position(|&(n, _)| n == name) {
		Some(i) => i as u8,
		None => panic!("no case {name}"),
	}
}

/// `Bytes`'s slices by every kind of range, out of bounds included, which panic as
/// `bytes` does, and what they compare equal to.
fn slices(data: &[u8], out: &mut Vec<u8>) {
	let [kind, a, b, rest @ ..] = data else {
		return;
	};
	let bytes = Bytes::copy_from_slice(rest);
	// One past `usize::MAX`, which an inclusive range can't end at.
	let past = *b == 0xff;
	let (a, b) = (*a as usize % (rest.len() + 2), *b as usize % (rest.len() + 2));
	if kind & 0x80 != 0 {
		// Unused, but still checked: past the end, it panics.
		let _ = bytes.slice(b..);
	}
	let part = match kind % 7 {
		0 => bytes.slice(a..b),
		1 => bytes.slice(a..),
		2 => bytes.slice(..b),
		3 => bytes.slice(..),
		4 if past => bytes.slice(a..=usize::MAX),
		4 => bytes.slice(a..=b),
		5 if past => bytes.slice(..=usize::MAX),
		5 => bytes.slice(..=b),
		_ => {
			// Drained: `start` moves past `end`, or at `usize::MAX` the range is exhausted.
			let mut range = if past { usize::MAX..=usize::MAX } else { a..=b };
			while range.next().is_some() {}
			bytes.slice(range)
		}
	};
	out.push(part.len() as u8);
	out.push(part.is_empty() as u8);
	out.extend_from_slice(&part);
	out.push((part == bytes) as u8);
	out.push((part.clone() == part[..]) as u8);
	out.push((bytes.slice(a.min(rest.len())..).slice(..0) == Bytes::new()) as u8);
	let vec: Vec<u8> = part.into();
	out.extend_from_slice(&vec);
}

/// An owner `Bytes::from_owner` reads once, and drops nothing JS sees.
struct Owner {
	data: Vec<u8>,
	skip: usize,
}

impl AsRef<[u8]> for Owner {
	fn as_ref(&self) -> &[u8] {
		&self.data[self.skip.min(self.data.len())..]
	}
}

/// `Bytes` made each way, printed with `Debug`.
fn made(data: &[u8], out: &mut Vec<u8>) {
	let Some((&skip, rest)) = data.split_first() else {
		return;
	};
	let made = [
		Bytes::from(rest.to_vec()),
		Bytes::from_static(b"\0\t\r\n\\\"'~\x7f\x80\xff"),
		Bytes::from("text"),
		Bytes::from(&b"static"[..]),
		Bytes::default(),
		Bytes::from_owner(Owner {
			data: rest.to_vec(),
			skip: skip as usize,
		}),
	];
	let mut source = rest.to_vec();
	let copied = Bytes::copy_from_slice(&source);
	// Written in place, where a `Bytes` that shared it would see the write.
	source.clear();
	source.push(0);
	out.extend_from_slice(format!("{copied:?}").as_bytes());
	for bytes in made {
		let candidate = Some(bytes.clone());
		out.push(u8::from(candidate == Some(copied.clone())));
		out.push(u8::from(candidate != Some(Bytes::copy_from_slice(&bytes))));
		out.extend_from_slice(format!("{bytes:?} {}\n", bytes.len()).as_bytes());
	}
}

/// `tracing`'s events, which evaluate nothing without a subscriber: no field marks `out`,
/// one in a branch included.
fn events(data: &[u8], out: &mut Vec<u8>) {
	if data.len() > 1 {
		tracing::debug!("branch");
	}
	tracing::trace!(n = mark(out, 1), "trace");
	tracing::debug!(?data, n = mark(out, 2));
	tracing::info!(n = %mark(out, 3), "info {}", data.len());
	tracing::warn!(target: "stock", "warn {}", mark(out, 4));
	tracing::error!(n = mark(out, 5));
	tracing::event!(tracing::Level::INFO, n = mark(out, 6), "event");
	out.push(data.len() as u8);
}

/// Push `n`, and return it.
fn mark(out: &mut Vec<u8>, n: u8) -> u8 {
	out.push(n);
	n
}

/// `rand::rng()`'s values: each in its range, an empty range panicking as `rand`'s does,
/// and every value of a small range drawn.
fn random(data: &[u8], out: &mut Vec<u8>) {
	let [kind, a, b, ..] = *data else {
		return;
	};
	let mut rng = rand::rng();
	let in_range = match kind % 11 {
		0 => {
			let x = rng.random_range(a..b);
			a <= x && x < b
		}
		1 => {
			let x = rng.random_range(a..=b);
			a <= x && x <= b
		}
		2 => {
			let (lo, hi) = (i32::from(a as i8) * 1000, i32::from(b as i8) * 1000);
			let x = rng.random_range(lo..hi);
			lo <= x && x < hi
		}
		3 => {
			let lo = u64::MAX - u64::from(a) * (1 << 40);
			let x = rng.random_range(lo..=u64::MAX);
			lo <= x
		}
		4 => {
			let (lo, hi) = (i128::from(a as i8) << 100, i128::from(b as i8) << 100);
			let x = rng.random_range(lo..hi);
			lo <= x && x < hi
		}
		5 => {
			// Each of the four values, past 2^53, within 256 draws.
			let lo = (1u64 << 60) + u64::from(a);
			let mut seen = [false; 4];
			for _ in 0..256 {
				seen[(rng.random_range(lo..lo + 4) - lo) as usize] = true;
			}
			seen.iter().all(|&s| s)
		}
		6 => {
			let (lo, hi) = (i64::MIN + i64::from(a), i64::MAX - i64::from(b));
			let x = rng.random_range(lo..=hi);
			lo <= x && x <= hi
		}
		7 => rng.random_range(..b) < b,
		8 => {
			// Up to each type's maximum, as `b` of 255 is.
			let hi = u64::MAX - u64::from(a);
			rng.random_range(..=b) <= b && rng.random_range(..=hi) <= hi
		}
		9 => {
			// The thread's draws through a wrapper of the crate's own, as kio's `Rng` forwards them.
			let mut forward = Forward(rng);
			let (x, y) = (forward.try_next_u32().unwrap(), forward.try_next_u64().unwrap());
			let mut bytes = [0u8; 3];
			forward.try_fill_bytes(&mut bytes).unwrap();
			let z = forward.random_range(a..=b.max(a));
			u64::from(x) == u64::from(x) && y == y && z >= a
		}
		_ => {
			let (x, y): (u64, i16) = (rng.random(), rng.random());
			let flag: bool = rand::rng().random();
			x == x && y == y && (flag || !flag)
		}
	};
	out.push(in_range as u8);
}

/// The thread's generator behind a type of the crate's own, whose draws are its own.
struct Forward(rand::rngs::ThreadRng);

impl TryRng for Forward {
	type Error = Infallible;

	fn try_next_u32(&mut self) -> Result<u32, Infallible> {
		self.0.try_next_u32()
	}

	fn try_next_u64(&mut self) -> Result<u64, Infallible> {
		self.0.try_next_u64()
	}

	fn try_fill_bytes(&mut self, dst: &mut [u8]) -> Result<(), Infallible> {
		self.0.try_fill_bytes(dst)
	}
}

/// A generator of the crate's own, which `rand` samples from its two draws: xorshift64*, whose
/// `u32` is its high half, so a value is `rand`'s only if the sampling is, bit for bit.
struct Xorshift(u64);

impl Xorshift {
	fn step(&mut self) -> u64 {
		self.0 ^= self.0 >> 12;
		self.0 ^= self.0 << 25;
		self.0 ^= self.0 >> 27;
		self.0.wrapping_mul(0x2545_f491_4f6c_dd1d)
	}
}

impl TryRng for Xorshift {
	type Error = Infallible;

	fn try_next_u32(&mut self) -> Result<u32, Infallible> {
		Ok((self.step() >> 32) as u32)
	}

	fn try_next_u64(&mut self) -> Result<u64, Infallible> {
		Ok(self.step())
	}

	fn try_fill_bytes(&mut self, dst: &mut [u8]) -> Result<(), Infallible> {
		for byte in dst {
			*byte = self.step() as u8;
		}
		Ok(())
	}
}

/// Up to 16 big-endian bytes of `data` from `from` on, zero-padded on the right.
fn word(data: &[u8], from: usize) -> u128 {
	let mut buf = [0u8; 16];
	let part = data.get(from..).unwrap_or(&[]);
	let n = part.len().min(16);
	buf[..n].copy_from_slice(&part[..n]);
	u128::from_be_bytes(buf)
}

/// Draws of every width and range form of a type, from the bounds `a` and `b`.
macro_rules! sample {
	($rng:expr, $out:expr, $a:expr, $b:expr, $t:ty) => {{
		let (x, y) = ($a as $t, $b as $t);
		let (lo, hi) = (x.min(y), x.max(y));
		let near = lo.saturating_add((($b >> 8) % 7) as $t);
		$out.extend($rng.random::<$t>().to_be_bytes());
		if lo < hi {
			$out.extend($rng.random_range(lo..hi).to_be_bytes());
		}
		if lo < near {
			$out.extend($rng.random_range(lo..near).to_be_bytes());
		}
		$out.extend($rng.random_range(lo..=hi).to_be_bytes());
		$out.extend($rng.random_range(lo..=near).to_be_bytes());
		$out.extend($rng.random_range(<$t>::MIN..=<$t>::MAX).to_be_bytes());
		$out.extend($rng.random_range(lo..=lo).to_be_bytes());
	}};
	// Of an unsigned type, which `..hi` and `..=hi` also sample.
	($rng:expr, $out:expr, $a:expr, $b:expr, $t:ty, to) => {{
		sample!($rng, $out, $a, $b, $t);
		let hi = ($a as $t).max($b as $t);
		if hi > 0 {
			$out.extend($rng.random_range(..hi).to_be_bytes());
		}
		$out.extend($rng.random_range(..=hi).to_be_bytes());
	}};
}

/// `RngExt`'s `random` and `random_range` of a generator of the crate's own, which the
/// seed in the input picks the stream of: every integer type and `bool`, each form of range,
/// a range of every value, which takes another draw, and a range that is empty, which panics.
/// The values agree only if each draw is the next that `rand` takes, in its order.
fn seeded(data: &[u8], out: &mut Vec<u8>) {
	let mut rng = Xorshift(word(data, 0) as u64 | 1);
	let (a, b) = (word(data, 8), word(data, 24));
	// Bounds of every width: the whole word, and its high bits shifted down by the next byte.
	let shift = u32::from(data.get(40).copied().unwrap_or(0) % 128);
	let (a, b) = (a >> shift, b >> shift);
	out.push(u8::from(rng.random::<bool>()));
	sample!(rng, out, a, b, u8, to);
	sample!(rng, out, a, b, u16, to);
	sample!(rng, out, a, b, u32, to);
	sample!(rng, out, a, b, u64, to);
	sample!(rng, out, a, b, u128, to);
	sample!(rng, out, a, b, i8);
	sample!(rng, out, a, b, i16);
	sample!(rng, out, a, b, i32);
	sample!(rng, out, a, b, i64);
	sample!(rng, out, a, b, i128);
	let (lo, hi) = ((a as usize).min(b as usize), (a as usize).max(b as usize));
	out.extend(rng.random_range(lo..=hi).to_be_bytes());
	let mut bytes = [0u8; 5];
	rng.fill_bytes(&mut bytes);
	out.extend(bytes);
	out.push(u8::from(rng.random::<bool>()));
	// An empty range panics before it draws.
	if data.get(41).is_some_and(|&b| b % 5 == 0) {
		out.extend(rng.random_range(hi..hi).to_be_bytes());
	}
}
