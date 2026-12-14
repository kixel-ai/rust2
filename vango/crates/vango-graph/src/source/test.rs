use std::path::Path;

use url::Url;

use super::{GitSource, Location, LockSource, Origin, SourceId, Sources, git_ident};

#[test]
fn names_cargo_home_directories_as_cargo_does() {
	// Directory names the pinned Cargo created.
	let sources = Sources::default();
	assert_eq!(
		sources
			.origin(
				Path::new("/home"),
				"registry+https://github.com/rust-lang/crates.io-index"
			)
			.unwrap(),
		Origin::Unpacked("/home/registry/src/index.crates.io-1949cf8c6b5b557f".into())
	);
	let url = Url::parse("https://github.com/kixelated/uniffi-rs").unwrap();
	assert_eq!(git_ident(&url).unwrap(), "uniffi-rs-4fd2ab83783d2143");
	let url = Url::parse("https://github.com/Kixelated/uniffi-rs.git/").unwrap();
	assert_eq!(git_ident(&url).unwrap(), "uniffi-rs-4fd2ab83783d2143");
}

#[test]
fn parses_lock_sources() {
	assert_eq!(
		LockSource::parse("registry+https://github.com/rust-lang/crates.io-index").unwrap(),
		LockSource::Registry(SourceId::crates_io())
	);
	let LockSource::Git(GitSource { url, reference, commit }) = LockSource::parse(
		"git+https://github.com/kixelated/uniffi-rs?rev=35209f3#35209f3f87051b940f68138fe685ed3ecfb02038",
	)
	.unwrap() else {
		panic!("not git");
	};
	assert_eq!(url.as_str(), "https://github.com/kixelated/uniffi-rs");
	assert_eq!(reference, Some(("rev".into(), "35209f3".into())));
	assert_eq!(commit, "35209f3f87051b940f68138fe685ed3ecfb02038");
	// A sparse source keeps its prefix, and a git index registry gains one.
	for source in [
		"sparse+https://example.com/index/",
		"registry+https://example.com/index",
	] {
		let LockSource::Registry(id) = LockSource::parse(source).unwrap() else {
			panic!("not a registry");
		};
		assert_eq!(id.lock_string(), source);
	}
	assert_ne!(
		LockSource::parse("sparse+https://example.com/index").unwrap(),
		LockSource::parse("registry+https://example.com/index").unwrap()
	);
	assert!(LockSource::parse("git+https://example.com/repo").is_err());
	assert!(LockSource::parse("https://example.com/repo").is_err());
}

#[test]
fn follows_replace_with_chains() {
	let home = tempfile::tempdir().unwrap();
	let home = home.path();
	let vendor = home.join("vendor");
	let mut sources = Sources::default();
	sources.add_source("crates-io", None, Some("mirror".into())).unwrap();
	sources
		.add_source(
			"mirror",
			Some(Location::Registry("sparse+https://mirror.example/".into())),
			Some("vendored".into()),
		)
		.unwrap();
	sources
		.add_source("vendored", Some(Location::Directory(vendor.clone())), None)
		.unwrap();
	assert_eq!(
		sources
			.origin(home, "registry+https://github.com/rust-lang/crates.io-index")
			.unwrap(),
		Origin::Directory(vendor.clone())
	);
	// The mirror's own packages are replaced too; an unconfigured registry is read where Cargo
	// unpacks it, named by its host.
	assert_eq!(
		sources.origin(home, "sparse+https://mirror.example/").unwrap(),
		Origin::Directory(vendor.clone())
	);
	let Origin::Unpacked(dir) = sources.origin(home, "registry+https://other.example/index").unwrap() else {
		panic!("not unpacked");
	};
	assert!(
		dir.parent() == Some(home.join("registry/src").as_path())
			&& dir.file_name().unwrap().to_str().unwrap().starts_with("other.example-"),
		"{}",
		dir.display()
	);

	// A source defined twice, and a cycle, are refused.
	let error = sources
		.add_source("again", Some(Location::Directory(vendor)), None)
		.unwrap_err();
	assert!(format!("{error:#}").contains("already defines"), "{error:#}");
	let mut cycle = Sources::default();
	cycle.add_source("crates-io", None, Some("a".into())).unwrap();
	for (name, next) in [("a", "b"), ("b", "a")] {
		let location = Location::Registry(format!("https://{name}.example/"));
		cycle.add_source(name, Some(location), Some(next.into())).unwrap();
	}
	let error = cycle.origin(home, "registry+https://a.example/").unwrap_err();
	assert!(format!("{error:#}").contains("cycle"), "{error:#}");
}
