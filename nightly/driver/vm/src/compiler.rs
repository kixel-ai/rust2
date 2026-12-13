use std::collections::HashMap;
use std::process::ExitCode;

use rustc_attr_ir::find_attr;
use rustc_driver::{Callbacks, Compilation};
use rustc_hir::def::DefKind;
use rustc_interface::interface::{Compiler, Config};
use rustc_middle::ty::TyCtxt;
use rustc_span::def_id::LocalDefId;

use crate::{Mode, vm};

pub struct Test {
	pub id: LocalDefId,
	pub name: String,
	pub panic: bool,
}

struct Session<'a> {
	mode: Mode,
	filter: &'a str,
	tier: &'static str,
	count: usize,
	passed: bool,
}

pub fn run(args: &[String], mode: Mode, filter: &str, json: bool) -> ExitCode {
	if !args.iter().any(|arg| arg == "--test") {
		eprintln!("rust2-vm: expected a --test invocation");
		return ExitCode::FAILURE;
	}
	let mut session = Session {
		mode,
		filter,
		count: 0,
		passed: false,
		tier: if matches!(mode, Mode::Yolo | Mode::Prove) {
			"yolo"
		} else {
			"mir"
		},
	};
	let code = rustc_driver::catch_with_exit_code(|| rustc_driver::compiler_entrypoint(args, &mut session));
	let pass = code == ExitCode::SUCCESS && session.passed;
	let verdict = if pass { "pass" } else { "fail" };
	if json {
		println!(
			"{}",
			serde_json::json!({"tier": session.tier, "result": verdict, "tests": session.count})
		);
	} else {
		println!("tier={} {verdict} tests={}", session.tier, session.count);
	}
	if pass { ExitCode::SUCCESS } else { ExitCode::FAILURE }
}

impl Callbacks for Session<'_> {
	fn config(&mut self, config: &mut Config) {
		config.opts.output_types =
			rustc_session::config::OutputTypes::new(&[(rustc_session::config::OutputType::Metadata, None)]);
		if self.mode == Mode::Yolo {
			config.override_queries = Some(|_, providers| {
				providers.queries.mir_borrowck = |tcx, def| {
					if tcx.opaque_types_defined_by(def).is_empty() {
						Ok(tcx.arena.alloc(Default::default()))
					} else {
						let mut stock = rustc_middle::query::Providers::default();
						rustc_borrowck::provide(&mut stock);
						(stock.mir_borrowck)(tcx, def)
					}
				};
			});
		}
		if matches!(self.mode, Mode::Yolo | Mode::Prove) {
			config.opts.incremental = None;
		} else if let Some(out) = &config.output_dir {
			config.opts.incremental = Some(out.join("rust2-vm-incremental"));
		}
	}

	fn after_expansion<'tcx>(&mut self, _: &Compiler, tcx: TyCtxt<'tcx>) -> Compilation {
		if matches!(self.mode, Mode::Check | Mode::Test) {
			return Compilation::Continue;
		}
		self.evaluate(tcx);
		if self.mode == Mode::Prove && self.passed {
			self.passed = false;
			Compilation::Continue
		} else {
			Compilation::Stop
		}
	}

	fn after_analysis<'tcx>(&mut self, _: &Compiler, tcx: TyCtxt<'tcx>) -> Compilation {
		self.tier = "mir";
		if self.mode == Mode::Prove {
			self.passed = tcx.dcx().has_errors().is_none();
		} else {
			self.evaluate(tcx);
			// Only the metadata-only backend finalizes the incremental session.
			if self.passed {
				return Compilation::Continue;
			}
		}
		Compilation::Stop
	}
}

impl Session<'_> {
	fn evaluate(&mut self, tcx: TyCtxt<'_>) {
		let mut functions = HashMap::new();
		let mut markers = Vec::new();
		for def in tcx.hir_crate_items(()).definitions() {
			if tcx.def_kind(def) == DefKind::Fn {
				functions.insert((tcx.parent(def.to_def_id()), tcx.item_name(def.to_def_id())), def);
			} else if let Some(name) = find_attr!(tcx, def, RustcTestMarker(name) => name.to_string())
				&& name.contains(self.filter)
			{
				markers.push((def, name));
			}
		}
		let mut tests = Vec::new();
		for (marker, name) in markers {
			let key = (tcx.parent(marker.to_def_id()), tcx.item_name(marker.to_def_id()));
			let Some(&id) = functions.get(&key) else {
				tcx.dcx().span_err(tcx.def_span(marker), "unsupported test descriptor");
				return;
			};
			if !find_attr!(tcx, id, Ignore { .. }) {
				tests.push(Test {
					id,
					name,
					panic: find_attr!(tcx, id, ShouldPanic { .. }),
				});
			}
		}
		tests.sort_by(|a, b| a.name.cmp(&b.name));
		self.count = tests.len();
		self.passed = vm::evaluate(tcx, &tests, self.mode) && tcx.dcx().has_errors().is_none();
	}
}
