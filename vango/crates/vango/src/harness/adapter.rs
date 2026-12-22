//! Compiled by the tested toolchain as its test facade. Only this crate uses the
//! unstable libtest API. A directly invoked binary still runs stock libtest.
#![feature(test, internal_output_capture, thread_spawn_hook)]
extern crate test as libtest;
use libtest::test::{RunStrategy, TestResult, parse_opts};
pub use libtest::*;
use std::{
	env,
	fs::File,
	io::{self, Write},
	process,
	sync::mpsc,
	time::Duration,
};

/// The host's monotonic clock. `vango test` pins the libc clocks that `Instant` reads, so take
/// the paths its preloads leave alone, without advancing the pinned clock either.
#[cfg(all(
	target_os = "linux",
	target_pointer_width = "64",
	any(target_arch = "x86_64", target_arch = "aarch64")
))]
fn host_clock() -> Duration {
	const CLOCK_MONOTONIC: usize = 1;
	let mut now = [0i64; 2];
	let status: isize;
	// SAFETY: clock_gettime writes one 64-bit timespec, two i64s, to `now`. The kernel clobbers
	// only the registers named here.
	#[cfg(target_arch = "x86_64")]
	unsafe {
		std::arch::asm!(
			"syscall",
			inlateout("rax") 228isize => status,
			in("rdi") CLOCK_MONOTONIC,
			in("rsi") now.as_mut_ptr(),
			lateout("rcx") _,
			lateout("r11") _,
			options(nostack),
		);
	}
	// SAFETY: as above. The kernel preserves every register but x0.
	#[cfg(target_arch = "aarch64")]
	unsafe {
		std::arch::asm!(
			"svc 0",
			in("x8") 113usize,
			inlateout("x0") CLOCK_MONOTONIC => status,
			in("x1") now.as_mut_ptr(),
			options(nostack),
		);
	}
	assert_eq!(status, 0, "reading the host clock");
	Duration::new(now[0] as u64, now[1] as u32)
}

#[cfg(target_vendor = "apple")]
fn host_clock() -> Duration {
	#[repr(C)]
	struct Timebase {
		numer: u32,
		denom: u32,
	}
	unsafe extern "C" {
		fn mach_absolute_time() -> u64;
		fn mach_timebase_info(info: *mut Timebase) -> i32;
	}
	let mut base = Timebase { numer: 0, denom: 0 };
	// SAFETY: `base` is a mach_timebase_info to write.
	assert_eq!(unsafe { mach_timebase_info(&mut base) }, 0, "reading the host timebase");
	// SAFETY: takes nothing.
	let ticks = u128::from(unsafe { mach_absolute_time() });
	Duration::from_nanos((ticks * u128::from(base.numer) / u128::from(base.denom)) as u64)
}

// No preload exists here, so the clock is the host's already.
#[cfg(not(any(
	target_vendor = "apple",
	all(
		target_os = "linux",
		target_pointer_width = "64",
		any(target_arch = "x86_64", target_arch = "aarch64")
	)
)))]
fn host_clock() -> Duration {
	static START: std::sync::LazyLock<std::time::Instant> = std::sync::LazyLock::new(std::time::Instant::now);
	START.elapsed()
}

// Descendants inherit the environment. The start frame already exists
// when a test re-execs itself, so only the supervisor's child writes.
fn events() -> Option<std::ffi::OsString> {
	env::var_os("VANGO_EVENTS").filter(|path| std::fs::metadata(path).is_ok_and(|m| m.len() == 0))
}

#[cfg(not(borrowed))]
pub fn test_main_static(tests: &[&TestDescAndFn]) {
	match events() {
		Some(path) => run(tests, false, path),
		None => libtest::test_main_static(tests),
	}
}
#[cfg(not(borrowed))]
pub fn test_main_static_abort(tests: &[&TestDescAndFn]) {
	match events() {
		Some(path) => run(tests, true, path),
		None => libtest::test_main_static_abort(tests),
	}
}
#[cfg(borrowed)]
pub fn test_main_env_args(tests: &[&TestDescAndFn]) -> ExitCode {
	let Some(path) = events() else {
		return libtest::test_main_env_args(tests);
	};
	run(tests, false, path);
	ExitCode::SUCCESS
}
#[cfg(borrowed)]
pub fn test_main_env_args_abort(tests: &[&TestDescAndFn]) -> ExitCode {
	let Some(path) = events() else {
		return libtest::test_main_env_args_abort(tests);
	};
	run(tests, true, path);
	ExitCode::SUCCESS
}

fn run(tests: &[&TestDescAndFn], abort: bool, path: std::ffi::OsString) {
	let mut stream = File::options().write(true).open(path).unwrap();
	let args = env::args().collect::<Vec<_>>();
	let mut opts = match parse_opts(&args) {
		Some(Ok(opts)) => opts,
		Some(Err(error)) => {
			eprintln!("error: {error}");
			process::exit(ERROR_EXIT_CODE.into());
		}
		None => return,
	};
	opts.options.panic_abort = abort;
	#[cfg(not(borrowed))]
	let tests = tests
		.iter()
		.map(|t| TestDescAndFn {
			desc: t.desc.clone(),
			testfn: match t.testfn {
				StaticTestFn(f) => StaticTestFn(f),
				StaticBenchFn(f) => StaticBenchFn(f),
				_ => unreachable!(),
			},
		})
		.collect();
	// filter_tests clears ignore flags for execution. Preserve them for partitioning.
	let only = matches!(opts.run_ignored, RunIgnored::Only);
	if opts.list {
		opts.run_ignored = RunIgnored::No;
	}
	let mut tests = filter_tests(&opts, TestList::new(tests, TestListOrder::Sorted));
	if opts.list {
		let mut out = io::BufWriter::new(stream);
		for test in tests {
			let d = &test.desc;
			if only && !d.ignore {
				continue;
			}
			let bench = matches!(test.testfn, StaticBenchFn(_));
			out.write_all(&[b'D', bench as u8, d.ignore as u8, d.ignore_message.is_some() as u8])
				.unwrap();
			for field in [Some(d.name.as_slice()), Some(d.source_file), d.ignore_message]
				.into_iter()
				.flatten()
			{
				out.write_all(&(field.len() as u64).to_le_bytes()).unwrap();
				out.write_all(field.as_bytes()).unwrap();
			}
			for n in [d.start_line, d.start_col, d.end_line, d.end_col] {
				out.write_all(&(n as u64).to_le_bytes()).unwrap();
			}
		}
		out.write_all(b"E").unwrap();
		out.flush().unwrap();
		return;
	}
	// Native formatting runs one prefiltered test through the console.
	opts.run_ignored = RunIgnored::No;
	if opts.shuffle || opts.shuffle_seed.is_some() {
		use std::hash::{DefaultHasher, Hash, Hasher};
		fn hash(value: impl Hash) -> u64 {
			let mut h = DefaultHasher::new();
			value.hash(&mut h);
			h.finish()
		}
		let mut seed = opts.shuffle_seed.unwrap_or_else(|| {
			std::time::SystemTime::now()
				.duration_since(std::time::UNIX_EPOCH)
				.unwrap()
				.as_nanos() as u64
		});
		// libtest mixes the ordered padded names into every Fisher-Yates draw.
		let names = hash(
			tests
				.iter()
				.map(|t| t.desc.name.with_padding(t.testfn.padding()))
				.collect::<Vec<_>>(),
		);
		for i in 0..tests.len() {
			seed = hash((seed, names));
			let j = i + (seed % (tests.len() - i) as u64) as usize;
			tests.swap(i, j);
		}
	}
	if !opts.nocapture {
		// Match libtest's inheritance of the current test's capture buffer.
		std::thread::add_spawn_hook(|_| {
			let capture = io::set_output_capture(None);
			io::set_output_capture(capture.clone());
			move || {
				io::set_output_capture(capture);
			}
		});
	}
	let mut success = true;
	for (i, mut test) in tests.into_iter().enumerate() {
		let desc = test.desc.clone();
		let name = desc.name.as_slice();
		let panic = desc.should_panic != ShouldPanic::No;
		// Send elapsed time: the supervisor may read late, or not share this clock.
		let mut event = |tag: u8, elapsed: Duration, detail: &[u8]| {
			stream.write_all(&[tag, u8::from(panic)]).unwrap();
			stream.write_all(&(elapsed.as_nanos() as u64).to_le_bytes()).unwrap();
			for bytes in [name.as_bytes(), detail] {
				stream.write_all(&(bytes.len() as u64).to_le_bytes()).unwrap();
				stream.write_all(bytes).unwrap();
			}
		};
		event(b'S', Duration::ZERO, &[]);
		let start = host_clock();
		let mut output = Vec::new();
		let result = if env::var_os("VANGO_NATIVE_FORMAT").is_some() {
			let forced = !opts.run_tests && !matches!(test.testfn, StaticBenchFn(_));
			#[cfg(borrowed)]
			let single = &[&test];
			#[cfg(not(borrowed))]
			let single = vec![test];
			let passed = run_tests_console(&opts, TestList::new(single, TestListOrder::Sorted)).unwrap();
			if desc.ignore || forced {
				TestResult::TrIgnored
			} else if passed {
				TestResult::TrOk
			} else {
				TestResult::TrFailed
			}
		} else {
			if let StaticBenchFn(f) = test.testfn {
				test.testfn = StaticBenchAsTestFn(f);
			}
			let (tx, rx) = mpsc::channel();
			let strategy = if abort && !opts.force_run_in_process {
				RunStrategy::SpawnPrimary
			} else {
				RunStrategy::InProcess
			};
			let thread = run_test(&opts, false, TestId(i), test, strategy, tx);
			let completed = rx.recv().unwrap();
			output = completed.stdout;
			if thread.is_some_and(|t| t.join().is_err()) && completed.result == TestResult::TrOk {
				TestResult::TrFailedMsg("panicked after reporting success".into())
			} else {
				completed.result
			}
		};
		let elapsed = host_clock().saturating_sub(start);
		match result {
			TestResult::TrIgnored => event(b'I', elapsed, desc.ignore_message.unwrap_or_default().as_bytes()),
			TestResult::TrOk => {
				event(b'P', elapsed, if opts.options.display_output { &output } else { &[] });
			}
			failure => {
				success = false;
				if let TestResult::TrFailedMsg(message) = failure {
					output.extend_from_slice(message.as_bytes());
				}
				event(b'F', elapsed, &output);
			}
		}
		// Finish presentation before starting another case. A test may have
		// left the stdout lock held, even after its result was committed.
		io::stdout().flush().unwrap();
	}
	if !success {
		process::exit(ERROR_EXIT_CODE.into());
	}
}
