//! Checked native borrow shapes for differential callers.
use super::ir::{Access, Api, Arg, Collection, Family, Function, Mutability, Read, Receiver, Type};
use super::{Owner, Transcript};
#[derive(Clone, PartialEq, Eq, Debug)]
pub(super) enum BackKind {
	Object,
	Bytes,
	Str,
	Value(Type),
}

pub(super) struct TwinShape {
	pub(super) receiver_ref: Option<(Mutability, Type)>,
	pub(super) param_ref: Vec<Option<(Mutability, bool, Type)>>,
	pub(super) returns: Vec<Option<(BackKind, bool)>>,
}

pub(super) fn held_objects(api: &Api) -> Vec<bool> {
	let mut held = vec![false; api.objects.len()];
	let all = (api.records.iter().flat_map(|r| &r.methods))
		.chain(api.enums.iter().flat_map(|e| &e.methods))
		.chain(api.objects.iter().flat_map(|o| &o.methods))
		.chain(&api.functions);
	for f in all.filter(|f| f.lends_mut) {
		if let Type::Object(j) = f.ok {
			held[j] = true;
		}
	}
	held
}

fn auto_copy(api: &Api, ty: &Type) -> bool {
	match ty {
		Type::Record(i) => {
			let r = &api.records[*i];
			r.traits.copy && !r.traits.borrows
		}
		Type::Enum(i) => {
			let e = &api.enums[*i];
			e.traits.copy && !e.traits.borrows
		}
		Type::Object(i) => {
			let o = &api.objects[*i];
			o.copy && !o.traits.borrows
		}
		Type::Option(inner) => auto_copy(api, inner),
		Type::Result(ok, err) => auto_copy(api, ok) && auto_copy(api, err),
		Type::Tuple(parts) => parts.iter().all(|p| auto_copy(api, p)),
		Type::List(Collection::Array(_), inner) => auto_copy(api, inner),
		Type::Unit
		| Type::Bool
		| Type::Int(_)
		| Type::NonZero(_)
		| Type::U128
		| Type::I128
		| Type::NonZeroU128
		| Type::NonZeroI128
		| Type::F32
		| Type::F64
		| Type::Char
		| Type::Duration
		| Type::Array(_)
		| Type::SocketAddr(_)
		| Type::IpAddr(_)
		| Type::Range(_)
		| Type::Bound(_)
		| Type::Bounds(_) => true,
		_ => false,
	}
}

fn mutable_value(ty: &Type) -> bool {
	matches!(ty, Type::List(Collection::Array(_), _))
		|| !matches!(ty, Type::Vec | Type::String | Type::Bytes | Type::List(_, _))
}

fn refable(api: &Api, held: &[bool], i: usize) -> bool {
	let o = &api.objects[i];
	o.opaque.is_none() && !auto_copy(api, &Type::Object(i)) && !held[i]
}

fn each_type(ty: &Type, f: &mut impl FnMut(&Type)) {
	f(ty);
	match ty {
		Type::Option(a) | Type::Box(a) | Type::Arc(a) | Type::Ref(_, a) | Type::List(_, a) => each_type(a, f),
		Type::Result(a, b) => {
			each_type(a, f);
			each_type(b, f);
		}
		Type::Tuple(parts) => parts.iter().for_each(|p| each_type(p, f)),
		_ => {}
	}
}

fn referent(api: &Api, held: &[bool], ty: &Type, m: Mutability) -> Option<BackKind> {
	match ty {
		Type::Object(i) => return refable(api, held, *i).then_some(BackKind::Object),
		Type::Str => return Some(BackKind::Str),
		Type::Slice => return Some(BackKind::Bytes),
		_ if m == Mutability::Mut && !mutable_value(ty) => return None,
		_ => {}
	}
	let mut handles = Vec::new();
	api.handles(ty, &mut handles, &mut Vec::new());
	let mut value = handles.into_iter().all(|i| {
		let o = &api.objects[i];
		o.send && o.sync && o.opaque.is_none() && !o.traits.borrows && !held[i]
	});
	each_type(ty, &mut |part| {
		value &= !matches!(
			part,
			Type::Ref(..)
				| Type::Reader
				| Type::Waker
				| Type::Path
				| Type::Callback(..)
				| Type::Closure(_)
				| Type::Future
				| Type::ValueFuture(_)
				| Type::PayloadFuture(_)
				| Type::List(Collection::Iter | Collection::IterRef, _)
		);
	});
	value.then(|| BackKind::Value(ty.clone()))
}

/// Whether a value of `ty` is lent as `m` through a checked borrow.
pub(super) fn lends(api: &Api, held: &[bool], ty: &Type, m: Mutability) -> bool {
	matches!(referent(api, held, ty, m), Some(BackKind::Value(_)))
}

pub(super) fn fn_slots(f: &Function) -> Vec<(&Type, Vec<Arg>)> {
	let mut out = Vec::new();
	let mut idx = 0usize;
	let lenders_of = |n: usize| -> Vec<Arg> {
		if let Some(loan) = f.loans.get(n) {
			loan.lenders.clone()
		} else if n == 0 {
			f.lenders.clone()
		} else {
			Vec::new()
		}
	};
	match &f.ok {
		Type::Tuple(elems) => {
			for e in elems {
				out.push((e, lenders_of(idx)));
				idx += 1;
			}
		}
		ok => {
			out.push((ok, lenders_of(idx)));
			idx += 1;
		}
	}
	if let Some(err) = &f.err {
		out.push((err, lenders_of(idx)));
	}
	out
}

fn view_value(api: &Api, ty: &Type, seen: &mut Vec<(bool, usize)>) -> bool {
	match ty {
		Type::Record(i) => {
			let r = &api.records[*i];
			!r.traits.borrows
				&& (seen.contains(&(false, *i)) || {
					seen.push((false, *i));
					r.fields.iter().all(|f| view_value(api, &f.ty, seen))
				})
		}
		Type::Enum(i) => {
			let e = &api.enums[*i];
			!e.traits.borrows
				&& (seen.contains(&(true, *i)) || {
					seen.push((true, *i));
					e.variants
						.iter()
						.flat_map(|v| &v.fields)
						.all(|f| view_value(api, &f.ty, seen))
				})
		}
		Type::List(
			Collection::Vec
			| Collection::Slice
			| Collection::Box
			| Collection::Array(_)
			| Collection::VecDeque
			| Collection::SmallVec(_),
			t,
		)
		| Type::Box(t)
		| Type::Option(t) => view_value(api, t, seen),
		Type::Result(ok, err) => view_value(api, ok, seen) && view_value(api, err, seen),
		Type::Tuple(parts) => parts.iter().all(|t| view_value(api, t, seen)),
		Type::String | Type::Vec | Type::Bytes | Type::PathBuf | Type::Range(_) => true,
		Type::Object(_) => false,
		_ => auto_copy(api, ty),
	}
}

fn call_view(api: &Api, f: &Function, n: usize) -> bool {
	let param = &f.params[n];
	let Type::Ref(Mutability::Not, inner) = &param.ty else {
		return false;
	};
	let slots = fn_slots(f);
	if f.future
		|| param.interned
		|| (f.access == Access::Call
			&& (matches!(f.ok, Type::Tuple(_)) || f.err.is_some())
			&& f.loans.len() != slots.len())
		|| slots.iter().any(|(_, lenders)| lenders.contains(&Arg::Param(n)))
	{
		return false;
	}
	match &**inner {
		Type::Str | Type::Slice => true,
		Type::Record(_) | Type::List(Collection::Slice, _) => {
			!auto_copy(api, inner) && view_value(api, inner, &mut Vec::new())
		}
		_ => false,
	}
}

pub(super) fn twin_shape(api: &Api, held: &[bool], f: &Function, owner: Option<Owner>) -> Option<TwinShape> {
	if f.lends_mut {
		return None;
	}
	let owner_ty = owner.and_then(|o| match o {
		Owner::Record(i) => Some(Type::Record(i)),
		Owner::Enum(i) => Some(Type::Enum(i)),
		Owner::Object(i) => Some(Type::Object(i)),
		Owner::Free => None,
	});
	let recv_m = match f.receiver {
		Some(Receiver::Mut) => Some(Mutability::Mut),
		Some(Receiver::Ref) => Some(Mutability::Not),
		_ => None,
	};
	let mut receiver = match (recv_m, &owner_ty) {
		(Some(m), Some(ty)) => referent(api, held, ty, m).map(|k| (m, k, ty.clone())),
		_ => None,
	};
	let mut params: Vec<Option<(Mutability, BackKind, Type)>> = f
		.params
		.iter()
		.map(|p| match &p.ty {
			Type::Ref(m, inner) if !p.interned => referent(api, held, inner, *m).map(|k| (*m, k, (**inner).clone())),
			_ => None,
		})
		.collect();
	let unaligned = matches!(
		f.access,
		Access::Field {
			read: Read::Copy | Read::Take,
			through: false,
			..
		}
	);
	let slots = fn_slots(f);
	let returns: Vec<Option<(BackKind, bool)>> = slots
		.iter()
		.enumerate()
		.map(|(n, (ty, lenders))| {
			let lent = !f.future
				&& !f.loans.get(n).is_some_and(|loan| loan.converted)
				&& !unaligned
				&& !lenders.is_empty()
				&& lenders.iter().all(|arg| match arg {
					Arg::Receiver => receiver.is_some(),
					Arg::Param(n) => params[*n].is_some(),
					Arg::Unpassed => false,
					Arg::Static => true,
				});
			let (borrow, optional) = match ty {
				Type::Option(inner) => (&**inner, true),
				ok => (*ok, false),
			};
			match borrow {
				Type::Ref(m, inner) if lent && (*m == Mutability::Mut || !auto_copy(api, inner)) => {
					let kind = match (*m, &**inner) {
						(Mutability::Not, Type::Bytes) => Some(BackKind::Bytes),
						_ => referent(api, held, inner, *m),
					};
					kind.map(|k| (k, optional))
				}
				_ => None,
			}
		})
		.collect();
	let copies = |k: &Option<(Mutability, BackKind, Type)>, arg: Arg| {
		matches!(k, Some((_, BackKind::Value(ty), _)) if auto_copy(api, ty))
			&& !slots
				.iter()
				.zip(&returns)
				.any(|((_, lenders), back)| back.is_some() && lenders.contains(&arg))
	};
	if f.receiver == Some(Receiver::Ref) && copies(&receiver, Arg::Receiver) {
		receiver = None;
	}
	for (n, p) in params.iter_mut().enumerate() {
		if matches!(f.params[n].ty, Type::Ref(Mutability::Not, _)) && copies(p, Arg::Param(n)) {
			*p = None;
		}
	}
	let any_ret = returns.iter().any(Option::is_some);
	if (receiver.is_none() && params.iter().all(Option::is_none) && !any_ret) || (f.lends && returns[0].is_none()) {
		return None;
	}
	let param_ref = params
		.into_iter()
		.enumerate()
		.map(|(n, p)| p.map(|(m, _, ty)| (m, call_view(api, f, n), ty)))
		.collect();
	Some(TwinShape {
		receiver_ref: receiver.map(|(m, _, ty)| (m, ty)),
		param_ref,
		returns,
	})
}

/// The C stem of a value conversion, with the binding spelling for named types.
pub(super) fn value_stem(t: &Transcript, ty: &Type, language: &str) -> String {
	match ty {
		Type::Unit => "unit".to_string(),
		Type::Bool => "bool".to_string(),
		Type::Int(i) => i.rust().to_string(),
		Type::NonZero(i) => format!("non_zero_{}", i.rust()),
		Type::U128 => "u128".to_string(),
		Type::I128 => "i128".to_string(),
		Type::NonZeroU128 => "non_zero_u128".to_string(),
		Type::NonZeroI128 => "non_zero_i128".to_string(),
		Type::F32 => "f32".to_string(),
		Type::F64 => "f64".to_string(),
		Type::Char => "char".to_string(),
		Type::Str => "str".to_string(),
		Type::String => "string".to_string(),
		Type::Slice => "slice_u8".to_string(),
		Type::Vec => "vec_u8".to_string(),
		Type::Bytes => "bytes".to_string(),
		Type::Duration => "duration".to_string(),
		Type::Array(n) => format!("array_u8_{n}"),
		Type::PathBuf => "path_buf".to_string(),
		Type::SocketAddr(Family::Any) => "socket_addr".to_string(),
		Type::SocketAddr(Family::V4) => "socket_addr_v4".to_string(),
		Type::SocketAddr(Family::V6) => "socket_addr_v6".to_string(),
		Type::IpAddr(Family::Any) => "ip_addr".to_string(),
		Type::IpAddr(Family::V4) => "ipv4_addr".to_string(),
		Type::IpAddr(Family::V6) => "ipv6_addr".to_string(),
		Type::Option(inner) => format!("option_{}", value_stem(t, inner, language)),
		Type::Result(ok, err) => format!(
			"result_{}_{}",
			value_stem(t, ok, language),
			value_stem(t, err, language)
		),
		Type::Tuple(parts) => format!(
			"tuple_{}",
			parts
				.iter()
				.map(|p| value_stem(t, p, language))
				.collect::<Vec<_>>()
				.join("_")
		),
		Type::List(c, inner) => {
			let kind = match c {
				Collection::Vec => "vec".to_string(),
				Collection::Slice => "slice".to_string(),
				Collection::Box => "box_slice".to_string(),
				Collection::Array(n) => format!("array_{n}"),
				Collection::BTreeSet => "btree_set".to_string(),
				Collection::BTreeMap => "btree_map".to_string(),
				Collection::HashSet => "hash_set".to_string(),
				Collection::HashMap => "hash_map".to_string(),
				Collection::VecDeque => "vec_deque".to_string(),
				Collection::BinaryHeap => "binary_heap".to_string(),
				Collection::SmallVec(n) => format!("small_vec_{n}"),
				Collection::JsonMap => "json_map".to_string(),
				Collection::Iter | Collection::IterRef => "iter".to_string(),
			};
			format!("{kind}_{}", value_stem(t, inner, language))
		}
		Type::Record(_) | Type::Enum(_) | Type::Object(_) => t.type_name(language, ty).to_string(),
		Type::Box(inner) | Type::Arc(inner) | Type::Ref(_, inner) => value_stem(t, inner, language),
		other => panic!("value_stem of {other:?}"),
	}
}
