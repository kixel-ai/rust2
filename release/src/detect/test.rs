use super::*;

#[test]
fn code_paths() {
	for path in [
		"src/lib.rs",
		"build.rs",
		"src/bin/x.rs",
		"assets/table.bin",
		"Cargo.toml",
	] {
		assert!(code(path), "{path}");
	}
	for path in [
		"README.md",
		"CHANGELOG.md",
		"MIGRATE.md",
		"docs/guide.md",
		"tests/a.rs",
		"benches/b.rs",
		"examples/e.rs",
		"Cargo.lock",
		"README",
	] {
		assert!(!code(path), "{path}");
	}
}

#[test]
fn breaking_markers() {
	assert!(breaking("feat!: drop the old API (#12)", ""));
	assert!(breaking("fix(moq-lite)!: rename Track", ""));
	assert!(breaking(
		"chore: tidy",
		"Some text.\n\nBREAKING CHANGE: Track is now Stream"
	));
	assert!(!breaking("feat: add a thing!", ""));
	assert!(!breaking("fix(scope: oops)!: x", ""));
	assert!(!breaking("Revert \"feat!: x\"", ""));
	assert!(!breaking(
		"docs: mention BREAKING CHANGE: in prose",
		"see BREAKING CHANGE: below"
	));
}

#[test]
fn cfg_spellings_match() {
	assert_eq!(cfg(r#"cfg(target_os = "macos")"#), cfg(r#"cfg(target_os="macos")"#));
	assert_eq!(
		cfg(r#"cfg(all(unix, not(target_os = "a b")))"#),
		r#"cfg(all(unix,not(target_os="a b")))"#
	);
}

#[test]
fn pr_numbers() {
	assert_eq!(
		pr("fix(relay): keep test relays off process signals (#6986)"),
		Some(6986)
	);
	assert_eq!(pr("fix: no number"), None);
	assert_eq!(pr("fix: (#x)"), None);
}

#[test]
fn workspace_fields_read_as_cargo_does() {
	let fields = |root: &str| workspace_fields(root).unwrap();
	let dep = |root: &str| fields(root)[&Field::Dep("axum".into())].clone();
	// Omitted and explicit `default-features = true` are one value, as are `_` and `-`
	// keys, and equivalent requirements.
	assert_eq!(
		dep("[workspace.dependencies]\naxum = \"0.8\"\n"),
		dep("[workspace.dependencies]\naxum = { version = \"^0.8\", default-features = true }\n")
	);
	assert_eq!(
		dep("[workspace.dependencies]\naxum = { version = \"0.8\", default_features = false }\n"),
		dep("[workspace.dependencies]\naxum = { version = \"0.8\", default-features = false }\n")
	);
	assert_ne!(
		dep("[workspace.dependencies]\naxum = \"0.8\"\n"),
		dep("[workspace.dependencies]\naxum = { version = \"0.8\", default-features = false }\n")
	);
	assert_eq!(
		fields("[workspace.package]\nrust_version = \"1.85\"\n")
			.keys()
			.collect::<Vec<_>>(),
		[&Field::Package("rust-version".into())]
	);
}

#[test]
fn requirements_compare_as_ranges() {
	let r = |req: &str| range(&VersionReq::parse(req).unwrap());
	assert_eq!(r("0.1"), r("^0.1.0"));
	assert_eq!(r("0.1"), r("~0.1"));
	assert_eq!(r("0.1"), r(">=0.1.0, <0.2.0"));
	assert_eq!(r("0.1"), r("0.1.*"));
	assert_eq!(r("=1.2"), r("~1.2.0"));
	assert_eq!(r("1"), r(">=1.0.0, <2"));
	assert_eq!(r("0.0.3"), r("=0.0.3"));
	assert_eq!(r("<=1.2"), r("<1.3.0"));
	assert_eq!(r(">1.2"), r(">=1.3.0"));
	assert_ne!(r("0.1"), r("0.1.1"));
	assert_ne!(r("0.0"), r("0.0.0"));
	assert_ne!(r("1.0.0-rc.1"), r("1.0.0"));
	assert_eq!(r("<2"), r(">=0.0.0, <2"));
	assert_eq!(r("<=1.2.3"), r("<1.2.4"));
	assert_eq!(r(">=1.0.0-rc.1, <2"), r("<2, >=1.0.0-rc.1"));
	assert_ne!(r(">=1.0.0-rc.1, <2"), r(">=1.0.0, <2"));
	assert_ne!(r("^1.2.3, <2.0.0-rc.2"), r(">=1.2.3, <2.0.0-rc.2"));
	assert_eq!(r("<=18446744073709551615"), r("*"));
	assert_eq!(r(">18446744073709551615"), ">18446744073709551615");
}

#[test]
fn data_includes_skip_doc_attributes() {
	let source = r###"
#![doc = include_str!("../README.md")]
#![cfg_attr(docsrs, doc = include_str!("../docs/a.md"))]
#[doc=include_str!("b.md")]
const A: &str = include_str!("table.md");
const B: &[u8] = include_bytes!(r#"raw "x".md"#);
const C: &str = include_str! { "esc\"aped.md" };
const D: &[u8] = include_bytes!(concat!(env!("CARGO_MANIFEST_DIR"), "/data/list.md"));
const E: &str = include_str!(some_macro!());
fn undocumented() -> &'static str { include_str!("doc.md") }
#[doc = concat!("Usage; see [below]\n", include_str!("g3.md"))]
// include_str!("comment.md")
const G: &str = "include_str!(\"string.md\")";
const H: char = ']';
/* nested /* é */ include_str!("block.md") */
#[doc = concat!("# Guide\n", include_str!("guide.md"))]
#[cfg_attr(docsrs, doc = concat!(include_str!("g2.md")))]
const F: [&str; 1] = [include_str!("list.md")];
#[command(long_about = { let doc = include_str!("a.md"); if cfg!(x) { include_str!("help.md") } else { doc } })]
#[cfg_attr(feature = "x", doc = include_str!("g4.md"), command(about = include_str!("about.md")))]
"###;
	assert_eq!(
		data_includes(source),
		[
			(false, "table.md".to_string()),
			(false, "raw \"x\".md".to_string()),
			(false, "esc\"aped.md".to_string()),
			(true, "/data/list.md".to_string()),
			(false, "doc.md".to_string()),
			(false, "list.md".to_string()),
			(false, "a.md".to_string()),
			(false, "help.md".to_string()),
			(false, "about.md".to_string()),
		]
	);
	assert_eq!(normalize("src/a", "../b/./c.md").as_deref(), Some("src/b/c.md"));
	assert_eq!(normalize("src", "../../c.md"), None);
}

#[test]
fn log_records_keep_paths_whole() {
	// An empty commit, then one whose paths hold the bytes a header could.
	let log = b"\0aaa\0empty\0\0\0bbb\0s\0body\n\0\nx\x1ey\0\x1f\0";
	assert_eq!(
		log_records(log).unwrap(),
		[
			LogRecord {
				sha: b"aaa",
				subject: b"empty",
				body: b"",
				paths: vec![],
			},
			LogRecord {
				sha: b"bbb",
				subject: b"s",
				body: b"body\n",
				paths: vec![b"x\x1ey", b"\x1f"],
			},
		]
	);
}

#[test]
fn inherited_fields() {
	let manifest = "[package]\nname = \"a\"\nedition.workspace = true\n[dependencies]\naxum = { workspace = true }\nlocal = \"1\"\n[target.'cfg(unix)'.build-dependencies]\ncc.workspace = true\n";
	assert_eq!(
		inherited(manifest).unwrap(),
		Inherits {
			package: BTreeSet::from(["edition".into()]),
			deps: BTreeSet::from(["axum".into(), "cc".into()]),
		}
	);
}

#[test]
fn pathspecs_match_whole_components() {
	assert_eq!(specs(""), ["."]);
	assert_eq!(
		specs("crates/alpha"),
		["crates/alpha", ".gitignore", "crates/.gitignore"]
	);
	assert!(matches(".", "anything/at/all"));
	assert!(matches("alpha", "alpha"));
	assert!(matches("alpha", "alpha/src/lib.rs"));
	assert!(!matches("alpha", "alpha-x/src/lib.rs"));
	assert!(!matches("alpha", "alphabet"));
	assert!(matches("crates/.gitignore", "crates/.gitignore"));
	assert!(!matches("crates/.gitignore", "crates/alpha/.gitignore"));
}

#[test]
fn cat_file_answers_every_lookup_from_one_git() {
	let dir = tempfile::tempdir().unwrap();
	let root = dir.path();
	let git = |args: &[&str]| {
		let status = Command::new("git")
			.arg("-C")
			.arg(root)
			.args([
				"-c",
				"user.name=t",
				"-c",
				"user.email=t@t",
				"-c",
				"commit.gpgsign=false",
			])
			.args(args)
			.env("GIT_CONFIG_GLOBAL", "/dev/null")
			.env("GIT_CONFIG_NOSYSTEM", "1")
			.status()
			.unwrap();
		assert!(status.success(), "git {args:?}");
	};
	git(&["init", "-q"]);
	std::fs::write(root.join("small"), "hi\n").unwrap();
	std::fs::create_dir(root.join("dir")).unwrap();
	std::fs::write(root.join("dir/f"), "").unwrap();
	git(&["add", "-A"]);
	// A submodule's commit, which this repository never holds.
	let absent = "1111111111111111111111111111111111111111";
	git(&["update-index", "--add", "--cacheinfo", &format!("160000,{absent},sub")]);
	git(&["commit", "-q", "-m", "init"]);
	let repo = Repo { root, workspace: root };

	// More lookups than a pipe holds either way, so writing them must not wait on reading.
	let objects: Vec<String> = ["HEAD:small", "HEAD:gone", "HEAD^:small", "HEAD:dir"]
		.iter()
		.cycle()
		.take(40_000)
		.map(|o| o.to_string())
		.collect();
	let found = repo.cat_file(&objects, true).unwrap();
	assert_eq!(found.len(), objects.len());
	for (object, found) in objects.iter().zip(&found) {
		let found = found.as_ref().map(|o| (o.kind.as_str(), o.data.as_slice()));
		match object.as_str() {
			"HEAD:small" => assert_eq!(found, Some(("blob", b"hi\n".as_slice()))),
			"HEAD:dir" => assert_eq!(found.map(|(kind, _)| kind), Some("tree")),
			// A missing path, and a root commit's parent.
			_ => assert_eq!(found, None, "{object}"),
		}
	}

	assert_eq!(repo.show("HEAD", "small").unwrap().as_deref(), Some("hi\n"));
	assert_eq!(repo.show("HEAD^", "small").unwrap(), None);
	assert!(repo.show("HEAD", "dir").is_err());
	assert!(repo.exists("HEAD", "dir").unwrap());
	assert!(!repo.exists("HEAD", "gone").unwrap());
	// A path naming a submodule's commit holds no object here.
	assert!(!repo.exists("HEAD", "sub").unwrap());
	assert_eq!(repo.show("HEAD", "sub").unwrap(), None);
}
