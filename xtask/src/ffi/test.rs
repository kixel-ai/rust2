use super::*;
use crate::test::args;

#[test]
fn exclusions_intersect_the_union_and_preserve_libtest_arguments() {
	let refused = [("swift", "no swiftc"), ("android", "no SDK")];
	let words = args(&[
		"--test",
		"fixtures",
		"-E",
		"test(a)",
		"--filter-expr=test(b)",
		"-Etest(c)",
		"--",
		"--exact",
		"-E",
	]);
	assert_eq!(filters(&words, &[]).unwrap(), words);
	assert_eq!(
		filters(&words, &refused).unwrap(),
		args(&[
			"-E",
			"((test(a)) or (test(b)) or (test(c))) and not (test(=swift) | test(=android))",
			"--test",
			"fixtures",
			"--",
			"--exact",
			"-E",
		])
	);
	assert!(filters(&args(&["--filterset"]), &refused).is_err());
}
