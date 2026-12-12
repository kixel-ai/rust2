//! A test-only glob import, whose names could shadow what library code resolves through the prelude.

pub fn first() -> Option<u32> {
	Some(1)
}

#[cfg(test)]
mod fake {
	#[expect(non_snake_case, reason = "shadows the prelude's `Some`")]
	pub fn Some(_: u32) -> Option<u32> {
		None
	}
}

#[cfg(test)]
use fake::*;

#[test]
fn sees_the_shadow() {
	assert_eq!(first(), None);
}
