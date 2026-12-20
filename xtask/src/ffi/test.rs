use super::*;
use crate::test::args;

#[test]
fn benchmark_ignores_native_staging_without_invalidating_it() {
	let dir = tempfile::tempdir().unwrap();
	let api = dir.path().join("aarch64-linux-android.json");
	fs::write(&api, "{}").unwrap();
	fs::write(api.with_extension("source"), b"native").unwrap();
	assert!(
		staged_apis(dir.path(), Facade::Benchmark, Some(b"benchmark"))
			.unwrap()
			.is_empty()
	);
	assert!(staged_apis(dir.path(), Facade::Native, Some(b"other")).is_err());
	assert_eq!(staged_apis(dir.path(), Facade::Native, Some(b"native")).unwrap(), [api]);
}

#[test]
fn each_platform_stages_only_its_target_and_the_run_steps_reuse_the_build() {
	assert_eq!(
		parse(OsStr::new("moq-api"), args(&["aarch64-apple-ios", "my checkout"])).unwrap(),
		Task::Api("aarch64-apple-ios".into(), Some("my checkout".into()))
	);
	for invalid in ["", "../unrelated", "/outside", r"C:\outside"] {
		assert!(parse(OsStr::new("moq-api"), args(&[invalid])).is_err());
	}
	assert_eq!(
		parse(OsStr::new("moq-cpp-run"), vec![]).unwrap(),
		Task::Link(Program::Cpp, native::BUILD.into())
	);
	assert_eq!(
		parse(OsStr::new("moq-swift-run"), args(&["target/export/moq/target/static"])).unwrap(),
		Task::Link(Program::Swift, "target/export/moq/target/static".into())
	);
}

#[test]
fn android_arm_uses_the_ndks_compiler_name_but_cargos_target_keys() {
	let root = tempfile::tempdir().unwrap();
	let host = if cfg!(target_os = "macos") {
		"darwin-x86_64"
	} else {
		"linux-x86_64"
	};
	let bin = root.path().join("toolchains/llvm/prebuilt").join(host).join("bin");
	let mut cmd = Command::new("rust2-ffi");
	let target = "armv7-linux-androideabi";
	assert!(android(&mut cmd, root.path(), target).is_err());
	fs::create_dir_all(&bin).unwrap();
	let clang = bin.join("armv7a-linux-androideabi24-clang");
	fs::write(&clang, []).unwrap();
	android(&mut cmd, root.path(), target).unwrap();
	let env = cmd.get_envs().collect::<std::collections::BTreeMap<_, _>>();
	assert_eq!(env[OsStr::new("CC_armv7_linux_androideabi")], Some(clang.as_os_str()));
	assert_eq!(
		env[OsStr::new("AR_armv7_linux_androideabi")],
		Some(bin.join("llvm-ar").as_os_str())
	);
}

#[test]
fn parallel_checks_propagate_either_failure_in_recipe_order() {
	let fail = |name: &str| Err(Error::msg(name.into()));
	let first = || fail("first");
	let second = || fail("second");
	assert_eq!(both(first, || Ok(())).unwrap_err().to_string(), "first");
	assert_eq!(both(|| Ok(()), second).unwrap_err().to_string(), "second");
	assert_eq!(both(first, second).unwrap_err().to_string(), "first");
}
