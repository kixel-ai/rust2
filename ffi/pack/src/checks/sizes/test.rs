use super::*;

#[test]
fn refuses_a_percentage_no_limit_has() {
	for percent in [0, 101] {
		let error = report("Wheels", None, percent, &["a".into()]).unwrap_err();
		assert_eq!(error.to_string(), "the size limit percentage must be between 1 and 100");
	}
}

#[test]
fn refuses_no_packages_and_no_registry_it_knows() {
	assert_eq!(
		report("Wheels", None, 100, &[]).unwrap_err().to_string(),
		"Wheels: no package to report the size of"
	);
	assert!("crates".parse::<Registry>().is_err());
	for name in ["github", "go", "npm", "pypi"] {
		assert_eq!(name.parse::<Registry>().unwrap().name(), name);
	}
}

#[test]
fn a_module_zip_names_its_module() {
	assert_eq!(
		module("moq.dev/moq/v2@v2.0.1/rt/rt.go").unwrap(),
		"moq.dev/moq/v2@v2.0.1"
	);
	for entry in [
		"moq/rt.go",
		"moq@v2.0.1",
		"moq@2.0.1/rt.go",
		"@v2.0.1/rt.go",
		"moq@v/rt.go",
	] {
		assert!(module(entry).is_err(), "{entry}");
	}
}

#[test]
fn a_native_library_is_known_by_its_name() {
	for name in [
		"a/libmoq.so",
		"libmoq.so.0.4",
		"libmoq.so.xz",
		"moq.pyd",
		"moq.node",
		"moq.wasm",
		"moq.lib",
	] {
		assert!(NATIVE_LIBRARY.is_match(name), "{name}");
	}
	for name in ["moq.so.txt", "so", "moq.a.py", "moq.solib", "moq.xz"] {
		assert!(!NATIVE_LIBRARY.is_match(name), "{name}");
	}
}
