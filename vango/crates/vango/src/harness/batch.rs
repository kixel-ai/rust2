//! Discover with libtest's own filters, then run exact subsets. Only the parent prints
//! Cargo's header, case lines and summary, so concurrent shards never interleave them.

use std::{
	collections::{HashMap, HashSet},
	io::{self, BufRead, Read, Seek, Write},
	sync::OnceLock,
	time::{Duration, Instant},
};

#[cfg(test)]
mod test;

use anyhow::{Context, Result};
use vango_cache::{Capture, Timed};

use super::{
	Launch,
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

pub(super) fn whole(launch: &Launch, name: Option<&str>, stdout: &mut Vec<u8>) -> Result<Run> {
	let batch = tempfile::tempdir()?;
	let mut command = launch.command(batch.path())?;
	command.args(&launch.invocation.args);
	let start = Instant::now();
	let (status, cpu) = launch.execute(command, batch.path(), Some(Capture { stdout, progress: None }), None)?;
	let failure = failure(status, launch.timeout);
	if name.is_none() && failure.is_none() {
		return Ok(Run { cpu, ..Run::default() });
	}
	let verdict = failure.map_or(Verdict::Passed, Verdict::Failed);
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

fn list(launch: &Launch, args: &[String], run: &mut Run) -> Result<Vec<String>> {
	let batch = tempfile::tempdir()?;
	let mut command = launch.command(batch.path())?;
	command.args(args).arg("--list");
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
	ignored: HashSet<String>,
	width: usize,
	native: bool,
	quiet: bool,
	filtered: usize,
	logfile: Option<std::path::PathBuf>,
	start: Instant,
	parts: Vec<OnceLock<(Result<Part>, Duration)>>,
}

pub(super) fn discover(launch: &Launch, jobs: usize, run: &mut Run, stdout: &mut Vec<u8>) -> Result<Option<Plan>> {
	let args = &launch.invocation.args;

	// Preserve options whose values would otherwise look like filters.
	let mut flags = Vec::new();
	let mut discovery = Vec::new();
	let mut unfiltered = Vec::new();
	let mut native = false;
	let mut run_ignored = false;
	let mut uncaptured = launch
		.environment
		.get(std::ffi::OsStr::new("RUST_TEST_NOCAPTURE"))
		.is_some_and(|v| v != "0");
	let mut logfile = None;
	let mut quiet = false;
	let mut filters = Vec::new();
	let mut skips = Vec::new();
	let mut exact = false;
	let mut special = false;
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
		run_ignored |= matches!(key, "--ignored" | "--include-ignored");
		uncaptured |= matches!(key, "--nocapture" | "--no-capture");
		exact |= key == "--exact";
		special |= matches!(key, "--ignored" | "--exclude-should-panic" | "--");
		let option = std::iter::once(arg).chain(value);
		let setting = arg.split_once('=').map(|(_, v)| v).or(value.map(String::as_str));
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
	let filtered = total.saturating_sub(names.len());
	if names.is_empty() {
		let mut empty = whole(launch, None, stdout)?;
		empty.cpu += run.cpu;
		*run = empty;
		return Ok(None);
	}
	// Leave room for the executable and options under CreateProcess's 32K limit.
	let longest = names.iter().map(|name| name.len() + 3).max().unwrap_or(1);
	let width = if native || uncaptured {
		1
	} else {
		names.len().div_ceil(jobs).min(24 * 1024 / longest).max(1)
	};
	// Ignore reasons are arbitrary text, including entire forged log records.
	// Give each skipped case a private file whose EOF frames the whole reason.
	let ignored: HashSet<_> = if width == 1 || run_ignored {
		HashSet::new()
	} else {
		list(launch, &["--ignored".into()], run)?.into_iter().collect()
	};
	if !run.success() {
		return Ok(None);
	}
	let parts = names.chunks(width).map(|_| OnceLock::new()).collect();
	Ok(Some(Plan {
		names,
		flags,
		ignored,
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
		let part = batch(launch, &self.flags, names, self.native, &self.ignored);
		let success = part.as_ref().ok().map(|part| part.run.success());
		self.parts[index]
			.set((part, self.start.elapsed()))
			.unwrap_or_else(|_| unreachable!());
		success
	}

	pub fn report(mut self, mut run: Run) -> Result<Run> {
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

fn batch(launch: &Launch, flags: &[String], names: &[String], native: bool, ignored: &HashSet<String>) -> Result<Part> {
	let mut part = Part::default();
	// Keep all runnable cases in the original shard together for leak diagnosis.
	let (mut remaining, skipped): (Vec<_>, Vec<_>) = names.iter().cloned().partition(|n| !ignored.contains(n));
	let has_skips = !skipped.is_empty();
	let mut singles = std::collections::VecDeque::from(skipped);
	loop {
		if remaining.is_empty() {
			let Some(name) = singles.pop_front() else { break };
			remaining.push(name);
		}
		let (result, interrupted) = attempt(launch, flags, &remaining, native)?;
		part.records.extend(result.records);
		part.run.cpu += result.run.cpu;
		if native {
			part.extra.push_str(&result.extra);
		} else {
			part.extra.push_str(result.extra.split("failures:\n").next().unwrap());
		}
		let done: HashSet<_> = result.run.cases.iter().map(|c| &c.name).collect();
		// A crash or timeout cuts off the rest of the shard. Never rerun a completed case.
		remaining.retain(|n| !done.contains(n));
		for (i, mut case) in result.run.cases.into_iter().enumerate() {
			// Only diagnose a possible state leak. A solo pass never erases a batch failure.
			if i > 0
				&& let Verdict::Failed(why) = &mut case.verdict
			{
				let (solo, _) = attempt(launch, flags, std::slice::from_ref(&case.name), native)?;
				part.run.cpu += solo.run.cpu;
				match &solo.run.cases[0].verdict {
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
		if let Some(failure) = interrupted {
			// No private signal identifies which shuffled case was next. Keep
			// the batch failure and run every unconfirmed name separately.
			part.run.cases.push(failure);
			singles.extend(remaining.drain(..));
		}
	}
	if has_skips {
		// Reinsert skips in discovery order for both JUnit and --logfile.
		let order: HashMap<_, _> = names.iter().enumerate().map(|(i, name)| (name, i)).collect();
		part.run.cases.sort_by_key(|case| order.get(&case.name).copied());
	}
	Ok(part)
}

// libtest commits its private record before printing a result. A read can
// end inside a record or span many results, in execution (possibly shuffled) order.
struct Log<'a> {
	results: io::BufReader<tempfile::NamedTempFile>,
	stderr: std::fs::File,
	pending: Vec<u8>,
	missing: HashSet<&'a str>,
	since: Instant,
	part: Part,
}

impl<'a> Log<'a> {
	fn attach(command: &mut std::process::Command, names: &'a [String], dir: &std::path::Path) -> io::Result<Self> {
		let results = tempfile::NamedTempFile::new_in(dir)?;
		let stderr = tempfile::tempfile()?;
		command.arg("--logfile").arg(results.path()).stderr(stderr.try_clone()?);
		Ok(Self {
			results: io::BufReader::new(results),
			stderr,
			pending: Vec::new(),
			missing: names.iter().map(String::as_str).collect(),
			since: Instant::now(),
			part: Part::default(),
		})
	}

	fn observe(&mut self) -> io::Result<bool> {
		let before = self.missing.len();
		while !self.missing.is_empty() {
			// The last record extends through EOF. This also frames arbitrary
			// multiline ignore reasons, which always run in isolation.
			let n = if self.missing.len() == 1 {
				self.results.read_to_end(&mut self.pending)?
			} else {
				self.results.read_until(b'\n', &mut self.pending)?
			};
			if n == 0 {
				break;
			}
			let Some(line) = self.pending.strip_suffix(b"\n") else {
				break;
			};
			let text = std::str::from_utf8(line).map_err(io::Error::other)?;
			let text = text
				.rsplit_once(" <")
				.filter(|(_, time)| time.ends_with('>'))
				.map_or(text, |(text, _)| text);
			// A should_panic mismatch spans three lines. The first line
			// can itself end with a selected name such as `string`.
			if text == "failed: panic did not contain expected string" {
				continue;
			}
			let Some((outcome, name)) = text.rsplit_once(' ').filter(|(_, name)| self.missing.contains(name)) else {
				continue;
			};
			let verdict = match outcome {
				"ok" => Verdict::Passed,
				"ignored" => Verdict::Ignored,
				s if s.starts_with("ignored: ") => Verdict::Ignored,
				s if s.starts_with("failed") => Verdict::Failed("failed".into()),
				s if s.contains("ns/iter") => Verdict::Passed,
				_ => return Err(io::Error::other(format!("invalid libtest record: {text}"))),
			};
			let now = Instant::now();
			self.part.run.cases.push(Case {
				name: name.into(),
				should_panic: false,
				elapsed: now.duration_since(self.since),
				verdict,
			});
			self.since = now;
			self.missing.remove(name);
			self.part.records.insert(name.into(), std::mem::take(&mut self.pending));
		}
		Ok(before != self.missing.len())
	}

	fn forward_stderr(&mut self, mut destination: &std::fs::File) -> io::Result<u64> {
		// The pinned libtest emits this prefix without a newline. Forward every
		// other byte, including diagnostics produced before libtest starts.
		self.stderr.rewind()?;
		let size = self.stderr.metadata()?.len();
		let mut stderr = io::BufReader::new((&self.stderr).take(size));
		let warning = b"warning: `--logfile` is deprecated";
		if stderr.fill_buf()?.starts_with(warning) {
			stderr.consume(warning.len());
		}
		io::copy(&mut stderr, &mut destination)
	}
}

fn shuffled(launch: &Launch, flags: &[String]) -> bool {
	let env = |key: &str| launch.environment.get(std::ffi::OsStr::new(key));
	flags
		.iter()
		.any(|flag| matches!(flag.split('=').next(), Some("--shuffle" | "--shuffle-seed")))
		|| flags.iter().any(|flag| flag.contains("unstable-options"))
			&& (env("RUST_TEST_SHUFFLE").is_some_and(|v| v != "0") || env("RUST_TEST_SHUFFLE_SEED").is_some())
}

fn attempt(launch: &Launch, flags: &[String], names: &[String], native: bool) -> Result<(Part, Option<Case>)> {
	let batch = tempfile::tempdir()?;
	let mut command = launch.command(batch.path())?;
	command.args(flags).args(["--test-threads=1", "--exact"]).args(names);
	let cache = launch
		.verdict
		.as_ref()
		.filter(|_| !native)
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
	let mut log = Log::attach(
		&mut command,
		names,
		&if launch.workspace.is_some() {
			batch.path().join("tmp")
		} else {
			batch.path().to_owned()
		},
	)?;
	let mut raw = Vec::new();
	let result = launch.execute(
		command,
		batch.path(),
		Some(Capture {
			stdout: &mut raw,
			progress: Some(&mut || log.observe()),
		}),
		cache.map(|_| &mut reads),
	);
	// Replay even when interrupted. A broken stderr must not mask cancellation.
	let replay = log.forward_stderr(&launch.stderr.lock().unwrap());
	let (status, cpu) = result?;
	let stderr_bytes = replay?;
	if matches!(status, Timed::Exited(_)) {
		// Exit can win the wakeup before we see the last write. Expiry,
		// in contrast, already took a final snapshot before killing the tree.
		log.observe()?;
	}
	let mut part = log.part;
	part.run.cpu = cpu;
	let mut interrupted = None;
	let success = part.run.success();
	let cases = &mut part.run.cases;
	if let Some(name) = names.iter().find(|name| log.missing.contains(name.as_str())) {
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
		if log.missing.len() > 1 && shuffled(launch, flags) {
			interrupted = Some(failure(format!("shuffled batch including {name}")));
		} else {
			cases.push(failure(name.clone()));
		}
	} else if (matches!(status, Timed::Expired) || success)
		&& let Some(why) = failure(status, launch.timeout)
	{
		let last = cases.last_mut().unwrap();
		let mut detail = format!("{why} during teardown (last confirmed completion: {})", last.name);
		if let Verdict::Failed(prior) = &last.verdict {
			detail.push_str(&format!("\n{prior}"));
		}
		last.verdict = Verdict::Failed(detail);
	}
	let output = String::from_utf8_lossy(&raw);
	part.extra = if native {
		output.into_owned()
	} else {
		display(&output, cases)
	};
	for case in cases {
		if let Verdict::Failed(why) = &mut case.verdict
			&& let Some((_, output)) = part.extra.split_once(&format!("---- {} stdout ----\n", case.name))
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
	if stderr_bytes == 0
		&& part.run.success()
		&& interrupted.is_none()
		&& part.extra.trim().is_empty()
		&& let Some((target, key)) = cache
		&& let Some(reads) = reads
	{
		target.store(launch, key, batch.path(), reads, started, &part)?;
	}
	Ok((part, interrupted))
}

// A test may print without a newline. Remove only the verdict immediately
// before the next header or libtest's footer.
fn strip_result(extra: &mut String) {
	for result in ["ok\n", "FAILED\n"] {
		if let Some(prefix) = extra.strip_suffix(result) {
			let partial = !prefix.is_empty() && !prefix.ends_with('\n');
			extra.truncate(prefix.len());
			if partial {
				extra.push('\n');
			}
			break;
		}
	}
}

// Only presentation depends on stdout. By this point the supervisor has
// finished and the private log has determined the cases and their verdicts.
fn display(output: &str, cases: &mut [Case]) -> String {
	let mut extra = String::new();
	// Prefer the last matching header before the diagnostics. A helper
	// can have printed the next name while the previous test was running.
	fn header(line: &str) -> Option<&str> {
		let (label, _) = line.strip_prefix("test ")?.split_once(" ... ")?;
		Some(label.strip_suffix(" - should panic").unwrap_or(label))
	}
	let headers: HashMap<_, _> = output
		.lines()
		.enumerate()
		.take_while(|(_, line)| !matches!(*line, "failures:" | "successes:"))
		.filter_map(|(i, line)| header(line).map(|name| (name, i)))
		.collect();
	let mut next = cases.iter_mut().peekable();
	let mut diagnostics = false;
	let mut started = false;
	for (i, mut line) in output.lines().enumerate() {
		if !started && line.starts_with("running ") {
			continue;
		}
		if let Some(case) = next.peek_mut()
			&& headers.get(case.name.as_str()) == Some(&i)
			&& let Some((label, rest)) = line.split_once(" ... ")
		{
			if started {
				strip_result(&mut extra);
			}
			started = true;
			case.should_panic = label.ends_with(" - should panic");
			next.next();
			line = rest;
		}
		let summary = line.starts_with("test result: ");
		if next.peek().is_none() && (summary || matches!(line, "failures:" | "successes:")) {
			if !diagnostics {
				strip_result(&mut extra);
				diagnostics = true;
			}
			if summary {
				continue;
			}
		}
		if diagnostics || !line.is_empty() && !line.starts_with("ignored, ") && line != "ignored" {
			extra.push_str(line);
			extra.push('\n');
		}
	}
	extra
}
