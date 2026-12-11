use std::{path::Path, process::Command};

#[test]
#[ignore = "run by local_endpoints_ignore_the_shell_tmpdir in a child process"]
fn print_local_endpoint() {
	println!("endpoint={}", crate::Endpoint::local().unwrap().path().display());
}

/// `nix develop` points `$TMPDIR` at a fresh directory for each shell, and a daemon outside the shell
/// must still be found.
#[test]
fn local_endpoints_ignore_the_shell_tmpdir() {
	let resolve = |tmpdir: &Path| {
		let output = Command::new(std::env::current_exe().unwrap())
			.args([
				"--exact",
				"ipc::unix::test::print_local_endpoint",
				"--ignored",
				"--nocapture",
			])
			.env_remove("XDG_RUNTIME_DIR")
			.env("TMPDIR", tmpdir)
			.output()
			.unwrap();
		assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
		String::from_utf8(output.stdout)
			.unwrap()
			.lines()
			.find_map(|line| line.strip_prefix("endpoint=").map(str::to_owned))
			.expect("child printed its endpoint")
	};
	let (first, second) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
	let endpoint = resolve(first.path());
	assert_eq!(endpoint, resolve(second.path()));
	assert!(!Path::new(&endpoint).starts_with(first.path()));
}
