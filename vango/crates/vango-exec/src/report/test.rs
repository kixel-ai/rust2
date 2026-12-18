#[test]
fn concurrent_large_reports_are_complete() {
	let dir = tempfile::tempdir().unwrap();
	let path = dir.path().join("report");
	let start = std::sync::Barrier::new(8);
	std::thread::scope(|scope| {
		for writer in 0..8 {
			let (start, path) = (&start, &path);
			scope.spawn(move || {
				start.wait();
				for index in 0..16 {
					super::append(path, &(writer, index, "x".repeat(16384))).unwrap();
				}
			});
		}
	});
	let lines = std::fs::read_to_string(path).unwrap();
	assert!(lines.ends_with('\n'));
	let mut seen = std::collections::BTreeSet::new();
	for line in lines.lines() {
		let (writer, index, text): (usize, usize, String) = serde_json::from_str(line).unwrap();
		assert_eq!(text, "x".repeat(16384));
		assert!(seen.insert((writer, index)));
	}
	assert_eq!(seen.len(), 128);
}
