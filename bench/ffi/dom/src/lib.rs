//! Untimed MoQ Lite group, with a two-byte QUIC frame length in this trace.

use std::future::Future;
use std::pin::Pin;

/// One group stream, split anywhere inside a length or payload.
pub struct Group {
	pending: Vec<u8>,
}

impl Group {
	/// Begin after the group header.
	pub fn begin() -> Self {
		Self { pending: Vec::new() }
	}

	/// Consume one fragment ending at or before the current frame boundary.
	pub async fn push(&mut self, fragment: Pin<Box<dyn Future<Output = Vec<u8>> + Send>>) -> Vec<u8> {
		self.pending.extend_from_slice(&fragment.await);
		if self.pending.len() < 2 {
			return Vec::new();
		}
		let size = ((self.pending[0] as usize & 63) << 8) | self.pending[1] as usize;
		if self.pending.len() < size + 2 {
			return Vec::new();
		}
		let frame = self.pending[2..].to_vec();
		self.pending.clear();
		frame
	}
}
