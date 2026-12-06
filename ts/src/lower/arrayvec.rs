//! The safe `ArrayString` operations on the runtime's string storage, with fixed byte capacity.

use rustc_hir::def::DefKind;
use rustc_hir::def_id::DefId;
use rustc_middle::ty::{self, TyCtxt};

use super::body::Body;
use super::library::{Call, Std};
use crate::ts::{Expr, Stmt};

/// Whether this is a dependency's `ArrayString` or a method implemented on it.
pub(crate) fn mapped(tcx: TyCtxt<'_>, did: DefId) -> bool {
	if did.is_local() || tcx.crate_name(did.krate).as_str() != "arrayvec" {
		return false;
	}
	if Std::of(tcx, did) == Some(Std::ArrayString) {
		return true;
	}
	tcx.impl_of_assoc(did).is_some_and(|imp| {
		if !matches!(tcx.type_of(imp).instantiate_identity().skip_norm_wip().kind(),
			ty::Adt(adt, _) if Std::of(tcx, adt.did()) == Some(Std::ArrayString))
		{
			return false;
		}
		// These forward to the mapped operations without touching the inline buffer.
		let name = tcx.item_name(did);
		match tcx.trait_impl_of_assoc(did) {
			None => name.as_str() != "push",
			Some(imp) => {
				let trait_id = tcx.impl_trait_ref(imp).skip_binder().def_id;
				!matches!(
					(tcx.item_name(trait_id).as_str(), name.as_str()),
					("Write", "write_char" | "write_str")
						| ("Display" | "Debug", "fmt")
						| ("PartialEq", "eq")
						| ("Hash", "hash")
				)
			}
		}
	})
}

/// Lower a supported method on `ArrayString`.
pub(crate) fn call<'tcx>(
	b: &mut Body<'_, '_, 'tcx>,
	call: &Call<'tcx>,
	owner: &str,
	name: &str,
	mut args: Vec<Expr>,
	out: &mut Vec<Stmt>,
) -> Option<Expr> {
	let tcx = b.t.tcx;
	let span = call.span;
	let sig = b.t.sig(call.def_id, call.args);
	let capacity = |b: &mut Body<'_, '_, 'tcx>, string: ty::Ty<'tcx>| {
		let ty::Adt(_, args) = string.kind() else {
			unreachable!("the return type is ArrayString");
		};
		match args.const_at(0).try_to_target_usize(tcx) {
			Some(n) => Expr::lit(n.to_string()),
			None => b.err(span, "the capacity of `ArrayString` must be known at translation"),
		}
	};
	let rs = |f, args| Some(Expr::rs(f, args));
	match (owner, name) {
		("ArrayString", "new" | "new_const") | ("Default", "default") => {
			rs("arrayStringNew", vec![capacity(b, sig.output())])
		}
		("ArrayString", "from" | "try_push" | "try_push_str") => {
			let ty::Adt(_, result) = sig.output().kind() else {
				return None;
			};
			let ty::Adt(error, error_args) = result.type_at(1).kind() else {
				return None;
			};
			let new = tcx.inherent_impls(error.did()).iter().find_map(|&imp| {
				tcx.associated_items(imp)
					.in_definition_order()
					.find(|item| tcx.def_kind(item.def_id) == DefKind::AssocFn && item.name().as_str() == "new")
					.map(|item| item.def_id)
			})?;
			let payload = b.spill(args.pop()?, "payload", out);
			let error = b.call_def(new, *error_args, vec![payload.clone()], span, out);
			let error = Expr::rs("Err", vec![error]);
			if name == "from" {
				let empty = Expr::rs("arrayStringNew", vec![capacity(b, result.type_at(0))]);
				let value = b.spill(empty, "text", out);
				let fits = Expr::rs("arrayStringTryPushStr", vec![value.clone(), payload]);
				return Some(Expr::Cond(
					Box::new(fits),
					Box::new(Expr::rs("Ok", vec![value])),
					Box::new(error),
				));
			}
			let f = if name == "try_push" {
				"arrayStringTryPush"
			} else {
				"arrayStringTryPushStr"
			};
			args.push(payload);
			Some(Expr::Cond(
				Box::new(Expr::rs(f, args)),
				Box::new(Expr::Rs("OK".into())),
				Box::new(error),
			))
		}
		("ArrayString", "push_str") => {
			args.push(b.panic_at.clone().unwrap_or_else(|| super::caller::location(tcx, span)));
			rs("arrayStringPushStr", args)
		}
		("ArrayString", "as_str") | ("Deref", "deref") => Some(args.pop()?.member("v")),
		("ArrayString", "as_bytes") => rs("stringAsBytes", vec![args.pop()?.member("v")]),
		("ArrayString", "len") => Some(args.pop()?.member("len")),
		("ArrayString", "capacity") => Some(args.pop()?.member("cap")),
		("ArrayString", "remaining_capacity") => rs("arrayStringRemaining", args),
		("ArrayString", "is_empty") => Some(args.pop()?.member("len").binary("===", Expr::lit("0"))),
		("ArrayString", "is_full") => Some(Expr::rs("arrayStringRemaining", args).binary("===", Expr::lit("0"))),
		("ArrayString", "pop") => rs("stringPop", args),
		("ArrayString", "clear") => rs("stringClear", args),
		("ArrayString", "truncate" | "remove") => {
			let Some(at) = super::caller::own_panic(tcx, call.def_id) else {
				return Some(b.err(span, format!("cannot locate the panic in `ArrayString::{name}`")));
			};
			args.push(at);
			if name == "truncate" {
				return rs("stringTruncate", args);
			}
			let Some(index_at) = super::caller::own_index(tcx, call.def_id) else {
				return Some(b.err(span, "cannot locate the indexing in `ArrayString::remove`"));
			};
			args.push(index_at);
			rs("stringRemove", args)
		}
		_ => None,
	}
}
