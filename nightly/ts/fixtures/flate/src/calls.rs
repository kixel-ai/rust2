//! flate2's streams called directly, as scripts pick: each call's result as flate2 prints
//! it, its error's message, `Display`, and dictionary, what it consumed and wrote, the
//! whole output buffer, and the totals after it.

use std::fmt::Write as _;

use flate2::{Compress, Compression, Decompress, FlushCompress, FlushDecompress};

use crate::harness::{Script, hex, noise, text};

fn flush_compress(b: u8) -> FlushCompress {
	match b % 5 {
		0 => FlushCompress::None,
		1 => FlushCompress::Partial,
		2 => FlushCompress::Sync,
		3 => FlushCompress::Full,
		_ => FlushCompress::Finish,
	}
}

fn flush_decompress(b: u8) -> FlushDecompress {
	match b % 3 {
		0 => FlushDecompress::None,
		1 => FlushDecompress::Sync,
		_ => FlushDecompress::Finish,
	}
}

/// Input the script picks: its own bytes, text that compresses, or noise.
fn input(s: &mut Script<'_>) -> Vec<u8> {
	let kind = s.byte();
	let len = usize::from(s.byte()) * usize::from(kind >> 2 & 15).max(1);
	match kind % 3 {
		0 => s.take(len).to_vec(),
		1 => text(len, kind),
		_ => noise(len),
	}
}

/// What a call consumed, wrote, and left in its buffer, and the totals after it.
fn moved(log: &mut String, (before_in, before_out): (u64, u64), (total_in, total_out): (u64, u64), buffer: &[u8]) {
	let _ = write!(
		log,
		" consumed {} produced {} totals {total_in} {total_out} buffer ",
		total_in - before_in,
		total_out - before_out
	);
	hex(log, buffer);
	log.push('\n');
}

/// A `Compress` of the level and header the script picks, a level past 9 failing flate2's
/// backend's assertion, then calls of it: reset, or a compress of input into a buffer of
/// the room and with the flush the script picks.
pub(crate) fn compress(data: &[u8], log: &mut String) {
	let mut s = Script::new(data);
	let level = u32::from(s.byte() % 11);
	let zlib = s.byte() & 1 == 1;
	let mut c = Compress::new(Compression::new(level), zlib);
	let _ = writeln!(log, "level {level} zlib {zlib}");
	while let Some(op) = s.next() {
		if op % 8 == 0 {
			c.reset();
			let _ = writeln!(log, "reset totals {} {}", c.total_in(), c.total_out());
			continue;
		}
		let input = input(&mut s);
		let mut buffer = vec![0xa5; usize::from(s.byte()) * usize::from(op >> 3).max(1)];
		let flush = flush_compress(s.byte());
		let before = (c.total_in(), c.total_out());
		let result = c.compress(&input, &mut buffer, flush);
		let _ = write!(log, "compress {} {flush:?} {result:?}", input.len());
		if let Err(err) = &result {
			let _ = write!(log, " {err} {:?}", err.message());
		}
		moved(log, before, (c.total_in(), c.total_out()), &buffer);
	}
}

/// A `Decompress` of the header the script picks, over a stream it compressed, corrupted
/// where the script picks or not, or the script's own bytes, fed in pieces of the sizes,
/// into buffers of the room, and with the flushes it picks.
pub(crate) fn decompress(data: &[u8], log: &mut String) {
	let mut s = Script::new(data);
	let zlib = s.byte() & 1 == 1;
	let kind = s.byte();
	let mut stream = match kind % 3 {
		0 => {
			let len = usize::from(s.byte());
			s.take(len).to_vec()
		}
		_ => {
			let plain = input(&mut s);
			let mut c = Compress::new(Compression::new(u32::from(kind >> 2) % 10), zlib);
			let mut stream = vec![0; plain.len() * 2 + 64];
			let flush = match kind & 2 {
				0 => FlushCompress::Finish,
				_ => FlushCompress::Sync,
			};
			let _ = c.compress(&plain, &mut stream, flush);
			stream.truncate(c.total_out() as usize);
			stream
		}
	};
	// A byte flipped, or the stream cut short, where the script says.
	match s.byte() % 4 {
		1 if !stream.is_empty() => {
			let at = usize::from(s.byte()) % stream.len();
			stream[at] ^= s.byte() | 1;
		}
		2 => stream.truncate(usize::from(s.byte())),
		_ => {}
	}
	let mut d = Decompress::new(zlib);
	let _ = writeln!(log, "zlib {zlib} stream {}", stream.len());
	let mut rest = stream.as_slice();
	while let Some(op) = s.next() {
		if op % 16 == 0 {
			let zlib = op & 16 != 0;
			d.reset(zlib);
			rest = stream.as_slice();
			let _ = writeln!(log, "reset {zlib} totals {} {}", d.total_in(), d.total_out());
			continue;
		}
		let piece = &rest[..usize::from(s.byte()).min(rest.len())];
		let mut buffer = vec![0x5a; usize::from(s.byte() % 64) * usize::from(op >> 4).max(1)];
		let flush = flush_decompress(op);
		let before = (d.total_in(), d.total_out());
		let result = d.decompress(piece, &mut buffer, flush);
		let _ = write!(log, "decompress {} {flush:?} {result:?}", piece.len());
		if let Err(err) = &result {
			let _ = write!(log, " {err} {:?} {:?}", err.message(), err.needs_dictionary());
		}
		moved(log, before, (d.total_in(), d.total_out()), &buffer);
		rest = &rest[(d.total_in() - before.0) as usize..];
	}
}

/// Input compressed into buffers of one size, sync-flushed in pieces, then inflated into
/// buffers of another, as the zlib loop runs each until a call leaves room: whether it
/// comes back, with each side's bytes. The compressing buffer holds at least 16 bytes, as
/// zlib starts another flush after one that filled its buffer, so with room for no more
/// than an empty block the loop never ends.
pub(crate) fn roundtrip(data: &[u8], log: &mut String) {
	let mut s = Script::new(data);
	let level = u32::from(s.byte() % 10);
	let (room_in, room_out) = (usize::from(s.byte()) + 16, usize::from(s.byte()) + 1);
	let mut c = Compress::new(Compression::new(level), false);
	let mut d = Decompress::new(false);
	while s.next().is_some() {
		let plain = input(&mut s);
		let mut slice = Vec::new();
		let mut tmp = vec![0; room_in];
		let mut rest = plain.as_slice();
		loop {
			let before = c.total_in();
			let produced = c.total_out();
			c.compress(rest, &mut tmp, FlushCompress::Sync).expect("deflate");
			let produced = (c.total_out() - produced) as usize;
			slice.extend_from_slice(&tmp[..produced]);
			rest = &rest[(c.total_in() - before) as usize..];
			if produced < tmp.len() {
				break;
			}
		}
		let mut back = Vec::new();
		let mut tmp = vec![0; room_out];
		let mut rest = slice.as_slice();
		loop {
			let before = d.total_in();
			let produced = d.total_out();
			let status = d.decompress(rest, &mut tmp, FlushDecompress::Sync);
			let produced = (d.total_out() - produced) as usize;
			back.extend_from_slice(&tmp[..produced]);
			rest = &rest[(d.total_in() - before) as usize..];
			if status.is_err() || rest.is_empty() && produced < tmp.len() {
				let _ = write!(log, "{status:?} ");
				break;
			}
		}
		let _ = write!(log, "{} -> {} back {} ", plain.len(), slice.len(), back == plain);
		hex(log, &slice);
		log.push('\n');
	}
}
