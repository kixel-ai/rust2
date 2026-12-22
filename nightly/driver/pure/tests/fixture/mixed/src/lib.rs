pub use std::time::Instant;
pub fn unselected() {
	std::thread::yield_now();
}

#[cfg_attr(rust_pure, rust_pure::pure)]
mod selected {
	pub fn double(n: usize) -> usize {
		n * 2
	}
}

pub struct Number(pub usize);
#[cfg_attr(rust_pure, rust_pure::pure)]
impl Number {
	pub fn double(self) -> usize {
		selected::double(self.0)
	}
}

#[cfg_attr(rust_pure, rust_pure::pure)]
pub fn call_dependency() {
	good::barrier()
}

#[cfg_attr(rust_pure, deny(rust_pure::panic))]
pub fn forwarded(bytes: &[u8]) -> u8 {
	good::audited(bytes) ^ good::stated(bytes)
}

/// The dependency accepts one of its two indexes.
#[cfg(feature = "partial")]
#[cfg_attr(rust_pure, deny(rust_pure::panic))]
pub fn partial(bytes: &[u8]) -> u8 {
	good::halved(bytes)
}

#[cfg(feature="linear")]
pub fn ok(t:good::Token){good::retire(t)}
#[cfg(feature="broken")]
pub fn bad(t:good::Token){good::forward(t)}

#[cfg(feature = "guard")]
#[cfg_attr(rust_pure, deny(rust_pure::panic))]
pub fn first(bytes: &[u8]) -> Option<u8> {
	if bytes.is_empty() { None } else { Some(good::at(bytes, 0)) }
}
