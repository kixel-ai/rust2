use std::collections::HashMap;
use std::process::ExitCode;

use rustc_attr_ir::find_attr;
use rustc_driver::{Callbacks, Compilation};
use rustc_hir::def::DefKind;
use rustc_interface::interface::{Compiler, Config};
use rustc_middle::ty::{self, TyCtxt};
use rustc_span::def_id::LocalDefId;
use rustc_span::sym;

use crate::{
	Mode,
	cache::{Cache, Image, Proof},
	vm,
};

pub struct Test {
	pub id: LocalDefId,
	pub name: String,
	pub panic: Option<Option<String>>,
}

impl Test {
	pub fn output<'tcx>(&self, tcx: TyCtxt<'tcx>) -> ty::Ty<'tcx> {
		tcx.fn_sig(self.id).instantiate_identity().skip_binder().output()
	}
}

#[derive(Default)]
pub struct Report {
	outcomes: Vec<serde_json::Value>,
	error: Option<serde_json::Value>,
}

impl Report {
	pub fn error(&mut self, tcx: TyCtxt<'_>, span: rustc_span::Span, kind: &str, message: &str) {
		let span = tcx.sess.source_map().span_to_diagnostic_string(span.source_callsite());
		self.failure(&span, kind, message);
	}
	pub fn failure(&mut self, span: &str, kind: &str, message: &str) {
		self.error = Some(serde_json::json!({"kind":kind,"message":message,"span":span}));
	}

	pub fn outcome(&mut self, name: &str, pass: bool, panic: bool) {
		self.outcomes
			.push(serde_json::json!({"name":name,"result":if pass {"pass"}else{"fail"},"should_panic":panic}));
	}
}

struct Session<'a> {
	output: Option<std::fs::File>,
	mode: Mode,
	report: Report,
	filter: &'a crate::Selection<'a>,
	tier: Proof,
	count: usize,
	passed: bool,
	cache: Option<Cache>,
	image: Option<Image>,
}

pub fn run(args: &[String], mode: Mode, filter: &crate::Selection<'_>, json: bool) -> ExitCode {
	if !args.iter().any(|arg| arg == "--test") {
		eprintln!("rust2-vm: expected a --test invocation");
		return ExitCode::FAILURE;
	}
	let cache = match Cache::new(args, mode, filter) {
		Ok(c) => c,
		Err(e) => {
			eprintln!("rust2-vm: {e}");
			return ExitCode::FAILURE;
		}
	};
	let mut session = Session {
		output: None,
		cache,
		image: None,
		mode,
		filter,
		count: 0,
		report: Report::default(),
		passed: false,
		tier: if matches!(mode, Mode::Yolo | Mode::Prove) {
			Proof::Yolo
		} else {
			Proof::Checked
		},
	};
	let pass = match session.run(args) {
		Ok(pass) => pass,
		Err(e) => {
			eprintln!("rust2-vm: {e}");
			false
		}
	};
	let tier = match session.tier {
		Proof::Yolo => "yolo",
		Proof::Checked => "mir",
	};
	let verdict = if pass { "pass" } else { "fail" };
	let report = if json {
		serde_json::json!({"tier": tier, "result": verdict, "tests": session.count,"outcomes":session.report.outcomes,"error":session.report.error}).to_string()
	} else {
		let mut text = format!("tier={tier} {verdict} tests={}", session.count);
		if let Some(error) = session.report.error {
			text.push_str(&format!(" kind={} span={}", error["kind"], error["span"]));
		}
		text
	};
	if let Some((_, log)) = filter.vango {
		// Procedural macros may write arbitrary bytes to the compiler's stdout.
		if let Err(error) = std::fs::write(std::path::Path::new(log).with_extension("report"), report) {
			eprintln!("rust2-vm: writing test report: {error}");
			return ExitCode::FAILURE;
		}
	} else {
		println!("{report}");
	}
	if pass { ExitCode::SUCCESS } else { ExitCode::FAILURE }
}

impl Callbacks for Session<'_> {
	fn config(&mut self, config: &mut Config) {
		if let Some(cache) = &self.cache {
			config.file_loader = Some(Box::new(cache.sources.clone()));
		}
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
		self.tier = Proof::Checked;
		if self.mode == Mode::Prove {
			if let (Some(cache), Some(image)) = (&self.cache, self.image.take()) {
				match cache.prove(tcx, image) {
					Ok(image) => self.image = image,
					Err(e) => {
						tcx.dcx().err(format!("cannot validate bytecode: {e}"));
					}
				}
			}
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
	fn run(&mut self, args: &[String]) -> crate::Result<bool> {
		// Keep guest prints out of rustc's JSON stream, even without a trailing newline.
		if let Some((_, log)) = self.filter.vango {
			self.output = Some(std::fs::File::create(
				std::path::Path::new(log).with_extension("guest"),
			)?);
		}
		if let Some(cache) = &self.cache
			&& let Some(program) = cache.load()?
		{
			let passed = program.execute(self.mode, &mut self.report, self.output.take());
			self.count = self.report.outcomes.len();
			if self.mode == Mode::Prove && passed {
				self.tier = Proof::Checked;
			}
			return Ok(passed);
		}
		let code = rustc_driver::catch_with_exit_code(|| rustc_driver::compiler_entrypoint(args, self));
		let passed = code == ExitCode::SUCCESS && self.passed;
		if passed && let (Some(cache), Some(image)) = (&self.cache, self.image.take()) {
			cache.save(image, self.tier)?;
		}
		Ok(passed)
	}

	fn evaluate(&mut self, tcx: TyCtxt<'_>) {
		let mut functions = HashMap::new();
		let mut markers = Vec::new();
		for def in tcx.hir_crate_items(()).definitions() {
			if tcx.def_kind(def) == DefKind::Fn {
				functions.insert((tcx.parent(def.to_def_id()), tcx.item_name(def.to_def_id())), def);
			} else if let Some(name) = find_attr!(tcx, def, RustcTestMarker(name) => name.to_string())
				&& self.filter.matches(&name)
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
				let span = tcx.def_span(id);
				let test = Test {
					id,
					name,
					panic: find_attr!(tcx, id, ShouldPanic { reason } => reason.map(|s|s.to_string())),
				};
				let output = test.output(tcx);
				let reason = if !(output.is_unit()
					|| output.is_never()
					|| matches!(output.kind(),ty::Adt(adt,args) if tcx.is_diagnostic_item(sym::Result,adt.did()) && args.type_at(0).is_unit()))
				{
					Some("unsupported test return type")
				} else {
					None
				};
				if let Some(reason) = reason {
					self.report.error(tcx, span, "Refusal", reason);
					tcx.dcx().span_err(span, reason);
					return;
				}
				tests.push(test);
			}
		}
		tests.sort_by(|a, b| a.name.cmp(&b.name));
		let Some(program) = vm::lower(tcx, &tests, self.mode, &mut self.report) else {
			return;
		};
		if let Some(cache) = &self.cache {
			match cache.encode(tcx, &program) {
				Ok(image) => self.image = image,
				Err(e) => {
					tcx.dcx().err(format!("cannot encode bytecode: {e}"));
					return;
				}
			}
		}

		self.passed = tcx.dcx().has_errors().is_none()
			&& (self.mode == Mode::Check || program.execute(self.mode, &mut self.report, self.output.take()));
		self.count = if self.mode == Mode::Check {
			tests.len()
		} else {
			self.report.outcomes.len()
		};
	}
}
