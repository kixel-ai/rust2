struct Entry<'a>(&'a mut i32, i32);

impl Drop for Entry<'_> {
	fn drop(&mut self) {
		*self.0 = self.1;
	}
}

#[test]
fn partial() {
	let mut a = 0;
	let mut b = 0;
	{
		let pair = (Entry(&mut a, 7), Entry(&mut b, 9));
		let first = pair.0;
		assert!(pair.1.1 == 9);
		drop(first);
	}
	assert!(a == 7);
	assert!(b == 9);
}
