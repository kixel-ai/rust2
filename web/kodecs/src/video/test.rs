use super::*;
use std::task::{Context, Poll, Waker};

fn ready<T>(future: impl Future<Output = T>) -> T {
	let Poll::Ready(value) = std::pin::pin!(future).poll(&mut Context::from_waker(Waker::noop())) else {
		panic!("native decoder suspended")
	};
	value
}

#[test]
fn codec_strings() {
	for name in ["avc1.42c00A", "avc1.4D400a", "avc1.640028"] {
		assert_eq!(name.parse::<Codec>().unwrap().to_string(), name.to_lowercase());
	}
	for name in [
		"avc1.42c00",
		"avc1.42c00a0",
		"avc1.42c00z",
		"avc1.+1000a",
		"avc1.é0000",
		"avc3.640028",
	] {
		assert_eq!(name.parse::<Codec>(), Err(Error::NotSupported));
	}
}

#[test]
fn terminal_failure_drains_delayed_picture() {
	let config = DecoderConfig {
		codec: "avc1.64000a".parse().unwrap(),
		description: None,
	};
	let (mut decoder, mut reader) = ready(config.build()).unwrap();
	let data = include_bytes!("../../harness/src/data/bframes_64x64_pattern_30f.h264");
	let end = data
		.windows(5)
		.position(|n| n[..4] == [0, 0, 0, 1] && n[4] & 31 == 1)
		.unwrap();
	let mut chunk = Chunk {
		kind: ChunkType::Key,
		timestamp: Timestamp(-7),
		duration: None,
		data: Bytes::from_static(&data[..end]),
	};
	decoder.decode(&chunk).unwrap();
	assert!(reader.poll_next(&kio::Waiter::noop()).is_pending());
	chunk.kind = ChunkType::Delta;
	chunk.data = Bytes::from_static(&[0, 0, 1, 0x41, 0x80]);
	assert_eq!(decoder.decode(&chunk), Err(Error::Data));
	assert_eq!(decoder.decode(&chunk), Err(Error::InvalidState));
	assert_eq!(ready(reader.next()).unwrap().unwrap().timestamp(), Timestamp(-7));
	assert!(matches!(ready(reader.next()), Err(Error::Data)));
	assert!(ready(reader.next()).unwrap().is_none());
}

#[test]
fn closes_in_either_order() {
	let config = DecoderConfig {
		codec: "avc1.64000a".parse().unwrap(),
		description: None,
	};
	let (decoder, mut reader) = ready(config.build()).unwrap();
	drop(decoder);
	assert!(ready(reader.next()).unwrap().is_none());
	let (mut decoder, reader) = ready(config.build()).unwrap();
	drop(reader);
	assert_eq!(ready(decoder.flush()), Err(Error::InvalidState));
}

#[test]
fn encoder_capabilities() {
	let mut c = EncoderConfig {
		codec: "avc1.42c01f".parse().unwrap(),
		size: Size { width: 64, height: 64 },
		fps: (30000, 1001),
		bitrate: Some(200000),
	};
	assert!(ready(c.is_supported()));
	let (mut encoder, mut reader) = ready(c.build()).unwrap();
	for format in [Format::Rgba, Format::Bgra, Format::Nv12, Format::I420] {
		let init = FrameInit {
			format,
			size: c.size,
			timestamp: Timestamp(-5),
			duration: None,
		};
		let data = match format {
			Format::Rgba => [255, 0, 0, 255].repeat(4096),
			Format::Bgra => [0, 0, 255, 255].repeat(4096),
			Format::Nv12 => [vec![82; 4096], [90, 240].repeat(1024)].concat(),
			Format::I420 => [vec![82; 4096], vec![90; 1024], vec![240; 1024]].concat(),
		};
		encoder.encode(&Frame::new(init, &data).unwrap(), false).unwrap();
	}
	ready(encoder.flush()).unwrap();
	let first = ready(reader.next()).unwrap().unwrap();
	assert_eq!(first.chunk.kind, ChunkType::Key);
	let config = first.config.unwrap();
	// A 64x64 stream fits level 1, but 200 kbps needs at least level 1.2.
	assert_eq!(config.codec.to_string(), "avc1.42c00c");
	let (mut decoder, mut decoded) = ready(config.build()).unwrap();
	decoder.decode(&first.chunk).unwrap();
	while let Some(packet) = ready(reader.next()).unwrap() {
		decoder.decode(&packet.chunk).unwrap();
	}
	ready(decoder.flush()).unwrap();
	for _ in 0..4 {
		let frame = ready(decoded.next()).unwrap().unwrap();
		let mut data = vec![0; frame.allocation_size()];
		ready(frame.copy_to(&mut data)).unwrap();
		assert!(data[4096] < 128 && data[5120] > 200);
	}

	for (name, bitrate) in [
		("avc1.42c00a", 64001),
		("avc1.42001f", 64000),
		("avc1.64001f", 64000),
		("avc1.42e01f", 0),
	] {
		c.codec = name.parse().unwrap();
		c.bitrate = Some(bitrate);
		assert!(!ready(c.is_supported()));
		assert!(matches!(ready(c.build()), Err(Error::NotSupported)));
	}
}
