//! moq-net's DEFLATE framing of compressed tracks, `model::flate` at moq a2091991, with its
//! `Payload` a list of byte chunks and its segment 16 KiB rather than 1 MiB: each group one
//! raw DEFLATE stream with a sync flush after each frame, whose marker the encoder drops
//! and the decoder restores. Logged are each frame's compressed bytes, compared directly,
//! and what decoding them gives.

use std::fmt::Write as _;

use flate2::{Compress, Decompress, FlushCompress, FlushDecompress, Status};

use crate::harness::{Script, hex, noise, text};

const LEVEL: u32 = 6;
const SYNC_FLUSH_TAIL: [u8; 4] = [0x00, 0x00, 0xff, 0xff];
const CHUNK: usize = 8 * 1024;
const SEGMENT: usize = 16 * 1024;

#[derive(Debug)]
enum Error {
	WrongSize,
	MalformedTrack,
}

/// A frame's bytes, in chunks.
type Payload = Vec<Vec<u8>>;

struct Encoder(Box<Compress>);

impl Encoder {
	fn new() -> Self {
		Self(Box::new(Compress::new(flate2::Compression::new(LEVEL), false)))
	}

	fn reset(&mut self) {
		self.0.reset();
	}

	fn frame(&mut self, payload: &[u8]) -> Vec<u8> {
		if payload.is_empty() {
			return Vec::new();
		}
		let mut out = Vec::with_capacity(payload.len() / 2 + 16);
		let mut tmp = [0u8; CHUNK];
		let mut input = payload;
		loop {
			let before_in = self.0.total_in();
			let before_out = self.0.total_out();
			self.0.compress(input, &mut tmp, FlushCompress::Sync).expect("deflate");
			let consumed = (self.0.total_in() - before_in) as usize;
			let produced = (self.0.total_out() - before_out) as usize;
			out.extend_from_slice(&tmp[..produced]);
			input = &input[consumed..];
			if produced < tmp.len() {
				break;
			}
		}
		assert!(
			out.ends_with(&SYNC_FLUSH_TAIL),
			"a sync flush must end in the deflate marker"
		);
		out.truncate(out.len() - SYNC_FLUSH_TAIL.len());
		out
	}
}

struct Decoder(Box<Decompress>);

impl Decoder {
	fn new() -> Self {
		Self(Box::new(Decompress::new(false)))
	}

	fn frame(&mut self, slice: &Payload, size: usize) -> Result<Payload, Error> {
		if slice.iter().all(|chunk| chunk.is_empty()) {
			return match size {
				0 => Ok(Payload::default()),
				_ => Err(Error::WrongSize),
			};
		}
		let mut out = Output::new(size);
		for chunk in slice {
			self.feed(chunk, &mut out)?;
		}
		self.feed(&SYNC_FLUSH_TAIL, &mut out)?;
		out.finish()
	}

	fn feed(&mut self, mut input: &[u8], out: &mut Output) -> Result<(), Error> {
		loop {
			let before_in = self.0.total_in();
			let before_out = self.0.total_out();
			let mut probe = [0u8; 1];
			let dst = out.spare().unwrap_or(&mut probe);
			let room = dst.len();
			let status = self
				.0
				.decompress(input, dst, FlushDecompress::Sync)
				.map_err(|_| Error::MalformedTrack)?;
			if matches!(status, Status::StreamEnd) {
				return Err(Error::MalformedTrack);
			}
			let consumed = (self.0.total_in() - before_in) as usize;
			let produced = (self.0.total_out() - before_out) as usize;
			out.advance(produced)?;
			input = &input[consumed..];
			if input.is_empty() && produced < room {
				return Ok(());
			}
			if consumed == 0 && produced == 0 {
				return Ok(());
			}
		}
	}
}

struct Output {
	size: usize,
	sealed: Vec<Vec<u8>>,
	open: Vec<u8>,
	filled: usize,
}

impl Output {
	fn new(size: usize) -> Self {
		Self {
			size,
			sealed: Vec::new(),
			open: Vec::new(),
			filled: 0,
		}
	}

	fn written(&self) -> usize {
		self.sealed.len() * SEGMENT + self.filled
	}

	fn spare(&mut self) -> Option<&mut [u8]> {
		if self.filled == self.open.len() {
			if self.written() == self.size {
				return None;
			}
			if self.filled == self.segment_len() {
				self.sealed.push(std::mem::take(&mut self.open));
				self.filled = 0;
			}
			let full = self.segment_len();
			let len = (self.open.len() * 2).clamp(CHUNK.min(full), full);
			self.open.reserve_exact(len - self.open.len());
			self.open.resize(len, 0);
		}
		Some(&mut self.open[self.filled..])
	}

	fn segment_len(&self) -> usize {
		(self.size - self.sealed.len() * SEGMENT).min(SEGMENT)
	}

	fn advance(&mut self, produced: usize) -> Result<(), Error> {
		if produced == 0 {
			return Ok(());
		}
		if self.filled == self.open.len() {
			return Err(Error::WrongSize);
		}
		self.filled += produced;
		Ok(())
	}

	fn finish(mut self) -> Result<Payload, Error> {
		if self.written() != self.size {
			return Err(Error::WrongSize);
		}
		if self.filled > 0 {
			self.sealed.push(self.open);
		}
		Ok(self.sealed)
	}
}

/// `slice` in chunks of the sizes the script picks, as a frame's slice arrives.
fn chunked(slice: &[u8], s: &mut Script<'_>) -> Payload {
	let mut chunks = Vec::new();
	let mut rest = slice;
	while !rest.is_empty() {
		let (chunk, next) = rest.split_at((usize::from(s.byte()) * 64 + 1).min(rest.len()));
		chunks.push(chunk.to_vec());
		rest = next;
	}
	chunks
}

/// Decode `slice` as a frame of `size` bytes, logging whether it gives `frame` back, or the
/// error, and the segments' lengths.
fn decoded(log: &mut String, dec: &mut Decoder, slice: &Payload, size: usize, frame: &[u8]) {
	match dec.frame(slice, size) {
		Ok(segments) => {
			let lens: Vec<usize> = segments.iter().map(Vec::len).collect();
			let _ = writeln!(log, " -> {lens:?} {}", segments.concat() == frame);
		}
		Err(err) => {
			let _ = writeln!(log, " -> {err:?}");
		}
	}
}

/// Groups of frames the script picks, of text, noise, zeros, or nothing, each group from a
/// fresh encoder and decoder or one reset: each frame's compressed bytes, and the frame
/// decoded from them in chunks.
pub(crate) fn group(data: &[u8], log: &mut String) {
	let mut s = Script::new(data);
	let mut enc = Encoder::new();
	let mut dec = Decoder::new();
	while let Some(op) = s.next() {
		match op % 8 {
			0 => {
				enc.reset();
				dec = Decoder::new();
				let _ = writeln!(log, "reset");
				continue;
			}
			1 => {
				enc = Encoder::new();
				dec = Decoder::new();
				let _ = writeln!(log, "fresh");
				continue;
			}
			_ => {}
		}
		let len = usize::from(s.byte()) * usize::from(op >> 3).max(1) * 4;
		let frame = match op % 4 {
			0 | 1 => text(len, s.byte()),
			2 => noise(len),
			_ => vec![0; len * usize::from(op % 8 == 7)],
		};
		let slice = enc.frame(&frame);
		let _ = write!(log, "{} ", frame.len());
		hex(log, &slice);
		let chunks = chunked(&slice, &mut s);
		decoded(log, &mut dec, &chunks, frame.len(), &frame);
	}
}

/// A frame's slice the script truncates, flips a bit of, extends, or replaces with its own
/// bytes, declared at its size or another, then a slice that ends the stream with a final
/// block: each decoded by a decoder that saw the frames before it.
pub(crate) fn malformed(data: &[u8], log: &mut String) {
	let mut s = Script::new(data);
	let mut enc = Encoder::new();
	let mut dec = Decoder::new();
	while let Some(op) = s.next() {
		let frame = text(usize::from(s.byte()) * 8, s.byte());
		let mut slice = enc.frame(&frame);
		match op % 5 {
			0 => slice.truncate(usize::from(s.byte()) % (slice.len() + 1)),
			1 if !slice.is_empty() => {
				let at = usize::from(s.byte()) % slice.len();
				slice[at] ^= 1 << (s.byte() % 8);
			}
			2 => {
				let len = usize::from(s.byte() % 16);
				slice.extend_from_slice(s.take(len));
			}
			3 => {
				let len = usize::from(s.byte());
				slice = s.take(len).to_vec();
			}
			_ => {}
		}
		let size = match s.byte() % 4 {
			0 => frame.len() + 1,
			1 => frame.len().saturating_sub(1),
			_ => frame.len(),
		};
		let _ = write!(log, "{op} {size} ");
		hex(log, &slice);
		let chunks = chunked(&slice, &mut s);
		decoded(log, &mut dec, &chunks, size, &frame);
	}
	// A final block, which would let every later frame go unread.
	let mut c = Compress::new(flate2::Compression::new(LEVEL), false);
	let frame = b"the quick brown fox";
	let mut slice = vec![0; 64];
	let status = c.compress(frame, &mut slice, FlushCompress::Finish);
	slice.truncate(c.total_out() as usize);
	let _ = write!(log, "final {status:?} ");
	decoded(log, &mut Decoder::new(), &vec![slice], frame.len(), frame);
}

/// The upstream reproduction (Frommi/miniz_oxide#210): a frame of noise from 31,751 bytes
/// on, whose block closes in its last 258 bytes, compressed through 8 KiB buffers, where
/// miniz_oxide's sync flush returned early. Its compressed bytes, and the frame back.
pub(crate) fn upstream(data: &[u8], log: &mut String) {
	let len = 31_751 + usize::from(Script::new(data).byte());
	let frame = noise(len);
	let slice = Encoder::new().frame(&frame);
	let _ = write!(log, "{len} ");
	hex(log, &slice);
	decoded(log, &mut Decoder::new(), &vec![slice], len, &frame);
}

/// Incompressible frames around a block's size in one group, whose slices outgrow the
/// 8 KiB buffer so both loops run more than once.
pub(crate) fn incompressible(data: &[u8], log: &mut String) {
	let mut s = Script::new(data);
	let noise = noise(4 * 32 * 1024 + 1024);
	let mut enc = Encoder::new();
	let mut dec = Decoder::new();
	let mut rest = noise.as_slice();
	for _ in 0..4 {
		let len = 31 * 1024 + usize::from(s.byte()) * 6;
		let (frame, next) = rest.split_at(len);
		rest = next;
		let slice = enc.frame(frame);
		let _ = write!(log, "{len} {} ", slice.len());
		hex(log, &slice[slice.len() - 32..]);
		let chunks = chunked(&slice, &mut s);
		decoded(log, &mut dec, &chunks, len, frame);
	}
}
