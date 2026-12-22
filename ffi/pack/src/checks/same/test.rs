use super::*;

fn member(name: &str, size: &str, data: &str) -> Vec<u8> {
	format!(
		"!<arch>\n{name:<16}{:<12}{:<6}{:<6}{:<8}{size:<10}`\n{data}",
		0, 0, 0, 100644
	)
	.into_bytes()
}

#[test]
fn refuses_a_malformed_archive() {
	for (data, error) in [
		(b"no archive".to_vec(), "the archive is no archive"),
		(member("a.o/", "nine", "data"), "the archive's member a.o/ has no size"),
		(member("a.o/", "9", "data"), "the archive's member a.o/ is truncated"),
		(member("#1/9", "4", "data"), "an archive name is truncated"),
		(
			member("/7", "4", "data"),
			"the archive has an unterminated archive name at 7",
		),
	] {
		assert_eq!(objects(&data).err().unwrap().to_string(), error);
	}
}

#[test]
fn an_unreadable_package_still_names_what_differs() {
	let dir = tempfile::tempdir().unwrap();
	let roots = ["one", "two"].map(|build| {
		let root = dir.path().join(build);
		for path in ["go/libmoq.a", "wheels/moq.whl", "moq.tgz", "moq.cdx.json"] {
			std::fs::create_dir_all(root.join(path).parent().unwrap()).unwrap();
			std::fs::write(root.join(path), build).unwrap();
		}
		root
	});
	let error = check(&roots[0], &roots[1]).unwrap_err().to_string();
	let named: Vec<_> = error.lines().filter(|line| !line.starts_with(' ')).collect();
	assert_eq!(
		named,
		[
			"a rebuild made other bytes:",
			"go/libmoq.a",
			"moq.cdx.json",
			"moq.tgz",
			"wheels/moq.whl"
		],
		"{error}"
	);
	assert!(error.contains("go/libmoq.a\n  the archive is no archive\n"), "{error}");
}
