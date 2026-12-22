//! Discover with libtest's own filters, then run exact subsets. Only the parent prints
//! Cargo's header, case lines and summary, so concurrent shards never interleave them.

use std::{
	collections::{HashMap, HashSet},
	io::{self, Read, Seek, Write},
	sync::OnceLock,
	time::{Duration, Instant},
};

mod events;
mod listing;
#[cfg(test)]
mod test;

use anyhow::{Context, Result};
use vango_cache::{Capture, TestTrace, Timed};

use super::{
	Launch,
	affected::{Coverage, Destination, Selection as Affected},
	report::{Case, Verdict},
};

#[derive(Default, serde::Serialize, serde::Deserialize)]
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

// Warnings never report progress or move the hard deadline.
fn warning<'a>(launch: &'a Launch, name: &'a str) -> impl FnMut() -> io::Result<bool> + 'a {
	let start = Instant::now();
	let mut warned = false;
	move || {
		if !warned && start.elapsed() >= launch.slow_timeout {
			eprintln!("SLOW [{:?}] {} {name}", launch.slow_timeout, launch.label);
			warned = true;
		}
		Ok(false)
	}
}

pub(super) fn whole(launch: &Launch, args: &[String], name: Option<&str>, stdout: &mut Vec<u8>) -> Result<Run> {
	let start = Instant::now();
	let mut cpu = Duration::ZERO;
	let mut retries = 0;
	let verdict = loop {
		let batch = tempfile::tempdir()?;
		let mut command = launch.command(batch.path())?;
		command.args(args);
		let mut slow = warning(launch, name.unwrap_or_default());
		let capture = Capture {
			stdout,
			progress: name.map(|_| &mut slow as &mut dyn FnMut() -> io::Result<bool>),
		};
		let (status, used) = launch.execute(command, batch.path(), Some(capture), None)?;
		cpu += used;
		let Some(reason) = failure(status, launch.timeout) else {
			if name.is_none() {
				return Ok(Run { cpu, ..Run::default() });
			}
			if retries > 0 {
				eprintln!("FLAKY {} passed on retry {retries}", launch.label);
			}
			break Verdict::Passed;
		};
		if name.is_none() || retries == launch.retries {
			break Verdict::Failed(reason);
		}
		retries += 1;
		eprintln!("RETRY {retries}/{} {}", launch.retries, launch.label);
	};
	Ok(Run {
		cpu,
		cases: vec![Case {
			should_panic: false,
			name: name.unwrap_or("harness").into(),
			elapsed: start.elapsed(),
			verdict,
		}],
	})
}

fn event_stream(
	launch: &Launch,
	batch: &std::path::Path,
	command: &mut std::process::Command,
) -> Result<tempfile::NamedTempFile> {
	let dir = if launch.workspace.is_some() {
		batch.join("tmp")
	} else {
		batch.to_owned()
	};
	let stream = tempfile::NamedTempFile::new_in(dir)?;
	let path = stream.path();
	#[cfg(unix)]
	let guest = if launch.workspace.is_some() {
		launch.target_tmp.join(path.file_name().unwrap())
	} else {
		path.to_owned()
	};
	#[cfg(not(unix))]
	let guest = path;
	command.env("VANGO_EVENTS", guest);
	Ok(stream)
}

fn snapshot(launch: &Launch, args: &[String], run: &mut Run, adapted: bool) -> Result<Vec<u8>> {
	let batch = tempfile::tempdir()?;
	let mut command = launch.command(batch.path())?;
	let stream = if adapted {
		command.args(args);
		Some(event_stream(launch, batch.path(), &mut command)?)
	} else {
		command.arg("--list").args(args);
		None
	};
	let mut output = Vec::new();
	let start = Instant::now();
	let (status, cpu) = launch.execute(
		command,
		batch.path(),
		Some(Capture {
			stdout: &mut output,
			progress: None,
		}),
		None,
	)?;
	run.cpu += cpu;
	if let Some(why) = failure(status, launch.timeout) {
		run.cases.push(Case {
			should_panic: false,
			name: "--list".into(),
			elapsed: start.elapsed(),
			verdict: Verdict::Failed(why),
		});
		return Ok(Vec::new());
	}
	match stream {
		Some(file) => Ok(std::fs::read(file.path())?),
		None => Ok(output),
	}
}

fn list(launch: &Launch, args: &[String], run: &mut Run) -> Result<Vec<String>> {
	let output = snapshot(launch, args, run, false)?;
	if !run.success() {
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

pub(super) struct Plan {
	names: Vec<String>,
	flags: Vec<String>,
	width: usize,
	native: bool,
	quiet: bool,
	filtered: usize,
	logfile: Option<std::path::PathBuf>,
	start: Instant,
	parts: Vec<OnceLock<(Result<Part>, Duration)>>,
}

pub(super) fn discover(
	launch: &mut Launch,
	jobs: usize,
	run: &mut Run,
	stdout: &mut Vec<u8>,
	selection: &super::filter::Selection,
) -> Result<Option<Plan>> {
	let args = &launch.invocation.args;

	// Preserve options whose values would otherwise look like filters.
	let mut flags = Vec::new();
	let mut discovery = Vec::new();
	let mut unfiltered = Vec::new();
	let mut native = !launch.adapted;
	let mut run_ignored = false;
	let mut uncaptured = launch
		.environment
		.get(std::ffi::OsStr::new("RUST_TEST_NOCAPTURE"))
		.is_some_and(|v| v != "0");
	let mut logfile = None;
	let mut quiet = false;
	let mut output_format = None;
	let mut filters = Vec::new();
	let mut skips = Vec::new();
	let mut exact = false;
	let mut special = false;
	let mut listing = false;
	let mut iter = args.iter();

	while let Some(arg) = iter.next() {
		if arg == "--list" {
			listing = true;
			continue;
		}
		if arg == "--" {
			special = true;
			discovery.push(arg.clone());
			discovery.extend(iter.cloned());
			break;
		}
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
		run_ignored |= matches!(key, "--ignored" | "--include-ignored");
		uncaptured |= matches!(key, "--nocapture" | "--no-capture");
		exact |= key == "--exact";
		special |= matches!(key, "--ignored" | "--exclude-should-panic");
		let option = std::iter::once(arg).chain(value);
		let setting = arg.split_once('=').map(|(_, v)| v).or(value.map(String::as_str));
		if key == "--format" {
			output_format = setting;
		}
		if key == "--skip" {
			skips.push(setting.context("missing skip filter")?);
		} else if !arg.starts_with('-') {
			filters.push(arg.as_str());
		}
		if key == "--logfile" {
			anyhow::ensure!(logfile.is_none(), "option logfile given more than once");
			logfile = Some(launch.invocation.cwd.join(setting.context("missing logfile path")?));
			continue;
		}
		if matches!(key, "--quiet" | "-q") || key == "--format" && setting == Some("terse") {
			quiet = true;
			if !launch.adapted {
				flags.extend(option.cloned());
			}
			continue;
		}
		if matches!(key, "--report-time" | "--bench")
			|| key == "--format" && setting != Some("pretty")
			|| key == "--color" && !matches!(setting, Some("never" | "auto"))
		{
			native = true;
		} else {
			discovery.extend(option.clone().cloned());
			if arg.starts_with('-') && key != "--skip" {
				unfiltered.extend(option.clone().cloned());
			}
		}
		if arg.starts_with('-') && !matches!(key, "--exact" | "--skip" | "--test-threads") {
			flags.extend(option.cloned());
		}
	}
	if listing && selection.active() {
		let format = match output_format {
			Some("json") => listing::Format::Json,
			Some("terse") => listing::Format::Terse,
			None if quiet => listing::Format::Terse,
			_ => listing::Format::Pretty,
		};
		let records = if launch.adapted {
			let bytes = snapshot(launch, args, run, true)?;
			if !run.success() {
				return Ok(None);
			}
			listing::decode(&bytes)?
		} else {
			let inventory = list(launch, &discovery, run)?;
			if !run.success() {
				return Ok(None);
			}
			let ignored = list(launch, &["--ignored".into()], run)?.into_iter().collect();
			if !run.success() {
				return Ok(None);
			}
			let mut output = Vec::new();
			// Stock libtest writes every discovered case to --logfile before Vango
			// applies its selection. Keep discovery side-effect free, then publish
			// only the selected records below.
			let mut stock_args = args.to_vec();
			let mut i = 0;
			while i < stock_args.len() {
				if stock_args[i] == "--logfile" {
					stock_args.drain(i..=i + 1);
				} else if stock_args[i].starts_with("--logfile=") {
					stock_args.remove(i);
				} else {
					i += 1;
				}
			}
			let result = whole(launch, &stock_args, None, &mut output)?;
			run.cpu += result.cpu;
			run.cases.extend(result.cases);
			if !run.success() {
				return Ok(None);
			}
			listing::stock(&output, &inventory, &ignored, format)?
		};
		listing::publish(records, selection, run_ignored, format, stdout)?;
		return Ok(None);
	}
	// A plain listing contains the total as well as all names. Resolve ordinary
	// name filters against that one snapshot. Only libtest knows panic/ignore metadata.
	let mut names = list(launch, if special || native { &discovery } else { &unfiltered }, run)?;
	if !run.success() {
		return Ok(None);
	}
	let total = if special && !native {
		list(launch, &[], run)?.len()
	} else {
		names.len()
	};
	if !run.success() {
		return Ok(None);
	}
	if !special && !native {
		names.retain(|name| {
			let matches = |filter: &&str| if exact { name == *filter } else { name.contains(*filter) };
			(filters.is_empty() || filters.iter().any(matches)) && !skips.iter().any(matches)
		});
	}
	// Validate the complete inventory before nextest restricts it. Intersect
	// afterwards so affected edits never change a case's partition.
	if let Some(Coverage::Select(Affected { cases, .. })) = &launch.coverage
		&& (names.len() != cases.len() || names.iter().any(|n| !cases.contains(n)))
	{
		eprintln!("vango: affected: unfiltered: libtest listing changed");
		launch.coverage = None;
	}
	if selection.active() {
		let ignored: HashSet<_> = list(launch, &["--ignored".into()], run)?.into_iter().collect();
		if !run.success() {
			return Ok(None);
		}
		if !run_ignored {
			names.retain(|n| !ignored.contains(n));
		}
		selection.apply(&mut names, &ignored);
	}
	// Preserve constructor output and the native empty-suite summary. Once
	// Vango has applied a filterset or partition, replaying the original
	// command here would accidentally execute the excluded cases.
	if names.is_empty() && !selection.active() && logfile.is_none() {
		let mut empty = whole(launch, args, None, stdout)?;
		empty.cpu += run.cpu;
		*run = empty;
		return Ok(None);
	}
	let indexing = matches!(launch.coverage, Some(Coverage::Record { .. }));
	match &launch.coverage {
		Some(Coverage::Record {
			program, destination, ..
		}) => {
			launch.invocation.program.clone_from(program);
			launch.environment.remove(std::ffi::OsStr::new(crate::link::TEST_ID));
			anyhow::ensure!(
				list(launch, &discovery, run)? == names && run.success(),
				"paired libtest listing changed"
			);
			if let Destination::Dirty(selection) = destination {
				anyhow::ensure!(
					names.len() == selection.cases.len() && names.iter().all(|n| selection.cases.contains(n)),
					"dirty libtest listing changed"
				);
				names.retain(|n| selection.selected.contains(n));
			}
		}
		Some(Coverage::Select(Affected { selected, .. })) => {
			let requested = names.len();
			names.retain(|n| selected.contains(n));
			if names.len() != requested {
				launch.verdict = None;
			}
			eprintln!("vango: affected: selected {} of {requested} tests", names.len());
		}
		None => {}
	}
	let filtered = total.saturating_sub(names.len());
	// Leave room for the executable and options under CreateProcess's 32K limit.
	let longest = names.iter().map(|name| name.len() + 3).max().unwrap_or(1);
	let width = if indexing || native || uncaptured {
		1
	} else {
		names.len().div_ceil(jobs).min(24 * 1024 / longest).max(1)
	};
	let parts = names.chunks(width).map(|_| OnceLock::new()).collect();
	Ok(Some(Plan {
		names,
		flags,
		width,
		native,
		quiet,
		filtered,
		logfile,
		start: Instant::now(),
		parts,
	}))
}

impl Plan {
	pub fn len(&self) -> usize {
		self.parts.len()
	}

	pub fn execute(&self, launch: &Launch, index: usize) -> Option<bool> {
		let start = index * self.width;
		let names = &self.names[start..self.names.len().min(start + self.width)];
		let part = batch(launch, &self.flags, names, self.native);
		let success = part.as_ref().ok().map(|part| part.run.success());
		self.parts[index]
			.set((part, self.start.elapsed()))
			.unwrap_or_else(|_| unreachable!());
		success
	}

	pub fn report(mut self, mut run: Run, coverage: Option<&Coverage>, published: &mut usize) -> Result<Run> {
		// A supervisor error cancels unstarted shards; propagate that error
		// before requiring a complete set of libtest records.
		for slot in &mut self.parts {
			if slot.get().is_some_and(|(part, _)| part.is_err()) {
				slot.take().unwrap().0?;
			}
		}
		let Self {
			native,
			quiet,
			names,
			filtered,
			logfile,
			parts,
			..
		} = self;
		if !native {
			println!(
				"\nrunning {} test{}",
				names.len(),
				if names.len() == 1 { "" } else { "s" }
			);
		}
		// libtest truncates --logfile on open. Publish primary attempts in shard
		// order through a single handle, omitting diagnostic reruns.
		let mut logfile = logfile.map(std::fs::File::create).transpose()?;
		let mut elapsed = Duration::ZERO;
		for part in parts {
			let (result, duration) = part.into_inner().expect("completed shard");
			elapsed = elapsed.max(duration);
			let part = result?;
			if let Some(file) = &mut logfile {
				for case in &part.run.cases {
					if let Some(bytes) = part.records.get(&case.name) {
						file.write_all(bytes)?;
					}
				}
			}
			run.cpu += part.run.cpu;
			io::stdout().write_all(part.extra.as_bytes())?;
			run.cases.extend(part.run.cases);
		}
		if run.success()
			&& let Some(c) = coverage
			&& c.save(&names)?
		{
			*published += 1;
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
					let label = if case.should_panic { " - should panic" } else { "" };
					println!("test {}{label} ... {status}", case.name);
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
				elapsed.as_secs_f64()
			);
		}
		Ok(run)
	}
}

#[derive(Default, serde::Serialize, serde::Deserialize)]
pub(super) struct Part {
	pub(super) run: Run,
	extra: String,
	records: HashMap<String, Vec<u8>>,
}

fn batch(launch: &Launch, flags: &[String], names: &[String], native: bool) -> Result<Part> {
	let mut part = Part::default();
	let mut remaining = names.to_vec();
	while !remaining.is_empty() {
		let (result, interruption) = attempt(launch, flags, &remaining, native)?;
		part.records.extend(result.records);
		part.run.cpu += result.run.cpu;
		part.extra.push_str(&result.extra);
		let done: HashSet<_> = result.run.cases.iter().map(|c| &c.name).collect();
		remaining.retain(|n| !done.contains(n));
		for (i, mut case) in result.run.cases.into_iter().enumerate() {
			if matches!(case.verdict, Verdict::Failed(_)) {
				let diagnostic = i > 0 && launch.retries == 0;
				for retry in 0..launch.retries.max(u32::from(diagnostic)) {
					if !diagnostic {
						eprintln!("RETRY {}/{} {} {}", retry + 1, launch.retries, launch.label, case.name);
					}
					let (mut solo, interruption) = attempt(launch, flags, std::slice::from_ref(&case.name), native)?;
					part.run.cpu += solo.run.cpu;
					if let Some(failure) = interruption {
						part.run.cases.push(failure);
						break;
					}
					let next = solo.run.cases.remove(0);
					if diagnostic {
						if let Verdict::Failed(why) = &mut case.verdict {
							match next.verdict {
								Verdict::Passed => why.push_str("\npassed alone (possible shared-state leak)"),
								Verdict::Failed(detail) if !why.contains('\n') => {
									why.push_str(&format!("\nfailed alone: {detail}"))
								}
								_ => {}
							}
						}
					} else {
						part.extra.push_str(&solo.extra);
						part.records.remove(&case.name);
						part.records.extend(solo.records);
						case.elapsed += next.elapsed;
						case.verdict = next.verdict;
						if matches!(case.verdict, Verdict::Passed) {
							eprintln!("FLAKY {} {} passed on retry {}", launch.label, case.name, retry + 1);
							break;
						}
					}
				}
			}
			part.run.cases.push(case);
		}
		if let Some(mut case) = interruption {
			// No case was active. An unassigned process failure must
			// survive even when every unconfirmed test succeeds alone.
			if !remaining.is_empty() {
				let mut passed = true;
				for name in remaining.drain(..) {
					let solo = batch(launch, flags, std::slice::from_ref(&name), native)?;
					part.run.cpu += solo.run.cpu;
					passed &= solo.run.success();
					part.extra.push_str(&solo.extra);
					part.run.cases.extend(solo.run.cases);
				}
				if passed && let Verdict::Failed(why) = &mut case.verdict {
					why.push_str("\nunconfirmed tests passed alone");
				}
			}
			part.run.cases.push(case);
		}
	}
	Ok(part)
}

fn attempt(launch: &Launch, flags: &[String], names: &[String], native: bool) -> Result<(Part, Option<Case>)> {
	let batch = tempfile::tempdir()?;
	let mut command = launch.command(batch.path())?;
	command.args(flags).args(["--test-threads=1", "--exact"]).args(names);
	let indexing = matches!(launch.coverage, Some(Coverage::Record { .. }));
	if indexing {
		command.env("VANGO_COVERAGE", batch.path().join("tmp/coverage"));
	}
	if !launch.adapted {
		return Ok((isolated(launch, command, batch.path(), &names[0])?, None));
	}
	let cache = launch
		.verdict
		.as_ref()
		.filter(|_| !native && launch.retries == 0)
		.map(|v| v.key(launch, names).map(|key| key.map(|key| (v, key))))
		.transpose()?
		.flatten();
	if let Some((target, key)) = cache
		&& let Some(bytes) = target.fetch(launch, key, batch.path())?
	{
		let mut part: Part = serde_json::from_slice(&bytes)?;
		anyhow::ensure!(
			part.run.success()
				&& part.run.cases.len() == names.len()
				&& names.iter().all(|n| part.records.contains_key(n)),
			"invalid cached test verdict"
		);
		part.run.cpu = Duration::ZERO;
		return Ok((part, None));
	}
	let started = std::time::SystemTime::now();
	let mut reads = None;
	let stream = event_stream(launch, batch.path(), &mut command)?;
	if native {
		command.env("VANGO_NATIVE_FORMAT", "1");
	}
	let mut log = events::Events::new(stream.reopen()?, names);
	let mut stderr = tempfile::tempfile()?;
	command.stderr(stderr.try_clone()?);
	let mut raw = Vec::new();
	let result = launch.execute(
		command,
		batch.path(),
		Some(Capture {
			stdout: &mut raw,
			progress: Some(&mut || log.observe(&launch.label, launch.slow_timeout)),
		}),
		if indexing {
			Some(TestTrace::Coverage(&mut reads))
		} else {
			cache.map(|_| TestTrace::Verdict(&mut reads))
		},
	);
	// Replay even when interrupted. A broken stderr must not mask cancellation.
	stderr.rewind()?;
	let replay = io::copy(&mut stderr, &mut *launch.stderr.lock().unwrap());
	let (status, cpu) = result?;
	let stderr_bytes = replay?;
	if matches!(status, Timed::Exited(_)) {
		// Exit can win the wakeup before we see the last write. Expiry,
		// in contrast, already took a final snapshot before killing the tree.
		log.observe(&launch.label, launch.slow_timeout)?;
	}
	let mut part = log.part;
	part.run.cpu = cpu;

	let mut interruption = None;
	let success = part.run.success();
	let cases = &mut part.run.cases;
	if !log.missing.is_empty() {
		let detail = match (failure(status, launch.timeout), cases.last()) {
			(Some(why), Some(last)) => format!(
				"{why} before the next completion (last confirmed completion: {})",
				last.name
			),
			(Some(why), None) => format!("{why} before the first completion"),
			(None, _) => "process exited before libtest finished".into(),
		};
		let failure = |name| Case {
			name,
			should_panic: false,
			elapsed: log.since.elapsed(),
			verdict: Verdict::Failed(detail),
		};
		match log.active.or_else(|| (names.len() == 1).then(|| names[0].as_str())) {
			Some(name) => cases.push(failure(name.to_owned())),
			None => interruption = Some(failure("batch interruption".into())),
		}
	} else if (matches!(status, Timed::Expired) || success)
		&& let Some(why) = failure(status, launch.timeout)
	{
		let last = cases.last_mut().unwrap();
		let mut detail = format!("{why} during teardown (last confirmed completion: {})", last.name);
		if names.len() > 1 {
			// Retrying the last case cannot establish that the batch tore down cleanly.
			interruption = Some(Case {
				name: "batch teardown".into(),
				should_panic: false,
				elapsed: log.since.elapsed(),
				verdict: Verdict::Failed(detail),
			});
		} else {
			if let Verdict::Failed(prior) = &last.verdict {
				detail.push_str(&format!("\n{prior}"));
			}
			last.verdict = Verdict::Failed(detail);
		}
	}
	let transcript = String::from_utf8_lossy(&raw);
	if native && let Some(Verdict::Failed(detail)) = cases.first_mut().map(|case| &mut case.verdict) {
		detail.push_str(&transcript);
	}
	part.extra.push_str(&transcript);
	if !part.extra.is_empty() && !part.extra.ends_with('\n') {
		part.extra.push('\n');
	}
	if indexing && part.run.success() && interruption.is_none() {
		launch
			.coverage
			.as_ref()
			.unwrap()
			.record(launch, batch.path(), reads, started, &part)?;
	} else if interruption.is_none()
		&& stderr_bytes == 0
		&& part.run.success()
		&& part.extra.trim().is_empty()
		&& let Some((target, key)) = cache
		&& let Some(reads) = reads
		&& let Err(error) = target.store(launch, key, batch.path(), reads, started, &part)
	{
		super::verdict::write_error(target.outputs.cache.clients.as_deref(), error, io::stderr())?;
	}
	Ok((part, interruption))
}

// When the toolchain lacks a supported adapter, never share a process or
// renew a deadline from stdout. Require exit success AND a complete footer.
fn isolated(launch: &Launch, command: std::process::Command, dir: &std::path::Path, name: &str) -> Result<Part> {
	let mut raw = vec![];
	let mut reads = None;
	let started = std::time::SystemTime::now();
	let start = Instant::now();
	let (status, cpu) = launch.execute(
		command,
		dir,
		Some(Capture {
			stdout: &mut raw,
			progress: Some(&mut warning(launch, name)),
		}),
		matches!(launch.coverage, Some(Coverage::Record { .. })).then_some(TestTrace::Coverage(&mut reads)),
	)?;
	let text = String::from_utf8_lossy(&raw);
	let verdict = if let Some(why) = failure(status, launch.timeout) {
		Verdict::Failed(format!("{why}\n{text}"))
	} else {
		completion(text.trim_end()).unwrap_or_else(|| Verdict::Failed("process exited before libtest finished".into()))
	};
	let record = match verdict {
		Verdict::Passed => "ok",
		Verdict::Ignored => "ignored",
		Verdict::Failed(_) => "failed",
	};
	let part = Part {
		run: Run {
			cpu,
			cases: vec![Case {
				name: name.into(),
				should_panic: false,
				elapsed: start.elapsed(),
				verdict,
			}],
		},
		extra: text.into_owned(),
		records: HashMap::from([(name.into(), format!("{record} {name}\n").into_bytes())]),
	};
	if part.run.success()
		&& let Some(c) = &launch.coverage
	{
		c.record(launch, dir, reads, started, &part)?;
	}
	Ok(part)
}

// Only a successful one-case process gets here. The counts, unlike the
// status word, are outside libtest's terminal-specific color sequences.
fn completion(output: &str) -> Option<Verdict> {
	let footer = output.lines().next_back()?;
	let (passed, ignored, measured) = if let Some(summary) = footer.strip_prefix("test result: ") {
		let (status, counts) = summary.split_once(". ")?;
		if !status.contains("ok") {
			return None;
		}
		let mut counts = counts.split("; ");
		let mut count = |suffix: &str| counts.next()?.strip_suffix(suffix)?.parse::<u64>().ok();
		let passed = count(" passed")?;
		if count(" failed")? != 0 {
			return None;
		}
		(passed, count(" ignored")?, count(" measured")?)
	} else if output.ends_with("</testsuite></testsuites>") {
		let suite = output.rsplit_once("<testsuite ")?.1.split_once('>')?.0;
		let attribute = |name: &str| {
			suite
				.split_once(&format!(" {name}=\""))?
				.1
				.split_once('"')?
				.0
				.parse::<u64>()
				.ok()
		};
		if attribute("tests")? != 1 || attribute("failures")? != 0 || attribute("errors")? != 0 {
			return None;
		}
		let ignored = attribute("skipped")?;
		(1u64.checked_sub(ignored)?, ignored, 0)
	} else {
		let suite: serde_json::Value = serde_json::from_str(footer).ok()?;
		if suite["type"] != "suite" || suite["event"] != "ok" || suite["failed"] != 0 {
			return None;
		}
		(
			suite["passed"].as_u64()?,
			suite["ignored"].as_u64()?,
			suite["measured"].as_u64()?,
		)
	};
	match (passed, ignored, measured) {
		(1, 0, 0) | (0, 0, 1) => Some(Verdict::Passed),
		(0, 1, 0) => Some(Verdict::Ignored),
		_ => None,
	}
}
