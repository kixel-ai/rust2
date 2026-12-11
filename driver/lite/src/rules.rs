//! The `rust_lite` lints, each a pattern that multiplies compile CPU, and the late lint
//! pass that finds them once rustc has type-checked the crate.

use rustc_errors::{Diag, DiagCtxtHandle, Diagnostic, Level};
use rustc_hir::def::{DefKind, Res};
use rustc_hir::def_id::{DefId, LocalDefId};
use rustc_hir::intravisit::{self, Visitor};
use rustc_hir::{self as hir, ClosureKind, CoroutineDesugaring, CoroutineKind, CoroutineSource};
use rustc_lint::{LateContext, LateLintPass, Lint, declare_tool_lint, impl_lint_pass};
use rustc_middle::ty::adjustment::{Adjust, PointerCoercion};
use rustc_middle::ty::{self, Ty, TyCtxt, TypeVisitableExt, TypeckResults};
use rustc_span::Span;
use rustc_structures::CrateType;

use crate::job::Mode;

declare_tool_lint! {
	/// A `tokio` spawn of a future that is not `Pin<Box<dyn Future>>`, which compiles the
	/// runtime's task machinery once per future type.
	pub rust_lite::UNBOXED_SPAWN, Deny,
	"a tokio spawn of an unboxed future",
	report_in_external_macro: true
}

declare_tool_lint! {
	/// An exported `async fn` or `-> impl Future`, whose state machine every crate that
	/// awaits it compiles again.
	pub rust_lite::UNBOXED_ASYNC_BOUNDARY, Deny,
	"an exported function returning an unboxed future",
	report_in_external_macro: true
}

declare_tool_lint! {
	/// An exported generic function that never erases its type parameters into a `dyn`, or
	/// an exported generic type, which each crate using it compiles once per instantiation.
	pub rust_lite::GENERIC_BOUNDARY, Deny,
	"an exported generic item without erasure",
	report_in_external_macro: true
}

declare_tool_lint! {
	/// A `serde` derive on an exported type, whose generic impls each serializer
	/// instantiates in every crate that uses it.
	pub rust_lite::SERDE_BOUNDARY, Deny,
	"a serde derive on an exported type",
	report_in_external_macro: true
}

declare_tool_lint! {
	/// A crate's distinct concrete `HashMap`, `HashSet`, `BTreeMap`, or `BTreeSet` beyond
	/// [`COLLECTION_LIMIT`] of one kind, each compiling its own copy of the collection.
	pub rust_lite::COLLECTION_INSTANTIATIONS, Deny,
	"too many distinct instantiations of one std collection",
	report_in_external_macro: true
}

declare_tool_lint! {
	/// Async code in a poll-first crate: `async fn`, `async {}`, or `async ||`. Only under
	/// `--deny-async`.
	pub rust_lite::ASYNC_CODE, Deny,
	"async code in a poll-first crate",
	report_in_external_macro: true
}

declare_tool_lint! {
	/// A hand-written `-> impl Future` in a poll-first crate. Only under `--deny-async`.
	pub rust_lite::IMPL_FUTURE, Deny,
	"a function returning `impl Future` in a poll-first crate",
	report_in_external_macro: true
}

/// Every lint, which the driver registers whatever its mode, so an `allow` of any reads the same.
pub(crate) const LINTS: &[&Lint] = &[
	UNBOXED_SPAWN,
	UNBOXED_ASYNC_BOUNDARY,
	GENERIC_BOUNDARY,
	SERDE_BOUNDARY,
	COLLECTION_INSTANTIATIONS,
	ASYNC_CODE,
	IMPL_FUTURE,
];

/// How many distinct concrete instantiations of one std collection a crate compiles before
/// each further one is a violation.
pub(crate) const COLLECTION_LIMIT: usize = 4;

pub(crate) struct Pass {
	pub(crate) mode: Mode,
}

impl_lint_pass!(Pass => [
	UNBOXED_SPAWN,
	UNBOXED_ASYNC_BOUNDARY,
	GENERIC_BOUNDARY,
	SERDE_BOUNDARY,
	COLLECTION_INSTANTIATIONS,
	ASYNC_CODE,
	IMPL_FUTURE
]);

impl<'tcx> LateLintPass<'tcx> for Pass {
	fn check_crate(&mut self, cx: &LateContext<'tcx>) {
		let tcx = cx.tcx;
		// What another crate can name: a library's. A binary, cdylib, or proc macro exports no
		// Rust item a dependent compiles.
		let library = tcx
			.crate_types()
			.iter()
			.any(|t| matches!(t, CrateType::Rlib | CrateType::Dylib));
		let mut collections = Collections::default();
		for owner in tcx.hir_crate_items(()).definitions() {
			match tcx.def_kind(owner) {
				DefKind::Fn | DefKind::AssocFn => self.function(tcx, owner, library),
				DefKind::Struct | DefKind::Enum | DefKind::Union => {
					if library && exported(tcx, owner) && generic(tcx, owner.to_def_id()) {
						lint(
							tcx,
							GENERIC_BOUNDARY,
							owner,
							tcx.def_span(owner),
							Message {
								text: format!(
									"exported generic type `{}` compiles once per instantiation in each crate using it",
									tcx.def_path_str(owner)
								),
								help: "hold the parameter behind a `dyn`, or allow it where callers need the concrete type",
							},
						);
					}
					for field in tcx.adt_def(owner).all_fields() {
						let local = field.did.expect_local();
						collections.add(
							tcx,
							tcx.type_of(field.did).instantiate_identity().skip_normalization(),
							tcx.local_def_id_to_hir_id(local),
							tcx.def_span(local),
						);
					}
				}
				DefKind::Impl { of_trait: true } if library => serde(tcx, owner),
				_ => {}
			}
		}
		for body in tcx.hir_body_owners() {
			let typeck = tcx.typeck(body);
			let mut walk = Walk {
				tcx,
				typeck,
				mode: self.mode,
				collections: &mut collections,
			};
			walk.visit_body(tcx.hir_body_owned_by(body));
		}
		collections.report(tcx);
	}
}

impl Pass {
	fn function(&self, tcx: TyCtxt<'_>, owner: LocalDefId, library: bool) {
		// A trait impl's signature is its trait's, which the trait's own definition answers for.
		let in_trait_impl = matches!(tcx.def_kind(tcx.local_parent(owner)), DefKind::Impl { of_trait: true });
		let is_async = tcx.asyncness(owner).is_async();
		let future = (!in_trait_impl).then(|| returns_future(tcx, owner)).flatten();
		let span = tcx.def_span(owner);
		let name = tcx.def_path_str(owner);
		if library && !in_trait_impl && exported(tcx, owner) {
			if is_async || future.is_some() {
				lint(
					tcx,
					UNBOXED_ASYNC_BOUNDARY,
					owner,
					span,
					Message {
						text: format!(
							"exported `{name}` returns an unboxed future, which each crate awaiting it compiles again"
						),
						help: "return `Pin<Box<dyn Future<Output = T> + Send + '_>>`",
					},
				);
			}
			if generic(tcx, owner.to_def_id()) && !erases(tcx, owner) {
				lint(
					tcx,
					GENERIC_BOUNDARY,
					owner,
					span,
					Message {
						text: format!(
							"exported generic `{name}` compiles once per instantiation in each crate calling it"
						),
						help: "take a `dyn`, coerce the parameter into one, or convert the arguments and forward them to one non-generic function",
					},
				);
			}
		}
		if self.mode == Mode::DenyAsync {
			if is_async {
				lint(
					tcx,
					ASYNC_CODE,
					owner,
					span,
					Message {
						text: format!("`async fn {name}` in a poll-first crate"),
						help: "write a `poll_*` function or a `Future` with its own state",
					},
				);
			} else if let Some(future) = future {
				lint(
					tcx,
					IMPL_FUTURE,
					owner,
					future,
					Message {
						text: format!("`{name}` returns `impl Future` in a poll-first crate"),
						help: "write a `poll_*` function or a named `Future` type",
					},
				);
			}
		}
	}
}

/// Emit `lint` at `span`, at the levels in force at `owner`'s node.
fn lint(tcx: TyCtxt<'_>, lint: &'static Lint, owner: LocalDefId, span: Span, message: Message) {
	emit(tcx, lint, tcx.local_def_id_to_hir_id(owner), span, message);
}

/// Emit `lint` at the levels in force at `node`, at `span` as rustc renders it: a span in
/// another crate's source, such as inside std's `vec!`, moves to its call site in this crate.
/// Cargo's JSON, which the CLI lists, keeps the span as emitted.
fn emit(tcx: TyCtxt<'_>, lint: &'static Lint, node: hir::HirId, span: Span, message: Message) {
	let span = match tcx.sess.source_map().is_imported(span) {
		true => span.source_callsite(),
		false => span,
	};
	tcx.emit_node_span_lint(lint, node, span, message);
}

/// A lint's message, and how to fix what it found.
struct Message {
	text: String,
	help: &'static str,
}

impl<'a> Diagnostic<'a> for Message {
	fn into_diag(self, dcx: DiagCtxtHandle<'a>, level: Level) -> Diag<'a> {
		Diag::new(dcx, level, self.text).with_help(self.help)
	}
}

fn exported(tcx: TyCtxt<'_>, def: LocalDefId) -> bool {
	tcx.effective_visibilities(()).is_exported(def)
}

/// Whether `def` has type or const parameters of its own, which monomorphize.
fn generic(tcx: TyCtxt<'_>, def: DefId) -> bool {
	tcx.generics_of(def)
		.own_params
		.iter()
		.any(|p| !matches!(p.kind, ty::GenericParamDefKind::Lifetime))
}

/// The span of `def`'s written `-> impl Future`, if it returns one.
fn returns_future(tcx: TyCtxt<'_>, def: LocalDefId) -> Option<Span> {
	let decl = tcx.hir_fn_decl_by_hir_id(tcx.local_def_id_to_hir_id(def))?;
	let hir::FnRetTy::Return(ret) = decl.output else {
		return None;
	};
	let hir::TyKind::OpaqueDef(opaque) = ret.kind else {
		return None;
	};
	// An `async fn`'s own desugared return answers to `asyncness`.
	if matches!(opaque.origin, hir::OpaqueTyOrigin::AsyncFn { .. }) {
		return None;
	}
	let future = tcx.lang_items().future_trait()?;
	tcx.explicit_item_bounds(opaque.def_id)
		.skip_binder()
		.iter()
		.any(|(clause, _)| clause.as_trait_clause().is_some_and(|t| t.def_id() == future))
		.then_some(ret.span)
}

/// Whether generic `def` erases its own parameters, so what it compiles per instantiation
/// is a shim: its body coerces a value of a type naming them into a `dyn`, or it only
/// converts its arguments, by their own methods, and forwards them to one call no own
/// parameter instantiates.
fn erases(tcx: TyCtxt<'_>, def: LocalDefId) -> bool {
	let Some(body) = tcx.hir_maybe_body_owned_by(def) else {
		return false;
	};
	let generics = tcx.generics_of(def);
	let is_own = |index: u32| generics.own_params.iter().any(|own| own.index == index);
	let names_own = |arg: ty::GenericArg<'_>| match arg.kind() {
		ty::GenericArgKind::Type(ty) => matches!(ty.kind(), ty::Param(p) if is_own(p.index)),
		ty::GenericArgKind::Const(ct) => matches!(ct.kind(), ty::ConstKind::Param(p) if is_own(p.index)),
		ty::GenericArgKind::Lifetime(_) => false,
	};
	let own = |ty: Ty<'_>| ty.walk().any(names_own);
	let typeck = tcx.typeck(def);
	let params = body
		.params
		.iter()
		.filter_map(|p| match p.pat.kind {
			hir::PatKind::Binding(_, id, ..) => Some(id),
			_ => None,
		})
		.collect();
	let mut walk = Erasure {
		typeck,
		own: &own,
		params,
		unsize: false,
		calls: 0,
		branches: false,
	};
	walk.visit_body(body);
	if walk.unsize {
		return true;
	}
	// Conversions of arguments, and the forward.
	if walk.branches || walk.calls > 1 {
		return false;
	}
	let mut tail = body.value;
	while let hir::ExprKind::Block(block, None) = tail.kind {
		if !block.stmts.iter().all(|s| matches!(s.kind, hir::StmtKind::Let(_))) {
			return false;
		}
		let Some(expr) = block.expr else {
			return false;
		};
		tail = expr;
	}
	let args = match tail.kind {
		hir::ExprKind::Call(callee, _) => typeck.node_args(callee.hir_id),
		hir::ExprKind::MethodCall(..) => typeck.node_args(tail.hir_id),
		_ => return false,
	};
	!args.iter().any(|arg| arg.walk().any(names_own))
}

struct Erasure<'a, 'tcx, F> {
	typeck: &'tcx TypeckResults<'tcx>,
	own: &'a F,
	/// Whether a value of a type naming an own parameter is coerced into a `dyn`.
	unsize: bool,
	/// The bindings of the function's arguments.
	params: Vec<hir::HirId>,
	/// Calls other than a method of an argument, such as its `.into()`.
	calls: usize,
	/// Whether the body branches or loops, or holds a closure.
	branches: bool,
}

impl<'tcx, F: Fn(Ty<'tcx>) -> bool> Visitor<'tcx> for Erasure<'_, 'tcx, F> {
	fn visit_expr(&mut self, expr: &'tcx hir::Expr<'tcx>) {
		let mut source = self.typeck.expr_ty(expr);
		for adjust in self.typeck.expr_adjustments(expr) {
			if matches!(adjust.kind, Adjust::Pointer(PointerCoercion::Unsize))
				&& (self.own)(source)
				&& has_dyn(adjust.target)
			{
				self.unsize = true;
			}
			source = adjust.target;
		}
		match expr.kind {
			hir::ExprKind::MethodCall(_, receiver, ..)
				if matches!(
					receiver.kind,
					hir::ExprKind::Path(hir::QPath::Resolved(None, hir::Path { res: Res::Local(id), .. }))
						if self.params.contains(id)
				) => {}
			hir::ExprKind::Call(..) | hir::ExprKind::MethodCall(..) => self.calls += 1,
			hir::ExprKind::If(..) | hir::ExprKind::Match(..) | hir::ExprKind::Loop(..) | hir::ExprKind::Closure(..) => {
				self.branches = true
			}
			_ => {}
		}
		intravisit::walk_expr(self, expr);
	}
}

fn has_dyn(ty: Ty<'_>) -> bool {
	ty.walk()
		.any(|arg| arg.as_type().is_some_and(|ty| matches!(ty.kind(), ty::Dynamic(..))))
}

/// A `serde` derive's impl for an exported type.
fn serde(tcx: TyCtxt<'_>, imp: LocalDefId) {
	let trait_ = tcx
		.impl_trait_ref(imp)
		.instantiate_identity()
		.skip_normalization()
		.def_id;
	// serde re-exports its traits from serde_core.
	let krate = tcx.crate_name(trait_.krate);
	if !matches!(krate.as_str(), "serde" | "serde_core")
		|| !matches!(tcx.item_name(trait_).as_str(), "Serialize" | "Deserialize")
	{
		return;
	}
	let expn = tcx.def_span(imp).ctxt().outer_expn_data();
	if !matches!(
		expn.kind,
		rustc_span::hygiene::ExpnKind::Macro(rustc_span::hygiene::MacroKind::Derive, _)
	) {
		return;
	}
	let ty::Adt(adt, _) = tcx.type_of(imp).instantiate_identity().skip_normalization().kind() else {
		return;
	};
	let Some(local) = adt.did().as_local() else {
		return;
	};
	if !exported(tcx, local) {
		return;
	}
	let name = tcx.def_path_str(local);
	let derive = tcx.item_name(trait_);
	lint(
		tcx,
		SERDE_BOUNDARY,
		local,
		expn.call_site,
		Message {
			text: format!(
				"`#[derive({derive})]` on exported `{name}` compiles its generic impl in every crate that serializes it"
			),
			help: "keep serde on a crate-private wire type, or use rust-lite's reflection codec",
		},
	);
}

/// Walks a body for spawns, async code, and collection types.
struct Walk<'a, 'tcx> {
	tcx: TyCtxt<'tcx>,
	typeck: &'tcx TypeckResults<'tcx>,
	mode: Mode,
	collections: &'a mut Collections<'tcx>,
}

// Each closure and constant is a body owner of its own, which the pass walks with its own
// type-check results, so the walk descends into no nested body.
impl<'tcx> Visitor<'tcx> for Walk<'_, 'tcx> {
	fn visit_expr(&mut self, expr: &'tcx hir::Expr<'tcx>) {
		if let Some(ty) = self.typeck.node_type_opt(expr.hir_id) {
			self.collections.add(self.tcx, ty, expr.hir_id, expr.span);
		}
		self.spawn(expr);
		if self.mode == Mode::DenyAsync
			&& let hir::ExprKind::Closure(closure) = expr.kind
		{
			// An `async fn`'s body answers to its function, and an `async ||`'s inner coroutine
			// to its closure.
			let what = match closure.kind {
				ClosureKind::Coroutine(CoroutineKind::Desugared(
					CoroutineDesugaring::Async | CoroutineDesugaring::AsyncGen,
					CoroutineSource::Block,
				)) => Some("`async` block"),
				ClosureKind::CoroutineClosure(CoroutineDesugaring::Async | CoroutineDesugaring::AsyncGen) => {
					Some("`async` closure")
				}
				_ => None,
			};
			if let Some(what) = what {
				emit(
					self.tcx,
					ASYNC_CODE,
					expr.hir_id,
					expr.span,
					Message {
						text: format!("{what} in a poll-first crate"),
						help: "write a `Future` with its own state",
					},
				);
			}
		}
		intravisit::walk_expr(self, expr);
	}

	fn visit_pat(&mut self, pat: &'tcx hir::Pat<'tcx>) {
		if let Some(ty) = self.typeck.node_type_opt(pat.hir_id) {
			self.collections.add(self.tcx, ty, pat.hir_id, pat.span);
		}
		intravisit::walk_pat(self, pat);
	}
}

impl<'tcx> Walk<'_, 'tcx> {
	/// A tokio spawn of a future that is not boxed into a `dyn`.
	fn spawn(&self, expr: &'tcx hir::Expr<'tcx>) {
		let (callee, args) = match expr.kind {
			hir::ExprKind::Call(callee, _) => match self.typeck.expr_ty(callee).kind() {
				ty::FnDef(def, args) => (*def, args.skip_binder()),
				_ => return,
			},
			hir::ExprKind::MethodCall(..) => match self.typeck.type_dependent_def_id(expr.hir_id) {
				Some(def) => (def, self.typeck.node_args(expr.hir_id)),
				None => return,
			},
			_ => return,
		};
		let tcx = self.tcx;
		if tcx.crate_name(callee.krate).as_str() != "tokio"
			|| !matches!(
				tcx.item_name(callee).as_str(),
				"spawn" | "spawn_local" | "spawn_on" | "spawn_local_on"
			) {
			return;
		}
		// The spawned future is the spawn's own type parameter.
		let Some(param) = tcx
			.generics_of(callee)
			.own_params
			.iter()
			.find(|p| matches!(p.kind, ty::GenericParamDefKind::Type { .. }))
		else {
			return;
		};
		let future = args.type_at(param.index as usize);
		if boxed_dyn(tcx, future) {
			return;
		}
		emit(
			tcx,
			UNBOXED_SPAWN,
			expr.hir_id,
			expr.span,
			Message {
				text: format!(
					"`{}` of unboxed `{future}` compiles the task machinery for this future type",
					tcx.def_path_str(callee)
				),
				help: "spawn a `Pin<Box<dyn Future<Output = T> + Send>>` through one non-generic helper",
			},
		);
	}
}

/// `Pin<Box<dyn _>>` or `Box<dyn _>`.
fn boxed_dyn<'tcx>(tcx: TyCtxt<'tcx>, ty: Ty<'tcx>) -> bool {
	let ty = match ty.kind() {
		ty::Adt(adt, args) if tcx.lang_items().pin_type() == Some(adt.did()) => args.type_at(0),
		_ => ty,
	};
	ty.is_box() && matches!(ty.boxed_ty().map(|t| t.kind()), Some(ty::Dynamic(..)))
}

/// The distinct concrete std collection types a crate compiles, each with the node and span
/// where it first appears, whose lint levels it answers to, in the order found.
#[derive(Default)]
struct Collections<'tcx> {
	seen: Vec<(Ty<'tcx>, hir::HirId, Span)>,
}

impl<'tcx> Collections<'tcx> {
	/// Each concrete collection `ty` names, at `node`, even inside a generic type.
	fn add(&mut self, tcx: TyCtxt<'tcx>, ty: Ty<'tcx>, node: hir::HirId, span: Span) {
		if ty.has_infer() || ty.references_error() {
			return;
		}
		for arg in ty.walk() {
			let Some(inner) = arg.as_type() else { continue };
			if collection(tcx, inner).is_none() || inner.has_param() {
				continue;
			}
			let inner = tcx.erase_and_anonymize_regions(inner);
			if !self.seen.iter().any(|(t, ..)| *t == inner) {
				self.seen.push((inner, node, span));
			}
		}
	}

	/// Lint each instantiation past the limit of its kind.
	fn report(self, tcx: TyCtxt<'tcx>) {
		let mut counts: Vec<(&'static str, usize)> = Vec::new();
		let totals = |kind: &str| {
			self.seen
				.iter()
				.filter(|(t, ..)| collection(tcx, *t) == Some(kind))
				.count()
		};
		for (ty, node, span) in &self.seen {
			let kind = collection(tcx, *ty).expect("only collections are seen");
			let n = match counts.iter_mut().find(|(k, _)| *k == kind) {
				Some((_, n)) => {
					*n += 1;
					*n
				}
				None => {
					counts.push((kind, 1));
					1
				}
			};
			if n > COLLECTION_LIMIT {
				let total = totals(kind);
				emit(
					tcx,
					COLLECTION_INSTANTIATIONS,
					*node,
					*span,
					Message {
						text: format!(
							"`{ty}` is distinct `{kind}` instantiation {n} of {total} in this crate, past {COLLECTION_LIMIT}"
						),
						help: "reuse an instantiation, or erase the collection with rust-lite's collections",
					},
				);
			}
		}
	}
}

/// The std collection `ty` is, if it is one.
fn collection(tcx: TyCtxt<'_>, ty: Ty<'_>) -> Option<&'static str> {
	let ty::Adt(adt, _) = ty.kind() else {
		return None;
	};
	let name = tcx.get_diagnostic_name(adt.did())?;
	["HashMap", "HashSet", "BTreeMap", "BTreeSet"]
		.into_iter()
		.find(|kind| name.as_str() == *kind)
}
