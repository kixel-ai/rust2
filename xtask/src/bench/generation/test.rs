use super::*;

#[test]
fn stale_caller_accepts_only_the_intended_arity_error() {
	let base = Some("import { zigzag } from './coding/varint.ts';\n  zigzag(-2);");
	let ts = "stale.ts(2,3): error TS2554: Expected 2 arguments, but got 1.\n";
	assert!(expected(base, ts, "").unwrap());
	assert!(!expected(base, &ts.replace("(2,3)", "(2,4)"), "").unwrap());
	assert!(!expected(base, &ts.repeat(2), "").unwrap());
	assert!(!expected(base, ts, "other").unwrap());
	let c = "base.c:10: error: too few arguments\nnote: moq_net_stats_Traffic_active_broadcasts declared here\n";
	assert!(expected(None, "", c).unwrap());
	assert!(!expected(None, "", &c.repeat(2)).unwrap());
	assert!(!expected(None, "", &c.replace("active_broadcasts", "other")).unwrap());
	assert!(!expected(None, "", &c.replace("too few arguments", "unrelated")).unwrap());
}
#[test]
fn scenario_median_sums_each_round_before_taking_the_median() {
	let dir = tempfile::tempdir().unwrap();
	let path = dir.path().join("results.tsv");
	let mut data = String::new();
	for (i, a, b) in [(1, 1, 9), (2, 9, 1), (3, 2, 2)] {
		data += &format!("ts\tbody\t{i}\ttranslate\t{a}\t3\t1\nts\tbody\t{i}\trun\t{b}\t1\t2\n");
	}
	fs::write(&path, &data).unwrap();
	report(&path).unwrap();
	let md = fs::read_to_string(dir.path().join("report.md")).unwrap();
	assert!(md.contains("| ts | body | translate | 2.00 | 3.00 | 1 |"));
	assert!(md.contains("| ts | body | 10.00 | 4.00 | 3 |"));
	fs::write(&path, data.repeat(2)).unwrap();
	assert!(report(&path).is_err());
}
