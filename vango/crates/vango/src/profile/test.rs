use std::path::PathBuf;

use semver::Version;
use toml::Table;

use super::{DEPENDENCY_OPT_LEVEL, Profiles};
use crate::package::{Package, PackageId};

fn package(name: &str, registry: bool) -> Package {
	Package {
		id: PackageId { repr: name.into() },
		name: name.into(),
		version: Version::new(1, 0, 0),
		source: registry.then(|| "registry+https://github.com/rust-lang/crates.io-index".into()),
		manifest_path: PathBuf::from(format!("/{name}/Cargo.toml")),
		authors: Vec::new(),
		description: None,
		homepage: None,
		repository: None,
		license: None,
		license_file: None,
		readme: None,
		rust_version: None,
		links: None,
		default_run: None,
		targets: Vec::new(),
		features: Default::default(),
		dependencies: Vec::new(),
	}
}

/// The opt-level of a unit of `package` under `profile`, given the workspace's `[profile]` tables.
fn level(manifest: &str, profile: &str, package: &Package, member: bool, host: bool) -> String {
	let manifest: Table = manifest.parse().unwrap();
	let profiles = Profiles::new(&manifest, &Table::new(), None).unwrap();
	let local = package.source.is_none();
	profiles.get(profile, package, member, local, host).unwrap().opt_level
}

#[test]
fn optimizes_only_registry_and_git_target_dependencies_of_dev_profiles() {
	let registry = package("serde", true);
	let path = package("sibling", false);
	for profile in ["dev", "test"] {
		assert_eq!(level("", profile, &registry, false, false), DEPENDENCY_OPT_LEVEL);
		// A path dependency is editable, a member is the workspace's own, and a host unit runs once per
		// expansion: each keeps the profile's level.
		assert_eq!(level("", profile, &path, false, false), "0");
		assert_eq!(level("", profile, &path, true, false), "0");
		assert_eq!(level("", profile, &registry, false, true), "0");
	}
	assert_eq!(level("", "release", &registry, false, false), "3");
	let custom = "[test-fast]\ninherits = \"test\"\n";
	assert_eq!(
		level(custom, "test-fast", &registry, false, false),
		DEPENDENCY_OPT_LEVEL
	);
}

#[test]
fn an_explicit_level_wins_over_the_dependency_default() {
	let registry = package("serde", true);
	// A profile's own level reaches its dependencies, as Cargo gives it, even through `inherits`.
	assert_eq!(level("[dev]\nopt-level = 0\n", "test", &registry, false, false), "0");
	let custom = "[test-fast]\ninherits = \"test\"\nopt-level = 3\n";
	assert_eq!(level(custom, "test-fast", &registry, false, false), "3");
	// A wildcard and a named override win too, the named one over the wildcard.
	let wildcard = "[dev.package.\"*\"]\nopt-level = 0\n[dev.package.serde]\nopt-level = 3\n";
	assert_eq!(level(wildcard, "dev", &package("other", true), false, false), "0");
	assert_eq!(level(wildcard, "dev", &registry, false, false), "3");
	// `build-override` keeps reaching host units.
	let build = "[dev.build-override]\nopt-level = 2\n";
	assert_eq!(level(build, "dev", &registry, false, true), "2");
}
