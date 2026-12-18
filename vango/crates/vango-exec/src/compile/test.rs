#![cfg(unix)]

use super::*;

/// The CPU time every child this process waited for spent.
fn children_cpu() -> Duration {
	let mut usage = std::mem::MaybeUninit::<libc::rusage>::zeroed();
	// SAFETY: getrusage writes a whole rusage into the buffer it is given.
	assert_eq!(unsafe { libc::getrusage(libc::RUSAGE_CHILDREN, usage.as_mut_ptr()) }, 0);
	// SAFETY: getrusage returned success, so it initialized the buffer.
	let usage = unsafe { usage.assume_init() };
	let time = |time: libc::timeval| Duration::new(time.tv_sec as u64, time.tv_usec as u32 * 1000);
	time(usage.ru_utime) + time(usage.ru_stime)
}

#[test]
fn cpu_time_leaves_out_earlier_children() {
	// The shim probes rustc for its sysroot before it compiles, as this does.
	let rustc = env::var_os("RUSTC").unwrap_or_else(|| "rustc".into());
	assert!(Command::new(rustc).arg("-vV").output().unwrap().status.success());
	let earlier = children_cpu();
	assert!(earlier > Duration::ZERO);
	let compiled = Launch {
		mounts: None,
		command: Command::new("true"),
		before: HashMap::new(),
		report: None,
		traced: false,
		dep_info: None,
	}
	.run()
	.unwrap()
	.unwrap();
	assert!(compiled.status.success());
	assert!(
		compiled.cpu < earlier,
		"`true` took {:?}, more than rustc's {earlier:?}",
		compiled.cpu
	);
}

#[cfg(unix)]
#[test]
fn only_direct_probes_are_reused() {
	use std::os::unix::fs::PermissionsExt;
	let dir = tempfile::tempdir().unwrap();
	let mut state = State::at(dir.path().join("state")).unwrap();
	let root = dir.path().join("toolchain");
	fs::create_dir_all(root.join("bin")).unwrap();
	let log = dir.path().join("log");
	let direct = root.join("bin/rustc");
	let proxy = dir.path().join("rustc");
	for path in [&direct, &proxy] {
		fs::write(
			path,
			format!(
				"#!/bin/sh\necho called >> '{}'\necho '{}'\necho host\n",
				log.display(),
				root.display()
			),
		)
		.unwrap();
		fs::set_permissions(path, fs::Permissions::from_mode(0o755)).unwrap();
	}
	state.settle();
	for path in [&direct, &direct, &proxy, &proxy] {
		assert_eq!(toolchain(&state, path).unwrap(), (root.clone(), "host".to_owned()));
	}
	assert_eq!(fs::read_to_string(log).unwrap().lines().count(), 3);
}

#[test]
fn library_key_tracks_driver_and_target_changes() {
	let dir = tempfile::tempdir().unwrap();
	let mut state = State::at(dir.path().join("state")).unwrap();
	let lib = dir.path().join("lib");
	let target = lib.join("target");
	fs::create_dir_all(&target).unwrap();
	let driver = lib.join("librustc_driver.so");
	let std = target.join("libstd.rlib");
	fs::write(&driver, "one").unwrap();
	fs::write(&std, "std").unwrap();
	state.settle();
	let key = || library_identity(&state, lib.clone(), target.clone(), b"rustc").unwrap();
	let initial = key();
	assert_eq!(key(), initial);
	fs::write(&driver, "updated").unwrap();
	let updated = key();
	assert_ne!(initial, updated);
	fs::write(&std, "changed").unwrap();
	let changed = key();
	assert_ne!(updated, changed);
	fs::write(target.join("libcore.rlib"), "core").unwrap();
	assert_ne!(changed, key());
}

#[cfg(target_os = "linux")]
#[test]
fn artifact_notices_translate_before_eof_even_across_reads() {
	use std::io::BufRead;
	let root = tempfile::tempdir().unwrap();
	let out = root.path().join("dir with \"quotes\"");
	fs::create_dir(&out).unwrap();
	let mounts = vango_cache::Mounts::incremental(root.path(), &out, root.path(), None).unwrap();
	let (child, mut input) = io::pipe().unwrap();
	let (cargo, output) = io::pipe().unwrap();
	let stream = translate::stream(child, output, Some(&mounts));
	let mut cargo = io::BufReader::new(cargo);
	input.write_all(b"{\"artifact\":\"/vango/").unwrap();
	input.write_all(b"out/lib.rmeta\"}\n").unwrap();
	let mut line = String::new();
	cargo.read_line(&mut line).unwrap();
	let json: serde_json::Value = serde_json::from_str(&line).unwrap();
	assert_eq!(json["artifact"], out.join("lib.rmeta").to_str().unwrap());
	input.write_all(b"/vango/out: /vango/outside /path/vango/out").unwrap();
	drop(input);
	let kept = stream.join().unwrap().unwrap();
	assert_eq!(
		kept,
		format!("{line}{}: /vango/outside /path/vango/out", out.display()).as_bytes()
	);
}
