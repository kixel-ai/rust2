//! The transcript as TypeScript: a module whose `script()` runs it through the web binding,
//! calling `tests/api.ts`'s own exports, which it imports as `hook`.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write;

use super::ir::{Access, Api, Arg, Collection, Family, Function, Int, Mutability, Read, Receiver, Type};
use super::{
	Arm, BoundKind, Expr, FnId, Kind, Num, Op, Owner, Pat, Piece, Spec, Step, Transcript, bound, each_expr, unref, walk,
};

const LANGUAGE: &str = "TypeScript";

/// Helpers the script calls, each for a value TypeScript shapes apart from Rust. Each is
/// exported, so one a script leaves unused is no unused local.
const PRELUDE: &str = r#"
const _decoder = new TextDecoder();

/** Bytes as UTF-8 text, what is not replaced. */
export function _text(data: Uint8Array | std.Bytes | std.ReadonlyBytes): string {
	return _decoder.decode(data.slice());
}

/** Text's length in UTF-8 bytes, as Rust's `len`. */
export function _utf8Len(text: std.Str | std.StrRef): number {
	return text.utf8().length;
}

/** Text as Rust's `Debug` prints it. */
export function _quoted(s: std.Str | std.StrRef): string {
	let out = '"';
	for (const c of String(s)) {
		switch (c) {
			case '"':
			case "\\":
				out += "\\" + c;
				break;
			case "\n":
				out += "\\n";
				break;
			case "\t":
				out += "\\t";
				break;
			case "\r":
				out += "\\r";
				break;
			default:
				out += c;
		}
	}
	return out + '"';
}

export function _list<T>(items: Iterable<T>, show: (item: T) => string): string {
	return `[${Array.from(items, show).join(", ")}]`;
}

export function _option<T>(value: T | undefined, show: (value: T) => string): string {
	return value === undefined ? "None" : `Some(${show(value)})`;
}

/** An option whose `None` is `std.None`, shown as Debug does. */
export function _optionN<T>(value: T | std.None, show: (value: T) => string): string {
	return value === std.None ? "None" : `Some(${show(value as T)})`;
}

/** `show` of `value`, which it reads more than once, evaluated once. */
export function _with<T>(value: T, show: (value: T) => string): string {
	return show(value);
}

export function _bound<T>(
	b: { readonly tag: "Included"; readonly _0: T } | { readonly tag: "Excluded"; readonly _0: T } | { readonly tag: "Unbounded" },
	show: (value: T) => string,
): string {
	return b.tag === "Unbounded" ? "Unbounded" : `${b.tag}(${show(b._0)})`;
}

/** A `u64` in decimal: its form, or a block's `bigint`. */
export function _u64(v: std.u64 | bigint): string {
	return typeof v === "bigint" ? `${v}` : `${std.u64ToBig(v)}`;
}

export function _i64(v: std.i64 | bigint): string {
	return typeof v === "bigint" ? `${v}` : `${std.i64ToBig(v)}`;
}

export function _u128(v: std.u128): string {
	return `${std.u128ToBig(v)}`;
}

export function _i128(v: std.i128): string {
	return `${std.i128ToBig(v)}`;
}

/** An option inside another as the binding holds it, a `std.Option`, of `value`, whose `None`
 * is `none`. */
export function _wrap<T>(value: T, none: unknown): std.Option<T> {
	return value === none ? std.None : { value };
}

/** An integer in hex, zero-padded to `width` digits. */
export function _hex(v: bigint, width: number): string {
	return v.toString(16).padStart(width, "0");
}

/** The value of a result that must be `Ok`. */
export function _ok<T, E>(r: std.Result<T, E>): T {
	if (!r.ok) throw new Error(`an unexpected Err: ${String(r.error)}`);
	return r.value;
}

/** The error of a result that must be `Err`. */
export function _err<T, E>(r: std.Result<T, E>): E {
	if (r.ok) throw new Error("an unexpected Ok");
	return r.error;
}

/** The value of an option that must be `Some`. */
export function _some<T>(value: T | undefined): T {
	if (value === undefined) throw new Error("an unwrap of None");
	return value;
}

/** The value of an option whose `None` is `std.None`, which must be `Some`. */
export function _someN<T>(value: T | std.None): T {
	if (value === std.None) throw new Error("an unwrap of None");
	return value as T;
}

export function _mapOr<T, U>(value: T | undefined, none: U, some: (value: T) => U): U {
	return value === undefined ? none : some(value);
}

export function _mapOrN<T, U>(value: T | std.None, none: U, some: (value: T) => U): U {
	return value === std.None ? none : some(value as T);
}

/** Its elements as a tuple, not an array. */
export function _tuple<T extends unknown[]>(...items: T): T {
	return items;
}

/** The floats of `bits`, each never a JavaScript number, whose NaN an engine may make its
 * own: Deno's V8 does, storing one in an array literal. */
export function _f64s(bits: bigint[]): Float64Array {
	return new Float64Array(new BigUint64Array(bits).buffer);
}

export function _f32s(bits: number[]): Float32Array {
	return new Float32Array(new Uint32Array(bits).buffer);
}

export function _f64(bits: bigint): number {
	return _f64s([bits])[0]!;
}

/** The bits of `value`, a float the script holds, which a block of them is built from. */
export function _f64Bits(value: number): bigint {
	return new BigUint64Array(new Float64Array([value]).buffer)[0]!;
}

export function _f32Bits(value: number): number {
	return new Uint32Array(new Float32Array([value]).buffer)[0]!;
}

/** The objects a statement made and lent, which Rust drops as the statement ends. */
const _temps: Disposable[] = [];

/** `value`, a temporary, disposed once its statement ends. */
export function _tmp<T extends Disposable>(value: T): T {
	_temps.push(value);
	return value;
}

/** How many temporaries are held: a match's arms free only those made after its scrutinee's. */
export function _held(): number {
	return _temps.length;
}

/** Dispose the statement's temporaries past the first `kept`, the last made first, as Rust
 * drops them. */
export function _free(kept = 0): void {
	while (_temps.length > kept) _temps.pop()![Symbol.dispose]();
}

/** Owned Rust value nodes backing mutated locals, disposed when the script ends. */
const _owned: Disposable[] = [];

/** Register an owned mutable value ref to be disposed when the script finishes. */
export function _own<T extends Disposable>(value: T): T {
	_owned.push(value);
	return value;
}

/** Dispose all owned mutable value refs in reverse creation order. */
export function _dropOwned(): void {
	while (_owned.length > 0) _owned.pop()![Symbol.dispose]();
}
"#;

#[derive(Clone, PartialEq, Eq, Debug)]
enum BackKind {
	Object,
	Bytes,
	Str,
	Value(Type),
}

struct TwinShape {
	receiver_ref: Option<(Mutability, Type)>,
	param_ref: Vec<Option<(Mutability, bool, Type)>>,
	returns: Vec<Option<(BackKind, bool)>>,
}

fn held_objects(api: &Api) -> Vec<bool> {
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

fn fn_slots(f: &Function) -> Vec<(&Type, Vec<Arg>)> {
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

fn twin_shape(api: &Api, held: &[bool], f: &Function, owner: Option<Owner>) -> Option<TwinShape> {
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

/// The C stem for a non-Record/Enum value type in `index.ts` (mirroring `abi::exact`).
fn value_stem(t: &Transcript, ty: &Type) -> String {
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
		Type::Option(inner) => format!("option_{}", value_stem(t, inner)),
		Type::Result(ok, err) => format!("result_{}_{}", value_stem(t, ok), value_stem(t, err)),
		Type::Tuple(parts) => format!(
			"tuple_{}",
			parts.iter().map(|p| value_stem(t, p)).collect::<Vec<_>>().join("_")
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
			format!("{kind}_{}", value_stem(t, inner))
		}
		Type::Record(_) | Type::Enum(_) | Type::Object(_) => t.type_name(LANGUAGE, ty).to_string(),
		Type::Box(inner) | Type::Arc(inner) | Type::Ref(_, inner) => value_stem(t, inner),
		other => panic!("value_stem of {other:?}"),
	}
}

/// The TypeScript module of `t`'s script.
pub(crate) fn emit(t: &Transcript, binding: Binding) -> String {
	let held = held_objects(&t.api);
	let mut e = Emitter {
		t,
		held,
		p64: binding != Binding::Web,
		depth: 2,
		mutated: Vec::new(),
		mutated_refs: Vec::new(),
		fresh: 0,
		closures: 0,
		modules: BTreeSet::new(),
		vars: BTreeMap::new(),
		temps: false,
		marks: Vec::new(),
		places: Vec::new(),
		ref_places: Vec::new(),
	};
	mutated(&t.steps, t, &e.held, &mut e.mutated, &mut e.mutated_refs);
	let body = e.steps(&t.steps);
	let dir = match binding {
		Binding::Web => "web",
		Binding::Node => "node",
	};
	let mut out = format!(
		"// Generated from fixtures/api/examples/transcript.rs by tests/fixtures/transcript.\n\n\
		import * as api from \"./{dir}/index.ts\";\n\
		import * as rt from \"./{dir}/rt.ts\";\n\
		import * as std from \"@rust2/std\";\n\
		import * as hook from \"./api.ts\";\n",
	);
	for module in &e.modules {
		let _ = writeln!(out, "import * as {module} from \"./{dir}/{module}.ts\";");
	}
	out.push_str(PRELUDE);
	out.push_str("\nexport async function script(): Promise<void> {\n\ttry {\n");
	out.push_str(&body);
	out.push_str("\t} finally {\n\t\t_dropOwned();\n\t}\n}\n");
	out
}

/// Partition mutated value locals into `places` (mutable containers still using `std.Place<T>`)
/// and `refs` (non-container values mutated in place through `std.OwnedRefMut<T>`).
fn mutated(steps: &[Step], t: &Transcript, held: &[bool], places: &mut Vec<String>, refs: &mut Vec<String>) {
	let mut visit = |expr: &Expr| {
		walk(expr, &mut |e| {
			if let Kind::Call(id, receiver, args) = &e.kind {
				let f = t.function(*id);
				let twin = twin_shape(
					&t.api,
					held,
					f,
					match id.owner {
						Owner::Free => None,
						o => Some(o),
					},
				);
				if let (
					Some(r),
					Some(TwinShape {
						receiver_ref: Some((Mutability::Mut, _)),
						..
					}),
				) = (receiver, &twin)
					&& let Kind::Var(name) = &r.kind
					&& matches!(id.owner, Owner::Record(_) | Owner::Enum(_))
					&& !refs.contains(name)
				{
					refs.push(name.clone());
				}
				for (k, (arg, param)) in args.iter().zip(&f.params).enumerate() {
					if let (Kind::Var(name), Type::Ref(Mutability::Mut, inner)) = (&arg.kind, &param.ty)
						&& !matches!(**inner, Type::Object(_) | Type::Reader)
					{
						let is_ref = twin
							.as_ref()
							.and_then(|tw| tw.param_ref.get(k))
							.is_some_and(Option::is_some);
						if is_ref {
							if !refs.contains(name) {
								refs.push(name.clone());
							}
						} else if !places.contains(name) {
							places.push(name.clone());
						}
					}
				}
			}
		})
	};
	for step in steps {
		each_expr(step, &mut visit);
	}
}

/// Which TypeScript binding a transcript calls.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Binding {
	/// The web's, for wasm32, whose pointer-sized integers are numbers.
	Web,
	/// Node's, for 64-bit targets, whose pointer-sized integers are `std.u64` and `std.i64`.
	Node,
}

struct Emitter<'t> {
	t: &'t Transcript,
	held: Vec<bool>,
	/// Whether `usize` and `isize` are 64 bits, and so wide.
	p64: bool,
	depth: usize,
	/// The locals each a `std.Place` (mutable containers without `_ref` twins).
	mutated: Vec<String>,
	/// The locals each an `OwnedRefMut` (non-container values mutated in place via `_ref` twins).
	mutated_refs: Vec<String>,
	fresh: usize,
	/// How many closures the expression being written is inside, where nothing awaits.
	closures: usize,
	/// The binding's type modules the script names, each imported.
	modules: BTreeSet<String>,
	/// Each local's type.
	vars: BTreeMap<String, Type>,
	/// Whether the statement being written made a temporary to dispose as it ends.
	temps: bool,
	/// For each match being written whose scrutinee made temporaries, the local holding how
	/// many were held after it, which its arms' statements leave to the match's end.
	marks: Vec<(String, bool)>,
	/// The names a pattern being written binds as places: each element's fresh name, the
	/// local's, and its type.
	places: Vec<(String, String, Type)>,
	/// The names a pattern being written binds as `OwnedRefMut`s.
	ref_places: Vec<(String, String, Type)>,
}

/// JavaScript's reserved words, and what the script itself names, which no local may be.
const RESERVED: &str = "\
	break case catch class const continue debugger default delete do else enum export extends false \
	finally for function if import in instanceof new null return super switch this throw true try \
	typeof var void while with yield let static implements interface package private protected \
	public await arguments eval undefined NaN Infinity api rt std hook console Array String Number \
	BigInt Symbol Math Error Uint8Array Uint16Array Uint32Array Int8Array Int16Array Int32Array \
	BigUint64Array BigInt64Array Float32Array Float64Array TextDecoder";

/// A local's name in TypeScript.
fn ident(name: &str) -> String {
	match RESERVED.split_whitespace().any(|r| r == name) {
		true => format!("{name}_"),
		false => name.to_string(),
	}
}

/// A function `transcript.rs` defines in camel case, as its hand-written `hook` names it:
/// `into_label` is `intoLabel`.
fn camel(name: &str) -> String {
	if name.starts_with(|c: char| c.is_ascii_digit()) {
		return format!("_{name}");
	}
	let mut out = String::new();
	for (i, part) in name.split('_').filter(|p| !p.is_empty()).enumerate() {
		let mut chars = part.chars();
		let first = chars.next().unwrap();
		match i {
			0 => out.extend(first.to_lowercase()),
			_ => out.extend(first.to_uppercase()),
		}
		out.push_str(chars.as_str());
	}
	out
}

/// A list of `ty` held as a typed array: its item, if so.
fn block(ty: &Type) -> Option<&Type> {
	match ty {
		Type::List(
			Collection::Vec
			| Collection::Slice
			| Collection::Box
			| Collection::Array(_)
			| Collection::VecDeque
			| Collection::BinaryHeap
			| Collection::SmallVec(_),
			inner,
		) => match &**inner {
			Type::Int(Int::Usize | Int::Isize) => None,
			Type::Int(_) | Type::F32 | Type::F64 => Some(inner),
			_ => None,
		},
		_ => None,
	}
}

/// Whether `ty` is an integer the binding holds as `std.u64`, `std.i64`, `std.u128`, or
/// `std.i128`, each with its `bigint` conversion.
fn wide(ty: &Type, p64: bool) -> Option<&'static str> {
	match ty {
		// Node's targets are 64-bit, whose pointer-sized integers are wide.
		Type::Int(Int::Usize) if p64 => Some("u64"),
		Type::Int(Int::Isize) if p64 => Some("i64"),
		Type::Int(Int::U64) => Some("u64"),
		Type::Int(Int::I64) => Some("i64"),
		Type::U128 => Some("u128"),
		Type::I128 => Some("i128"),
		_ => None,
	}
}

/// The class a hash collection `ty` crosses as, `Map` or `Set`, where `SameValueZero` is
/// Rust's `Eq` for its key: a `bool` or a number, not a `wide` integer.
fn native(ty: &Type, p64: bool) -> Option<&'static str> {
	let (class, key) = match ty {
		Type::List(Collection::HashMap, pair) => match &**pair {
			Type::Tuple(pair) => ("Map", &pair[0]),
			_ => return None,
		},
		Type::List(Collection::HashSet, key) => ("Set", &**key),
		_ => return None,
	};
	match key {
		key if wide(key, p64).is_some() => None,
		Type::Bool | Type::Int(_) => Some(class),
		_ => None,
	}
}

/// Whether `expr` is a literal, whose type TypeScript would infer wider than the binding's.
fn literal(expr: &Expr) -> bool {
	!matches!(
		expr.kind,
		Kind::Var(_)
			| Kind::Const(_)
			| Kind::Call(..)
			| Kind::Field(..)
			| Kind::Element(..)
			| Kind::Clone(_)
			| Kind::Unwrap(_)
			| Kind::UnwrapErr(_)
			| Kind::Local(..)
			| Kind::Binary(..)
			| Kind::IsSome(_)
			| Kind::IsNone(_)
			| Kind::IsErr(_)
			| Kind::Format(_)
			| Kind::Join { .. }
			| Kind::MapOr { .. }
			| Kind::Utf8(_)
			| Kind::Len(_)
			| Kind::Default
	)
}

impl Emitter<'_> {
	fn indent(&self) -> String {
		"\t".repeat(self.depth)
	}

	fn fresh(&mut self, what: &str) -> String {
		self.fresh += 1;
		format!("${what}{}", self.fresh)
	}

	fn line(&self, out: &mut String, line: &str) {
		let _ = writeln!(out, "{}{line}", self.indent());
	}

	/// The binding's module of the type `ty`, imported.
	fn module(&mut self, ty: &Type) -> String {
		let name = self.t.type_name(LANGUAGE, unref(ty).base()).to_string();
		self.modules.insert(name.clone());
		name
	}

	fn steps(&mut self, steps: &[Step]) -> String {
		let mut out = String::new();
		for step in steps {
			self.step(step, &mut out);
			// A closure's statements leave theirs to the statement that called it, whose own
			// the closure may still lend.
			if self.temps && self.closures == 0 {
				let free = match self.marks.last_mut() {
					Some((mark, used)) => {
						*used = true;
						format!("_free({mark});")
					}
					None => "_free();".to_string(),
				};
				self.line(&mut out, &free);
				self.temps = false;
			}
		}
		out
	}

	/// Whether `e` evaluates to a non-owning borrowed `Ref<Object>` (so not `Disposable`).
	fn is_borrowed_object(&self, e: &Expr) -> bool {
		match &e.kind {
			Kind::Call(id, _, _) => {
				let f = self.t.function(*id);
				let owner = match id.owner {
					Owner::Free => None,
					o => Some(o),
				};
				twin_shape(&self.t.api, &self.held, f, owner)
					.and_then(|tw| tw.returns.first().cloned().flatten())
					.is_some_and(|(k, _)| k == BackKind::Object)
			}
			Kind::Unwrap(inner) => self.is_borrowed_object(inner),
			_ => false,
		}
	}

	fn holds_handles(&self, ty: &Type) -> bool {
		let mut handles = Vec::new();
		self.t.api.handles(ty, &mut handles, &mut Vec::new());
		!handles.is_empty()
	}

	fn as_ref_call(&mut self, ty: &Type, v: &str) -> String {
		match ty {
			Type::Str => format!("api.strAsRef({v})"),
			Type::Slice => format!("api.bufAsRef({v})"),
			Type::Record(_) | Type::Enum(_) => {
				let module = self.module(ty);
				let m = if self.holds_handles(ty) { "intoRef" } else { "asRef" };
				format!("{module}.{m}({v})")
			}
			_ => {
				let stem = value_stem(self.t, ty);
				let suffix = if self.holds_handles(ty) { "into_ref" } else { "as_ref" };
				format!("api.{}({v})", camel(&format!("{stem}_{suffix}")))
			}
		}
	}

	fn as_mut_call(&mut self, ty: &Type, v: &str) -> String {
		match ty {
			Type::Record(_) | Type::Enum(_) => {
				let module = self.module(ty);
				let m = if self.holds_handles(ty) { "intoMut" } else { "asMut" };
				format!("{module}.{m}({v})")
			}
			_ => {
				let stem = value_stem(self.t, ty);
				let suffix = if self.holds_handles(ty) { "into_mut" } else { "as_mut" };
				format!("api.{}({v})", camel(&format!("{stem}_{suffix}")))
			}
		}
	}

	fn clone_ref_call(&mut self, ty: &Type, v: &str) -> String {
		match ty {
			Type::Record(_) | Type::Enum(_) => {
				let module = self.module(ty);
				format!("{module}.cloneRef({v})")
			}
			_ => {
				let stem = value_stem(self.t, ty);
				format!("api.{}({v})", camel(&format!("{stem}_clone_ref")))
			}
		}
	}

	/// `v`, the TypeScript of `e`, which a call lends: a temporary object disposed as the
	/// statement ends, as Rust drops it.
	fn lent(&mut self, e: &Expr, v: String) -> String {
		if self.is_borrowed_object(e) {
			return v;
		}
		let fresh = matches!(
			e.kind,
			Kind::Call(..) | Kind::Default | Kind::Clone(_) | Kind::Unwrap(_) | Kind::Local(..)
		);
		match (fresh, unref(&e.ty).base()) {
			(true, Type::Object(_)) => {
				self.temps = true;
				format!("_tmp({v})")
			}
			_ => v,
		}
	}

	fn step(&mut self, step: &Step, out: &mut String) {
		match step {
			Step::Let(pat, value) => {
				// A value's `&mut self` returns it as the call left it, before what Rust returns.
				if let Some((place, call)) = self.mut_receiver(value) {
					let ret = unref(&value.ty).clone();
					match (&ret, pat) {
						(Type::Unit, Pat::Ignore(_)) => self.line(out, &format!("{place} = {call};")),
						(Type::Unit, _) => panic!("a let of a value's &mut self method returning ()"),
						_ => {
							let t = self.fresh("t");
							self.line(out, &format!("const {t} = {call};"));
							self.line(out, &format!("{place} = {t}[0];"));
							let rest = match &ret {
								Type::Tuple(elements) if elements.len() > 1 => {
									let parts: Vec<String> =
										(1..=elements.len()).map(|i| format!("{t}[{i}]")).collect();
									format!("_tuple({})", parts.join(", "))
								}
								_ => format!("{t}[1]"),
							};
							self.bind(pat, &rest, &ret, false, out);
						}
					}
					return;
				}
				let v = self.expr(value);
				match pat {
					Pat::Name(name, ty) if self.mutated.contains(name) => {
						self.vars.insert(name.clone(), ty.clone());
						let ty = self.ts(ty);
						self.line(out, &format!("let {}: std.Place<{ty}> = {{ v: {v} }};", ident(name)));
					}
					Pat::Name(name, ty) if self.mutated_refs.contains(name) => {
						self.vars.insert(name.clone(), ty.clone());
						let as_mut = self.as_mut_call(unref(ty).base(), &v);
						self.line(out, &format!("const {} = _own({as_mut});", ident(name)));
					}
					pat => {
						let annotate = literal(value);
						self.bind(pat, &v, &value.ty, annotate, out);
					}
				}
			}
			Step::Print(pieces) => {
				let v = self.pieces(pieces);
				self.line(out, &format!("console.log({v});"));
			}
			Step::Do(value) => {
				if let Some((place, call)) = self.mut_receiver(value) {
					return match unref(&value.ty) {
						Type::Unit => self.line(out, &format!("{place} = {call};")),
						_ => self.line(out, &format!("{place} = {call}[0];")),
					};
				}
				let v = self.expr(value);
				// What a language's own function does for its effect may be async, as a
				// language's futures are.
				let v = match (&value.kind, &value.ty, self.closures) {
					(Kind::Local(..), Type::Unit, 0) => format!("await {v}"),
					_ => v,
				};
				self.line(out, &format!("{v};"));
			}
			Step::Drop(name) => match self.vars.get(name).map(|ty| unref(ty).base()) {
				Some(Type::Object(_)) => self.line(out, &format!("{}[Symbol.dispose]();", ident(name))),
				ty => panic!("a drop of {name}, a {ty:?}"),
			},
			Step::Match { value, ok, err } => self.matched(value, ok, err, out),
		}
	}

	/// A call of a method taking a value's `&mut self` on a local: the local's place, and the
	/// call, which TypeScript returns the value from as the call left it.
	fn mut_receiver(&mut self, value: &Expr) -> Option<(String, String)> {
		let Kind::Call(id, Some(receiver), args) = &value.kind else {
			return None;
		};
		let f = self.t.function(*id);
		if f.receiver != Some(Receiver::Mut) || !matches!(id.owner, Owner::Record(_) | Owner::Enum(_)) {
			return None;
		}
		if twin_shape(&self.t.api, &self.held, f, Some(id.owner)).is_some_and(|tw| tw.receiver_ref.is_some()) {
			return None;
		}
		let Kind::Var(name) = &receiver.kind else {
			panic!("a value's &mut self method on anything but a local")
		};
		let place = match self.mutated.contains(name) {
			true => format!("{}.v", ident(name)),
			false => ident(name),
		};
		let call = self.call(*id, Some(receiver), args);
		Some((place, call))
	}

	/// `let pat = v`, of a value of `ty`, annotated with its type if `annotate`.
	fn bind(&mut self, pat: &Pat, v: &str, ty: &Type, annotate: bool, out: &mut String) {
		let mut names = Vec::new();
		bound(pat, &mut names);
		self.vars.extend(names);
		match pat {
			Pat::Ignore(_) => self.line(out, &format!("{v};")),
			Pat::Name(name, ty) if annotate => {
				let ty = self.ts(ty);
				self.line(out, &format!("let {}: {ty} = {v};", ident(name)));
			}
			pat => {
				let target = self.pat(pat, ty);
				self.line(out, &format!("let {target} = {v};"));
				for (element, name, ty) in std::mem::take(&mut self.places) {
					let ty = self.ts(&ty);
					self.line(
						out,
						&format!("let {}: std.Place<{ty}> = {{ v: {element} }};", ident(&name)),
					);
				}
				for (element, name, ty) in std::mem::take(&mut self.ref_places) {
					let as_mut = self.as_mut_call(unref(&ty).base(), &element);
					self.line(out, &format!("const {} = _own({as_mut});", ident(&name)));
				}
			}
		}
	}

	/// A pattern binding a closure's parameter: an ignored one kept in the list as an
	/// unused name, and a place left in [`Emitter::places`] for [`Emitter::arrow`].
	fn param(&mut self, pat: &Pat, ty: &Type) -> String {
		match pat {
			Pat::Ignore(_) => {
				self.fresh += 1;
				format!("_{}", self.fresh)
			}
			pat => self.pat(pat, ty),
		}
	}

	/// The statements binding each place a closure's parameters left, as its body begins.
	fn places(&mut self) -> Vec<String> {
		let mut out: Vec<String> = std::mem::take(&mut self.places)
			.into_iter()
			.map(|(element, name, ty)| {
				let ty = self.ts(&ty);
				format!("let {}: std.Place<{ty}> = {{ v: {element} }};", ident(&name))
			})
			.collect();
		for (element, name, ty) in std::mem::take(&mut self.ref_places) {
			let as_mut = self.as_mut_call(unref(&ty).base(), &element);
			out.push(format!("const {} = _own({as_mut});", ident(&name)));
		}
		out
	}

	/// An arrow function of `params` returning `body`, binding the places they left first.
	fn arrow(&mut self, params: &str, places: Vec<String>, body: String) -> String {
		match (places.is_empty(), body.starts_with('{')) {
			(true, true) => format!("({params}) => ({body})"),
			(true, false) => format!("({params}) => {body}"),
			(false, _) => format!("({params}) => {{ {} return {body}; }}", places.join(" ")),
		}
	}

	/// A pattern binding a value of `ty`: a `Bounds`'s by its start and end.
	fn pat(&mut self, pat: &Pat, ty: &Type) -> String {
		match pat {
			// A place, bound once the pattern has its element.
			Pat::Name(name, ty) if self.mutated.contains(name) => {
				self.vars.insert(name.clone(), ty.clone());
				let element = self.fresh("e");
				self.places.push((element.clone(), name.clone(), ty.clone()));
				element
			}
			Pat::Name(name, ty) if self.mutated_refs.contains(name) => {
				self.vars.insert(name.clone(), ty.clone());
				let element = self.fresh("e");
				self.ref_places.push((element.clone(), name.clone(), ty.clone()));
				element
			}
			Pat::Name(name, ty) => {
				self.vars.insert(name.clone(), ty.clone());
				ident(name)
			}
			Pat::Ignore(_) => String::new(),
			Pat::Tuple(pats) => match unref(ty).base() {
				Type::Bounds(int) => {
					let bound = Type::Bound(*int);
					let parts: Vec<String> = (pats.iter().zip(["start", "end"]))
						.filter(|(p, _)| !matches!(p, Pat::Ignore(_)))
						.map(|(p, key)| format!("{key}: {}", self.pat(p, &bound)))
						.collect();
					format!("{{ {} }}", parts.join(", "))
				}
				Type::Tuple(elements) => {
					let elements = elements.clone();
					let parts: Vec<String> = pats.iter().zip(&elements).map(|(p, ty)| self.pat(p, ty)).collect();
					format!("[{}]", parts.join(", "))
				}
				ty => panic!("a tuple pattern of {ty:?}"),
			},
		}
	}

	fn matched(&mut self, value: &Expr, ok: &Arm, err: &Arm, out: &mut String) {
		let v = self.expr(value);
		// The scrutinee's temporaries live to the match's end, past its arms' statements.
		let held = std::mem::take(&mut self.temps);
		let (test, ok_value, ok_ty, err_value, err_ty) = match &value.ty {
			Type::Option(inner) => {
				let o = self.fresh("o");
				self.line(out, &format!("const {o} = {v};"));
				(
					format!("{o} !== {}", none(&value.ty)),
					o,
					(**inner).clone(),
					String::new(),
					Type::Unit,
				)
			}
			Type::Result(ok_ty, err_ty) => {
				let r = self.fresh("r");
				self.line(out, &format!("const {r} = {v};"));
				(
					format!("{r}.ok"),
					format!("{r}.value"),
					(**ok_ty).clone(),
					format!("{r}.error"),
					(**err_ty).clone(),
				)
			}
			ty => panic!("a match on {ty:?}"),
		};
		let at = out.len();
		if held {
			let mark = self.fresh("m");
			self.marks.push((mark, false));
		}
		self.line(out, &format!("if ({test}) {{"));
		self.depth += 1;
		if let Some(pat) = &ok.pat {
			self.bind(pat, &ok_value, &ok_ty, false, out);
		}
		let body = self.steps(&ok.steps);
		out.push_str(&body);
		self.depth -= 1;
		self.line(out, "} else {");
		self.depth += 1;
		if let Some(pat) = &err.pat {
			self.bind(pat, &err_value, &err_ty, false, out);
		}
		let body = self.steps(&err.steps);
		out.push_str(&body);
		self.depth -= 1;
		self.line(out, "}");
		if held {
			if let Some((mark, true)) = self.marks.pop() {
				let held = format!("{}const {mark} = _held();\n", self.indent());
				out.insert_str(at, &held);
			}
			self.temps = true;
		}
	}

	/// The TypeScript type of a value of `ty`, as a literal of it takes it.
	fn ts(&mut self, ty: &Type) -> String {
		if let Some(item) = block(ty) {
			return typed_array(item).to_string();
		}
		match ty {
			Type::Unit => "undefined".to_string(),
			Type::Bool => "boolean".to_string(),
			ty if let Some(int) = held(ty) => format!("std.NonZero<{}>", self.ts(&int)),
			ty if wide(ty, self.p64).is_some() => format!("std.{}", wide(ty, self.p64).unwrap()),
			Type::Int(_) | Type::F32 | Type::F64 => "number".to_string(),
			Type::Char => "std.Char".to_string(),
			Type::Str | Type::String => "std.Str".to_string(),
			Type::Bytes => "std.Bytes".to_string(),
			Type::Slice | Type::Vec | Type::Array(_) => "Uint8Array".to_string(),
			Type::Path | Type::PathBuf => "std.PathBuf".to_string(),
			Type::Duration => "std.Duration".to_string(),
			Type::SocketAddr(Family::Any) => "std.SocketAddr".to_string(),
			Type::SocketAddr(Family::V4) => "std.SocketAddrV4".to_string(),
			Type::SocketAddr(Family::V6) => "std.SocketAddrV6".to_string(),
			Type::IpAddr(Family::Any) => "std.IpAddr".to_string(),
			Type::IpAddr(Family::V4) => "std.Ipv4Addr".to_string(),
			Type::IpAddr(Family::V6) => "std.Ipv6Addr".to_string(),
			Type::List(_, item) if let Some(class) = native(ty, self.p64) => match &**item {
				Type::Tuple(pair) => format!("Map<{}, {}>", self.ts(&pair[0]), self.ts(&pair[1])),
				item => format!("{class}<{}>", self.ts(item)),
			},
			Type::List(_, item) => {
				let item = self.ts(item);
				match item.contains(' ') {
					true => format!("({item})[]"),
					false => format!("{item}[]"),
				}
			}
			Type::Option(inner) if undefinable(inner) => format!("{} | std.None", self.ts(inner)),
			// An option inside another is a `std.Option`.
			Type::Option(inner) if let Type::Option(some) = inner.base() => {
				format!("std.Option<{}> | undefined", self.ts(some))
			}
			Type::Option(inner) => format!("{} | undefined", self.ts(inner)),
			Type::Box(inner) | Type::Ref(_, inner) | Type::Arc(inner) => self.ts(inner),
			Type::Record(_) | Type::Enum(_) | Type::Object(_) => {
				let module = self.module(ty);
				format!("{module}.{module}")
			}
			Type::Range(int) => {
				let int = self.ts(&Type::Int(*int));
				format!("{{ start: {int}; end: {int} }}")
			}
			Type::Bound(int) => {
				let int = self.ts(&Type::Int(*int));
				format!(
					"{{ readonly tag: \"Included\"; readonly _0: {int} }} | {{ readonly tag: \"Excluded\"; readonly _0: {int} }} | {{ readonly tag: \"Unbounded\" }}"
				)
			}
			Type::Bounds(int) => {
				let bound = self.ts(&Type::Bound(*int));
				format!("{{ start: {bound}; end: {bound} }}")
			}
			Type::Tuple(elements) => {
				let elements: Vec<String> = elements.iter().map(|e| self.ts(e)).collect();
				format!("[{}]", elements.join(", "))
			}
			Type::Result(ok, err) => {
				let ok = self.ts(ok);
				// A `()` error is the runtime's unit error.
				let err = match **err {
					Type::Unit => "std.UnitError".to_string(),
					ref err => self.ts(err),
				};
				format!("std.Result<{ok}, {err}>")
			}
			ty => panic!("the TypeScript type of {ty:?}"),
		}
	}

	/// A template literal of a format's pieces.
	fn pieces(&mut self, pieces: &[Piece]) -> String {
		let mut out = String::from("`");
		for piece in pieces {
			match piece {
				Piece::Text(text) => out.push_str(&template(text)),
				Piece::Value(e, spec) => {
					let v = self.expr(e);
					let v = self.lent(e, v);
					let shown = self.show(&v, &e.ty, *spec);
					let _ = write!(out, "${{{shown}}}");
				}
			}
		}
		out.push('`');
		out
	}

	/// `v`, a value of `ty`, as a string the way Rust formats it with `spec`.
	fn show(&mut self, v: &str, ty: &Type, spec: Spec) -> String {
		let ty = unref(ty).base().clone();
		if let Some(int) = held(&ty) {
			return self.show(&format!("{v}.value"), &int, spec);
		}
		match spec {
			Spec::Hex(width) => return format!("_hex({}, {width})", big(v, &ty, self.p64)),
			Spec::Padded(width) => {
				return format!("String({}).padStart({width}, \"0\")", self.show(v, &ty, Spec::Display));
			}
			Spec::Debug => return self.debug(v, &ty),
			Spec::Display => {}
		}
		match &ty {
			Type::Bool => v.to_string(),
			// Each a `toString`, which a template literal calls.
			Type::String | Type::Str | Type::Char => v.to_string(),
			ty if wide(ty, self.p64).is_some() => format!("_{}({v})", wide(ty, self.p64).unwrap()),
			Type::Int(_) => v.to_string(),
			Type::Object(_) | Type::Record(_) | Type::Enum(_) => self.text(v, &ty),
			ty => panic!("Display of {ty:?}"),
		}
	}

	/// A type's `Display`: its `Access::Text` method, else its `toString`.
	fn text(&mut self, v: &str, ty: &Type) -> String {
		let (owner, methods, traits) = match ty {
			Type::Record(i) => (
				Owner::Record(*i),
				&self.t.api.records[*i].methods,
				self.t.api.records[*i].traits,
			),
			Type::Enum(i) => (
				Owner::Enum(*i),
				&self.t.api.enums[*i].methods,
				self.t.api.enums[*i].traits,
			),
			Type::Object(i) => (
				Owner::Object(*i),
				&self.t.api.objects[*i].methods,
				self.t.api.objects[*i].traits,
			),
			ty => panic!("Display of {ty:?}"),
		};
		let module = self.module(ty);
		if let Some(index) = methods.iter().position(|m| m.access == Access::Text) {
			let name = self.t.name(LANGUAGE, FnId { owner, index });
			return format!("{module}.{name}({v})");
		}
		if !traits.display {
			panic!("Display of {}, which has none", self.t.rust(ty));
		}
		format!("{module}.{}({v})", self.t.member(LANGUAGE, ty, "Display"))
	}

	/// `v` as Rust's `Debug` prints a value of `ty`.
	fn debug(&mut self, v: &str, ty: &Type) -> String {
		let ty = unref(ty).base().clone();
		if let Some(item) = block(&ty) {
			let shown = match item {
				Type::Int(_) => "`${x}`",
				ty => panic!("Debug of a block of {ty:?}"),
			};
			return format!("_list({v}, (x) => {shown})");
		}
		if let Some(int) = held(&ty) {
			return self.debug(&format!("{v}.value"), &int);
		}
		match &ty {
			Type::Bool => format!("`${{{v}}}`"),
			ty if wide(ty, self.p64).is_some() => format!("_{}({v})", wide(ty, self.p64).unwrap()),
			Type::Int(_) => format!("`${{{v}}}`"),
			Type::String | Type::Str => format!("_quoted({v})"),
			// An option inside another is a `std.Option`.
			Type::Option(inner) if let Type::Option(some) = inner.base() => {
				let x = self.fresh("x");
				let show = self.debug(&format!("{x}.value"), some);
				format!("_option({v}, ({x}) => {x} === std.None ? \"None\" : `Some(${{{show}}})`)")
			}
			Type::Option(inner) => {
				// Typed, as TypeScript infers no `T` of `T | std.None` apart from the symbol.
				let helper = match undefinable(inner) {
					true => format!("_optionN<{}>", self.ts(inner)),
					false => "_option".to_string(),
				};
				let x = self.fresh("x");
				let show = self.debug(&x, inner);
				format!("{helper}({v}, ({x}) => {show})")
			}
			Type::Vec | Type::Slice | Type::Bytes | Type::Array(_) => format!("_list({v}, (x) => `${{x}}`)"),
			Type::List(_, item) => {
				let x = self.fresh("x");
				let show = self.debug(&x, item);
				format!("_list({v}, ({x}) => {show})")
			}
			// Each element read from the tuple, evaluated once.
			Type::Tuple(elements) => {
				let x = self.fresh("x");
				let parts: Vec<String> = (elements.iter().enumerate())
					.map(|(i, e)| self.debug(&format!("{x}[{i}]"), e))
					.collect();
				let parts: Vec<String> = parts.iter().map(|p| format!("${{{p}}}")).collect();
				let tail = if parts.len() == 1 { ",)" } else { ")" };
				// Typed, as TypeScript infers an array literal's elements as one union.
				let tuple = self.ts(&ty);
				format!("_with<{tuple}>({v}, ({x}) => `({}{tail}`)", parts.join(", "))
			}
			Type::Bound(int) => {
				let x = self.fresh("x");
				let show = self.debug(&x, &Type::Int(*int));
				format!("_bound({v}, ({x}) => {show})")
			}
			Type::Record(_) | Type::Enum(_) | Type::Object(_) => {
				let traits = match &ty {
					Type::Record(i) => self.t.api.records[*i].traits,
					Type::Enum(i) => self.t.api.enums[*i].traits,
					Type::Object(i) => self.t.api.objects[*i].traits,
					_ => unreachable!(),
				};
				if !traits.debug {
					panic!("Debug of {}, which has none", self.t.rust(&ty));
				}
				let module = self.module(&ty);
				format!("{module}.{}({v})", self.t.member(LANGUAGE, &ty, "Debug"))
			}
			ty => panic!("Debug of {ty:?}"),
		}
	}

	fn expr(&mut self, e: &Expr) -> String {
		self.value(e, &e.ty)
	}

	/// The TypeScript of `e`, passed where `want` is taken.
	fn value(&mut self, e: &Expr, want: &Type) -> String {
		let v = self.bare(e, want);
		// An address of one family, where either is taken, is its variant.
		match (unref(&e.ty).base(), unref(want).base()) {
			(Type::SocketAddr(Family::V4), Type::SocketAddr(Family::Any))
			| (Type::IpAddr(Family::V4), Type::IpAddr(Family::Any)) => {
				format!("{{ tag: \"V4\", _0: {v} }}")
			}
			(Type::SocketAddr(Family::V6), Type::SocketAddr(Family::Any))
			| (Type::IpAddr(Family::V6), Type::IpAddr(Family::Any)) => {
				format!("{{ tag: \"V6\", _0: {v} }}")
			}
			_ => v,
		}
	}

	fn bare(&mut self, e: &Expr, want: &Type) -> String {
		match &e.kind {
			Kind::Unit => "undefined".to_string(),
			Kind::Bool(b) => b.to_string(),
			Kind::Int(n) => int(*n, unref(&e.ty).base(), self.p64),
			Kind::Float(f) => float(*f),
			Kind::Char(c) => format!("std.charCode(0x{:x})", *c as u32),
			Kind::Str(s) => match unref(&e.ty).base() {
				Type::Path | Type::PathBuf => format!("rt.pathFrom({})", string(s)),
				_ => format!("std.str({})", string(s)),
			},
			Kind::Bytes(b) if *unref(&e.ty).base() == Type::Bytes => format!("std.bytes({})", bytes(b)),
			Kind::Bytes(b) => bytes(b),
			Kind::Duration(secs, nanos) => {
				let secs = int(Num::new(i128::from(*secs)), &Type::Int(Int::U64), self.p64);
				format!("{{ secs: {secs}, nanos: {nanos} }}")
			}
			Kind::Socket(addr) => {
				let inner = match addr {
					std::net::SocketAddr::V4(a) => {
						format!("{{ ip: {}, port: {} }}", octets(&a.ip().octets()), a.port())
					}
					std::net::SocketAddr::V6(a) => format!(
						"{{ ip: {}, port: {}, flowinfo: {}, scopeId: {} }}",
						octets(&a.ip().octets()),
						a.port(),
						a.flowinfo(),
						a.scope_id()
					),
				};
				match unref(&e.ty).base() {
					Type::SocketAddr(Family::Any) => format!("{{ tag: \"{}\", _0: {inner} }}", family(addr.is_ipv4())),
					_ => inner,
				}
			}
			Kind::Ip(ip) => {
				let inner = match ip {
					std::net::IpAddr::V4(v4) => octets(&v4.octets()),
					std::net::IpAddr::V6(v6) => octets(&v6.octets()),
				};
				match unref(&e.ty).base() {
					Type::IpAddr(Family::Any) => format!("{{ tag: \"{}\", _0: {inner} }}", family(ip.is_ipv4())),
					_ => inner,
				}
			}
			Kind::None => match unref(want).base() {
				Type::Option(inner) if undefinable(inner) => "std.None".to_string(),
				_ => "undefined".to_string(),
			},
			Kind::Some(inner) => {
				let want = match unref(want).base() {
					Type::Option(inner) => (**inner).clone(),
					_ => inner.ty.clone(),
				};
				// An option inside another is a `std.Option`, wrapping what it holds.
				match (want.base(), &inner.kind) {
					(Type::Option(_), Kind::None) => "std.None".to_string(),
					(Type::Option(some), Kind::Some(held)) => format!("{{ value: {} }}", self.value(held, some)),
					(Type::Option(some), _) => {
						assert!(
							!matches!(some.base(), Type::Option(_)),
							"an option three deep is written only as `Some` and `None`"
						);
						format!("_wrap({}, {})", self.value(inner, &want), none_of(some))
					}
					_ => self.value(inner, &want),
				}
			}
			Kind::Tuple(elements) => self.tuple(e, elements, want),
			Kind::List(items) => self.list(items, want),
			Kind::Record(r, fields) => {
				let record = &self.t.api.records[*r];
				let ty = Type::Record(*r);
				let parts: Vec<String> = (fields.iter().zip(&record.fields))
					.map(|(v, f)| {
						let mut rendered = self.value(v, &f.ty);
						if let Type::Object(i) = f.ty.base()
							&& matches!(v.kind, Kind::Var(_))
							&& self.t.api.objects[*i].copy
							&& self.t.api.objects[*i].traits.clone
						{
							let module = self.module(&f.ty);
							rendered = format!("{module}.{}({rendered})", self.t.member(LANGUAGE, &f.ty, "Clone"));
						}
						format!("{}: {}", self.t.field(LANGUAGE, &ty, &f.name), rendered)
					})
					.collect();
				format!("{{ {} }}", parts.join(", "))
			}
			Kind::Variant(en, v, fields) => {
				let enumeration = &self.t.api.enums[*en];
				let variant = &enumeration.variants[*v];
				let ty = Type::Enum(*en);
				let tag = string(self.t.variant(LANGUAGE, &ty, &variant.name));
				if enumeration.variants.iter().all(|v| v.fields.is_empty()) {
					return tag;
				}
				let mut parts = vec![format!("tag: {tag}")];
				for (v, f) in fields.iter().zip(&variant.fields) {
					let name = self.t.variant_field(LANGUAGE, &ty, &variant.name, &f.name);
					parts.push(format!("{name}: {}", self.value(v, &f.ty)));
				}
				format!("{{ {} }}", parts.join(", "))
			}
			Kind::Bound(kind, value) => match (kind, value) {
				(BoundKind::Unbounded, _) => "{ tag: \"Unbounded\" }".to_string(),
				(BoundKind::Included, Some(v)) => format!("{{ tag: \"Included\", _0: {} }}", self.expr(v)),
				(BoundKind::Excluded, Some(v)) => format!("{{ tag: \"Excluded\", _0: {} }}", self.expr(v)),
				_ => unreachable!(),
			},
			Kind::Default => {
				let module = self.module(&e.ty);
				format!("{module}.{}()", self.t.member(LANGUAGE, &e.ty, "Default"))
			}
			Kind::Var(name) => match () {
				_ if self.mutated.contains(name) => match matches!(want, Type::Ref(Mutability::Mut, _)) {
					true => ident(name),
					false => format!("{}.v", ident(name)),
				},
				_ if self.mutated_refs.contains(name) => {
					let ty = self.vars.get(name).cloned().unwrap_or_else(|| e.ty.clone());
					let base = unref(&ty).base().clone();
					self.clone_ref_call(&base, &ident(name))
				}
				_ => ident(name),
			},
			Kind::Const(c) => {
				let key = format!("const {}", self.t.api.constants[*c].path.join("::"));
				format!("api.{}", self.t.named(LANGUAGE, &key))
			}
			Kind::Call(id, receiver, args) => {
				let call = self.call(*id, receiver.as_deref(), args);
				match self.t.function(*id).future {
					true if self.closures == 0 => format!("(await {call})"),
					true => panic!("a call of {} in a closure, which cannot await it", self.t.key(*id)),
					false => call,
				}
			}
			Kind::Field(base, i) => {
				let b = self.expr(base);
				let Type::Record(r) = unref(&base.ty).base() else {
					panic!("a field of {:?}", base.ty)
				};
				let field = &self.t.api.records[*r].fields[*i];
				format!("{b}.{}", self.t.field(LANGUAGE, &Type::Record(*r), &field.name))
			}
			Kind::Element(base, i) => {
				let b = self.expr(base);
				match unref(&base.ty).base() {
					Type::Range(_) => format!("{b}.{}", if *i == 0 { "start" } else { "end" }),
					_ => format!("{b}[{i}]"),
				}
			}
			Kind::Clone(inner) => {
				let v = self.expr(inner);
				match unref(&inner.ty).base() {
					ty @ Type::Object(_) => {
						let module = self.module(ty);
						format!("{module}.{}({v})", self.t.member(LANGUAGE, ty, "Clone"))
					}
					Type::Bytes => format!("{v}.clone()"),
					ty @ Type::List(..) if block(ty).is_some() => format!("{v}.slice()"),
					ty @ Type::List(..) if let Some(class) = native(ty, self.p64) => format!("new {class}({v})"),
					Type::List(..) => format!("[...{v}]"),
					// A value, which nothing changes in place.
					_ => v,
				}
			}
			Kind::Unwrap(inner) => {
				let v = self.expr(inner);
				match unref(&inner.ty).base() {
					Type::Result(..) => format!("_ok({v})"),
					Type::Option(some) if undefinable(some) => {
						let some = (**some).clone();
						format!("_someN<{}>({v})", self.ts(&some))
					}
					_ => format!("_some({v})"),
				}
			}
			Kind::UnwrapErr(inner) => format!("_err({})", self.expr(inner)),
			Kind::IsErr(inner) => format!("!{}.ok", self.expr(inner)),
			Kind::IsSome(inner) => format!("({} !== {})", self.expr(inner), none(&inner.ty)),
			Kind::IsNone(inner) => format!("({} === {})", self.expr(inner), none(&inner.ty)),
			Kind::Binary(op, a, b) => self.binary(*op, a, b),
			Kind::Closure(params, steps, value) => {
				let Type::Closure(closure) = unref(&e.ty).base() else {
					panic!("a closure of {:?}", e.ty)
				};
				let types = closure.params.clone();
				self.closure(params, &types, steps, value)
			}
			Kind::Local(name, args) => {
				let args: Vec<String> = args.iter().map(|a| self.expr(a)).collect();
				match name.starts_with(|c: char| c.is_ascii_uppercase()) {
					// A unit struct: a value of the language's own class.
					true => format!("new hook.{name}({})", args.join(", ")),
					// The hook's text is the language's own string.
					false => text(format!("hook.{}({})", camel(name), args.join(", ")), &e.ty),
				}
			}
			Kind::Format(pieces) => text(self.pieces(pieces), &e.ty),
			Kind::Join { items, pat, body, sep } => {
				let Type::List(_, item) = unref(&items.ty).base() else {
					panic!("a join over {:?}", items.ty)
				};
				let item = (**item).clone();
				let block = block(unref(&items.ty).base()).is_some();
				let mut items = self.expr(items);
				// A block's wide items are `bigint`s, which the body takes as the binding's form.
				if let (true, Some(wide)) = (block, wide(&item, self.p64)) {
					items = format!("Array.from({items}, (v) => std.{wide}FromBig(v))");
				}
				let target = self.param(pat, &item);
				let places = self.places();
				self.closures += 1;
				let body = self.expr(body);
				self.closures -= 1;
				let arrow = self.arrow(&target, places, body);
				// `join` takes each item's `toString`, a `Str`'s its text.
				text(format!("Array.from({items}, {arrow}).join({})", string(sep)), &e.ty)
			}
			Kind::MapOr {
				option,
				none,
				pat,
				some,
			} => {
				let Type::Option(inner) = unref(&option.ty).base() else {
					panic!("a map_or of {:?}", option.ty)
				};
				let inner = (**inner).clone();
				let option = self.expr(option);
				let none = self.expr(none);
				let target = self.param(pat, &inner);
				let places = self.places();
				self.closures += 1;
				let some = self.expr(some);
				self.closures -= 1;
				let arrow = self.arrow(&target, places, some);
				let helper = match undefinable(&inner) {
					true => format!("_mapOrN<{}, {}>", self.ts(&inner), self.ts(&e.ty)),
					false => "_mapOr".to_string(),
				};
				format!("{helper}({option}, {none}, {arrow})")
			}
			Kind::Utf8(inner) => format!("std.str(_text({}))", self.expr(inner)),
			Kind::Len(inner) => {
				let v = self.expr(inner);
				match unref(&inner.ty).base() {
					Type::String | Type::Str => format!("_utf8Len({v})"),
					_ => format!("{v}.length"),
				}
			}
		}
	}

	fn binary(&mut self, op: Op, a: &Expr, b: &Expr) -> String {
		let (x, y) = (self.expr(a), self.expr(b));
		let (x, y) = (self.lent(a, x), self.lent(b, y));
		// A `NonZero` on either side computes on its integer: Rust gives it no `+`, `-`, or
		// `*`, and `n % nonzero` is a plain integer, so no result is a `NonZero` again.
		let (x, xi) = unheld(a, x);
		let (y, yi) = unheld(b, y);
		self.arith(op, &x, &y, &xi.or(yi).unwrap_or_else(|| unref(&a.ty).base().clone()))
	}

	/// `op` of `x` and `y`, each a value of `ty`, which holds no `NonZero`.
	fn arith(&mut self, op: Op, x: &str, y: &str, ty: &Type) -> String {
		let (x, y, ty) = (x.to_string(), y.to_string(), ty.clone());
		match op {
			Op::Eq => self.equal(&x, &y, &ty),
			Op::Ne => format!("!{}", self.equal(&x, &y, &ty)),
			Op::And => format!("({x} && {y})"),
			// A value of the API orders through its module's `partialCmp`, undefined when
			// unordered, and with `Ord` its `cmp`.
			Op::Lt | Op::Le | Op::Gt | Op::Ge | Op::Cmp
				if matches!(ty, Type::Record(_) | Type::Enum(_) | Type::Object(_)) =>
			{
				let module = self.module(&ty);
				let partial = format!("{module}.{}({x}, {y})", self.t.member(LANGUAGE, &ty, "PartialOrd"));
				match op {
					Op::Lt => format!("({partial} === -1)"),
					Op::Le => format!("(({partial} ?? 1) <= 0)"),
					Op::Gt => format!("({partial} === 1)"),
					Op::Ge => format!("(({partial} ?? -1) >= 0)"),
					_ => format!("{module}.{}({x}, {y})", self.t.member(LANGUAGE, &ty, "Ord")),
				}
			}
			Op::Cmp => unreachable!("`cmp` of a value of the API"),
			Op::Lt | Op::Le | Op::Gt | Op::Ge | Op::Add | Op::Sub | Op::Mul | Op::Rem => {
				let symbol = match op {
					Op::Lt => "<",
					Op::Le => "<=",
					Op::Gt => ">",
					Op::Ge => ">=",
					Op::Add => "+",
					Op::Sub => "-",
					Op::Mul => "*",
					Op::Rem => "%",
					_ => unreachable!(),
				};
				match wide(&ty, self.p64) {
					Some(_) => {
						let joined = format!("{} {symbol} {}", big(&x, &ty, self.p64), big(&y, &ty, self.p64));
						match op {
							Op::Lt | Op::Le | Op::Gt | Op::Ge => format!("({joined})"),
							_ => format!("std.{}FromBig({joined})", wide(&ty, self.p64).unwrap()),
						}
					}
					None if matches!(ty, Type::Int(_) | Type::F32 | Type::F64) => {
						format!("({x} {symbol} {y})")
					}
					None => panic!("{op:?} of {ty:?}"),
				}
			}
		}
	}

	/// Whether `x` equals `y`, each a value of `ty`, as Rust's `==` says.
	fn equal(&mut self, x: &str, y: &str, ty: &Type) -> String {
		if wide(ty, self.p64).is_some() {
			return format!("({} === {})", big(x, ty, self.p64), big(y, ty, self.p64));
		}
		match ty {
			Type::Enum(i) if self.t.api.enums[*i].variants.iter().all(|v| v.fields.is_empty()) => {
				format!("({x} === {y})")
			}
			Type::Record(_) | Type::Enum(_) | Type::Object(_) => {
				let module = self.module(ty);
				format!("{module}.{}({x}, {y})", self.t.member(LANGUAGE, ty, "PartialEq"))
			}
			ty if let Some(int) = held(ty) => self.equal(&format!("{x}.value"), &format!("{y}.value"), &int),
			Type::Bool | Type::Int(_) => format!("({x} === {y})"),
			// Each an object, which `===` compares by identity.
			Type::Char => format!("({x}.codePoint === {y}.codePoint)"),
			Type::String | Type::Str => format!("(String({x}) === String({y}))"),
			ty => panic!("== of {ty:?}"),
		}
	}

	fn tuple(&mut self, e: &Expr, elements: &[Expr], want: &Type) -> String {
		match unref(&e.ty).base() {
			Type::Range(_) | Type::Bounds(_) => {
				let (a, b) = (self.expr(&elements[0]), self.expr(&elements[1]));
				format!("{{ start: {a}, end: {b} }}")
			}
			_ => {
				let wants: Vec<Type> = match unref(want).base() {
					Type::Tuple(ts) => ts.clone(),
					_ => elements.iter().map(|e| e.ty.clone()).collect(),
				};
				let parts: Vec<String> = elements.iter().zip(&wants).map(|(e, t)| self.value(e, t)).collect();
				format!("[{}]", parts.join(", "))
			}
		}
	}

	fn list(&mut self, items: &[Expr], want: &Type) -> String {
		let ty = unref(want).base().clone();
		let Type::List(_, item) = &ty else {
			panic!("a list as {ty:?}")
		};
		let item = (**item).clone();
		let p64 = self.p64;
		let Some(element) = block(&ty) else {
			let parts: Vec<String> = items.iter().map(|e| self.value(e, &item)).collect();
			return match native(&ty, self.p64) {
				Some(class) => format!("new {class}([{}])", parts.join(", ")),
				None => format!("[{}]", parts.join(", ")),
			};
		};
		// A block's items: integers past 32 bits as `bigint`s, and floats as their bits, a
		// literal's spelled, another's read from the value the script holds.
		let mut each = |f: &dyn Fn(&Kind) -> Option<String>, convert: &str| -> Vec<String> {
			(items.iter())
				.map(|e| match f(&e.kind) {
					Some(literal) => literal,
					None => format!("{convert}({})", self.value(e, &item)),
				})
				.collect()
		};
		match element {
			Type::Int(int @ (Int::U64 | Int::I64)) => {
				let convert = format!("std.{}ToBig", wide(element, p64).unwrap());
				let parts = each(
					&|k| match k {
						Kind::Int(n) => Some(format!("{n}n")),
						_ => None,
					},
					&convert,
				);
				format!("new {}([{}])", typed_array(&Type::Int(*int)), parts.join(", "))
			}
			Type::F64 => {
				let parts = each(
					&|k| match k {
						Kind::Float(f) => Some(format!("{:#x}n", f.to_bits())),
						_ => None,
					},
					"_f64Bits",
				);
				format!("_f64s([{}])", parts.join(", "))
			}
			Type::F32 => {
				let parts = each(
					&|k| match k {
						Kind::Float(f) => Some(format!("{:#x}", (*f as f32).to_bits())),
						_ => None,
					},
					"_f32Bits",
				);
				format!("_f32s([{}])", parts.join(", "))
			}
			element => {
				let parts: Vec<String> = items.iter().map(|e| self.value(e, &item)).collect();
				format!("new {}([{}])", typed_array(element), parts.join(", "))
			}
		}
	}

	/// An arrow function: its parameters, of `types`, the steps it runs, and what it returns.
	fn closure(&mut self, params: &[Pat], types: &[Type], steps: &[Step], value: &Expr) -> String {
		let params: Vec<String> = params.iter().zip(types).map(|(p, ty)| self.param(p, ty)).collect();
		let params = params.join(", ");
		let places = self.places();
		self.closures += 1;
		let arrow = match steps.is_empty() {
			true => {
				let v = self.expr(value);
				self.arrow(&params, places, v)
			}
			false => {
				self.depth += 1;
				let mut body = String::new();
				for place in &places {
					self.line(&mut body, place);
				}
				body.push_str(&self.steps(steps));
				if !matches!(value.kind, Kind::Unit) {
					let v = self.expr(value);
					self.line(&mut body, &format!("return {v};"));
				}
				self.depth -= 1;
				format!("({params}) => {{\n{body}{}}}", self.indent())
			}
		};
		self.closures -= 1;
		arrow
	}

	/// A call of `id`: a function of the module, an associated function of a type, a
	/// method, or a field's getter or setter.
	fn call(&mut self, id: FnId, receiver: Option<&Expr>, args: &[Expr]) -> String {
		let f = self.t.function(id);
		let name = self.t.name(LANGUAGE, id).to_string();
		let params: Vec<_> = f.params.iter().map(|p| (p.ty.clone(), p.wrapper())).collect();
		let access = f.access;
		let owner_enum = match id.owner {
			Owner::Free => None,
			o => Some(o),
		};
		let twin = twin_shape(&self.t.api, &self.held, f, owner_enum);
		let owner = match self.t.owner(id) {
			Some(ty) => self.module(&ty),
			None => "api".to_string(),
		};
		let by_ref = matches!(f.receiver, Some(Receiver::Ref | Receiver::Mut));
		let mut values = Vec::new();
		if let Some(r) = receiver {
			if let Some((m, ref_ty)) = twin.as_ref().and_then(|tw| tw.receiver_ref.clone())
				&& !matches!(ref_ty, Type::Object(_))
			{
				if let Kind::Var(var) = &r.kind
					&& self.mutated_refs.contains(var)
				{
					values.push(ident(var));
				} else {
					let v = self.expr(r);
					let conv = match m {
						Mutability::Mut => self.as_mut_call(&ref_ty, &v),
						Mutability::Not => self.as_ref_call(&ref_ty, &v),
					};
					self.temps = true;
					values.push(format!("_tmp({conv})"));
				}
			} else {
				let v = self.expr(r);
				values.push(if by_ref { self.lent(r, v) } else { v });
			}
		}
		for (k, (a, (ty, wrapper))) in args.iter().zip(&params).enumerate() {
			if let Some((m, is_view, ref_ty)) = twin.as_ref().and_then(|tw| tw.param_ref.get(k).cloned().flatten())
				&& !matches!(ref_ty, Type::Object(_))
			{
				if let Kind::Var(var) = &a.kind
					&& self.mutated_refs.contains(var)
				{
					values.push(ident(var));
				} else if is_view {
					let v = self.value(a, ty);
					values.push(self.lent(a, v));
				} else {
					let v = self.value(a, ty);
					let conv = match m {
						Mutability::Mut => self.as_mut_call(&ref_ty, &v),
						Mutability::Not => self.as_ref_call(&ref_ty, &v),
					};
					self.temps = true;
					values.push(format!("_tmp({conv})"));
				}
				continue;
			}
			let v = self.value(a, ty);
			if let Some(wrapper) = wrapper {
				let v = if matches!(unref(&a.ty).base(), Type::Bytes) {
					format!("{v}.slice()")
				} else {
					v
				};
				values.push(format!("new std.{wrapper}({v})"));
				continue;
			}
			values.push(if matches!(ty, Type::Ref(..)) {
				self.lent(a, v)
			} else {
				v
			});
		}
		let call = match access {
			Access::Const => format!("{owner}.{name}()"),
			_ => format!("{owner}.{name}({})", values.join(", ")),
		};
		if let Some(Some((BackKind::Value(val_ty), optional))) = twin.as_ref().and_then(|tw| tw.returns.first())
			&& !matches!(self.t.function(id).ok, Type::Tuple(_))
			&& self.t.function(id).err.is_none()
		{
			return match optional {
				true => {
					let r = self.fresh("r");
					let cloned = self.clone_ref_call(val_ty, &r);
					format!("(({r}) => {r} === undefined ? undefined : {cloned})({call})")
				}
				false => self.clone_ref_call(val_ty, &call),
			};
		}
		call
	}
}

/// Whether a value of `ty` is `undefined`, `()`, so its `Option` keeps `None` apart as
/// `std.None`. An `Option` inside another is a `std.Option` instead.
fn undefinable(ty: &Type) -> bool {
	matches!(ty.base(), Type::Unit)
}

/// The `None` of the option `ty`: `std.None` where its `Some` may be `undefined`.
fn none(ty: &Type) -> &'static str {
	match unref(ty).base() {
		Type::Option(inner) => none_of(inner),
		_ => "undefined",
	}
}

/// The `None` of an `Option<ty>`.
fn none_of(ty: &Type) -> &'static str {
	match undefinable(ty) {
		true => "std.None",
		false => "undefined",
	}
}

/// The typed array holding a block's elements exactly.
fn typed_array(elem: &Type) -> &'static str {
	match elem {
		Type::Int(Int::U8) => "Uint8Array",
		Type::Int(Int::U16) => "Uint16Array",
		Type::Int(Int::U32) => "Uint32Array",
		Type::Int(Int::U64) => "BigUint64Array",
		Type::Int(Int::I8) => "Int8Array",
		Type::Int(Int::I16) => "Int16Array",
		Type::Int(Int::I32) => "Int32Array",
		Type::Int(Int::I64) => "BigInt64Array",
		Type::F32 => "Float32Array",
		Type::F64 => "Float64Array",
		other => panic!("{other:?} is no block"),
	}
}

/// `v`, a value of the integer type `ty`, as a `bigint`.
fn big(v: &str, ty: &Type, p64: bool) -> String {
	match wide(ty, p64) {
		Some(wide) => format!("std.{wide}ToBig({v})"),
		None => format!("BigInt({v})"),
	}
}

/// An integer literal of `ty`: a number while it is a safe integer, else its type's form.
fn int(n: Num, ty: &Type, p64: bool) -> String {
	const SAFE: u128 = (1 << 53) - 1;
	if let Some(int) = held(ty) {
		return format!("std.nonZero({})", self::int(n, &int, p64));
	}
	match ty {
		ty if wide(ty, p64).is_some() => match n.magnitude <= SAFE {
			true => n.to_string(),
			false => format!("std.{}FromBig({n}n)", wide(ty, p64).unwrap()),
		},
		// Otherwise the target is wasm32, whose pointer is 32 bits: a literal past them,
		// which no Rust for wasm32 spells, is the bound `MAX` or `MIN` is on a 64-bit host.
		Type::Int(Int::Usize) => match (n.negative, n.magnitude) {
			(false, m) if m <= u128::from(u32::MAX) => n.to_string(),
			(false, m) if m == u128::from(u64::MAX) => u32::MAX.to_string(),
			_ => panic!("{n} as wasm32's usize"),
		},
		Type::Int(Int::Isize) => {
			let v = if n.negative {
				-(n.magnitude as i128)
			} else {
				n.magnitude as i128
			};
			match v {
				v if i32::try_from(v).is_ok() => v.to_string(),
				v if v == i128::from(i64::MAX) => i32::MAX.to_string(),
				v if v == i128::from(i64::MIN) => i32::MIN.to_string(),
				_ => panic!("{n} as wasm32's isize"),
			}
		}
		Type::Int(_) => n.to_string(),
		ty => panic!("an integer literal as {ty:?}"),
	}
}

/// The integer type a `NonZero` of `ty` holds, if it is one: the runtime's `std.NonZero`
/// holds it as `value`.
fn held(ty: &Type) -> Option<Type> {
	match ty {
		Type::NonZero(int) => Some(Type::Int(*int)),
		Type::NonZeroU128 => Some(Type::U128),
		Type::NonZeroI128 => Some(Type::I128),
		_ => None,
	}
}

/// `v`, of `e`'s type, as the integer it holds where that is a `NonZero`, and that integer's type.
fn unheld(e: &Expr, v: String) -> (String, Option<Type>) {
	match held(unref(&e.ty).base()) {
		Some(int) => (format!("{v}.value"), Some(int)),
		None => (v, None),
	}
}

/// The language's own string `v` as a `std.Str`, where `ty` is Rust's text.
fn text(v: String, ty: &Type) -> String {
	match unref(ty).base() {
		Type::Str | Type::String => format!("std.str({v})"),
		_ => v,
	}
}

/// A float literal: a NaN other than JavaScript's own, by its bits.
fn float(f: f64) -> String {
	match f {
		f if f.is_nan() && f.to_bits() != f64::NAN.to_bits() => format!("_f64({:#x}n)", f.to_bits()),
		f if f.is_nan() => "NaN".to_string(),
		f if f == f64::INFINITY => "Infinity".to_string(),
		f if f == f64::NEG_INFINITY => "-Infinity".to_string(),
		f => format!("{f:?}"),
	}
}

fn family(v4: bool) -> &'static str {
	if v4 { "V4" } else { "V6" }
}

/// An IP address's octets, as the binding holds one.
fn octets(b: &[u8]) -> String {
	format!("{{ octets: {} }}", bytes(b))
}

fn bytes(b: &[u8]) -> String {
	let parts: Vec<String> = b.iter().map(u8::to_string).collect();
	format!("new Uint8Array([{}])", parts.join(", "))
}

/// A JavaScript string literal.
fn string(s: &str) -> String {
	let mut out = String::from("\"");
	for c in s.chars() {
		match c {
			'"' | '\\' => {
				out.push('\\');
				out.push(c);
			}
			'\n' => out.push_str("\\n"),
			'\t' => out.push_str("\\t"),
			'\r' => out.push_str("\\r"),
			c if (c as u32) < 0x20 => {
				let _ = write!(out, "\\u{:04x}", c as u32);
			}
			c => out.push(c),
		}
	}
	out.push('"');
	out
}

/// Text inside a template literal.
fn template(s: &str) -> String {
	let mut out = String::new();
	for c in s.chars() {
		match c {
			'`' | '\\' | '$' => {
				out.push('\\');
				out.push(c);
			}
			'\n' => out.push_str("\\n"),
			'\t' => out.push_str("\\t"),
			'\r' => out.push_str("\\r"),
			c if (c as u32) < 0x20 => {
				let _ = write!(out, "\\u{:04x}", c as u32);
			}
			c => out.push(c),
		}
	}
	out
}
