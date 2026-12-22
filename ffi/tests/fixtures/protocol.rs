//! Random sequences of the ownership protocol's steps, each run against the model in
//! `tests/protocol/model.rs` of what it must return: a driver runs a script through its
//! surface, printing each step's outcome, and the model's transcript must match it.

#[path = "../protocol/model.rs"]
#[allow(dead_code, reason = "the Miri driver reads what writing scripts does not")]
pub mod model;

use std::io::Read;
use std::ops::RangeInclusive;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

pub use model::{Profile, Script};

use super::step::Step;

/// The scripts of `count` seeds from `first`, each `len` random steps long, for a surface
/// of `profile`.
pub fn scripts(first: u64, count: u64, len: usize, profile: Profile) -> Vec<Script> {
	(first..first + count)
		.map(|seed| model::script(seed, len, profile))
		.collect()
}

const NIGHTLY_SLOT: Duration = Duration::from_secs(6 * 60 * 60);
const C_SEEDS: u64 = 20_000;
const GO_SEEDS: u64 = 5_000;
const NIGHTLY_STEPS: usize = 400;
const SEED_ENV: &str = "RUST2_PROTOCOL_SEED";

/// Surfaces whose nightly batches draw new seeds each UTC slot.
#[derive(Clone, Copy)]
pub enum Nightly {
	C,
	Go,
}

impl Nightly {
	fn seeds(self, elapsed: Duration) -> RangeInclusive<u64> {
		let first = elapsed.as_secs() / NIGHTLY_SLOT.as_secs() * (C_SEEDS + GO_SEEDS);
		match self {
			Self::C => first..=first + C_SEEDS - 1,
			Self::Go => first + C_SEEDS..=first + C_SEEDS + GO_SEEDS - 1,
		}
	}

	/// Run the current slot's batch, or execute exactly the requested seed on this driver.
	pub fn check(self, dir: &Path, build: impl FnOnce() -> PathBuf) {
		let (test, profile) = match self {
			Self::C => ("api_protocol_nightly", Profile::C),
			Self::Go => ("api_go_protocol_nightly", Profile::GO),
		};
		let seed = match std::env::var(SEED_ENV) {
			Ok(value) => Some(
				value
					.parse::<u64>()
					.unwrap_or_else(|err| panic!("{SEED_ENV}={value:?} must be a u64: {err}")),
			),
			Err(std::env::VarError::NotPresent) => None,
			Err(err) => panic!("reading {SEED_ENV}: {err}"),
		};
		let (dir, seeds) = if let Some(seed) = seed {
			eprintln!("{test} replays seed {seed}\n{}", replay(test, seed));
			(dir.join("replay"), seed..=seed)
		} else {
			let seeds = self.seeds(SystemTime::now().duration_since(UNIX_EPOCH).unwrap());
			eprintln!(
				"{test} runs seeds {seeds:?}\nTo replay one seed, for example:\n{}",
				replay(test, *seeds.start())
			);
			(dir.to_path_buf(), seeds)
		};
		let exe = build();
		let scripts: Vec<_> = seeds.map(|seed| model::script(seed, NIGHTLY_STEPS, profile)).collect();
		// Reuse a bounded set of filenames as the seeds change each slot.
		let paths = write(&dir, &scripts, |index, _| index);
		let check = || check_each(&scripts, &paths, |_| Command::new(&exe), Some(test));
		if seed.is_some() {
			// An explicit replay must execute even after a pass, to exercise scheduling again.
			check();
		} else {
			verdict(&dir, &paths, &[], &Command::new(&exe), check);
		}
	}
}

fn replay(test: &str, seed: u64) -> String {
	format!(
		"{SEED_ENV}={seed} nix develop --command just ffi test --profile nightly --run-ignored only --test fixtures -- --exact {test}"
	)
}

/// Fail unless `scripts` make every kind of handle and meet every outcome, each status
/// included, so a sampler that stops reaching one fails rather than passing on less.
pub fn covered(scripts: &[Script]) {
	use model::{Kind, Outcome, Status};
	let outcomes: Vec<Outcome> = scripts
		.iter()
		.flat_map(|script| script.steps.iter().map(|step| step.expect))
		.collect();
	for status in [
		Status::Moved,
		Status::Exclusive,
		Status::Borrowed,
		Status::Lent,
		Status::Outlived,
		Status::NotSend,
	] {
		assert!(
			outcomes.contains(&Outcome::Failed(status)),
			"no step fails as {status:?}"
		);
	}
	for outcome in [Outcome::Ok, Outcome::Pending, Outcome::Error] {
		assert!(outcomes.contains(&outcome), "no step returns {outcome:?}");
	}
	assert!(
		outcomes.iter().any(|outcome| matches!(outcome, Outcome::Value(_))),
		"no step returns a value"
	);
	for kind in [
		Kind::Counter,
		Kind::Ledger,
		Kind::Draft,
		Kind::Receipt,
		Kind::Tally,
		Kind::Local,
		Kind::Meters,
		Kind::Meter,
		Kind::PlusLater,
		Kind::BumpLater,
		Kind::LocalLater,
	] {
		assert!(
			scripts.iter().any(|script| script.kinds.contains(&kind)),
			"no script makes a {kind:?}"
		);
	}
}

/// Run each script through `driver`, which takes the script's path as its last argument,
/// in `dir`, failing at the first step whose outcome differs from the model's. The check
/// replays its pass while the driver, the scripts, what the model expects of them, and
/// `reads`, all the driver loads besides its runtime, are unchanged.
pub fn check(dir: &Path, scripts: &[Script], reads: &[&Path], driver: impl Fn(&Path) -> Command) {
	let paths = write(dir, scripts, |_, script| script.seed);
	verdict(dir, &paths, reads, &driver(dir), || {
		check_each(scripts, &paths, driver, None)
	});
}

/// Each script, written in `dir`, by its path there, and the transcripts the model expects of
/// them all, written in `dir/expected.txt`, which a verdict reads besides.
fn write(dir: &Path, scripts: &[Script], file_id: impl Fn(u64, &Script) -> u64) -> Vec<PathBuf> {
	let mut expected = String::new();
	let paths = (0..)
		.zip(scripts)
		.map(|(index, script)| {
			let path = dir.join(format!("script-{}.txt", file_id(index, script)));
			super::step::write(&path, script.text());
			expected += &format!("seed {}\n{}", script.seed, script.transcript());
			path
		})
		.collect();
	super::step::write(&dir.join("expected.txt"), expected);
	paths
}

/// Runs `check` over the scripts at `paths` in `dir` as `cmd` runs them, unless it passed last
/// with the same driver, scripts, transcripts, and `reads`. Their outcome depends on how the
/// driver's threads are scheduled, so the nightly reruns it.
fn verdict(dir: &Path, paths: &[PathBuf], reads: &[&Path], cmd: &Command, check: impl FnOnce()) {
	let expected = dir.join("expected.txt");
	let reads: Vec<&Path> = reads
		.iter()
		.copied()
		.chain(paths.iter().map(PathBuf::as_path))
		.chain([expected.as_path()])
		.collect();
	let stamp = super::step::stamp(dir);
	let step = Step {
		tests: &crate::TESTS,
		stamp: &stamp,
		reads: &reads,
		writes: &[],
	}
	.scheduled();
	step.check(cmd, check);
}

fn check_each(scripts: &[Script], paths: &[PathBuf], driver: impl Fn(&Path) -> Command, nightly: Option<&str>) {
	for (script, path) in scripts.iter().zip(paths) {
		let replay = || {
			nightly.map_or_else(String::new, |test| {
				format!("\nReplay with:\n{}", replay(test, script.seed))
			})
		};
		let output = within(driver(path).arg(path), || format!("{}{}", path.display(), replay()));
		let stdout = String::from_utf8_lossy(&output.stdout);
		if output.status.success() && stdout == script.transcript() {
			continue;
		}
		let why = match stdout == script.transcript() {
			true => format!(": every line matches, but the driver exited with {}", output.status),
			false => difference(script, &stdout),
		};
		panic!(
			"script {} ({}) differs from the model{why}{}\nstderr:\n{}",
			script.seed,
			path.display(),
			replay(),
			String::from_utf8_lossy(&output.stderr),
		);
	}
}

/// How long one driver process may run: far longer than any batch takes, so only a step
/// that never returns, such as a future whose wake was lost, reaches it.
const DEADLINE: Duration = Duration::from_secs(20 * 60);

/// `cmd`'s output once it exits, killing it past [`DEADLINE`] and failing with `what`, the
/// scripts it was running.
fn within(cmd: &mut Command, what: impl Fn() -> String) -> Output {
	// Its own process group, so the deadline ends what it starts too, such as the JVM the
	// `kotlin` launcher runs, which would otherwise hold its pipes open.
	#[cfg(unix)]
	std::os::unix::process::CommandExt::process_group(cmd, 0);
	let mut child = cmd
		.stdout(Stdio::piped())
		.stderr(Stdio::piped())
		.spawn()
		.unwrap_or_else(|err| panic!("running {cmd:?}: {err}\n{}", what()));
	// Read both pipes as the child writes, so neither fills and stalls it.
	let read = |pipe: Option<Box<dyn Read + Send>>| {
		std::thread::spawn(move || {
			let mut bytes = Vec::new();
			pipe.unwrap().read_to_end(&mut bytes).unwrap();
			bytes
		})
	};
	let stdout = read(child.stdout.take().map(|pipe| Box::new(pipe) as _));
	let stderr = read(child.stderr.take().map(|pipe| Box::new(pipe) as _));
	let start = Instant::now();
	let mut wait = Duration::from_millis(1);
	let status = loop {
		if let Some(status) = child.try_wait().unwrap() {
			break status;
		}
		if start.elapsed() > DEADLINE {
			#[cfg(unix)]
			let _ = Command::new("kill")
				.args(["-KILL", "--", &format!("-{}", child.id())])
				.status();
			let _ = child.kill();
			let _ = child.wait();
			let stderr = stderr.join().unwrap();
			panic!(
				"driver never finished within {DEADLINE:?} running {}\nstderr:\n{}",
				what(),
				String::from_utf8_lossy(&stderr)
			);
		}
		std::thread::sleep(wait);
		wait = (wait * 2).min(Duration::from_millis(50));
	};
	Output {
		status,
		stdout: stdout.join().unwrap(),
		stderr: stderr.join().unwrap(),
	}
}

/// Scripts per process of [`check_all`]'s driver at most.
const BATCH: usize = 500;

/// The characters a batch's paths may take on the driver's command line: Windows bounds a
/// whole command line at 32,767, which 500 absolute paths overrun, while elsewhere `BATCH`
/// stays far within the limit.
const ARGS: usize = if cfg!(windows) { 24 * 1024 } else { usize::MAX };

/// `paths` split into [`check_all`]'s batches, each within [`BATCH`] and [`ARGS`].
#[allow(
	clippy::absurd_extreme_comparisons,
	reason = "`ARGS` is `usize::MAX` off Windows, where only `BATCH` bounds a batch"
)]
fn batches(paths: &[PathBuf]) -> Vec<std::ops::Range<usize>> {
	let mut batches = Vec::new();
	let (mut start, mut chars) = (0, 0);
	for (i, path) in paths.iter().enumerate() {
		// Its quotes and the space before it besides.
		let len = path.as_os_str().len() + 3;
		if i > start && (i - start == BATCH || chars + len > ARGS) {
			batches.push(start..i);
			(start, chars) = (i, 0);
		}
		chars += len;
	}
	if start < paths.len() {
		batches.push(start..paths.len());
	}
	batches
}

/// Run every script through processes of `driver`, a batch each, which run in `dir` and take
/// each script's file name there as an argument, or its path where the driver sets its own
/// directory, and write its outcomes to that path with `.out` added, as a driver whose
/// startup costs more than a script does: the model's transcript must match each. The
/// check replays its pass as [`check`] does.
pub fn check_all(dir: &Path, scripts: &[Script], reads: &[&Path], driver: impl Fn() -> Command) {
	let paths = write(dir, scripts, |_, script| script.seed);
	verdict(dir, &paths, reads, &driver(), || {
		check_batches(dir, scripts, &paths, driver)
	});
}

fn check_batches(dir: &Path, scripts: &[Script], paths: &[PathBuf], driver: impl Fn() -> Command) {
	for range in batches(paths) {
		let (batch, paths) = (&scripts[range.clone()], &paths[range]);
		for path in paths {
			let _ = std::fs::remove_file(out(path));
		}
		let mut cmd = driver();
		// A driver that runs in a directory of its own, as Node's and the web's do, takes
		// the scripts' paths.
		match cmd.get_current_dir() {
			Some(_) => cmd.args(paths),
			None => cmd
				.current_dir(dir)
				.args(paths.iter().map(|path| path.file_name().unwrap())),
		};
		let output = within(&mut cmd, || {
			format!("the {} scripts from {}", paths.len(), paths[0].display())
		});
		let stderr = String::from_utf8_lossy(&output.stderr);
		for (script, path) in batch.iter().zip(paths) {
			let got = std::fs::read_to_string(out(path)).unwrap_or_default();
			if got == script.transcript() {
				continue;
			}
			panic!(
				"script {} ({}) differs from the model{}\nstderr:\n{stderr}",
				script.seed,
				path.display(),
				difference(script, &got),
			);
		}
		assert!(output.status.success(), "the driver failed:\n{stderr}");
	}
}

/// Where [`check_all`]'s driver writes a script's outcomes.
fn out(script: &Path) -> std::path::PathBuf {
	let mut path = script.as_os_str().to_owned();
	path.push(".out");
	path.into()
}

/// Where a driver's output first parts from the model's, with the steps leading there.
fn difference(script: &Script, stdout: &str) -> String {
	let expected = script.transcript();
	let mut got = stdout.lines();
	for (i, want) in expected.lines().enumerate() {
		let line = got.next();
		if line == Some(want) {
			continue;
		}
		let step = script
			.steps
			.get(i)
			.map_or("the waker's counts".to_string(), |step| step.line());
		let from = i.saturating_sub(12);
		let context: Vec<String> = script.steps[from..i.min(script.steps.len())]
			.iter()
			.map(|step| format!("  {} -> {}", step.line(), step.expect.line()))
			.collect();
		return format!(
			" at step {i}, `{step}`: the model says {want}, the driver {}\nsteps before it:\n{}",
			line.unwrap_or("nothing"),
			context.join("\n")
		);
	}
	match got.next() {
		Some(line) => format!(": the driver printed more, from `{line}`"),
		None => ": every line matches, but not the last line's end".to_string(),
	}
}

/// Each profile's scripts keep to it: no worker steps, failed checks, frees, drops, polls,
/// awaits, or drains where it has none, locals on a home where it says, and each future
/// awaited in the next step where none pends. Of the profiles its flags make, a fixed
/// sample, each with a script of its own seed.
#[test]
fn protocol_profiles() {
	use model::{Op, Outcome, Status};
	for seed in 0..4096u64 {
		// Fibonacci hashing spreads consecutive seeds over the flags' bits.
		let bits = seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) >> 43;
		let on = |bit: u16| bits & 1 << bit != 0;
		let profile = Profile {
			threads: on(0),
			homes: on(1),
			homed: on(2),
			frees: on(3),
			polls: on(4),
			failures: on(5),
			settles: on(6),
			cancels: on(7),
			lazy: on(8),
			drops: on(9),
			closes: on(10),
			moves_close: on(11),
			borrowck: on(12),
			consumes: on(13),
			pooled: on(14),
			drain: on(15),
			borrowed_refs: on(16),
			keeps_lenders: on(19),
			pending: match bits >> 17 & 3 {
				0 => 0,
				1 => 1,
				_ => usize::MAX,
			},
		};
		if (profile.lazy && profile.polls)
			|| !(profile.frees || profile.drops)
			|| (profile.polls && profile.pending == 0)
			|| (profile.lazy && !(profile.borrowck && profile.failures))
			|| !(profile.failures || profile.drain || !profile.threads)
		{
			continue;
		}
		for script in scripts(seed, 1, 100, profile) {
			for (i, step) in script.steps.iter().enumerate() {
				let line = format!("script {}: {} -> {}", script.seed, step.line(), step.expect.line());
				assert!(profile.threads || step.thread == 0, "{profile:?}: {line}");
				assert!(
					profile.failures || !matches!(step.expect, Outcome::Failed(_)),
					"{profile:?}: {line}"
				);
				assert!(
					profile.borrowck || step.expect != Outcome::Failed(Status::Moved),
					"{profile:?}: {line}"
				);
				match step.op {
					Op::Free(h) => assert!(
						profile.frees || (profile.cancels && script.kinds[h].future()),
						"{profile:?}: {line}"
					),
					Op::Drop(_) => assert!(profile.drops, "{profile:?}: {line}"),
					Op::Poll(_) => assert!(profile.polls, "{profile:?}: {line}"),
					Op::Await(_) => assert!(!profile.polls, "{profile:?}: {line}"),
					Op::Drain => assert!(profile.drain, "{profile:?}: {line}"),
					Op::LocalNew(_, homed) => assert!(
						if profile.homed { homed } else { profile.homes || !homed },
						"{profile:?}: {line}"
					),
					_ => {}
				}
				// A future where none pends is awaited in the next step, on its thread.
				if let Some(f) = step.op.made()
					&& script.kinds.get(f).is_some_and(|kind| kind.future())
					&& step.expect == Outcome::Ok
					&& profile.pending == 0
				{
					let next = &script.steps[i + 1];
					assert!(
						next.op == Op::Await(f) && next.thread == step.thread,
						"{profile:?}: {line}"
					);
				}
			}
		}
	}
}
