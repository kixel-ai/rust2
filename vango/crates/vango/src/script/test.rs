use super::{Directives, LinkArgs};

#[test]
fn parses_both_syntaxes() {
	let parsed = Directives::parse(
		"noise\ncargo::rustc-cfg=foo\ncargo:rustc-link-lib=static=z\ncargo::rustc-flags=-l ssl -L/opt/lib\n\
		 cargo::rustc-env=KEY=a=b\ncargo:root=/out\ncargo::metadata=include=/inc\ncargo::rustc-link-arg-bin=app=-Wl,x\n\
		 cargo::rerun-if-changed=build.rs\ncargo::rerun-if-env-changed=CC\ncargo::warning=careful\n",
	)
	.unwrap();
	assert_eq!(parsed.cfgs, ["foo"]);
	assert_eq!(parsed.link_libs, ["static=z", "ssl"]);
	assert_eq!(parsed.link_search, ["/opt/lib"]);
	assert_eq!(parsed.env, [("KEY".into(), "a=b".into())]);
	assert_eq!(
		parsed.metadata,
		[("root".into(), "/out".into()), ("include".into(), "/inc".into())]
	);
	assert_eq!(parsed.link_args, [(LinkArgs::Bin("app".into()), "-Wl,x".into())]);
	assert_eq!(parsed.rerun_if_changed, ["build.rs"]);
	assert_eq!(parsed.rerun_if_env_changed, ["CC"]);
	assert_eq!(parsed.warnings, ["careful"]);
}

#[test]
fn rejects_unknown_new_directives() {
	assert!(Directives::parse("cargo::rustc-nonsense=1\n").is_err());
	assert!(Directives::parse("cargo::rustc-flags=-C opt-level=3\n").is_err());
}
