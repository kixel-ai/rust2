#[test]
fn stale() {
	let mut map = std::collections::BTreeMap::new();
	map.insert(1, 2);
	let entry = map.entry(1);
	map.remove(&1);
	assert_eq!(*entry.or_insert(3), 2);
}
