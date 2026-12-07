//! Per-type copies of aggregates, preserving fields held by reference.

use rustc_data_structures::fx::FxIndexSet;
use rustc_hir::def_id::DefId;
use rustc_middle::ty::{self, EarlyBinder, Ty, TyCtxt, TypeVisitableExt};
use rustc_span::Span;

use super::library::{Flow, Std};
use super::{AdtRepr, Translator, field_name, names};
use crate::program::{SymKind, Symbol};
use crate::ts::{self, Expr, Key, Param, Stmt, StmtKind};

impl<'a, 'tcx> Translator<'a, 'tcx> {
	/// Whether copying this Rust value needs a new JS object.
	pub(crate) fn needs_copy(&self, ty: Ty<'tcx>) -> bool {
		self.is_copy(ty) && self.changes(ty)
	}

	fn changes(&self, ty: Ty<'tcx>) -> bool {
		match ty.kind() {
			ty::Tuple(fields) => !fields.is_empty(),
			ty::Array(..) => true,
			ty::Adt(adt, args) => match Std::of(self.tcx, adt.did()) {
				Some(
					Std::Option
					| Std::Poll
					| Std::Result
					| Std::ControlFlow
					| Std::Reverse
					| Std::AssertUnwindSafe
					| Std::Wrapping
					| Std::Saturating
					| Std::MaybeUninit
					| Std::ManuallyDrop
					| Std::Pin,
				) => args.types().any(|t| self.changes(t)),
				Some(Std::Bound | Std::WakerVTable | Std::RawWaker) => true,
				Some(_) => self.write_in(ty).is_some(),
				None => !adt.is_union() && self.own(adt.did()) && adt.all_fields().next().is_some(),
			},
			_ => false,
		}
	}

	/// What a library object `ty` holds inline rather than on the heap, which a copy of the
	/// object one object deep shares: each field of its JS object holding such a value and
	/// the type held there, a cell's, a lock's, a range's ends, or a one-time cell's, which
	/// holds nothing until set. A collection's items, its hasher, and what a `Weak` points at
	/// are shared by the JS representation, which
	/// Rust's read shares too. `None` for any other library object, such as a `LazyCell` or
	/// a `Peekable`, whose inline state only its runtime class knows, so a read that would
	/// copy one is refused.
	fn inline_held(&self, ty: Ty<'tcx>) -> Option<Vec<(&'static str, Ty<'tcx>)>> {
		if let Some(vec) = super::smallvec::as_vec(self.tcx, ty) {
			return self.inline_held(vec);
		}
		let ty::Adt(adt, args) = ty.kind() else {
			return None;
		};
		let at = |i: usize| args.type_at(i);
		let fields = match Std::of(self.tcx, adt.did()) {
			Some(Std::Cell) => vec![("v", at(0))],
			Some(Std::RefCell | Std::Mutex) => vec![("value", at(0))],
			Some(Std::OnceCell | Std::OnceLock) => vec![("v", Ty::new_option(self.tcx, at(0)))],
			Some(Std::Range) => vec![("start", at(0)), ("end", at(0))],
			Some(Std::RangeInclusive) => vec![("lo", at(0)), ("hi", at(0))],
			Some(Std::RangeFrom) => vec![("start", at(0))],
			Some(
				Std::Vec
				| Std::VecDeque
				| Std::String
				| Std::LinkedList
				| Std::BinaryHeap
				| Std::BTreeMap
				| Std::BTreeSet
				| Std::HashTable
				| Std::HashMap
				| Std::HashSet
				| Std::BytesMut
				| Std::Weak,
			) => Vec::new(),
			_ => return None,
		};
		Some(fields)
	}

	/// What a move of a `ty` out of where it is kept, as `ptr::read` makes, would copy that no
	/// JS copy splits from the original as Rust's read does, if anything, and why: a
	/// collection held by value, a `Vec` of other than bytes, a `VecDeque`, a `String`, a
	/// map, a set, or a list, whose JS object keeps its length with its storage, sharing the
	/// storage while each keeps a length of its own; a closure whose captures its copy
	/// would split, or a coroutine, whose state is the JS function's or generator's own; or
	/// a library object whose inline state only its runtime class knows, which the copy
	/// copies one object deep. A safe move leaves nothing pointing into the original,
	/// which a copy one object deep is exact for.
	pub(crate) fn unsplit(&self, ty: Ty<'tcx>) -> Option<(Ty<'tcx>, &'static str)> {
		if let Some(opaque) = self.opaque(ty) {
			return Some((
				opaque,
				"a library object whose inline state only its runtime class knows",
			));
		}
		by_value(self.tcx, self.typing_env(), ty).find_map(|part| {
			if self.stateful(part) {
				return Some((
					part,
					"a closure or coroutine whose state JS keeps in the function itself",
				));
			}
			let ty::Adt(adt, args) = part.kind() else {
				return None;
			};
			let joined = match Std::of(self.tcx, adt.did()) {
				Some(Std::Vec) => !super::byte(args.type_at(0)),
				Some(
					Std::VecDeque
					| Std::BinaryHeap
					| Std::String
					| Std::LinkedList
					| Std::BTreeMap
					| Std::BTreeSet
					| Std::HashMap
					| Std::HashSet
					| Std::HashTable,
				) => true,
				_ => false,
			};
			(joined && self.changes(part))
				.then_some((part, "a collection whose JS object keeps its length with its storage"))
		})
	}

	/// The library object a copy of `ty` reaches whose inline state only its runtime class
	/// knows, such as a `LazyCell` or a `Peekable`, if any, as [`Self::copy_parts`] walks it:
	/// copied one object deep, which an unsafe move can tell apart.
	fn opaque(&self, ty: Ty<'tcx>) -> Option<Ty<'tcx>> {
		if !self.changes(ty) {
			return None;
		}
		match ty.kind() {
			ty::Tuple(tys) => tys.iter().find_map(|t| self.opaque(t)),
			ty::Array(elem, _) | ty::Slice(elem) => self.opaque(*elem),
			ty::Adt(adt, args) => match Std::of(self.tcx, adt.did()) {
				Some(Std::WakerVTable | Std::RawWaker) => None,
				Some(
					Std::MaybeUninit
					| Std::ManuallyDrop
					| Std::Pin
					| Std::Option
					| Std::Poll
					| Std::Result
					| Std::ControlFlow
					| Std::Reverse
					| Std::AssertUnwindSafe
					| Std::Wrapping
					| Std::Saturating
					| Std::Bound,
				) => args.types().find_map(|t| self.opaque(t)),
				Some(_) => match self.inline_held(ty) {
					Some(fields) => fields.into_iter().find_map(|(_, t)| self.opaque(t)),
					None => Some(ty),
				},
				None => adt.all_fields().find_map(|f| self.opaque(self.field_ty(f.did, *args))),
			},
			_ => None,
		}
	}

	/// Whether `ty` is a closure whose copy Rust can tell apart from the original, as it
	/// writes its captures or captures, at any depth, a value with interior mutability or
	/// one a copy copies, such as a `Vec` the crate writes into, which the closure may move
	/// out, or a coroutine.
	fn stateful(&self, ty: Ty<'tcx>) -> bool {
		let (tcx, env) = (self.tcx, self.typing_env());
		match ty.kind() {
			ty::Coroutine(..) => true,
			ty::Closure(..) | ty::CoroutineClosure(..) => {
				super::mir::writes_captures(tcx, ty)
					|| (super::captured(ty).unwrap_or_default().iter()).any(|t| {
						by_value(tcx, env, t)
							.any(|part| !part.is_freeze(tcx, env) || self.changes(part) || self.stateful(part))
					})
			}
			_ => false,
		}
	}

	/// Whether moving this value to a new allocation requires a new JS object for identity.
	pub(crate) fn held_addressed(&self, ty: Ty<'tcx>) -> bool {
		self.changes(ty)
	}

	/// `value`, a `ty` read out of where it is kept, as a value of its own, as Rust's read
	/// copies its bytes: the JS objects it holds by value copied where the crate's code
	/// writes into them in place.
	pub(crate) fn snapshot(&mut self, value: Expr, ty: Ty<'tcx>, span: Span) -> Expr {
		match self.snapshot_fn(ty, span) {
			Some(copy) => copy.call(vec![value]),
			None => value,
		}
	}

	/// The function [`Self::snapshot`] calls on a `ty`, if it copies one.
	pub(crate) fn snapshot_fn(&mut self, ty: Ty<'tcx>, span: Span) -> Option<Expr> {
		self.changes(ty).then(|| self.shim(ty, span)).flatten()
	}

	/// A copy of the `ty`, a `[T; N]`, that `s`, the slice a reference to one is, holds, as
	/// a read through the reference copies it: an array of its own, with each element JS
	/// keeps as an object the crate writes into copied too.
	pub(crate) fn array_copy(&mut self, s: Expr, ty: Ty<'tcx>, span: Span) -> Expr {
		let elem = match self.uninit_inner(ty).kind() {
			ty::Array(elem, _) => *elem,
			_ => unreachable!("an array's slice"),
		};
		if super::byte(elem) {
			return Expr::rs("byteSliceToArray", vec![s]);
		}
		// An array slice of arrays, as a slice holds them, but not of a wrapper's, which is an element.
		if elem.is_array() {
			let copy = self.array_copy_fn(elem, span);
			return Expr::rs("arraySliceToArray", vec![s, copy]);
		}
		let mut values = vec![s];
		values.extend(self.changes(elem).then(|| self.shim(elem, span)).flatten());
		Expr::rs("sliceToArray", values)
	}

	/// What copies an element of the arrays of `ty`, an array or slice of arrays, as arrays
	/// copied out and written back read it: a `Copy` value's copy where it is an object, and
	/// `rs.objectCopy` of an object a write lands in, which a write of the arrays back changes.
	pub(crate) fn elem_copy(&mut self, ty: Ty<'tcx>, span: Span) -> Option<Expr> {
		let mut elem = self.uninit_inner(ty);
		while let ty::Array(inner, _) | ty::Slice(inner) = elem.kind() {
			elem = *inner;
		}
		match self.changes(elem) {
			true => self.shim(elem, span),
			false => self.write_in(elem).map(|_| Expr::Rs("objectCopy".into())),
		}
	}

	/// The function [`Self::array_copy`] calls on a slice of a `ty`.
	pub(crate) fn array_copy_fn(&mut self, ty: Ty<'tcx>, span: Span) -> Expr {
		match self.array_copy(Expr::ident("s"), ty, span) {
			Expr::Call(f, args) if args.len() == 1 => *f,
			copy => Expr::Lambda(
				vec![ts::Param {
					name: "s".into(),
					ty: None,
				}],
				Box::new(copy),
			),
		}
	}

	/// `value`, copied if a `ty` is.
	pub(crate) fn copied(&mut self, value: Expr, ty: Ty<'tcx>, span: Span) -> Expr {
		match self.copy_fn(ty, span) {
			Some(copy) => copy.call(vec![value]),
			None => value,
		}
	}

	/// The function copying a `ty`, made the first time, or `None` if a `ty` is shared.
	pub(crate) fn copy_fn(&mut self, ty: Ty<'tcx>, span: Span) -> Option<Expr> {
		if !self.needs_copy(ty) {
			return None;
		}
		self.shim(ty, span)
	}

	/// The function copying a `ty`, made the first time: a new object of it, whatever the
	/// crate writes, holding the parts [`Self::snapshot`] copies.
	pub(crate) fn shim(&mut self, ty: Ty<'tcx>, span: Span) -> Option<Expr> {
		// An array's copy is the same at every length, so its name has none: `array_u8`.
		let tcx = self.tcx;
		let (ty, any_length) = match ty.kind() {
			// The copy of what it holds.
			ty::Adt(adt, args) if matches!(Std::of(tcx, adt.did()), Some(Std::ManuallyDrop | Std::Pin)) => {
				return self.shim(args.type_at(0), span);
			}
			ty::Array(elem, _) => (Ty::new_array(tcx, *elem, 0), true),
			ty::Adt(adt, args) if Std::of(tcx, adt.did()) == Some(Std::MaybeUninit) => match args.type_at(0).kind() {
				ty::Array(elem, _) => (Ty::new_maybe_uninit(tcx, Ty::new_array(tcx, *elem, 0)), true),
				_ => (ty, false),
			},
			_ => (ty, false),
		};
		if let Some(&sym) = self.copy_shims.get(&ty) {
			return Some(Expr::Sym(sym));
		}
		// Only an instance can say what a parameter holds; a census writes nothing.
		if self.polymorphic() && ty.has_param() {
			return None;
		}
		let sym = self.program.sym(Symbol {
			module: Vec::new(),
			base: "copy".into(),
			suffix: match any_length {
				true => names::ty(tcx, ty).replacen("array0_", "array_", 1),
				false => names::ty(tcx, ty),
			},
			owner: None,
			kind: SymKind::Function,
			order: 0,
			span,
			instance: ty::print::with_no_trimmed_paths!(ty.to_string()),
			name: String::new(),
			alias: None,
		});
		self.copy_shims.insert(ty, sym);
		let body = self.copy_body(ty, span);
		let ts_ty = self.ty(ty, span);
		self.program.items.push(ts::Item::Function(ts::Function {
			sym,
			params: vec![Param {
				name: "v".into(),
				ty: Some(ts_ty.clone()),
			}],
			ret: ts_ty,
			body,
			loc: None,
			doc: None,
		}));
		Some(Expr::Sym(sym))
	}

	/// The body of the function copying `v`, a `ty`.
	fn copy_body(&mut self, ty: Ty<'tcx>, span: Span) -> Vec<Stmt> {
		self.copy_parts(ty, false, span)
	}

	/// The body of the function copying `v`, a `ty`, or a `MaybeUninit` of one if `uninit`:
	/// then any of its parts kept as objects may hold nothing yet, as a cell in an
	/// uninitialized shell holds nothing.
	fn copy_parts(&mut self, ty: Ty<'tcx>, uninit: bool, span: Span) -> Vec<Stmt> {
		let v = || Expr::ident("v");
		let ret = |e: Expr| vec![StmtKind::Return(Some(e.typed())).at(None)];
		let tcx = self.tcx;
		let part = |t: Ty<'tcx>| match uninit {
			true => Ty::new_maybe_uninit(tcx, t),
			false => t,
		};
		match ty.kind() {
			ty::Tuple(tys) => {
				let parts = tys
					.iter()
					.enumerate()
					.map(|(i, t)| self.snapshot(v().index(Expr::lit(i.to_string())), part(t), span))
					.collect();
				ret(Expr::Array(parts))
			}
			ty::Array(elem, _) => ret(
				match self.changes(*elem).then(|| self.shim(part(*elem), span)).flatten() {
					Some(copy) => v().member("map").call(vec![copy]),
					None => v().member("slice").call(Vec::new()),
				},
			),
			ty::Adt(adt, args) => match Std::of(tcx, adt.did()) {
				Some(Std::MaybeUninit) => {
					let none = StmtKind::If {
						cond: v().binary("===", Expr::undefined()),
						then: ret(v()),
						els: Vec::new(),
					};
					let mut body = vec![none.at(None)];
					body.extend(self.copy_parts(args.type_at(0), true, span));
					body
				}
				// What it holds, as [`Self::shim`] copies it.
				Some(Std::ManuallyDrop | Std::Pin) => self.copy_parts(args.type_at(0), uninit, span),
				Some(Std::Option) => ret(self.copy_unless(self.none(args.type_at(0)), args.type_at(0), span)),
				Some(Std::Poll) => ret(self.copy_unless(self.pending(args.type_at(0)), args.type_at(0), span)),
				Some(Std::Result) => ret(self.copy_result(args.type_at(0), args.type_at(1), span)),
				Some(Std::Reverse | Std::AssertUnwindSafe | Std::Wrapping | Std::Saturating) => {
					ret(self.snapshot(v(), part(args.type_at(0)), span))
				}
				Some(Std::Bound) => {
					let ts_ty = self.ty(ty, span);
					let held = self.snapshot(v().member("_0"), args.type_at(0), span);
					let copy = Expr::Object(vec![
						(Key::Name("tag".into()), v().member("tag")),
						(Key::Name("_0".into()), held),
					]);
					ret(Expr::Cond(
						Box::new(v().member("tag").binary("===", Expr::Str("Unbounded".into()))),
						Box::new(v()),
						Box::new(Expr::As(Box::new(copy), ts_ty)),
					))
				}
				Some(Std::WakerVTable) => {
					let fns = ["clone", "wake", "wakeByRef", "drop"].map(|f| v().member(f));
					ret(Expr::rs("wakerVTable", fns.into()))
				}
				Some(Std::RawWaker) => ret(super::task::raw_waker(v().member("data"), v().member("vtable"))),
				Some(Std::ControlFlow) => {
					let (residual, value) = (args.type_at(0), args.type_at(1));
					ret(match (Flow::of(tcx, *args), residual.kind()) {
						(Flow::Result, ty::Adt(_, residual)) => self.copy_result(value, residual.type_at(1), span),
						(Flow::Option, _) => self.copy_unless(self.none(value), value, span),
						_ => self.copy_result(value, residual, span),
					})
				}
				// A library object, which [`Self::changes`] says a whole write lands in, and a
				// copy of what it holds inline.
				Some(std) => {
					// One object deep, which a safe move is exact for; an unsafe one is refused
					// ([`Self::unsplit`]).
					let Some(fields) = self.inline_held(ty) else {
						return ret(Expr::rs("objectCopy", vec![v()]));
					};
					// A cell of its own, as `Cell::from_mut`'s place reads and writes another's.
					if std == Std::Cell {
						let held = self.snapshot(v().member("v"), part(args.type_at(0)), span);
						return ret(Expr::New(Box::new(Expr::Rs("Cell".into())), vec![held]));
					}
					let fields: Vec<_> = fields.into_iter().filter(|&(_, t)| self.changes(t)).collect();
					let copy = Expr::rs("objectCopy", vec![v()]);
					if fields.is_empty() {
						return ret(copy);
					}
					let c = || Expr::ident("c");
					let mut body = vec![StmtKind::decl(false, "c", None, Some(copy)).at(None)];
					for (field, t) in fields {
						let read = self.snapshot(c().member(field), part(t), span);
						body.push(StmtKind::Expr(c().member(field).assign(read)).at(None));
					}
					body.push(StmtKind::Return(Some(c())).at(None));
					body
				}
				_ => {
					let info = self.adt(*adt, span);
					match info.repr {
						AdtRepr::Struct { ctor, fields } => {
							let variant = adt.non_enum_variant();
							let values = (variant.fields.iter().zip(&fields))
								.map(|(field, &id)| {
									let field_ty = self.field_ty(field.did, *args);
									let read = self.held_field(Translator::read_field(v(), id), field.did, *args, span);
									let copy = self.snapshot(read, part(field_ty), span);
									self.field_value(copy, adt.did(), field.did, *args, span)
								})
								.collect();
							ret(self.construct(info.sym, &ctor, &fields, values))
						}
						AdtRepr::Union => {
							let ts_ty = self.ty(ty, span);
							let mut body = Vec::new();
							for variant in adt.variants().iter().filter(|v| !v.fields.is_empty()) {
								let tag = variant.name.to_string();
								let mut props = vec![(Key::Name("tag".into()), Expr::Str(tag.clone()))];
								for (i, field) in variant.fields.iter().enumerate() {
									let name = field_name(field.name.as_str(), i);
									let field_ty = self.field_ty(field.did, *args);
									let read = self.held_field(v().member(name.clone()), field.did, *args, span);
									props.push((Key::Name(name), self.snapshot(read, field_ty, span)));
								}
								body.push(
									StmtKind::If {
										cond: v().member("tag").binary("===", Expr::Str(tag)),
										then: ret(Expr::As(Box::new(Expr::Object(props)), ts_ty.clone())),
										els: Vec::new(),
									}
									.at(None),
								);
							}
							// A variant without fields has nothing to change in place.
							body.extend(ret(v()));
							body
						}
						AdtRepr::Refused => ret(Expr::undefined()),
						AdtRepr::Tags => unreachable!("an enum without fields is shared"),
					}
				}
			},
			_ => unreachable!("`{ty}` is shared"),
		}
	}

	/// A copy of `v`, an `rs.Result` of `ok` or `err`.
	fn copy_result(&mut self, ok: Ty<'tcx>, err: Ty<'tcx>, span: Span) -> Expr {
		let v = || Expr::ident("v");
		Expr::Cond(
			Box::new(v().member("ok")),
			Box::new(Expr::rs("Ok", vec![self.snapshot(v().member("value"), ok, span)])),
			Box::new(Expr::rs("Err", vec![self.snapshot(v().member("error"), err, span)])),
		)
	}

	/// A copy of `v`, which is `none` or a `some`.
	fn copy_unless(&mut self, none: Expr, some: Ty<'tcx>, span: Span) -> Expr {
		let v = || Expr::ident("v");
		Expr::Cond(
			Box::new(v().binary("===", none)),
			Box::new(v()),
			Box::new(self.snapshot(v(), some, span)),
		)
	}

	/// The type of field `did` of an ADT with `args`, normalized in the translator's environment.
	pub(crate) fn field_ty(&self, did: DefId, args: ty::GenericArgs<'tcx>) -> Ty<'tcx> {
		field_ty(self.tcx, self.typing_env(), did, args)
	}
}

/// The type of field `did` of an ADT with `args`, normalized in `env`, the bounds of the
/// body naming it.
pub(crate) fn field_ty<'tcx>(
	tcx: TyCtxt<'tcx>,
	env: ty::TypingEnv<'tcx>,
	did: DefId,
	args: ty::GenericArgs<'tcx>,
) -> Ty<'tcx> {
	instantiate(tcx, env, tcx.type_of(did).instantiate_identity().skip_norm_wip(), args)
}

/// `ty`, over an item's own type parameters, with `args` for them, normalized in `env`.
pub(crate) fn instantiate<'tcx>(
	tcx: TyCtxt<'tcx>,
	env: ty::TypingEnv<'tcx>,
	ty: Ty<'tcx>,
	args: ty::GenericArgs<'tcx>,
) -> Ty<'tcx> {
	let ty = EarlyBinder::bind(tcx, ty);
	tcx.try_instantiate_and_normalize_erasing_regions(args, env, ty)
		.unwrap_or_else(|_| ty.instantiate(tcx, args).skip_norm_wip())
}

pub(super) fn storage<'tcx>(tcx: TyCtxt<'tcx>, ty: Ty<'tcx>) -> Ty<'tcx> {
	let mut ty = tcx.erase_and_anonymize_regions(ty);
	while let ty::Adt(adt, args) = ty.kind()
		&& matches!(Std::of(tcx, adt.did()), Some(Std::MaybeUninit | Std::ManuallyDrop))
	{
		ty = args.type_at(0);
	}
	match ty.kind() {
		ty::Array(elem, _) => Ty::new_slice(tcx, *elem),
		_ => ty,
	}
}

/// `ty` and each type it holds by value, at any depth: in a field, an element, or a
/// payload. An array of no elements holds none, and a type parameter, or a type `env`
/// can't normalize, stands for what it holds.
fn by_value<'tcx>(tcx: TyCtxt<'tcx>, env: ty::TypingEnv<'tcx>, ty: Ty<'tcx>) -> impl Iterator<Item = Ty<'tcx>> {
	let mut held = FxIndexSet::default();
	let mut stack = vec![ty];
	while let Some(ty) = stack.pop() {
		if !held.insert(ty) {
			continue;
		}
		match *ty.kind() {
			ty::Adt(..) if let Some(vec) = super::smallvec::as_vec(tcx, ty) => stack.push(vec),
			ty::Array(_, len) if len.try_to_target_usize(tcx) == Some(0) => {}
			ty::Array(elem, _) | ty::Pat(elem, _) => stack.push(elem),
			ty::Tuple(tys) => stack.extend(tys),
			ty::Adt(adt, args) => stack.extend(adt.all_fields().map(|field| {
				let ty = field.ty(tcx, args).skip_norm_wip();
				tcx.try_normalize_erasing_regions(env, ty::Unnormalized::new_wip(ty))
					.unwrap_or(ty)
			})),
			_ => {}
		}
	}
	held.into_iter()
}
