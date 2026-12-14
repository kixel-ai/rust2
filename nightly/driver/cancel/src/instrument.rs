//! Modify only post-borrowck target MIR. No expansion, source attributes or unsafe blocks.
use std::collections::{BTreeMap, BTreeSet};
use std::sync::{Mutex, OnceLock};

use rustc_ast::visit::{self, Visitor};
use rustc_attr_ir::LangItem;
use rustc_driver::{Callbacks, Compilation};
use rustc_hir::def::DefKind;
use rustc_interface::interface::{Compiler, Config};
use rustc_middle::mir::interpret::CTFE_ALLOC_SALT;
use rustc_middle::mir::*;
use rustc_middle::ty::{self, Ty, TyCtxt, TypeFoldable, TypeFolder, TypeSuperFoldable};
use rustc_span::Spanned;
use rustc_span::def_id::{DefId, LocalDefId};
use rustc_span::{Span, Symbol, sym};

pub const KEY: &str = "RUST2_CANCEL_RUNTIME";

pub fn job(args: &[String], added: &mut Vec<String>) -> Result<Option<rust2_driver::rustc::Job>, String> {
	// Cargo's explicit --target separates even native builds from their host dependencies.
	if !args.iter().any(|a| a == "--target") || args.windows(2).any(|w| w[0] == "--crate-type" && w[1] == "proc-macro")
	{
		return Ok(None);
	}
	let runtime = std::env::var(KEY).map_err(|err| err.to_string())?;
	added.extend([
		"-Zunstable-options".into(),
		// Preserve the separate suspension stores and source locations even under --release.
		"-Zmir-opt-level=0".into(),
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
		// Redirect direct helper dependencies after rustc expands Cargo's
		// argfiles. The helper and the probes must share the same TLS.
		let externs = &config.opts.externs;
		let runtime = &externs.get("rust2_cancel_runtime").expect("forced runtime").location;
		config.opts.externs = rustc_session::config::Externs::new(
			externs
				.iter()
				.map(|(name, entry)| {
					let mut entry = entry.clone();
					if entry.files().is_some_and(|mut files| {
						files.any(|file| {
							file.original()
								.file_name()
								.is_some_and(|name| name.to_string_lossy().starts_with("librust2_cancel-"))
						})
					}) {
						entry.location = runtime.clone();
					}
					(name.clone(), entry)
				})
				.collect(),
		);
		// The provider identity isn't an input to rustc's incremental dependency graph.
		config.opts.incremental = None;
		config.override_queries = Some(|_, providers| {
			let _ = ORIGINAL.set(providers.queries.optimized_mir);
			providers.queries.optimized_mir = instrument;
		});
	}

	fn after_expansion<'tcx>(&mut self, _: &Compiler, tcx: TyCtxt<'tcx>) -> Compilation {
		if tcx.sess.opts.test {
			let mut names = Tests::default();
			visit::walk_crate(&mut names, &tcx.resolver_for_lowering().1.borrow());
			let _ = TESTS.set(names.0);
		}
		Compilation::Continue
	}

	fn after_analysis<'tcx>(&mut self, _: &Compiler, tcx: TyCtxt<'tcx>) -> Compilation {
		// rustc sees Cargo's resolved package metadata and binary paths, including
		// renamed targets. Save only test variables, never the ambient environment,
		// beside the tests whose executor call cannot be guarded.
		if tcx.sess.opts.test {
			let vars: BTreeMap<_, _> = std::env::vars_os()
				.filter_map(|(name, value)| {
					let name = name.to_str()?;
					["CARGO_PKG_", "CARGO_BIN_EXE_", "CARGO_MANIFEST_"]
						.iter()
						.any(|prefix| name.starts_with(prefix))
						.then(|| (name.to_owned(), value.to_string_lossy().into_owned()))
				})
				.collect();
			let tests = TESTS.get().expect("expanded tests");
			for id in tcx.hir_body_owners() {
				// The harness's marker const shares its test function's path.
				if tcx.def_kind(id) == DefKind::Fn && tests.contains(&tcx.def_path_str(id)) {
					tcx.ensure_ok().optimized_mir(id);
				}
			}
			let unguarded = UNGUARDED.lock().expect("unguarded tests");
			let sidecar = serde_json::json!({ "vars": vars, "unguarded": *unguarded });
			let path = tcx.output_filenames(()).with_extension("cancel-env");
			if let Err(err) = std::fs::write(&path, serde_json::to_vec(&sidecar).expect("string maps")) {
				tcx.dcx().fatal(format!("writing {}: {err}", path.display()));
			}
		}
		Compilation::Continue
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

static TESTS: OnceLock<BTreeSet<String>> = OnceLock::new();
// Each test calling a supported executor it cannot guard, with that call's site.
static UNGUARDED: Mutex<BTreeMap<String, String>> = Mutex::new(BTreeMap::new());

#[derive(Default)]
struct Tests(BTreeSet<String>);

impl<'ast> Visitor<'ast> for Tests {
	fn visit_item(&mut self, item: &'ast rustc_ast::Item) {
		for attr in &item.attrs {
			if attr.has_name(sym::rustc_test_marker)
				&& let Some(name) = attr.value_str()
			{
				self.0.insert(name.to_string());
			}
		}
		visit::walk_item(self, item);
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
	if TESTS.get().is_some_and(|tests| tests.contains(&tcx.def_path_str(id))) {
		match guard_root(tcx, original) {
			Ok(guarded) => return tcx.arena.alloc(guarded),
			// A test that never enters a supported executor has no async teardown.
			Err(None) => {}
			// Report only when the sweep selects this test, so a filter skips it.
			Err(Some(span)) => {
				let site = tcx.sess.source_map().span_to_diagnostic_string(span.source_callsite());
				UNGUARDED
					.lock()
					.expect("unguarded tests")
					.insert(tcx.def_path_str(id), site);
			}
		}
	}
	body.map_or(original, |body| tcx.arena.alloc(body))
}

// A trailing semicolon puts a unit result in a temporary. Permit only
// compiler cleanup between that executor call and the return.
fn tail(body: &Body<'_>, mut bb: BasicBlock) -> bool {
	for _ in body.basic_blocks.indices() {
		let block = &body.basic_blocks[bb];
		if !block.statements.iter().all(|stmt| match &stmt.kind {
			StatementKind::StorageDead(_) | StatementKind::Nop => true,
			StatementKind::Assign(pair) => pair.0.as_local() == Some(RETURN_PLACE) && body.return_ty().is_unit(),
			_ => false,
		}) {
			return false;
		}
		match block.terminator().kind {
			TerminatorKind::Return => return true,
			TerminatorKind::Drop { target, .. } | TerminatorKind::Goto { target, .. } => bb = target,
			_ => return false,
		}
	}
	false
}

// Setup calls supply a diagnostic only if there is no final executor call.
// Two final calls would leave one branch without cancellation coverage.
fn guard_root<'tcx>(tcx: TyCtxt<'tcx>, original: &Body<'tcx>) -> Result<Body<'tcx>, Option<Span>> {
	let mut setup = None;
	let mut root = None;
	for (bb, block) in original.basic_blocks.iter_enumerated() {
		if !executor(tcx, block) {
			continue;
		}
		let span = block.terminator().source_info.span;
		if !is_final(original, block) {
			setup = Some(span);
		} else if root.is_some() {
			return Err(Some(span));
		} else {
			root = Some((bb, block));
		}
	}
	let (bb, block) = root.ok_or(setup)?;
	guard_call(tcx, original, bb, block).ok_or(Some(block.terminator().source_info.span))
}

fn is_final(body: &Body<'_>, block: &BasicBlockData<'_>) -> bool {
	match &block.terminator().kind {
		TerminatorKind::Call {
			destination,
			target: Some(target),
			..
		} => destination.as_local() == Some(RETURN_PLACE) || tail(body, *target),
		_ => false,
	}
}

fn executor(tcx: TyCtxt<'_>, block: &BasicBlockData<'_>) -> bool {
	let TerminatorKind::Call { func, .. } = &block.terminator().kind else {
		return false;
	};
	let Some((callee, _)) = func.const_fn_def() else {
		return false;
	};
	if !tcx
		.opt_item_name(callee)
		.is_some_and(|s| matches!(s.as_str(), "block_on" | "run" | "run_seeded"))
	{
		return false;
	}
	let mut path = tcx.def_path_str(callee);
	if callee.is_local() {
		path = format!("{}::{path}", tcx.crate_name(callee.krate));
	}
	matches!(
		path.as_str(),
		"tokio::runtime::Runtime::block_on"
			| "tokio::runtime::Handle::block_on"
			| "tokio::runtime::LocalRuntime::block_on"
			| "tokio::task::LocalSet::block_on"
			| "kio::clock::sim::run"
			| "kio::clock::sim::run_seeded"
	)
}

fn guard_call<'tcx>(
	tcx: TyCtxt<'tcx>,
	original: &Body<'tcx>,
	bb: BasicBlock,
	block: &BasicBlockData<'tcx>,
) -> Option<Body<'tcx>> {
	let TerminatorKind::Call {
		func,
		args: operands,
		destination,
		..
	} = &block.terminator().kind
	else {
		return None;
	};
	let (callee, args) = func.const_fn_def()?;
	let output = destination.ty(&original.local_decls, tcx).ty;
	let f = args.type_at(0);
	// Tokio erases its test body to Pin<&mut dyn Future>. Guard the
	// coroutine at creation, before pinning, so its owner can drop it
	// inside poll while the runtime is still entered.
	if let ty::Adt(pin, params) = f.kind()
		&& tcx.is_lang_item(pin.did(), LangItem::Pin)
		&& let ty::Ref(_, inner, _) = params.type_at(0).kind()
	{
		if !matches!(inner.kind(), ty::Dynamic(..)) {
			return None;
		}
		let future = operands.last()?.node.place()?.as_local()?;
		let owner = pin_block(original, bb, future)?;
		return guard_pinned(tcx, original, output, owner);
	}
	// A borrowed root would drop only the borrow, leaving the future to drop
	// after the executor returns.
	let mut root = f;
	while let ty::Adt(adt, params) = root.kind()
		&& (adt.is_box() || tcx.is_lang_item(adt.did(), LangItem::Pin))
	{
		root = params.type_at(0);
	}
	if matches!(root.kind(), ty::Ref(..)) {
		return None;
	}
	let (wrap, guard) = constructor(tcx, f, output, block.terminator().source_info.span)?;
	let mut body = original.clone();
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
	blocks[bb].terminator = Some(call_with(
		source_info,
		wrap,
		[future, test_name(tcx, original)],
		local,
		target,
		unwind,
	));
	Some(body)
}

fn constructor<'tcx>(
	tcx: TyCtxt<'tcx>,
	f: Ty<'tcx>,
	output: Ty<'tcx>,
	span: Span,
) -> Option<(Operand<'tcx>, Ty<'tcx>)> {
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
		return None;
	};
	let def = runtime(tcx, name);
	let guard = tcx
		.fn_sig(def)
		.instantiate(tcx, params)
		.skip_norm_wip()
		.skip_binder()
		.output();
	Some((Operand::function_handle(tcx, def, params.as_slice(), span), guard))
}

struct Wrap<'tcx> {
	tcx: TyCtxt<'tcx>,
	future: Ty<'tcx>,
	guard: Ty<'tcx>,
}

impl<'tcx> TypeFolder<TyCtxt<'tcx>> for Wrap<'tcx> {
	fn cx(&self) -> TyCtxt<'tcx> {
		self.tcx
	}
	fn fold_ty(&mut self, ty: Ty<'tcx>) -> Ty<'tcx> {
		if ty == self.future {
			self.guard
		} else {
			ty.super_fold_with(self)
		}
	}
}

// Test attributes can insert arbitrary setup before Tokio creates its body.
// Follow only the moves and trait-object coercion feeding this block_on.
fn pin_block(body: &Body<'_>, mut bb: BasicBlock, mut local: Local) -> Option<BasicBlock> {
	let blocks = &body.basic_blocks;
	for _ in blocks.indices() {
		for stmt in blocks[bb].statements.iter().rev() {
			if let Some((place, value)) = stmt.kind.as_assign()
				&& place.as_local() == Some(local)
			{
				let (Rvalue::Use(source, _) | Rvalue::Cast(_, source, _)) = value else {
					return None;
				};
				local = source.place()?.as_local()?;
			}
		}
		let &[prev] = blocks.predecessors()[bb].as_slice() else {
			return None;
		};
		if let TerminatorKind::Call { destination, .. } = &blocks[prev].terminator().kind
			&& destination.as_local() == Some(local)
		{
			return Some(prev);
		}
		bb = prev;
	}
	None
}

fn guard_pinned<'tcx>(
	tcx: TyCtxt<'tcx>,
	original: &Body<'tcx>,
	output: Ty<'tcx>,
	owner: BasicBlock,
) -> Option<Body<'tcx>> {
	let entry = &original.basic_blocks[owner];
	let (i, local) = entry.statements.iter().enumerate().find_map(|(i, stmt)| {
		let (place, Rvalue::Aggregate(kind, _)) = stmt.kind.as_assign()? else {
			return None;
		};
		matches!(**kind, AggregateKind::Coroutine(..)).then_some((i, place.as_local()?))
	})?;
	let info = entry.statements[i].source_info;
	let future = original.local_decls[local].ty;
	let TerminatorKind::Call { func, .. } = &entry.terminator().kind else {
		return None;
	};
	let (pin, args) = func.const_fn_def()?;
	if tcx.opt_item_name(pin)?.as_str() != "new_unchecked"
		|| !matches!(args.type_at(0).kind(),ty::Ref(_,inner,_) if *inner==future)
	{
		return None;
	}
	let (wrap, guard) = constructor(tcx, future, output, info.span)?;
	// The anonymous coroutine type is unique to this expression. Change
	// its moves, borrows and Pin::new_unchecked instantiation together.
	let mut body = original.clone().fold_with(&mut Wrap { tcx, future, guard });
	let tmp = body.local_decls.push(LocalDecl::new(future, info.span));
	let blocks = body.basic_blocks.as_mut();
	let entry = &mut blocks[owner];
	let rest = entry.statements.split_off(i + 1);
	let mut make = original.basic_blocks[owner].statements[i].clone();
	make.kind.as_assign_mut()?.0 = tmp.into();
	entry.statements[i] = make;
	let next = BasicBlockData::new_stmts(rest, entry.terminator.take()?, false);
	let target = blocks.push(next);
	blocks[owner].terminator = Some(call_with(
		info,
		wrap,
		[Operand::Move(tmp.into()), test_name(tcx, original)],
		local,
		target,
		UnwindAction::Continue,
	));
	Some(body)
}

fn test_name<'tcx>(tcx: TyCtxt<'tcx>, body: &Body<'tcx>) -> Operand<'tcx> {
	string(tcx, body.span, &tcx.def_path_str(body.source.def_id()))
}

fn call_with<'tcx, const N: usize>(
	source_info: SourceInfo,
	func: Operand<'tcx>,
	args: [Operand<'tcx>; N],
	destination: Local,
	target: BasicBlock,
	unwind: UnwindAction,
) -> Terminator<'tcx> {
	let span = source_info.span;
	Terminator {
		source_info,
		kind: TerminatorKind::Call {
			func,
			args: Box::new(args.map(|node| Spanned { node, span })),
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
	string(tcx, span, &label)
}

fn string<'tcx>(tcx: TyCtxt<'tcx>, span: Span, label: &str) -> Operand<'tcx> {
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
	call_with(
		info,
		func,
		[site],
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
				// By-move async closures have a synthetic body id distinct from the state type.
				&& matches!(place.ty(&body.local_decls, tcx).ty.kind(), ty::Coroutine(..))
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
