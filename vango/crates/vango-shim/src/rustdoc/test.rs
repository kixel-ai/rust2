use super::*;

fn os(args: &[&str]) -> Vec<OsString> {
	args.iter().map(OsString::from).collect()
}

/// What `cargo doc` passes for rust2-release's JSON run.
const CARGO: &[&str] = &[
	"--edition=2024",
	"--crate-type",
	"lib",
	"--crate-name",
	"app",
	"app/src/lib.rs",
	"-o",
	"/w/target/doc",
	"--error-format=json",
	"-C",
	"metadata=b8a3",
	"-L",
	"dependency=/w/target/debug/deps",
	"--extern",
	"dep=/w/target/debug/deps/libdep-8c.rmeta",
	"-Z",
	"unstable-options",
	"--output-format=json",
	"--crate-version",
	"0.1.0",
];

#[test]
fn plans_cargo_json() {
	let unit = plan(&os(CARGO)).unwrap();
	assert_eq!(unit.tool, Tool::RustdocJson);
	assert_eq!(unit.stem, "app");
	assert_eq!(unit.out_dir, PathBuf::from("/w/target/doc"));
	assert_eq!(unit.externs, [PathBuf::from("/w/target/debug/deps/libdep-8c.rmeta")]);
	assert_eq!(unit.crates, [PathBuf::from("/w/target/debug/deps")]);
	assert_eq!(unit.link, None);
	assert!(!unit.remap_cwd);
	assert!(unit.owns("app.json"));
	assert!(!unit.owns("app"));
	assert!(!unit.owns("app_more.json"));
	assert!(!unit.owns("crates.js"));
	// Every argument keys, the values of options included.
	assert_eq!(unit.args.len(), CARGO.len());

	let mut split = CARGO.to_vec();
	split.retain(|arg| *arg != "--output-format=json");
	split.extend(["-w", "json"]);
	assert_eq!(plan(&os(&split)).unwrap().tool, Tool::RustdocJson);
}

#[test]
fn passes_html_and_other_runs() {
	let html: Vec<&str> = CARGO
		.iter()
		.copied()
		.filter(|arg| *arg != "--output-format=json")
		.collect();
	assert_eq!(plan(&os(&html)).unwrap_err(), "writes HTML");
	let refused = [
		&["--test"][..],
		&["--emit=dep-info"],
		&["--emit", "dep-info"],
		&["--merge=none"],
		&["--parts-out-dir", "/w/parts"],
		&["--scrape-examples-output-path", "/w/ex"],
		&["--test-builder", "/bin/rustc"],
		&["--persist-doctests", "/w/d"],
		&["--html-in-header", "head.html"],
		&["--show-coverage"],
		&["-"],
	];
	for extra in refused {
		let mut args = CARGO.to_vec();
		args.extend(extra);
		assert!(plan(&os(&args)).is_err(), "{extra:?}");
	}
	assert!(plan(&os(&["-vV"])).is_err());
	let mut nameless = CARGO.to_vec();
	nameless.retain(|arg| !["--crate-name", "app"].contains(arg));
	assert!(plan(&os(&nameless)).is_err());
}
