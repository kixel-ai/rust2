//! Cargo wrapper for checking the effects reachable from Rust APIs.
#![feature(rustc_private)]

extern crate rustc_abi;
extern crate rustc_ast;
extern crate rustc_attr_ir;
extern crate rustc_data_structures;
extern crate rustc_driver;
extern crate rustc_errors;
extern crate rustc_hir;
extern crate rustc_index;
extern crate rustc_infer;
extern crate rustc_interface;
extern crate rustc_lint;
extern crate rustc_lint_defs;
extern crate rustc_middle;
extern crate rustc_mir_dataflow;
extern crate rustc_mir_transform;
extern crate rustc_session;
extern crate rustc_span;
extern crate rustc_trait_selection;

mod audit;
mod linear;
mod lints;
mod proof;
mod roots;
mod verify;

use audit::Effect;
use rust2_driver::{cargo, launch::sysroot, reach, rustc::Invocation};
use rustc_driver::{Callbacks, Compilation};
use rustc_interface::interface::{Compiler, Config};
use rustc_middle::ty::TyCtxt;
use rustc_session::config::{InliningThreshold, host_tuple};
use rustc_span::Symbol;
use std::hash::{DefaultHasher, Hash, Hasher};
use std::process::ExitCode;

/// Each check with its flag, and the attribute that selects it. Lint levels select the panic check.
const EFFECTS: [(Effect, &str, Option<&str>); 4] = [
	(Effect::Impure, "--allow-impure", Some("pure")),
	(Effect::Panic, "--allow-panic", None),
	(Effect::Alloc, "--deny-alloc", Some("no_alloc")),
	(Effect::Lock, "--deny-lock", Some("no_lock")),
];

/// The codes of the notes that tell the CLI what a crate's check found to do.
const CHECKED: &str = "rust_pure::checked";
const EMPTY: &str = "rust_pure::empty";

const TOOL: &str = "rust2-pure";
const KEY: &str = "RUST2_PURE";
const USAGE: &str =
	"usage: rust2-pure [--allow-impure] [--allow-panic] [--deny-alloc] [--deny-lock] [--no-llvm-proof] [--annotated-only] [--verbose] [--manifest-path PATH] [-- CARGO_ARGS...]
Check purity and panic-freedom of public library APIs and binary entry points (default), or only annotated rust_pure roots.
Cargo selects packages as for cargo check, defaulting to --workspace.";

/// Run Cargo, or check one crate when Cargo invokes the wrapper.
pub fn main() -> ExitCode {
	let args: Vec<_> = std::env::args().collect();
	if let Some(invocation) = Invocation::detect(&args) {
		return invocation.run_with_cache(TOOL, args, Some(Box::new(audit::Encode)), |args, added| {
			let key = std::env::var(KEY).map_err(|e| e.to_string())?;
			let dir = sysroot::given(host_tuple())?.ok_or("missing MIR sysroot")?;
			if args[1..] == ["-vV"] {
				println!("rust2-pure-sysroot: {}", dir.display());
			}
			// Explicit --target separates build scripts and proc macros from target units,
			// even though they have the same triple.
			if !args.windows(2).any(|w| w[0] == "--target" && w[1] == host_tuple()) {
				return Ok(None);
			}
			added.extend(["--sysroot".into(), sysroot::argument(dir)?]);
			added.extend(
				[
					"-Zalways-encode-mir",
					"-Zinline-mir=no",
					"-Zub-checks=no",
					"-Cpanic=abort",
					"--cfg=rust_pure",
					"--check-cfg=cfg(rust_pure)",
					"-Zcrate-attr=feature(register_tool)",
					"-Zcrate-attr=register_tool(rust_pure)",
				]
				.map(String::from),
			);
			let primary = std::env::var_os("CARGO_PRIMARY_PACKAGE").is_some() && !args.iter().any(|a| a == "--test");
			// Workspace dependencies can be selected as roots on a subsequent
			// run. Only third-party units never need selection in dep-info.
			if !primary && args.windows(2).any(|w| w[0] == "--cap-lints" && w[1] == "allow") {
				return Ok(None);
			}
			Ok(Some(Box::new(Check {
				key,
				primary,
				args: added[1..].to_vec(),
			})))
		});
	}
	match run(&args[1..]) {
		Ok(()) => ExitCode::SUCCESS,
		Err(err) => {
			eprintln!("{TOOL}: {err}");
			ExitCode::FAILURE
		}
	}
}

fn run(mut args: &[String]) -> Result<(), String> {
	let mut manifest = None;
	let mut flags = std::collections::BTreeSet::new();
	let mut verbose = false;
	while let [arg, rest @ ..] = args {
		args = rest;
		match arg.as_str() {
			flag if (matches!(flag, "--annotated-only" | "--no-llvm-proof")
				|| EFFECTS.iter().any(|&(_, flag_name, _)| flag == flag_name))
				&& flags.insert(flag) => {}
			"--verbose" | "-v" => verbose = true,
			"--manifest-path" if manifest.is_none() => {
				let [path, rest @ ..] = args else {
					return Err(USAGE.into());
				};
				manifest = Some(std::path::Path::new(path));
				args = rest;
			}
			"--" => break,
			"--help" | "-h" => {
				println!("{USAGE}");
				return Ok(());
			}
			_ => return Err(format!("unexpected argument {arg}\n{USAGE}")),
		}
	}
	if args.iter().any(|a| a == "--target" || a.starts_with("--target=")) {
		return Err(format!("rust2-pure only checks the host target ({})", host_tuple()));
	}
	let annotated = flags.contains("--annotated-only");
	let explicit = EFFECTS.iter().any(|&(_, flag_name, _)| flags.contains(flag_name));
	if annotated && explicit
		|| !annotated
			&& !EFFECTS
				.iter()
				.any(|&(effect, flag, _)| public(effect, flags.contains(flag)))
	{
		return Err(USAGE.into());
	}
	if verbose {
		flags.insert("--verbose");
	}
	let exe = std::env::current_exe().map_err(|e| e.to_string())?;
	let mut hash = DefaultHasher::new();
	(manifest, args, std::fs::read(&exe).map_err(|e| e.to_string())?).hash(&mut hash);
	let mut cmd = cargo::command();
	cargo::Wrap::All.apply(&mut cmd, &exe);
	cmd.env(
		KEY,
		format!(
			"{}:{:x}",
			flags.into_iter().collect::<Vec<_>>().join(","),
			hash.finish()
		),
	)
	.env(sysroot::VAR, sysroot::resolve(TOOL, host_tuple())?)
	.args([
		"check",
		"--message-format=json",
		"--target",
		host_tuple(),
		"--target-dir",
	])
	.arg(cargo::target_dir(TOOL, manifest)?);
	if let Some(path) = manifest {
		cmd.arg("--manifest-path").arg(path);
	}
	if !args.iter().any(|a| {
		matches!(a.as_str(), "--workspace" | "--all" | "--package")
			|| a.starts_with("-p")
			|| a.starts_with("--package=")
	}) {
		cmd.arg("--workspace");
	}
	let output = cmd
		.args(args)
		.stderr(std::process::Stdio::inherit())
		.output()
		.map_err(|e| e.to_string())?;
	// Cargo replays rustc diagnostics on a cache hit, including the selection notes.
	let mut found = false;
	let mut inspected = false;
	for line in output.stdout.split(|&b| b == b'\n').filter(|line| !line.is_empty()) {
		let msg: serde_json::Value = serde_json::from_slice(line).map_err(|e| format!("reading Cargo output: {e}"))?;
		if msg["reason"] == "compiler-message" {
			let diag = &msg["message"];
			let code = &diag["code"]["code"];
			if code == CHECKED {
				found = true;
			} else if code == EMPTY {
				inspected = true;
			} else if let Some(rendered) = diag["rendered"].as_str() {
				eprint!("{rendered}");
			}
		}
	}
	if !output.status.success() {
		return Err(format!("cargo check failed ({})", output.status));
	}
	if !found && !inspected {
		return Err("Cargo checked no library or binary in the selection".into());
	}
	if annotated && !found {
		return Err("no annotated root in the selection".into());
	}
	Ok(())
}

fn public(effect: Effect, specified: bool) -> bool {
	match effect {
		Effect::Impure | Effect::Panic => !specified,
		Effect::Alloc | Effect::Lock => specified,
		Effect::Linear => false,
	}
}

struct Check {
	key: String,
	primary: bool,
	args: Vec<String>,
}
impl Callbacks for Check {
	fn config(&mut self, config: &mut Config) {
		// Every body must pass the pre-drop linearity sweep, including green
		// incremental units whose summaries feed downstream consumers.
		config.opts.incremental = None;
		// Both decide whether a symbol carries its instantiating crate, so
		// match the LLVM proof compilation to find each root there by name.
		config.opts.cg.link_dead_code = Some(true);
		config.opts.unstable_opts.cross_crate_inline_threshold = InliningThreshold::Never;
		config.register_lints = Some(Box::new(|_, store| lints::register(store)));
		config.override_queries = Some(|_, providers| {
			reach::configure_queries(providers);
			providers.queries.hir_attr_map = audit::attributes;
			lints::install(providers);
			linear::install(providers);
		});
	}
	fn after_crate_root_parsing(&mut self, compiler: &Compiler, _: &mut rustc_ast::Crate) -> Compilation {
		compiler
			.sess
			.env_depinfo
			.lock()
			.insert((Symbol::intern(KEY), Some(Symbol::intern(&self.key))));
		Compilation::Continue
	}
	fn after_analysis<'tcx>(&mut self, _: &Compiler, tcx: TyCtxt<'tcx>) -> Compilation {
		let mut found = linear::finish(tcx, self);
		lints::validate(tcx);
		if self.primary {
			for (effect, flag, attribute) in EFFECTS {
				let annotated = self.key.contains("--annotated-only") || !public(effect, self.key.contains(flag));
				let roots = roots::collect(tcx, annotated, |id| match attribute {
					Some(attribute) => roots::attributed(tcx, id, attribute),
					None => lints::asked(tcx, id),
				});
				found |= !roots.is_empty();
				// The panic check also answers for an `expect` outside any root.
				if !roots.is_empty() || effect == Effect::Panic {
					verify::check(tcx, roots, effect, self);
				}
			}
			let code = if found { CHECKED } else { EMPTY };
			let mut note = tcx.dcx().struct_note("rust2-pure: checked");
			note.is_lint(code.into(), false, None);
			note.emit();
		}
		Compilation::Continue
	}
}
