//! Facts shared by native Rust, wasm-bindgen and translated TypeScript.
use bytes::Bytes;
use rust2_web::{
	ChunkType, Duration, Timestamp,
	video::{Chunk, Format, Frame, FrameInit, Size},
};
use std::fmt::Write;

/// Exercise time conversion, encoded chunks, and copies from cloned frames.
pub async fn report() -> (String, Vec<audio::Run>, Vec<video::Run>) {
	let mut out = String::new();
	const MAX: i64 = 9_007_199_254_740_991;
	for us in [-MAX - 1, -MAX, -7, MAX, MAX + 1] {
		writeln!(out, "time {:?}", Timestamp::from_micros(us)).unwrap();
	}
	for us in [0, MAX as u64, MAX as u64 + 1] {
		writeln!(
			out,
			"duration {:?} {:?}",
			Duration::from_micros(us),
			Duration::try_from(std::time::Duration::from_micros(us))
		)
		.unwrap();
	}
	writeln!(
		out,
		"fraction {:?}",
		Duration::try_from(std::time::Duration::from_nanos(1001))
	)
	.unwrap();
	for (kind, duration) in [
		(ChunkType::Key, Some(Duration::from_micros(33).unwrap())),
		(ChunkType::Delta, None),
	] {
		let chunk = Chunk {
			kind,
			timestamp: Timestamp::from_micros(-7).unwrap(),
			duration,
			data: Bytes::from_static(&[7, 0, 255]),
		};
		writeln!(
			out,
			"{:?} {:?} {:?} {:?}",
			chunk.kind,
			chunk.timestamp,
			chunk.duration,
			&chunk.data[..]
		)
		.unwrap();
	}
	for format in [Format::I420, Format::Nv12, Format::Rgba, Format::Bgra] {
		for (width, height) in [(2, 4), (3, 3)] {
			let init = FrameInit {
				format,
				size: Size { width, height },
				timestamp: Timestamp::from_micros(-MAX).unwrap(),
				duration: if width == 2 {
					None
				} else {
					Some(Duration::from_micros(MAX as u64).unwrap())
				},
			};
			let data: Vec<u8> = (1..=36).collect();
			let frame = Frame::new(init, &data).unwrap().clone();
			let len = frame.allocation_size();
			writeln!(
				out,
				"{format:?} {:?} {:?} {:?} {:?} {len}",
				frame.coded_size(),
				frame.visible_rect(),
				frame.timestamp(),
				frame.duration()
			)
			.unwrap();
			let mut buf = vec![0; len];
			let planes = frame.copy_to(&mut buf).await.unwrap();
			writeln!(out, "{planes:?} {buf:?}").unwrap();
			let mut offset = vec![255; len + 3];
			let copied = frame.copy_to(&mut offset[2..]).await.unwrap();
			assert_eq!(planes, copied);
			writeln!(out, "offset {offset:?}").unwrap();
			let mut short = vec![99; len - 1];
			let error = frame.copy_to(&mut short).await.unwrap_err();
			writeln!(out, "short {error:?} {short:?}").unwrap();
		}
	}
	video::exercise(&mut out).await;
	let runs = audio::exercise(&mut out).await;
	let video = video::encode(&mut out).await;
	(out, runs, video)
}
pub mod audio;
pub mod video;
