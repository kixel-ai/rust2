use super::*;

#[test]
fn order_and_inventory() {
	let tmp = tempfile::tempdir().unwrap();
	let dir = tmp.path().join("sample");
	fs::create_dir(&dir).unwrap();
	let manifest = dir.join("package.json");
	let modules = BTreeSet::from(["index".into()]);
	let check = || installed(&dir, "index", &modules);
	fs::write(
		&manifest,
		r#"{"name":"sample","exports":{".":{"default":"./index.js","types":"./index.d.ts"}}}"#,
	)
	.unwrap();
	fs::write(dir.join("index.d.ts"), "export {};").unwrap();
	assert!(check().unwrap_err().to_string().contains("types before default"));
	fs::write(
		manifest,
		r#"{"name":"sample","exports":{".":{"types":"./index.d.ts","default":"./index.js"}}}"#,
	)
	.unwrap();
	assert_eq!(check().unwrap(), ["sample"]);
	fs::create_dir(dir.join("extra")).unwrap();
	fs::write(dir.join("extra/x.d.ts"), "").unwrap();
	assert!(check().unwrap_err().to_string().contains("extra/x.d.ts"));
	fs::remove_file(dir.join("index.d.ts")).unwrap();
	assert!(check().unwrap_err().to_string().contains("missing index.d.ts"));
}
