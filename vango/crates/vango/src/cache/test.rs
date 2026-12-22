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

#[cfg(unix)]
#[test]
fn runtime_observations_follow_links_to_their_real_paths() {
	use std::os::unix::fs::symlink;
	let dir = tempfile::tempdir().unwrap();
	let root = dir.path().canonicalize().unwrap();
	let env = BTreeMap::new();
	let map = |workspace| Inputs {
		sysroot: None,
		script: None,
		workspace,
		target: workspace,
		env: &env,
		removed: &[],
	};
	let (first, second, outside) = (root.join("first"), root.join("second"), root.join("outside"));
	for tree in [&first, &second, &outside] {
		for sub in ["data", "copy"] {
			fs::create_dir_all(tree.join(sub)).unwrap();
			fs::write(tree.join(sub).join("file"), "same bytes").unwrap();
		}
	}
	// Two hops, and a target spelled absolutely, which names each checkout.
	let point = |tree: &std::path::Path, target: &std::path::Path| {
		for link in ["hop", "dir"] {
			let _ = fs::remove_file(tree.join(link));
		}
		symlink(target, tree.join("hop")).unwrap();
		symlink("hop", tree.join("dir")).unwrap();
	};
	point(&first, &first.join("data"));
	point(&second, &second.join("data"));
	let later = std::time::SystemTime::now() + std::time::Duration::from_secs(1);
	let alias = root.join("alias");
	symlink(&second, &alias).unwrap();
	for name in [
		"fixture:workspace:dir/file",
		"directory:workspace:dir",
		"listing:workspace:dir",
	] {
		let observe = || map(&first).observe([name.to_owned()].into(), later).unwrap().unwrap();
		let inside = observe();
		assert!(map(&first).matches(&inside).unwrap(), "{name}");
		assert!(map(&second).matches(&inside).unwrap(), "{name}");
		assert!(map(&alias).matches(&inside).unwrap(), "{name}");
		for target in [outside.join("data"), first.join("copy")] {
			point(&first, &target);
			assert!(!map(&first).matches(&inside).unwrap(), "{name}");
			let moved = observe();
			assert!(map(&first).matches(&moved).unwrap(), "{name}");
			point(&first, &first.join("data"));
			assert!(!map(&first).matches(&moved).unwrap(), "{name}");
		}
	}
	// A plain file and a link to its twin are different inputs too.
	let plain = map(&first)
		.observe(["fixture:workspace:data/file".to_owned()].into(), later)
		.unwrap()
		.unwrap();
	fs::remove_file(first.join("data/file")).unwrap();
	symlink(outside.join("data/file"), first.join("data/file")).unwrap();
	assert!(!map(&first).matches(&plain).unwrap());
}

#[cfg(unix)]
#[test]
fn a_link_repointed_during_the_run_is_not_observed() {
	use std::os::unix::fs::symlink;
	let dir = tempfile::tempdir().unwrap();
	let root = dir.path().canonicalize().unwrap();
	let old = std::time::SystemTime::UNIX_EPOCH + std::time::Duration::from_secs(1);
	fs::create_dir(root.join("data")).unwrap();
	fs::write(root.join("data/file"), "").unwrap();
	for path in ["data/file", "data"] {
		fs::File::open(root.join(path)).unwrap().set_modified(old).unwrap();
	}
	// The hop is the newer link, so only following the whole chain sees it.
	symlink("hop/../hop", root.join("dir")).unwrap();
	symlink("data", root.join("hop")).unwrap();
	let linked = |link: &str| fs::symlink_metadata(root.join(link)).unwrap().modified().unwrap();
	let map = Inputs {
		sysroot: None,
		script: None,
		workspace: &root,
		target: &root,
		env: &BTreeMap::new(),
		removed: &[],
	};
	let later = std::time::Duration::from_secs(1);
	for (path, link) in [("data", None), ("hop", Some("hop")), ("dir", Some("hop"))] {
		for name in [
			format!("fixture:workspace:{path}/file"),
			format!("directory:workspace:{path}"),
			format!("listing:workspace:{path}"),
		] {
			let started = link.map_or(old + later, linked);
			let seen = map.observe([name.clone()].into(), started).unwrap();
			assert_eq!(seen.is_some(), link.is_none(), "{name}");
			assert!(map.observe([name].into(), started + later).unwrap().is_some());
		}
	}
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
