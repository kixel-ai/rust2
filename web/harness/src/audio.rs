//! Separate media artifacts from portable metadata.
use rust2_web::{ChunkType, Duration, Error, Timestamp, audio::*};
use std::fmt::Write;

/// One independently encoded and decoded tone.
pub struct Run {
	pub config: DecoderConfig,
	pub packets: Vec<Chunk>,
	pub pcm: Vec<u8>,
}

fn layouts() {
	for format in [Format::F32, Format::F32Planar, Format::I16, Format::I16Planar] {
		let mut bytes = Vec::new();
		for sample in [1i16, -2, 3, -4, 5, -6] {
			match format {
				Format::I16 | Format::I16Planar => bytes.extend_from_slice(&sample.to_ne_bytes()),
				_ => bytes.extend_from_slice(&(sample as f32 / 8.0).to_ne_bytes()),
			}
		}
		let data = Data::new(format, 2, Timestamp::from_micros(-5).unwrap(), &bytes)
			.unwrap()
			.clone();
		assert_eq!(data.frames(), 3);
		let planes = if matches!(format, Format::F32Planar | Format::I16Planar) {
			2
		} else {
			1
		};
		let size = bytes.len() / planes;
		let mut buf = vec![99; size + 2];
		assert_eq!(data.copy_to(0, &mut buf[..size - 1]), Err(Error::Range));
		assert_eq!(data.copy_to(planes as u8, &mut buf), Err(Error::Range));
		assert_eq!(buf, vec![99; size + 2]);
		for plane in 0..planes {
			data.copy_to(plane as u8, &mut buf[1..]).unwrap();
			assert_eq!(&buf[1..=size], &bytes[plane * size..(plane + 1) * size]);
			assert_eq!((buf[0], buf[size + 1]), (99, 99));
		}
	}
}

fn tone(i: usize, hz: f32) -> f32 {
	(i as f32 * hz * std::f32::consts::TAU / 48000.0).sin() * 0.5
}

pub(super) async fn exercise(out: &mut String) -> Vec<Run> {
	layouts();
	let mut runs = Vec::new();
	for (channels, count) in [(2, 4800usize), (2, 648), (2, 649), (1, 1440)] {
		let encoder = EncoderConfig {
			codec: Codec::Opus,
			channels,
		};
		let (mut input, mut packets) = encoder.build().await.unwrap();
		for start in (0..count).step_by(960) {
			let mut bytes = Vec::new();
			for i in start..count.min(start + 960) {
				bytes.extend_from_slice(&tone(i, 440.0).to_ne_bytes());
				if channels == 2 {
					bytes.extend_from_slice(&tone(i, 660.0).to_ne_bytes());
				}
			}
			let timestamp = Timestamp::from_micros(5000 + (start * 1000 / 48) as i64).unwrap();
			input
				.encode(&Data::new(Format::F32, channels, timestamp, &bytes).unwrap())
				.unwrap();
		}
		input.flush().await.unwrap();
		let Packet { config, chunk } = packets.next().await.unwrap().unwrap();
		let mut chunks = vec![chunk];
		while let Some(packet) = packets.next().await.unwrap() {
			assert_eq!(packet.config, config);
			chunks.push(packet.chunk);
		}
		for chunk in &chunks {
			writeln!(
				out,
				"packet {:?} {:?} {:?}",
				chunk.kind, chunk.timestamp, chunk.duration
			)
			.unwrap();
		}
		writeln!(out, "opus {channels}ch {count} frames {} packets", chunks.len()).unwrap();
		assert_eq!(&config.description[10..12], &312u16.to_le_bytes());
		if count == 4800 {
			let mut alternate = config.clone();
			let mut header = alternate.description.to_vec();
			header[10..12].copy_from_slice(&961u16.to_le_bytes());
			header[12..16].copy_from_slice(&44100u32.to_le_bytes());
			header[16..18].copy_from_slice(&(-256i16).to_le_bytes());
			alternate.description = header.into();
			let (mut decoder, mut decoded) = alternate.build().await.unwrap();
			for chunk in &chunks[..3] {
				decoder.decode(chunk).unwrap();
			}
			decoder.flush().await.unwrap();
			let first = decoded.next().await.unwrap().unwrap();
			assert_eq!(first.frames(), 959);
			assert_eq!(first.timestamp(), chunks[0].timestamp);
			assert_eq!(decoded.next().await.unwrap().unwrap().timestamp().as_micros(), 24979);
			assert!(decoded.next().await.unwrap().is_none());
		}
		let pcm = decode(&config, &chunks, out).await;
		runs.push(Run {
			config,
			packets: chunks,
			pcm,
		});
	}
	let (input, mut stream) = EncoderConfig {
		codec: Codec::Opus,
		channels: 1,
	}
	.build()
	.await
	.unwrap();
	drop(input);
	assert!(stream.next().await.unwrap().is_none());
	let (mut input, stream) = EncoderConfig {
		codec: Codec::Opus,
		channels: 1,
	}
	.build()
	.await
	.unwrap();
	input
		.encode(&Data::new(Format::I16, 1, Timestamp::from_micros(0).unwrap(), &[0, 0]).unwrap())
		.unwrap();
	drop(stream);
	assert_eq!(input.flush().await, Err(Error::InvalidState));
	runs
}

async fn decode(config: &DecoderConfig, chunks: &[Chunk], out: &mut String) -> Vec<u8> {
	let (mut decoder, mut decoded) = config.build().await.unwrap();
	let mut empty = chunks[0].clone();
	empty.data = bytes::Bytes::new();
	assert_eq!(decoder.decode(&empty), Err(Error::Data));
	for chunk in chunks {
		decoder.decode(chunk).unwrap();
	}
	decoder.flush().await.unwrap();
	let mut pcm = Vec::new();
	while let Some(data) = decoded.next().await.unwrap() {
		writeln!(
			out,
			"pcm {:?} {} {}Hz {}ch {:?}",
			data.timestamp(),
			data.frames(),
			data.sample_rate(),
			data.channels(),
			data.format()
		)
		.unwrap();
		let mut bytes = vec![0; data.allocation_size()];
		data.copy_to(0, &mut bytes).unwrap();
		for &sample in bytes.as_chunks::<4>().0 {
			let value = f32::from_ne_bytes(sample);
			pcm.extend_from_slice(&((value * 32768.0).round() as i16).to_le_bytes());
		}
	}
	// Each channel must correlate more with its own tone than with the other one.
	for channel in 0..config.channels as usize {
		let mut own = 0.0;
		let mut other = 0.0;
		for (i, frame) in pcm.chunks_exact(config.channels as usize * 2).enumerate() {
			let sample = i16::from_le_bytes([frame[2 * channel], frame[2 * channel + 1]]) as f32;
			own += sample * tone(i, if channel == 0 { 440.0 } else { 660.0 });
			other += sample * tone(i, if channel == 0 { 660.0 } else { 440.0 });
		}
		assert!(own.abs() > other.abs());
	}
	pcm
}

/// Replay the browser's packets with the native decoder.
pub async fn reference(channels: u8, description: Vec<u8>, packets: Vec<Vec<u8>>) -> Vec<u8> {
	let config = DecoderConfig {
		codec: Codec::Opus,
		channels,
		description: description.into(),
	};
	let chunks = packets
		.into_iter()
		.enumerate()
		.map(|(i, data)| Chunk {
			kind: ChunkType::Key,
			timestamp: Timestamp::from_micros(5000 + i as i64 * 20000).unwrap(),
			duration: Some(Duration::from_micros(20000).unwrap()),
			data: data.into(),
		})
		.collect::<Vec<_>>();
	decode(&config, &chunks, &mut String::new()).await
}
