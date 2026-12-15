use super::Host;

#[test]
fn only_the_runtime_supplies_imports() {
	let parse = |extra: &str| Host::parse(&format!(r#"{{"target":"wasm32-wasip1","name":"web"{extra}}}"#));
	for invalid in [
		"",
		r#","wasi":null"#,
		r#","wasi":[]"#,
		r#","wasi":[""]"#,
		r#","wasi":["bad,name"]"#,
	] {
		assert!(parse(invalid).is_err());
	}
	assert_eq!(parse(r#","wasi":["runtime_only"]"#).unwrap().wasi, ["runtime_only"]);
}
