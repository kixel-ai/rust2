//! Compare moq's Nix release derivations with the same features on a private mbx store.
use super::*;
use sha2::{Digest, Sha256};
use std::collections::BTreeSet;

#[derive(Deserialize)]
struct Spec {
	git: String,
	rev: String,
	packages: [String; 2],
	hub: String,
	bump: Vec<String>,
}
const VARIANTS: [&str; 2] = ["crate2nix", "cargo-mbx"];
const SCENARIOS: [&str; 4] = ["clean", "second-package", "edit-hub", "lock-bump"];

struct Tools<'a> {
	run: &'a Run,
	toolchain: OsString,
	mbx: String,
	generator: String,
	features: Value,
	flags: String,
	eval: Vec<String>,
	nix: Vec<String>,
}

pub(super) fn execute(r: &Run, mut variants: Vec<String>, patch: Option<PathBuf>) -> Result<()> {
	if variants.is_empty() {
		variants = VARIANTS.map(String::from).to_vec();
	}
	if variants.iter().collect::<BTreeSet<_>>().len() != variants.len()
		|| variants.iter().any(|s| !VARIANTS.contains(&s.as_str()))
	{
		return Err(Error::msg(format!("expected variants {VARIANTS:?}")));
	}
	let spec: Spec = config("bench/build/nix.toml")?;
	r.checkout(&spec.git, &spec.rev)?;
	let apply = || -> Result<()> {
		if let Some(p) = &patch {
			run(r.cmd("git").args(["apply", "--index"]).arg(p))?;
		}
		Ok(())
	};
	apply()?;
	let eval = vec![
		"--impure".into(),
		"-f".into(),
		r.bench.join("nix.nix").display().to_string(),
		"--argstr".into(),
		"src".into(),
		r.src.display().to_string(),
	];
	let tool = |name: &str| -> Result<String> {
		Ok(text(
			r.cmd("nix")
				.args(["build", "--no-link", "--print-out-paths"])
				.args(&eval)
				.arg(name),
		)?
		.trim()
		.into())
	};
	let bin = PathBuf::from(tool("toolchain")?).join("bin");
	let mbx = format!("{}/bin/mbx", tool("mbx")?);
	let generator = format!("{}/bin/crate2nix", tool("generator")?);
	let features = json(&crate::project::output(
		r.cmd("nix").args(["eval", "--json"]).args(&eval).arg("packages"),
	)?)?;
	let flags = text(
		r.cmd("nix")
			.args(["eval", "--raw"])
			.args(&eval)
			.args(["rustflags", "--apply", "toString"]),
	)?;
	let mut h = host()?;
	h["moq"] = json!(spec.rev);
	h["patch"] = if let Some(p) = &patch {
		json!(format!(
			"{} {}",
			p.file_name().unwrap().to_string_lossy(),
			Sha256::digest(fs::read(p)?)[..6]
				.iter()
				.map(|byte| format!("{byte:02x}"))
				.collect::<String>()
		))
	} else {
		json!("")
	};
	h["nix"] = json!(version("nix")?);
	h["rustc"] = json!(version(&bin.join("rustc").display().to_string())?);
	h["mbx"] = json!(version(&mbx)?);
	h["crate2nix"] = json!(version(&generator)?);
	write_json(&r.out.join("host.json"), &h)?;
	let dir = r.work.path().join("crate2nix");
	let nix = vec![
		"nix".into(),
		"--store".into(),
		dir.join("store").display().to_string(),
		"--option".into(),
		"build-dir".into(),
		dir.join("build").display().to_string(),
		"--option".into(),
		"substituters".into(),
		"https://cache.nixos.org".into(),
		"--option".into(),
		"max-jobs".into(),
		string(&h["cpus"])?.into(),
		"--option".into(),
		"cores".into(),
		"0".into(),
	];
	let tools = Tools {
		run: r,
		toolchain: path_with(&bin)?,
		mbx,
		generator,
		features,
		flags,
		eval,
		nix,
	};
	for (index, variant) in variants.iter().enumerate() {
		if index != 0 {
			run(r.cmd("git").args(["reset", "-q", "--hard", &spec.rev]))?;
			run(r.cmd("git").args(["clean", "-qfdx"]))?;
			apply()?;
		}
		let dir = r.work.path().join(variant);
		let cargo = variant == "cargo-mbx";
		if cargo {
			fs::create_dir_all(dir.join("config/mbx"))?;
			fs::write(
				dir.join("config/mbx/config.toml"),
				"incremental = false\nlearned_incremental = false\nshared_incremental = false\n",
			)?;
		} else {
			fs::create_dir_all(dir.join("build"))?;
		}
		for scenario in SCENARIOS {
			if scenario == "edit-hub" {
				r.edit(std::slice::from_ref(&spec.hub))?;
			}
			if scenario == "lock-bump" {
				run(r.cmd("git").args(["checkout", "-q", "--", &spec.hub]))?;
				run(r
					.cmd("cargo")
					.env("PATH", &tools.toolchain)
					.args(["update", "-q"])
					.args(&spec.bump))?;
			}
			if matches!(scenario, "clean" | "lock-bump") {
				if cargo {
					run(tools.cargo("cargo").args(["fetch", "--locked", "-q"]))?;
				} else {
					let lock = if scenario == "clean" { "pinned" } else { "bumped" };
					let mut cmd = r.cmd("hyperfine");
					cmd.env("PATH", &tools.toolchain);
					let mut m = tools.time(
						cmd,
						&format!("crate2nix.generate-{lock}"),
						&[
							tools.generator.clone(),
							"generate".into(),
							"-f".into(),
							"Cargo.toml".into(),
							"-o".into(),
							"rs/Cargo.nix".into(),
							"-h".into(),
							"rs/crate-hashes.json".into(),
						],
					)?;
					m["lock"] = json!(lock);
					append(&r.out.join("generate.jsonl"), &m)?;
				}
			}
			let package = &spec.packages[usize::from(scenario == "second-package")];
			let mut record = if cargo {
				tools.cargo_step(scenario, package)?
			} else {
				tools.nix_step(scenario, package)?
			};
			record["variant"] = json!(variant);
			record["scenario"] = json!(scenario);
			record["package"] = json!(package);
			append(&r.out.join("results.jsonl"), &record)?;
		}
		run(Command::new("chmod").args(["-R", "u+w"]).arg(&dir))?;
		clear(&dir)?;
	}
	report(&r.out, &h)
}

impl Tools<'_> {
	fn time(&self, cmd: Command, tag: &str, args: &[String]) -> Result<Value> {
		let m = self.run.measure(cmd, tag, &shell(args), false)?;
		Ok(
			json!({"wall":m["time_wall_clock"]["value"],"cpu":m["time_cpu"]["value"],"rss":m["memory_peak_resident"]["value"],"instructions":m["instructions"]["value"]}),
		)
	}
	fn cargo(&self, program: &str) -> Command {
		let dir = self.run.work.path().join("cargo-mbx");
		let mut cmd = self.run.cmd(program);
		cmd.env("XDG_CONFIG_HOME", dir.join("config"))
			.env("MBX_CACHE_DIR", dir.join("mbx"))
			.env("MBX_GC_AUTO", "0")
			.env("MBX_STATS_REPORT", dir.join("report.json"))
			.env("CARGO_TARGET_DIR", dir.join("target"))
			.env("PATH", &self.toolchain)
			.env("RUSTFLAGS", &self.flags)
			.env("CI", "true");
		cmd
	}
	fn cargo_step(&self, step: &str, package: &str) -> Result<Value> {
		let dir = self.run.work.path().join("cargo-mbx");
		clear(&dir.join("target"))?;
		let path = dir.join("report.json");
		if path.try_exists()? {
			fs::remove_file(&path)?;
		}
		let features = array(&self.features[package])?
			.iter()
			.map(string)
			.collect::<Result<Vec<_>>>()?
			.join(",");
		let build = self.time(
			self.cargo("hyperfine"),
			&format!("cargo-mbx.{step}.build"),
			&[
				self.mbx.as_str(),
				"build",
				"--release",
				"--locked",
				"--offline",
				"-p",
				package,
				"--features",
				&features,
			]
			.map(String::from),
		)?;
		let stats: Value = read(&path)?;
		Ok(
			json!({"build":build,"eval":null,"compiled":num(&stats["misses"])?+num(&stats["unconsulted"])?,"restored":num(&stats["hits"])?}),
		)
	}
	fn nix_step(&self, step: &str, package: &str) -> Result<Value> {
		let tag = format!("crate2nix.{step}");
		let mut args = self.nix.clone();
		args.extend(["eval".into(), "--raw".into()]);
		args.extend(self.eval.clone());
		args.push(format!("crate2nix.{package}.drvPath"));
		let eval = self.time(self.run.cmd("hyperfine"), &format!("{tag}.eval"), &args)?;
		let log = fs::read_to_string(self.run.log(&format!("{tag}.eval")))?;
		let drv = log
			.split_whitespace()
			.rfind(|s| s.starts_with("/nix/store/") && s.ends_with(".drv"))
			.ok_or_else(|| Error::msg(format!("no derivation for {tag}")))?;
		let nix = || {
			let mut cmd = self.run.cmd("nix");
			cmd.args(&self.nix[1..]);
			cmd
		};
		let closure = json(&crate::project::output(nix().args(["derivation", "show", "-r", drv]))?)?;
		let (crates, inputs) = prereqs(&closure)?;
		let log = fs::File::create(self.run.log(&format!("{tag}.prereqs")))?;
		run(nix()
			.args(["build", "--no-link"])
			.args(inputs)
			.stdout(log.try_clone()?)
			.stderr(log))?;
		let output = format!("{drv}^out");
		let mut dry = nix();
		let result = dry.args(["build", "--dry-run", &output]).output()?;
		crate::status(&dry, result.status)?;
		let compiled = [result.stdout, result.stderr]
			.iter()
			.map(|bytes| {
				String::from_utf8_lossy(bytes)
					.lines()
					.filter(|s| crates.contains(s.trim().trim_start_matches("/nix/store/")))
					.count()
			})
			.sum::<usize>();
		let mut args = self.nix.clone();
		args.extend(["build".into(), "--no-link".into(), "-L".into(), output]);
		let build = self.time(self.run.cmd("hyperfine"), &format!("{tag}.build"), &args)?;
		Ok(json!({"eval":eval,"build":build,"compiled":compiled,"restored":null}))
	}
}

pub(super) fn prereqs(closure: &Value) -> Result<(BTreeSet<&str>, BTreeSet<String>)> {
	let drvs = closure
		.get("derivations")
		.unwrap_or(closure)
		.as_object()
		.ok_or_else(|| Error::msg("missing derivations".into()))?;
	let mut crates = BTreeSet::new();
	let mut inputs = BTreeSet::new();
	for (name, d) in drvs {
		if d["env"]["crateName"].is_null() {
			continue;
		}
		crates.insert(name.trim_start_matches("/nix/store/"));
		let deps = d["inputs"]
			.get("drvs")
			.unwrap_or(&d["inputDrvs"])
			.as_object()
			.ok_or_else(|| Error::msg(format!("{name}: missing inputs")))?;
		for (dep, outputs) in deps {
			if drvs.get(dep).is_some_and(|d| !d["env"]["crateName"].is_null()) {
				continue;
			}
			let outputs = array(outputs.get("outputs").unwrap_or(outputs))?
				.iter()
				.map(string)
				.collect::<Result<Vec<_>>>()?
				.join(",");
			inputs.insert(format!(
				"/nix/store/{}^{outputs}",
				dep.trim_start_matches("/nix/store/")
			));
		}
	}
	if inputs.is_empty() {
		return Err(Error::msg("no crate prerequisites in Nix derivations".into()));
	}
	Ok((crates, inputs))
}

pub(super) fn report(out: &Path, h: &Value) -> Result<()> {
	let mut rows = lines::<Value>(&out.join("results.jsonl"))?;
	rows.sort_by(|a, b| a["variant"].as_str().cmp(&b["variant"].as_str()));
	let get = |key: &str| h[key].as_str().unwrap_or("missing");
	let mut md = format!(
		"# Nix build benchmark\n\n{} on {} ({} CPUs, {}), {}.\nrust2 `{}`; moq `{}` {}; {}; {}; {}; {}.\n\nEach variant starts clean, reusing its store for later steps. CPU includes child processes. Totals include evaluation. Compiled counts crate derivations or mbx misses, restored counts mbx hits.\n\n| scenario | variant | CPU | instructions | vs crate2nix | wall | eval CPU | compiled | restored |\n| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |\n",
		get("date"),
		get("cpu"),
		get("cpus"),
		get("memory"),
		get("os"),
		get("rust2"),
		get("moq"),
		get("patch"),
		get("rustc"),
		get("nix"),
		get("mbx"),
		get("crate2nix")
	);
	let mut sample = Sample::default();
	let mut totals = BTreeMap::new();
	let vs = |v: &str, n: Option<f64>, base: Option<f64>| {
		if v == "crate2nix" {
			"base".into()
		} else if let (Some(n), Some(b)) = (n, base)
			&& b > 0.
		{
			pct(n, b)
		} else {
			"-".into()
		}
	};
	let giga = |n: Option<f64>| n.map_or_else(|| "n/a".into(), |n| format!("{}G", (n / 1e9).round()));
	let count = |v: &Value| v.as_f64().map_or_else(|| "-".into(), |n| format!("{n:.0}"));
	for s in SCENARIOS {
		let base = rows
			.iter()
			.find(|r| r["variant"] == "crate2nix" && r["scenario"] == s)
			.and_then(|r| r["build"]["instructions"].as_f64());
		for r in rows.iter().filter(|r| r["scenario"] == s) {
			let v = string(&r["variant"])?;
			let build = &r["build"];
			let ins = build["instructions"].as_f64();
			let eval = r["eval"]["cpu"].as_f64();
			md += &format!(
				"| {s} | {v} | {} | {} | {} | {} | {} | {} | {} |\n",
				secs(num(&build["cpu"])?),
				giga(ins),
				vs(v, ins, base),
				secs(num(&build["wall"])?),
				eval.map_or_else(|| "-".into(), secs),
				count(&r["compiled"]),
				count(&r["restored"])
			);
			let (cpu, instructions) = totals.entry(v).or_insert((0., Some(0.)));
			for phase in ["build", "eval"] {
				if r[phase].is_null() {
					continue;
				}
				*cpu += num(&r[phase]["cpu"])?;
				*instructions = instructions.zip(r[phase]["instructions"].as_f64()).map(|(a, b)| a + b);
				for (k, u) in [
					("wall", "s"),
					("cpu", "s"),
					("instructions", "instructions"),
					("rss", "bytes"),
				] {
					if let Some(n) = r[phase][k].as_f64() {
						sample.add(&format!("build::nix::{s}::{v}::{phase}"), k, u, n)?;
					}
				}
			}
		}
	}
	md += "\n| variant | total CPU | total instructions | vs crate2nix |\n| --- | ---: | ---: | ---: |\n";
	let base = totals.get("crate2nix").and_then(|t| t.1);
	for (v, (cpu, n)) in totals {
		md += &format!("| {v} | {} | {} | {} |\n", secs(cpu), giga(n), vs(v, n, base));
	}
	if out.join("generate.jsonl").exists() {
		for row in lines::<Value>(&out.join("generate.jsonl"))? {
			md += &format!(
				"\n`crate2nix generate` took {} CPU seconds at the {} lockfile.\n",
				secs(num(&row["cpu"])?),
				string(&row["lock"])?
			);
		}
	}
	sample.publish(out, &md)
}
