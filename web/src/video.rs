//! Encoded video chunks and tightly packed video frames.
use crate::{ChunkType, Duration, Error, Timestamp};
use bytes::Bytes;

#[cfg(all(target_family = "wasm", target_os = "unknown"))]
#[path = "video/browser.rs"]
mod backend;
#[cfg(not(all(target_family = "wasm", target_os = "unknown")))]
#[path = "video/native.rs"]
mod backend;

/// One encoded video chunk.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Chunk {
	/// Decode dependency.
	pub kind: ChunkType,
	/// Presentation time.
	pub timestamp: Timestamp,
	/// Presentation interval, when known.
	pub duration: Option<Duration>,
	/// Encoded bytes.
	pub data: Bytes,
}

/// Pixel organization in plane order.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Format {
	I420,
	Nv12,
	Rgba,
	Bgra,
}

/// Dimensions in pixels.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Size {
	/// Pixels across.
	pub width: u32,
	/// Rows.
	pub height: u32,
}

/// Visible region in coded pixels.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Rect {
	/// Left edge.
	pub x: u32,
	/// Top edge.
	pub y: u32,
	/// Visible dimensions.
	pub size: Size,
}

/// A plane in a copied buffer, in bytes relative to the destination slice.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Plane {
	/// Start of the first row.
	pub offset: u32,
	/// Distance between rows.
	pub stride: u32,
}

/// Description of tightly packed, visible input planes.
#[derive(Clone, Copy, Debug)]
pub struct FrameInit {
	/// Input pixel format.
	pub format: Format,
	/// Visible dimensions before chroma alignment.
	pub size: Size,
	/// Presentation time.
	pub timestamp: Timestamp,
	/// Presentation interval, when known.
	pub duration: Option<Duration>,
}

/// An owned frame. Clones remain usable independently.
/// Browser frames must stay on the thread that owns the WebCodecs object.
#[derive(Clone)]
pub struct Frame {
	storage: backend::Storage,
}

impl Frame {
	/// Copy tightly packed planes, rounding chroma dimensions up to whole samples.
	/// Trailing bytes are ignored. Repack padded rows before construction.
	/// Browsers may reject dimensions beyond their implementation limits.
	pub fn new(init: FrameInit, data: &[u8]) -> Result<Self, Error> {
		let Size { width, height } = init.size;
		if width == 0 || height == 0 {
			return Err(Error::Range);
		}
		let pixels = width.checked_mul(height).ok_or(Error::Range)?;
		let len = match init.format {
			Format::I420 | Format::Nv12 => {
				let samples = width.div_ceil(2) * height.div_ceil(2);
				pixels.checked_add(samples.checked_mul(2).ok_or(Error::Range)?)
			}
			Format::Rgba | Format::Bgra => pixels.checked_mul(4),
		}
		.ok_or(Error::Range)?;
		let data = data.get(..len as usize).ok_or(Error::Range)?;
		Ok(Self {
			storage: backend::Storage::new(init, data)?,
		})
	}

	/// Coded dimensions, including alignment padding for subsampled formats.
	pub fn coded_size(&self) -> Size {
		self.storage.size()
	}

	/// Region copied by copy_to.
	pub fn visible_rect(&self) -> Rect {
		Rect {
			x: 0,
			y: 0,
			size: self.storage.visible_size(),
		}
	}

	/// Presentation time.
	pub fn timestamp(&self) -> Timestamp {
		self.storage.timestamp()
	}

	/// Presentation interval, when known.
	pub fn duration(&self) -> Option<Duration> {
		self.storage.duration()
	}

	/// Required destination length in bytes.
	pub fn allocation_size(&self) -> usize {
		self.storage.len()
	}

	/// Copy the visible planes, leaving a short destination untouched.
	pub async fn copy_to(&self, dst: &mut [u8]) -> Result<Vec<Plane>, Error> {
		let dst = dst.get_mut(..self.allocation_size()).ok_or(Error::Range)?;
		self.storage.copy_to(dst).await
	}
}
