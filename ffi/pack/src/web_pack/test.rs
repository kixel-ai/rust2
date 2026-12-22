use super::*;

fn package(features: &[(&str, &[&str])]) -> Package {
	Package {
		name: "video".into(),
		lib: "video".into(),
		version: "1.0.0".into(),
		directory: PathBuf::new(),
		workspace: PathBuf::new(),
		description: None,
		license: None,
		repository: None,
		homepage: None,
		features: features
			.iter()
			.map(|(name, values)| ((*name).into(), values.iter().map(|value| (*value).into()).collect()))
			.collect(),
	}
}

#[test]
fn feature_exclusions_expand_groups_and_preserve_leaves() {
	let package = package(&[
		("default", &["mobile"]),
		("mobile", &["software", "mediacodec"]),
		("software", &[]),
		("mediacodec", &[]),
		("other", &[]),
	]);
	let args = vec![
		"--features".into(),
		"".into(),
		"--exclude-features".into(),
		r#"{"wasm32-wasip1":["mediacodec"]}"#.into(),
	];
	assert_eq!(
		feature_args(&package, &args).unwrap(),
		vec!["--no-default-features", "--features", "other,software"]
	);
}

#[test]
fn feature_requests_fail_for_unknown_exclusions() {
	let package = package(&[("default", &[])]);
	let args = vec!["--exclude-features".into(), r#"{"wasm32-wasip1":["unknown"]}"#.into()];
	assert!(feature_args(&package, &args).is_err());
}

#[test]
fn empty_feature_request_selects_all_features() {
	let package = package(&[("default", &[]), ("media", &[])]);
	let args = vec!["--features".into(), "".into()];
	assert_eq!(feature_args(&package, &args).unwrap(), vec!["--all-features"]);
}
