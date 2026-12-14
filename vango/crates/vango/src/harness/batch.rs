//! Discover with libtest's own filters, then run exact subsets. Only the parent prints
//! Cargo's header, case lines and summary, so concurrent shards never interleave them.

use std::{
	io::{self, Write},
	thread,
	time::{Duration, Instant},
};

use anyhow::{Context, Result};
use vango_cache::Timed;

use super::{
	Launch,
	report::{Case, Verdict},
};

#[derive(Default)]
pub(super) struct Run {
	pub cases: Vec<Case>,
	pub cpu: Duration,
}

impl Run {
	pub fn success(&self) -> bool {
		!self.cases.iter().any(|c| matches!(c.verdict, Verdict::Failed(_)))
	}

	pub fn reason(&self) -> &str {
		self.cases
			.iter()
			.find_map(|c| match &c.verdict {
				Verdict::Failed(why) => why.lines().next(),
				_ => None,
			})
			.unwrap_or("a test failure")
	}
}

fn failure(status: Timed, timeout: Duration) -> Option<String> {
	match status {
		Timed::Expired => Some(format!("timed out after {timeout:?}")),
		Timed::Exited(status) if status.success() => None,
		Timed::Exited(status) => Some(status.to_string()),
	}
}

pub(super) fn whole(launch: &Launch, name: &str) -> Result<Run> {
	let mut command = launch.command();
	command.args(&launch.invocation.args);
	let start = Instant::now();
	let mut stdout = io::stdout().lock();
	let mut written = Ok(());
	let (status, cpu) = vango_cache::timed(command, launch.mounts, launch.timeout, |bytes| {
		if written.is_ok() {
			written = stdout.write_all(bytes);
		}
		false
	})?;
	written?;
	let verdict = failure(status, launch.timeout).map_or(Verdict::Passed, Verdict::Failed);
	Ok(Run {
		cpu,
		cases: vec![Case {
			name: name.into(),
			elapsed: start.elapsed(),
			verdict,
		}],
	})
}

fn list(launch: &Launch, args: &[String], run: &mut Run) -> Result<Vec<String>> {
	let mut command = launch.command();
	command.args(args).arg("--list");
	let mut output = Vec::new();
	let start = Instant::now();
	let (status, cpu) = vango_cache::timed(command, launch.mounts, launch.timeout, |bytes| {
		output.extend_from_slice(bytes);
		false
	})?;
	run.cpu += cpu;
	if let Some(why) = failure(status, launch.timeout) {
		run.cases.push(Case {
			name: "--list".into(),
			elapsed: start.elapsed(),
			verdict: Verdict::Failed(why),
		});
		return Ok(Vec::new());
	}
	let text = std::str::from_utf8(&output)?;
	let mut lines = text.lines();
	let summary = lines.next_back().context("missing libtest listing")?;
	let count = |s: &str| s.split_once(' ')?.0.parse::<usize>().ok();
	let total = summary
		.split_once(", ")
		.and_then(|(tests, benches)| count(tests)?.checked_add(count(benches)?));
	let names = lines
		.filter_map(|l| l.strip_suffix(": test").or_else(|| l.strip_suffix(": benchmark")))
		.map(str::to_owned)
		.collect::<Vec<_>>();
	anyhow::ensure!(total == Some(names.len()), "invalid libtest listing: {text}");
	Ok(names)
}

pub(super) fn shard(launch: &Launch, jobs: usize) -> Result<Run> {
	let args = &launch.invocation.args;
	let mut run = Run::default();
	// Let libtest resolve substring, exact, ignored and skip filters before replacing them
	// with each shard's names. Preserve options whose values would otherwise look like filters.
	let mut flags = Vec::new();
	let mut discovery = Vec::new();
	let mut native = false;
	let mut quiet = false;
	let mut selected = false;
	let mut iter = args.iter();
	while let Some(arg) = iter.next() {
		let key = arg.split('=').next().unwrap();
		let value = if key == arg
			&& matches!(
				key,
				"--skip" | "--color" | "--format" | "--test-threads" | "--logfile" | "--shuffle-seed" | "-Z"
			) {
			Some(iter.next().context("missing libtest option value")?)
		} else {
			None
		};
		selected |= !arg.starts_with('-') || matches!(key, "--skip" | "--ignored" | "--exclude-should-panic");
		let option = std::iter::once(arg).chain(value);
		let setting = arg.split_once('=').map(|(_, v)| v).or(value.map(String::as_str));
		if matches!(key, "--quiet" | "-q") || key == "--format" && setting == Some("terse") {
			quiet = true;
			continue;
		}
		if matches!(key, "--report-time" | "--bench" | "--logfile")
			|| key == "--format" && setting != Some("pretty")
			|| key == "--color" && !matches!(setting, Some("never" | "auto"))
		{
			native = true;
		} else {
			discovery.extend(option.clone().cloned());
		}
		if arg.starts_with('-') && !matches!(key, "--exact" | "--skip" | "--test-threads") {
			flags.extend(option.cloned());
		}
	}
	let names = list(launch, &discovery, &mut run)?;
	if !run.success() {
		return Ok(run);
	}
	// Even an empty harness can have startup and teardown effects. Keep its real
	// output, including the number filtered out, without inventing a JUnit case.
	if names.is_empty() {
		let mut empty = whole(launch, "harness")?;
		empty.cpu += run.cpu;
		if empty.success() {
			empty.cases.clear();
		}
		return Ok(empty);
	}
	let filtered = if !selected {
		0
	} else {
		list(launch, &[], &mut run)?.len().saturating_sub(names.len())
	};
	if !run.success() {
		return Ok(run);
	}
	let start = Instant::now();
	if !native {
		println!(
			"\nrunning {} test{}",
			names.len(),
			if names.len() == 1 { "" } else { "s" }
		);
	}
	// Leave room for the executable and options under CreateProcess's 32K limit.
	let longest = names.iter().map(|name| name.len() + 3).max().unwrap_or(1);
	let width = if native {
		1
	} else {
		names.len().div_ceil(jobs).min(24 * 1024 / longest).max(1)
	};
	let shards: Vec<_> = names.chunks(width).collect();
	for group in shards.chunks(jobs) {
		let parts = thread::scope(|scope| {
			let handles = group
				.iter()
				.map(|chunk| scope.spawn(|| batch(launch, &flags, chunk, native)))
				.collect::<Vec<_>>();
			handles
				.into_iter()
				.map(|h| h.join().expect("test worker panicked"))
				.collect::<Result<Vec<_>>>()
		})?;
		for part in parts {
			run.cpu += part.run.cpu;
			io::stdout().write_all(part.extra.as_bytes())?;
			run.cases.extend(part.run.cases);
		}
	}
	if !native {
		let mut failed = 0;
		let mut ignored = 0;
		for case in &run.cases {
			let status = match &case.verdict {
				Verdict::Passed => "ok",
				Verdict::Ignored => {
					ignored += 1;
					"ignored"
				}
				Verdict::Failed(_) => {
					failed += 1;
					"FAILED"
				}
			};
			if quiet {
				print!(
					"{}",
					match case.verdict {
						Verdict::Passed => '.',
						Verdict::Ignored => 'i',
						Verdict::Failed(_) => 'F',
					}
				);
			} else {
				println!("test {} ... {status}", case.name);
			}
		}
		for case in &run.cases {
			if let Verdict::Failed(why) = &case.verdict {
				println!("\n---- {} stdout ----\n{why}", case.name);
			}
		}
		let passed = run.cases.len() - failed - ignored;
		let result = if failed == 0 { "ok" } else { "FAILED" };
		println!(
			"\ntest result: {result}. {passed} passed; {failed} failed; {ignored} ignored; 0 measured; {filtered} filtered out; finished in {:.2}s\n",
			start.elapsed().as_secs_f64()
		);
	}
	Ok(run)
}

#[derive(Default)]
struct Part {
	run: Run,
	extra: String,
}

fn batch(launch: &Launch, flags: &[String], names: &[String], native: bool) -> Result<Part> {
	let mut part = Part::default();
	let mut remaining = names.to_vec();
	while !remaining.is_empty() {
		let result = attempt(launch, flags, &remaining, native)?;
		part.run.cpu += result.cpu;
		if native {
			part.extra.push_str(&result.extra);
		} else {
			part.extra.push_str(result.extra.split("failures:\n").next().unwrap());
		}
		let done: std::collections::HashSet<_> = result.cases.iter().map(|c| &c.name).collect();
		// A crash or timeout cuts off the rest of the shard. Never rerun a completed case.
		remaining.retain(|n| !done.contains(n));
		for (i, mut case) in result.cases.into_iter().enumerate() {
			// Only diagnose a possible state leak. A solo pass never erases a batch failure.
			if i > 0
				&& result.started
				&& let Verdict::Failed(why) = &mut case.verdict
			{
				let solo = attempt(launch, flags, std::slice::from_ref(&case.name), false)?;
				part.run.cpu += solo.cpu;
				match &solo.cases[0].verdict {
					Verdict::Passed => why.push_str("\npassed alone (possible shared-state leak)"),
					Verdict::Failed(detail) => {
						if !why.contains('\n') {
							why.push_str(&format!("\nfailed alone: {detail}"));
						}
					}
					Verdict::Ignored => {}
				}
			}
			part.run.cases.push(case);
		}
	}
	Ok(part)
}

#[derive(Default)]
struct Attempt {
	cases: Vec<Case>,
	cpu: Duration,
	extra: String,
	line: Vec<u8>,
	started: bool,
	summary: bool,
	active: Option<(String, Instant)>,
}

fn attempt(launch: &Launch, flags: &[String], names: &[String], native: bool) -> Result<Attempt> {
	let mut command = launch.command();
	command.args(flags).args(["--test-threads=1", "--exact"]).args(names);
	let mut a = Attempt::default();
	let start = Instant::now();
	let (status, cpu) = vango_cache::timed(command, launch.mounts, launch.timeout, |bytes| {
		if native {
			a.line.extend_from_slice(bytes);
			false
		} else {
			a.feed(bytes, names)
		}
	})?;
	a.cpu = cpu;
	let why = failure(status, launch.timeout);
	if native {
		a.extra = String::from_utf8_lossy(&a.line).into_owned();
		a.cases.push(Case {
			name: names[0].clone(),
			elapsed: start.elapsed(),
			verdict: why.map_or(Verdict::Passed, Verdict::Failed),
		});
		return Ok(a);
	}
	if let Some((name, since)) = a.active.take() {
		a.cases.push(Case {
			name,
			elapsed: since.elapsed(),
			verdict: Verdict::Failed(why.clone().unwrap_or_else(|| "missing test outcome".into())),
		});
	}
	let completed = a.summary || why.is_none();
	if a.cases.is_empty() {
		let why = why.unwrap_or_else(|| "libtest ran no selected tests".into());
		for name in names {
			a.cases.push(Case {
				name: name.clone(),
				elapsed: start.elapsed(),
				verdict: Verdict::Failed(why.clone()),
			});
		}
	} else if let Some(why) = why
		&& !a.cases.iter().any(|case| matches!(case.verdict, Verdict::Failed(_)))
	{
		a.cases.last_mut().unwrap().verdict = Verdict::Failed(why);
	}
	// Missing lines in a completed run can be test output obscuring a result.
	// Re-executing those tests would duplicate their side effects.
	if completed {
		for name in names {
			if !a.cases.iter().any(|c| c.name == *name) {
				a.cases.push(Case {
					name: name.clone(),
					elapsed: Duration::ZERO,
					verdict: Verdict::Failed("missing test outcome".into()),
				});
			}
		}
	}
	for case in &mut a.cases {
		if let Verdict::Failed(why) = &mut case.verdict
			&& let Some((_, output)) = a.extra.split_once(&format!("---- {} stdout ----\n", case.name))
		{
			let detail = output
				.split("\n---- ")
				.next()
				.unwrap()
				.split("\nfailures:")
				.next()
				.unwrap();
			why.push('\n');
			why.push_str(detail.trim());
		}
	}
	Ok(a)
}

impl Attempt {
	// A flushed "test NAME ... " has no newline until the case ends. Never refresh
	// the deadline merely because a test writes more data to the pipe.
	fn feed(&mut self, bytes: &[u8], names: &[String]) -> bool {
		let mut progress = false;
		for chunk in bytes.split_inclusive(|b| *b == b'\n') {
			self.line.extend_from_slice(chunk);
			if !chunk.ends_with(b"\n") && (self.active.is_some() || !self.line.starts_with(b"test ")) {
				continue;
			}
			let line = String::from_utf8_lossy(&self.line);
			let mut line = line.trim_end_matches(['\r', '\n']);
			if let Some((name, rest)) = line.strip_prefix("test ").and_then(|s| s.split_once(" ... ")) {
				let name = name.strip_suffix(" - should panic").unwrap_or(name);
				if self.active.is_none()
					&& names.iter().any(|n| n == name)
					&& !self.cases.iter().any(|c| c.name == name)
				{
					self.started = true;
					self.active = Some((name.into(), Instant::now()));
					progress = true;
				}
				if self.active.as_ref().is_some_and(|(n, _)| n == name) {
					line = rest;
				}
			}
			if !chunk.ends_with(b"\n") {
				continue;
			}
			if self.active.is_none() && line.starts_with("test result:") {
				self.summary = true;
			}
			// Direct stdout writes (including --nocapture) need not end with a newline.
			let outcome = if line == "ignored" || line.starts_with("ignored, ") {
				Some(("", Verdict::Ignored))
			} else if let Some(prefix) = line.strip_suffix("FAILED") {
				Some((prefix, Verdict::Failed("failed".into())))
			} else {
				line.strip_suffix("ok").map(|prefix| (prefix, Verdict::Passed))
			};
			if let Some((prefix, verdict)) = outcome
				&& let Some((name, since)) = self.active.take()
			{
				if !prefix.is_empty() {
					self.extra.push_str(prefix);
					self.extra.push('\n');
				}
				self.cases.push(Case {
					name,
					elapsed: since.elapsed(),
					verdict,
				});
				progress = true;
			} else if !line.is_empty() && !line.starts_with("running ") && !line.starts_with("test result:") {
				self.extra.push_str(line);
				self.extra.push('\n');
			}
			self.line.clear();
		}
		progress
	}
}
