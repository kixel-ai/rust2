//! Build every route, check the host against wasm32, then run each JS engine in isolation.
use super::*;
use crate::{Toolchain::Nightly, clear, run};
use serde::Deserialize;
use serde_json::{Value, json};
use std::{
	io::{Seek, Write},
	path::PathBuf,
};

const CODEC: &[&str] = &[
	"native",
	"wasm",
	"wasm copy-in",
	"wasm copy-out",
	"wasm checked",
	"wasm2js",
	"rust2-wasm",
	"hand-written",
	"translated",
	"A/A",
];
const HANDOFF: &[&str] = &[
	"native",
	"wasm",
	"wasm checked",
	"wasm2js",
	"rust2-wasm",
	"hand-written",
	"translated",
	"spawned",
	"A/A",
];

struct Suite<'a> {
	repo: &'a Repo,
	exporter: crate::driver::Driver<'a>,
	dir: PathBuf,
	out: PathBuf,
	rounds: usize,
	ms: usize,
}
impl Suite<'_> {
	fn cmd(&self, name: &str) -> Result<Command> {
		let mut cmd = self.repo.command(Nightly, name)?;
		cmd.current_dir(&self.dir)
			.env("RUST2_STD", self.repo.root().join("ffi/std"));
		Ok(cmd)
	}
	fn build(&self, name: &str, translation: &str) -> Result<Value> {
		let dir = self.out.join("build");
		let scratch = self.out.join("scratch");
		let wasm = dir.join(format!("{name}.wasm"));
		let checked = dir.join(format!("{name}-checked.wasm"));
		let lowered = dir.join(format!("{name}-wasm2js.mjs"));
		let export = dir.join(format!("{name}-web"));
		let exported = dir.join(format!("{name}-web.wasm"));
		// Keep the previous run available until Bun bundles --route, even from this same output.
		let translated = dir.join(translation);
		let mut steps = vec![];
		let mut step = |label: &str, cmd: &mut Command| -> Result<()> {
			clear(&scratch)?;
			uncached(cmd)?;
			let t = timed(cmd.env("CARGO_TARGET_DIR", &scratch))?;
			steps.push(json!({"step":label,"wall":t.wall,"cpu":t.cpu}));
			Ok(())
		};
		for (label, profile, dest) in [
			("wasm", "wasm-release", &wasm),
			("wasm checked", "wasm-checked", &checked),
		] {
			step(
				label,
				self.cmd("cargo")?.args([
					"build",
					"--locked",
					"--quiet",
					"--manifest-path",
					"fixtures/Cargo.toml",
					"--package",
					&format!("{name}-fixture"),
					"--features",
					"bench",
					"--target",
					"wasm32-unknown-unknown",
					"--profile",
					profile,
				]),
			)?;
			fs::copy(
				scratch.join(format!("wasm32-unknown-unknown/{profile}/{name}_fixture.wasm")),
				dest,
			)?;
		}
		step(
			"wasm2js",
			self.cmd("wasm2js")?
				.args([
					"-O",
					"--enable-bulk-memory",
					"--enable-bulk-memory-opt",
					"--enable-nontrapping-float-to-int",
					"--enable-sign-ext",
					"--enable-mutable-globals",
					"--enable-reference-types",
					"--enable-multivalue",
				])
				.arg(&checked)
				.arg("-o")
				.arg(&lowered),
		)?;
		clear(&export)?;
		step(
			"rust2-ffi",
			self.exporter
				.command()?
				.current_dir(&self.dir)
				.env("RUST2_STD", self.repo.root().join("ffi/std"))
				.arg("--manifest-path")
				.arg(self.dir.join(format!("fixtures/{name}/web/Cargo.toml")))
				.args(["--target", "wasm32-wasip1", "--out"])
				.arg(&export),
		)?;
		step(
			"export's build",
			self.cmd("cargo")?
				.args(["build", "--locked", "--quiet", "--manifest-path"])
				.arg(export.join("Cargo.toml"))
				.args([
					"--target",
					"wasm32-wasip1",
					"--profile",
					"wasm-checked",
					"--features",
					"web",
				]),
		)?;
		fs::copy(
			scratch.join(format!("wasm32-wasip1/wasm-checked/{name}_web.wasm")),
			&exported,
		)?;
		clear(&translated)?;
		step(
			"rust2-ts",
			self.cmd("../target/release/rust2-ts")?
				.arg("--config")
				.arg(self.dir.join(format!("fixtures/{name}/ts.toml")))
				.arg("--out")
				.arg(&translated),
		)?;
		clear(&scratch)?;
		Ok(
			json!({"wasm":wasm,"checked":checked,"lowered":lowered,"export":export,"exported":exported,"translated":translated,"steps":steps}),
		)
	}

	fn native(&self, bin: &str, list: &[Workload], expected: &[String]) -> Result<Vec<TimingRow>> {
		let mut input = tempfile::tempfile()?;
		let key = |w: &Workload| format!("{}/{}", w.name, w.op).replace(' ', "-");
		for w in list {
			writeln!(input, "{} {}", key(w), w.input)?;
		}
		input.rewind()?;
		let output = text(
			self.cmd(bin)?
				.args([self.ms.to_string(), self.rounds.to_string()])
				.stdin(input),
		)?;
		if output.lines().count() != list.len() || expected.len() != list.len() || list.is_empty() {
			return Err(Error::msg(format!("wrong native result count from {bin}")));
		}
		list.iter()
			.zip(output.lines())
			.zip(expected)
			.map(|((w, line), want)| {
				let parts = line.split_whitespace().collect::<Vec<_>>();
				let [name, calls, ns, got] = parts[..] else {
					return Err(Error::msg(format!("bad native result for {}", key(w))));
				};
				if name != key(w) || got != want {
					return Err(Error::msg(format!("native Rust differs from wasm32 for {}", key(w))));
				}
				let ns = ns
					.split(',')
					.map(|n| number(n).map(|t| t / w.items as f64))
					.collect::<Result<Vec<_>>>()?;
				Ok(TimingRow {
					workload: w.name.clone(),
					op: w.op.clone(),
					route: "native".into(),
					calls: count(calls)?,
					ns,
				})
			})
			.collect()
	}
}

#[derive(Deserialize)]
struct Workload {
	name: String,
	op: String,
	items: usize,
	input: String,
}
#[derive(Deserialize)]
struct Workloads {
	workloads: Vec<Workload>,
	handoffs: Vec<Workload>,
	route: Option<String>,
}
#[derive(Deserialize, Serialize)]
struct TimingRow {
	workload: String,
	op: String,
	route: String,
	calls: usize,
	ns: Vec<f64>,
}
#[derive(Deserialize, Serialize)]
struct Cold {
	route: String,
	ms: Vec<f64>,
}
#[derive(Deserialize, Serialize)]
struct Starts {
	codec: Vec<Cold>,
	handoff: Vec<Cold>,
}
#[derive(Deserialize, Serialize)]
struct Engine {
	engine: String,
	timings: Vec<TimingRow>,
	cold: Starts,
}
#[derive(Deserialize, Serialize)]
struct Size {
	route: String,
	raw: u64,
	gzip: u64,
	built: bool,
	wall: f64,
	cpu: f64,
}
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Bundle {
	sizes: Vec<Size>,
	task_sizes: Vec<Size>,
	expected: Vec<String>,
	handoff: Vec<String>,
}
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct Report {
	seed: u32,
	native: Vec<TimingRow>,
	engines: Vec<Engine>,
	sizes: Vec<Size>,
	task_sizes: Vec<Size>,
}
fn decode<T: serde::de::DeserializeOwned>(bytes: &[u8]) -> Result<T> {
	serde_json::from_slice(bytes).map_err(|e| Error::msg(format!("benchmark JSON: {e}")))
}

#[derive(Debug, PartialEq, Eq, Default)]
pub(crate) struct Options {
	pub checkout: Option<PathBuf>,
	pub route: Option<String>,
	pub smoke: bool,
	pub seed: Option<u32>,
	pub rounds: Option<usize>,
	pub ms: Option<usize>,
	pub filter: Option<String>,
}

impl Options {
	pub fn parse(args: Vec<OsString>) -> Result<Self> {
		let mut opts = Self::default();
		let mut args = strings(args)?.into_iter();
		while let Some(word) = args.next() {
			let (flag, inline) = word
				.split_once('=')
				.map_or((word.as_str(), None), |(k, v)| (k, Some(v)));
			let mut next = || match inline {
				None => value(&mut args, flag),
				Some("") => Err(Error::msg(format!("{flag} needs a value"))),
				Some(s) => Ok(s.to_owned()),
			};
			match flag {
				"--smoke" if inline.is_none() => opts.smoke = true,
				"--seed" => opts.seed = Some(next()?.parse().map_err(|_| Error::msg("--seed needs a u32".into()))?),
				"--rounds" => opts.rounds = Some(count(&next()?)?),
				"--sample-ms" => opts.ms = Some(count(&next()?)?),
				"--filter" => opts.filter = Some(next()?),
				"--route" if opts.route.is_none() => opts.route = Some(next()?),
				_ if !word.starts_with('-') && opts.checkout.is_none() => {
					opts.checkout = (!word.is_empty()).then(|| word.into())
				}
				_ => return Err(Error::msg(format!("unexpected bench argument {word:?}"))),
			}
		}
		Ok(opts)
	}
}

pub(crate) fn execute(repo: &Repo, src: &Path, options: Options) -> Result<()> {
	let smoke = options.smoke;
	let dir = repo.root().join("nightly/ts");
	let out = dir.join(if smoke { "target/bench-smoke" } else { "target/bench" });
	fs::create_dir_all(out.join("build"))?;
	let suite = Suite {
		exporter: crate::ffi::build_exporter(repo, true)?,
		repo,
		dir,
		out,
		ms: options.ms.unwrap_or(2),
		rounds: options.rounds.unwrap_or(if smoke { 1 } else { 25 }),
	};
	let out = &suite.out;
	let engines: &[&str] = if smoke {
		&["node", "bun"]
	} else {
		&["node", "bun", "chromium", "firefox"]
	};
	for tool in engines.iter().copied().chain(["wasm2js"]) {
		crate::toolchain::find(tool, std::env::var_os("PATH").as_deref())?;
	}
	for args in [
		&["--bins"][..],
		&[
			"--manifest-path",
			"fixtures/Cargo.toml",
			"--target-dir",
			"../target",
			"--package",
			"codec-fixture",
			"--example",
			"bench",
		],
		&[
			"--manifest-path",
			"fixtures/Cargo.toml",
			"--target-dir",
			"../target",
			"--package",
			"task-fixture",
			"--example",
			"handoff",
		],
	] {
		run(suite
			.cmd("cargo")?
			.args(["build", "--locked", "--quiet", "--release"])
			.args(args))?;
	}
	run(suite.cmd("bun")?.current_dir(src).args([
		"install",
		"--frozen-lockfile",
		"--ignore-scripts",
		"--filter",
		"@moq/net",
	]))?;
	clear(&out.join("std"))?;
	run(suite.exporter.command()?.arg("--std").arg(out.join("std")))?;
	let seed = options.seed.unwrap_or(stamp()? as u32);
	let build = json!({
		"checkout": src,
		"codec": suite.build("codec","translated")?,
		"task": suite.build("task","task")?,
		"sampleMs": suite.ms,
		"rounds": suite.rounds,
		"seed": seed,
		"routes": CODEC.iter().chain(HANDOFF).collect::<Vec<_>>(),
		"route": options.route,
		"filter": options.filter.as_deref().or(smoke.then_some("varint/quic/1B")),
	});
	write_json(&out.join("build.json"), &build)?;
	run(suite.cmd("bun")?.arg("bench/main.ts").arg(out))?;
	for name in ["translated", "task"] {
		clear(&out.join(name))?;
		fs::rename(out.join("build").join(name), out.join(name))?;
	}
	let config: Workloads = decode(&fs::read(out.join("workloads.json"))?)?;
	let bundle: Bundle = decode(&fs::read(out.join("bundle.json"))?)?;
	let mut native = suite.native("../target/release/examples/bench", &config.workloads, &bundle.expected)?;
	native.extend(suite.native("../target/release/examples/handoff", &config.handoffs, &bundle.handoff)?);
	let mut results = vec![];
	for &engine in engines {
		let mut cmd = if matches!(engine, "node" | "bun") {
			let mut cmd = suite.cmd(engine)?;
			cmd.arg(out.join("entry.js"));
			cmd
		} else {
			let mut cmd = suite.cmd("bun")?;
			cmd.arg("bench/main.ts").arg(out).arg(engine);
			cmd
		};
		results.push(decode(&crate::project::output(&mut cmd)?)?);
	}
	let report = Report {
		seed,
		native,
		engines: results,
		sizes: bundle.sizes,
		task_sizes: bundle.task_sizes,
	};
	write_json(&out.join("report.json"), &report)?;
	let mut host = text(suite.cmd("bun")?.args([
		"-e",
		r#"
		const os = require("node:os");
		console.log([os.cpus()[0].model, os.cpus().length + " threads", (os.totalmem()/2**30).toFixed(0) + " GiB",
			process.platform + " " + os.release() + " " + process.arch].join(", "));
	"#,
	]))?;
	if cfg!(target_os = "linux")
		&& let Some(model) = text(&mut suite.cmd("lscpu")?)?
			.lines()
			.find_map(|l| l.strip_prefix("Model name:"))
		&& let Some((_, rest)) = host.split_once(',')
	{
		host = format!("{},{}", model.trim(), rest);
	}
	let md = format!(
		"# rust2-ts benchmark\n\n- Host: {}- Rust: {}- {}- moq: {}",
		host,
		text(suite.cmd("rustc")?.arg("-V"))?,
		text(suite.cmd("wasm2js")?.arg("--version"))?,
		text(suite.cmd("git")?.current_dir(src).args(["rev-parse", "HEAD"]))?
	);
	suite.render(md, &report, &config)
}

fn percent(x: f64) -> String {
	format!("{:.*}%", usize::from(x < 0.1), x * 100.)
}
fn cell(xs: &[f64], rounds: usize) -> Result<(f64, String)> {
	if xs.len() != rounds || xs.iter().any(|v| !v.is_finite() || *v <= 0.) {
		return Err(Error::msg("invalid or incomplete TS timing".into()));
	}
	let mut sorted = xs.to_vec();
	sorted.sort_by(f64::total_cmp);
	let at = |q: f64| sorted[(q * (sorted.len() - 1) as f64).round() as usize];
	let median = at(0.5);
	let spread = (at(0.75) - at(0.25)) / 2. / median;
	let digits = 10f64.powf(2. - median.log10().floor());
	Ok((
		median,
		format!("{} ±{}", (median * digits).round() / digits, percent(spread)),
	))
}
impl Suite<'_> {
	fn render(&self, mut md: String, r: &Report, config: &Workloads) -> Result<()> {
		let mut sample = Sample::default();
		for e in &r.engines {
			md += &format!("- {}\n", e.engine);
		}
		md += &format!(
			"\nNanoseconds per item, median of {} samples of at least {} ms ± half the interquartile range. Fresh workers run the JS routes in random order from seed {}. A/A repeats the translation. Native runs in fixed order.\n",
			self.rounds, self.ms, r.seed
		);
		if let Some(extra) = &config.route {
			md += &format!("`{extra}` is the translation from --route.\n");
		}
		for (name, sizes, list, columns) in [
			("codec", &r.sizes, &config.workloads, CODEC),
			("handoff", &r.task_sizes, &config.handoffs, HANDOFF),
		] {
			if name == "codec" {
				md += "\n## Size and build\n\nEach step builds from an empty target without a compiler cache. JS sizes include minification by Bun. rust2-wasm includes its module and binding. wasm2js includes building checked wasm.\n";
			} else {
				md += "\n## Cold start\n\nMilliseconds from loading a route in a fresh worker to its first result, including fetching and compiling its files.\n";
				for e in &r.engines {
					md += &format!(
						"\n### {}\n\n| route | codec | handoff |\n| --- | ---: | ---: |\n",
						e.engine
					);
					let mut seen = std::collections::BTreeSet::new();
					for c in e.cold.codec.iter().chain(&e.cold.handoff) {
						if !seen.insert(&c.route) {
							continue;
						}
						md += &format!("| {} |", c.route);
						for (kind, rows) in [("codec", &e.cold.codec), ("handoff", &e.cold.handoff)] {
							let mut value = String::new();
							if let Some(cold) = rows.iter().find(|row| row.route == c.route) {
								let (ms, s) = cell(&cold.ms, self.rounds)?;
								sample.add(&format!("ts::{}::{kind}::{}", e.engine, c.route), "cold", "ms", ms)?;
								value = s;
							}
							md += &format!(" {value} |");
						}
						md.push('\n');
					}
				}
				md += "\n## Async handoff\n\nNanoseconds per handoff through the stated depth of async functions. Native, wasm and translated poll on wake. Spawned polls from a microtask. Hand-written uses promises.\n";
			}
			md += "\n| route | raw | gzip | build wall s | build CPU s |\n| --- | ---: | ---: | ---: | ---: |\n";
			for s in sizes {
				let key = format!("ts::build::{name}::{}", s.route);
				sample.add(&key, "raw", "bytes", s.raw as f64)?;
				sample.add(&key, "gzip", "bytes", s.gzip as f64)?;
				let time = if s.built {
					sample.add(&key, "wall", "s", s.wall)?;
					sample.add(&key, "cpu", "s", s.cpu)?;
					format!("{:.2} | {:.2}", s.wall, s.cpu)
				} else {
					" | ".into()
				};
				md += &format!("| {} | {} | {} | {time} |\n", s.route, s.raw, s.gzip);
			}
			let mut routes = columns.to_vec();
			if let Some(extra) = &config.route {
				routes.push(extra);
			}
			for e in &r.engines {
				let mut table = if name == "codec" {
					"| workload | op | ".to_owned()
				} else {
					"| depth | ".to_owned()
				};
				table += &format!(
					"{} | translated ÷ rust2-wasm | translated ÷ hand-written |\n|{}{}\n",
					routes.join(" | "),
					if name == "codec" { " --- | --- |" } else { " --- |" },
					" ---: |".repeat(routes.len() + 2)
				);
				let mut aa = vec![];
				let mut families = BTreeMap::new();
				for w in list {
					table += &if name == "codec" {
						format!("| {} | {} |", w.name, w.op)
					} else {
						format!("| {} |", w.name.trim_start_matches("depth "))
					};
					let mut medians = BTreeMap::new();
					for &route in &routes {
						let t = r
							.native
							.iter()
							.chain(&e.timings)
							.find(|t| t.workload == w.name && t.op == w.op && t.route == route)
							.ok_or_else(|| Error::msg(format!("missing {route} timing for {} {}", w.name, w.op)))?;
						let (n, s) = cell(&t.ns, self.rounds)?;
						sample.add(
							&format!("ts::{}::{name}::{}::{}::{route}", e.engine, w.name, w.op),
							"time",
							"ns",
							n,
						)?;
						medians.insert(route, n);
						table += &format!(" {s} |");
					}
					let ratio = medians["A/A"] / medians["translated"];
					aa.push((ratio - 1.).abs());
					families
						.entry((w.name.split('/').next(), &w.op))
						.or_insert_with(Vec::new)
						.push(ratio.ln());
					for route in ["rust2-wasm", "hand-written"] {
						table += &format!(" {:.2} |", medians["translated"] / medians[route]);
					}
					table.push('\n');
				}
				if name == "codec" {
					aa.sort_by(f64::total_cmp);
					let family = families
						.values()
						.map(|xs| ((xs.iter().sum::<f64>() / xs.len() as f64).exp() - 1.).abs())
						.fold(0., f64::max);
					md += &format!(
						"\n## {}\n\nA/A differs from translated by {} at the median workload, {} at most, and {} at most over a family's geometric mean.\n\n",
						e.engine,
						percent(aa[aa.len() / 2]),
						percent(aa[aa.len() - 1]),
						percent(family)
					);
				} else {
					md += &format!("\n### {}\n\n", e.engine);
				}
				md += &table;
			}
		}
		sample.publish(&self.out, &md)
	}
}

#[cfg(test)]
mod test;
