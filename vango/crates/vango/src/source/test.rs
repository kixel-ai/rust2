use std::path::Path;

use url::Url;

use super::{GitSource, LockSource, crates_io_dir, git_ident};

#[test]
fn names_cargo_home_directories_as_cargo_does() {
	// Directory names the pinned Cargo created.
	assert_eq!(
		crates_io_dir(Path::new("/home")),
		Path::new("/home/registry/src/index.crates.io-1949cf8c6b5b557f")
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
		LockSource::CratesIo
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
	assert!(LockSource::parse("registry+https://example.com/index").is_err());
	assert!(LockSource::parse("git+https://example.com/repo").is_err());
}
