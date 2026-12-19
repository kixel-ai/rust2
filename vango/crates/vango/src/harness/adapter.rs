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
};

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
		let mut event = |tag: u8, detail: &[u8]| {
			stream.write_all(&[tag, u8::from(panic)]).unwrap();
			for bytes in [name.as_bytes(), detail] {
				stream.write_all(&(bytes.len() as u64).to_le_bytes()).unwrap();
				stream.write_all(bytes).unwrap();
			}
		};
		event(b'S', &[]);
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
		match result {
			TestResult::TrIgnored => event(b'I', desc.ignore_message.unwrap_or_default().as_bytes()),
			TestResult::TrOk => {
				event(b'P', if opts.options.display_output { &output } else { &[] });
			}
			failure => {
				success = false;
				if let TestResult::TrFailedMsg(message) = failure {
					output.extend_from_slice(message.as_bytes());
				}
				event(b'F', &output);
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
