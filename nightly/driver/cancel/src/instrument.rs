//! Modify only post-borrowck target MIR. No expansion, source attributes or unsafe blocks.
use std::sync::OnceLock;

use rustc_attr_ir::LangItem;
use rustc_driver::{Callbacks, Compilation};
use rustc_interface::interface::{Compiler, Config};
use rustc_middle::mir::interpret::CTFE_ALLOC_SALT;
use rustc_middle::mir::*;
use rustc_middle::ty::{self, Ty, TyCtxt};
use rustc_span::Spanned;
use rustc_span::def_id::{DefId, LocalDefId};
use rustc_span::{Span, Symbol, sym};

pub const KEY: &str = "RUST2_CANCEL_RUNTIME";

pub fn job(args: &[String], added: &mut Vec<String>) -> Result<Option<rust2_driver::rustc::Job>, String> {
	// Cargo's explicit --target separates even native builds from their host dependencies.
	if !args.iter().any(|a| a == "--target")
		|| args.windows(2).any(|w| {
			(w[0] == "--crate-name" && (w[1].starts_with("build_script_") || w[1] == "rust2_cancel"))
				|| (w[0] == "--crate-type" && w[1] == "proc-macro")
		}) {
		return Ok(None);
	}
	let runtime = std::env::var(KEY).map_err(|err| err.to_string())?;
	let dir = std::path::Path::new(&runtime)
		.parent()
		.ok_or("missing runtime directory")?;
	// A dev-dependency must use the very same TLS as the instrumented library.
	for i in 1..added.len() {
		if added[i - 1] == "--extern"
			&& let Some((alias, path)) = added[i].split_once('=')
			&& std::path::Path::new(path)
				.file_name()
				.is_some_and(|name| name.to_string_lossy().starts_with("librust2_cancel-"))
		{
			added[i] = format!("{alias}={runtime}");
		}
	}
	added.extend([
		"-Zunstable-options".into(),
		// Preserve the separate suspension stores and source locations even under --release.
		"-Zmir-opt-level=0".into(),
		format!("-Ldependency={}", dir.display()),
		"--extern".into(),
		format!("force,noprelude:rust2_cancel_runtime={runtime}"),
	]);
	Ok(Some(Box::new(Instrument(runtime))))
}

struct Instrument(String);
type Provider = for<'tcx> fn(TyCtxt<'tcx>, LocalDefId) -> &'tcx Body<'tcx>;
static ORIGINAL: OnceLock<Provider> = OnceLock::new();

impl Callbacks for Instrument {
	fn config(&mut self, config: &mut Config) {
		config.override_queries = Some(|_, providers| {
			let _ = ORIGINAL.set(providers.queries.optimized_mir);
			providers.queries.optimized_mir = instrument;
		});
	}

	fn after_crate_root_parsing(&mut self, compiler: &Compiler, _: &mut rustc_ast::Crate) -> Compilation {
		compiler
			.sess
			.env_depinfo
			.lock()
			.insert((Symbol::intern(KEY), Some(Symbol::intern(&self.0))));
		Compilation::Continue
	}
}

fn runtime(tcx: TyCtxt<'_>, name: &str) -> DefId {
	let krate = tcx
		.crates(())
		.iter()
		.find(|&&id| tcx.crate_name(id).as_str() == "rust2_cancel_runtime")
		.expect("forced runtime");
	tcx.module_children(krate.as_def_id())
		.iter()
		.find(|item| item.ident.name.as_str() == name)
		.expect("embedded runtime export")
		.res
		.def_id()
}

fn instrument(tcx: TyCtxt<'_>, id: LocalDefId) -> &Body<'_> {
	let original = ORIGINAL.get().expect("installed provider")(tcx, id);
	let mut body = None;
	if let ty::Adt(adt, _) = original.return_ty().kind()
		&& tcx.is_lang_item(adt.did(), LangItem::Poll)
	{
		let changed = body.insert(original.clone());
		if original.coroutine_kind().is_some() {
			suspensions(tcx, changed);
		} else {
			returns(tcx, changed);
		}
	}
	if tcx.sess.opts.test {
		for (bb, block) in original.basic_blocks.iter_enumerated() {
			let TerminatorKind::Call { func, destination, .. } = &block.terminator().kind else {
				continue;
			};
			let Some((callee, args)) = func.const_fn_def() else {
				continue;
			};
			if !tcx
				.opt_item_name(callee)
				.is_some_and(|s| matches!(s.as_str(), "block_on" | "run" | "run_seeded"))
			{
				continue;
			}
			let path = tcx.def_path_str(callee);
			if !matches!(
				path.as_str(),
				"tokio::runtime::Runtime::block_on"
					| "tokio::runtime::Handle::block_on"
					| "tokio::runtime::LocalRuntime::block_on"
					| "tokio::task::LocalSet::block_on"
					| "kio::clock::sim::run"
					| "kio::clock::sim::run_seeded"
			) {
				continue;
			}
			let output = destination.ty(&original.local_decls, tcx).ty;
			let f = args.type_at(0);
			let (name, params) = if output.is_unit() {
				("__rust2_cancel_unit", tcx.mk_args(&[f.into()]))
			} else if let ty::Adt(adt, types) = output.kind()
				&& tcx.is_diagnostic_item(sym::Result, adt.did())
				&& types.type_at(0).is_unit()
			{
				(
					"__rust2_cancel_result",
					tcx.mk_args(&[f.into(), types.type_at(1).into()]),
				)
			} else {
				continue;
			};
			let body = body.get_or_insert_with(|| original.clone());
			let wrap = runtime(tcx, name);
			let guard = tcx
				.fn_sig(wrap)
				.instantiate(tcx, params)
				.skip_norm_wip()
				.skip_binder()
				.output();
			let blocks = body.basic_blocks.as_mut();
			let mut call = blocks[bb].terminator.take().expect("original call");
			let source_info = call.source_info;
			let local = body.local_decls.push(LocalDecl::new(guard, source_info.span));
			let TerminatorKind::Call { func, args, unwind, .. } = &mut call.kind else {
				unreachable!()
			};
			*func = Operand::function_handle(tcx, callee, &[guard.into()], source_info.span);
			let arg = args.last_mut().expect("future");
			let future = std::mem::replace(&mut arg.node, Operand::Move(local.into()));
			let unwind = *unwind;
			let target = blocks.push(BasicBlockData::new(call, false));
			blocks[bb].terminator = Some(call_one(
				source_info,
				Operand::function_handle(tcx, wrap, params.as_slice(), source_info.span),
				future,
				local,
				target,
				unwind,
			));
		}
	}
	body.map_or(original, |body| tcx.arena.alloc(body))
}

fn call_one<'tcx>(
	source_info: SourceInfo,
	func: Operand<'tcx>,
	node: Operand<'tcx>,
	destination: Local,
	target: BasicBlock,
	unwind: UnwindAction,
) -> Terminator<'tcx> {
	let span = source_info.span;
	Terminator {
		source_info,
		kind: TerminatorKind::Call {
			func,
			args: Box::new([Spanned { node, span }]),
			destination: destination.into(),
			target: Some(target),
			unwind,
			call_source: CallSource::Misc,
			fn_span: span,
		},
	}
}

fn site<'tcx>(tcx: TyCtxt<'tcx>, span: Span, label: &str) -> Operand<'tcx> {
	let label = format!(
		"{label} {}",
		tcx.sess.source_map().span_to_diagnostic_string(span.source_callsite())
	);
	let alloc_id = tcx.allocate_bytes_dedup(label.as_bytes(), CTFE_ALLOC_SALT);
	let value = ConstValue::Slice {
		alloc_id,
		meta: label.len() as u64,
	};
	Operand::Constant(Box::new(ConstOperand {
		span,
		user_ty: None,
		const_: Const::Val(value, Ty::new_static_str(tcx)),
	}))
}

fn probe<'tcx>(
	tcx: TyCtxt<'tcx>,
	info: SourceInfo,
	site: Operand<'tcx>,
	dest: Local,
	target: BasicBlock,
) -> Terminator<'tcx> {
	let func = Operand::function_handle(tcx, runtime(tcx, "__rust2_cancel_probe"), &[], info.span);
	call_one(
		info,
		func,
		site,
		dest,
		target,
		UnwindAction::Terminate(UnwindTerminateReason::Abi),
	)
}

fn suspensions<'tcx>(tcx: TyCtxt<'tcx>, body: &mut Body<'tcx>) {
	let dest = body.local_decls.push(LocalDecl::new(tcx.types.unit, body.span));
	let name = tcx.def_path_str(body.source.def_id());
	let blocks = body.basic_blocks.as_mut();
	for bb in blocks.indices().collect::<Vec<_>>() {
		let block = &mut blocks[bb];
		let Some((i, info, state)) = block.statements.iter().enumerate().find_map(|(i, stmt)| {
			if let StatementKind::SetDiscriminant { place, variant_index } = &stmt.kind
				&& variant_index.as_usize() >= 3
				&& matches!(place.ty(&body.local_decls, tcx).ty.kind(), ty::Coroutine(id, _) if *id == body.source.def_id())
			{
				Some((i, stmt.source_info, variant_index.as_usize()))
			} else {
				None
			}
		}) else {
			continue;
		};
		let rest = block.statements.split_off(i + 1);
		let next = BasicBlockData::new_stmts(rest, block.terminator.take().expect("suspend"), block.is_cleanup);
		let target = blocks.push(next);
		let site = site(tcx, info.span, &format!("Yield {name}#{state}"));
		blocks[bb].terminator = Some(probe(tcx, info, site, dest, target));
	}
}

fn returns<'tcx>(tcx: TyCtxt<'tcx>, body: &mut Body<'tcx>) {
	let output = body.return_ty();
	let ty::Adt(adt, _) = output.kind() else { unreachable!() };
	let pending = adt.variant_index_with_id(tcx.lang_items().poll_pending_variant().expect("Poll::Pending"));
	let discr = adt.discriminant_for_variant(tcx, pending);
	let tag = body.local_decls.push(LocalDecl::new(discr.ty, body.span));
	let dest = body.local_decls.push(LocalDecl::new(tcx.types.unit, body.span));
	let origin = body
		.local_decls
		.push(LocalDecl::new(Ty::new_static_str(tcx), body.span));
	let name = tcx.def_path_str(body.source.def_id());
	let blocks = body.basic_blocks.as_mut();
	let info = blocks[START_BLOCK].terminator().source_info;
	let mark = |info: SourceInfo, bb: BasicBlock| {
		Statement::new(
			info,
			StatementKind::Assign(Box::new((
				origin.into(),
				Rvalue::Use(
					site(tcx, info.span, &format!("Poll::Pending {name}#{bb:?}")),
					WithRetag::No,
				),
			))),
		)
	};
	// Return blocks can merge. Carry the location of the assignment to _0 through the join.
	blocks[START_BLOCK].statements.insert(0, mark(info, START_BLOCK));
	for bb in blocks.indices().collect::<Vec<_>>() {
		let block = &mut blocks[bb];
		let term = block.terminator();
		let assignment = if matches!(&term.kind, TerminatorKind::Call { destination, .. } if destination.as_local() == Some(RETURN_PLACE))
		{
			Some(term.source_info)
		} else {
			block
				.statements
				.iter()
				.rev()
				.find(|s| {
					s.kind
						.as_assign()
						.is_some_and(|(place, _)| place.as_local() == Some(RETURN_PLACE))
				})
				.map(|s| s.source_info)
		};
		if let Some(info) = assignment {
			block.statements.push(mark(info, bb));
		}
		if !matches!(block.terminator().kind, TerminatorKind::Return) {
			continue;
		}
		let ret = block.terminator.take().expect("return");
		let info = ret.source_info;
		block.statements.push(Statement::new(
			info,
			StatementKind::Assign(Box::new((tag.into(), Rvalue::Discriminant(RETURN_PLACE.into())))),
		));
		let target = blocks.push(BasicBlockData::new(ret, false));
		let trace = blocks.push(BasicBlockData::new(
			probe(tcx, info, Operand::Copy(origin.into()), dest, target),
			false,
		));
		blocks[bb].terminator = Some(Terminator {
			source_info: info,
			kind: TerminatorKind::SwitchInt {
				discr: Operand::Move(tag.into()),
				targets: SwitchTargets::new([(discr.val, trace)].into_iter(), target),
			},
		});
	}
}
