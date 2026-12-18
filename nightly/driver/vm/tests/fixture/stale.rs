#[test]
fn stale() {
	let mut v = Vec::new();
	v.push(1);
	let s = v.as_slice();
	v.push(2);
	assert!(s[0] == 1);
}
