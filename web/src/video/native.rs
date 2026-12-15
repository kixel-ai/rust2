use super::*;

#[derive(Clone)]
pub(super) struct Storage {
	init: FrameInit,
	data: Vec<u8>,
	planes: Vec<Plane>,
}

impl Storage {
	pub(super) fn new(init: FrameInit, data: &[u8]) -> Result<Self, Error> {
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
		Ok(Self {
			init,
			data: data.to_vec(),
			planes,
		})
	}

	pub(super) fn size(&self) -> Size {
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

	pub(super) fn visible_size(&self) -> Size {
		self.init.size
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
