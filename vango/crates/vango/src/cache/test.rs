use std::{collections::BTreeMap, fs};

use super::Inputs;

#[test]
fn dep_info_hashes_sources_and_env() {
	let dir = tempfile::tempdir().unwrap();
	fs::create_dir(dir.path().join("src")).unwrap();
	fs::write(dir.path().join("src/lib.rs"), "a").unwrap();
	fs::write(dir.path().join("my file.txt"), "b").unwrap();
	let text =
		"/out/x.d: src/lib.rs my\\ file.txt\n\nsrc/lib.rs:\nmy\\ file.txt:\n\n# env-dep:KEY=v\n# env-dep:UNSET\n";
	let env = BTreeMap::from([("KEY".to_owned(), "v".to_owned())]);
	let target = dir.path().join("target");
	let current = Inputs {
		sysroot: None,
		script: None,
		workspace: dir.path(),
		target: &target,
		env: &env,
		removed: &[],
	};
	let names = current.dep_info(text, dir.path(), None).unwrap();
	let modified = fs::metadata(dir.path().join("my file.txt"))
		.unwrap()
		.modified()
		.unwrap();
	assert!(current.observe(names.clone(), modified).unwrap().is_none());
	let inputs = current
		.observe(names, modified + std::time::Duration::from_secs(1))
		.unwrap()
		.unwrap();
	let names: Vec<_> = inputs.0.keys().cloned().collect();
	assert_eq!(
		names,
		[
			"env:KEY".to_owned(),
			"env:UNSET".to_owned(),
			"file:workspace:my file.txt".to_owned(),
			"file:workspace:src/lib.rs".to_owned(),
		]
	);
	assert!(current.matches(&inputs).unwrap());

	// A changed source or variable no longer matches.
	fs::write(dir.path().join("src/lib.rs"), "changed").unwrap();
	assert!(!current.matches(&inputs).unwrap());
	fs::write(dir.path().join("src/lib.rs"), "a").unwrap();
	let other = BTreeMap::from([("KEY".to_owned(), "w".to_owned())]);
	assert!(!Inputs { env: &other, ..current }.matches(&inputs).unwrap());
	fs::remove_file(dir.path().join("src/lib.rs")).unwrap();
	fs::create_dir(dir.path().join("src/lib.rs")).unwrap();
	assert!(!current.matches(&inputs).unwrap());
	fs::remove_dir_all(dir.path().join("src")).unwrap();
	fs::write(dir.path().join("src"), "").unwrap();
	assert!(!current.matches(&inputs).unwrap());
}

#[test]
fn a_removed_variable_reads_as_unset() {
	// `PATH` is inherited in every test process; an action run without it sees it unset.
	let dir = tempfile::tempdir().unwrap();
	let env = BTreeMap::new();
	let inherits = Inputs {
		sysroot: None,
		script: None,
		workspace: dir.path(),
		target: dir.path(),
		env: &env,
		removed: &[],
	};
	let observe = |inputs: &Inputs| {
		let names = ["env:PATH".to_owned(), "env:VANGO_TEST_NEVER_SET".to_owned()].into();
		let set = inputs.observe(names, std::time::SystemTime::now()).unwrap().unwrap();
		(set.0["env:PATH"], set.0["env:VANGO_TEST_NEVER_SET"])
	};
	let (path, unset) = observe(&inherits);
	assert_ne!(path, unset);
	let (path, unset) = observe(&Inputs {
		removed: &["PATH"],
		..inherits
	});
	assert_eq!(path, unset);
}

#[cfg(unix)]
#[test]
fn runtime_observations_detect_mode_and_kind_changes() {
	use std::os::unix::fs::PermissionsExt;
	let dir = tempfile::tempdir().unwrap();
	let map = Inputs {
		sysroot: None,
		script: None,
		workspace: dir.path(),
		target: dir.path(),
		env: &BTreeMap::new(),
		removed: &[],
	};
	let fixture = dir.path().join("fixture");
	fs::write(&fixture, "same bytes").unwrap();
	let observe = |name: &str| {
		map.observe(
			[name.to_owned()].into(),
			std::time::SystemTime::now() + std::time::Duration::from_secs(1),
		)
		.unwrap()
		.unwrap()
	};
	let listing = observe("listing:workspace:");
	let file = observe("fixture:workspace:fixture");
	fs::set_permissions(&fixture, fs::Permissions::from_mode(0o755)).unwrap();
	assert!(!map.matches(&file).unwrap());
	fs::remove_file(&fixture).unwrap();
	fs::create_dir(&fixture).unwrap();
	assert!(!map.matches(&file).unwrap());
	assert!(!map.matches(&listing).unwrap());
	fs::write(fixture.join("child"), "").unwrap();
	let child = observe("fixture:workspace:fixture/child");
	fs::remove_dir_all(&fixture).unwrap();
	fs::write(fixture, "").unwrap();
	assert!(!map.matches(&child).unwrap());
}

#[test]
fn workspace_parent_probe_is_independent_of_target_depth() {
	let dir = tempfile::tempdir().unwrap();
	let env = BTreeMap::new();
	let workspace = dir.path().join("ws");
	let target = workspace.join("target/vango");
	let ordinary = Inputs {
		workspace: &workspace,
		target: &target,
		sysroot: Some(&workspace),
		env: &env,
		removed: &[],
		script: None,
	};
	let scratch = target.join("scratch/vango");
	let paired = Inputs {
		target: &scratch,
		..ordinary
	};
	assert_eq!(ordinary.path(dir.path()).unwrap(), paired.path(dir.path()).unwrap());
}

#[test]
fn incremental_probes_merge_into_one_observation() {
	let dir = tempfile::tempdir().unwrap();
	let layouts = crate::layout::Layouts::new(dir.path(), "debug", None);
	let inputs = Inputs {
		sysroot: None,
		script: None,
		workspace: dir.path(),
		target: dir.path(),
		env: &BTreeMap::new(),
		removed: &[],
	};
	let mut names = ["probes:link:workspace:b", "probes:link:workspace:a\0link:workspace:b"]
		.map(str::to_owned)
		.into();
	assert!(
		inputs
			.compiler_reads(Some(Ok(Default::default())), &mut names, &layouts, None)
			.unwrap()
	);
	assert_eq!(names, ["probes:link:workspace:a\0link:workspace:b".to_owned()].into());
}
