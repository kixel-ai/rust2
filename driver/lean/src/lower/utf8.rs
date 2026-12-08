//! The precondition of `str::from_utf8_unchecked`: its bytes are UTF-8. Rust never checks
//! it, and bytes that are not are undefined behavior rather than a panic, so a call is
//! translated only where the translation shows its bytes are UTF-8, and refused at its span
//! where it cannot.
//!
//! Bytes are UTF-8 when they are a `str`'s, or an enum variant's byte array `buf` read
//! up to its length field `len`, as `&buf[..len as usize]`, where every value of the type
//! holds UTF-8 there. That holds when the fields are private to the crate, nothing writes
//! them in place, and every construction in the crate either copies both from another value
//! of the same variant, as a derived `Clone` does, or builds `buf` in one straight run from an
//! array of an ASCII byte: whole `str`s copied in, by `copy_from_slice` on a range of it, and
//! ASCII bytes stored, each starting where the last ended, with `len` where the last ended.
//! Code that writes the type through a raw pointer or a transmute is not seen.

use super::*;

/// A step of a place, with the type it steps into named where the analysis needs it.
#[derive(Clone, PartialEq, Eq, Debug)]
enum Elem {
	Deref,
	Field(usize),
	/// A variant of an enum.
	Downcast(DefId, usize),
	Index(Sym),
	Other,
}

/// Where a place starts.
#[derive(Clone, PartialEq, Eq, Debug)]
enum Root {
	/// An argument of the body, which it never sets.
	Arg(usize),
	/// A local set more than once, such as an array written in place.
	Local(usize),
	/// A value made once.
	Value(Box<Sym>),
}

/// A value a body computes, as the analysis reads it: two equal ones are equal at run time.
#[derive(Clone, PartialEq, Eq, Debug)]
enum Sym {
	/// A place, or a reference to it. One rooted at an argument or a value holds the same value
	/// wherever the body reads it, since the body neither sets nor mutably borrows either.
	Place(Root, Vec<Elem>),
	Const(u128),
	/// `str::len`.
	Len(Box<Sym>),
	/// `str::as_bytes`, which is UTF-8.
	Bytes(Box<Sym>),
	/// A sum whose overflow check passed.
	Add(Box<Sym>, Box<Sym>),
	/// A checked sum and whether it overflowed, whose `.0` is the sum.
	Checked(Box<Sym>, Box<Sym>),
	/// An `as` cast between integers.
	Cast(Box<Sym>),
	/// `..end`, or `start..end`.
	Range(Box<Sym>, Box<Sym>),
	/// `&a[r]` of an array by a range.
	Index(Box<Sym>, Box<Sym>),
	/// What nothing above reads, distinct for each local.
	Opaque(usize),
}

impl Sym {
	/// Whether this holds one value however late the body reads it, so two equal ones are
	/// equal at run time: not a place rooted at a local the body sets more than once, nor a
	/// constant the analysis cannot read.
	fn stable(&self) -> bool {
		match self {
			Sym::Place(Root::Local(_), _) | Sym::Opaque(usize::MAX) => false,
			Sym::Place(root, elems) => {
				(matches!(root, Root::Arg(_)) || matches!(root, Root::Value(v) if v.stable()))
					&& elems.iter().all(|e| !matches!(e, Elem::Index(i) if !i.stable()))
			}
			Sym::Const(_) | Sym::Opaque(_) => true,
			Sym::Len(a) | Sym::Bytes(a) | Sym::Cast(a) => a.stable(),
			Sym::Add(a, b) | Sym::Checked(a, b) | Sym::Range(a, b) | Sym::Index(a, b) => a.stable() && b.stable(),
		}
	}
}

/// How a local is set.
enum Def<'a, 'tcx> {
	Never,
	Once(&'a Rvalue<'tcx>),
	/// The destination of a call.
	Call(&'a mir::Terminator<'tcx>),
	Many,
}

/// One body's values.
struct Reader<'a, 'tcx> {
	tcx: TyCtxt<'tcx>,
	body: &'a Body<'tcx>,
	env: TypingEnv<'tcx>,
	defs: Vec<Def<'a, 'tcx>>,
}

impl<'a, 'tcx> Reader<'a, 'tcx> {
	fn new(tcx: TyCtxt<'tcx>, did: DefId, body: &'a Body<'tcx>) -> Self {
		let mut defs: Vec<Def<'a, 'tcx>> = (0..body.local_decls.len()).map(|_| Def::Never).collect();
		let mut set = |local: Local, def: Def<'a, 'tcx>| {
			let slot = &mut defs[local.as_usize()];
			*slot = match slot {
				Def::Never => def,
				_ => Def::Many,
			};
		};
		for bb in body.basic_blocks.iter() {
			for stmt in &bb.statements {
				if let StatementKind::Assign(a) = &stmt.kind
					&& a.0.projection.is_empty()
				{
					set(a.0.local, Def::Once(&a.1));
				}
			}
			if let TerminatorKind::Call { destination, .. } = &bb.terminator().kind
				&& destination.projection.is_empty()
			{
				set(destination.local, Def::Call(bb.terminator()));
			}
		}
		// A local written in place, or borrowed mutably, holds more than one value.
		struct InPlace(Vec<Local>);
		impl<'tcx> mir::visit::Visitor<'tcx> for InPlace {
			fn visit_place(&mut self, place: &Place<'tcx>, ctx: mir::visit::PlaceContext, _: mir::Location) {
				use mir::visit::{MutatingUseContext, PlaceContext};
				if matches!(
					ctx,
					PlaceContext::MutatingUse(MutatingUseContext::Borrow | MutatingUseContext::RawBorrow)
				) || (ctx.is_mutating_use() && !place.projection.is_empty())
				{
					self.0.push(place.local);
				}
			}
		}
		let mut in_place = InPlace(Vec::new());
		mir::visit::Visitor::visit_body(&mut in_place, body);
		for local in in_place.0 {
			defs[local.as_usize()] = Def::Many;
		}
		Reader {
			tcx,
			body,
			env: TypingEnv::post_analysis(tcx, did),
			defs,
		}
	}

	fn is_arg(&self, local: Local) -> bool {
		(1..=self.body.arg_count).contains(&local.as_usize())
	}

	/// The steps of `place`, typed.
	fn elems(&mut self, place: Place<'tcx>) -> Vec<Elem> {
		let mut out = Vec::new();
		let mut ty = mir::PlaceTy::from_ty(self.body.local_decls[place.local].ty);
		for elem in place.projection.iter() {
			out.push(match elem {
				ProjectionElem::Deref => Elem::Deref,
				ProjectionElem::Field(f, _) => Elem::Field(f.as_usize()),
				ProjectionElem::Downcast(_, v) => match ty.ty.kind() {
					ty::Adt(def, _) => Elem::Downcast(def.did(), v.as_usize()),
					_ => Elem::Other,
				},
				ProjectionElem::Index(i) => Elem::Index(self.local(i)),
				_ => Elem::Other,
			});
			ty = ty.projection_ty(self.tcx, elem);
		}
		out
	}

	/// `place` as a place from an argument, a local set more than once, or a value.
	fn place(&mut self, place: Place<'tcx>) -> Sym {
		let elems = self.elems(place);
		self.canon(place.local, elems)
	}

	fn canon(&mut self, local: Local, elems: Vec<Elem>) -> Sym {
		if self.is_arg(local) && matches!(self.defs[local.as_usize()], Def::Never) {
			return Sym::Place(Root::Arg(local.as_usize()), elems);
		}
		match self.defs[local.as_usize()] {
			// A reference made once, read through: the place it borrows.
			Def::Once(Rvalue::Ref(_, _, p)) if elems.first() == Some(&Elem::Deref) => {
				let mut inner = self.elems(*p);
				inner.extend(elems.into_iter().skip(1));
				self.canon(p.local, inner)
			}
			Def::Once(Rvalue::Use(Operand::Copy(p) | Operand::Move(p), _)) => {
				let mut inner = self.elems(*p);
				inner.extend(elems);
				self.canon(p.local, inner)
			}
			Def::Many => Sym::Place(Root::Local(local.as_usize()), elems),
			_ => {
				let v = self.value(local);
				match (v, elems.as_slice()) {
					(v, []) => v,
					(Sym::Checked(a, b), [Elem::Field(0)]) => Sym::Add(a, b),
					// A reference a call returns, such as `index`'s, read back as what it borrows.
					(v @ (Sym::Index(..) | Sym::Bytes(_)), [Elem::Deref]) => v,
					// A call returning a reference, such as `clone`'s argument read back.
					(Sym::Place(root, mut inner), _) if elems.first() == Some(&Elem::Deref) => {
						inner.extend(elems.into_iter().skip(1));
						Sym::Place(root, inner)
					}
					(v, _) => Sym::Place(Root::Value(Box::new(v)), elems),
				}
			}
		}
	}

	fn operand(&mut self, op: &Operand<'tcx>) -> Sym {
		match op {
			Operand::Copy(p) | Operand::Move(p) => self.place(*p),
			Operand::Constant(c) => {
				let ty = c.ty();
				match c.const_.try_eval_bits(self.tcx, self.env) {
					Some(bits) if ty.is_integral() => Sym::Const(bits),
					_ => Sym::Opaque(usize::MAX),
				}
			}
			_ => Sym::Opaque(usize::MAX),
		}
	}

	fn local(&mut self, local: Local) -> Sym {
		self.canon(local, Vec::new())
	}

	/// The value a local made once holds.
	fn value(&mut self, local: Local) -> Sym {
		let tcx = self.tcx;
		let opaque = Sym::Opaque(local.as_usize());
		match self.defs[local.as_usize()] {
			Def::Once(rvalue) => match rvalue {
				Rvalue::Use(op, _) => self.operand(op),
				Rvalue::Ref(_, _, p) => self.place(*p),
				Rvalue::Cast(CastKind::IntToInt, op, _) => Sym::Cast(Box::new(self.operand(op))),
				Rvalue::BinaryOp(BinOp::AddWithOverflow, ops) => {
					Sym::Checked(Box::new(self.operand(&ops.0)), Box::new(self.operand(&ops.1)))
				}
				Rvalue::Aggregate(kind, ops) => match **kind {
					AggregateKind::Adt(did, ..) if matches!(tcx.item_name(did).as_str(), "RangeTo") => {
						let end = self.operand(&ops[FieldIdx::from_usize(0)]);
						Sym::Range(Box::new(Sym::Const(0)), Box::new(end))
					}
					AggregateKind::Adt(did, ..) if matches!(tcx.item_name(did).as_str(), "Range") && ops.len() == 2 => {
						let start = self.operand(&ops[FieldIdx::from_usize(0)]);
						let end = self.operand(&ops[FieldIdx::from_usize(1)]);
						Sym::Range(Box::new(start), Box::new(end))
					}
					_ => opaque,
				},
				_ => opaque,
			},
			Def::Call(term) => {
				let TerminatorKind::Call { func, args, .. } = &term.kind else {
					return opaque;
				};
				let ty::FnDef(callee, gargs) = *func.ty(self.body, tcx).kind() else {
					return opaque;
				};
				let resolved = ty::Instance::try_resolve(tcx, self.env, callee, gargs.skip_binder())
					.ok()
					.flatten()
					.map_or(callee, |i| i.def_id());
				let arg = |r: &mut Self, i: usize| r.operand(&args[i].node);
				match call_kind(tcx, resolved) {
					Some(CallKind::StrLen) => Sym::Len(Box::new(arg(self, 0))),
					Some(CallKind::AsBytes) => Sym::Bytes(Box::new(arg(self, 0))),
					Some(CallKind::ArrayIndex) => Sym::Index(Box::new(arg(self, 0)), Box::new(arg(self, 1))),
					// The `Clone` of an integer or an array of them copies it.
					Some(CallKind::Clone)
						if {
							let t = gargs.skip_binder().type_at(0);
							let t = match t.kind() {
								ty::Array(e, _) => *e,
								_ => t,
							};
							t.is_integral()
						} =>
					{
						let (Operand::Copy(p) | Operand::Move(p)) = &args[0].node else {
							return opaque;
						};
						self.place(tcx.mk_place_deref(*p))
					}
					_ => opaque,
				}
			}
			_ => opaque,
		}
	}
}

/// The calls the analysis reads, by what they are.
#[derive(Clone, Copy, PartialEq, Eq)]
enum CallKind {
	StrLen,
	AsBytes,
	ArrayIndex,
	ArrayIndexMut,
	CopyFromSlice,
	Clone,
}

fn call_kind(tcx: TyCtxt<'_>, did: DefId) -> Option<CallKind> {
	let name = tcx.item_name(did);
	let krate = tcx.crate_name(did.krate);
	if !matches!(krate.as_str(), "core" | "alloc" | "std") {
		return None;
	}
	let self_ty = |imp: DefId| tcx.type_of(imp).instantiate_identity().skip_norm_wip();
	if tcx.lang_items().clone_trait().is_some_and(|c| {
		tcx.trait_of_assoc(did) == Some(c)
			|| tcx
				.trait_impl_of_assoc(did)
				.is_some_and(|i| tcx.impl_trait_ref(i).instantiate_identity().skip_norm_wip().def_id == c)
	}) {
		return Some(CallKind::Clone);
	}
	let imp = tcx.impl_of_assoc(did)?;
	let on = self_ty(imp);
	let tr = tcx
		.trait_impl_of_assoc(did)
		.map(|i| tcx.item_name(tcx.impl_trait_ref(i).instantiate_identity().skip_norm_wip().def_id));
	match (on.kind(), tr.as_ref().map(|t| t.as_str()), name.as_str()) {
		(ty::Str, None, "len") => Some(CallKind::StrLen),
		(ty::Str, None, "as_bytes") => Some(CallKind::AsBytes),
		(ty::Array(..), Some("Index"), "index") => Some(CallKind::ArrayIndex),
		(ty::Array(..), Some("IndexMut"), "index_mut") => Some(CallKind::ArrayIndexMut),
		(ty::Slice(_), None, "copy_from_slice") => Some(CallKind::CopyFromSlice),
		_ => None,
	}
}

/// What the bytes of a `from_utf8_unchecked` call are: a `str`'s, or a field read up to
/// another.
enum Bytes {
	Str,
	Prefix(Field),
}

/// A byte array field read up to a length field of the same enum variant.
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub(super) struct Field {
	adt: DefId,
	variant: usize,
	buf: usize,
	len: usize,
}

/// A body's MIR, or whether what a body without one makes may hold the type.
enum Mir<'tcx> {
	Body(&'tcx Body<'tcx>),
	Holds(bool),
}

impl<'tcx> Cx<'tcx> {
	/// Refuse, at `span`, a `from_utf8_unchecked` of `arg` in `did`'s `body` whose bytes the
	/// translation cannot show are UTF-8.
	pub(super) fn utf8_established(
		&mut self,
		did: DefId,
		body: &'tcx Body<'tcx>,
		arg: &Operand<'tcx>,
		span: Span,
	) -> R<()> {
		let mut reader = Reader::new(self.tcx, did, body);
		let sym = reader.operand(arg);
		let field = match self.bytes(&sym) {
			Some(Bytes::Str) => return Ok(()),
			Some(Bytes::Prefix(field)) => field,
			None => {
				return refuse(
					span,
					"`from_utf8_unchecked` of bytes other than a `str`'s or a byte array field read up to its length field is not supported, since the translation cannot show they are UTF-8",
				);
			}
		};
		let result = match self.utf8_fields.get(&field) {
			Some(r) => r.clone(),
			None => {
				let r = self.prefix_holds(field);
				self.utf8_fields.insert(field, r.clone());
				r
			}
		};
		result.map_err(|why| Refusal {
			span,
			msg: format!("`from_utf8_unchecked`'s bytes may not be UTF-8: {why}"),
		})
	}

	/// What bytes `sym` reads.
	fn bytes(&self, sym: &Sym) -> Option<Bytes> {
		let tcx = self.tcx;
		match sym {
			Sym::Bytes(_) => Some(Bytes::Str),
			Sym::Index(buf, range) => {
				let Sym::Range(start, end) = &**range else {
					return None;
				};
				if **start != Sym::Const(0) {
					return None;
				}
				let end = match &**end {
					Sym::Cast(e) => &**e,
					e => e,
				};
				let (Sym::Place(root, buf), Sym::Place(root2, len)) = (&**buf, end) else {
					return None;
				};
				let (
					[prefix @ .., Elem::Downcast(adt, variant), Elem::Field(b)],
					[prefix2 @ .., Elem::Downcast(adt2, variant2), Elem::Field(l)],
				) = (buf.as_slice(), len.as_slice())
				else {
					return None;
				};
				if root != root2 || prefix != prefix2 || (adt, variant) != (adt2, variant2) || b == l || !sym.stable() {
					return None;
				}
				let def = tcx.adt_def(*adt);
				let fields = &def.variant(VariantIdx::from_usize(*variant)).fields;
				let field_ty = |i: usize| {
					tcx.type_of(fields[FieldIdx::from_usize(i)].did)
						.instantiate_identity()
						.skip_norm_wip()
				};
				let (bt, lt) = (field_ty(*b), field_ty(*l));
				let ty::Array(elem, n) = bt.kind() else {
					return None;
				};
				let n = tcx
					.try_normalize_erasing_regions(TypingEnv::fully_monomorphized(), ty::Unnormalized::new_wip(*n))
					.unwrap_or(*n)
					.try_to_target_usize(tcx)?;
				let ty::Uint(u) = lt.kind() else {
					return None;
				};
				let max = u.bit_width().map_or(u64::MAX, |w| {
					(1u128 << w).saturating_sub(1).min(u64::MAX as u128) as u64
				});
				(*elem == tcx.types.u8 && n <= max).then_some(Bytes::Prefix(Field {
					adt: *adt,
					variant: *variant,
					buf: *b,
					len: *l,
				}))
			}
			_ => None,
		}
	}

	/// Whether every value of `field`'s type holds UTF-8 in its byte array up to its length,
	/// or why the translation cannot show it.
	fn prefix_holds(&self, field: Field) -> Result<(), String> {
		let tcx = self.tcx;
		let def = tcx.adt_def(field.adt);
		let fields = &def.variant(VariantIdx::from_usize(field.variant)).fields;
		let name = |i: usize| fields[FieldIdx::from_usize(i)].name;
		let what = format!(
			"`{}`'s `{}` up to its `{}`",
			tcx.def_path_str(def.variant(VariantIdx::from_usize(field.variant)).def_id),
			name(field.buf),
			name(field.len)
		);
		for i in [field.buf, field.len] {
			if tcx.visibility(fields[FieldIdx::from_usize(i)].did).is_public() {
				return Err(format!("{what}: another crate can set `{}`", name(i)));
			}
		}
		for did in self.bodies(field.adt.krate) {
			let body = match self.any_mir(did, field.adt) {
				Mir::Body(body) => body,
				Mir::Holds(false) => continue,
				Mir::Holds(true) => return Err(format!("{what}: `{}` has no MIR to read", tcx.def_path_str(did))),
			};
			// A constant expression borrowed for `'static` is promoted out into a body of its own.
			let promoted = tcx.promoted_mir(did);
			std::iter::once(body)
				.chain(promoted.iter())
				.try_for_each(|body| self.body_keeps(did, body, field))
				.map_err(|(span, why)| {
					format!(
						"{what}: {why} at {}",
						tcx.sess.source_map().span_to_diagnostic_string(span)
					)
				})?;
		}
		Ok(())
	}

	/// Every definition of `krate` with a body.
	fn bodies(&self, krate: CrateNum) -> Vec<DefId> {
		let tcx = self.tcx;
		if krate == LOCAL_CRATE {
			return tcx.hir_body_owners().map(|d| d.to_def_id()).collect();
		}
		let n = rustc_metadata::creader::CStore::from_tcx(tcx).num_def_ids_untracked(krate);
		(0..n)
			.map(|i| DefId {
				krate,
				index: DefIndex::from_usize(i),
			})
			.filter(|&did| {
				matches!(
					tcx.def_kind(did),
					DefKind::Fn
						| DefKind::AssocFn
						| DefKind::Closure
						| DefKind::Const
						| DefKind::AssocConst
						| DefKind::AnonConst
						| DefKind::Static { .. }
				) && !bodiless(tcx, did)
			})
			.collect()
	}

	/// The MIR of a body, run or evaluated, or, where it has none, whether what it makes may
	/// hold an `adt`. A dependency keeps no MIR for a static, nor for a constant that is a
	/// literal, which makes no value of a type but a primitive.
	fn any_mir(&self, did: DefId, adt: DefId) -> Mir<'tcx> {
		let tcx = self.tcx;
		match tcx.def_kind(did) {
			DefKind::Const | DefKind::AssocConst | DefKind::AnonConst if tcx.trivial_const(did).is_some() => {
				Mir::Holds(false)
			}
			DefKind::Const | DefKind::AssocConst | DefKind::AnonConst => Mir::Body(tcx.mir_for_ctfe(did)),
			DefKind::Static { .. } if did.is_local() => Mir::Body(tcx.mir_for_ctfe(did)),
			DefKind::Static { .. } => {
				let ty = tcx.type_of(did).instantiate_identity().skip_norm_wip();
				Mir::Holds(self.may_hold(ty, adt, &mut HashSet::new()))
			}
			_ if did.is_local() || tcx.is_mir_available(did) => Mir::Body(tcx.optimized_mir(did)),
			_ => Mir::Holds(true),
		}
	}

	/// Whether a value of `ty` may hold an `adt`, through any field, element, or pointer.
	fn may_hold(&self, ty: Ty<'tcx>, adt: DefId, seen: &mut HashSet<Ty<'tcx>>) -> bool {
		let tcx = self.tcx;
		if !seen.insert(ty) {
			return false;
		}
		match ty.kind() {
			ty::Adt(def, _) if def.did() == adt => true,
			ty::Adt(def, args) => {
				def.all_fields()
					.any(|f| self.may_hold(f.ty(tcx, *args).skip_norm_wip(), adt, seen))
					|| args.types().any(|t| self.may_hold(t, adt, seen))
			}
			ty::Bool | ty::Char | ty::Int(_) | ty::Uint(_) | ty::Float(_) | ty::Str | ty::Never => false,
			ty::Array(t, _) | ty::Slice(t) | ty::Ref(_, t, _) | ty::RawPtr(t, _) => self.may_hold(*t, adt, seen),
			ty::Tuple(ts) => ts.iter().any(|t| self.may_hold(t, adt, seen)),
			ty::FnPtr(..) | ty::FnDef(..) => false,
			// A trait object, a closure, or anything else the walk does not open.
			_ => true,
		}
	}

	/// Whether `body` keeps `field`'s bytes UTF-8: it writes neither field in place, and each
	/// value it makes of the variant holds UTF-8 there.
	fn body_keeps(&self, did: DefId, body: &'tcx Body<'tcx>, field: Field) -> Result<(), (Span, String)> {
		let tcx = self.tcx;
		// A write in place of either field, or a `&mut` to one.
		struct Writes<'a, 'tcx> {
			tcx: TyCtxt<'tcx>,
			body: &'a Body<'tcx>,
			field: Field,
			found: Option<Span>,
		}
		impl<'tcx> mir::visit::Visitor<'tcx> for Writes<'_, 'tcx> {
			fn visit_place(&mut self, place: &Place<'tcx>, ctx: mir::visit::PlaceContext, loc: mir::Location) {
				if !ctx.is_mutating_use() || self.found.is_some() {
					return;
				}
				let mut ty = mir::PlaceTy::from_ty(self.body.local_decls[place.local].ty);
				let mut variant = None;
				for elem in place.projection.iter() {
					match elem {
						ProjectionElem::Downcast(_, v) => {
							variant = matches!(ty.ty.kind(), ty::Adt(d, _) if d.did() == self.field.adt)
								.then_some(v.as_usize())
						}
						ProjectionElem::Field(f, _) => {
							let ours = match ty.ty.kind() {
								ty::Adt(d, _) if d.did() == self.field.adt && d.is_struct() => true,
								_ => variant == Some(self.field.variant),
							};
							if ours && [self.field.buf, self.field.len].contains(&f.as_usize()) {
								self.found = Some(self.body.source_info(loc).span);
								return;
							}
							variant = None;
						}
						_ => variant = None,
					}
					ty = ty.projection_ty(self.tcx, elem);
				}
			}
		}
		let mut writes = Writes {
			tcx,
			body,
			field,
			found: None,
		};
		mir::visit::Visitor::visit_body(&mut writes, body);
		if let Some(span) = writes.found {
			return Err((span, "a field is written in place".into()));
		}
		let mut reader = Reader::new(tcx, did, body);
		for (bb, data) in body.basic_blocks.iter_enumerated() {
			for (i, stmt) in data.statements.iter().enumerate() {
				let StatementKind::Assign(a) = &stmt.kind else { continue };
				let Rvalue::Aggregate(kind, ops) = &a.1 else { continue };
				let AggregateKind::Adt(adt, v, ..) = **kind else {
					continue;
				};
				if adt != field.adt || v.as_usize() != field.variant {
					continue;
				}
				let span = stmt.source_info.span;
				let buf = reader.operand(&ops[FieldIdx::from_usize(field.buf)]);
				let len = reader.operand(&ops[FieldIdx::from_usize(field.len)]);
				if copied(&buf, &len, field) {
					continue;
				}
				let (Operand::Copy(p) | Operand::Move(p)) = &ops[FieldIdx::from_usize(field.buf)] else {
					return Err((span, "its bytes come from where the translation cannot follow".into()));
				};
				if !p.projection.is_empty() {
					return Err((span, "its bytes come from where the translation cannot follow".into()));
				}
				built(
					&mut reader,
					p.local,
					mir::Location {
						block: bb,
						statement_index: i,
					},
					&len,
				)
				.map_err(|why| (span, why))?;
			}
		}
		Ok(())
	}
}

/// Whether an rvalue borrows `buf` mutably, or moves, copies, or casts a `&mut` to it.
struct Aliased<'a> {
	buf: Local,
	tracked: &'a [Local],
	found: bool,
}

impl<'tcx> mir::visit::Visitor<'tcx> for Aliased<'_> {
	fn visit_place(&mut self, place: &Place<'tcx>, ctx: mir::visit::PlaceContext, _: mir::Location) {
		use mir::visit::{NonMutatingUseContext, PlaceContext};
		if !self.tracked.contains(&place.local) {
			return;
		}
		let moved = matches!(
			ctx,
			PlaceContext::NonMutatingUse(NonMutatingUseContext::Copy | NonMutatingUseContext::Move)
		) && place.local != self.buf
			&& place.projection.is_empty();
		self.found |= ctx.is_mutating_use() || moved;
	}
}

/// Whether `buf` and `len` are both read from one value of the variant, as a copy of it,
/// from a place that holds that value wherever the body reads it.
fn copied(buf: &Sym, len: &Sym, field: Field) -> bool {
	let (Sym::Place(r1, e1), Sym::Place(r2, e2)) = (buf, len) else {
		return false;
	};
	let ([p1 @ .., Elem::Downcast(a1, v1), Elem::Field(b)], [p2 @ .., Elem::Downcast(a2, v2), Elem::Field(l)]) =
		(e1.as_slice(), e2.as_slice())
	else {
		return false;
	};
	buf.stable()
		&& r1 == r2
		&& p1 == p2
		&& (a1, v1) == (a2, v2)
		&& *a1 == field.adt
		&& *v1 == field.variant
		&& *b == field.buf
		&& *l == field.len
}

/// Whether local `buf`, which the statement at `at` makes a value of with length `len`, holds
/// UTF-8 up to `len` there: made from an array of an ASCII byte, then written only by whole
/// `str`s and ASCII bytes in order, each from where the last ended, in the straight run of
/// blocks that reaches `at`.
fn built<'tcx>(reader: &mut Reader<'_, 'tcx>, mut buf: Local, at: mir::Location, len: &Sym) -> Result<(), String> {
	let body = reader.body;
	let tcx = reader.tcx;
	let preds = body.basic_blocks.predecessors();
	// What runs before `at`, latest first, back to where `buf` is made.
	enum Step<'a, 'tcx> {
		Stmt(&'a mir::Statement<'tcx>),
		Call(&'a mir::Terminator<'tcx>),
	}
	let mut steps = Vec::new();
	let mut block = at.block;
	let mut upto = at.statement_index;
	let made = 'walk: loop {
		let data = &body.basic_blocks[block];
		for stmt in data.statements[..upto].iter().rev() {
			if let StatementKind::Assign(a) = &stmt.kind
				&& a.0.local == buf
				&& a.0.projection.is_empty()
			{
				// A copy of an array set nowhere else holds what its source held here, so what
				// ran after the copy no longer matters.
				if let Rvalue::Use(Operand::Copy(p) | Operand::Move(p), _) = &a.1
					&& p.projection.is_empty()
					&& matches!(reader.defs[buf.as_usize()], Def::Once(_))
				{
					buf = p.local;
					steps.clear();
					continue;
				}
				break 'walk &a.1;
			}
			steps.push(Step::Stmt(stmt));
		}
		let pred = match preds[block].as_slice() {
			[pred] => pred,
			[] => return Err("its bytes are not made from an array of an ASCII byte in the body".into()),
			_ => return Err("its bytes are written on more than one path".into()),
		};
		block = *pred;
		let data = &body.basic_blocks[block];
		upto = data.statements.len();
		if let TerminatorKind::Call { destination, .. } = &data.terminator().kind {
			if destination.local == buf {
				return Err("its bytes are made by a call".into());
			}
			steps.push(Step::Call(data.terminator()));
		}
	};
	let Rvalue::Repeat(byte, _) = made else {
		return Err("its bytes are not made from an array of one byte".into());
	};
	if !matches!(reader.operand(byte), Sym::Const(b) if b < 0x80) {
		return Err("its bytes are not made from an array of an ASCII byte".into());
	}
	// Where the bytes written so far end, and the `&mut`s to `buf`: each local holding one, and
	// the range of it, which `index_mut` made, or none for all of it.
	let mut end = Sym::Const(0);
	let mut borrows: Vec<(Local, Option<(Sym, Sym)>)> = Vec::new();
	let through =
		|borrows: &[(Local, Option<(Sym, Sym)>)], local: Local| borrows.iter().find(|b| b.0 == local).cloned();
	for step in steps.into_iter().rev() {
		match step {
			Step::Stmt(stmt) => {
				let StatementKind::Assign(a) = &stmt.kind else { continue };
				let (place, rvalue) = &**a;
				// A `&mut` to `buf`, or a reborrow of one.
				if let Rvalue::Ref(_, BorrowKind::Mut { .. }, p) = rvalue {
					if p.local == buf && p.projection.is_empty() {
						borrows.push((place.local, None));
						continue;
					}
					if let Some((_, range)) = through(&borrows, p.local)
						&& matches!(p.projection.as_slice(), [ProjectionElem::Deref])
					{
						borrows.push((place.local, range));
						continue;
					}
				}
				// Any other `&mut` into it, or a `&mut` to it moved, copied, or cast elsewhere,
				// could write it unseen.
				let mut tracked: Vec<Local> = borrows.iter().map(|b| b.0).collect();
				tracked.push(buf);
				let mut aliased = Aliased {
					buf,
					tracked: &tracked,
					found: false,
				};
				mir::visit::Visitor::visit_rvalue(&mut aliased, rvalue, mir::Location::START);
				if aliased.found || through(&borrows, place.local).is_some() {
					return Err("its bytes are written through a reference the translation cannot follow".into());
				}
				if place.local != buf {
					continue;
				}
				let [ProjectionElem::Index(i)] = place.projection.as_slice() else {
					return Err("its bytes are written other than by index".into());
				};
				let ascii =
					matches!(rvalue, Rvalue::Use(op, _) if matches!(reader.operand(op), Sym::Const(b) if b < 0x80));
				if !ascii {
					return Err("a byte other than an ASCII one is stored in it".into());
				}
				// Its bounds check passed, so the byte is inside the array.
				let i = reader.local(*i);
				if !i.stable() || i != end {
					return Err("a byte is stored other than where the last write ended".into());
				}
				end = Sym::Add(Box::new(end), Box::new(Sym::Const(1)));
			}
			Step::Call(term) => {
				let TerminatorKind::Call {
					func,
					args,
					destination,
					..
				} = &term.kind
				else {
					unreachable!("a call")
				};
				let borrowed: Vec<_> = args
					.iter()
					.map(|a| match &a.node {
						Operand::Copy(p) | Operand::Move(p) if p.projection.is_empty() => through(&borrows, p.local),
						_ => None,
					})
					.collect();
				if borrowed.iter().all(Option::is_none) {
					continue;
				}
				let ty::FnDef(callee, gargs) = *func.ty(body, tcx).kind() else {
					return Err("its bytes are passed to a call the translation cannot follow".into());
				};
				let resolved = ty::Instance::try_resolve(tcx, reader.env, callee, gargs.skip_binder())
					.ok()
					.flatten()
					.map_or(callee, |i| i.def_id());
				match (call_kind(tcx, resolved), borrowed.as_slice()) {
					// `&mut buf[range]`, checked against the array's length if it returns.
					(Some(CallKind::ArrayIndexMut), [Some((_, None)), None]) => {
						let range = reader.operand(&args[1].node);
						let Sym::Range(start, stop) = range.clone() else {
							return Err("its bytes are written through a range the translation cannot follow".into());
						};
						if !range.stable() {
							return Err("its bytes are written through a range the translation cannot follow".into());
						}
						borrows.push((destination.local, Some((*start, *stop))));
					}
					// A whole `str` copied into a range, whose length it must be if it returns.
					(Some(CallKind::CopyFromSlice), [Some((_, Some((start, stop)))), None]) => {
						if !matches!(reader.operand(&args[1].node), Sym::Bytes(_)) {
							return Err("bytes other than a `str`'s are copied into it".into());
						}
						if *start != end {
							return Err("a `str` is copied in other than where the last write ended".into());
						}
						end = stop.clone();
					}
					_ => return Err("its bytes are passed to a call the translation cannot follow".into()),
				}
			}
		}
	}
	let len = match len {
		Sym::Cast(l) => &**l,
		l => l,
	};
	match len.stable() && *len == end {
		true => Ok(()),
		false => Err("its length is not where the last write ended".into()),
	}
}
