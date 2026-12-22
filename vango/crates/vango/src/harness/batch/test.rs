use super::*;

fn frame(tag: u8, name: &str, elapsed: Duration) -> Vec<u8> {
	let mut bytes = vec![tag, 0];
	bytes.extend((elapsed.as_nanos() as u64).to_le_bytes());
	bytes.extend((name.len() as u64).to_le_bytes());
	bytes.extend(name.as_bytes());
	bytes.extend(0u64.to_le_bytes());
	bytes
}

#[test]
fn runner_only_complete_private_results_renew_the_deadline() {
	let dir = tempfile::tempdir().unwrap();
	let path = dir.path().join("events");
	let names = ["a".into()];
	let mut writer = std::fs::File::create(&path).unwrap();
	let mut log = events::Events::new(std::fs::File::open(path).unwrap(), &names);
	let mut observe = || log.observe("unit", Duration::MAX, &mut io::sink()).unwrap();
	for tag in *b"SP" {
		let bytes = frame(tag, "a", Duration::ZERO);
		let (head, tail) = bytes.split_at(bytes.len() - 8);
		writer.write_all(head).unwrap();
		assert!(!observe());
		writer.write_all(tail).unwrap();
		assert_eq!(observe(), tag == b'P');
	}
	assert!(!observe());
	assert_eq!(log.part.records["a"], b"ok a\n");
}

#[test]
fn runner_delayed_reader_keeps_durations_and_slow_warnings() {
	let dir = tempfile::tempdir().unwrap();
	let path = dir.path().join("events");
	let slow = Duration::from_secs(3600);
	let cases = [
		("fast", slow - Duration::from_nanos(1)),
		("slow", slow),
		("slower", slow * 2),
	];
	let names = cases.map(|(name, _)| name.to_owned());
	let mut bytes = Vec::new();
	for (name, elapsed) in cases {
		bytes.extend(frame(b'S', name, Duration::ZERO));
		bytes.extend(frame(b'P', name, elapsed));
	}
	std::fs::write(&path, bytes).unwrap();
	let mut log = events::Events::new(std::fs::File::open(path).unwrap(), &names);
	let mut warnings = Vec::new();
	assert!(log.observe("unit", slow, &mut warnings).unwrap());
	assert_eq!(
		String::from_utf8(warnings).unwrap(),
		"SLOW [3600s] unit slow\nSLOW [3600s] unit slower\n"
	);
	let seen = log.part.run.cases.iter().map(|case| (case.name.as_str(), case.elapsed));
	assert!(seen.eq(cases));
}

#[test]
fn runner_live_slow_warning_is_not_repeated_on_completion() {
	let dir = tempfile::tempdir().unwrap();
	let path = dir.path().join("events");
	let names = ["a".into()];
	let mut writer = std::fs::File::create(&path).unwrap();
	let mut log = events::Events::new(std::fs::File::open(path).unwrap(), &names);
	let mut warnings = Vec::new();
	// A zero limit makes any running case slow, whatever the host's clock reads.
	for tag in *b"SP" {
		writer.write_all(&frame(tag, "a", Duration::from_secs(1))).unwrap();
		log.observe("unit", Duration::ZERO, &mut warnings).unwrap();
		assert_eq!(warnings, b"SLOW [0ns] unit a\n");
	}
}
