use super::*;

#[test]
fn node_size_includes_modules_and_runtime_but_measures_the_addon_separately() {
	let files = [
		"node/index.js",
		"node/Frame.d.ts",
		"js/runtime/std.ts",
		"node/moq.node",
		"node/package.json",
	];
	let sources: Vec<_> = files
		.into_iter()
		.filter(|p| report::node_source(Path::new(p)))
		.collect();
	assert_eq!(sources, files[..3]);
}

#[test]
fn unavailable_cpu_samples_do_not_hide_wall_throughput() {
	let dir = tempfile::tempdir().unwrap();
	let path = dir.path();
	let repo = Repo::new(path.to_owned());
	fs::write(
		path.join("raw.tsv"),
		"ts-chromium\t1\tcall\t2\tNaN\t3\nts-chromium\t2\tcall\t4\tNaN\t5\nrust\t1\tmbps:100\t1200\t300\t1\n\
		 kotlin\t1\tmbps:100\t9000\tInfinity\t1\nkotlin\t2\tmbps:100\t9200\t8000\t2\n",
	)
	.unwrap();
	report::render(&repo, path, String::new(), false).unwrap();
	let md = fs::read_to_string(path.join("report.md")).unwrap();
	assert!(md.contains("3.0 (4)") && md.contains("1,200 (1)"));
	let data = json(&fs::read(path.join("metrics.json")).unwrap()).unwrap();
	let metrics = &data["samples"][0]["metrics"];
	assert_eq!(metrics["ffi::ts-chromium::call"]["wall time"]["value"], 3.);
	assert!(metrics["ffi::ts-chromium::call"].get("cpu time").is_none());
	assert_eq!(metrics["ffi::kotlin::mbps:100"]["wall throughput"]["value"], 9100.);
	assert_eq!(metrics["ffi::kotlin::mbps:100"]["cpu throughput"]["value"], 8000.);
	assert_eq!(data["units"]["wall throughput"], "MB/s");
	assert_eq!(data["units"]["wall time"], "ns");
}
