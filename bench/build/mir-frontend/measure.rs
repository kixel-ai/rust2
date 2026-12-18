use rustix::time::{ClockId, clock_gettime};
use std::io::Write;

pub fn mark(name: &str) {
	let Some(path) = std::env::var_os("MIR_PHASES") else {
		return;
	};
	let now = clock_gettime(ClockId::ProcessCPUTime);
	let mut file = std::fs::OpenOptions::new()
		.create(true)
		.append(true)
		.open(path)
		.unwrap();
	writeln!(file, "{name} {}.{:09}", now.tv_sec, now.tv_nsec).unwrap();
}
