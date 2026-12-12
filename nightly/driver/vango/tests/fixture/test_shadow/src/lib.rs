//! A test-only function that shadows the prelude's `Some` for library code in test builds.

pub fn first() -> Option<u32> {
	Some(1)
}

#[cfg(test)]
#[expect(non_snake_case, reason = "shadows the prelude's `Some`")]
fn Some(_: u32) -> Option<u32> {
	None
}

#[test]
fn sees_the_shadow() {
	assert_eq!(first(), None);
}
