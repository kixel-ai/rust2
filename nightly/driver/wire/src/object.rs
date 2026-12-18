//! Recognize the generic newtype that only forwards map input to its payload.
use super::*;
use collect::path;
use rust2_wire::{Field, Layout, Record, Shape};
use rustc_hir::{self as hir, ExprKind};
use rustc_middle::ty::{self, TyCtxt};
use rustc_span::def_id::DefId;

pub fn forwarded(arg: &hir::Expr<'_>, param: &hir::Param<'_>) -> bool {
	matches!(param.pat.kind, hir::PatKind::Binding(_, id, _, None)
		if matches!(arg.kind, ExprKind::Path(hir::QPath::Resolved(_, p)) if p.res == hir::def::Res::Local(id)))
}

pub fn reader(tcx: TyCtxt<'_>, imp: DefId) -> Option<Definition> {
	let ty::Adt(wrapper, args) = tcx.type_of(imp).instantiate_identity().skip_norm_wip().kind() else {
		return None;
	};
	let [ty::Param(param)] = args.types().map(|ty| ty.kind()).collect::<Vec<_>>()[..] else {
		return None;
	};
	if !wrapper.is_struct()
		|| wrapper.non_enum_variant().fields.len() != 1
		|| !matches!(wrapper.non_enum_variant().fields.iter().next()?.ty(tcx, *args).skip_norm_wip().kind(), ty::Param(field) if field == param)
	{
		return None;
	}
	let deserialize = tcx
		.associated_items(imp)
		.in_definition_order()
		.find(|m| m.is_fn() && tcx.item_name(m.def_id).as_str() == "deserialize")?
		.def_id
		.expect_local();
	let body = tcx.hir_body_owned_by(deserialize);
	let [d] = body.params else { return None };
	let ExprKind::Block(
		hir::Block {
			stmts,
			expr: Some(tail),
			..
		},
		_,
	) = body.value.kind
	else {
		return None;
	};
	let ExprKind::MethodCall(_, receiver, [visitor], _) = tail.kind else {
		return None;
	};
	let types = tcx.typeck(deserialize);
	let call = types.type_dependent_def_id(tail.hir_id)?;
	if !forwarded(receiver, d)
		|| call.is_local()
		|| !matches!(
			path(tcx, call).as_str(),
			"serde_core::de::Deserializer::deserialize_map" | "serde::de::Deserializer::deserialize_map"
		) {
		return None;
	}
	// Only local type and impl declarations may precede the tail call.
	let [
		hir::Stmt {
			kind: hir::StmtKind::Item(decl),
			..
		},
		hir::Stmt {
			kind: hir::StmtKind::Item(implementation),
			..
		},
	] = stmts
	else {
		return None;
	};
	let visitor_id = types.expr_ty(visitor).ty_adt_def()?.did();
	let visitor_impl = implementation.owner_id.to_def_id();
	let ExprKind::Call(constructor, [marker]) = visitor.kind else {
		return None;
	};
	if decl.owner_id.to_def_id() != visitor_id
		|| !matches!(tcx.def_kind(visitor_impl), hir::def::DefKind::Impl { .. })
		|| !matches!(constructor.kind, ExprKind::Path(_))
		|| !matches!(types.expr_ty(constructor).kind(),ty::FnDef(id, _) if tcx.parent(*id) == visitor_id)
		|| !matches!(marker.kind, ExprKind::Path(_))
		|| !types.expr_ty(marker).ty_adt_def()?.is_phantom_data()
		|| tcx
			.type_of(visitor_impl)
			.instantiate_identity()
			.skip_norm_wip()
			.ty_adt_def()?
			.did()
			!= visitor_id
	{
		return None;
	}
	let visit = tcx
		.associated_items(visitor_impl)
		.in_definition_order()
		.find(|m| m.is_fn() && tcx.item_name(m.def_id).as_str() == "visit_map")?
		.def_id
		.expect_local();
	let body = tcx.hir_body_owned_by(visit);
	let [_, map] = body.params else { return None };
	let ExprKind::Block(
		hir::Block {
			stmts: [],
			expr: Some(tail),
			..
		},
		_,
	) = body.value.kind
	else {
		return None;
	};
	let ExprKind::MethodCall(method, result, [ctor], _) = tail.kind else {
		return None;
	};
	let ExprKind::Call(read, [wrapped]) = result.kind else {
		return None;
	};
	let ExprKind::Call(new, [arg]) = wrapped.kind else {
		return None;
	};
	let types = tcx.typeck(visit);
	let function = |expr: &hir::Expr<'_>| match types.expr_ty(expr).kind() {
		ty::FnDef(id, _) if matches!(expr.kind, ExprKind::Path(_)) => Some(*id),
		_ => None,
	};
	let read = function(read)?;
	let new = function(new)?;
	if method.ident.name.as_str() != "map"
		|| !forwarded(arg, map)
		|| tcx.parent(function(ctor)?) != wrapper.did()
		|| read.is_local()
		|| !matches!(
			path(tcx, read).as_str(),
			"serde_core::de::Deserialize::deserialize" | "serde::de::Deserialize::deserialize"
		)
		|| new.is_local()
		|| tcx.item_name(new).as_str() != "new"
		|| !matches!(
			path(tcx, types.expr_ty(wrapped).ty_adt_def()?.did()).as_str(),
			"serde_core::de::value::MapAccessDeserializer" | "serde::de::value::MapAccessDeserializer"
		) {
		return None;
	}
	// A fieldless object forwards every key to T, preserving T's own
	// ObjectOrArray layout for direct uses outside this wrapper.
	Some(Definition {
		parameters: vec![param.name.to_string()],
		docs: BTreeMap::new(),
		shape: only(Shape::Parameter(param.name.to_string())),
	})
}

pub fn only(value: Shape) -> Shape {
	Shape::Flatten(
		Record {
			layout: Layout::Object,
			fields: BTreeMap::new(),
			deny_unknown_fields: false,
		},
		vec![Field {
			value,
			required: true,
			aliases: BTreeSet::new(),
		}],
	)
}
