//! The binary as rustc: plain for every crate but a selected package's, which it lints in
//! rustc's own lint pass.

use std::process::ExitCode;

use rust2_driver::rustc::Invocation;
use rustc_ast as ast;
use rustc_driver::{Callbacks, Compilation};
use rustc_interface::interface::{Compiler, Config};
use rustc_middle::ty::TyCtxt;
use rustc_span::Symbol;

/// The variable the CLI passes the wrapper its mode in, with its own identity.
pub(crate) const KEY: &str = "RUST2_LITE";

/// The cfg a linted crate compiles under, which its `cfg_attr` reads to allow a lint.
const CFG: &str = "rust_lite_lint";

/// Which rules run.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Mode {
	/// The crate-boundary rules.
	Boundary,
	/// Those, and the async rules of a poll-first crate.
	DenyAsync,
	/// No rules: report what the crate monomorphizes instead.
	Profile,
}

impl Mode {
	pub(crate) fn name(self) -> &'static str {
		match self {
			Mode::Boundary => "boundary",
			Mode::DenyAsync => "deny-async",
			Mode::Profile => "profile",
		}
	}
}

/// Run as rustc, with `args` as cargo passed them.
pub(crate) fn run(invocation: Invocation, args: Vec<String>) -> ExitCode {
	invocation.run("rust2-lite", args, |args, added| {
		let Ok(key) = std::env::var(KEY) else {
			return Ok(None);
		};
		let mode = match key.split_once(':').map(|(mode, _)| mode) {
			Some("boundary") => Mode::Boundary,
			Some("deny-async") => Mode::DenyAsync,
			Some("profile") => Mode::Profile,
			_ => return Err(format!("{KEY} is malformed: {key}")),
		};
		// A dependency's metadata, as `cargo check` writes it, holds no MIR of its generic
		// functions, which a profile instantiates. Every crate goes through the driver then,
		// in a target directory of the profile's own, whose crates all hold it.
		if mode == Mode::Profile && args.iter().any(|a| a == "--crate-name") {
			added.push("-Zalways-encode-mir".into());
			// Cargo caps the lints of a crate outside the workspace and its path dependencies,
			// which only the cache in `RUSTC_WRAPPER`, if any, compiles.
			if args.iter().any(|a| a == "--cap-lints") && std::env::var_os("CARGO_PRIMARY_PACKAGE").is_none() {
				return Ok(None);
			}
		}
		// Never tests, harnessless ones (`--cfg test`) included, or build scripts.
		let test = args.iter().any(|a| a == "--test") || args.windows(2).any(|w| w[0] == "--cfg" && w[1] == "test");
		let build_script = args
			.windows(2)
			.any(|w| w[0] == "--crate-name" && w[1].starts_with("build_script_"));
		if test || build_script {
			return Ok(None);
		}
		// Only what cargo was asked for. Cargo's fingerprint omits the selection, which the key
		// holds, so every member records it, and a member compiled unselected compiles again
		// once a run selects it.
		if std::env::var_os("CARGO_PRIMARY_PACKAGE").is_none() {
			return Ok(Some(Box::new(Lint { key, mode: None }) as rust2_driver::rustc::Job));
		}
		added.extend(
			[
				"--cfg",
				CFG,
				"--check-cfg",
				&format!("cfg({CFG})"),
				"-Zcrate-attr=feature(register_tool)",
				"-Zcrate-attr=register_tool(rust_lite)",
				// A violation stops no dependent's lint: the crate compiles, and the CLI fails
				// the run on what it reports. Cargo then also replays a fresh crate's reports.
				"--cap-lints",
				"warn",
			]
			.map(String::from),
		);
		Ok(Some(
			Box::new(Lint { key, mode: Some(mode) }) as rust2_driver::rustc::Job
		))
	})
}

/// Records the key in the crate's dep-info, and lints the crate in `mode`, if any.
struct Lint {
	key: String,
	mode: Option<Mode>,
}

impl Callbacks for Lint {
	fn config(&mut self, config: &mut Config) {
		let Some(mode) = self.mode else {
			return;
		};
		// A profile still registers the lints, which the crate's `allow`s name.
		config.register_lints = Some(Box::new(move |_, store| {
			store.register_lints(crate::rules::LINTS);
			if mode != Mode::Profile {
				store.register_late_lint_pass(Box::new(move |_| Box::new(crate::rules::Pass { mode })));
			}
		}));
	}

	fn after_crate_root_parsing(&mut self, compiler: &Compiler, _: &mut ast::Crate) -> Compilation {
		// Cargo's dep-info then names the key, so a new one reruns the lint.
		compiler
			.sess
			.env_depinfo
			.lock()
			.insert((Symbol::intern(KEY), Some(Symbol::intern(&self.key))));
		Compilation::Continue
	}

	fn after_analysis<'tcx>(&mut self, _: &Compiler, tcx: TyCtxt<'tcx>) -> Compilation {
		if self.mode == Some(Mode::Profile) {
			let profile = crate::profile::collect(tcx);
			let json = serde_json::to_string(&profile).expect("a profile serializes");
			tcx.dcx().note(format!("{}{json}", crate::profile::NOTE));
		}
		Compilation::Continue
	}
}
