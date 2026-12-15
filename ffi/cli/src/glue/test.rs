use super::*;

struct RemoveOnDrop(PathBuf);
impl Drop for RemoveOnDrop {
	fn drop(&mut self) {
		let _ = std::fs::remove_dir_all(&self.0);
	}
}

#[test]
fn protect_individual_destinations() {
	let root = std::env::current_dir()
		.unwrap()
		.join(".tmp")
		.join(format!("destinations-{}", std::process::id()));
	let _cleanup = RemoveOnDrop(root.clone());
	let paths = [
		"python/packages/net.py",
		"swift/packages/Net.swift",
		"kotlin/packages/net.kt",
		"default/build.rs",
		"default/Cargo.toml",
	]
	.map(|name| root.join(name));
	let files = paths.iter().map(PathBuf::as_path).collect();
	let check = || Owned::of(&root, "p").individual(&files);
	for file in paths.iter().chain([&root.join("default/Cargo.lock")]) {
		std::fs::create_dir_all(file.parent().unwrap()).unwrap();
		std::fs::write(file, "my code").unwrap();
		assert!(check().unwrap_err().contains("refusing to overwrite"));
		std::fs::remove_file(file).unwrap();
	}
	#[cfg(unix)]
	for path in [
		"python/packages",
		"kotlin",
		"default",
		"default/Cargo.lock",
		"swift/packages/Net.swift",
	] {
		let link = root.join(path);
		let saved = root.join("saved");
		let dir = link.is_dir();
		if dir {
			std::fs::rename(&link, &saved).unwrap();
		}
		std::os::unix::fs::symlink(&saved, &link).unwrap();
		assert!(check().is_err(), "{path}");
		std::fs::remove_file(&link).unwrap();
		if dir {
			std::fs::rename(&saved, &link).unwrap();
		}
	}
	assert!(check().unwrap().is_empty());
}

#[test]
fn go_module_resolves_missing_parent() {
	let root = std::env::current_dir()
		.unwrap()
		.join(".tmp")
		.join(format!("go-module-{}", std::process::id()));
	let _ = std::fs::remove_dir_all(&root);
	std::fs::create_dir_all(root.parent().unwrap()).unwrap();
	std::fs::create_dir(&root).unwrap();
	let _cleanup = RemoveOnDrop(root.clone());
	std::fs::write(root.join("go.mod"), "module example.com/lock\n\ngo 1.24\n").unwrap();
	let output = root.join("new/../bind");
	let found = go_module(&output, "lock").unwrap();
	assert_eq!(
		(found.module.as_str(), found.go_mod),
		("example.com/lock/bind/go", None)
	);
	assert!(!root.join("new").exists());
	assert!(!root.join("bind").exists());
	// One in the export's own form takes this checkout's std requirement, but keeps a newer
	// patch on its line, as a caller's pin of a fix; one requiring any other version is a
	// caller's, kept as it is.
	let std = rust2_go::std_module();
	let ours = format!(
		"module example.com/bare\n\ngo 1.24\n\nrequire {std} {}\n",
		rust2_go::std_version()
	);
	let newer = format!("module example.com/newer\n\ngo 1.24\n\nrequire {std} v{STD_ABI}.999.0\n");
	let other = format!("module example.com/other\n\ngo 1.24\n\nrequire {std} v{STD_ABI}.0.1\n");
	// One an export on std ABI 1 wrote moves to this checkout's module path.
	let earlier = format!(
		"module example.com/bare\n\ngo 1.24\n\nrequire {} v1.0.0\n",
		rust2_go::std_module_of(1)
	);
	for (seed, want) in [
		("module example.com/bare\n\ngo 1.24\n", &ours),
		(&earlier, &ours),
		(&newer, &newer),
		(&other, &other),
	] {
		std::fs::create_dir_all(root.join("own/go")).unwrap();
		std::fs::write(root.join("own/go/go.mod"), seed).unwrap();
		assert_eq!(
			go_module(&root.join("own"), "lock").unwrap().go_mod.as_ref(),
			Some(want)
		);
	}
	let baseline = root.join("baseline.json");
	std::fs::write(&baseline, "{}").unwrap();
	let generated = Output {
		names: Default::default(),
		files: vec![],
		owned: Owned {
			root: root.clone(),
			stale: vec![output.join("go")],
			spared: vec![],
			obsolete: Vec::new(),
		},
	};
	assert!(generated.check_baseline(&baseline).is_ok());
	assert!(!root.join("new").exists());
	assert!(!root.join("bind").exists());
	#[cfg(unix)]
	{
		std::os::unix::fs::symlink(&root, root.join("alias")).unwrap();
		let generated = Output {
			owned: Owned {
				root: root.clone(),
				stale: vec![root.join("alias/new/..")],
				spared: vec![],
				obsolete: Vec::new(),
			},
			..generated
		};
		assert!(
			generated
				.check_baseline(&baseline)
				.unwrap_err()
				.contains("export replaces")
		);
		std::os::unix::fs::symlink(&baseline, root.join("baseline-link.json")).unwrap();
		assert!(generated.check_baseline(&root.join("baseline-link.json")).is_err());
	}
}

#[test]
fn prunes_only_the_std_crate_rust2_ffi_wrote() {
	let root = std::env::current_dir()
		.unwrap()
		.join(".tmp")
		.join(format!("legacy-std-{}", std::process::id()));
	let _ = std::fs::remove_dir_all(&root);
	let left = |manifest: &str| {
		std::fs::create_dir_all(root.join("std/src")).unwrap();
		std::fs::write(root.join("std/Cargo.toml"), manifest).unwrap();
		std::fs::write(root.join("std/src/lib.rs"), "// lib").unwrap();
		Owned::of(&root, "p").prune(&HashSet::new(), vec![]).unwrap();
		root.join("std/src/lib.rs").exists()
	};
	assert!(left("[package]\nname = \"mine\"\n"), "a consumer's own std/ went");
	// A consumer's link to a generated manifest kept elsewhere.
	#[cfg(unix)]
	{
		let shared = root.join("shared.toml");
		std::fs::write(&shared, format!("{LEGACY_STD}p.\n")).unwrap();
		std::fs::remove_file(root.join("std/Cargo.toml")).unwrap();
		std::os::unix::fs::symlink(&shared, root.join("std/Cargo.toml")).unwrap();
		Owned::of(&root, "p").prune(&HashSet::new(), vec![]).unwrap();
		assert!(
			root.join("std/src/lib.rs").exists(),
			"a std/ whose manifest is a link went"
		);
		std::fs::remove_file(root.join("std/Cargo.toml")).unwrap();
	}
	assert!(
		!left(&format!("{LEGACY_STD}p.\n[package]\n")),
		"the std/ an earlier export wrote stays"
	);
	assert!(!root.join("std").exists(), "the emptied std/ stays");
	std::fs::remove_dir_all(&root).unwrap();
}

/// A second write of the same export keeps every file's mtime, and drops only the files in
/// the directories it owns that it no longer writes, with any directory that leaves empty.
#[test]
fn rewrite_keeps_unchanged_files() {
	let root = std::env::current_dir()
		.unwrap()
		.join(".tmp")
		.join(format!("rewrite-{}", std::process::id()));
	let _ = std::fs::remove_dir_all(&root);
	let go = root.join("go");
	let output = |files: &[(&str, &str)]| Output {
		names: Default::default(),
		files: files
			.iter()
			.map(|(path, text)| (root.join(path), text.to_string()))
			.collect(),
		owned: Owned {
			root: root.clone(),
			stale: vec![go.clone()],
			spared: vec![go.join("staged.node")],
			obsolete: vec![
				(root.clone(), PathBuf::from("src/rt/old.rs")),
				(root.clone(), PathBuf::from("src/linked/old.rs")),
			],
		},
	};
	let first = [
		("Cargo.toml", "a"),
		("go/rt/rt.go", "rt"),
		("go/old/old.go", "old"),
		("go/old/deep/old.go", "old"),
	];
	output(&first).write().unwrap();
	std::fs::write(root.join("go/rt/stray.go"), "stray").unwrap();
	std::fs::write(go.join("staged.node"), "staged").unwrap();
	std::fs::write(root.join("kept.txt"), "kept").unwrap();
	std::fs::create_dir_all(root.join("src/rt")).unwrap();
	std::fs::write(root.join("src/rt/old.rs"), "old").unwrap();
	std::fs::write(root.join("src/mine.rs"), "mine").unwrap();
	// A link the consumer made out of the export, whose same-named file is not the export's.
	let outside = std::env::current_dir()
		.unwrap()
		.join(".tmp")
		.join(format!("rewrite-outside-{}", std::process::id()));
	let _ = std::fs::remove_dir_all(&outside);
	std::fs::create_dir_all(&outside).unwrap();
	std::fs::write(outside.join("old.rs"), "shared").unwrap();
	#[cfg(unix)]
	std::os::unix::fs::symlink(&outside, root.join("src/linked")).unwrap();
	// Set in the past, so a rewrite would move it.
	let past = std::time::SystemTime::UNIX_EPOCH + std::time::Duration::from_secs(1 << 30);
	for path in ["Cargo.toml", "go/rt/rt.go"] {
		let file = std::fs::File::options().write(true).open(root.join(path)).unwrap();
		file.set_modified(past).unwrap();
	}
	let mtime = |path: &str| std::fs::metadata(root.join(path)).unwrap().modified().unwrap();
	output(&[("Cargo.toml", "a"), ("go/rt/rt.go", "rt"), ("go/new.go", "new")])
		.write()
		.unwrap();
	assert_eq!([mtime("Cargo.toml"), mtime("go/rt/rt.go")], [past, past]);
	assert_eq!(std::fs::read_to_string(root.join("go/new.go")).unwrap(), "new");
	assert!(!root.join("go/old").exists(), "an emptied directory stays");
	assert!(
		!root.join("go/rt/stray.go").exists(),
		"a file the export does not write stays"
	);
	assert!(
		root.join("kept.txt").exists(),
		"a file outside the export's directories went"
	);
	assert!(
		go.join("staged.node").exists(),
		"a spared file the consumer staged went"
	);
	assert!(
		!root.join("src/rt").exists(),
		"an obsolete file, or its emptied directory, stays"
	);
	assert!(root.join("src/mine.rs").exists(), "a file beside an obsolete one went");
	assert_eq!(
		std::fs::read_to_string(outside.join("old.rs")).unwrap(),
		"shared",
		"a file through a link out of the export went"
	);
	let _ = std::fs::remove_dir_all(&outside);
	std::fs::remove_file(go.join("staged.node")).unwrap();
	output(&[("Cargo.toml", "b")]).write().unwrap();
	assert_eq!(std::fs::read_to_string(root.join("Cargo.toml")).unwrap(), "b");
	assert!(!go.exists(), "the export's emptied directory stays");
	// A directory it owns that is a link goes as the link, leaving what it points to.
	#[cfg(unix)]
	{
		let elsewhere = root.join("elsewhere");
		std::fs::create_dir_all(&elsewhere).unwrap();
		std::fs::write(elsewhere.join("kept.go"), "kept").unwrap();
		std::os::unix::fs::symlink(&elsewhere, &go).unwrap();
		output(&[("go/rt/rt.go", "rt")]).write().unwrap();
		assert!(elsewhere.join("kept.go").exists(), "pruning followed a link");
		assert!(!go.is_symlink() && go.join("rt/rt.go").exists());
		// So does a changed file that is a link.
		std::fs::remove_file(go.join("rt/rt.go")).unwrap();
		std::os::unix::fs::symlink(elsewhere.join("kept.go"), go.join("rt/rt.go")).unwrap();
		output(&[("go/rt/rt.go", "rt")]).write().unwrap();
		assert_eq!(std::fs::read_to_string(elsewhere.join("kept.go")).unwrap(), "kept");
		assert!(!go.join("rt/rt.go").is_symlink());
		assert_eq!(std::fs::read_to_string(go.join("rt/rt.go")).unwrap(), "rt");
		// And a link left where a changed file is first written.
		std::os::unix::fs::symlink(elsewhere.join("kept.go"), root.join(".Cargo.toml.rust2-ffi")).unwrap();
		output(&[("Cargo.toml", "linked")]).write().unwrap();
		assert_eq!(std::fs::read_to_string(elsewhere.join("kept.go")).unwrap(), "kept");
		assert!(!root.join("Cargo.toml").is_symlink());
		assert_eq!(std::fs::read_to_string(root.join("Cargo.toml")).unwrap(), "linked");
	}
	// A hard link to a changed file keeps its content.
	let linked = root.join("linked.txt");
	std::fs::write(&linked, "kept").unwrap();
	std::fs::remove_file(root.join("Cargo.toml")).unwrap();
	std::fs::hard_link(&linked, root.join("Cargo.toml")).unwrap();
	output(&[("Cargo.toml", "c")]).write().unwrap();
	assert_eq!(std::fs::read_to_string(&linked).unwrap(), "kept");
	assert_eq!(std::fs::read_to_string(root.join("Cargo.toml")).unwrap(), "c");
	std::fs::remove_dir_all(&root).unwrap();
}
