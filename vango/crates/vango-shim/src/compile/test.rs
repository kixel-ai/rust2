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
		command: Command::new("true"),
		before: HashMap::new(),
		report: None,
		traced: false,
		dep_info: None,
	}
	.run()
	.unwrap();
	assert!(compiled.status.success());
	assert!(
		compiled.cpu < earlier,
		"`true` took {:?}, more than rustc's {earlier:?}",
		compiled.cpu
	);
}
