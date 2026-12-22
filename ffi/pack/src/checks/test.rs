use super::*;

#[test]
fn same_checks_versioned_go_proxy_metadata() {
	let temp = tempfile::tempdir().unwrap();
	let first = temp.path().join("first");
	let second = temp.path().join("second");
	for root in [&first, &second] {
		std::fs::create_dir_all(root.join("go/mod/@v")).unwrap();
	}
	for name in ["list", "v0.4.12.mod", "v0.4.12.info", "v0.4.12.zip"] {
		std::fs::write(first.join("go/mod/@v").join(name), name).unwrap();
		std::fs::write(second.join("go/mod/@v").join(name), name).unwrap();
	}
	same(&first, &second).unwrap();
	std::fs::write(second.join("go/mod/@v/v0.4.12.mod"), b"changed").unwrap();
	assert!(same(&first, &second).is_err());
}

#[test]
fn sizes_reads_zip_contents() {
	let temp = tempfile::tempdir().unwrap();
	let path = temp.path().join("package.whl");
	let file = std::fs::File::create(&path).unwrap();
	let mut zip = zip::ZipWriter::new(file);
	zip.start_file("lib/module.so", zip::write::SimpleFileOptions::default())
		.unwrap();
	std::io::Write::write_all(&mut zip, &[0; 31]).unwrap();
	zip.finish().unwrap();
	sizes("wheel", None, 100, &[path]).unwrap();
}

#[test]
fn changes_reports_targets_and_renames() {
	let temp = tempfile::tempdir().unwrap();
	let old = temp.path().join("old.json");
	let new = temp.path().join("new.json");
	let before = serde_json::json!({"api":{"targets":["c"],"records":[]},"names":{"python":{"record Foo":"Foo"}}});
	let after = serde_json::json!({"api":{"targets":["web"],"records":[]},"names":{"python":{"record Foo":"Bar"}}});
	std::fs::write(&old, serde_json::to_vec(&before).unwrap()).unwrap();
	std::fs::write(&new, serde_json::to_vec(&after).unwrap()).unwrap();
	changes(Some(&old), &new, "0.1.0").unwrap();
}
