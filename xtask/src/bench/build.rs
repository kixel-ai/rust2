//! Rotate configurations within each scenario. Preparation and cache warming stay outside hyperfine.
use super::*;
use crate::{clear, run};
use serde::{Deserialize, de::DeserializeOwned};
use serde_json::{Value, json};
use std::{env, io::Write, path::PathBuf, process::Stdio};
mod attribution;
mod nix;

const SCENARIOS: [&str; 9] = [
	"check",
	"build",
	"edit-leaf",
	"edit-hub",
	"edit-sync",
	"edit-async",
	"test-build",
	"test-run",
	"test-edit",
];
#[derive(Deserialize)]
struct Matrix {
	corpus: Vec<Corpus>,
	variant: Vec<Variant>,
}
#[derive(Deserialize)]
#[serde(rename_all = "kebab-case", deny_unknown_fields)]
struct Corpus {
	name: String,
	git: String,
	args: Vec<String>,
	leaf: Option<String>,
	hub: Option<String>,
	sync: Option<[String; 2]>,
	r#async: Option<[String; 2]>,
	exercise: Option<String>,
	no_c: bool,
	#[serde(default)]
	test: Vec<String>,
}
impl Corpus {
	fn edit(&self, scenario: &str) -> Option<&[String]> {
		match scenario {
			"edit-leaf" => self.leaf.as_ref().map(std::slice::from_ref),
			"edit-hub" | "test-edit" => self.hub.as_ref().map(std::slice::from_ref),
			"edit-sync" => self.sync.as_ref().map(|e| e.as_slice()),
			"edit-async" => self.r#async.as_ref().map(|e| e.as_slice()),
			_ => None,
		}
	}
}
#[derive(Deserialize, PartialEq)]
#[serde(rename_all = "lowercase")]
enum Tool {
	Stable,
	Nightly,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Variant {
	name: String,
	base: Option<String>,
	toolchain: Tool,
	corpora: Option<Vec<String>>,
	scenarios: Option<Vec<String>>,
	#[serde(default)]
	rustflags: String,
	#[serde(default)]
	config: Vec<String>,
	#[serde(default)]
	skip: Vec<String>,
}
impl Variant {
	fn base(&self) -> &str {
		self.base.as_deref().unwrap_or(&self.name)
	}
	fn on(&self, corpus: &str) -> bool {
		self.corpora.as_ref().is_none_or(|v| v.iter().any(|c| c == corpus))
	}
	fn runs(&self, step: &str) -> bool {
		self.scenarios
			.as_ref()
			.map_or_else(|| SCENARIOS[..4].contains(&step), |v| v.iter().any(|s| s == step))
	}
}

fn config<T: DeserializeOwned>(path: &str) -> Result<T> {
	toml::from_str(&fs::read_to_string(path)?).map_err(|e| Error::msg(format!("{path}: {e}")))
}
fn read<T: DeserializeOwned>(path: &Path) -> Result<T> {
	serde_json::from_slice(&fs::read(path)?).map_err(|e| Error::msg(format!("{}: {e}", path.display())))
}
fn append(path: &Path, row: &impl Serialize) -> Result<()> {
	writeln!(
		fs::OpenOptions::new().create(true).append(true).open(path)?,
		"{}",
		serde_json::to_string(row).map_err(|e| Error::msg(e.to_string()))?
	)?;
	Ok(())
}
fn lines<T: DeserializeOwned>(path: &Path) -> Result<Vec<T>> {
	fs::read_to_string(path)?
		.lines()
		.map(|s| serde_json::from_str(s).map_err(|e| Error::msg(format!("{}: {e}", path.display()))))
		.collect()
}
fn path_with(dir: &Path) -> Result<OsString> {
	let path = env::var_os("PATH").unwrap_or_default();
	env::join_paths(std::iter::once(dir.to_owned()).chain(env::split_paths(&path)))
		.map_err(|e| Error::msg(e.to_string()))
}
fn quote(s: &str) -> String {
	format!("'{}'", s.replace('\'', "'\\''"))
}
fn shell(args: &[String]) -> String {
	args.iter().map(|s| quote(s)).collect::<Vec<_>>().join(" ")
}
fn date(fmt: &str) -> Result<String> {
	Ok(text(Command::new("date").args(["-u", fmt]))?.trim().into())
}
fn version(program: &str) -> Result<String> {
	Ok(text(Command::new(program).arg("--version"))?
		.lines()
		.next()
		.unwrap_or_default()
		.into())
}
fn host() -> Result<Value> {
	let (cpu, memory) = if cfg!(target_os = "macos") {
		(
			text(Command::new("sysctl").args(["-n", "machdep.cpu.brand_string"]))?,
			number(text(Command::new("sysctl").args(["-n", "hw.memsize"]))?.trim())? / 1073741824.,
		)
	} else {
		let cpu = fs::read_to_string("/proc/cpuinfo")?
			.lines()
			.find(|s| s.starts_with("model name"))
			.and_then(|s| s.split_once(':'))
			.map_or("unknown", |p| p.1)
			.to_owned();
		let mem = fs::read_to_string("/proc/meminfo")?;
		(cpu, number(mem.split_whitespace().nth(1).unwrap_or(""))? / 1048576.)
	};
	Ok(json!({
		"date": date("+%FT%TZ")?,
		"os": text(Command::new("uname").arg("-srm"))?.trim(),
		"cpu": cpu.trim(),
		"cpus": text(Command::new("getconf").arg("_NPROCESSORS_ONLN"))?.trim(),
		"memory": format!("{memory:.0} GiB"),
		"runner": env::var("RUNNER_NAME").unwrap_or_else(|_| "local".into()),
		"rust2": text(Command::new("git").args(["rev-parse", "HEAD"]))?.trim(),
		"hyperfine": version("hyperfine")?,
	}))
}

const PERF: [&str; 4] = ["stat", "--no-scale", "-x,", "-einstructions:u"];
fn instructions(log: &str) -> Option<f64> {
	let mut total = 0.;
	for line in log.lines() {
		let fields = line.split(',').collect::<Vec<_>>();
		if let [n, _, event, time, ..] = fields[..]
			&& event.contains("instructions")
			&& !(n == "<not counted>" && time == "0")
		{
			total += n.parse::<u64>().ok()? as f64;
		}
	}
	(total > 0.).then_some(total)
}
struct Run {
	work: tempfile::TempDir,
	src: PathBuf,
	out: PathBuf,
	bench: PathBuf,
	perf: bool,
	nightly: OsString,
}
impl Run {
	fn cmd(&self, program: &str) -> Command {
		let mut cmd = Command::new(program);
		for (key, _) in env::vars_os() {
			let s = key.to_string_lossy();
			if ["CARGO", "RUSTC", "RUSTUP", "RUSTDOC", "MBX"]
				.iter()
				.any(|p| s.starts_with(p))
				|| matches!(s.as_ref(), "CI" | "TF_BUILD" | "RUSTFLAGS")
			{
				cmd.env_remove(key);
			}
		}
		cmd.current_dir(&self.src)
			.env("CARGO_HOME", self.work.path().join("cargo-home"));
		cmd
	}
	fn checkout(&self, url: &str, rev: &str) -> Result<()> {
		fs::create_dir_all(&self.src)?;
		run(self.cmd("git").args(["init", "-q"]))?;
		run(self.cmd("git").args(["fetch", "-q", "--depth=1", url, rev]))?;
		run(self.cmd("git").args(["checkout", "-q", "--detach", rev]))
	}
	fn edit(&self, edit: &[String]) -> Result<()> {
		run(self.cmd("bash").arg(self.bench.join("edit.sh")).args(edit))
	}
	fn log(&self, tag: &str) -> PathBuf {
		self.out.join(format!("logs/{tag}.log"))
	}
	fn measure(&self, mut cmd: Command, tag: &str, script: &str, tests: bool) -> Result<Value> {
		let raw = self.out.join(format!("raw/{tag}.json"));
		let log = self.log(tag);
		let counters = raw.with_extension("json.perf");
		let mut args = vec![];
		if self.perf {
			args.push("perf".into());
			args.extend(PERF.map(String::from));
			args.extend(["-o".into(), counters.display().to_string(), "--".into()]);
		}
		args.extend(["bash".into(), "-c".into(), format!("{{ {script}; }} 2>&1")]);
		cmd.args(["--style", "none", "--runs", "1", "--export-json"])
			.arg(&raw)
			.arg("--output")
			.arg(&log);
		if tests {
			cmd.arg("--ignore-failure=100");
		}
		run(cmd.args(["--shell", "none", &shell(&args)]))?;
		let mut m = read::<Value>(&raw)?["results"][0]["measurements"][0].take();
		for field in ["time_wall_clock", "time_cpu", "memory_peak_resident"] {
			if !m[field]["value"].is_number() {
				return Err(Error::msg(format!("missing hyperfine measurement {field}")));
			}
		}
		let ins = if self.perf {
			instructions(&fs::read_to_string(counters)?)
		} else {
			None
		};
		m["instructions"] = json!({"value":ins});
		if tests {
			m["tests"] = summary(&fs::read_to_string(log)?)?;
		}
		Ok(m)
	}
}

fn summary(log: &str) -> Result<Value> {
	for line in log.lines() {
		if line.trim_start().starts_with("Summary [")
			&& let Some((_, s)) = line.split_once(']')
		{
			let v = s.split_whitespace().collect::<Vec<_>>();
			if let [n, "tests", "run:", p, ..] = v[..]
				&& let (Ok(n), Ok(p)) = (n.parse::<u64>(), p.parse::<u64>())
				&& p <= n
			{
				return Ok(json!({"run":n,"failed":n-p}));
			}
		}
	}
	Err(Error::msg("missing nextest summary".into()))
}
// The matrix runs concurrently. A killed job releases its lock but leaves its
// private checkout and stores behind. Reclaim them when reusing that slot.
#[cfg(unix)]
fn workspace(parent: &Path) -> Result<(fs::File, tempfile::TempDir)> {
	use std::os::unix::fs::{DirBuilderExt, MetadataExt};
	// SAFETY: geteuid has no preconditions.
	let uid = unsafe { libc::geteuid() };
	for index in 0.. {
		let slot = parent.join(format!("rust2-bench-{uid}-{index}"));
		match fs::DirBuilder::new().mode(0o700).create(&slot) {
			Err(e) if e.kind() != std::io::ErrorKind::AlreadyExists => return Err(e.into()),
			_ => {}
		}
		let meta = slot.symlink_metadata()?;
		if !meta.is_dir() || meta.uid() != uid || meta.mode() & 0o077 != 0 {
			return Err(Error::msg(format!("expected private directory {}", slot.display())));
		}
		let lock = fs::File::open(&slot)?;
		match lock.try_lock() {
			Ok(()) => (),
			Err(fs::TryLockError::WouldBlock) => continue,
			Err(fs::TryLockError::Error(e)) => return Err(e.into()),
		}
		for entry in fs::read_dir(&slot)? {
			let entry = entry?;
			if entry.file_type()?.is_dir() && entry.file_name().as_encoded_bytes().starts_with(b"work-") {
				clean_store(&entry.path().join("crate2nix"))?;
				clear(&entry.path())?;
			}
		}
		return Ok((lock, tempfile::Builder::new().prefix("work-").tempdir_in(slot)?));
	}
	unreachable!()
}

#[cfg(not(unix))]
fn workspace(_: &Path) -> Result<(fs::File, tempfile::TempDir)> {
	Err(Error::msg("build benchmarks require Unix".into()))
}

fn clean_store(dir: &Path) -> Result<()> {
	if dir.try_exists()? {
		run(Command::new("chmod").args(["-R", "u+w"]).arg(dir))?;
		clear(dir)?;
	}
	Ok(())
}

pub(super) fn execute(repo: &Repo, args: Vec<String>) -> Result<()> {
	if let [op, dir] = args.as_slice()
		&& op == "report"
	{
		return report(Path::new(dir));
	}
	let Some(nightly) = env::var_os("RUST2_BENCH_NIGHTLY") else {
		return run(Command::new("nix")
			.args(["develop", ".#build-bench", "--command"])
			.arg(env::current_exe()?)
			.args(["bench", "build"])
			.args(args));
	};
	let nix = args.first().is_some_and(|a| a == "nix");
	let mut args = args.into_iter().skip(usize::from(nix));
	let (mut corpora, mut variants) = (vec![], vec![]);
	let mut runs = None;
	let mut attribute = true;
	let mut output = None;
	let mut patch = None;
	while let Some(flag) = args.next() {
		match flag.as_str() {
			"--corpus" if !nix => corpora.push(value(&mut args, &flag)?),
			"--variant" => variants.push(value(&mut args, &flag)?),
			"--runs" if !nix => runs = Some(count(&value(&mut args, &flag)?)?),
			"--no-attribute" if !nix => attribute = false,
			"--out" => output = Some(PathBuf::from(value(&mut args, &flag)?)),
			"--patch" if nix => patch = Some(fs::canonicalize(value(&mut args, &flag)?)?),
			"-h" | "--help" => {
				println!(
					"just bench [--corpus NAME] [--variant NAME] [--runs N] [--no-attribute] [--out DIR]\njust bench-nix [--variant NAME] [--patch FILE] [--out DIR]"
				);
				return Ok(());
			}
			_ => return Err(Error::msg(format!("unknown build option {flag}"))),
		}
	}
	let results = repo.root().join(if nix {
		"target/bench/nix"
	} else {
		"target/bench/results"
	});
	let out = output.unwrap_or(results.join(date("+%Y%m%dT%H%M%SZ")?));
	fs::create_dir_all(&out)?;
	if fs::read_dir(&out)?.next().is_some() {
		return Err(Error::msg(format!("{} must be empty", out.display())));
	}
	let out = out.canonicalize()?;
	fs::create_dir(out.join("logs"))?;
	fs::create_dir(out.join("raw"))?;
	let (_lock, work) = workspace(&fs::canonicalize("/var/tmp")?)?;
	for dir in work.path().ancestors() {
		for config in [".cargo/config", ".cargo/config.toml"] {
			if dir.join(config).try_exists()? {
				return Err(Error::msg(format!(
					"{} would configure the corpus",
					dir.join(config).display()
				)));
			}
		}
	}
	let perf = cfg!(target_os = "linux")
		&& Command::new("perf")
			.args(PERF)
			.args(["--", "true"])
			.stderr(Stdio::null())
			.status()
			.is_ok_and(|s| s.success());
	let run = Run {
		src: work.path().join("src"),
		work,
		out,
		bench: repo.root().join("bench/build"),
		perf,
		nightly: path_with(Path::new(&nightly))?,
	};
	if nix {
		let result = nix::execute(&run, variants, patch);
		clean_store(&run.work.path().join("crate2nix"))?;
		result?;
	} else {
		run.cargo(corpora, variants, runs, attribute)?;
	}
	fs::create_dir_all(&results)?;
	#[cfg(unix)]
	{
		let tmp = tempfile::tempdir_in(&results)?;
		std::os::unix::fs::symlink(&run.out, tmp.path().join("latest"))?;
		fs::rename(tmp.path().join("latest"), results.join("latest"))?;
	}
	eprintln!("report at {}/report.md", run.out.display());
	Ok(())
}

impl Run {
	fn cargo(
		&self,
		mut corpora: Vec<String>,
		mut variants: Vec<String>,
		runs: Option<usize>,
		attribute: bool,
	) -> Result<()> {
		let matrix: Matrix = config("bench/build/corpus.toml")?;
		let pins: toml::Value = config("moq.toml")?;
		let rev = pins
			.get("build_rev")
			.and_then(toml::Value::as_str)
			.ok_or_else(|| Error::msg("missing build_rev".into()))?;
		for names in [&variants, &corpora] {
			if names.iter().collect::<std::collections::BTreeSet<_>>().len() != names.len() {
				return Err(Error::msg(format!("duplicate selection {names:?}")));
			}
		}
		if corpora.is_empty() {
			corpora = matrix.corpus.iter().map(|c| c.name.clone()).collect();
		}
		if variants.is_empty() {
			variants = matrix.variant.iter().map(|v| v.name.clone()).collect();
		}
		let selected = variants
			.iter()
			.map(|n| {
				matrix
					.variant
					.iter()
					.find(|v| v.name == *n)
					.ok_or_else(|| Error::msg(format!("unknown variant {n}")))
			})
			.collect::<Result<Vec<_>>>()?;
		for v in &selected {
			let base = selected
				.iter()
				.find(|b| b.name == v.base())
				.ok_or_else(|| Error::msg(format!("also select base {}", v.base())))?;
			if v.skip != base.skip
				|| v.skip.iter().any(|s| !s.starts_with("--") || !s.contains('='))
				|| v.scenarios.iter().flatten().any(|s| !SCENARIOS.contains(&s.as_str()))
				|| SCENARIOS.iter().any(|s| v.runs(s) && !base.runs(s))
				|| v.corpora
					.iter()
					.flatten()
					.any(|s| !matrix.corpus.iter().any(|c| c.name == *s))
				|| matrix.corpus.iter().any(|c| v.on(&c.name) && !base.on(&c.name))
			{
				return Err(Error::msg(format!("invalid coverage or skip for {}", v.name)));
			}
		}
		let mut h = host()?;
		h["stable"] = json!(version("rustc")?);
		h["nightly"] = json!(text(Command::new("rustc").env("PATH", &self.nightly).arg("-V"))?.trim());
		h["nextest"] = json!(
			text(Command::new("cargo-nextest").args(["nextest", "--version"]))?
				.lines()
				.next()
		);
		for tool in ["mold", "wild"] {
			h[tool] = json!(if cfg!(target_os = "linux") {
				version(tool)?
			} else {
				"missing".into()
			});
		}
		write_json(&self.out.join("host.json"), &h)?;
		for name in corpora {
			let corpus = matrix
				.corpus
				.iter()
				.find(|c| c.name == name && name == "moq")
				.ok_or_else(|| Error::msg(format!("unknown corpus {name}")))?;
			let active = selected.iter().copied().filter(|v| v.on(&name)).collect::<Vec<_>>();
			if active.is_empty() {
				return Err(Error::msg(format!("no variants for {name}")));
			}
			self.checkout(&corpus.git, rev)?;
			run(self.cmd("cargo").args(["fetch", "--locked", "-q"]))?;
			let metadata = json(&crate::project::output(self.cmd("cargo").args([
				"metadata",
				"--locked",
				"--offline",
				"--format-version",
				"1",
			]))?)?;
			if corpus.no_c {
				let tree = text(
					self.cmd("cargo")
						.args(["tree", "--locked", "--offline"])
						.args(&corpus.args)
						.args(["-e", "normal,build", "--prefix", "none", "-f", "{p}"]),
				)?;
				for p in array(&metadata["packages"])? {
					let name = string(&p["name"])?;
					let id = format!("{name} v{}", string(&p["version"])?);
					if (!p["links"].is_null() || matches!(name, "cc" | "cmake"))
						&& tree.lines().any(|s| s == id || s.starts_with(&format!("{id} ")))
					{
						return Err(Error::msg(format!("no-c corpus builds {id}")));
					}
				}
			}
			self.scenarios(corpus, &active, runs)?;
			clear(&self.work.path().join("target"))?;
			if attribute {
				attribution::execute(self, corpus, &metadata)?;
			}
		}
		report(&self.out)
	}

	fn scenarios(&self, c: &Corpus, variants: &[&Variant], runs: Option<usize>) -> Result<()> {
		let target = |v: &Variant| self.work.path().join("target").join(&v.name);
		let command = |v: &Variant, program: &str| {
			let mut cmd = self.cmd(program);
			cmd.env("RUSTFLAGS", &v.rustflags).env("CARGO_TARGET_DIR", target(v));
			if v.toolchain == Tool::Nightly {
				cmd.env("PATH", &self.nightly);
			}
			cmd
		};
		let flags = |v: &Variant, cmd: &[String]| {
			cmd.iter()
				.filter(|a| !v.skip.contains(a))
				.cloned()
				.chain(v.config.iter().map(|cfg| format!("--config={cfg}")))
				.collect::<Vec<_>>()
		};
		for v in variants {
			let args = ["build", "--locked", "--offline"]
				.map(String::from)
				.into_iter()
				.chain(c.args.clone())
				.collect::<Vec<_>>();
			let log = fs::File::create(self.log(&format!("{}.{}", c.name, v.name)))?;
			run(command(v, "cargo")
				.args(flags(v, &args))
				.stdout(log.try_clone()?)
				.stderr(log))?;
		}
		for step in SCENARIOS {
			let active = variants.iter().copied().filter(|v| v.runs(step)).collect::<Vec<_>>();
			let tests = step.starts_with("test-");
			let edit = c.edit(step);
			if active.is_empty()
				|| tests && c.test.is_empty()
				|| (step.starts_with("edit-") || step == "test-edit") && edit.is_none()
			{
				continue;
			}
			let mut args = vec![];
			if tests {
				args.extend(["nextest", "run", "--tests", "--locked", "--offline", "--cargo-quiet"].map(String::from));
				args.extend(c.test.clone());
				args.push(
					if step == "test-run" {
						"--no-fail-fast"
					} else {
						"--no-run"
					}
					.into(),
				);
			} else {
				args.extend(
					[
						if step == "check" { "check" } else { "build" },
						"--locked",
						"--offline",
						"-q",
					]
					.map(String::from),
				);
				args.extend(c.args.clone());
			}
			let cmd = |v: &Variant, program: &str| {
				let mut cmd = command(v, program);
				if tests {
					cmd.env("CARGO_INCREMENTAL", "0");
				}
				cmd
			};
			if let Some(e) = edit {
				self.edit(e)?;
				for v in &active {
					run(cmd(v, "cargo").args(flags(v, &args)))?;
				}
			}
			let tag = |v: &Variant| format!("{}.{step}.{}", c.name, v.name);
			let raw = |v: &Variant| self.out.join(format!("raw/{}.jsonl", tag(v)));
			for round in 0..runs.unwrap_or(if step.starts_with("edit-") { 5 } else { 3 }) {
				for v in active.iter().cycle().skip(round % active.len()).take(active.len()) {
					if let Some(e) = edit {
						self.edit(e)?;
					} else if step != "test-run" {
						run(cmd(v, "cargo").args(["clean", "-q"]))?;
					}
					run(&mut self.cmd("sync"))?;
					let mut script = format!("cargo {}", shell(&flags(v, &args)));
					let exercise = self.out.join(format!("raw/{}.exercise.json", tag(v)));
					let body = matches!(step, "edit-sync" | "edit-async");
					if body {
						let exe = c
							.exercise
							.as_ref()
							.ok_or_else(|| Error::msg("body edit needs exercise".into()))?;
						script += &format!(
							" && {}",
							shell(
								&[
									self.bench.join(exe),
									target(v),
									self.src.join(&edit.unwrap()[0]),
									exercise.clone()
								]
								.map(|p| p.display().to_string())
							)
						);
					}
					let mut m = self.measure(cmd(v, "hyperfine"), &tag(v), &script, step == "test-run")?;
					if body {
						m["exercise"] = read(&exercise)?;
					}
					append(&raw(v), &m)?;
				}
			}
			for v in active {
				let rows = lines::<Value>(&raw(v))?;
				append(&self.out.join("results.jsonl"), &summarize(c, v, step, &rows)?)?;
			}
			run(self.cmd("git").args(["checkout", "-q", "--", "."]))?;
		}
		Ok(())
	}
}

fn string(v: &Value) -> Result<&str> {
	v.as_str()
		.ok_or_else(|| Error::msg(format!("expected string, got {v}")))
}
fn array(v: &Value) -> Result<&Vec<Value>> {
	v.as_array().ok_or_else(|| Error::msg("expected array".into()))
}
fn num(v: &Value) -> Result<f64> {
	v.as_f64()
		.ok_or_else(|| Error::msg(format!("expected number, got {v}")))
}
fn mean(xs: &[f64]) -> f64 {
	xs.iter().sum::<f64>() / xs.len() as f64
}
fn trimmed(mut xs: Vec<f64>) -> f64 {
	xs.sort_by(f64::total_cmp);
	mean(if xs.len() > 2 { &xs[1..xs.len() - 1] } else { &xs })
}
fn summarize(c: &Corpus, v: &Variant, step: &str, rows: &[Value]) -> Result<Value> {
	let values = |key: &str| rows.iter().map(|r| num(&r[key]["value"])).collect::<Result<Vec<_>>>();
	let times = values("time_wall_clock")?;
	let avg = mean(&times);
	let stddev = (times.len() > 1)
		.then(|| (times.iter().map(|t| (t - avg).powi(2)).sum::<f64>() / (times.len() - 1) as f64).sqrt());
	let ins = if rows.iter().all(|r| r["instructions"]["value"].is_number()) {
		Some(trimmed(values("instructions")?))
	} else {
		None
	};
	let mut row = json!({
		"corpus": c.name, "scenario": step, "variant": v.name, "base": v.base(),
		"mean": avg, "stddev": stddev, "trimmed": trimmed(times.clone()), "times": times,
		"cpu": trimmed(values("time_cpu")?), "instructions": ins,
		"rss": values("memory_peak_resident")?.into_iter().reduce(f64::max),
	});
	if step == "test-run" {
		let max = |key: &str| rows.iter().filter_map(|r| r["tests"][key].as_u64()).max();
		row["tests"] = json!({"run":max("run"),"failed":max("failed")});
	}
	if rows[0]["exercise"].is_object() {
		let mut results = BTreeMap::new();
		let mut times = vec![];
		for r in rows {
			*results.entry(string(&r["exercise"]["result"])?).or_insert(0usize) += 1;
			times.push(num(&r["exercise"]["seconds"])?);
		}
		row["exercise"] = json!({"seconds":trimmed(times),"results":results});
	}
	Ok(row)
}

fn secs(v: f64) -> String {
	let scale = if v < 10. { 100. } else { 10. };
	((v * scale).round() / scale).to_string()
}
fn pct(v: f64, b: f64) -> String {
	let delta = v / b - 1.;
	let sign = if delta > 0. { "+" } else { "" };
	format!("{sign}{}%", (delta * 1000.).round() / 10.)
}
fn report(dir: &Path) -> Result<()> {
	let host: Value = read(&dir.join("host.json"))?;
	let h = |k: &str| host[k].as_str().unwrap_or("missing");
	let mut md = format!(
		"# Build benchmark\n\n{} on {} ({} CPUs, {}), {}, runner `{}`.\nrust2 `{}`; {}; {}; {}; {}; {}; {}.\n\nWall time in seconds: trimmed mean (excluding fastest and slowest) and mean ± sample standard deviation. Changes compare trimmed means. Controls repeat the base to show noise.\n",
		h("date"),
		h("cpu"),
		h("cpus"),
		h("memory"),
		h("os"),
		h("runner"),
		h("rust2").chars().take(12).collect::<String>(),
		h("stable"),
		h("nightly"),
		h("nextest"),
		h("hyperfine"),
		h("mold"),
		h("wild")
	);
	let rows = lines::<Value>(&dir.join("results.jsonl"))?;
	let mut sample = Sample::default();
	let mut notes = String::new();
	let mut corpus = "";
	for r in &rows {
		let c = string(&r["corpus"])?;
		if c != corpus {
			corpus = c;
			md += &format!(
				"\n## {c}\n\n| scenario | variant | trimmed | mean ± σ | vs base | CPU | instructions vs base | peak RSS |\n| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: |\n"
			);
		}
		let s = string(&r["scenario"])?;
		let v = string(&r["variant"])?;
		let b = rows
			.iter()
			.find(|b| b["corpus"] == c && b["scenario"] == s && b["variant"] == r["base"])
			.ok_or_else(|| Error::msg(format!("missing base for {s}/{v}")))?;
		let base = r["base"] == v;
		let wall = num(&r["trimmed"])?;
		let cpu = num(&r["cpu"])?;
		let rss = num(&r["rss"])?;
		let delta = if base {
			"base".into()
		} else {
			pct(wall, num(&b["trimmed"])?)
		};
		let cpu_delta = if base {
			String::new()
		} else {
			format!(" ({})", pct(cpu, num(&b["cpu"])?))
		};
		let key = format!("build::{c}::{s}::{v}");
		for (k, u, x) in [("wall", "s", wall), ("cpu", "s", cpu), ("rss", "bytes", rss)] {
			sample.add(&key, k, u, x)?;
		}
		let mut instructions = "n/a".to_owned();
		if let Some(n) = r["instructions"].as_f64() {
			sample.add(&key, "instructions", "instructions", n)?;
			if let Some(other) = b["instructions"].as_f64() {
				instructions = if base {
					format!("{}G", (n / 1e8).round() / 10.)
				} else {
					pct(n, other)
				};
			}
		}
		md += &format!(
			"| {s} | {v} | {} | {} ± {} | {delta} | {}{cpu_delta} | {instructions} | {:.0} MiB |\n",
			secs(wall),
			secs(num(&r["mean"])?),
			secs(r["stddev"].as_f64().unwrap_or_default()),
			secs(cpu),
			(rss / 1048576.).round()
		);
		if let Some(t) = r.get("tests") {
			notes += &format!(
				"- `{s}` {v}: {} of {} tests failed (the most in one run).\n",
				t["failed"], t["run"]
			);
		}
		if let Some(e) = r.get("exercise") {
			notes += &format!(
				"- `{s}` {v}: {:.0} ms to exercise the edit, results {}.\n",
				(num(&e["seconds"])? * 1000.).round(),
				e["results"]
			);
		}
	}
	if !notes.is_empty() {
		md.push('\n');
		md += &notes;
	}
	attribution::render(dir, &mut md)?;
	sample.publish(dir, &md)
}

#[cfg(test)]
mod test;
