use super::*;

#[test]
fn executable_is_the_artifact_cargo_reports() {
	let stdout = concat!(
		r#"{"reason":"compiler-artifact","package_id":"serde","executable":null}"#,
		"\n",
		r#"{"reason":"compiler-artifact","target":{"name":"rust2-lite"},"executable":"/target/release/rust2-lite"}"#,
		"\n",
		r#"{"target":{"name":"other"},"executable":"/target/other"}"#,
		"\n",
		r#"{"reason":"build-finished","success":true}"#,
		"\n",
	);
	assert_eq!(
		artifacts(stdout.as_bytes(), "rust2-lite").unwrap(),
		[
			PathBuf::from("/target/release/rust2-lite"),
			PathBuf::from("/target/other")
		]
	);
}

#[test]
fn executable_fails_without_one() {
	let stdout = concat!(r#"{"reason":"build-finished","success":true}"#, "\n");
	assert!(artifacts(stdout.as_bytes(), "rust2-lite").is_err());
	assert!(artifacts(b"not json\n", "rust2-lite").is_err());
}

#[test]
fn identical_pairs_replay_and_only_unused_versions_are_pruned() {
	use crate::{Step, Tests};
	let root = std::env::temp_dir().join(format!("rust2-stage-{}", std::process::id()));
	let cache = root.join("stage");
	let target = root.join("target");
	let stage = |name: &str, version: &str| {
		let dir = cache.join(name);
		fs::create_dir_all(&dir).unwrap();
		fs::create_dir_all(&target).unwrap();
		let src = target.join(format!("{name}{}", std::env::consts::EXE_SUFFIX));
		fs::write(&src, version).unwrap();
		publish(&dir, &[src], name, &[]).unwrap()
	};
	let step = Step {
		tests: &Tests::new("tool", "/unused/tests", "/unused/target/tmp"),
		stamp: &root.join("stamp"),
		reads: &[],
		writes: &[],
	};
	let check = |cli: &Staged, helper: &Staged, miss| {
		let mut cmd = Command::new(cli.path());
		cmd.env("RUST2_EXTRACT", helper.path());
		let mut ran = false;
		step.check(&cmd, || ran = true);
		assert_eq!(ran, miss);
	};
	let first = stage("rust2-ffi", "v1");
	let helper = stage("rust2-extract", "v1");
	check(&first, &helper, true);
	let other = stage("rust2-ffi", "v1");
	drop(first);
	check(&other, &stage("rust2-extract", "v1"), false);
	let next = stage("rust2-ffi", "v2");
	check(&next, &helper, true);
	let new_helper = stage("rust2-extract", "v2");
	check(&next, &new_helper, true);
	fs::remove_dir_all(&target).unwrap();
	for staged in [&other, &helper] {
		assert_eq!(fs::read(staged.path()).unwrap(), b"v1");
	}
	let old = other.path().to_owned();
	drop(other);
	let latest = next.path().to_owned();
	drop(next);
	assert!(latest.exists());
	let reopened = Staged::open(latest.clone()).unwrap();
	drop(stage("rust2-ffi", "v3"));
	assert!(!old.exists());
	assert_eq!(fs::read(reopened.path()).unwrap(), b"v2");
	drop((reopened, helper, new_helper));
	// Interrupt reclamation after the rename and removal of just the lock file.
	let partial = cache.join("rust2-ffi/partial");
	fs::rename(latest.parent().unwrap(), &partial).unwrap();
	fs::remove_file(partial.join("hold")).unwrap();
	assert_eq!(fs::read(stage("rust2-ffi", "v2").path()).unwrap(), b"v2");
	assert!(!partial.exists());
	fs::remove_dir_all(root).unwrap();
}

#[test]
fn a_recipe_holds_its_pair_between_processes() {
	let root = std::env::temp_dir().join(format!("rust2-recipe-{}", std::process::id()));
	let base = root.join(".work/stage/fixtures");
	let cache = base.join("test/dev");
	let slot = |cmd: &Command| {
		let id = cmd.get_envs().find(|(k, _)| *k == SLOT).unwrap().1.unwrap();
		cache.join(id)
	};
	let mut cmd = Command::new("nextest");
	let first = fixture_run(&root, &mut cmd).unwrap();
	let locks = slot(&cmd);
	let second = fixture_run(&root, &mut cmd).unwrap();
	let other = slot(&cmd);
	assert_ne!(locks, other);
	let stage = |name: &str, v: &str, pins: &[PathBuf]| {
		let dir = cache.join(name);
		fs::create_dir_all(&dir).unwrap();
		let src = root.join(format!("{name}{}", std::env::consts::EXE_SUFFIX));
		fs::write(&src, v).unwrap();
		publish(&dir, &[src], name, pins).unwrap().path
	};
	let saved = std::sync::OnceLock::new();
	let pair = crate::Tests::once_in(&saved, &locks, "ffi-pair", || {
		(stage("rust2-ffi", "a", &[]), stage("rust2-extract", "a", &[]))
	});
	let pins = live_pairs(&base, &cache, &other).unwrap();
	for name in ["rust2-ffi", "rust2-extract"] {
		stage(name, "b", &pins);
	}
	let later = std::sync::OnceLock::new();
	let (ffi, extract): &Pair = crate::Tests::once_in(&later, &locks, "ffi-pair", || panic!("rebuilt"));
	assert_eq!(pair, &(ffi.clone(), extract.clone()));
	for path in [ffi, extract] {
		assert_eq!(fs::read(Staged::open(path.clone()).unwrap().path()).unwrap(), b"a");
	}
	drop(first);
	let pins = live_pairs(&base, &cache, &other).unwrap();
	for name in ["rust2-ffi", "rust2-extract"] {
		stage(name, "b", &pins);
	}
	assert!(!ffi.exists() && !extract.exists());
	drop(second);
	fs::remove_dir_all(root).unwrap();
}
