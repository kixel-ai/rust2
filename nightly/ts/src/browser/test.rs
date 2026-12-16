use super::*;
use std::fs;

fn scratch(case: &str) -> PathBuf {
	for n in 0.. {
		let dir = std::env::temp_dir().join(format!("rust2-ts-{case}-{}-{n}", std::process::id()));
		match fs::create_dir(&dir) {
			Ok(()) => return dir,
			Err(err) if err.kind() == std::io::ErrorKind::AlreadyExists => continue,
			Err(err) => panic!("creating {}: {err}", dir.display()),
		}
	}
	unreachable!()
}

#[test]
fn cargo_publishes_first() {
	let root = scratch("cargo-first");
	let dir = root.join("build");
	let cargo = root.join("cargo");
	fs::create_dir(&cargo).unwrap();
	fs::write(cargo.join("CACHEDIR.TAG"), "cargo").unwrap();
	make_target_dir(
		&dir,
		|temp| {
			fs::create_dir_all(temp)?;
			assert!(!dir.try_exists()?);
			fs::rename(&cargo, &dir)
		},
		|from, to| {
			assert_eq!(fs::read_to_string(from.join("CACHEDIR.TAG")).unwrap(), CACHEDIR_TAG);
			publish_target(from, to)
		},
	)
	.unwrap();
	assert_eq!(fs::read_to_string(dir.join("CACHEDIR.TAG")).unwrap(), "cargo");
	fs::remove_dir_all(dir).unwrap();
	fs::remove_dir(root).unwrap();
}

#[test]
fn rust2_ts_publishes_first() {
	let root = scratch("ts-first");
	let dir = root.join("build");
	let cargo = root.join("cargo");
	fs::create_dir(&cargo).unwrap();
	fs::write(cargo.join("CACHEDIR.TAG"), "cargo").unwrap();
	make_target_dir(
		&dir,
		|path| fs::create_dir_all(path),
		|from, to| {
			publish_target(from, to).unwrap();
			assert_eq!(fs::read_to_string(dir.join("CACHEDIR.TAG")).unwrap(), CACHEDIR_TAG);
			assert!(fs::rename(&cargo, &dir).is_err());
			fs::remove_dir_all(&cargo).unwrap();
			Ok(())
		},
	)
	.unwrap();
	assert_eq!(fs::read_to_string(dir.join("CACHEDIR.TAG")).unwrap(), CACHEDIR_TAG);
	fs::remove_dir_all(dir).unwrap();
	fs::remove_dir(root).unwrap();
}

#[test]
fn preserves_existing_target_file() {
	let root = scratch("existing-file");
	let dir = root.join("build");
	fs::write(&dir, b"original").unwrap();
	let result = target_dir(&dir);
	assert!(result.is_err(), "{result:?}");
	assert_eq!(fs::read(&dir).unwrap(), b"original");
	fs::remove_file(dir).unwrap();
	fs::remove_dir(root).unwrap();
}

#[test]
fn preserves_racing_target_file() {
	let root = scratch("racing-file");
	let dir = root.join("build");
	let result = make_target_dir(
		&dir,
		|path| fs::create_dir_all(path),
		|from, to| {
			fs::write(to, b"original").unwrap();
			publish_target(from, to)
		},
	);
	assert!(result.is_err(), "{result:?}");
	assert_eq!(fs::read(&dir).unwrap(), b"original");
	fs::remove_file(dir).unwrap();
	fs::remove_dir(root).unwrap();
}

#[test]
fn propagates_an_unrelated_rename_failure() {
	let root = scratch("missing");
	let dir = root.join("build");
	let result = make_target_dir(
		&dir,
		|path| fs::create_dir_all(path),
		|from, to| {
			fs::remove_dir_all(from).unwrap();
			publish_target(from, to)
		},
	);
	assert!(result.is_err());
	fs::remove_dir(root).unwrap();
}

#[test]
fn takes_the_features_apart() {
	for spelling in [
		&["--features", "a,dep/b"][..],
		&["--features=a dep/b"],
		&["-F", "a", "-F", "dep/b"],
		&["-Fa,dep/b"],
		&["-F=a", "--features", "dep/b"],
	] {
		let cargo: Vec<String> = spelling.iter().map(|s| s.to_string()).collect();
		let args = Args::parse(&cargo).unwrap();
		assert_eq!(
			(args.features, args.rest),
			(vec!["a".into(), "dep/b".into()], vec![]),
			"{spelling:?}"
		);
	}
	let cargo = ["--no-default-features", "--locked", "--config", "a=1", "--quiet"];
	let args = Args::parse(&cargo.map(String::from)).unwrap();
	assert!(args.no_default);
	assert_eq!(args.rest, ["--locked", "--config", "a=1", "--quiet"]);
	assert_eq!(
		args.resolution(),
		["--locked", "--config", "a=1", "--no-default-features"]
	);
	for trailing in ["--features", "-F"] {
		assert!(Args::parse(&[trailing.to_string()]).is_err(), "{trailing}");
	}
}

#[test]
fn keeps_the_overrides_cargo_applies() {
	let package = |name: &str| Package {
		name: name.into(),
		version: "1.0.0".into(),
		source: Source::Registry,
	};
	let built = [package("named"), package("versioned")];
	let dev: toml::Table = toml::from_str(
		r#"
			debug = 1
			[package.named]
			opt-level = 3
			[package.unbuilt]
			opt-level = 3
			[package."versioned@1"]
			opt-level = 2
			[package."versioned@2"]
			opt-level = 2
			[package."https://example.com/index#other@1.0.0"]
			opt-level = 2
			"#,
	)
	.unwrap();
	let expected: toml::Table = toml::from_str(
		r#"
			debug = 1
			[package.named]
			opt-level = 3
			[package."versioned@1"]
			opt-level = 2
			[package."https://example.com/index#other@1.0.0"]
			opt-level = 2
			"#,
	)
	.unwrap();
	assert_eq!(dev_profile(dev, "pkg", &built), Ok(expected));
	let star: toml::Table = toml::from_str("[package.\"*\"]\ndebug-assertions = false").unwrap();
	assert!(dev_profile(star, "pkg", &built).is_err());
}
