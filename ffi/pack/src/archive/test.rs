use std::io::Read;

use super::*;

/// A package named `moq-1`, its files' times and modes as `touch` has them, which no archive keeps.
fn package(dir: &Path, touch: u64) -> PathBuf {
	let root = dir.join(format!("{touch}/moq-1"));
	// A name sorting before `lib/`'s files by its bytes, and after them by its path.
	for (path, data) in [
		("lib-static/libmoq.a", "!<arch>\n"),
		("lib/libmoq.so.1", "ELF"),
		("lib/libmoq.so.xz", "XZ"),
		("LICENSE", "MIT\n"),
	] {
		let path = root.join(path);
		fs::create_dir_all(path.parent().unwrap()).unwrap();
		fs::write(&path, data).unwrap();
		let time = std::time::UNIX_EPOCH + std::time::Duration::from_secs(touch);
		(fs::File::options().write(true).open(&path).unwrap())
			.set_modified(time)
			.unwrap();
		#[cfg(unix)]
		{
			use std::os::unix::fs::PermissionsExt;
			let mode = if touch.is_multiple_of(2) { 0o700 } else { 0o600 };
			fs::set_permissions(&path, fs::Permissions::from_mode(mode)).unwrap();
		}
	}
	root
}

const STAMP: i64 = 1_700_000_000;
const EXECUTABLE: [&str; 1] = ["lib/libmoq.so.1"];

#[test]
fn a_zip_holds_what_python_wrote() {
	let dir = tempfile::tempdir().unwrap();
	let path = dir.path().join("out.zip");
	pack(&package(dir.path(), 1), &path, STAMP, &EXECUTABLE).unwrap();
	let mut zip = zip::ZipArchive::new(fs::File::open(path).unwrap()).unwrap();
	let mut entries = Vec::new();
	for index in 0..zip.len() {
		let mut entry = zip.by_index(index).unwrap();
		let mut data = String::new();
		entry.read_to_string(&mut data).unwrap();
		let time = entry.last_modified().unwrap();
		assert_eq!((time.hour(), time.minute(), time.second()), (22, 13, 20));
		let stored = entry.compression() == zip::CompressionMethod::Stored;
		entries.push((entry.name().to_owned(), entry.unix_mode().unwrap(), stored, data));
	}
	let entry = |name: &str, mode, stored, data: &str| (format!("moq-1/{name}"), mode, stored, data.to_owned());
	assert_eq!(
		entries,
		[
			entry("", 0o40755, true, ""),
			entry("LICENSE", 0o100644, false, "MIT\n"),
			entry("lib/", 0o40755, true, ""),
			entry("lib-static/", 0o40755, true, ""),
			entry("lib-static/libmoq.a", 0o100644, false, "!<arch>\n"),
			entry("lib/libmoq.so.1", 0o100755, false, "ELF"),
			entry("lib/libmoq.so.xz", 0o100644, true, "XZ"),
		]
	);
}

#[test]
fn a_tarball_is_owned_by_no_one() {
	let dir = tempfile::tempdir().unwrap();
	let root = package(dir.path(), 1);
	#[cfg(unix)]
	std::os::unix::fs::symlink("libmoq.so.1", root.join("lib/libmoq.so")).unwrap();
	let path = dir.path().join("out.tar.gz");
	pack(&root, &path, STAMP, &EXECUTABLE).unwrap();
	let mut tar = tar::Archive::new(flate2::read::GzDecoder::new(fs::File::open(path).unwrap()));
	let mut members = Vec::new();
	for entry in tar.entries().unwrap() {
		let entry = entry.unwrap();
		let header = entry.header();
		assert_eq!((header.uid().unwrap(), header.gid().unwrap()), (0, 0));
		assert_eq!(
			(header.username().unwrap(), header.groupname().unwrap()),
			(Some(""), Some(""))
		);
		assert_eq!(header.mtime().unwrap(), STAMP as u64);
		let link = entry.link_name().unwrap().map(|link| link.to_str().unwrap().to_owned());
		let name = String::from_utf8(entry.path_bytes().into_owned()).unwrap();
		members.push((name, header.mode().unwrap(), link));
	}
	let member = |name: &str, mode, link: Option<&str>| (format!("moq-1/{name}"), mode, link.map(String::from));
	let expected = [
		member("", 0o755, None),
		member("LICENSE", 0o644, None),
		member("lib/", 0o755, None),
		member("lib-static/", 0o755, None),
		member("lib-static/libmoq.a", 0o644, None),
		#[cfg(unix)]
		member("lib/libmoq.so", 0o777, Some("libmoq.so.1")),
		member("lib/libmoq.so.1", 0o755, None),
		member("lib/libmoq.so.xz", 0o644, None),
	];
	assert_eq!(members, expected);
}

#[test]
fn an_archive_is_the_same_bytes_whenever_and_wherever_packed() {
	let dir = tempfile::tempdir().unwrap();
	let roots = [package(dir.path(), 1), package(dir.path(), 2_000_000_000)];
	for extension in ["zip", "tar.gz"] {
		let [one, two] = [0, 1].map(|build| {
			let path = dir.path().join(format!("{build}.{extension}"));
			pack(&roots[build], &path, STAMP, &EXECUTABLE).unwrap();
			fs::read(path).unwrap()
		});
		assert_eq!(one, two, "{extension}");
	}
}

#[test]
fn refuses_what_an_archive_cannot_say() {
	let dir = tempfile::tempdir().unwrap();
	let root = package(dir.path(), 1);
	let zip = dir.path().join("out.zip");
	assert!(pack(&root, &zip, STAMP, &["lib/libmoq.so.2"]).is_err());
	assert!(pack(&root, &zip, 86_400, &[]).is_err());
	#[cfg(unix)]
	{
		std::os::unix::fs::symlink("libmoq.so.1", root.join("lib/libmoq.so")).unwrap();
		assert!(pack(&root, &zip, STAMP, &[]).is_err());
		assert!(pack(&root, &dir.path().join("out.tar.gz"), STAMP, &["lib/libmoq.so"]).is_err());
	}
}
