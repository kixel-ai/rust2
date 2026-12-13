use super::*;

fn commit(repo: &Repo, value: &str) -> String {
	fs::write(repo.root().join("file"), value).unwrap();
	run(git(repo, repo.root()).unwrap().args(["add", "file"])).unwrap();
	run(git(repo, repo.root()).unwrap().args([
		"-c",
		"user.name=test",
		"-c",
		"user.email=test@example.org",
		"-c",
		"commit.gpgsign=false",
		"commit",
		"-qm",
		value,
	]))
	.unwrap();
	String::from_utf8(output(git(repo, repo.root()).unwrap().args(["rev-parse", "HEAD"])).unwrap())
		.unwrap()
		.trim()
		.to_owned()
}

#[test]
fn independent_pins_share_objects_and_track_unstaged_sources_without_staging_them() {
	let dir = tempfile::tempdir().unwrap();
	let repo = Repo::new(dir.path().to_owned());
	run(git(&repo, dir.path()).unwrap().args(["init", "-q"])).unwrap();
	let a = commit(&repo, "a");
	let b = commit(&repo, "b");
	let origin = dir.path().to_str().unwrap();
	let ffi = checkout(&repo, "ffi", &a, origin).unwrap();
	let ts = checkout(&repo, "ts", &b, origin).unwrap();
	assert_eq!(fs::read_to_string(ffi.join("file")).unwrap(), "a");
	assert_eq!(fs::read_to_string(ts.join("file")).unwrap(), "b");
	// Moving one pin needs neither the network nor a new worktree.
	assert_eq!(checkout(&repo, "ts", &a, "absent").unwrap(), ts);
	assert_eq!(fs::read_to_string(ts.join("file")).unwrap(), "a");
	fs::create_dir(dir.path().join("src")).unwrap();
	let lib = dir.path().join("src/lib.rs");
	fs::write(&lib, "pub use moq_net::*;").unwrap();
	let stamp = || source(&repo, &ffi, dir.path()).unwrap().unwrap();
	let staged = || output(git(&repo, &ffi).unwrap().arg("write-tree")).unwrap();
	fs::write(ffi.join("file"), "staged").unwrap();
	run(git(&repo, &ffi).unwrap().args(["add", "file"])).unwrap();
	let index = staged();
	let before = stamp();
	fs::write(ffi.join("file"), "unstaged").unwrap();
	let edited = stamp();
	assert_ne!(before, edited);
	fs::write(ffi.join("new"), "untracked").unwrap();
	let added = stamp();
	assert_ne!(edited, added);
	fs::write(lib, "pub use hang::*;").unwrap();
	assert_ne!(added, stamp());
	assert_eq!(staged(), index);
	assert_eq!(fs::read_to_string(ts.join("file")).unwrap(), "a");
}
