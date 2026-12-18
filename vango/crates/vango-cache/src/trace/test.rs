use std::{
	fs,
	io::Write,
	path::Path,
	process::{Command, Stdio},
};

use super::{Input, Trace};

/// Linux hosts this crate builds on support seccomp user notification, so a probe that fails is a broken
/// host or tracer, never a reason to skip.
#[test]
fn probe_succeeds() {
	Trace::probe().expect("seccomp user notification is unavailable on this host");
}

fn shell(dir: &Path, script: &str) -> Command {
	let mut command = Command::new("sh");
	command.arg("-c").arg(script).current_dir(dir);
	command
}

// Observe exit without collecting the status, so a process-wide wait is guaranteed to steal it.
fn exited(child: &std::process::Child, code: i32) {
	use rustix::process::{Pid, WaitId, WaitIdOptions, waitid};

	let status = waitid(
		WaitId::Pid(Pid::from_child(child)),
		WaitIdOptions::EXITED | WaitIdOptions::NOWAIT,
	)
	.unwrap()
	.unwrap();
	assert_eq!(status.exit_status(), Some(code));
}

#[test]
fn finish_preserves_an_unrelated_child() {
	let dir = tempfile::tempdir().unwrap();
	let mut other = shell(dir.path(), "exit 37").spawn().unwrap();
	let (child, trace) = Trace::spawn(shell(dir.path(), "exit 11")).unwrap();
	assert_eq!(child.wait().unwrap().0.code(), Some(11));
	exited(&other, 37);
	trace.finish().unwrap();
	assert_eq!(other.wait().unwrap().code(), Some(37));
}

#[test]
fn overlapping_traces_collect_their_own_orphans() {
	let start = |code| {
		let dir = tempfile::tempdir().unwrap();
		let mut command = shell(
			dir.path(),
			&format!("exec 3<&0; (read line <&3; echo done >late) & echo $! >pid; exit {code}"),
		);
		command.stdin(Stdio::piped());
		let (mut child, trace) = Trace::spawn(command).unwrap();
		let input = child.stdin.take().unwrap();
		assert_eq!(child.wait().unwrap().0.code(), Some(code));
		let pid = fs::read_to_string(dir.path().join("pid")).unwrap();
		let orphan = format!("/proc/{}", pid.trim());
		assert!(Path::new(&orphan).try_exists().unwrap());
		(input, trace, dir, orphan)
	};
	let (mut a, one, left, pid_a) = start(13);
	let (mut b, two, right, pid_b) = start(17);
	a.write_all(b"go\n").unwrap();
	b.write_all(b"go\n").unwrap();
	one.finish().unwrap();
	assert_eq!(fs::read_to_string(left.path().join("late")).unwrap(), "done\n");
	assert!(!Path::new(&pid_a).try_exists().unwrap());
	two.finish().unwrap();
	assert_eq!(fs::read_to_string(right.path().join("late")).unwrap(), "done\n");
	assert!(!Path::new(&pid_b).try_exists().unwrap());
}

#[test]
fn ordinary_reads_do_not_erase_a_failed_link_probe() {
	let dir = tempfile::tempdir().unwrap();
	let dir = dir.path().canonicalize().unwrap();
	let path = dir.join("input");
	fs::write(&path, "same").unwrap();
	let (child, trace) = Trace::spawn(shell(
		&dir,
		"cat input >/dev/null && ! readlink input && cat input >/dev/null",
	))
	.unwrap();
	assert!(child.wait().unwrap().0.success());
	let reads = trace.finish().unwrap();
	let inputs = || reads.replayable_inputs(|other| other != path);
	assert_eq!(inputs().unwrap(), vec![Input::File(path.clone())]);
	fs::rename(&path, dir.join("target")).unwrap();
	std::os::unix::fs::symlink("target", &path).unwrap();
	assert!(inputs().is_err());
}

#[test]
fn compiler_keeps_link_probes_after_ordinary_reads() {
	let dir = tempfile::tempdir().unwrap();
	let dir = dir.path().canonicalize().unwrap();
	let file = dir.join("input");
	let link = dir.join("link");
	fs::write(&file, "same").unwrap();
	std::os::unix::fs::symlink("input", &link).unwrap();
	let command = shell(
		&dir,
		r#"
		set -e
		cat "$PWD/input" "$PWD/link" >/dev/null
		for name in input link missing; do
			readlink "$PWD/$name" >/dev/null || :
			readlink "$PWD/./$name" >/dev/null || :
		done
	"#,
	);
	let (child, trace) = Trace::compiler(command, None).unwrap();
	assert!(child.wait().unwrap().0.success());
	let reads = trace.finish().unwrap();
	let inputs = reads.inputs(&[]).unwrap();
	for input in [Input::File(file), Input::File(link), Input::Absent(dir.join("missing"))] {
		assert!(reads.probed(input.path()), "{input:?}");
		assert!(inputs.contains(&input), "{input:?}");
	}
}

#[test]
fn metadata_and_timestamp_preserving_writes_prevent_replay() {
	let dir = tempfile::tempdir().unwrap();
	let path = dir.path().canonicalize().unwrap().join("data");
	for operation in [
		"os.fchmod(0, 0o600)",
		"os.ftruncate(0, 2)",
		"os.utime(0, ns=(stamp,stamp))",
		"os.chmod('data', 0o600)",
		"os.truncate('data', 2)",
		"os.utime('data', ns=(stamp,stamp))",
		"f=open('data','r+b',buffering=0); f.write(b'new'); os.utime(f.fileno(), ns=(stamp,stamp))",
	] {
		fs::write(&path, "old").unwrap();
		let file = fs::OpenOptions::new().read(true).write(true).open(&path).unwrap();
		let before = file.metadata().unwrap().modified().unwrap();
		// Inherit a writable descriptor so the open itself cannot account for fd-only mutations.
		let mut cmd = Command::new("python3");
		cmd.current_dir(dir.path()).stdin(file).args([
			"-S",
			"-c",
			&format!("import os; stamp=os.fstat(0).st_mtime_ns; {operation}"),
		]);
		let (child, trace) = Trace::spawn(cmd).unwrap();
		assert!(child.wait().unwrap().0.success());
		let reads = trace.finish().unwrap();
		assert!(reads.check_mutations(|p| p != path).is_err(), "{operation}");
		assert!(reads.compiler_inputs().is_err(), "{operation}");
		if operation.starts_with("f=") {
			assert!(reads.inputs(&[]).unwrap().contains(&Input::File(path.clone())));
			assert_eq!(fs::read(&path).unwrap(), b"new");
			assert_eq!(fs::metadata(&path).unwrap().modified().unwrap(), before);
		}
	}
}

#[test]
fn classifies_what_the_tree_touched() {
	let dir = tempfile::tempdir().unwrap();
	let dir = dir.path().canonicalize().unwrap();
	fs::write(dir.join("read"), "read").unwrap();
	fs::create_dir(dir.join("listed")).unwrap();
	fs::write(dir.join("listed/entry"), "").unwrap();
	fs::create_dir(dir.join("probed")).unwrap();
	fs::write(dir.join("opened"), "opened").unwrap();
	fs::create_dir(dir.join("existing")).unwrap();
	let (child, trace) = Trace::spawn(shell(
		&dir,
		"cat read >/dev/null && ls listed >/dev/null && test -d probed && ! test -e missing \
		 && cat <>opened >/dev/null && mkdir -p existing && ls existing >/dev/null \
		 && echo out > written && mkdir made && echo inner > made/inner && cat made/inner >/dev/null \
		 && cat written >/dev/null",
	))
	.unwrap();
	assert!(child.wait().unwrap().0.success());
	let reads = trace.finish().unwrap();
	assert!(reads.replayable_inputs(|p| p != dir.join("opened")).is_err());
	let inputs = reads.inputs(&[]).unwrap();
	for expected in [
		Input::File(dir.join("read")),
		Input::Listing(dir.join("listed")),
		Input::Directory(dir.join("probed")),
		Input::Absent(dir.join("missing")),
		// Opened read-write but already there, so its content may have been read.
		Input::File(dir.join("opened")),
		// `mkdir -p` of a directory that exists only looks at it.
		Input::Listing(dir.join("existing")),
	] {
		assert!(inputs.contains(&expected), "{expected:?} not in {inputs:#?}");
	}
	// What the tree wrote or made is its own output, not an input.
	for own in ["written", "made", "made/inner"] {
		assert!(
			!inputs.iter().any(|input| input.path() == dir.join(own)),
			"{own} in {inputs:#?}"
		);
	}
	// Virtual filesystems are not inputs.
	assert!(
		!inputs.iter().any(|input| input.path().starts_with("/dev")),
		"{inputs:#?}"
	);
}

#[test]
fn waits_for_descendants_that_outlive_the_child() {
	let dir = tempfile::tempdir().unwrap();
	let dir = dir.path().canonicalize().unwrap();
	fs::write(dir.join("late"), "late").unwrap();
	// The background job reads `late` only once this test writes to its stdin, after `sh` has exited, then
	// writes its own `/proc/<pid>/stat`, which names its parent.
	let mut command = shell(
		&dir,
		"echo $PPID >reaper; exec 3<&0; (read line <&3; cat late >/dev/null; exec cat /proc/self/stat >stat) & exit 0",
	);
	command.stdin(Stdio::piped());
	let (mut child, trace) = Trace::spawn(command).unwrap();
	let mut stdin = child.stdin.take().unwrap();
	assert!(child.wait().unwrap().0.success());
	stdin.write_all(b"go\n").unwrap();
	drop(stdin);
	let inputs = trace.finish().unwrap().inputs(&[]).unwrap();
	assert!(inputs.contains(&Input::File(dir.join("late"))), "{inputs:#?}");
	// The orphan reparented to the private subreaper, so it stayed a descendant whose memory the supervisor may
	// read under Yama's `ptrace_scope=1`, and `finish` reaped it.
	let stat = fs::read_to_string(dir.join("stat")).unwrap();
	let parent = stat.rsplit_once(") ").unwrap().1.split(' ').nth(1).unwrap();
	assert_eq!(parent, fs::read_to_string(dir.join("reaper")).unwrap().trim(), "{stat}");
}

#[test]
fn command_reports_signal_cpu_and_pipes() {
	use std::os::unix::process::ExitStatusExt;

	let dir = tempfile::tempdir().unwrap();
	let mut command = shell(dir.path(), "cat; echo diagnostic >&2; kill -KILL $$");
	command
		.stdin(Stdio::piped())
		.stdout(Stdio::piped())
		.stderr(Stdio::piped());
	let (mut child, trace) = Trace::spawn(command).unwrap();
	child.stdin.as_mut().unwrap().write_all(b"input").unwrap();
	let stdout = child.stdout.take().unwrap();
	let stderr = child.stderr.take().unwrap();
	let (status, cpu) = child.wait().unwrap();
	assert_eq!(status.signal(), Some(libc::SIGKILL));
	assert!(!cpu.is_zero());
	assert_eq!(std::io::read_to_string(stdout).unwrap(), "input");
	assert_eq!(std::io::read_to_string(stderr).unwrap(), "diagnostic\n");
	trace.finish().unwrap();
}

#[test]
fn finish_without_waiting_for_the_command() {
	let dir = tempfile::tempdir().unwrap();
	let mut command = shell(dir.path(), "cat >out");
	command.stdin(Stdio::piped());
	let (mut child, trace) = Trace::spawn(command).unwrap();
	let input = child.stdin.take().unwrap();
	drop(child);
	drop(input);
	trace.finish().unwrap();
	assert!(dir.path().join("out").exists());
}

#[test]
fn spawn_failure_returns_the_error() {
	let error = Trace::spawn(Command::new("/nonexistent/vango-trace")).err().unwrap();
	assert_eq!(error.kind(), std::io::ErrorKind::NotFound);
}

#[test]
fn mounted_reads_and_directory_descriptors_name_the_host() {
	let dir = tempfile::tempdir().unwrap();
	let ws = dir.path().canonicalize().unwrap();
	let out = ws.join("deps");
	let inc = ws.join("inc");
	fs::create_dir(&out).unwrap();
	fs::create_dir(&inc).unwrap();
	fs::write(ws.join("relative"), "read").unwrap();
	fs::write(out.join("opened"), "read").unwrap();
	let mounts = crate::Mounts::incremental(&ws, &out, &inc, Some(&ws)).unwrap();
	let mut command = Command::new("sh");
	command.arg("-c").arg(format!(
		"test \"$(pwd)\" = /vango/ws && test $(id -u) = {} && test $(id -g) = {} && cat relative >/dev/null && cat <>/vango/out/opened >/dev/null && ls /vango/inc >/dev/null && ! test -e /vango/target/missing",
		rustix::process::geteuid().as_raw(), rustix::process::getegid().as_raw()
	));
	let (child, trace) = mounts.spawn(command, true).unwrap();
	assert!(child.wait().unwrap().0.success());
	let inputs = trace.unwrap().finish().unwrap().inputs(&[]).unwrap();
	for expected in [
		Input::File(ws.join("relative")),
		Input::File(out.join("opened")),
		Input::Listing(inc),
		Input::Absent(ws.join("missing")),
	] {
		assert!(inputs.contains(&expected), "{expected:?} not in {inputs:#?}");
	}
}

/// Keeping a clean path as is must agree with rebuilding it from its components.
#[test]
fn normal_matches_rebuilding_every_path() {
	use std::path::{Component, PathBuf};
	let parts = ["", ".", "..", "a", "bc", "/"];
	// Every absolute path of up to four of these parts.
	let mut paths = vec![String::new()];
	for _ in 0..4 {
		let longer: Vec<String> = paths
			.iter()
			.flat_map(|path| parts.iter().map(move |part| format!("{path}/{part}")))
			.collect();
		paths.extend(longer);
	}
	for path in paths.into_iter().skip(1).map(PathBuf::from) {
		let rebuilt: PathBuf = path.components().filter(|part| *part != Component::CurDir).collect();
		let kept = super::seccomp::normal(path.clone());
		assert_eq!(kept.as_os_str(), rebuilt.as_os_str(), "{path:?}");
	}
}

/// A path longer than the first read of the traced process's memory still arrives whole.
#[test]
fn long_paths_read_whole() {
	let dir = tempfile::tempdir().unwrap();
	let mut long = dir.path().canonicalize().unwrap();
	for index in 0..8 {
		long.push(format!("{index}{}", "x".repeat(60)));
	}
	fs::create_dir_all(&long).unwrap();
	let file = long.join("file");
	fs::write(&file, "long").unwrap();
	assert!(file.as_os_str().len() > 512);
	let mut cat = Command::new("cat");
	cat.arg(&file).stdout(Stdio::null());
	let (child, trace) = Trace::spawn(cat).unwrap();
	assert!(child.wait().unwrap().0.success());
	let inputs = trace.finish().unwrap().inputs(&[]).unwrap();
	assert!(inputs.contains(&Input::File(file.clone())), "{inputs:#?}");
}

#[test]
fn a_read_through_an_untracked_root_keeps_parent_components() {
	let dir = tempfile::tempdir().unwrap();
	let dir = dir.path().canonicalize().unwrap();
	let tools = dir.join("tools");
	fs::create_dir(&tools).unwrap();
	fs::write(dir.join("source"), "input").unwrap();
	let (child, trace) = Trace::spawn(shell(&dir, "cat tools/../source >/dev/null")).unwrap();
	assert!(child.wait().unwrap().0.success());
	let path = tools.join("../source");
	assert!(
		trace
			.finish()
			.unwrap()
			.inputs(&[tools])
			.unwrap()
			.contains(&Input::File(path))
	);
}
