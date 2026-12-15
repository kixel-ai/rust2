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
