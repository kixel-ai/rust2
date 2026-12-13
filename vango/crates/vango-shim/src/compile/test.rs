use super::*;

/// The CPU time every child this process waited for spent.
#[cfg(unix)]
fn children_cpu() -> Duration {
	let mut usage = std::mem::MaybeUninit::<libc::rusage>::zeroed();
	// SAFETY: getrusage writes a whole rusage into the buffer it is given.
	assert_eq!(unsafe { libc::getrusage(libc::RUSAGE_CHILDREN, usage.as_mut_ptr()) }, 0);
	// SAFETY: getrusage returned success, so it initialized the buffer.
	let usage = unsafe { usage.assume_init() };
	let time = |time: libc::timeval| Duration::new(time.tv_sec as u64, time.tv_usec as u32 * 1000);
	time(usage.ru_utime) + time(usage.ru_stime)
}

#[cfg(unix)]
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

#[cfg(target_os = "linux")]
#[test]
fn artifact_notices_translate_before_eof_even_across_reads() {
	use std::io::BufRead;
	let root = tempfile::tempdir().unwrap();
	let out = root.path().join("dir with \"quotes\"");
	fs::create_dir(&out).unwrap();
	let mounts = vango_cache::Mounts::probe(root.path(), &out, root.path(), None).unwrap();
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
