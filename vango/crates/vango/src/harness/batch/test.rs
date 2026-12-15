use super::*;

#[test]
fn runner_only_complete_private_results_renew_the_deadline() {
	let names = ["a".into(), "b".into(), "c".into()];
	let mut log = Log::attach(&mut std::process::Command::new("unused"), &names, &std::env::temp_dir()).unwrap();
	let mut writer = std::fs::File::create(log.results.get_ref().path()).unwrap();
	assert!(!log.observe().unwrap());
	write!(writer, "ok c").unwrap();
	assert!(!log.observe().unwrap());
	write!(writer, "\nfailed a\nok b <0.02s>").unwrap();
	assert!(log.observe().unwrap());
	assert_eq!(log.part.run.cases[0].name, "c");
	assert!(matches!(log.part.run.cases[1].verdict, Verdict::Failed(_)));
	assert!(!log.observe().unwrap());
	writeln!(writer).unwrap();
	assert!(log.observe().unwrap());
	assert!(log.missing.is_empty());
	assert_eq!(log.part.records["b"], b"ok b <0.02s>\n");
	assert!(!log.observe().unwrap());
}

#[test]
fn runner_multiline_failure_does_not_complete_a_name_in_the_message() {
	let names = ["a".into(), "string".into()];
	let mut log = Log::attach(&mut std::process::Command::new("unused"), &names, &std::env::temp_dir()).unwrap();
	let mut writer = std::fs::File::create(log.results.get_ref().path()).unwrap();
	writeln!(writer, "failed: panic did not contain expected string").unwrap();
	assert!(!log.observe().unwrap());
	writeln!(
		writer,
		"      panic message: \"got\"\n expected substring: \"want\" a\nok string"
	)
	.unwrap();
	assert!(log.observe().unwrap());
	assert_eq!(log.part.run.cases[0].name, "a");
	assert!(matches!(log.part.run.cases[0].verdict, Verdict::Failed(_)));
	assert_eq!(log.part.records["string"], b"ok string\n");
}
