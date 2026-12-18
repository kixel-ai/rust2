use super::*;

#[test]
fn counters_sum_active_core_types_or_fail_closed() {
	let both = "11,,cpu_core/instructions:u/,123\n9,,cpu_atom/instructions:u/,231\n";
	assert_eq!(instructions(both), Some(20.));
	assert_eq!(
		instructions(&format!("{both}<not counted>,,instructions:u,0,")),
		Some(20.)
	);
	assert_eq!(instructions(&format!("{both}<not counted>,,instructions:u,1,")), None);
	assert_eq!(instructions(""), None);
	assert_eq!(trimmed(vec![20., 2., 1., 6.]), 4.);
	assert_eq!(trimmed(vec![4., 1.]), 2.5);
	assert_eq!(
		summary("   Summary [  34.7s] 5418 tests run: 5376 passed, 42 failed, 33 skipped").unwrap(),
		json!({"run":5418,"failed":42})
	);
	assert!(summary("failed").is_err());
}

#[test]
fn critical_path_stops_at_metadata_when_a_dependent_pipelines() {
	let events = json!([
	{"reason":"unit-registered","index":0,"package_id":"lib","target":{"name":"a","kind":"lib"}},
	{"reason":"unit-registered","index":1,"package_id":"path+local","target":{"name":"b","kind":"lib"},"dependencies":[0]},
	{"reason":"unit-started","index":0,"elapsed":1},
	{"reason":"unit-rmeta-finished","index":0,"elapsed":3},
	{"reason":"unit-started","index":1,"elapsed":4},
	{"reason":"unit-finished","index":0,"elapsed":5},
	{"reason":"unit-finished","index":1,"elapsed":6}
	]);
	let data = attribution::analyze(
		events.as_array().unwrap(),
		&Default::default(),
		json!({"crates":[]}),
		"moq",
		"edit-hub",
	)
	.unwrap();
	assert_eq!(data["units"][0]["path"], 2.);
	assert_eq!(data["units"][1]["path"], 2.);
	assert_eq!(data["classes"][0]["class"], "dependency");
}
#[test]
fn nix_realizes_only_non_crate_inputs_in_both_closure_formats() {
	for tree in [
		json!({"/nix/store/a.drv":{"env":{"crateName":"a"},"inputDrvs":{"/nix/store/b.drv":["out"],"/nix/store/tool.drv":["bin","dev"]}},"/nix/store/b.drv":{"env":{"crateName":"b"},"inputDrvs":{}}}),
		json!({"derivations":{"a.drv":{"env":{"crateName":"a"},"inputs":{"drvs":{"b.drv":{"outputs":["out"]},"tool.drv":{"outputs":["bin","dev"]}}}},"b.drv":{"env":{"crateName":"b"},"inputs":{"drvs":{}}}}}),
	] {
		let (crates, inputs) = nix::prereqs(&tree).unwrap();
		assert_eq!(crates.into_iter().collect::<Vec<_>>(), ["a.drv", "b.drv"]);
		assert_eq!(inputs.into_iter().collect::<Vec<_>>(), ["/nix/store/tool.drv^bin,dev"]);
	}
}

#[test]
fn totals_include_nix_evaluation_and_keep_missing_counters_unknown() {
	let dir = tempfile::tempdir().unwrap();
	let out = dir.path();
	let file = out.join("results.jsonl");
	append(&file,&json!({"scenario":"clean","variant":"crate2nix","build":{"cpu":4,"wall":2,"instructions":9e9},"eval":{"cpu":2,"wall":1,"instructions":1e9},"compiled":6})).unwrap();
	append(&file,&json!({"scenario":"clean","variant":"cargo-mbx","build":{"cpu":5,"wall":3,"instructions":null},"compiled":4,"restored":2})).unwrap();
	nix::report(out, &json!({})).unwrap();
	let md = fs::read_to_string(out.join("report.md")).unwrap();
	assert!(md.contains("| crate2nix | 6 | 10G | base |"));
	assert!(md.contains("| cargo-mbx | 5 | n/a | - |"));
	let metrics: Value = read(&out.join("metrics.json")).unwrap();
	assert_eq!(
		metrics["samples"][0]["metrics"]["build::nix::clean::crate2nix::eval"]["cpu"]["value"],
		2.
	);
}

#[cfg(unix)]
#[test]
fn cancelled_workspace_is_reaped_only_after_unlock() {
	use std::os::unix::fs::PermissionsExt;
	let root = tempfile::tempdir().unwrap();
	let (lock, cancelled) = workspace(root.path()).unwrap();
	let old = cancelled.keep();
	let store = old.join("crate2nix/store");
	fs::create_dir_all(&store).unwrap();
	fs::write(store.join("artifact"), b"published").unwrap();
	fs::set_permissions(&store, fs::Permissions::from_mode(0o555)).unwrap();
	let (_other, active) = workspace(root.path()).unwrap();
	assert!(store.exists());
	drop(lock);
	let (_lock, next) = workspace(root.path()).unwrap();
	assert_eq!(next.path().parent(), old.parent());
	assert!(!old.exists());
	assert!(active.path().exists());
}
