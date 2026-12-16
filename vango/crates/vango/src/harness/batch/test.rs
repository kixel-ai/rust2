use super::*;
#[test]
fn runner_only_complete_private_results_renew_the_deadline() {
	let dir = tempfile::tempdir().unwrap();
	let path = dir.path().join("events");
	let names = ["a".into()];
	let mut writer = std::fs::File::create(&path).unwrap();
	let mut log = events::Events::new(std::fs::File::open(path).unwrap(), &names);
	let mut observe = || log.observe("unit", Duration::MAX).unwrap();
	for tag in *b"SP" {
		writer.write_all(&[tag, 0]).unwrap();
		writer.write_all(&1u64.to_le_bytes()).unwrap();
		writer.write_all(b"a").unwrap();
		assert!(!observe());
		writer.write_all(&0u64.to_le_bytes()).unwrap();
		assert_eq!(observe(), tag == b'P');
	}
	assert!(!observe());
	assert_eq!(log.part.records["a"], b"ok a\n");
}
