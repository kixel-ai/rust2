//! The same program runs as native Rust, wasm-bindgen, and translated TypeScript.
use rust2_zlib::{
	CompressFlush as C, Decoder, DecoderConfig, DecompressFlush as D, Encoder, EncoderConfig, Error, Format, Level,
	Status, WindowBits,
};
use std::fmt::Write as _;

const TAIL: [u8; 4] = [0, 0, 255, 255];

fn frame(enc: &mut Encoder, mut input: &[u8]) -> Vec<u8> {
	let mut bytes = Vec::new();
	let mut block = [0; 8192];
	loop {
		let step = enc.compress(input, &mut block, C::Sync).unwrap();
		bytes.extend_from_slice(&block[..step.produced]);
		input = &input[step.consumed..];
		if step.produced < block.len() {
			break;
		}
	}
	assert!(input.is_empty());
	assert!(bytes.ends_with(&TAIL));
	bytes.truncate(bytes.len() - 4);
	bytes
}

// A final block terminates a group early. Probe one extra byte after the declared
// size, even if a segment boundary lands exactly there.
fn decode(dec: &mut Decoder, bytes: &[u8], size: usize) -> Result<Vec<u8>, Error> {
	let mut out = Vec::new();
	let mut block = [0; 4096];
	for mut input in bytes.chunks(701).chain(std::iter::once(TAIL.as_slice())) {
		loop {
			let room = block.len().min(size - out.len()).max(1);
			let step = dec.decompress(input, &mut block[..room], D::Sync)?;
			if step.status == Status::StreamEnd || out.len() + step.produced > size {
				return Err(Error::Data);
			}
			out.extend_from_slice(&block[..step.produced]);
			input = &input[step.consumed..];
			if input.is_empty() && step.produced < room {
				break;
			}
			assert!(step.consumed + step.produced > 0);
		}
	}
	if out.len() != size {
		return Err(Error::Data);
	}
	Ok(out)
}

fn frames(report: &mut String, level: Level, bits: WindowBits) {
	let mut enc = Encoder::new(EncoderConfig::new(Format::Raw).level(level).window_bits(bits));
	let mut dec = Decoder::new(DecoderConfig::new(Format::Raw).window_bits(bits));
	let mut seed = 0x9E37_79B9_7F4A_7C15u64;
	let mut noise = Vec::new();
	for _ in 0..31_751 {
		seed ^= seed << 13;
		seed ^= seed >> 7;
		seed ^= seed << 17;
		noise.push((seed >> 56) as u8);
	}
	let first = frame(&mut enc, &noise[..200]);
	assert_eq!(decode(&mut dec, &first, 200).unwrap(), noise[..200]);
	let next = frame(&mut enc, &noise[..200]);
	assert!(next.len() < first.len());
	assert_eq!(decode(&mut dec, &next, 200).unwrap(), noise[..200]);
	enc.reset();
	dec.reset();
	let large = frame(&mut enc, &noise);
	assert_eq!(decode(&mut dec, &large, noise.len()).unwrap(), noise);
	for bytes in [first.as_slice(), next.as_slice(), large.as_slice()] {
		for &b in bytes {
			const HEX: &[u8] = b"0123456789abcdef";
			report.push(HEX[usize::from(b >> 4)] as char);
			report.push(HEX[usize::from(b & 15)] as char);
		}
	}
	enc.reset();
	dec.reset();
	assert_eq!(frame(&mut enc, &noise[..200]), first);
	assert_eq!(decode(&mut dec, &first, 200).unwrap(), noise[..200]);
	dec.reset();
	assert_eq!(decode(&mut dec, &first[..10], 200), Err(Error::Data));
	enc.reset();
	dec.reset();
	let bomb = frame(&mut enc, &[0; 32768]);
	assert_eq!(decode(&mut dec, &bomb, 20), Err(Error::Data));
	assert_eq!(dec.total_out(), 21);
	dec.reset();
	assert_eq!(decode(&mut dec, &[3, 0], 0), Err(Error::Data));
}

fn stream(report: &mut String, format: Format, bits: WindowBits) {
	let mut enc = Encoder::new(EncoderConfig::new(format).window_bits(bits));
	let mut dec = Decoder::new(DecoderConfig::new(format).window_bits(bits));
	for _ in 0..2 {
		assert_eq!(
			(enc.total_in(), enc.total_out(), dec.total_in(), dec.total_out()),
			(0, 0, 0, 0)
		);
		let mut bytes = Vec::new();
		let mut buf = [0; 128];
		for flush in [C::None, C::Partial, C::Sync, C::Full, C::Finish] {
			let step = enc.compress(b"abc", &mut buf, flush).unwrap();
			assert_eq!(step.consumed, 3);
			assert_eq!(step.status == Status::StreamEnd, flush == C::Finish);
			bytes.extend_from_slice(&buf[..step.produced]);
			write!(report, "{step:?}").unwrap();
		}
		assert_eq!(enc.compress(b"x", &mut buf, C::None), Err(Error::Stream));
		let start = dec.decompress(&bytes[..1], &mut buf, D::None).unwrap();
		let end = dec
			.decompress(&bytes[start.consumed..], &mut buf[start.produced..], D::Finish)
			.unwrap();
		assert_eq!(end.status, Status::StreamEnd);
		assert_eq!(&buf[..start.produced + end.produced], b"abcabcabcabcabc");
		write!(
			report,
			"{bytes:?}{start:?}{end:?} {} {} {} {}",
			enc.total_in(),
			enc.total_out(),
			dec.total_in(),
			dec.total_out()
		)
		.unwrap();
		enc.reset();
		dec.reset();
		if format == Format::Zlib {
			let last = bytes.len() - 1;
			bytes[last] ^= 1;
			assert_eq!(dec.decompress(&bytes, &mut buf, D::Finish), Err(Error::Data));
			assert_eq!(dec.total_out(), 15);
			write!(report, "{} {}", dec.total_in(), dec.total_out()).unwrap();
			dec.reset();
		}
	}
}

/// Byte-exact report, including progress on failed calls.
pub fn run() -> String {
	let mut report = String::new();
	assert_eq!(Level::new(0), Ok(Level::NONE));
	assert_eq!(Level::new(9), Ok(Level::BEST));
	assert_eq!(Level::new(10), Err(Error::Range));
	assert_eq!(WindowBits::new(8), Err(Error::Range));
	assert_eq!(WindowBits::new(16), Err(Error::Range));
	assert_eq!(WindowBits::new(15), Ok(WindowBits::DEFAULT));
	let small = WindowBits::new(9).unwrap();
	// A default-window header must still be rejected after reset.
	let mut narrow = Decoder::new(DecoderConfig::new(Format::Zlib).window_bits(small));
	for _ in 0..2 {
		assert_eq!(narrow.decompress(&[0x78, 0x9c], &mut [0; 1], D::None), Err(Error::Data));
		narrow.reset();
	}
	for bits in [small, WindowBits::DEFAULT] {
		stream(&mut report, Format::Raw, bits);
		stream(&mut report, Format::Zlib, bits);
	}
	frames(&mut report, Level::FAST, small);
	frames(&mut report, Level::BEST, small);
	frames(&mut report, Level::DEFAULT, WindowBits::DEFAULT);
	let mut dec = Decoder::new(DecoderConfig::new(Format::Zlib));
	let mut buf = [0; 8];
	assert_eq!(dec.decompress(&[], &mut buf, D::None).unwrap().status, Status::BufError);
	assert_eq!(
		dec.decompress(&[0x78, 0x20, 1, 2, 3, 4], &mut buf, D::None),
		Err(Error::NeedsDictionary(0x01020304))
	);
	assert_eq!(dec.total_in(), 6);
	dec.reset();
	assert_eq!(dec.decompress(b"garbage", &mut buf, D::None), Err(Error::Data));
	write!(report, "{} {}", dec.total_in(), dec.total_out()).unwrap();
	report
}
