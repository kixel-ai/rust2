use super::*;

#[test]
fn lists_a_tree_it_can_restore_whole() {
	let dir = tempfile::tempdir().unwrap();
	fs::create_dir_all(dir.path().join("include/sub")).unwrap();
	fs::write(dir.path().join("lib.a"), "a").unwrap();
	fs::write(dir.path().join("include/sub/x.h"), "x").unwrap();
	assert_eq!(files(dir.path()).unwrap(), ["include/sub/x.h", "lib.a"]);

	// The cache restores neither an empty directory nor a link.
	fs::create_dir(dir.path().join("empty")).unwrap();
	assert!(files(dir.path()).unwrap_err().contains("empty directory"));
	fs::remove_dir(dir.path().join("empty")).unwrap();
	#[cfg(unix)]
	{
		std::os::unix::fs::symlink("lib.a", dir.path().join("link.a")).unwrap();
		assert!(files(dir.path()).unwrap_err().contains("not a regular file"));
	}
}

#[test]
fn tree_digest_follows_names_and_contents() {
	let dir = tempfile::tempdir().unwrap();
	let state = State::at(dir.path().join("state")).unwrap();
	fs::write(dir.path().join("a"), "1").unwrap();
	let one = tree(&state, dir.path(), None, None).unwrap();
	fs::write(dir.path().join("b"), "").unwrap();
	let two = tree(&state, dir.path(), None, None).unwrap();
	assert_ne!(one, two);
	fs::rename(dir.path().join("b"), dir.path().join("c")).unwrap();
	assert_ne!(tree(&state, dir.path(), None, None).unwrap(), two);
	assert!(tree(&state, &dir.path().join("a"), None, None).is_err());
}

#[cfg(unix)]
#[test]
fn tree_digest_follows_linked_directories() {
	let dir = tempfile::tempdir().unwrap();
	let state = State::at(dir.path().join("state")).unwrap();
	let tree_dir = dir.path().join("schema");
	let shared = dir.path().join("shared");
	fs::create_dir_all(&tree_dir).unwrap();
	fs::create_dir_all(&shared).unwrap();
	fs::write(shared.join("a"), "1").unwrap();
	std::os::unix::fs::symlink(&shared, tree_dir.join("shared")).unwrap();
	let before = tree(&state, &tree_dir, None, None).unwrap();
	// Cargo reruns a script watching `schema` when a file below the link changes, so the digest moves.
	fs::write(shared.join("a"), "2").unwrap();
	assert_ne!(tree(&state, &tree_dir, None, None).unwrap(), before);
	// A link back into the tree has no end to list.
	std::os::unix::fs::symlink(&tree_dir, shared.join("up")).unwrap();
	assert!(tree(&state, &tree_dir, None, None).is_err());
}
