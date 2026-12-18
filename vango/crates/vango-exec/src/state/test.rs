use super::*;

#[test]
fn memo_stays_fixed_and_never_serves_another_file() {
	let dir = tempfile::tempdir().unwrap();
	let mut state = State::at(dir.path().join("state")).unwrap();
	let file = dir.path().join("input");
	fs::write(&file, "one").unwrap();
	state.settle();
	let one = state.digest(&file).unwrap();
	assert_eq!(one, Hasher::new().update(b"one").finalize());
	assert_eq!(state.digest(&file).unwrap(), one, "memoized");

	// Same path and size, new content: the identity in the tag changes, so the slot is not trusted.
	fs::write(&file, "two").unwrap();
	// Give the rewrite a distinct stamp even on a coarse filesystem.
	fs::File::options()
		.write(true)
		.open(&file)
		.unwrap()
		.set_modified(SystemTime::now() + Duration::from_secs(2))
		.unwrap();
	assert_eq!(state.digest(&file).unwrap(), Hasher::new().update(b"two").finalize());

	// A slot holding another digest, as a colliding path or an interleaved write leaves, is rehashed.
	let mut garbage = [7; SLOT];
	garbage[..32].copy_from_slice(one.as_bytes());
	write_at(&state.memo, &garbage, slot(&file)).unwrap();
	assert_eq!(state.digest(&file).unwrap(), Hasher::new().update(b"two").finalize());

	for index in 0..64 {
		let other = dir.path().join(format!("other-{index}"));
		fs::write(&other, index.to_string()).unwrap();
		state.digest(&other).unwrap();
	}
	let memo = fs::metadata(dir.path().join("state/memo")).unwrap().len();
	assert_eq!(memo, SLOTS * SLOT as u64);
}

#[cfg(unix)]
#[test]
fn temp_fallback_refuses_a_shared_directory() {
	use std::os::unix::fs::PermissionsExt;
	let temp = tempfile::tempdir().unwrap();
	let dir = private_temp(temp.path()).unwrap();
	assert_eq!(fs::metadata(&dir).unwrap().permissions().mode() & 0o777, 0o700);
	fs::set_permissions(&dir, fs::Permissions::from_mode(0o777)).unwrap();
	assert!(private_temp(temp.path()).is_err());
}

#[cfg(windows)]
#[test]
fn a_concurrent_publisher_can_already_be_using_the_trampoline() {
	use std::os::windows::fs::OpenOptionsExt;

	let dir = tempfile::tempdir().unwrap();
	let exe = dir.path().join("shim.exe");
	fs::write(&exe, "shim").unwrap();
	let stage = || {
		tempfile::Builder::new()
			.make_in(dir.path(), |path| place(&exe, path))
			.unwrap()
	};
	let path = dir.path().join("c++.exe");
	let second = stage();
	publish_trampoline(stage(), &path).unwrap();
	let in_use = fs::OpenOptions::new().read(true).share_mode(0).open(&path).unwrap();
	publish_trampoline(second, &path).unwrap();
	drop(in_use);
	assert_eq!(fs::read(path).unwrap(), b"shim");
}

#[test]
fn copies_of_one_shim_share_their_trampolines() {
	let dir = tempfile::tempdir().unwrap();
	let state = State::at(dir.path().join("state")).unwrap();
	let copies = ["a", "b"].map(|name| {
		let copy = dir.path().join(name).join("build-script-build.exe");
		fs::create_dir_all(copy.parent().unwrap()).unwrap();
		fs::write(&copy, "the shim").unwrap();
		copy
	});
	let [a, b] = copies
		.each_ref()
		.map(|copy| state.trampoline_to(copy, "cl.exe").unwrap());
	let dirs = fs::read_dir(dir.path().join("state/link")).unwrap().count();
	if cfg!(windows) {
		// Each clean build's run is another copy, which must not leave another trampoline behind.
		assert_eq!((a.clone(), dirs), (b.clone(), 1));
		fs::remove_dir_all(dir.path().join("a")).unwrap();
		assert_eq!(
			fs::read(&a).unwrap(),
			b"the shim",
			"the trampoline outlives the copy it was made from"
		);
	} else {
		// A symlink runs the path it names.
		assert_eq!(
			(fs::read_link(&a).unwrap(), fs::read_link(&b).unwrap()),
			(copies[0].clone(), copies[1].clone())
		);
		assert_eq!(dirs, 2);
	}
}

#[test]
fn concurrent_cold_requests_compute_once_and_reject_torn_writes() {
	use std::sync::{
		Barrier,
		atomic::{AtomicUsize, Ordering},
	};
	let dir = tempfile::tempdir().unwrap();
	let state = State::at(dir.path().to_owned()).unwrap();
	let memo = state.tool_memo("libraries", &[], b"compiler").unwrap().unwrap();
	let calls = AtomicUsize::new(0);
	let wave = Barrier::new(4);
	std::thread::scope(|scope| {
		for _ in 0..4 {
			scope.spawn(|| {
				wave.wait();
				let actual = memo
					.get(|| {
						calls.fetch_add(1, Ordering::Relaxed);
						Ok(vec![1; 40])
					})
					.unwrap();
				assert_eq!(actual, vec![1; 40]);
			});
		}
	});
	assert_eq!(calls.into_inner(), 1);
	fs::write(&memo.path, [0; 72]).unwrap();
	assert_eq!(memo.get(|| Ok(vec![2])).unwrap(), [2]);
}

#[test]
fn plain_digest_does_not_certify_c_inputs() {
	let dir = tempfile::tempdir().unwrap();
	let mut state = State::at(dir.path().join("state")).unwrap();
	state.settle();
	let file = dir.path().join("shared.h");
	let scan = || state.digest_input(&file, &fs::metadata(&file).unwrap(), Content::CSource);
	for bytes in [b"int x;".as_slice(), b".incbin", b".include", b"\xff"] {
		fs::write(&file, bytes).unwrap();
		let digest = state.digest(&file).unwrap();
		if bytes == b"int x;" {
			assert_eq!(scan().unwrap(), digest);
			assert_eq!(scan().unwrap(), digest);
		} else {
			assert_eq!(scan().unwrap_err().kind(), io::ErrorKind::InvalidData);
		}
	}
}

#[cfg(target_os = "linux")]
#[test]
fn replacing_a_mount_source_with_a_file_invalidates_the_probe() {
	let dir = tempfile::tempdir().unwrap();
	let root = dir.path();
	let state = State::at(root.join("state")).unwrap();
	let out = root.join("out");
	fs::create_dir(&out).unwrap();
	let plan = || vango_cache::Mounts::incremental(root, &out, root, None).unwrap();
	// Seed a success even on hosts that deny unprivileged user namespaces.
	let mounts = plan();
	if let Some(memo) = state.probe_memo(Some(&mounts)) {
		memo.write(&[]).unwrap();
	}
	fs::remove_dir(&out).unwrap();
	fs::write(&out, "").unwrap();
	assert!(state.probe_mounts(&plan()).is_err());
}
