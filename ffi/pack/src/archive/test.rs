use super::*;

#[test]
fn archives_are_reproducible_for_zip_and_tar() {
	let temp = tempfile::tempdir().unwrap();
	let root = temp.path().join("package");
	std::fs::create_dir_all(root.join("nested")).unwrap();
	std::fs::write(root.join("nested/data.txt"), b"data").unwrap();
	std::fs::write(root.join("run"), b"run").unwrap();
	for extension in ["zip", "tar.gz"] {
		let first = temp.path().join(format!("first.{extension}"));
		let second = temp.path().join(format!("second.{extension}"));
		pack(&root, &first, 1_700_000_000, &[PathBuf::from("run")]).unwrap();
		pack(&root, &second, 1_700_000_000, &[PathBuf::from("run")]).unwrap();
		assert_eq!(std::fs::read(first).unwrap(), std::fs::read(second).unwrap());
	}
}

#[cfg(unix)]
#[test]
fn zip_rejects_symlinks() {
	let temp = tempfile::tempdir().unwrap();
	let root = temp.path().join("package");
	std::fs::create_dir(&root).unwrap();
	std::os::unix::fs::symlink("missing", root.join("link")).unwrap();
	assert!(pack(&root, &temp.path().join("out.zip"), 1_700_000_000, &[]).is_err());
}

#[cfg(unix)]
#[test]
fn tar_preserves_symlinks() {
	let temp = tempfile::tempdir().unwrap();
	let root = temp.path().join("package");
	std::fs::create_dir(&root).unwrap();
	std::fs::write(root.join("target"), b"target").unwrap();
	std::os::unix::fs::symlink("target", root.join("link")).unwrap();
	let output = temp.path().join("out.tar.gz");
	pack(&root, &output, 1_700_000_000, &[]).unwrap();
	let file = std::fs::File::open(output).unwrap();
	let decoder = flate2::read::GzDecoder::new(file);
	let mut archive = tar::Archive::new(decoder);
	let link = archive
		.entries()
		.unwrap()
		.map(|entry| entry.unwrap())
		.find(|entry| entry.path().unwrap().to_string_lossy().ends_with("/link"))
		.unwrap();
	assert!(link.header().entry_type().is_symlink());
}
