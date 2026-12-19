use super::*;

#[test]
fn complete_adapter_snapshot_required() {
	assert!(decode(b"E").unwrap().is_empty());
	for invalid in [
		&b""[..],
		b"EE",
		b"D",
		b"D\0\x01\x01E",
		b"D\0\0\0\xff\xff\xff\xff\xff\xff\xff\xffE",
	] {
		assert!(decode(invalid).is_err());
	}
}

#[test]
fn stock_only_recovers_the_known_ignored_field() {
	let header = r#"{ "type": "suite", "event": "discovery" }"#;
	let record = r#"{ "type": "benchmark", "event": "discovered", "name": "bench", "ignore": true, "ignore_message": "a\nb", "source_path": "test.rs", "start_line": 1, "start_col": 2, "end_line": 3, "end_col": 4 }"#;
	let end = r#"{ "type": "suite", "event": "completed", "tests": 0, "benchmarks": 1, "total": 1, "ignored": 1 }"#;
	let parse = |line: &str, end: &str| {
		stock(
			format!("{header}\n{line}\n{end}\n").as_bytes(),
			&["bench".into()],
			&HashSet::from(["bench".into()]),
			Format::Json,
		)
	};
	let records = parse(record, end).unwrap();
	assert_eq!(records[0].ignore_message, "a\nb");
	assert!(records[0].kind == Kind::Benchmark);
	let raw = record.replace(r"a\nb", "a\n\"b\\q");
	assert_eq!(parse(&raw, end).unwrap()[0].ignore_message, "a\n\"b\\q");
	for invalid in [
		String::new(),
		format!("{raw}\n{record}"),
		raw.replace("test.rs", "test\n.rs"),
		raw.replace("bench\"", "other\""),
		raw.replace("a\n", &format!("a\n{record}\n")),
		raw.replace("start_col", "other"),
	] {
		assert!(parse(&invalid, end).is_err(), "{invalid}");
	}
	assert!(parse(record, "").is_err());
	assert!(parse(record, &format!("{end}\n{end}")).is_err());
}
