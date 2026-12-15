#[test]
fn mutate() {
	let mut v = vec![1];
	v.retain(|_| {
		v.clear();
		false
	});
}
