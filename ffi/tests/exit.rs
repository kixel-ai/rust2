//! The runtime's thread-local teardown as the process exits: on Windows, `ExitProcess` ends
//! every other thread, wherever it was, before the exiting thread's thread locals drop, so a
//! lock one of them held stays held, and a teardown taking it would hang the exit. Each case
//! runs in a process of this test's binary, which jams a lock as such a thread would and
//! exits, and must end. A thread exiting alone still gives back its nodes and drops what
//! other threads freed of its values.

#[path = "../std/lib.rs"]
#[allow(dead_code, unused_imports, reason = "the test drives thread teardown alone")]
#[allow(
	clippy::all,
	unexpected_cfgs,
	reason = "the runtime is linted, and its features declared, as the glue's crate"
)]
mod rt;

use std::ffi::c_void;
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::{Duration, Instant};

use rt::{Object, Thread, Unsent};

/// The variable naming the case a process of this binary runs, as [`child`] reads it.
const CASE: &str = "RUST2_EXIT_CASE";

/// What a case jams before the process exits.
#[derive(Clone, Copy, Debug)]
enum Case {
	/// The lender nodes' shared pool, which this thread's kept nodes go back to.
	Nodes,
	/// This thread's queue, which drops what other threads freed of its values.
	Queue,
	/// No lock: a thread exits alone, then the process exits.
	Join,
}

impl Case {
	const ALL: [Case; 3] = [Case::Nodes, Case::Queue, Case::Join];

	fn name(self) -> &'static str {
		match self {
			Case::Nodes => "nodes",
			Case::Queue => "queue",
			Case::Join => "join",
		}
	}
}

/// Each case's process ends, and passes, within a bound no healthy exit nears.
#[test]
fn exits() {
	if let Ok(case) = std::env::var(CASE) {
		child(Case::ALL.into_iter().find(|c| c.name() == case).expect("a known case"));
	}
	let name = format!("{}::exits", module_path!().split_once("::").expect("in a module").1);
	for case in Case::ALL {
		// Only Windows ends the other threads as one exits.
		if !cfg!(windows) && !matches!(case, Case::Join) {
			continue;
		}
		let mut process = Command::new(std::env::current_exe().unwrap())
			.args([name.as_str(), "--exact", "--nocapture", "--test-threads=1"])
			.env(CASE, case.name())
			.stdin(Stdio::null())
			.spawn()
			.unwrap();
		let bound = Instant::now() + Duration::from_secs(60);
		let status = loop {
			if let Some(status) = process.try_wait().unwrap() {
				break status;
			}
			if Instant::now() > bound {
				let _ = process.kill();
				let _ = process.wait();
				panic!("{case:?}: the process hung as it exited");
			}
			std::thread::sleep(Duration::from_millis(20));
		};
		assert!(status.success(), "{case:?}: the process ended with {status}");
	}
}

static DROPS: AtomicUsize = AtomicUsize::new(0);

/// A value that is not `Send`, counting its drops.
struct Counted;

impl Drop for Counted {
	fn drop(&mut self) {
		DROPS.fetch_add(1, Ordering::SeqCst);
	}
}

/// Run `case` in this process, which is its own, and exit.
fn child(case: Case) -> ! {
	// This thread's record and kept nodes, as a binding's value makes them.
	let handle = Object::<Unsent<Counted>>::unsent(Counted);
	// SAFETY: a live handle, freed once.
	unsafe { Object::<Unsent<Counted>>::free(handle) };
	assert_eq!(DROPS.load(Ordering::SeqCst), 1, "freed on its own thread, it drops at once");
	if let Case::Join = case {
		join();
	}
	// Another thread making and freeing values, as a binding's would while the process exits.
	std::thread::spawn(|| {
		loop {
			let handle = Object::<u64>::new(0);
			// SAFETY: as above.
			unsafe { Object::<u64>::free(handle) };
		}
	});
	match case {
		Case::Nodes => rt::jam_nodes(),
		Case::Queue => Thread::here().jam(),
		Case::Join => {}
	}
	std::process::exit(0)
}

/// A thread exiting alone gives back the nodes it kept, and drops the value of its that
/// another thread freed.
fn join() {
	let (made, sent) = std::sync::mpsc::channel();
	let (exit, exits) = std::sync::mpsc::channel::<()>();
	let thread = std::thread::spawn(move || {
		let handle = Object::<Unsent<Counted>>::unsent(Counted);
		made.send(handle as usize).unwrap();
		exits.recv().unwrap();
	});
	let handle = sent.recv().unwrap() as *const c_void;
	// SAFETY: a live handle, freed once; its value drops on its own thread.
	unsafe { Object::<Unsent<Counted>>::free(handle) };
	assert_eq!(DROPS.load(Ordering::SeqCst), 1, "its drop waits for its thread");
	let pooled = rt::pooled();
	exit.send(()).unwrap();
	thread.join().unwrap();
	assert_eq!(DROPS.load(Ordering::SeqCst), 2, "its thread dropped it as it exited");
	assert!(rt::pooled() > pooled, "its thread gave back its nodes as it exited");
}
