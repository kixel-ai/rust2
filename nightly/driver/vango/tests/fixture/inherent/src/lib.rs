//! A test-only inherent impl, which an overlay cannot add to the library's type.

pub struct Counter(u32);

#[cfg(test)]
impl Counter {
	fn peek(&self) -> u32 {
		self.0
	}
}

#[test]
fn peeks() {
	assert_eq!(Counter(3).peek(), 3);
}
