use super::*;

fn roots() -> Roots {
	Roots::new([
		("ws", Some(Path::new("/home/u/wt"))),
		("target", Some(Path::new("/home/u/wt/target"))),
		("home", Some(Path::new("/home/u/.cargo/"))),
		("none", None),
	])
}

#[test]
fn longest_root_wins_and_round_trips() {
	let roots = roots();
	let text = b"/home/u/wt/target/debug/deps/libx.rlib: /home/u/wt/src/lib.rs /home/u/.cargo/registry/a.rs";
	let normalized = roots.normalize(text).unwrap();
	assert_eq!(
		normalized,
		b"\x01target\x01/debug/deps/libx.rlib: \x01ws\x01/src/lib.rs \x01home\x01/registry/a.rs"
	);
	assert_eq!(roots.expand(&normalized), text);

	let other = Roots::new([
		("ws", Some(Path::new("/b"))),
		("target", Some(Path::new("/b/target"))),
		("home", Some(Path::new("/home/u/.cargo"))),
	]);
	assert_eq!(
		other.expand(&normalized),
		b"/b/target/debug/deps/libx.rlib: /b/src/lib.rs /home/u/.cargo/registry/a.rs"
	);
}

#[test]
fn matches_only_whole_components() {
	let roots = roots();
	for text in ["/home/u/wt2/src", "/home/u/wt.bak", "/x/home/u/wt/src", "a/home/u/wt"] {
		assert_eq!(roots.normalize(text.as_bytes()).unwrap(), text.as_bytes(), "{text}");
	}
	assert_eq!(roots.normalize(b"\"/home/u/wt\"").unwrap(), b"\"\x01ws\x01\"");
	assert_eq!(roots.normalize(b"-L/home/u/wt/x").unwrap(), b"-L/home/u/wt/x");
	assert_eq!(
		roots.normalize(b"dependency=/home/u/wt/x").unwrap(),
		b"dependency=\x01ws\x01/x"
	);
}

#[test]
fn json_escaped_spelling() {
	let roots = Roots::new([("ws", Some(Path::new(r"C:\w")))]);
	let text = br#"{"file":"C:\\w\\src\\lib.rs"} C:\w\src"#;
	let normalized = roots.normalize(text).unwrap();
	assert_eq!(
		normalized,
		b"{\"file\":\"\x01ws/json\x01\\\\src\\\\lib.rs\"} \x01ws\x01\\src"
	);
	assert_eq!(roots.expand(&normalized), text);
}

#[test]
fn refuses_text_with_a_token() {
	assert!(roots().normalize(b"a\x01ws\x01").is_err());
	assert!(!roots().resolves(b"\x01gone\x01/x"));
}

#[test]
fn dep_info_escaped_spelling() {
	let roots = Roots::new([("ws", Some(Path::new("/home/u/My Projects/wt")))]);
	let text = br"/home/u/My\ Projects/wt/target/x.d: /home/u/My\ Projects/wt/src/lib.rs";
	let normalized = roots.normalize(text).unwrap();
	assert_eq!(normalized, b"\x01ws/dep\x01/target/x.d: \x01ws/dep\x01/src/lib.rs");
	assert_eq!(roots.expand(&normalized), text);
	let other = Roots::new([("ws", Some(Path::new("/b")))]);
	assert_eq!(other.expand(&normalized), b"/b/target/x.d: /b/src/lib.rs");
}

#[cfg(unix)]
#[test]
fn canonical_spelling_normalizes_to_the_same_token() {
	let dir = tempfile::tempdir().unwrap();
	let real = dir.path().canonicalize().unwrap().join("real");
	std::fs::create_dir(&real).unwrap();
	let link = dir.path().join("link");
	std::os::unix::fs::symlink(&real, &link).unwrap();
	let roots = Roots::new([("ws", Some(link.as_path()))]);
	let traced = format!("{}/src/lib.rs", real.display());
	let normalized = roots.normalize(traced.as_bytes()).unwrap();
	assert_eq!(normalized, b"\x01ws\x01/src/lib.rs");
	assert_eq!(
		roots.expand(&normalized),
		format!("{}/src/lib.rs", link.display()).as_bytes()
	);
}
