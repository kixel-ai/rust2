#[test]
fn strips_the_last_run_of_added_flags() {
	let args = |args: &str| args.split_whitespace().map(str::to_string).collect::<Vec<_>>();
	for (from, added, want) in [
		("-a -x -y -b", "-x -y", "-a -b"),
		// The consumer's own copy, before the driver's, stays.
		("-x -y -a -x -y", "-x -y", "-x -y -a"),
		// Not a run: neither is the driver's.
		("-x -a -y", "-x -y", "-x -a -y"),
		("-x -y", "", "-x -y"),
	] {
		let added: Vec<&str> = added.split_whitespace().collect();
		assert_eq!(super::without(&args(from), &added), args(want), "{from}");
	}
}

#[test]
fn detects_the_compiler_cargo_wraps() {
	use super::Invocation;
	let detect = |args: &[&str]| Invocation::detect(&args.iter().map(|a| a.to_string()).collect::<Vec<_>>());
	assert!(matches!(detect(&["d", "/x/rustc", "-vV"]), Some(Invocation::Wrapper)));
	assert!(matches!(
		detect(&["d", "/x/rust2-rustc", "--crate-name", "a"]),
		Some(Invocation::Workspace { compiler }) if compiler == "/x/rust2-rustc"
	));
	// The CLI, run with its own flags.
	assert!(detect(&["d", "--out", "x"]).is_none());
	assert!(detect(&["d"]).is_none());
}
