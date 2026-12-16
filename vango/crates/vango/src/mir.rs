//! Run the pinned nightly driver as a terminal action in the stock compiler DAG.
use crate::{
	cache::{self, Inputs},
	config::Config,
	exec::{self, Built, Ctx, Origin},
	explain::Action,
	rustc::{DepView, Invocation, utf8},
	toolchain::Toolchain,
};
use anyhow::{Context, Result, ensure};
use std::{fs, path::PathBuf, process::Command};
use vango_cache::telemetry::{Lookup, Miss};

#[derive(clap::Args)]
#[group(id = "vm_options", multiple = true)]
pub struct Options {
	/// Run library unit tests before full Rust analysis.
	#[arg(long,conflicts_with_all=["mir","cross","clippy","no_run","no_fail_fast","host","no_sandbox","real_time","junit","timeout","filterset","partition","retries","slow_timeout"])]
	yolo: bool,
	/// Finish full analysis in the same session after early success.
	#[arg(long, requires = "yolo")]
	prove: bool,
	/// Run library unit tests in the MIR VM after full analysis.
	#[arg(long,conflicts_with_all=["cross","clippy","no_run","no_fail_fast","host","no_sandbox","real_time","junit","timeout","filterset","partition","retries","slow_timeout"])]
	mir: bool,
	/// Exclude library tests whose names contain this substring.
	#[arg(long)]
	skip: Vec<String>,
	/// Emit one JSON report per MIR test crate.
	#[arg(long)]
	json: bool,
	#[arg(skip)]
	selection: Vec<String>,
}

impl Options {
	pub fn enabled(&self) -> bool {
		self.yolo || self.mir
	}
	pub fn select(&mut self, args: &[String]) -> Result<()> {
		ensure!(
			self.enabled() || (self.skip.is_empty() && !self.json),
			"--skip and --json require --mir or --yolo"
		);
		if !self.enabled() {
			return Ok(());
		}
		let mut args = args.iter();
		while let Some(arg) = args.next() {
			if arg == "--skip" {
				self.skip
					.push(args.next().context("expected --skip substring")?.clone());
			} else {
				ensure!(!arg.starts_with('-'), "unsupported MIR test argument {arg}");
				self.selection.push(arg.clone());
			}
		}
		Ok(())
	}
}

pub struct Driver {
	program: PathBuf,
	json: bool,
	root: PathBuf,
	args: Vec<String>,
}

impl Driver {
	pub fn find(options: &Options, config: &mut Config) -> Result<Self> {
		ensure!(
			config.lint_driver.is_none(),
			"MIR tests cannot run a workspace lint wrapper"
		);
		let program = crate::dedup::on_path(&format!("rust2-vm{}", std::env::consts::EXE_SUFFIX))
			.context("install rust2-vm on PATH for MIR tests")?;
		let output = Command::new(&program)
			.arg("--print-mir-toolchain")
			.stderr(std::process::Stdio::inherit())
			.output()?;
		ensure!(output.status.success(), "cannot resolve MIR test toolchain");
		let (rustc, root) = serde_json::from_slice(&output.stdout)?;
		config.rustc = rustc;
		let mut args = vec!["test".to_owned()];
		if options.yolo {
			args.push("--yolo".into());
		}
		if options.prove {
			args.push("--prove".into());
		}
		if options.json {
			args.push("--json".into());
		}
		args.extend_from_slice(&options.selection);
		for skip in &options.skip {
			args.extend(["--skip".into(), skip.clone()]);
		}
		args.push("--".into());
		Ok(Self {
			program,
			root,
			args,
			json: options.json,
		})
	}

	pub fn configure(&self, tools: &mut Toolchain) -> Result<()> {
		let target = tools.target.as_mut().context("missing MIR target")?;
		target.rustflags.extend([
			"--sysroot".into(),
			utf8(&self.root)?.into(),
			"-Zalways-encode-mir".into(),
			"-Zmir-opt-level=0".into(),
		]);
		Ok(())
	}

	pub fn run(
		&self,
		context: &Ctx,
		action: &mut Action,
		mut invocation: Invocation,
		deps: &[DepView],
		unit: &crate::unit::Unit,
	) -> Result<Built> {
		let layout = context.layouts.get(crate::unit::CompileKind::Target);
		let inputs = Inputs {
			sysroot: Some(&self.root),
			script: None,
			workspace: &invocation.cwd,
			target: &layout.root,
			env: &invocation.env,
			removed: invocation.removed,
		};
		let ambient = exec::ambient(exec::Ambient::Compile);
		let mut extra = vec![context.toolchain, cache::file_digest(&self.program)?];
		extra.extend(deps.iter().map(|dep| dep.built.digest));
		invocation.program.clone_from(&self.program);
		invocation.args.splice(..0, self.args.clone());
		let digest = inputs.invocation("rust2-vm", &invocation, &ambient, &extra)?;
		action.command(&context.session.trace, &invocation, ambient, deps, Some(&inputs))?;
		let image = layout.deps.join(format!("{digest}.r2ir"));
		// A local candidate is validated by the driver itself, even after a
		// restore. Neither the stamp nor a daemon hit can bypass execution.
		let stamp = layout.stamp(&digest.to_hex());
		let origin = if let Some(fresh) = exec::Stamp::fresh(context, &stamp, digest, &inputs, &layout.deps)? {
			action.inputs = Some(fresh.inputs);
			Ok(Origin::Fresh)
		} else {
			match context.cache.fetch(digest, &inputs, &layout.deps, action)? {
				Lookup::Hit(hit) => {
					action.inputs = Some(hit.inputs);
					Ok(Origin::Cache(hit.source))
				}
				Lookup::Miss(reason) => Err(reason),
			}
		};
		let token = context.token(action)?;
		let temp = tempfile::tempdir()?;
		let log = temp.path().join("diagnostics");
		let report = log.with_extension("report");
		let started = std::time::SystemTime::now();
		let mut command = Command::new(&self.program);
		command
			.arg("--vango")
			.arg(digest.to_hex().as_str())
			.arg(&log)
			.args(&invocation.args)
			.current_dir(&invocation.cwd)
			.envs(&invocation.env)
			.stdout(std::io::stderr())
			.stderr(fs::File::create(&log)?);
		context.jobserver.configure(&mut command);
		let (status, cpu) = vango_cache::wait(&mut command.spawn()?)?;
		drop(token);
		action.cpu(cpu);
		let warned = exec::replay(&fs::read(&log)?, None)?;
		let guest = log.with_extension("guest");
		if guest.try_exists()? {
			std::io::copy(&mut fs::File::open(guest)?, &mut std::io::stderr().lock())?;
		}
		// Emit a whole report under one stdout lock, including a failing guest's report.
		let text = fs::read_to_string(report).context("MIR driver produced no report")?;
		let package = &context.session.workspace.package(&unit.package).name;
		let target = &unit.target.name;
		if !text.is_empty() {
			if self.json {
				let mut value: serde_json::Value = serde_json::from_str(&text)?;
				value["package"] = package.clone().into();
				value["target"] = target.clone().into();
				println!("{value}");
			} else {
				println!("{package} ({target}): {text}");
			}
		}
		ensure!(status.success() && !text.is_empty(), "MIR tests failed");
		let report = log.with_extension("inputs");
		let origin = if report.try_exists()? {
			let (files, probes, vars): (Vec<PathBuf>, Vec<(PathBuf, bool)>, Vec<String>) =
				serde_json::from_slice(&fs::read(report)?)?;
			let mut names = std::collections::BTreeSet::from(["location".to_owned()]);
			for path in files {
				names.insert(format!("file:{}", inputs.path(&invocation.cwd.join(path))?));
			}
			for (path, exists) in probes {
				if !exists {
					names.insert(format!("absent:{}", inputs.path(&invocation.cwd.join(path))?));
				}
			}
			names.extend(vars.into_iter().map(|name| format!("env:{name}")));
			if let Some(observed) = inputs.observe(names, started)? {
				action.inputs = Some(observed.clone());
				if context.cache.enabled() {
					// A replay still runs the guest. Its CPU time is not a compilation saving.
					context.cache.commit(
						digest,
						observed,
						std::time::Duration::ZERO,
						exec::file_outputs(&layout.deps, std::slice::from_ref(&image))?,
					);
				}
			}
			Origin::Ran(cpu, origin.err().unwrap_or(Miss::InputMismatch))
		} else {
			origin.unwrap_or_else(|reason| Origin::Ran(cpu, reason))
		};
		if !matches!(origin, Origin::Fresh)
			&& let Some(observed) = &action.inputs
		{
			let files = [image];
			exec::Stamp::write(
				&stamp,
				digest,
				observed.clone(),
				&files,
				exec::files_digest(&layout.deps, &files)?,
				Vec::new(),
			)?;
		}
		Ok(Built {
			files: vec![],
			digest,
			script: None,
			native_dirs: vec![],
			dylib_dirs: vec![],
			warned,
			origin,
		})
	}
}
