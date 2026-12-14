use super::*;

#[test]
fn runner_only_resets_deadline_after_previous_result() {
	let mut log = Log::attach(&mut std::process::Command::new("unused")).unwrap();
	let mut writer = std::fs::File::create(log.results.get_ref().path()).unwrap();
	let mut attempt = Attempt::default();
	let mut since = Instant::now();
	let names = ["a".into(), "b".into(), "c".into()];
	let mut feed = |bytes: &[u8]| attempt.feed(bytes, &names, &mut since, &mut log).unwrap();
	assert!(feed(b"\nrunning 3 tests\ntest a ... "));
	assert!(!feed(b"\ntest b ... \n"));
	writeln!(writer, "ok a").unwrap();
	assert!(!feed(b"test c ... \nok\ntest b .."));
	assert!(feed(b". "));
	assert!(!feed(b"\ntest c ... \n"));
	writeln!(writer, "ok b").unwrap();
	assert!(feed(b"ok\ntest c ... "));
}
