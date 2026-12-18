use super::Host;

#[test]
fn only_the_runtime_supplies_imports() {
	let parse = |extra: &str| Host::parse(&format!(r#"{{"target":"wasm32-wasip1","name":"web"{extra}}}"#));
	for invalid in [
		"",
		r#","wasi":null,"modules":{}"#,
		r#","wasi":[],"modules":{}"#,
		r#","wasi":[""],"modules":{}"#,
		r#","wasi":["bad,name"],"modules":{}"#,
		r#","wasi":["runtime_only"]"#,
		r#","wasi":["runtime_only"],"modules":{"rust2":["free"]}"#,
		r#","wasi":["runtime_only"],"modules":{"wasi_snapshot_preview1":["fd_write"]}"#,
		r#","wasi":["runtime_only"],"modules":{"rust2-web/handle@1":[]}"#,
		r#","wasi":["runtime_only"],"modules":{"rust2-web/handle@1":["bad name"]}"#,
	] {
		assert!(parse(invalid).is_err(), "{invalid}");
	}
	let host = parse(r#","wasi":["runtime_only"],"modules":{"rust2-web/handle@1":["handle_drop"]}"#).unwrap();
	assert_eq!(host.wasi, ["runtime_only"]);
	assert!(host.implements("rust2-web/handle@1", "handle_drop"));
	assert!(!host.implements("rust2-web/handle@1", "handle_close"));
	assert!(!host.implements("rust2-web/promise@1", "handle_drop"));
}
