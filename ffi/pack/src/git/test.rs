use crate::scratch::Scratch;

#[test]
fn a_missing_ref_names_no_commit() {
	let scratch = Scratch::new();
	scratch.write("a", "a");
	scratch.commit("a");
	scratch.repo.commit("HEAD").unwrap();
	let error = scratch.repo.commit("release").unwrap_err();
	assert_eq!(error.to_string(), "release names no commit");
}

#[test]
fn show_reads_the_ref_not_the_checkout() {
	let scratch = Scratch::new();
	scratch.write("dir/a", "committed");
	scratch.commit("a");
	scratch.write("dir/a", "changed");
	scratch.write("dir/b", "added");
	assert_eq!(
		scratch.repo.show("HEAD", "dir/a").unwrap().as_deref(),
		Some(&b"committed"[..])
	);
	assert_eq!(scratch.repo.show("HEAD", "dir/b").unwrap(), None);
	let files = scratch.repo.files("HEAD", "dir").unwrap();
	assert_eq!(files.keys().collect::<Vec<_>>(), ["a"]);
}

#[test]
fn a_crate_is_located_by_its_name_across_a_move() {
	let scratch = Scratch::new();
	scratch.write("old/probe/Cargo.toml", "[package]\nname = \"probe\"\n");
	// A manifest whose name line matches but whose package is another's.
	scratch.write(
		"other/Cargo.toml",
		"[workspace]\n[workspace.package]\nname = \"probe\"\n",
	);
	scratch.commit("crate");
	let repo = &scratch.repo;
	assert_eq!(
		repo.locate("HEAD", "old/probe", "probe").unwrap().as_deref(),
		Some("old/probe")
	);
	assert_eq!(
		repo.locate("HEAD", "new/probe", "probe").unwrap().as_deref(),
		Some("old/probe")
	);
	assert_eq!(repo.locate("HEAD", "new/probe", "absent").unwrap(), None);
	// Two crates of one name are ambiguous.
	scratch.write("copy/Cargo.toml", "[package]\r\nname = \"probe\"\r\n");
	scratch.commit("copy");
	let error = repo.locate("HEAD", "new/probe", "probe").unwrap_err();
	assert_eq!(
		error.to_string(),
		"HEAD holds probe at copy/Cargo.toml, old/probe/Cargo.toml"
	);
}
