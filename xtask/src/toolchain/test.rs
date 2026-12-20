use std::ffi::OsString;
use std::path::{Path, PathBuf};

use super::*;

#[test]
fn channel_reads_the_dated_nightly() {
	let text = "[toolchain]\n# a comment\nchannel = \"nightly-2026-11-12\"\ncomponents = [\"clippy\"]\n";
	assert_eq!(channel(text).as_deref(), Some("nightly-2026-11-12"));
}

#[test]
fn channel_refuses_anything_but_a_dated_nightly() {
	for text in [
		"[toolchain]\nchannel = \"1.100.1\"\n",
		"[toolchain]\nchannel = \"nightly\"\n",
		"[toolchain]\nchannel = \"nightly-2026-1-12\"\n",
		"[toolchain]\n",
	] {
		assert_eq!(channel(text), None, "{text}");
	}
}

#[test]
fn nightly_path_keeps_the_shim_ahead_of_the_toolchain() {
	let rest = std::env::join_paths([Path::new("/usr/bin"), Path::new("/bin")]).unwrap();
	let joined = nightly_path(
		Some(OsString::from("/shim").as_os_str()),
		Path::new("/nightly/bin"),
		Some(&rest),
	)
	.unwrap();
	let dirs = std::env::split_paths(&joined).collect::<Vec<_>>();
	assert_eq!(dirs, ["/shim", "/nightly/bin", "/usr/bin", "/bin"].map(PathBuf::from));

	let joined = nightly_path(None, Path::new("/nightly/bin"), Some(&rest)).unwrap();
	let dirs = std::env::split_paths(&joined).collect::<Vec<_>>();
	assert_eq!(dirs, ["/nightly/bin", "/usr/bin", "/bin"].map(PathBuf::from));
}

#[test]
fn commands_drop_the_callers_cargo_context() {
	let repo = Repo::new(PathBuf::from("/checkout"));
	let command = repo.command(Toolchain::Stable, "cargo").unwrap();
	assert_eq!(command.get_current_dir(), Some(Path::new("/checkout")));
	let removed = command
		.get_envs()
		.filter(|(_, value)| value.is_none())
		.map(|(name, _)| name.to_owned())
		.collect::<Vec<_>>();
	for name in INHERITED {
		assert!(removed.iter().any(|removed| removed == name), "{name} survives");
	}
}

#[test]
fn find_takes_the_first_match_on_path() {
	let dir = std::env::temp_dir().join(format!("xtask-find-{}", std::process::id()));
	let (first, second) = (dir.join("a"), dir.join("b"));
	for dir in [&first, &second] {
		std::fs::create_dir_all(dir).unwrap();
		std::fs::write(dir.join(exe("tool")), "").unwrap();
	}
	let path = std::env::join_paths([&first, &second]).unwrap();
	let found = find("tool", Some(&path));
	let missing = find("absent", Some(&path));
	std::fs::remove_dir_all(&dir).unwrap();
	assert_eq!(found.unwrap(), first.join(exe("tool")));
	assert!(missing.is_err());
}
