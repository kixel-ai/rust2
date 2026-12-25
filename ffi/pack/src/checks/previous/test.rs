use super::*;

fn version(text: &str) -> Version {
	Version::parse(text).unwrap_or_else(|| panic!("{text} is a version"))
}

#[test]
fn a_prerelease_sorts_before_its_release() {
	let sorted = [
		"0.4.9",
		"0.4.12-alpha.2",
		"0.4.12-alpha.10",
		"0.4.12-beta.0",
		"0.4.12-rc.1",
		"0.4.12",
		"0.5.0",
		"1.0.0",
	];
	assert!(sorted.map(version).is_sorted_by(|a, b| a < b));
}

#[test]
fn reads_only_what_every_registry_spells() {
	for text in [
		"1.0",
		"1.0.0.0",
		"01.0.0",
		"1.0.0-pre",
		"1.0.0-alpha",
		"1.0.0-rc.01",
		"1.0.0-dev.1",
		"1.0.0+build.1",
		"+1.0.0",
		"",
		"1.0.0-rc.1.2",
	] {
		assert_eq!(Version::parse(text), None, "{text}");
	}
}

#[test]
fn breaking_is_the_leftmost_nonzero_part() {
	for (old, new, compatible) in [
		("1.2.3", "1.9.0", true),
		("1.2.3", "2.0.0", false),
		("0.4.12", "0.4.13", true),
		("0.4.12", "0.5.0", false),
		("0.0.3", "0.0.4", false),
		("0.0.0", "0.0.0", true),
		("1.0.0-rc.1", "1.0.0", false),
		("1.0.0", "1.0.1-alpha.1", false),
	] {
		assert_eq!(version(old).compatible(version(new)), compatible, "{old} {new}");
	}
}

#[test]
fn finds_the_releases_a_version_answers_to() {
	let tags = [
		"moq-ffi-v0.4.10",
		"moq-ffi-v0.4.12",
		"moq-ffi-v0.5.0-rc.1",
		"other-v0.4.11",
		"moq-ffi-v0.4.11",
		"moq-ffi-v1.2.3",
		"moq-ffi-v1.3.0-rc.1",
		"moq-ffi-v0.4.11-nightly",
	]
	.map(String::from);
	let find = |version| {
		earlier("moq-ffi", version, &tags)
			.unwrap()
			.map(Option::unwrap_or_default)
	};
	assert_eq!(find("0.4.12"), ["0.4.11", "0.4.11"]);
	assert_eq!(find("0.5.0"), ["0.5.0-rc.1", ""]);
	assert_eq!(find("0.4.10"), ["", ""]);
	// A prerelease between them leaves the stable release the baseline.
	assert_eq!(find("1.3.0"), ["1.3.0-rc.1", "1.2.3"]);
	// A version with no precedence answers to nothing only where there is nothing.
	assert!(earlier("moq-ffi", "1.0.0-dev", &tags).is_err());
	assert_eq!(earlier("moq-net", "1.0.0-dev", &tags).unwrap(), [None, None]);
}
