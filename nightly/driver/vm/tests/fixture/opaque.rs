fn values() -> impl Iterator<Item = u64> {
	2..4
}

#[test]
fn opaque() {
	let mut iter = values();
	assert!(iter.next().unwrap() == 2);
	assert!(iter.next().unwrap() == 3);
	assert!(iter.next().is_none());
}
