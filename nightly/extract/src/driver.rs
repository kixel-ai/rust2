//! rust2-extract as rustc: plain for every crate but the facade, whose API it also
//! collects once rustc has checked it, following its re-exports into the crates it depends
//! on, and hands to the generator child.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode};

use rust2_driver::rustc::Invocation;
use rust2_ir::facts::{self, Proofs};
use rust2_ir::help::NOT_INFERRED;
use rust2_ir::report::Refusal;
use rust2_ir::{Cargo, Child, Diagnostic, Package, SourceSpan, Target};
use rustc_ast as ast;
use rustc_driver::{Callbacks, Compilation};
use rustc_interface::interface::Compiler;
use rustc_middle::ty::TyCtxt;
use rustc_parse::lexer::StripTokens;
use rustc_parse::parser::{AllowConstBlockItems, ForceCollect};
use rustc_span::{FileName, Span};

use crate::span::Spans;
use crate::{callback, collect, config};
use rust2_ir::extract::{CallbackContext, CallbackReply, CallbackRequest, Mode, Recorded};

/// Run as cargo's rustc or its wrapper, as the environment the CLI gives cargo says, with
/// `args` as cargo passed them; `None` when neither is set, as the CLI was run.
pub fn run(args: &[String]) -> Option<ExitCode> {
	if let Some(dir) = std::env::var_os(config::env::RECORD) {
		return Some(fail_loud(record(args, Path::new(&dir))));
	}
	let rustc = PathBuf::from(std::env::var_os(config::env::RUSTC)?);
	let invocation = Invocation::detect(args)?;
	// A build script's probe of the compiler, as `rustversion` and `autocfg` make, runs the
	// rustc cargo resolved, the one the glue builds with, rather than this nightly, so the
	// check exports no item a nightly probe enables that the glue's build then lacks. It
	// takes the check's rustflags without the export's own, as that build would. Cargo sets
	// `CARGO_CFG_*` for build scripts alone, and the CLI runs cargo without them.
	if std::env::var_os("CARGO_CFG_TARGET_ARCH").is_some() {
		let rest = match invocation {
			Invocation::Direct => &args[1..],
			_ => &args[2..],
		};
		return Some(fail_loud(
			added().map(|added| run_rustc(&rustc, &without(rest, &added))),
		));
	}
	Some(invocation.run("rust2-ffi", args.to_vec(), |args, _| {
		record_cfgs(&args[1..], &rustc)?;
		if let Some(walk) = crate::wasm::Walk::for_args(args)? {
			return Ok(Some(Box::new(walk)));
		}
		Ok(Export::for_args(args)?.map(|job| Box::new(job) as rust2_driver::rustc::Job))
	}))
}

fn fail_loud(code: Result<ExitCode, String>) -> ExitCode {
	code.unwrap_or_else(|err| {
		eprintln!("rust2-ffi: {err}");
		ExitCode::FAILURE
	})
}

/// Run `rustc` with `args`, exiting as it does.
fn run_rustc(rustc: &Path, args: &[String]) -> ExitCode {
	match Command::new(rustc).args(args).status() {
		Ok(status) => ExitCode::from(status.code().and_then(|code| u8::try_from(code).ok()).unwrap_or(1)),
		Err(err) => {
			eprintln!("rust2-ffi: running {}: {err}", rustc.display());
			ExitCode::FAILURE
		}
	}
}

/// The rustflags the export adds after the consumer's, as [`config::env::ADDED`] holds them.
fn added() -> Result<Vec<String>, String> {
	let added =
		std::env::var(config::env::ADDED).map_err(|_| format!("{} is unset or not UTF-8", config::env::ADDED))?;
	Ok(added
		.split('\x1f')
		.filter(|flag| !flag.is_empty())
		.map(str::to_string)
		.collect())
}

/// `args` without the last run of them that is `added`: what they were before the export
/// added its rustflags after the consumer's.
fn without(args: &[String], added: &[String]) -> Vec<String> {
	let at = (!added.is_empty())
		.then(|| args.windows(added.len()).rposition(|run| run == added))
		.flatten();
	match at {
		Some(at) => [&args[..at], &args[at + added.len()..]].concat(),
		None => args.to_vec(),
	}
}

/// As the workspace's wrapper for a `cargo metadata` of one target the export checks, on
/// cargo's query of that target, record what it passes the target's crates into `dir`; then
/// run the rustc cargo wraps as it asked.
fn record(args: &[String], dir: &Path) -> Result<ExitCode, String> {
	let [_, rustc, rest @ ..] = args else {
		return Err("ran as a wrapper with no rustc to wrap".to_string());
	};
	// Cargo passes args in an argfile once they overflow a command line, which no
	// environment variable the check passes them on in holds either.
	if let [argfile] = rest
		&& argfile.starts_with('@')
	{
		return Err(format!(
			"cargo passed rustc its args in an argfile, {argfile}: the target's rustflags are too long to pass on"
		));
	}
	if rest.windows(2).any(|w| w[0] == "--crate-name" && w[1] == "___") {
		// Cargo's query lists the target's rustflags between these two.
		let start = (rest.iter().position(|arg| arg == "--print=file-names")).ok_or_else(|| {
			format!(
				"cargo's query of a target is not as rust2-ffi reads it: {}",
				rest.join(" ")
			)
		})?;
		let end = rest[start..]
			.iter()
			.position(|arg| arg == "--target")
			.map(|at| start + at);
		// The host's, which a check for a named target compiles build scripts and proc macros
		// for, without its rustflags, has none.
		if let Some(end) = end {
			let recorded = Recorded {
				rustc: rustc.into(),
				flags: rest[start + 1..end].to_vec(),
			};
			let path = Recorded::path(dir);
			let json = serde_json::to_string(&recorded).expect("paths and strings serialize");
			// Cargo queries the target again once its `cfg`s select more rustflags, until they
			// settle, so its last query holds what it compiles with. Filtered to one target, it
			// queries no other with `--target`.
			std::fs::write(&path, json)
				.map_err(|err| format!("recording cargo's query of a target in {}: {err}", path.display()))?;
		}
	}
	Ok(run_rustc(Path::new(rustc), rest))
}

/// What the wrapper finds in cargo's query of the target, which carries the check's
/// `RUSTFLAGS` and nothing of the profile's.
#[derive(serde::Serialize, serde::Deserialize)]
struct Queried {
	/// rustc's `--print=cfg`, in each view a build may see.
	printed: Vec<String>,
	/// How many debug info flags `RUSTFLAGS` holds, which follow cargo's own.
	debuginfo: usize,
}

/// On cargo's query of the target, write the `cfg`s cargo's own rustc prints for it to
/// [`config::env::CFGS`]: what cargo gives the glue's build script under the check's
/// `RUSTFLAGS`, as a build with that rustc does, rather than this nightly's. Then as it
/// prints them acting as a stable release, which keeps unstable `cfg`s back, as a stable
/// build of the glue does whatever rustc exported it. The query names the target, and the
/// crate `___`.
fn record_cfgs(args: &[String], rustc: &Path) -> Result<(), String> {
	let Some(path) = std::env::var_os(config::env::CFGS) else {
		return Ok(());
	};
	let expanded = without(args, &added()?);
	let query = expanded.windows(2).any(|w| w[0] == "--crate-name" && w[1] == "___")
		&& expanded
			.iter()
			.any(|arg| arg == "--target" || arg.starts_with("--target="))
		&& expanded.iter().any(|arg| arg == "--print=cfg");
	if !query {
		return Ok(());
	}
	// Its args without what it prints, in an argfile of its own. The crate types stay: with
	// `proc-macro` among them, as cargo's query has it, rustc drops a target's default
	// `crt-static` (as on `wasm32-wasip1` and `x86_64-unknown-linux-musl`), as cargo's
	// `CARGO_CFG_TARGET_FEATURE` does.
	let mut asked = Vec::new();
	let mut rest = expanded.iter();
	while let Some(arg) = rest.next() {
		match arg.as_str() {
			"--print" => {
				rest.next();
			}
			_ if arg.starts_with("--print=") => {}
			_ => asked.push(arg.as_str()),
		}
	}
	let argfile = Path::new(&path).with_extension("args");
	asked.push("--print=cfg");
	std::fs::write(&argfile, asked.join("\n")).map_err(|err| format!("writing {}: {err}", argfile.display()))?;
	let mut at = std::ffi::OsString::from("@");
	at.push(&argfile);
	// A stable release refuses the `-Z` flags a nightly's `RUSTFLAGS` may hold, and a build
	// with them is a nightly's.
	let nightly = asked.iter().any(|arg| arg.starts_with("-Z"));
	let print = |stable: bool| {
		let mut cmd = Command::new(rustc);
		cmd.arg(&at).stdin(std::process::Stdio::null());
		if stable {
			cmd.env("RUSTC_BOOTSTRAP", "-1");
		}
		let output = cmd
			.output()
			.map_err(|err| format!("running {}: {err}", rustc.display()))?;
		match output.status.success() {
			true => {
				String::from_utf8(output.stdout).map_err(|_| format!("{} printed a non-UTF-8 cfg", rustc.display()))
			}
			false => Err(format!(
				"{} --print=cfg failed ({}): {}",
				rustc.display(),
				output.status,
				String::from_utf8_lossy(&output.stderr).trim()
			)),
		}
	};
	let mut printed = vec![print(false)?];
	if !nightly {
		printed.push(print(true)?);
	}
	printed.dedup();
	let queried = Queried {
		printed,
		debuginfo: debuginfo(&expanded).len(),
	};
	let json = serde_json::to_string(&queried).expect("strings serialize");
	std::fs::write(&path, json).map_err(|err| format!("writing {}: {err}", Path::new(&path).display()))
}

/// The value of each debug info flag in rustc's `args`, in order.
fn debuginfo(args: &[String]) -> Vec<&str> {
	let mut values = Vec::new();
	let mut rest = args.iter().map(String::as_str);
	while let Some(arg) = rest.next() {
		let codegen = match arg {
			"-g" => {
				values.push("2");
				continue;
			}
			"-C" | "--codegen" => rest.next(),
			_ => arg.strip_prefix("-C").or_else(|| arg.strip_prefix("--codegen=")),
		};
		values.extend(codegen.and_then(|c| c.strip_prefix("debuginfo=")));
	}
	values
}

/// Cargo's `DEBUG` for the crate rustc compiles with `args`: whether cargo passed it debug
/// info, before the `queried` flags of `RUSTFLAGS`, which may set another.
fn cargo_debug(args: &[String], queried: usize) -> bool {
	let values = debuginfo(args);
	values.len() > queried && !matches!(values[0], "0" | "none")
}

/// The `cfg`s rustc's `--print=cfg` lists, as cargo gives a build script them: each name's
/// values joined by commas in the order rustc lists them, by the name as cargo's
/// `CARGO_CFG_<NAME>` spells it. Less the crate's features and debug assertions, which
/// cargo sets from the crate and its profile instead, and `proc_macro`, which the query's
/// crate types set and cargo withholds.
fn cfgs(printed: &str) -> Result<std::collections::BTreeMap<String, String>, String> {
	let mut values: std::collections::BTreeMap<String, Vec<&str>> = Default::default();
	for line in printed.lines() {
		let (name, value) = match line.split_once('=') {
			None => (line, None),
			Some((name, value)) => {
				let value = (value.strip_prefix('"').and_then(|v| v.strip_suffix('"')))
					.ok_or_else(|| format!("rustc printed the cfg `{line}`, whose value is unquoted"))?;
				(name, Some(value))
			}
		};
		if name.is_empty() || matches!(name, "feature" | "debug_assertions" | "proc_macro") {
			continue;
		}
		values
			.entry(name.to_uppercase().replace('-', "_"))
			.or_default()
			.extend(value);
	}
	Ok(values
		.into_iter()
		.map(|(name, values)| (name, values.join(",")))
		.collect())
}

/// Compiles the facade, exporting its API after analysis.
struct Export {
	output: Output,
	/// The facade's package, with the features rustc compiles it with, and how the check
	/// resolved it.
	cargo: Cargo,
	/// The other targets' APIs to merge with this one's, as [`Target::write`] wrote them.
	merge: Vec<PathBuf>,
	/// The directories a staged API's spans are relative to.
	roots: Vec<PathBuf>,
	/// The `PROFILE` cargo gives a build script of the check.
	profile: String,
	/// The directory cargo builds the check's profile in, unless another's could share it.
	profile_dir: Option<String>,
	/// The target's `cfg`s as cargo gives a build script them, by
	/// [`rust2_ir::ir::Profile::cfgs`].
	cfgs: Vec<std::collections::BTreeMap<String, String>>,
	/// Cargo's `DEBUG` for the facade.
	debug: bool,
	/// The `CARGO_PROFILE_*` variables that may override the profile, with their values.
	vars: std::collections::BTreeMap<String, Option<String>>,
}

/// What the job writes.
enum Output {
	Callback(CallbackContext),
	/// The target's API, into this file, for an export of several targets to merge.
	Api(PathBuf),
}

impl Export {
	/// The job for this rustc invocation, if it compiles the facade's library.
	fn for_args(args: &[String]) -> Result<Option<Self>, String> {
		let Some(line) = std::env::var_os(config::env::PACKAGE) else {
			return Ok(None);
		};
		let line = (line.to_str()).ok_or_else(|| format!("{} is not UTF-8", config::env::PACKAGE))?;
		let mut facade: Package = config::parse(line)?;
		if !rust2_driver::rustc::compiles_lib(args, &facade.name) {
			return Ok(None);
		}
		let output = match (
			std::env::var_os(config::env::API),
			std::env::var_os(config::env::CONTEXT),
		) {
			(Some(path), None) => Output::Api(path.into()),
			(None, Some(path)) => {
				let bytes = std::fs::read(&path).map_err(|e| format!("reading callback context: {e}"))?;
				Output::Callback(serde_json::from_slice(&bytes).map_err(|e| format!("invalid callback context: {e}"))?)
			}
			_ => return Err("expected exactly one of RUST2_FFI_API and RUST2_FFI_CONTEXT".into()),
		};
		let merge = std::env::var_os(config::env::MERGE).unwrap_or_default();
		let merge = std::env::split_paths(&merge)
			.filter(|p| !p.as_os_str().is_empty())
			.collect();
		facade.features = args
			.windows(2)
			.filter(|w| w[0] == "--cfg")
			.filter_map(|w| w[1].strip_prefix("feature=\""))
			.filter_map(|f| f.strip_suffix('"'))
			.map(str::to_string)
			.collect();
		if let Ok(forwarded) = std::env::var(config::env::FORWARDED) {
			facade
				.features
				.extend(forwarded.split(',').filter(|s| !s.is_empty()).map(str::to_string));
		}
		let patch = match &output {
			Output::Callback(CallbackContext {
				mode: Mode::Export { patch, .. },
				..
			}) => patch.clone(),
			_ => String::new(),
		};
		let crates = std::env::var(config::env::CRATES).map_err(|_| format!("{} is unset", config::env::CRATES))?;
		let crates: toml::Table = crates
			.parse()
			.map_err(|err| format!("{} is malformed: {err}", config::env::CRATES))?;
		let crates = (crates.into_iter())
			.map(|(lib, keys)| match keys {
				toml::Value::String(keys) => Ok((lib, keys)),
				_ => Err(format!("{} is malformed: {lib}", config::env::CRATES)),
			})
			.collect::<Result<_, String>>()?;
		let profile = std::env::var(config::env::PROFILE).map_err(|_| format!("{} is unset", config::env::PROFILE))?;
		let profile_dir =
			std::env::var(config::env::PROFILE_DIR).map_err(|_| format!("{} is unset", config::env::PROFILE_DIR))?;
		let profile_dir = Some(profile_dir).filter(|dir| !dir.is_empty());
		let path = std::env::var_os(config::env::CFGS).ok_or_else(|| format!("{} is unset", config::env::CFGS))?;
		// Cargo queries the target before it compiles any crate for it.
		let printed = std::fs::read_to_string(&path)
			.map_err(|err| format!("reading the target's cfgs from {}: {err}", Path::new(&path).display()))?;
		let queried: Queried = serde_json::from_str(&printed)
			.map_err(|err| format!("reading the target's cfgs from {}: {err}", Path::new(&path).display()))?;
		let cfgs = (queried.printed.iter())
			.map(|printed| cfgs(printed))
			.collect::<Result<_, _>>()?;
		let debug = cargo_debug(args, queried.debuginfo);
		let vars =
			std::env::var(config::env::PROFILE_VARS).map_err(|_| format!("{} is unset", config::env::PROFILE_VARS))?;
		let vars = (vars.split(',').filter(|var| !var.is_empty()))
			.map(|var| {
				let value = std::env::var_os(var).map(|value| value.into_string());
				let value = value.transpose().map_err(|_| format!("{var} is not UTF-8"))?;
				Ok((var.to_string(), value))
			})
			.collect::<Result<_, String>>()?;
		Ok(Some(Self {
			output,
			cargo: Cargo {
				target_features: Default::default(),
				facade,
				patch,
				crates,
				rust_version: std::env::var("CARGO_PKG_RUST_VERSION").ok(),
			},
			merge,
			roots: config::span_roots(),
			profile,
			profile_dir,
			cfgs,
			debug,
			vars,
		}))
	}
}

impl Callbacks for Export {
	/// Load std, unnamed, into a `no_std` facade too: the glue links it whatever the facade
	/// does, so the check that lists the system libraries a static library needs must see it.
	fn after_crate_root_parsing(&mut self, compiler: &Compiler, krate: &mut ast::Crate) -> Compilation {
		let source = "extern crate std as _;";
		let item = rustc_parse::new_parser_from_source_str(
			&compiler.sess.psess,
			FileName::anon_source_code(source),
			source.to_string(),
			StripTokens::Nothing,
		)
		.ok()
		.and_then(|mut parser| {
			parser
				.parse_item(ForceCollect::No, AllowConstBlockItems::DoesNotMatter)
				.ok()
		})
		.flatten()
		.expect("an extern crate parses");
		krate.items.insert(0, item);
		Compilation::Continue
	}

	fn after_analysis<'tcx>(&mut self, _compiler: &Compiler, tcx: TyCtxt<'tcx>) -> Compilation {
		if tcx.dcx().has_errors().is_some() {
			return Compilation::Stop;
		}
		let lib = &self.cargo.facade.lib;
		if let Ok(why) = std::env::var(config::env::REFUSE) {
			tcx.dcx().err(format!("rust2-ffi: {why}"));
			return Compilation::Stop;
		}
		let facade = collect::Facade {
			root: self.cargo.facade.lib.clone(),
			package: &self.cargo.facade.name,
			crates: &self.cargo.crates,
			profile: &self.profile,
			profile_dir: self.profile_dir.as_deref(),
			cfgs: &self.cfgs,
			debug: self.debug,
			vars: &self.vars,
			causes: self.proves(),
		};
		let spans = Spans::new(tcx.sess.source_map(), &self.roots);
		let timer = tcx.sess.prof.generic_activity("rust2_ffi_collect");
		let collected = collect::collect(tcx, &facade, &spans);
		drop(timer);
		if let Output::Callback(ctx) = &self.output
			&& let Mode::Census { dir } = &ctx.mode
		{
			let report = &collected.report;
			let mut locations = spans
				.handles()
				.into_iter()
				.map(|span| {
					(
						span.session_id(),
						at(tcx, spans.diagnostic(spans.span(span).source_callsite())),
					)
				})
				.collect::<std::collections::BTreeMap<_, _>>();
			locations.insert(0, "no location".into());
			let request = CallbackRequest::Census {
				api: collected.api,
				report,
				lib: lib.clone(),
				locations,
			};
			let text = match callback::call(ctx, request, &spans) {
				Ok(CallbackReply::Census { text }) => text,
				reply => {
					let err = reply.err().unwrap_or_else(|| "expected a census reply".into());
					tcx.dcx().err(format!("rust2-ffi: {err}"));
					return Compilation::Stop;
				}
			};
			// A census reports what a crate uses, but a missed instance is the exporter's bug.
			for refusal in &report.refusals {
				if refusal.why.iter().any(|why| why.construct == NOT_INFERRED) {
					let advice = Some("inference missed an instance, a bug in rust2-ffi");
					emit(tcx, &spans, refused(refusal, advice));
				}
			}
			if let Err(err) = rust2_ir::write(&dir.join(format!("{}.md", report.package)), &text) {
				tcx.dcx().err(format!("rust2-ffi: {err}"));
			}
			return stop_on_errors(tcx);
		}
		let report = &collected.report;
		for refusal in &report.refusals {
			emit(tcx, &spans, refused(refusal, None));
		}
		// Refusals still let the export go on to report each clash, but write nothing. Those
		// of the CLI's later steps, the lockfile's and the web target's walk, come once the
		// export is written, which they check.
		let target = Target {
			names: None,
			package: self.cargo.facade.name.clone(),
			features: self.cargo.facade.features.clone(),
			target_features: Default::default(),
			rules: 0,
			api: collected.api,
			causes: self.proves().then_some(collected.causes),
		};
		let written = match &self.output {
			Output::Api(_) if tcx.dcx().has_errors().is_some() => Ok(()),
			Output::Api(path) => target.write(path),
			Output::Callback(ctx) => match self.merged(tcx, &spans, target) {
				Some((target, proofs)) => self.export(tcx, &spans, target, proofs, ctx),
				_ => Ok(()),
			},
		};
		if let Err(err) = written {
			tcx.dcx().err(format!("rust2-ffi: {err}"));
		}
		stop_on_errors(tcx)
	}
}

impl Export {
	/// Whether to say why each unproven fact is: for a staged API, whose merge may compare it
	/// with a committed baseline, and for an export that does.
	fn proves(&self) -> bool {
		match &self.output {
			Output::Api(_) => true,
			Output::Callback(ctx) => matches!(ctx.mode, Mode::Export { committed: true, .. }),
		}
	}

	/// This target's API merged with the other targets', or none once a difference
	/// between two of them is an error, and what each target's check proves, if a committed
	/// baseline is to compare with it.
	fn merged(
		&self,
		tcx: TyCtxt<'_>,
		spans: &Spans<'_>,
		mut ours: Target,
	) -> Option<(Target, BTreeMap<String, Proofs>)> {
		let mut proofs = BTreeMap::new();
		// The merge holds none of the causes, as `api.json` does not.
		let mut prove = |target: &mut Target| {
			let causes = target.causes.take().unwrap_or_default();
			if self.proves() {
				let proven = facts::proven(&target.api);
				proofs.insert(target.api.targets[0].clone(), Proofs { proven, causes });
			}
		};
		prove(&mut ours);
		if self.merge.is_empty() {
			return Some((ours, proofs));
		}
		let mut apis = vec![ours.api.clone()];
		let mut features = std::collections::BTreeMap::from([(ours.api.targets[0].clone(), ours.features.clone())]);
		let mut unmergeable = false;
		for path in &self.merge {
			let mut theirs = match Target::read(path) {
				Ok(theirs) => theirs,
				Err(err) => {
					tcx.dcx().err(format!("rust2-ffi: {err}"));
					unmergeable = true;
					continue;
				}
			};
			// Only a comparison with a committed baseline names where a proof broke.
			theirs.causes = theirs.causes.filter(|_| self.proves());
			spans.resolve(&mut theirs);
			if theirs.api.targets.len() != 1 {
				unmergeable = true;
				tcx.dcx().err(format!(
					"rust2-ffi: the API from {} lists {} targets, not one",
					path.display(),
					theirs.api.targets.len()
				));
				continue;
			}
			if let Output::Callback(CallbackContext {
				mode: Mode::Export { defaults, .. },
				..
			}) = &self.output
				&& defaults.contains(path)
			{
				theirs.api.mark_default();
			}
			let target = &theirs.api.targets[0];
			if theirs.package != ours.package {
				unmergeable = true;
				tcx.dcx().err(format!(
					"rust2-ffi: {target}'s API, from {}, has another package than this export's",
					path.display()
				));
			}
			if apis.iter().any(|api| api.targets == theirs.api.targets) {
				unmergeable = true;
				tcx.dcx().err(format!("rust2-ffi: {target} is exported twice"));
			}
			if !theirs.target_features.is_empty() {
				tcx.dcx().err(format!(
					"rust2-ffi: {} is not a single target's feature set",
					path.display()
				));
				return None;
			}
			features.insert(target.clone(), std::mem::take(&mut theirs.features));
			prove(&mut theirs);
			apis.push(theirs.api);
		}
		for target in features.keys().filter_map(|name| name.strip_suffix("@default")) {
			if !features.contains_key(target) {
				unmergeable = true;
				tcx.dcx()
					.err(format!("rust2-ffi: {target} has a default variant without a full API"));
			}
		}
		if apis.len() > 64 {
			unmergeable = true;
			tcx.dcx().err("rust2-ffi: one binding serves at most 64 targets");
		}
		if unmergeable {
			return None;
		}
		ours.features
			.retain(|f| features.values().all(|enabled| enabled.contains(f)));
		for (target, mut enabled) in features {
			enabled.retain(|f| !ours.features.contains(f));
			if !enabled.is_empty() {
				ours.target_features.insert(target, enabled);
			}
		}
		let (api, differs) = rust2_ir::merge::merge(apis);
		for differs in &differs {
			let (mut first, mut second) = (&differs.first, &differs.second);
			// Where a staged span's file is not on this host as it was, the error is at the other.
			if first.1.is_dummy() {
				std::mem::swap(&mut first, &mut second);
			}
			let ((first, first_span), (second, second_span)) = (first, second);
			let what = format!(
				"rust2-ffi: {} differs between {first} and {second}, which one binding cannot serve",
				differs.what
			);
			let err = Diagnostic::new(Some(*first_span), what);
			let err = match second_span.is_dummy() {
				true => err.note(None, format!("{second}'s API was staged where its file is elsewhere")),
				false => err.note(Some(*second_span), format!("on {second}, it is here")),
			};
			emit(tcx, spans, err);
		}
		differs.is_empty().then_some((Target { api, ..ours }, proofs))
	}

	/// Only the live compiler owns the locations that go in api.json.
	fn export(
		&self,
		tcx: TyCtxt<'_>,
		spans: &Spans<'_>,
		mut target: Target,
		proofs: BTreeMap<String, Proofs>,
		ctx: &CallbackContext,
	) -> Result<(), String> {
		let Mode::Export { out, baseline, .. } = &ctx.mode else {
			unreachable!("census handled above")
		};
		let baseline = baseline
			.as_ref()
			.map(|path| Box::new((path.clone(), read(path, spans))));
		let has_errors = tcx.dcx().has_errors().is_some();
		let mut cargo = self.cargo.clone();
		cargo.facade.features.clone_from(&target.features);
		cargo.target_features.clone_from(&target.target_features);
		let request = CallbackRequest::Export {
			target: &target,
			cargo,
			baseline,
			proofs,
			has_errors,
		};
		let CallbackReply::Export {
			diagnostics,
			write_api,
			error,
		} = callback::call(ctx, request, spans)?
		else {
			return Err("expected an export reply".into());
		};
		for diagnostic in diagnostics {
			emit(tcx, spans, diagnostic);
		}
		if let Some(err) = error {
			return Err(err);
		}
		match (write_api, tcx.dcx().has_errors().is_some()) {
			(Some(stamp), false) => {
				target.names = Some(stamp.names);
				target.rules = stamp.rules;
				target.write(&out.join(rust2_ir::API_FILE))
			}
			(None, true) => Ok(()),
			_ => Err("inconsistent callback API stamp".into()),
		}
	}
}

/// The API at `path`, with each span loaded where its file is on this host as it was.
fn read(path: &Path, spans: &Spans<'_>) -> Result<Target, String> {
	let mut target = Target::read(path)?;
	spans.resolve(&mut target);
	Ok(target)
}

fn stop_on_errors(tcx: TyCtxt<'_>) -> Compilation {
	match tcx.dcx().has_errors() {
		None => Compilation::Continue,
		Some(_) => Compilation::Stop,
	}
}

/// `refusal` as an error at its span, with every reason, any `advice`, its notes, and how to
/// change the facade.
pub(crate) fn refused(refusal: &Refusal, advice: Option<&str>) -> Diagnostic {
	let reasons: Vec<String> = refusal
		.why
		.iter()
		.map(|why| match why.detail.is_empty() {
			true => why.construct.to_string(),
			false => format!("{} `{}`", why.construct, why.detail),
		})
		.collect();
	let mut err = Diagnostic::new(
		Some(refusal.span),
		format!(
			"rust2-ffi: cannot export {} `{}`: {}{}",
			refusal.kind,
			refusal.path,
			reasons.join("; "),
			advice.map_or_else(String::new, |advice| format!("; {advice}"))
		),
	);
	for (span, note) in refusal.why.iter().filter_map(|why| why.note.as_ref()) {
		err = err.note(Some(*span), note.clone());
	}
	// One note a construct, in the order found, though several reasons may share one.
	let mut helped: Vec<&str> = Vec::new();
	for help in refusal.why.iter().filter_map(|why| rust2_ir::help::of(why.construct)) {
		if !helped.contains(&help) {
			helped.push(help);
			err = err.help(help);
		}
	}
	err
}

/// Emit `diagnostic`, each span as the compiler holds it.
fn emit(tcx: TyCtxt<'_>, spans: &Spans<'_>, diagnostic: Diagnostic) {
	let at = |span: SourceSpan| spans.diagnostic(spans.span(span));
	let mut err = match diagnostic.span {
		Some(span) => tcx.dcx().struct_span_err(at(span), diagnostic.message),
		None => tcx.dcx().struct_err(diagnostic.message),
	};
	for child in diagnostic.children {
		err = match child {
			Child::Note(Some(span), note) => err.with_span_note(at(span), note),
			Child::Note(None, note) => err.with_note(note),
			Child::Help(help) => err.with_help(help),
		};
	}
	err.emit();
}

/// Where `span` starts, relative to the crate's directory when inside it.
fn at(tcx: TyCtxt<'_>, span: Span) -> String {
	let sm = tcx.sess.source_map();
	let (file, line, col, ..) = sm.span_to_location_info(span);
	let Some(file) = file else {
		return "no location".to_string();
	};
	let name = file
		.name
		.display(rustc_span::RemapPathScopeComponents::DIAGNOSTICS)
		.to_string();
	let dir = std::env::var("CARGO_MANIFEST_DIR").expect("cargo sets CARGO_MANIFEST_DIR for the crate it compiles");
	let name = match name.strip_prefix(&format!("{dir}/")) {
		Some(rel) => rel.to_string(),
		None => name,
	};
	format!("{name}:{line}:{col}")
}

#[cfg(test)]
mod tests {
	#[test]
	fn strips_the_last_run_of_added_flags() {
		let args = |args: &str| args.split_whitespace().map(str::to_string).collect::<Vec<_>>();
		for (from, added, want) in [
			("-a -x -y -b", "-x -y", "-a -b"),
			// The consumer's own copy, before the export's, stays.
			("-x -y -a -x -y", "-x -y", "-x -y -a"),
			// Not a run: neither is the export's.
			("-x -a -y", "-x -y", "-x -a -y"),
			("-x -y", "", "-x -y"),
		] {
			assert_eq!(super::without(&args(from), &args(added)), args(want), "{from}");
		}
	}

	#[test]
	fn reads_cfgs_as_cargo_gives_them() {
		let printed = "debug_assertions\nfeature=\"x\"\nfoo\nfoo=\"a,b\"\nfoo=\"x\"\npanic=\"unwind\"\nproc_macro\n\
			target_abi=\"\"\ntarget_feature=\"sse\"\ntarget_feature=\"sse2\"\nunix\n";
		let cfgs = super::cfgs(printed).unwrap();
		let want = [
			("FOO", "a,b,x"),
			("PANIC", "unwind"),
			("TARGET_ABI", ""),
			("TARGET_FEATURE", "sse,sse2"),
			("UNIX", ""),
		];
		assert_eq!(
			cfgs.iter().map(|(k, v)| (k.as_str(), v.as_str())).collect::<Vec<_>>(),
			want
		);
		assert!(super::cfgs("foo=bar").is_err());
	}

	#[test]
	fn reads_cargo_debug_apart_from_rustflags() {
		let args = |args: &str| args.split(' ').map(str::to_string).collect::<Vec<_>>();
		// Cargo's own comes first, and `RUSTFLAGS`' after it.
		for (facade, queried, want) in [
			("--crate-name a -C debuginfo=2 -C opt-level=0", 0, true),
			("--crate-name a -C opt-level=3", 0, false),
			("--crate-name a -C opt-level=3 -Cdebuginfo=2", 1, false),
			("--crate-name a -C debuginfo=line-tables-only -C debuginfo=0", 1, true),
			("--crate-name a -C debuginfo=1 -g", 1, true),
			("--crate-name a --codegen=debuginfo=2 -C debuginfo=0", 1, true),
			("--crate-name a -C debuginfo=0", 1, false),
		] {
			assert_eq!(super::cargo_debug(&args(facade), queried), want, "{facade}");
		}
	}
}
