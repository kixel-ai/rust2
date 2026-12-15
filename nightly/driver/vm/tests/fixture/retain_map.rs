#[test]
fn mutate() {
	let mut m = std::collections::BTreeMap::new();
	m.insert(1, 2);
	m.retain(|_, _| {
		m.remove(&1);
		false
	});
}
