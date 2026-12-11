use std::{collections::BTreeMap, fs};

use super::{dep_info, rehash, split_paths};

#[test]
fn dep_info_hashes_sources_and_env() {
	let dir = tempfile::tempdir().unwrap();
	fs::create_dir(dir.path().join("src")).unwrap();
	fs::write(dir.path().join("src/lib.rs"), "a").unwrap();
	fs::write(dir.path().join("my file.txt"), "b").unwrap();
	let text =
		"/out/x.d: src/lib.rs my\\ file.txt\n\nsrc/lib.rs:\nmy\\ file.txt:\n\n# env-dep:KEY=v\n# env-dep:UNSET\n";
	let env = BTreeMap::from([("KEY".to_owned(), "v".to_owned())]);
	let inputs = dep_info(text, dir.path(), &env).unwrap();
	let names: Vec<_> = inputs.0.keys().cloned().collect();
	let root = dir.path().to_str().unwrap();
	assert_eq!(
		names,
		[
			"env:KEY".to_owned(),
			"env:UNSET".to_owned(),
			format!("file:{root}/my file.txt"),
			format!("file:{root}/src/lib.rs"),
		]
	);
	assert!(inputs.matches(|name| rehash(name, &env)).unwrap());

	// A changed source or variable no longer matches.
	fs::write(dir.path().join("src/lib.rs"), "changed").unwrap();
	assert!(!inputs.matches(|name| rehash(name, &env)).unwrap());
	fs::write(dir.path().join("src/lib.rs"), "a").unwrap();
	let other = BTreeMap::from([("KEY".to_owned(), "w".to_owned())]);
	assert!(!inputs.matches(|name| rehash(name, &other)).unwrap());
}

#[test]
fn windows_paths_keep_backslashes() {
	assert_eq!(
		split_paths(r"C:\src\lib.rs C:\my\ dir\a.rs"),
		[r"C:\src\lib.rs", r"C:\my dir\a.rs"]
	);
}
