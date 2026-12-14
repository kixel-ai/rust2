//! Discover with libtest's own filters, then run exact subsets. Only the parent prints
//! Cargo's header, case lines and summary, so concurrent shards never interleave them.

use std::{
	collections::{HashMap, HashSet},
	io::{self, BufRead, Read, Seek, Write},
	thread,
	time::{Duration, Instant},
};

#[cfg(test)]
mod test;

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

pub(super) fn whole(launch: &Launch, name: Option<&str>) -> Result<Run> {
	let mut command = launch.command();
	command.args(&launch.invocation.args);
	let start = Instant::now();
	let (status, cpu) = vango_cache::timed(command, launch.mounts, launch.timeout, None)?;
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
	let mut command = launch.command();
	command.args(args).arg("--list");
	let mut output = Vec::new();
	let start = Instant::now();
	let (status, cpu) = vango_cache::timed(
		command,
		launch.mounts,
		launch.timeout,
		Some(&mut |bytes| {
			output.extend_from_slice(bytes);
			Ok(false)
		}),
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

pub(super) fn shard(launch: &Launch, jobs: usize) -> Result<Run> {
	let args = &launch.invocation.args;
	let mut run = Run::default();
	// Let libtest resolve substring, exact, ignored and skip filters before replacing them
	// with each shard's names. Preserve options whose values would otherwise look like filters.
	let mut flags = Vec::new();
	let mut discovery = Vec::new();
	let mut native = false;
	let mut run_ignored = false;
	let mut uncaptured = launch.invocation.env.get("RUST_TEST_NOCAPTURE").map_or_else(
		|| std::env::var("RUST_TEST_NOCAPTURE").is_ok_and(|v| v != "0"),
		|v| v != "0",
	);
	let mut logfile = None;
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
		run_ignored |= matches!(key, "--ignored" | "--include-ignored");
		uncaptured |= matches!(key, "--nocapture" | "--no-capture");
		selected |= !arg.starts_with('-') || matches!(key, "--skip" | "--ignored" | "--exclude-should-panic");
		let option = std::iter::once(arg).chain(value);
		let setting = arg.split_once('=').map(|(_, v)| v).or(value.map(String::as_str));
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
		let mut empty = whole(launch, None)?;
		empty.cpu += run.cpu;
		return Ok(empty);
	}
	let filtered = if !selected || native {
		0
	} else {
		list(launch, &[], &mut run)?.len().saturating_sub(names.len())
	};
	if !run.success() {
		return Ok(run);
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
		list(launch, &["--ignored".into()], &mut run)?.into_iter().collect()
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
	// libtest truncates --logfile on open. Publish primary attempts in shard
	// order through a single handle, omitting diagnostic reruns.
	let mut logfile = logfile.map(std::fs::File::create).transpose()?;
	let shards: Vec<_> = names.chunks(width).collect();
	for group in shards.chunks(jobs) {
		let parts = thread::scope(|scope| {
			let handles = group
				.iter()
				.map(|chunk| scope.spawn(|| batch(launch, &flags, chunk, native, &ignored)))
				.collect::<Vec<_>>();
			handles
				.into_iter()
				.map(|h| h.join().expect("test worker panicked"))
				.collect::<Result<Vec<_>>>()
		})?;
		for part in parts {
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
			start.elapsed().as_secs_f64()
		);
	}
	Ok(run)
}

#[derive(Default)]
struct Part {
	run: Run,
	extra: String,
	records: HashMap<String, Vec<u8>>,
}

fn batch(launch: &Launch, flags: &[String], names: &[String], native: bool, ignored: &HashSet<String>) -> Result<Part> {
	let mut part = Part::default();
	// Keep all runnable cases in the original shard together for leak diagnosis.
	let (mut remaining, skipped): (Vec<_>, Vec<_>) = names.iter().cloned().partition(|n| !ignored.contains(n));
	let has_skips = !skipped.is_empty();
	let mut skipped = skipped.into_iter();
	loop {
		if remaining.is_empty() {
			let Some(name) = skipped.next() else { break };
			remaining.push(name);
		}
		let result = attempt(launch, flags, &remaining, native)?;
		part.records.extend(result.records);
		part.run.cpu += result.cpu;
		if native {
			part.extra.push_str(&result.extra);
		} else {
			part.extra.push_str(result.extra.split("failures:\n").next().unwrap());
		}
		let done: HashSet<_> = result.cases.iter().map(|c| &c.name).collect();
		// A crash or timeout cuts off the rest of the shard. Never rerun a completed case.
		remaining.retain(|n| !done.contains(n));
		for (i, mut case) in result.cases.into_iter().enumerate() {
			// Only diagnose a possible state leak. A solo pass never erases a batch failure.
			if i > 0
				&& result.started
				&& let Verdict::Failed(why) = &mut case.verdict
			{
				let solo = attempt(launch, flags, std::slice::from_ref(&case.name), native)?;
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
	if has_skips {
		// Reinsert skips in discovery order for both JUnit and --logfile.
		let order: HashMap<_, _> = names.iter().enumerate().map(|(i, name)| (name, i)).collect();
		part.run.cases.sort_unstable_by_key(|case| order[&case.name]);
	}
	Ok(part)
}

#[derive(Default)]
struct Attempt {
	cases: Vec<Case>,
	cpu: Duration,
	extra: String,
	line: Vec<u8>,
	records: HashMap<String, Vec<u8>>,
	started: bool,
	shuffled: bool,
	section: Section,
}

#[derive(Default, PartialEq)]
enum Section {
	#[default]
	Cases,
	Diagnostics,
	Summary,
}

// libtest writes each record before printing the corresponding result, even if
// the next case aborts. Unlike stdout this channel has no test or helper output.
struct Log {
	results: io::BufReader<tempfile::NamedTempFile>,
	records: HashMap<String, Vec<u8>>,
	stderr: std::fs::File,
}

enum Boundary {
	NextCase,
	Exit,
}

impl Log {
	fn attach(command: &mut std::process::Command) -> io::Result<Self> {
		let results = tempfile::NamedTempFile::new()?;
		let stderr = tempfile::tempfile()?;
		command.arg("--logfile").arg(results.path()).stderr(stderr.try_clone()?);
		Ok(Self {
			results: io::BufReader::new(results),
			records: HashMap::new(),
			stderr,
		})
	}

	// At exit the file bounds the final record, including every line of an
	// isolated ignore reason. A live batch contains only runnable tests.
	fn result(&mut self, name: &str, boundary: Boundary) -> io::Result<Option<Verdict>> {
		let record = self.records.entry(name.to_owned()).or_default();
		loop {
			match boundary {
				Boundary::Exit => {
					self.results.read_to_end(record)?;
				}
				Boundary::NextCase => {
					if self.results.read_until(b'\n', record)? == 0 {
						return Ok(None);
					}
				}
			}
			let Some(line) = record.strip_suffix(b"\n") else {
				return Ok(None);
			};
			let text = std::str::from_utf8(line).map_err(io::Error::other)?;
			let text = text
				.rsplit_once(" <")
				.filter(|(_, time)| time.ends_with('>'))
				.map_or(text, |(text, _)| text);
			let Some((outcome, _)) = text.rsplit_once(' ').filter(|(_, case)| *case == name) else {
				if matches!(boundary, Boundary::Exit) {
					return Ok(None);
				}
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
			return Ok(Some(verdict));
		}
	}

	fn forward_stderr(&mut self) -> io::Result<()> {
		// The pinned libtest emits this prefix without a newline. Forward every
		// other byte, including diagnostics produced before libtest starts.
		self.stderr.rewind()?;
		let size = self.stderr.metadata()?.len();
		let mut stderr = io::BufReader::new((&self.stderr).take(size));
		let warning = b"warning: `--logfile` is deprecated";
		if stderr.fill_buf()?.starts_with(warning) {
			stderr.consume(warning.len());
		}
		io::copy(&mut stderr, &mut io::stderr().lock())?;
		Ok(())
	}
}

fn attempt(launch: &Launch, flags: &[String], names: &[String], native: bool) -> Result<Attempt> {
	let mut command = launch.command();
	command.args(flags).args(["--test-threads=1", "--exact"]).args(names);
	let mut log = Log::attach(&mut command)?;
	let mut a = Attempt::default();
	let start = Instant::now();
	let mut since = start;
	let mut raw = Vec::new();
	let result = vango_cache::timed(
		command,
		launch.mounts,
		launch.timeout,
		Some(&mut |bytes| {
			if native {
				raw.extend_from_slice(bytes);
			}
			a.feed(bytes, names, &mut since, &mut log)
		}),
	);
	// Replay even when interrupted. A broken stderr must not mask cancellation.
	let replay = log.forward_stderr();
	let (status, cpu) = result?;
	replay?;
	a.cpu = cpu;
	if native {
		a.extra = String::from_utf8_lossy(&raw).into_owned();
		// Opaque formats have no pretty header. Only one name was selected.
		if a.cases.is_empty() {
			a.cases.push(Case {
				name: names[0].clone(),
				should_panic: false,
				elapsed: Duration::ZERO,
				verdict: Verdict::Passed,
			});
		}
	}
	let why = failure(status, launch.timeout);
	if let Some(active) = a.cases.last_mut() {
		active.elapsed = since.elapsed();
		if let Some(verdict) = log.result(&active.name, Boundary::Exit)? {
			active.verdict = verdict;
			if let Some(why) = why
				&& !a.cases.iter().any(|c| matches!(c.verdict, Verdict::Failed(_)))
			{
				a.cases.last_mut().unwrap().verdict = Verdict::Failed(why);
			}
		} else {
			active.verdict = Verdict::Failed(why.unwrap_or_else(|| "process exited before libtest finished".into()));
		}
	} else {
		let why = why.unwrap_or_else(|| "libtest ran no selected tests".into());
		for name in names {
			a.cases.push(Case {
				name: name.clone(),
				should_panic: false,
				elapsed: start.elapsed(),
				verdict: Verdict::Failed(why.clone()),
			});
		}
	}
	a.records = log.records;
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

impl Attempt {
	// A serial libtest flushes the prefix before executing the case. Only a new
	// case can extend the deadline. Outcome-like writes never finish the case.
	fn feed(&mut self, bytes: &[u8], names: &[String], since: &mut Instant, log: &mut Log) -> io::Result<bool> {
		let mut progress = false;
		for chunk in bytes.split_inclusive(|b| *b == b'\n') {
			self.line.extend_from_slice(chunk);
			if !chunk.ends_with(b"\n") && !self.line.starts_with(b"test ") {
				continue;
			}
			let line = String::from_utf8_lossy(&self.line);
			let mut line = line.trim_end_matches(['\r', '\n']);
			if !self.started && line.starts_with("running ") && chunk.ends_with(b"\n") {
				self.shuffled = line.contains(" (shuffle seed: ");
				self.line.clear();
				continue;
			}
			if self.section == Section::Cases
				&& let Some((label, rest)) = line.strip_prefix("test ").and_then(|s| s.split_once(" ... "))
			{
				let name = label.strip_suffix(" - should panic").unwrap_or(label);
				// A read can contain old helper output as well as several completed
				// cases. In normal order only the next discovered name can start.
				let expected = if self.shuffled {
					names.iter().any(|n| n == name) && !self.cases.iter().any(|c| c.name == name)
				} else {
					names.get(self.cases.len()).is_some_and(|n| n == name)
				};
				if expected {
					if let Some(last) = self.cases.last_mut() {
						// A helper can print the next header while its parent still
						// runs. libtest commits the previous result before a real start.
						let Some(verdict) = log.result(&last.name, Boundary::NextCase)? else {
							if chunk.ends_with(b"\n") {
								self.extra.push_str(line);
								self.extra.push('\n');
								self.line.clear();
							}
							continue;
						};
						last.verdict = verdict;
						last.elapsed = since.elapsed();
						strip_result(&mut self.extra);
					}
					*since = Instant::now();
					self.started = true;
					self.cases.push(Case {
						name: name.into(),
						should_panic: label != name,
						elapsed: Duration::ZERO,
						verdict: Verdict::Passed,
					});
					progress = true;
				}
				if self.cases.last().is_some_and(|c| c.name == name) {
					line = rest;
				}
			}
			if !chunk.ends_with(b"\n") {
				continue;
			}
			// Libtest repeats the headings after printing captured output. Only
			// the first transition out of the case list can consume a verdict.
			let summary = line.starts_with("test result: ");
			if self.section == Section::Cases
				&& self.cases.len() == names.len()
				&& (summary || matches!(line, "failures:" | "successes:"))
			{
				strip_result(&mut self.extra);
				self.section = Section::Diagnostics;
			}
			if summary && self.section != Section::Cases {
				self.section = Section::Summary;
			} else if self.section == Section::Diagnostics
				|| !line.is_empty() && !line.starts_with("ignored, ") && line != "ignored"
			{
				self.extra.push_str(line);
				self.extra.push('\n');
			}
			self.line.clear();
		}
		Ok(progress)
	}
}
