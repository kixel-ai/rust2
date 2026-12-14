use super::*;

#[test]
fn browser_cpu_is_absent_and_rates_have_their_own_unit() {
	let dir = tempfile::tempdir().unwrap();
	let path = dir.path();
	let repo = Repo::new(path.to_owned());
	fs::write(
		path.join("raw.tsv"),
		"ts-chromium\t1\tcall\t2\tNaN\t3\nts-chromium\t2\tcall\t4\tNaN\t5\nrust\t1\tmbps:100\t1200\t300\t1\n",
	)
	.unwrap();
	report::render(&repo, path, String::new(), false).unwrap();
	let md = fs::read_to_string(path.join("report.md")).unwrap();
	assert!(md.contains("3.0 (4)") && md.contains("1,200 (1)"));
	let data = json(&fs::read(path.join("metrics.json")).unwrap()).unwrap();
	let metrics = &data["samples"][0]["metrics"];
	assert_eq!(metrics["ffi::ts-chromium::call"]["wall time"]["value"], 3.);
	assert!(metrics["ffi::ts-chromium::call"].get("cpu time").is_none());
	assert_eq!(data["units"]["wall throughput"], "MB/s");
	assert_eq!(data["units"]["wall time"], "ns");
}
