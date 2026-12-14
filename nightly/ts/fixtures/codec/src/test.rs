//! Synchronous workloads shared by libtest and the MIR driver.

use crate::coding::{Decode, Decoder, Encode, Encoder, Form, Version, Versions, varint};
use crate::{harness, lite};

#[test]
fn varints() {
	for value in [1u64 << 30, (1u64 << 62) - 1] {
		let mut wire = Vec::new();
		Encoder::new(&mut wire, Form::Quic).varint(value).unwrap();
		assert_eq!(wire, (value | (3u64 << 62)).to_be_bytes());
		assert_eq!(Decoder::new(&wire, Form::Quic).varint().unwrap(), value);
	}
	for form in [
		Form::Quic,
		Form::LeadingOnes { seven: true },
		Form::LeadingOnes { seven: false },
	] {
		let mut wire = Vec::new();
		let mut w = Encoder::new(&mut wire, form);
		for i in 0..1000 {
			w.varint(i).unwrap();
		}
		let mut r = Decoder::new(&wire, form);
		for i in 0..1000 {
			assert_eq!(r.varint().unwrap(), i);
		}
		assert!(r.is_empty());
	}
}

#[test]
fn zigzag() {
	for i in [i64::MIN, -1, 0, 1, i64::MAX] {
		assert_eq!(varint::unzigzag(varint::zigzag(i)), i);
	}
}

#[test]
fn prefixes() {
	let mut wire = Vec::new();
	let mut w = Encoder::new(&mut wire, Form::Quic);
	let outer = w.prefix_u16();
	let inner = w.prefix_varint();
	w.slice(&[9; 64]);
	w.fill(inner).unwrap();
	let unused = w.prefix_u16();
	w.u8(42);
	w.discard(unused);
	w.fill(outer).unwrap();
	let mut r = Decoder::new(&wire, Form::Quic);
	assert_eq!(r.u16().unwrap(), 66);
	assert_eq!(r.bytes().unwrap(), &[9; 64]);
	assert!(r.is_empty());
}

#[test]
fn group() {
	let version = lite::Version::Lite06;
	let group = lite::Group {
		subscribe: 7,
		sequence: 9,
		frame_start: 2,
	};
	let mut wire = Vec::new();
	group
		.encode(&mut Encoder::new(&mut wire, version.into()), version)
		.unwrap();
	assert_eq!(wire, [3, 7, 9, 2]);
	let (decoded, used) = lite::Group::decode_slice(&wire, version).unwrap();
	assert_eq!(
		(decoded.subscribe, decoded.sequence, decoded.frame_start, used),
		(7, 9, 2, 4)
	);
}

#[test]
fn probe() {
	let version = lite::Version::Lite07;
	let probe = lite::Probe {
		bitrate: Some(0),
		rtt: None,
	};
	let mut wire = Vec::new();
	probe
		.encode(&mut Encoder::new(&mut wire, version.into()), version)
		.unwrap();
	let (decoded, used) = lite::Probe::decode_slice(&wire, version).unwrap();
	assert_eq!((decoded.bitrate, decoded.rtt, used), (Some(1), None, 3));
}

#[test]
fn versions() {
	let versions = Versions::from([Version(1), Version(64)]);
	let mut wire = Vec::new();
	versions
		.encode(&mut Encoder::new(&mut wire, Form::Quic), Form::Quic)
		.unwrap();
	assert_eq!(wire, [2, 1, 64, 64]);
	assert_eq!(Versions::decode_slice(&wire, Form::Quic).unwrap(), (versions, 4));
}

#[test]
fn harness_and_errors() {
	// Argument replay runs from the workspace with the fixture package's environment.
	assert_eq!(env!("CARGO_PKG_NAME"), "codec-fixture");
	assert_eq!(
		harness::run(&[2, 0x80]),
		[
			u64::MAX.to_be_bytes(),
			(1_u64 << 62).to_be_bytes(),
			i64::MIN.to_be_bytes()
		]
		.concat()
	);
	// Exercise the same indirect table with thiserror Display, nested
	// Debug, alternate formatting, a repeated argument and a literal.
	assert_eq!(
		harness::run(&[8, 2, 0, 0, 0, 0, 0, 0, 0, 7]).as_slice(),
		b"app code=7 app code=7|\0Session(\n    App(\n        7,\n    ),\n)\0\xee\x10app code=7\0Session(App(7))\0"
	);
	assert_eq!(
		harness::run(&[8, 6]).as_slice(),
		b"value out of range\0BoundsExceeded BoundsExceeded\0"
	);
	// The optional varint script encodes Some(u64::MAX), taking checked_add's cold path.
	assert_eq!(
		harness::run(&[1, 0, 1, 4, 2]).as_slice(),
		b"\xef\x01too large\0TooLarge\0\0\0\0\0\0\0\0\0"
	);
	let mut decoder = Decoder::new(&[1, 2], Form::Quic);
	assert_eq!(decoder.rest(), &[1, 2]);
	assert!(decoder.is_empty());
	assert!(Decoder::new(&[0x40], Form::Quic).varint().is_err());
	assert!(varint::size(u64::MAX, Form::Quic).is_err());
}

#[test]
#[should_panic]
fn truncated() {
	Decoder::new(&[], Form::Quic).varint().unwrap();
}
