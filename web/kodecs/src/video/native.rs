use super::*;
use kodecs_h264::{Level, Limits, Parser, Profile, Sps, Unit};
use std::sync::Arc;

#[derive(Clone)]
pub(super) struct Storage {
	init: FrameInit,
	sequence: Option<Arc<Sps>>,
	data: Vec<u8>,
	planes: Vec<Plane>,
}

impl Storage {
	pub(super) fn new(init: FrameInit, data: &[u8]) -> Result<Self, Error> {
		Ok(Self::packed(init, data.to_vec(), None))
	}

	fn packed(init: FrameInit, data: Vec<u8>, sequence: Option<Arc<Sps>>) -> Self {
		let Size { width, height } = init.size;
		let y = width * height;
		let uv = width.div_ceil(2);
		let planes = match init.format {
			Format::I420 => vec![
				Plane {
					offset: 0,
					stride: width,
				},
				Plane { offset: y, stride: uv },
				Plane {
					offset: y + uv * height.div_ceil(2),
					stride: uv,
				},
			],
			Format::Nv12 => vec![
				Plane {
					offset: 0,
					stride: width,
				},
				Plane {
					offset: y,
					stride: uv * 2,
				},
			],
			Format::Rgba | Format::Bgra => vec![Plane {
				offset: 0,
				stride: width * 4,
			}],
		};
		Self {
			init,
			data,
			planes,
			sequence,
		}
	}

	pub(super) fn size(&self) -> Size {
		if let Some(sps) = &self.sequence {
			return Size {
				width: sps.width_mbs * 16,
				height: sps.height_mbs * 16,
			};
		}
		// Chromium aligns the coded image to whole 4:2:0 chroma samples.
		let Size { width, height } = self.init.size;
		match self.init.format {
			Format::I420 | Format::Nv12 => Size {
				width: width.next_multiple_of(2),
				height: height.next_multiple_of(2),
			},
			Format::Rgba | Format::Bgra => self.init.size,
		}
	}

	pub(super) fn format(&self) -> Format {
		self.init.format
	}
	pub(super) fn visible_rect(&self) -> Rect {
		let crop = self.sequence.as_ref().and_then(|sps| sps.crop.as_ref());
		Rect {
			x: crop.map_or(0, |c| c.left),
			y: crop.map_or(0, |c| c.top),
			size: self.init.size,
		}
	}

	pub(super) fn timestamp(&self) -> Timestamp {
		self.init.timestamp
	}

	pub(super) fn duration(&self) -> Option<Duration> {
		self.init.duration
	}

	pub(super) fn len(&self) -> usize {
		self.data.len()
	}

	pub(super) async fn copy_to(&self, dst: &mut [u8]) -> Result<Vec<Plane>, Error> {
		dst.copy_from_slice(&self.data);
		Ok(self.planes.clone())
	}
}

pub(super) async fn supported(c: &DecoderConfig, params: &[&[u8]]) -> bool {
	Decoder::new(c, Queue::new(), params).await.is_ok()
}

struct Pending {
	tag: u64,
	timestamp: Timestamp,
	duration: Option<Duration>,
	sequence: Arc<Sps>,
}

pub(super) struct Decoder {
	codec: kodecs_h264::Decoder,
	queue: Sink<Frame>,
	// Picture exposes cropped planes only. Resolve the active SPS from each slice.
	parser: Parser,
	next_tag: u64,
	pending: Vec<Pending>,
}
impl Decoder {
	pub(super) async fn new(c: &DecoderConfig, queue: Sink<Frame>, params: &[&[u8]]) -> Result<Self, Error> {
		let mut decoder = Self {
			codec: kodecs_h264::Decoder::new(),
			queue,
			// Bound headers before the first SPS by the largest supported level.
			parser: Parser::new(
				Limits::new(Profile::High, false, Level::new(62))
					.map_err(|_| Error::NotSupported)?
					.max_nal_bytes,
			),
			next_tag: 0,
			pending: Vec::new(),
		};

		let Codec::H264 {
			profile,
			constraints,
			level,
		} = c.codec;
		Limits::new(Profile::new(profile), constraints & 16 != 0, Level::new(level))
			.map_err(|_| Error::NotSupported)?;

		decoder.submit(None, params).map_err(|_| Error::NotSupported)?;
		Ok(decoder)
	}
	pub(super) fn decode(&mut self, chunk: &Chunk, units: &[&[u8]]) -> Result<(), Error> {
		if let Err(e) = self.submit(Some(chunk), units) {
			let _ = self.codec.flush();
			self.drain()?;
			return Err(e);
		}
		Ok(())
	}
	fn submit(&mut self, chunk: Option<&Chunk>, units: &[&[u8]]) -> Result<(), Error> {
		let tag = self.next_tag;
		self.next_tag = self.next_tag.checked_add(1).ok_or(Error::Range)?;
		let mut picture = false;
		for nal in units {
			match self.parser.parse(nal).map_err(|_| Error::Data)? {
				Unit::Sps(sps) => sps.check_decoder_scope().map_err(|_| Error::Data)?,
				Unit::Slice { sps, .. } if !picture => {
					let chunk = chunk.ok_or(Error::Data)?;
					// Up to 16 buffered pictures plus the current picture (H.264 A.3.1).
					if self.pending.len() >= 17 {
						return Err(Error::Data);
					}
					self.pending.push(Pending {
						tag,
						timestamp: chunk.timestamp,
						duration: chunk.duration,
						sequence: sps,
					});
					picture = true;
				}
				_ => {}
			}
			let result = self.codec.unit(tag).finish_with(nal);
			self.drain()?;
			result.map_err(|_| Error::Data)?;
		}
		if units.iter().any(|nal| nal[0] & 31 == 5) {
			// An IDR may discard pending pictures without output.
			self.pending.retain(|p| p.tag == tag);
		}
		Ok(())
	}
	fn drain(&mut self) -> Result<(), Error> {
		while let Some(pic) = self.codec.next_picture() {
			let index = self
				.pending
				.iter()
				.position(|p| p.tag == pic.tag())
				.ok_or(Error::Data)?;
			let Pending {
				timestamp,
				duration,
				sequence,
				..
			} = self.pending.swap_remove(index);
			let size = Size {
				width: pic.width() as u32,
				height: pic.height() as u32,
			};
			let mut data = Vec::with_capacity(pic.width() * pic.height() * 3 / 2);
			for i in 0..3 {
				let plane = pic.plane(i);
				for row in plane.data.chunks(plane.stride) {
					data.extend_from_slice(&row[..plane.width]);
				}
			}
			let init = FrameInit {
				format: Format::I420,
				size,
				timestamp,
				duration,
			};
			// The copied planes start at the visible origin, just like VideoFrame.copyTo.
			let frame = Frame {
				storage: Storage::packed(init, data, Some(sequence)),
			};
			self.queue.try_push(Ok(frame)).map_err(|_| Error::InvalidState)?;
		}
		Ok(())
	}
	pub(super) async fn flush(&mut self) -> Result<(), Error> {
		let result = self.codec.flush();
		self.drain()?;
		self.pending.clear();
		result.map_err(|_| Error::Data)
	}
}

use kodecs_h264::{
	PlaneRef,
	encode::{Config, Rate},
};

// kodecs selects the lowest level that fits, without taking a ceiling.
// Check Annex A's macroblocks/s, bitrate and frame limits before allocating.
pub(super) async fn encoder_supported(c: &EncoderConfig) -> bool {
	let Codec::H264 {
		profile: 66,
		constraints: 0x40 | 0x60 | 0xc0 | 0xe0,
		level,
	} = c.codec
	else {
		return false;
	};
	let Ok(limits) = Limits::new(Profile::Baseline, false, Level::new(level)) else {
		return false;
	};
	let (mbps, kbps): (u64, u32) = match level {
		10 => (1485, 64),
		11 => (3000, 192),
		12 => (6000, 384),
		13 => (11880, 768),
		20 => (11880, 2000),
		21 => (19800, 4000),
		22 => (20250, 4000),
		30 => (40500, 10000),
		31 => (108000, 14000),
		32 => (216000, 20000),
		40 => (245760, 20000),
		41 => (245760, 50000),
		42 => (522240, 50000),
		50 => (589824, 135000),
		51 => (983040, 240000),
		52 => (2073600, 240000),
		60 => (4177920, 240000),
		61 => (8355840, 480000),
		62 => (16711680, 800000),
		_ => return false,
	};
	let Size { width, height } = c.size;
	let (w, h) = (u64::from(width.div_ceil(16)), u64::from(height.div_ceil(16)));
	let (num, den) = (u64::from(c.fps.0), u64::from(c.fps.1));
	let max = u64::from(limits.max_fs);
	// kodecs reserves 400 bytes per macroblock plus worst-case emulation prevention.
	let max_fps = if level < 60 { 172 } else { 300 };
	width.is_multiple_of(2)
		&& height.is_multiple_of(2)
		&& w * h <= max
		&& w * w <= 8 * max
		&& h * h <= 8 * max
		&& w * h * num <= mbps * den
		&& num <= max_fps * den
		&& num <= u64::from(u32::MAX / 2)
		&& c.bitrate.unwrap_or(0) <= kbps * 1000
		&& w * h * 600 + 1024 <= limits.max_nal_bytes as u64
}

pub(super) struct Encoder {
	codec: kodecs_h264::Encoder,
	queue: Sink<Packet>,
	active: Option<DecoderConfig>,
}
impl Encoder {
	pub(super) fn new(c: &EncoderConfig, queue: Sink<Packet>) -> Result<Self, Error> {
		let mut config = Config::new(c.size.width, c.size.height, c.fps);
		if let Some(bits) = c.bitrate {
			config.rate = Rate::Variable {
				bitrate: bits.try_into().map_err(|_| Error::NotSupported)?,
			};
		}
		Ok(Self {
			codec: kodecs_h264::Encoder::new(config).map_err(|_| Error::NotSupported)?,
			queue,
			active: None,
		})
	}

	pub(super) fn encode(&mut self, frame: &Frame, key: bool) -> Result<(), Error> {
		let size = frame.visible_rect().size;
		let (w, h) = (size.width as usize, size.height as usize);
		let pixels = frame.storage.i420();
		let (y, uv) = pixels.split_at(w * h);
		let (u, v) = uv.split_at(w * h / 4);
		let planes = [
			PlaneRef {
				data: y,
				width: w,
				height: h,
				stride: w,
			},
			PlaneRef {
				data: u,
				width: w / 2,
				height: h / 2,
				stride: w / 2,
			},
			PlaneRef {
				data: v,
				width: w / 2,
				height: h / 2,
				stride: w / 2,
			},
		];
		let mut annex = Vec::new();
		self.codec.encode(planes, key, &mut annex).map_err(|_| Error::Data)?;
		let mut chunk = Chunk {
			kind: if key || self.active.is_none() {
				ChunkType::Key
			} else {
				ChunkType::Delta
			},
			timestamp: frame.timestamp(),
			duration: frame.duration(),
			data: annex.into(),
		};
		let units = h264::units(&chunk, None)?;
		let mut config = None;
		let mut data = Vec::new();
		for &nal in &units {
			match nal[0] & 31 {
				7 | 8 => continue,
				_ => {
					data.extend_from_slice(&u32::try_from(nal.len()).map_err(|_| Error::Range)?.to_be_bytes());
					data.extend_from_slice(nal);
				}
			}
		}
		if chunk.kind == ChunkType::Key {
			let [sps, pps, ..] = units.as_slice() else {
				return Err(Error::Data);
			};
			let mut header = vec![1, sps[1], sps[2], sps[3], 255, 225];
			header.extend_from_slice(&u16::try_from(sps.len()).map_err(|_| Error::Range)?.to_be_bytes());
			header.extend_from_slice(sps);
			header.push(1);
			header.extend_from_slice(&u16::try_from(pps.len()).map_err(|_| Error::Range)?.to_be_bytes());
			header.extend_from_slice(pps);
			let next = DecoderConfig {
				codec: Codec::H264 {
					profile: sps[1],
					constraints: sps[2],
					level: sps[3],
				},
				description: Some(header.into()),
			};
			if self.active.as_ref() != Some(&next) {
				self.active = Some(next.clone());
				config = Some(next);
			}
		}
		chunk.data = data.into();
		self.queue
			.try_push(Ok(Packet { config, chunk }))
			.map_err(|_| Error::InvalidState)
	}

	pub(super) async fn flush(&mut self) -> Result<(), Error> {
		Ok(())
	}
}

impl Storage {
	// Encoder dimensions are even. Average each 2x2 block before chroma subsampling.
	fn i420(&self) -> std::borrow::Cow<'_, [u8]> {
		let input = &self.data;
		if self.init.format == Format::I420 {
			return input.as_slice().into();
		}
		let w = self.init.size.width as usize;
		let n = w * self.init.size.height as usize;
		let mut output = vec![0; n * 3 / 2];
		let (y, uv) = output.split_at_mut(n);
		let (u, v) = uv.split_at_mut(n / 4);
		if self.init.format == Format::Nv12 {
			y.copy_from_slice(&input[..n]);
			for (i, pair) in input[n..].as_chunks::<2>().0.iter().enumerate() {
				u[i] = pair[0];
				v[i] = pair[1];
			}
		} else {
			// BT.601 limited range, with alpha discarded as in WebCodecs.
			let red = if self.init.format == Format::Rgba { 0 } else { 2 };
			for i in 0..n / 4 {
				let start = i / (w / 2) * 2 * w + i % (w / 2) * 2;
				let (mut cb, mut cr) = (0, 0);
				for j in [start, start + 1, start + w, start + w + 1] {
					let p = &input[4 * j..];
					let (r, g, b) = (i32::from(p[red]), i32::from(p[1]), i32::from(p[2 - red]));
					y[j] = (16 + ((66 * r + 129 * g + 25 * b + 128) >> 8)) as u8;
					cb += -38 * r - 74 * g + 112 * b;
					cr += 112 * r - 94 * g - 18 * b;
				}
				u[i] = (128 + ((cb + 512) >> 10)) as u8;
				v[i] = (128 + ((cr + 512) >> 10)) as u8;
			}
		}
		output.into()
	}
}
