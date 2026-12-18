//! Replay real edits, checking every consumer against the same call compiled by Rust.
use super::*;
use crate::{
	Toolchain::{Nightly, Stable},
	clear,
	moq::{Consumer, Facade},
	run,
};
use std::io::Write;
use std::path::PathBuf;

pub(super) fn execute(repo: &Repo, args: Vec<String>) -> Result<()> {
	let dir = repo.root().join("target/generation");
	let mut results = dir.join("results.tsv");
	let mut rounds = 3;
	let mut routes = vec![];
	let mut incremental = false;
	let mut verify = false;
	let mut args = args.into_iter();
	while let Some(flag) = args.next() {
		match flag.as_str() {
			"--route" => {
				let name = value(&mut args, &flag)?;
				if !matches!(name.as_str(), "ts" | "ffi-dev" | "ffi-release") || routes.contains(&name) {
					return Err(Error::msg(format!("unknown or repeated route {name}")));
				}
				routes.push(name);
			}
			"--results" => results = value(&mut args, &flag)?.into(),
			"--rounds" => rounds = count(&value(&mut args, &flag)?)?,
			"--report" => return report(Path::new(&value(&mut args, &flag)?)),
			"--incremental" => incremental = true,
			"--verify" => verify = true,
			_ => return Err(Error::msg(format!("unknown generation argument {flag}"))),
		}
	}
	if routes.is_empty() {
		routes = vec!["ffi-dev".into(), "ts".into()];
	}
	for key in ["RUST2_CARGO_SHIM", "RUST2_TOOLCHAIN"] {
		if std::env::var_os(key).is_none_or(|v| v.is_empty()) {
			return Err(Error::msg(format!(
				"{key} missing, run in the dev shell after mbx setup"
			)));
		}
	}
	fs::create_dir_all(dir.join("bin"))?;
	if routes.iter().any(|name| name != "ts") {
		// The cargo cache can evict the original launcher between rounds.
		fs::copy(std::env::current_exe()?, dir.join("bin/xtask"))?;
	}
	fs::create_dir_all(results.parent().unwrap_or(Path::new(".")))?;
	let mut log = fs::File::create(&results)?;
	for name in routes {
		let (consumer, kind, project, exe) = if name == "ts" {
			(Consumer::Ts, "ts", "nightly/ts", "rust2-ts")
		} else {
			(Consumer::Ffi, "ffi", "ffi", "rust2-ffi")
		};
		let tree = consumer.named_pin(repo, &format!("generation-{kind}"))?;
		let route = Route {
			repo,
			tree,
			name: &name,
			out: dir.join(&name),
			exe: dir.join("bin").join(exe),
			project: repo.root().join(project),
			kind,
			incremental,
			verify,
		};
		let builds = if kind == "ffi" {
			vec![(Stable, exe), (Nightly, "rust2-extract")]
		} else {
			vec![(Nightly, exe)]
		};
		for (toolchain, name) in builds {
			let mut build = route.local(repo.cargo(toolchain)?);
			build.args([
				"build",
				"--release",
				"--locked",
				"--message-format=json-render-diagnostics",
			]);
			if kind == "ffi" {
				build.args(["--bin", name]);
			} else {
				build.args(["--package", "rust2-ts", "--bins"]);
			}
			// Keep both launcher and driver even if mbx evicts the original mid-run.
			let mut found = false;
			for line in text(&mut build)?.lines() {
				let msg = json(line.as_bytes())?;
				if let Some(path) = msg["executable"].as_str() {
					let path = Path::new(path);
					let dst = dir.join("bin").join(path.file_name().unwrap());
					fs::copy(path, &dst)?;
					found |= dst == dir.join("bin").join(name);
				}
			}
			if !found {
				return Err(Error::msg(format!("cargo built no {name}")));
			}
		}
		clear(&route.out)?;
		clear(&route.tree.join("target"))?;
		if kind == "ffi" {
			clear(&Facade::Native.dir(repo).join("target"))?;
		}
		let baseline = route.scenario("cold", 1, &mut log)?;
		for round in 1..=rounds {
			for scenario in ["null", "body", "unbody", "sig", "unsig"] {
				let native = route.scenario(scenario, round, &mut log)?;
				let valid = match scenario {
					"sig" => true,
					"body" => native != baseline,
					_ => native == baseline,
				};
				if !valid {
					return Err(Error::msg(format!(
						"{name} {scenario}: unexpected native result {native} against {baseline}"
					)));
				}
			}
		}
		route.restore()?;
	}
	report(&results)
}

struct Route<'a> {
	repo: &'a Repo,
	tree: PathBuf,
	name: &'a str,
	out: PathBuf,
	exe: PathBuf,
	project: PathBuf,
	kind: &'a str,
	incremental: bool,
	verify: bool,
}
impl Route<'_> {
	fn cmd(&self, program: impl AsRef<std::ffi::OsStr>) -> Result<Command> {
		let mut cmd = self.repo.command(Nightly, program)?;
		cmd.current_dir(self.repo.root());
		Ok(self.local(cmd))
	}
	fn local(&self, mut cmd: Command) -> Command {
		cmd.env_remove("MBX_REMOTE_URL").env_remove("MBX_REMOTE_TOKEN_FILE");
		if self.incremental {
			cmd.env("CARGO_INCREMENTAL", "1");
		}
		cmd
	}
	fn restore(&self) -> Result<()> {
		run(self
			.cmd("git")?
			.current_dir(&self.tree)
			.args(["checkout", "--quiet", "--", "rs/moq-net"]))
	}
	fn translate(&self, out: &Path) -> Result<Command> {
		let mut cmd = self.cmd(&self.exe)?;
		cmd.current_dir(&self.project);
		if self.kind == "ts" {
			cmd.arg("--config")
				.arg(self.project.join("moq/ts.toml"))
				.arg("--manifest-path")
				.arg(self.tree.join("rs/moq-net/Cargo.toml"))
				.arg("--out")
				.arg(out);
		} else {
			cmd.env("RUST2_EXTRACT", self.exe.with_file_name("rust2-extract"))
				.env("RUST2_STD", self.project.join("std"))
				.arg("--manifest-path")
				.arg(Facade::Native.dir(self.repo).join("Cargo.toml"))
				.arg("--out")
				.arg(out.join("export"));
		}
		Ok(cmd)
	}
	fn scenario(&self, scenario: &str, round: usize, log: &mut fs::File) -> Result<String> {
		let sig = scenario == "sig";
		let ts = self.kind == "ts";
		if sig && self.stale()? {
			return Err(Error::msg(format!(
				"{}: old caller already fails before signature edit",
				self.name
			)));
		}
		if scenario != "null" {
			self.restore()?;
			if matches!(scenario, "body" | "sig") {
				run(self.cmd("git")?.current_dir(&self.tree).arg("apply").arg(
					self.repo
						.root()
						.join(format!("bench/generation/edits/{}-{scenario}.patch", self.kind)),
				))?;
			}
			let src = self
				.tree
				.join("rs/moq-net/src")
				.join(if ts { "coding/varint.rs" } else { "stats.rs" });
			writeln!(
				fs::OpenOptions::new().append(true).open(src)?,
				"// generation bench: {scenario} {round} {}",
				super::stamp()?
			)?;
		}
		let mut stage = |name: &str, cmd: &mut Command| -> Result<String> {
			let t = timed(cmd)?;
			let line = format!(
				"{}\t{scenario}\t{round}\t{name}\t{:.2}\t{:.2}\t{:.1}",
				self.name, t.wall, t.cpu, t.load
			);
			eprintln!("{line}");
			writeln!(log, "{line}")?;
			Ok(t.stdout.trim().into())
		};
		let caller = Path::new("bench/generation/consumers").join(if sig { "sig" } else { "base" });
		let out = &self.out;
		let got = if ts {
			for name in ["consumer.ts", "stale.ts"] {
				let path = out.join(name);
				if path.try_exists()? {
					fs::remove_file(path)?;
				}
			}
			stage("translate", &mut self.translate(out)?)?;
			write_json(
				&out.join("tsconfig.json"),
				&serde_json::json!({"extends":self.project.join("runtime/tsconfig.json"),"files":[],"include":["**/*.ts"]}),
			)?;
			fs::copy(caller.with_extension("ts"), out.join("consumer.ts"))?;
			stage("tsc", self.cmd("tsc")?.arg("-p").arg(out))?;
			stage("run", self.cmd("node")?.arg(out.join("consumer.ts")))?
		} else {
			stage(
				"standin",
				self.local(self.repo.command(Stable, self.exe.with_file_name("xtask"))?)
					.args(["ffi", "standin"])
					.arg(&self.tree),
			)?;
			stage("export", &mut self.translate(out)?)?;
			let release = self.name == "ffi-release";
			stage(
				"build",
				self.cmd("cargo")?
					.args(["rustc", "--lib", "--crate-type", "staticlib", "--locked", "--quiet"])
					.args(["--features", "c"])
					.args(release.then_some("--release"))
					.arg("--manifest-path")
					.arg(out.join("export/Cargo.toml")),
			)?;
			let mut link = self.cmd("cc")?;
			if cfg!(target_os = "linux") {
				let lib = text(self.cmd("rustc")?.args(["--print", "target-libdir"]))?;
				link.arg(format!("-B{}/../bin/gcc-ld", lib.trim())).arg("-fuse-ld=lld");
			}
			let lib = out
				.join("export/target")
				.join(if release { "release" } else { "debug" })
				.join("libmoq.a");
			let native = if cfg!(target_os = "macos") {
				"-framework Security -framework CoreFoundation -framework SystemConfiguration -framework CoreServices -liconv -lc -lm"
			} else {
				"-lpthread -ldl -lm"
			};
			stage(
				"link",
				link.args(["-std=c11", "-Wall", "-Werror", "-I"])
					.arg(out.join("export/include"))
					.arg(caller.with_extension("c"))
					.arg(lib)
					.args(native.split_whitespace())
					.arg("-o")
					.arg(out.join("consumer")),
			)?;
			stage("run", &mut self.cmd(out.join("consumer"))?)?
		};
		let net = self.tree.join("rs/moq-net");
		let main = net.join("src/main.rs");
		let call = if ts {
			format!("coding::varint::zigzag(-2{})", if sig { ", 63" } else { "" })
		} else {
			format!(
				"stats::Traffic {{ broadcasts_started: 5, broadcasts_ended: 2, ..Default::default() }}.active_broadcasts({})",
				if sig { "9" } else { "" }
			)
		};
		let mut native = self.cmd("cargo")?;
		native
			.current_dir(&net)
			.env("CARGO_TARGET_DIR", out.with_file_name(format!("{}-native", self.name)))
			.args(["run", "--quiet", "--locked", "--bin", "moq-net"]);
		let source = fs::read_to_string(net.join("src/lib.rs"))?;
		let file = fs::File::create_new(&main)?;
		let result = writeln!(&file, "{source}\nfn main() {{ println!(\"{{}}\", {call}); }}")
			.map_err(Error::from)
			.and_then(|_| text(&mut native));
		fs::remove_file(main)?;
		let result = result?;
		if got != result.trim() {
			return Err(Error::msg(format!(
				"{} {scenario}: consumer printed {got:?}, native printed {result:?}",
				self.name
			)));
		}
		if sig && !self.stale()? {
			return Err(Error::msg(format!("{}: old caller still builds", self.name)));
		}
		if self.verify && scenario != "cold" {
			let clean = out.with_file_name(format!("{}-clean", self.name));
			let target = out.with_file_name(format!("{}-clean-target", self.name));
			clear(&clean)?;
			clear(&target)?;
			let sysroot = text(self.cmd("rustc")?.args(["--print", "sysroot"]))?;
			run(self
				.translate(&clean)?
				.env("CARGO_TARGET_DIR", target)
				.env("LD_LIBRARY_PATH", format!("{}/lib", sysroot.trim())))?;
			let files = |dir: &Path| generated(&if ts { dir.to_owned() } else { dir.join("export") }, ts);
			if files(out)? != files(&clean)? {
				return Err(Error::msg(format!(
					"{} {scenario}: warm and clean output differ",
					self.name
				)));
			}
		}
		Ok(got)
	}
	fn stale(&self) -> Result<bool> {
		let ts = self.kind == "ts";
		let output = if ts {
			let caller = self.out.join("stale.ts");
			fs::copy("bench/generation/consumers/base.ts", &caller)?;
			let result = self
				.cmd("tsc")?
				.current_dir(&self.out)
				.args(["--pretty", "false", "--locale", "en", "-p", "."])
				.output();
			fs::remove_file(caller)?;
			result?
		} else {
			self.cmd("cc")?
				.args(["-c", "-std=c11", "-Werror", "-I"])
				.arg(self.out.join("export/include"))
				.args(["bench/generation/consumers/base.c", "-o", "/dev/null"])
				.env("LC_ALL", "C")
				.output()?
		};
		if output.status.success() {
			return Ok(false);
		}
		let stdout = String::from_utf8_lossy(&output.stdout);
		let stderr = String::from_utf8_lossy(&output.stderr);
		let caller = if ts {
			Some(fs::read_to_string("bench/generation/consumers/base.ts")?)
		} else {
			None
		};
		if !expected(caller.as_deref(), &stdout, &stderr)? {
			return Err(Error::msg(format!(
				"{}: unexpected old caller failure:\n{stdout}{stderr}",
				self.name
			)));
		}
		Ok(true)
	}
}

fn expected(caller: Option<&str>, stdout: &str, stderr: &str) -> Result<bool> {
	if let Some(caller) = caller {
		let (prefix, _) = caller
			.split_once("zigzag(")
			.ok_or_else(|| Error::msg("missing zigzag call".into()))?;
		let line = prefix.matches('\n').count() + 1;
		let column = prefix.rsplit('\n').next().unwrap().encode_utf16().count() + 1;
		let expected = format!("stale.ts({line},{column}): error TS2554: Expected 2 arguments, but got 1.");
		return Ok(stdout.lines().eq([expected]) && stderr.is_empty());
	}
	let mut errors = stderr.lines().filter(|s| s.contains("error:"));
	Ok(errors.next().is_some_and(|e| e.contains("too few arguments"))
		&& errors.next().is_none()
		&& stderr.contains("moq_net_stats_Traffic_active_broadcasts"))
}

fn generated(root: &Path, ts: bool) -> Result<BTreeMap<PathBuf, Vec<u8>>> {
	let mut dirs = vec![root.to_owned()];
	let mut files = BTreeMap::new();
	while let Some(dir) = dirs.pop() {
		for entry in fs::read_dir(dir)? {
			let path = entry?.path();
			let rel = path.strip_prefix(root).unwrap();
			if path.is_dir() {
				if rel != Path::new("target") {
					dirs.push(path);
				}
			} else if !ts
				|| (path.file_name().unwrap().to_string_lossy().contains(".ts")
					&& !matches!(rel.to_str(), Some("consumer.ts" | "stale.ts")))
			{
				files.insert(rel.to_owned(), fs::read(&path)?);
			}
		}
	}
	Ok(files)
}

fn report(path: &Path) -> Result<()> {
	let data = fs::read_to_string(path)?;
	let mut rows = vec![];
	let mut seen = std::collections::BTreeSet::new();
	for line in data.lines() {
		let fields = line.split('\t').collect::<Vec<_>>();
		let [route, scenario, round, stage, wall, cpu, avg] = fields[..] else {
			return Err(Error::msg(format!("invalid stage {line}")));
		};
		if !seen.insert((route, scenario, count(round)?, stage)) {
			return Err(Error::msg(format!("duplicate stage {line}")));
		}
		rows.push((
			route,
			scenario,
			round,
			stage,
			[number(wall)?, number(cpu)?, number(avg)?],
		));
	}
	let mut sample = Sample::default();
	let mut md = String::from("| route | scenario | stage | wall s | CPU s | load |\n|---|---|---|---|---|---|\n");
	let mut totals = String::from("\n| route | scenario | wall s | CPU s | rounds |\n|---|---|---|---|---|\n");
	let mut stages = std::collections::BTreeSet::new();
	let mut scenarios = std::collections::BTreeSet::new();
	for &(route, scenario, _, stage, _) in &rows {
		let key = format!("generation::{route}::{scenario}");
		let matching = rows.iter().filter(|r| r.0 == route && r.1 == scenario);
		if stages.insert((route, scenario, stage)) {
			let values = |i: usize| median(matching.clone().filter(|r| r.3 == stage).map(|r| r.4[i]).collect());
			let (wall, cpu, load) = (values(0), values(1), values(2));
			md += &format!("| {route} | {scenario} | {stage} | {wall:.2} | {cpu:.2} | {load:.0} |\n");
			for (name, unit, v) in [("wall", "s", wall), ("cpu", "s", cpu), ("load", "jobs", load)] {
				sample.add(&format!("{key}::{stage}"), name, unit, v)?;
			}
		}
		if scenarios.insert((route, scenario)) {
			let mut rounds = BTreeMap::new();
			for r in matching {
				let sum = rounds.entry(r.2).or_insert([0., 0.]);
				sum[0] += r.4[0];
				sum[1] += r.4[1];
			}
			let values = |i: usize| median(rounds.values().map(|r| r[i]).collect());
			let (wall, cpu) = (values(0), values(1));
			totals += &format!("| {route} | {scenario} | {wall:.2} | {cpu:.2} | {} |\n", rounds.len());
			sample.add(&key, "wall", "s", wall)?;
			sample.add(&key, "cpu", "s", cpu)?;
		}
	}
	sample.publish(path.parent().unwrap_or(Path::new(".")), &(md + &totals))
}

#[cfg(test)]
mod test;
