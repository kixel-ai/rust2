//! Shared by the native backend and the standalone module.
use alloc::boxed::Box;
use zlib_rs::{Deflate, Inflate, InflateError, Status};

pub struct Encoder(Box<Deflate>);
pub struct Decoder(Box<Inflate>);

impl Encoder {
	pub fn new(level: i32, bits: i32) -> Self {
		Self(Box::new(Deflate::new(level, bits > 0, bits.unsigned_abs() as u8)))
	}
	pub fn reset(&mut self) {
		self.0.reset()
	}
	pub fn step(&mut self, input: &[u8], output: &mut [u8], flush: i32) -> (i32, [u32; 3]) {
		let Ok(flush) = flush.try_into() else {
			return (-2, [0; 3]);
		};
		let start = (self.0.total_in(), self.0.total_out());
		let result = self.0.compress(input, output, flush);
		(
			result.map_or(-2, code),
			[
				self.0.total_in().wrapping_sub(start.0) as u32,
				self.0.total_out().wrapping_sub(start.1) as u32,
				0,
			],
		)
	}
}

impl Decoder {
	pub fn new(bits: i32) -> Self {
		Self(Box::new(Inflate::new(bits > 0, bits.unsigned_abs() as u8)))
	}
	pub fn reset(&mut self, bits: i32) {
		// Inflate::reset always restores the default 15-bit window.
		if bits.abs() == 15 {
			self.0.reset(bits > 0)
		} else {
			*self = Self::new(bits)
		}
	}
	pub fn step(&mut self, input: &[u8], output: &mut [u8], flush: i32) -> (i32, [u32; 3]) {
		let Ok(flush) = flush.try_into() else {
			return (-2, [0; 3]);
		};
		let start = (self.0.total_in(), self.0.total_out());
		let (status, dict) = match self.0.decompress(input, output, flush) {
			Ok(status) => (code(status), 0),
			Err(InflateError::NeedDict { dict_id }) => (2, dict_id),
			Err(InflateError::DataError) => (-3, 0),
			Err(InflateError::StreamError | InflateError::MemError) => (-2, 0),
		};
		(
			status,
			[
				self.0.total_in().wrapping_sub(start.0) as u32,
				self.0.total_out().wrapping_sub(start.1) as u32,
				dict,
			],
		)
	}
}
fn code(status: Status) -> i32 {
	match status {
		Status::Ok => 0,
		Status::StreamEnd => 1,
		Status::BufError => -5,
	}
}
