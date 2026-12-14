//! Suite orchestration and the samples/metrics/units interchange used by swole --out.
use crate::{Error, Repo, Result};
use serde::Serialize;
use std::collections::BTreeMap;
use std::ffi::OsString;
use std::fs;
use std::path::Path;
use std::process::Command;

mod build;
pub(crate) mod ffi;
mod generation;
pub(crate) mod ts;

pub fn execute(repo: &Repo, args: Vec<OsString>) -> Result<()> {
	let mut args = args.into_iter();
	let suite = args.next();
	let args = args.collect::<Vec<_>>();
	match suite.as_deref().and_then(|s| s.to_str()) {
		Some("build") => build::execute(repo, strings(args)?),
		Some("generation") => generation::execute(repo, strings(args)?),
		Some("ts") => crate::ts::parse("bench".as_ref(), args)?.run(repo),
		Some("ffi") => {
			let mut args = args;
			let task = match args.first().and_then(|s| s.to_str()) {
				Some("--smoke") if args.len() == 1 => return ffi::smoke(repo),
				Some("sim") => "count",
				Some("build" | "run" | "android") => &format!("bench-{}", args.remove(0).to_string_lossy()),
				_ => "bench",
			};
			crate::ffi::parse(task.as_ref(), args)?.run(repo, repo.root())
		}
		_ => Err(Error::msg(
			"usage: just xtask bench build|ffi|generation|ts [args...]".into(),
		)),
	}
}

fn strings(args: Vec<OsString>) -> Result<Vec<String>> {
	args.into_iter()
		.map(|s| {
			s.into_string()
				.map_err(|s| Error::msg(format!("expected UTF-8: {s:?}")))
		})
		.collect()
}

fn value(args: &mut impl Iterator<Item = String>, flag: &str) -> Result<String> {
	args.next()
		.filter(|s| !s.is_empty())
		.ok_or_else(|| Error::msg(format!("{flag} needs a value")))
}
fn count(s: &str) -> Result<usize> {
	s.parse()
		.ok()
		.filter(|n| *n > 0)
		.ok_or_else(|| Error::msg(format!("expected a positive count, got {s:?}")))
}
fn number(s: &str) -> Result<f64> {
	s.parse::<f64>()
		.ok()
		.filter(|n| n.is_finite())
		.ok_or_else(|| Error::msg(format!("invalid measurement {s:?}")))
}
fn median(mut xs: Vec<f64>) -> f64 {
	xs.sort_by(f64::total_cmp);
	f64::midpoint(xs[(xs.len() - 1) / 2], xs[xs.len() / 2])
}
fn text(cmd: &mut Command) -> Result<String> {
	String::from_utf8(crate::project::output(cmd)?).map_err(|e| Error::msg(format!("{}: {e}", crate::show(cmd))))
}
fn json(bytes: &[u8]) -> Result<serde_json::Value> {
	serde_json::from_slice(bytes).map_err(|e| Error::msg(format!("invalid JSON: {e}")))
}
fn write_json(path: &Path, data: &impl Serialize) -> Result<()> {
	fs::write(
		path,
		serde_json::to_vec_pretty(data).map_err(|e| Error::msg(e.to_string()))?,
	)?;
	Ok(())
}

#[derive(Default, Serialize)]
struct Sample {
	metrics: BTreeMap<String, BTreeMap<String, Reading>>,
	#[serde(skip)]
	units: BTreeMap<String, String>,
}
#[derive(Serialize)]
struct Reading {
	value: f64,
}

impl Sample {
	fn add(&mut self, key: &str, metric: &str, unit: &str, value: f64) -> Result<()> {
		if !value.is_finite()
			|| self.units.insert(metric.into(), unit.into()).is_some_and(|u| u != unit)
			|| self
				.metrics
				.entry(key.into())
				.or_default()
				.insert(metric.into(), Reading { value })
				.is_some()
		{
			return Err(Error::msg(format!(
				"invalid or duplicate metric {key} {metric} ({unit})"
			)));
		}
		Ok(())
	}
	fn publish(self, dir: &Path, markdown: &str) -> Result<()> {
		if self.metrics.is_empty() {
			return Err(Error::msg("empty benchmark".into()));
		}
		let units = &self.units;
		write_json(
			&dir.join("metrics.json"),
			&serde_json::json!({"samples":[&self],"units":units}),
		)?;
		fs::write(dir.join("report.md"), markdown)?;
		print!("{markdown}");
		Ok(())
	}
}

struct Timing {
	wall: f64,
	cpu: f64,
	rss: u64,
	load: f64,
	stdout: String,
}

#[cfg(unix)]
fn load() -> Result<f64> {
	let mut avg = 0.;
	// SAFETY: one writable double for the one-minute sample.
	if unsafe { libc::getloadavg(&mut avg, 1) } != 1 {
		return Err(Error::msg("load average unavailable".into()));
	}
	Ok(avg)
}
#[cfg(not(unix))]
fn load() -> Result<f64> {
	Err(Error::msg("load sampling needs Unix".into()))
}

#[cfg(unix)]
fn timed(cmd: &mut Command) -> Result<Timing> {
	use std::io::{Read, Seek};
	use std::os::unix::process::ExitStatusExt;
	let mut output = tempfile::tempfile()?;
	cmd.stdout(output.try_clone()?);
	let before = load()?;
	let start = std::time::Instant::now();
	let child = crate::spawn(cmd)?;
	let mut status = 0;
	let mut usage = std::mem::MaybeUninit::uninit();
	// wait4 isolates this command's peak RSS. RUSAGE_CHILDREN would retain earlier peaks.
	loop {
		// SAFETY: we own this unreaped child and both output pointers are live.
		if unsafe { libc::wait4(child.id() as _, &mut status, 0, usage.as_mut_ptr()) } >= 0 {
			break;
		}
		let err = std::io::Error::last_os_error();
		if err.kind() != std::io::ErrorKind::Interrupted {
			return Err(err.into());
		}
	}
	let wall = start.elapsed().as_secs_f64();
	let load = f64::midpoint(before, load()?);
	// SAFETY: a successful blocking wait4 initialized both outputs.
	let usage = unsafe { usage.assume_init() };
	let seconds = |t: libc::timeval| t.tv_sec as f64 + t.tv_usec as f64 / 1e6;
	let mut stdout = String::new();
	output.rewind()?;
	output.read_to_string(&mut stdout)?;
	let status = std::process::ExitStatus::from_raw(status);
	if !status.success() {
		eprint!("{stdout}");
		crate::status(cmd, status)?;
	}
	Ok(Timing {
		wall,
		cpu: seconds(usage.ru_utime) + seconds(usage.ru_stime),
		rss: usage.ru_maxrss as u64 * if cfg!(target_os = "macos") { 1 } else { 1024 },
		load,
		stdout,
	})
}
#[cfg(not(unix))]
fn timed(_: &mut Command) -> Result<Timing> {
	Err(Error::msg("benchmark timing needs Unix".into()))
}

fn stamp() -> Result<u128> {
	std::time::SystemTime::now()
		.duration_since(std::time::UNIX_EPOCH)
		.map(|t| t.as_nanos())
		.map_err(|e| Error::msg(e.to_string()))
}

fn uncached(cmd: &mut Command) -> Result<()> {
	let shim = std::env::var_os("RUST2_CARGO_SHIM").map(std::path::PathBuf::from);
	if let Some(shim) = shim {
		let path = cmd
			.get_envs()
			.find_map(|(k, v)| if k == "PATH" { v } else { None })
			.ok_or_else(|| Error::msg("missing nightly PATH".into()))?;
		let path = std::env::join_paths(std::env::split_paths(path).filter(|p| p != &shim))
			.map_err(|e| Error::msg(e.to_string()))?;
		cmd.env("PATH", path);
	}
	cmd.env_remove("RUSTC_WRAPPER")
		.env_remove("CARGO")
		.env_remove("RUST2_CARGO_SHIM");
	Ok(())
}
