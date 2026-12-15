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
