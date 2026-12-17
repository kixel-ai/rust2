//! Only one-field forwarding wrappers keep the inner boundary unchanged.
use super::*;

pub(super) fn implementation(tcx: TyCtxt<'_>, owner: DefId, trait_name: &str) -> Option<LocalDefId> {
	let mut methods = tcx
		.all_local_trait_impls(())
		.iter()
		.filter(|(tr, _)| path(tcx, **tr) == trait_name && !tr.is_local())
		.flat_map(|(_, impls)| impls.iter())
		.filter(|imp| {
			tcx.type_of(**imp)
				.instantiate_identity()
				.skip_norm_wip()
				.ty_adt_def()
				.is_some_and(|a| a.did() == owner)
		})
		.flat_map(|imp| tcx.associated_items(*imp).in_definition_order())
		.filter(|item| item.is_fn());
	let first = methods.next()?.def_id.as_local()?;
	methods.next().is_none().then_some(first)
}

pub(super) fn response(tcx: TyCtxt<'_>, owner: DefId) -> bool {
	let Some(id) = implementation(tcx, owner, "axum_core::response::into_response::IntoResponse") else {
		return false;
	};
	let body = tcx.hir_body_owned_by(id);
	let types = tcx.typeck(id);
	let [param] = body.params else { return false };
	let E::Block(
		hir::Block {
			stmts: [],
			expr: Some(tail),
			..
		},
		_,
	) = body.value.kind
	else {
		return false;
	};
	let E::MethodCall(_, recv, [], _) = tail.kind else {
		return false;
	};
	let E::Call(f, [arg]) = recv.kind else { return false };
	let E::Field(base, index) = arg.kind else { return false };
	index.name.as_str() == "0"
		&& object::forwarded(base, param)
		&& types.type_dependent_def_id(tail.hir_id).is_some_and(|d| {
			!d.is_local() && path(tcx, d) == "axum_core::response::into_response::IntoResponse::into_response"
		})
		&& function(types, f).is_some_and(|d| {
			!d.is_local()
				&& matches!(tcx.def_kind(d), DefKind::Ctor(..))
				&& path(tcx, tcx.parent(d)) == "axum::json::Json"
		})
}

pub(super) fn payload<'tcx>(tcx: TyCtxt<'tcx>, ty: Ty<'tcx>) -> Option<Ty<'tcx>> {
	let ty::Adt(adt, args) = ty.kind() else { return None };
	if !adt.is_struct() || adt.non_enum_variant().fields.len() != 1 {
		return None;
	}
	let field = adt.non_enum_variant().fields.iter().next()?;
	Some(field.ty(tcx, *args).skip_norm_wip())
}

fn binding(pat: &hir::Pat<'_>) -> Option<hir::HirId> {
	if let hir::PatKind::Binding(_, id, _, None) = pat.kind {
		Some(id)
	} else {
		None
	}
}

fn method_body<'tcx>(tcx: TyCtxt<'tcx>, id: LocalDefId) -> Option<(&'tcx [hir::Stmt<'tcx>], &'tcx hir::Block<'tcx>)> {
	let E::Closure(c) = tcx.hir_body_owned_by(id).value.kind else {
		return None;
	};
	let E::Block(outer, _) = tcx.hir_body(c.body).value.kind else {
		return None;
	};
	let E::Block(inner, _) = outer.expr?.peel_drop_temps().kind else {
		return None;
	};
	Some((outer.stmts, inner))
}

fn arg(stmt: &hir::Stmt<'_>) -> Option<hir::HirId> {
	let hir::StmtKind::Let(local) = stmt.kind else {
		return None;
	};
	binding(local.pat)
}

// A lowered ? or .await starts with a lang-item call on the operand.
pub(super) fn operand<'tcx>(expr: &'tcx Expr<'tcx>) -> Option<&'tcx Expr<'tcx>> {
	let E::Match(scrutinee, _, hir::MatchSource::TryDesugar(_) | hir::MatchSource::AwaitDesugar) = expr.kind else {
		return None;
	};
	let E::Call(_, [value]) = scrutinee.kind else {
		return None;
	};
	Some(value)
}

pub(super) fn request(tcx: TyCtxt<'_>, owner: DefId) -> Option<String> {
	let id = implementation(tcx, owner, "axum_core::extract::FromRequest")
		.or_else(|| implementation(tcx, owner, "axum_core::extract::FromRequestParts"))?;
	let (args, body) = method_body(tcx, id)?;
	let [req, state] = args else { return None };
	let [stmt] = body.stmts else { return None };
	let hir::StmtKind::Let(local) = stmt.kind else {
		return None;
	};
	let hir::PatKind::TupleStruct(_, [value], _) = local.pat.kind else {
		return None;
	};
	let types = tcx.typeck(id);
	let E::Call(ok, [result]) = body.expr?.kind else {
		return None;
	};
	let E::Call(ctor, [forward]) = result.kind else {
		return None;
	};
	if tcx.parent(function(types, ctor)?) != owner
		|| tcx.item_name(tcx.parent(function(types, ok)?)).as_str() != "Ok"
		|| place(forward) != Some((binding(value)?, None))
	{
		return None;
	}
	let mut awaited = operand(local.init?)?;
	if let E::MethodCall(_, recv, [_], _) = awaited.kind
		&& path(tcx, types.type_dependent_def_id(awaited.hir_id)?) == "core::result::map_err"
	{
		awaited = recv;
	}
	let E::Call(f, [input, s]) = operand(awaited)?.kind else {
		return None;
	};
	if place(input) != Some((arg(req)?, None)) || place(s) != Some((arg(state)?, None)) {
		return None;
	}
	let def = function(types, f)?;
	let target = path(tcx, types.pat_ty(local.pat).ty_adt_def()?.did());
	match (path(tcx, def).as_str(), target.as_str()) {
		("axum_core::extract::FromRequest::from_request", "axum::json::Json")
		| (
			"axum_core::extract::FromRequestParts::from_request_parts",
			"axum::extract::query::Query" | "axum::extract::path::Path",
		) => Some(target),
		_ => None,
	}
}

struct Uses<'tcx> {
	tcx: TyCtxt<'tcx>,
	param: hir::HirId,
	extensions: bool,
	unsupported: bool,
}
impl<'tcx> Visitor<'tcx> for Uses<'tcx> {
	fn visit_expr(&mut self, e: &'tcx Expr<'tcx>) {
		if let E::Field(base, field) = e.kind
			&& place(base) == Some((self.param, None))
			&& field.name.as_str() == "extensions"
		{
			self.extensions = true;
			return;
		}
		if let E::Closure(c) = e.kind {
			self.visit_expr(self.tcx.hir_body(c.body).value);
			return;
		}
		if place(e) == Some((self.param, None)) {
			self.unsupported = true;
		}
		intravisit::walk_expr(self, e);
	}
}

pub(super) enum Parts {
	Extension,
	Header(String),
}

pub(super) fn parts(tcx: TyCtxt<'_>, owner: DefId) -> Option<Parts> {
	let id = implementation(tcx, owner, "axum_core::extract::FromRequestParts")?;
	parts_method(tcx, id)
}

pub(super) fn optional_parts(tcx: TyCtxt<'_>, owner: DefId) -> Option<Parts> {
	let id = implementation(tcx, owner, "axum_core::extract::option::OptionalFromRequestParts")?;
	parts_method(tcx, id)
}

fn parts_method(tcx: TyCtxt<'_>, id: LocalDefId) -> Option<Parts> {
	let (args, body) = method_body(tcx, id)?;
	let param = arg(args.first()?)?;
	let mut visitor = Uses {
		tcx,
		param,
		extensions: false,
		unsupported: false,
	};
	visitor.visit_block(body);
	if !visitor.unsupported && visitor.extensions {
		return Some(Parts::Extension);
	}
	// Only a direct, unconditional lookup whose absence propagates a rejection
	// proves that this is a required header.
	let [stmt] = body.stmts else { return None };
	let hir::StmtKind::Let(local) = stmt.kind else {
		return None;
	};
	let required = operand(local.init?)?;
	let E::MethodCall(_, get, [reject], _) = required.kind else {
		return None;
	};
	let E::MethodCall(_, recv, [key], _) = get.kind else {
		return None;
	};
	let E::Field(parts, field) = recv.kind else { return None };
	let types = tcx.typeck(id);
	if place(parts) != Some((param, None))
		|| field.name.as_str() != "headers"
		|| path(tcx, types.type_dependent_def_id(get.hir_id)?) != "http::header::map::get"
		|| path(tcx, types.type_dependent_def_id(required.hir_id)?) != "core::option::ok_or"
	{
		return None;
	}
	let mut rest = Uses {
		tcx,
		param,
		extensions: false,
		unsupported: false,
	};
	rest.visit_expr(reject);
	rest.visit_expr(body.expr?);
	(!rest.unsupported).then_some(Parts::Header(literal(tcx, key).ok()?.to_ascii_lowercase()))
}
