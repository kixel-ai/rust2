use rust2_web::{ChunkType, Duration, Error, Timestamp, video::*};
use std::fmt::Write;

fn nals(data: &[u8]) -> Vec<&[u8]> {
	let mut units = Vec::new();
	let mut start = 0;
	for i in 2..data.len() {
		if data[i - 2..=i] == [0, 0, 1] {
			if start != 0 {
				let end = if data[i - 3] == 0 { i - 3 } else { i - 2 };
				units.push(&data[start..end]);
			}
			start = i + 1;
		}
	}
	units.push(&data[start..]);
	units
}

fn avcc(units: &[&[u8]]) -> bytes::Bytes {
	let sps = units[0];
	let mut header = vec![1, sps[1], sps[2], sps[3], 255, 225];
	header.extend_from_slice(&(sps.len() as u16).to_be_bytes());
	header.extend_from_slice(sps);
	header.push(1);
	header.extend_from_slice(&(units[1].len() as u16).to_be_bytes());
	header.extend_from_slice(units[1]);
	if sps[1] == 100 {
		header.extend_from_slice(&[253, 248, 248, 0]);
	}
	header.into()
}

fn chunks(units: &[&[u8]], avc: bool) -> Vec<Chunk> {
	let mut chunks = Vec::new();
	let mut data = Vec::new();
	for &unit in units {
		let kind = unit[0] & 31;
		if avc {
			if kind == 7 || kind == 8 {
				continue;
			}
			data.extend_from_slice(&(unit.len() as u32).to_be_bytes());
		} else {
			data.extend_from_slice(&[0, 0, 0, 1]);
		}
		data.extend_from_slice(unit);
		if kind == 1 || kind == 5 {
			let index = chunks.len();
			chunks.push(Chunk {
				kind: if kind == 5 { ChunkType::Key } else { ChunkType::Delta },
				timestamp: Timestamp::from_micros(index as i64 * 33000).unwrap(),
				duration: Some(Duration::from_micros(33000 + index as u64).unwrap()),
				data: data.into(),
			});
			data = Vec::new();
		}
	}
	chunks
}

async fn hashes(frame: &Frame) -> [u32; 3] {
	let mut buf = vec![0; frame.allocation_size()];
	let planes = frame.copy_to(&mut buf).await.unwrap();
	let Size { width, height } = frame.visible_rect().size;
	let mut hashes = [2166136261u32; 3];
	for i in 0..3 {
		let nv12 = i != 0 && frame.format() == Format::Nv12;
		let plane = planes[if nv12 { 1 } else { i }];
		let w = if i == 0 { width } else { width.div_ceil(2) };
		let h = if i == 0 { height } else { height.div_ceil(2) };
		for y in 0..h {
			for x in 0..w {
				let col = if nv12 { x * 2 + i as u32 - 1 } else { x };
				let byte = buf[(plane.offset + y * plane.stride + col) as usize];
				hashes[i] = (hashes[i] ^ byte as u32).wrapping_mul(16777619);
			}
		}
	}
	hashes
}

pub(super) async fn exercise(out: &mut String) {
	for name in ["avc1.6e000a", "avc1.7a000a", "avc1.f4000a"] {
		let c = DecoderConfig {
			codec: name.parse().unwrap(),
			description: None,
		};
		assert!(!c.is_supported().await);
		assert!(matches!(c.build().await, Err(Error::NotSupported)));
		writeln!(out, "{name} unsupported").unwrap();
	}
	for (name, data, count) in [
		("avc1.42c00a", &include_bytes!("data/seq_100x66_pattern_5f.h264")[..], 5),
		("avc1.4d400a", &include_bytes!("data/main_64x64_yellow_5f.h264")[..], 5),
		(
			"avc1.64000a",
			&include_bytes!("data/bframes_64x64_pattern_30f.h264")[..],
			30,
		),
	] {
		let units = nals(data);
		for avc in [false, true] {
			let config = DecoderConfig {
				codec: name.parse().unwrap(),
				description: if avc { Some(avcc(&units)) } else { None },
			};
			assert_eq!(config.codec.to_string(), name);
			let (mut decoder, mut reader) = config.build().await.unwrap();
			let input = chunks(&units, avc);
			assert_eq!(decoder.decode(&input[1]), Err(Error::Data));
			let mut combined = input[0].clone();
			let mut bytes = combined.data.to_vec();
			bytes.extend_from_slice(&input[1].data);
			combined.data = bytes.into();
			assert_eq!(decoder.decode(&combined), Err(Error::Data));
			let mut bad = input[0].clone();
			bad.data = bytes::Bytes::from_static(&[0, 0, 0, 2, 0x65]);
			let error = decoder.decode(&bad).unwrap_err();
			assert_eq!(error, Error::Data);
			writeln!(out, "{name} avcc={avc} corrupt={error:?}").unwrap();
			for chunk in &input {
				decoder.decode(chunk).unwrap();
			}
			decoder.flush().await.unwrap();
			assert_eq!(decoder.decode(&input[1]), Err(Error::Data));
			drop(decoder);
			let mut frames = 0;
			while let Some(frame) = reader.next().await.unwrap() {
				let frame = frame.clone();
				let hash = hashes(&frame).await;
				let rect = frame.visible_rect();
				let coded = frame.coded_size();
				assert!(coded.width >= rect.x + rect.size.width);
				assert!(coded.height >= rect.y + rect.size.height);
				assert_eq!(rect.x, 0);
				assert_eq!(rect.y, 0);
				writeln!(
					out,
					"{} {} {}x{} {hash:?}",
					frame.timestamp().as_micros(),
					frame.duration().unwrap().as_micros(),
					rect.size.width,
					rect.size.height
				)
				.unwrap();
				frames += 1;
			}
			assert_eq!(frames, count);
			writeln!(out, "flushed={frames}").unwrap();
		}
	}
}

/// A stream for host-side decoding and browser payload comparison.
pub struct Run {
	/// Initial AVC configuration.
	pub config: DecoderConfig,
	/// One access unit per submitted frame.
	pub packets: Vec<Chunk>,
}

const SIZE: Size = Size { width: 64, height: 64 };
const KEYS: [bool; 5] = [true, false, false, true, false];

fn frame(size: Size, i: usize) -> Frame {
	let mut data = vec![128; 64 * 64 * 3 / 2];
	data[i * 64..i * 64 + 256].fill(32);
	Frame::new(
		FrameInit {
			format: Format::I420,
			size,
			timestamp: Timestamp::from_micros(5000 + 33333 * i as i64).unwrap(),
			duration: if i == 2 {
				None
			} else {
				Some(Duration::from_micros(33000 + i as u64).unwrap())
			},
		},
		&data,
	)
	.unwrap()
}

pub(super) async fn encode(out: &mut String) -> Vec<Run> {
	let mut runs = Vec::new();
	for bitrate in [None, Some(200000)] {
		let c = EncoderConfig {
			codec: "avc1.42e01f".parse().unwrap(),
			size: SIZE,
			fps: (30, 1),
			bitrate,
		};
		assert!(c.is_supported().await);
		let (mut encoder, mut reader) = c.build().await.unwrap();
		for (i, key) in KEYS.into_iter().enumerate() {
			encoder.encode(&frame(SIZE, i), key).unwrap();
		}
		encoder.flush().await.unwrap();
		let mut config = None;
		let mut packets = Vec::new();
		while let Some(packet) = reader.next().await.unwrap() {
			let i = packets.len();
			let chunk = packet.chunk;
			assert_eq!(chunk.kind == ChunkType::Key, KEYS[i]);
			assert_eq!(packet.config.is_some(), i == 0);
			writeln!(
				out,
				"avc {:?} {:?} {:?} config={}",
				chunk.kind,
				chunk.timestamp,
				chunk.duration,
				packet.config.is_some()
			)
			.unwrap();
			if i == 0 {
				config = packet.config;
			}
			packets.push(chunk);
		}
		writeln!(out, "h264 {bitrate:?} {} packets", packets.len()).unwrap();
		assert_eq!(packets.len(), KEYS.len());
		runs.push(Run {
			config: config.unwrap(),
			packets,
		});

		let (mut encoder, mut reader) = c.build().await.unwrap();
		let wrong = frame(Size { width: 32, height: 64 }, 0);
		writeln!(
			out,
			"size {:?} after {:?}",
			encoder.encode(&wrong, true),
			encoder.encode(&frame(SIZE, 0), true)
		)
		.unwrap();
		assert!(matches!(reader.next().await, Err(Error::Data)));
		assert!(reader.next().await.unwrap().is_none());
	}
	runs
}

/// Decode every access unit on the host, checking frame count and visible dimensions.
#[cfg(not(all(target_family = "wasm", target_os = "unknown")))]
pub async fn reference(codec: &str, description: Vec<u8>, packets: Vec<Vec<u8>>) {
	let config = DecoderConfig {
		codec: codec.parse().unwrap(),
		description: Some(description.into()),
	};
	let (mut decoder, mut reader) = config.build().await.unwrap();
	assert_eq!(packets.len(), KEYS.len());
	for (i, data) in packets.into_iter().enumerate() {
		decoder
			.decode(&Chunk {
				kind: if KEYS[i] { ChunkType::Key } else { ChunkType::Delta },
				timestamp: Timestamp::from_micros(i as i64).unwrap(),
				duration: None,
				data: data.into(),
			})
			.unwrap();
	}
	decoder.flush().await.unwrap();
	drop(decoder);
	for i in 0..KEYS.len() {
		let frame = reader.next().await.unwrap().unwrap();
		assert_eq!(frame.visible_rect().size, SIZE);
		assert_eq!(frame.timestamp().as_micros(), i as i64);
	}
	assert!(reader.next().await.unwrap().is_none());
}
