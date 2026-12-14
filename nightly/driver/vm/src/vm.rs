//! Resolve calls and reject unsupported MIR across the selected graph before any test runs.

mod format;
mod slice;
use slice::Operation;
use std::collections::{HashMap, HashSet};

use rustc_abi::VariantIdx;
use rustc_middle::mir::interpret::{GlobalAlloc, Scalar, alloc_range};
use rustc_middle::mir::{self, Body, Operand, Place, ProjectionElem, Rvalue, StatementKind as S, TerminatorKind as T};
use rustc_middle::ty::{self, Instance, TyCtxt, TypingEnv};
use rustc_span::{Span, sym};

use crate::Mode;
use crate::arena::{Address, Arena, Slice, Trap};
use crate::compiler::Test;

type Graph<'tcx> = HashMap<Instance<'tcx>, Function<'tcx>>;

struct Function<'tcx> {
	body: std::rc::Rc<Body<'tcx>>,
	calls: HashMap<mir::BasicBlock, Call<'tcx>>,
}

#[derive(Clone)]
enum Call<'tcx> {
	Function(Instance<'tcx>),
	Format(format::Op),
	Panic,
	ColdPath,
	VecNew,
	Literal,
	Pop,
	Push,
	Slice,
	Len,
	Drop,
	Replace,
	ArrayIter,
	ArrayNext,
	Unwrap(u32),
	Invoke {
		receiver: ty::Ty<'tcx>,
		target: Option<Instance<'tcx>>,
		owned: bool,
	},
	Indirect,
	ToBeBytes(usize),
	FromBeBytes,
	Extend,
	Truncate(ty::Ty<'tcx>),
	SliceOp(Operation),
	Max,
	Min,
	SaturatingAdd(u32),
	LeadingOnes(u32),
	RangeNext,
	Identity,
	SeqEq {
		ne: Option<Instance<'tcx>>,
		negate: bool,
	},
	SliceIter,
	SliceNext,
	ToVec,
	Concat,
}

fn shim<'tcx>(tcx: TyCtxt<'tcx>, id: rustc_span::def_id::DefId, args: ty::GenericArgs<'tcx>) -> Option<Call<'tcx>> {
	if id.is_local() {
		return None;
	}
	// This branch hint has an empty reference implementation in core.
	if tcx.intrinsic(id).is_some_and(|i| i.name.as_str() == "cold_path") {
		return Some(Call::ColdPath);
	}
	let path = tcx.def_path_str(id);
	if tcx.crate_name(id.krate).as_str() == "core" {
		if path.starts_with("core::panicking::") {
			return Some(Call::Panic);
		}
		if tcx.is_diagnostic_item(sym::mem_drop, id) {
			return Some(Call::Drop);
		}
		if tcx.is_diagnostic_item(rustc_span::Symbol::intern("mem_replace"), id) {
			return Some(Call::Replace);
		}
	}
	let name = tcx.item_name(id);
	if let Some(tr) = tcx.trait_of_assoc(id) {
		let owner = args.types().next()?;
		let vec = matches!(owner.kind(),ty::Adt(adt,_) if tcx.is_diagnostic_item(sym::Vec,adt.did()));
		let range = matches!(owner.kind(),ty::Adt(adt,params) if Some(adt.did()) == tcx.lang_items().range_struct() && matches!(params.type_at(0).kind(),ty::Uint(_)));
		if tcx.crate_name(tr.krate).as_str() == "core" {
			let element = |ty: ty::Ty<'tcx>| match *ty.peel_refs().kind() {
				ty::Array(t, _) | ty::Slice(t) => Some(t),
				ty::Adt(adt, args) if tcx.is_diagnostic_item(sym::Vec, adt.did()) => Some(args.type_at(0)),
				_ => None,
			};
			let borrowed = matches!(owner.kind(), ty::Ref(_, inner, _) if !inner.is_ref() && element(*inner).is_some());
			let slice_iter = matches!(owner.kind(),ty::Adt(adt,_) if tcx.crate_name(adt.did().krate).as_str()=="core" && matches!(tcx.item_name(adt.did()).as_str(),"Iter" | "IterMut") && tcx.def_path_str(adt.did()).contains("slice::"));
			if tcx.is_diagnostic_item(sym::PartialEq, tr)
				&& matches!(name.as_str(), "eq" | "ne")
				&& let Some(left) = element(owner)
				&& let Some(right) = element(args.type_at(1))
			{
				// Generic slice equality short-circuits on the first element's `ne`.
				let ne = if left == tcx.types.u8 && right == tcx.types.u8 {
					None
				} else {
					let method = tcx
						.associated_items(tr)
						.in_definition_order()
						.find(|item| tcx.item_name(item.def_id).as_str() == "ne")?;
					let params = tcx.mk_args(&[left.into(), right.into()]);
					Some(Instance::try_resolve(tcx, TypingEnv::fully_monomorphized(), method.def_id, params).ok()??)
				};
				return Some(Call::SeqEq {
					ne,
					negate: name.as_str() == "ne",
				});
			}
			match (tcx.item_name(tr).as_str(), name.as_str()) {
				("Deref" | "DerefMut", "deref" | "deref_mut")
					if vec
						|| matches!(owner.kind(), ty::Adt(adt,_) if tcx.lang_items().string() == Some(adt.did())) =>
				{
					return Some(Call::Slice);
				}
				("Index" | "IndexMut", "index" | "index_mut")
					if vec || matches!(owner.kind(), ty::Slice(_) | ty::Array(..)) =>
				{
					return Some(Call::SliceOp(Operation::Index(slice::Bounds::new(
						tcx,
						args.type_at(1),
					)?)));
				}
				("Ord", "max") if matches!(owner.kind(), ty::Uint(_)) => return Some(Call::Max),
				("Ord", "min") if matches!(owner.kind(), ty::Uint(_)) => return Some(Call::Min),
				("IntoIterator", "into_iter") if borrowed => return Some(Call::SliceIter),
				("Iterator", "next") if slice_iter => return Some(Call::SliceNext),
				("Iterator", "next") if range => return Some(Call::RangeNext),
				("IntoIterator", "into_iter") if range => return Some(Call::Identity),
				_ => (),
			}
		}
		if tcx.is_diagnostic_item(sym::IntoIterator, tr) && owner.is_array() && name.as_str() == "into_iter" {
			return Some(Call::ArrayIter);
		}
		if tcx.is_diagnostic_item(sym::Iterator, tr)
			&& name.as_str() == "next"
			&& let ty::Adt(adt, _) = *args.type_at(0).kind()
			&& tcx.is_diagnostic_item(rustc_span::Symbol::intern("ArrayIntoIter"), adt.did())
		{
			return Some(Call::ArrayNext);
		}
	}
	let imp = tcx.inherent_impl_of_assoc(id)?;
	let owner = tcx.type_of(imp).instantiate_identity().skip_norm_wip();
	if owner.is_str() && name.as_str() == "as_bytes" {
		return Some(Call::Identity);
	}
	if matches!(owner.kind(), ty::Slice(_)) {
		return Some(Call::SliceOp(match name.as_str() {
			"to_vec" if tcx.type_is_copy_modulo_regions(TypingEnv::fully_monomorphized(), args.type_at(0)) => {
				return Some(Call::ToVec);
			}
			"concat"
				if matches!(args.type_at(0).kind(), ty::Array(..) | ty::Slice(_) | ty::Ref(..))
					&& tcx.type_is_copy_modulo_regions(TypingEnv::fully_monomorphized(), args.type_at(1)) =>
			{
				return Some(Call::Concat);
			}
			"iter" | "iter_mut" => return Some(Call::SliceIter),
			"len" => Operation::Len,
			"is_empty" => Operation::Empty,
			"split_first" => Operation::First,
			"split_at" => Operation::SplitAt(false),
			"split_at_checked" => Operation::SplitAt(true),
			"split_first_chunk" => Operation::Chunk(args.consts().next()?.try_to_target_usize(tcx)? as usize),
			"copy_from_slice" => Operation::Copy,
			"copy_within" => Operation::Within(slice::Bounds::new(tcx, args.types().last()?)?),
			_ => return None,
		}));
	}
	if owner.is_integral() {
		let width = tcx
			.layout_of(TypingEnv::fully_monomorphized().as_query_input(owner))
			.ok()?
			.size
			.bits() as u32;
		return match name.as_str() {
			"to_be_bytes" => Some(Call::ToBeBytes(
				tcx.layout_of(TypingEnv::fully_monomorphized().as_query_input(owner))
					.ok()?
					.size
					.bytes_usize(),
			)),
			"from_be_bytes" => Some(Call::FromBeBytes),
			"leading_ones" => Some(Call::LeadingOnes(width)),
			"saturating_add" if !owner.is_signed() => Some(Call::SaturatingAdd(width)),
			_ => None,
		};
	}
	let ty::Adt(adt, _) = *owner.kind() else {
		return None;
	};
	if tcx.is_diagnostic_item(sym::Result, adt.did()) || tcx.is_diagnostic_item(sym::Option, adt.did()) {
		return match name.as_str() {
			"unwrap" | "expect" => Some(Call::Unwrap(u32::from(tcx.is_diagnostic_item(sym::Option, adt.did())))),
			_ => None,
		};
	}
	if !tcx.is_diagnostic_item(sym::Vec, adt.did()) {
		return None;
	}
	match tcx.item_name(id).as_str() {
		"new" => Some(Call::VecNew),
		"push" => Some(Call::Push),
		"pop" => Some(Call::Pop),
		"extend_from_slice" => Some(Call::Extend),
		"truncate" => Some(Call::Truncate(args.type_at(0))),
		"as_slice" => Some(Call::Slice),
		"len" => Some(Call::Len),
		_ => None,
	}
}

fn callable<'tcx>(tcx: TyCtxt<'tcx>, ty: ty::Ty<'tcx>) -> Option<Option<Instance<'tcx>>> {
	let instance = match *ty.kind() {
		ty::FnPtr(..) => return Some(None),
		ty::FnDef(id, args) if tcx.fn_sig(id).skip_binder().skip_binder().abi().is_rustic_abi() => {
			Instance::try_resolve(tcx, TypingEnv::fully_monomorphized(), id, args.no_bound_vars()?).ok()??
		}
		ty::Closure(id, args) => Instance::new_raw(id, args),
		_ => return None,
	};
	(matches!(instance.def, ty::InstanceKind::Item(_)) && tcx.is_mir_available(instance.def_id()))
		.then_some(Some(instance))
}

fn raw_deref<'tcx>(tcx: TyCtxt<'tcx>, body: &Body<'tcx>) -> Option<Span> {
	use mir::visit::{PlaceContext, Visitor};
	struct Check<'a, 'tcx> {
		tcx: TyCtxt<'tcx>,
		body: &'a Body<'tcx>,
		span: Option<Span>,
	}
	impl<'tcx> Visitor<'tcx> for Check<'_, 'tcx> {
		fn visit_place(&mut self, place: &Place<'tcx>, _: PlaceContext, at: mir::Location) {
			if place.iter_projections().any(|(base, projection)| {
				projection == ProjectionElem::Deref && base.ty(&self.body.local_decls, self.tcx).ty.is_raw_ptr()
			}) {
				self.span = Some(self.body.source_info(at).span);
			}
		}
	}
	let mut check = Check { tcx, body, span: None };
	check.visit_body(body);
	check.span
}

pub fn evaluate(tcx: TyCtxt<'_>, tests: &[Test], mode: Mode) -> bool {
	let mut graph = Graph::new();
	let mut drops = HashSet::new();
	let mut pointers = HashMap::new();
	let mut targets = Vec::new();
	let mut methods = Vec::new();
	let mut pending: Vec<_> = tests.iter().map(|t| Instance::mono(tcx, t.id.to_def_id())).collect();
	let mut parents: HashMap<_, Option<(Instance<'_>, Span)>> = pending.iter().map(|&root| (root, None)).collect();
	while let Some(instance) = pending.pop() {
		if graph.contains_key(&instance) {
			continue;
		}
		macro_rules! reject {
			($span:expr, $msg:expr $(,)?) => {{
				let mut chain = vec![instance.to_string()];
				let mut child = instance;
				let mut local = None;
				while let Some(&Some((parent, site))) = parents.get(&child) {
					chain.push(parent.to_string());
					if local.is_none() && parent.def_id().is_local() {
						local = Some(site);
					}
					child = parent;
				}
				chain.reverse();
				let mut diag = tcx.dcx().struct_span_err($span, $msg);
				diag.note(chain.join(" -> "));
				if let Some(site) = local {
					diag.span_note(site, "called here");
				}
				diag.emit();
				false
			}};
		}
		let mut enqueue = |callee, span| {
			if let std::collections::hash_map::Entry::Vacant(entry) = parents.entry(callee) {
				entry.insert(Some((instance, span)));
				pending.push(callee);
			}
		};
		let mut body = body(tcx, instance, mode);
		if let Err(span) = rust2_driver::normalize_vec_literals(tcx, &mut body) {
			return reject!(span, "unrecognized vector literal");
		}
		if let Err(span) = crate::tracing::intercept(tcx, &mut body) {
			return reject!(span, "tracing event with no unique continuation");
		}
		if let Some(span) = raw_deref(tcx, &body) {
			return reject!(span, "raw pointer dereference");
		}
		let mut calls = HashMap::new();
		// A destructor can be reached solely through an aggregate, including
		// a vector element with no local of its own.
		let mut types: Vec<_> = body.local_decls.iter().map(|d| (d.ty, d.source_info.span)).collect();
		while let Some((ty, span)) = types.pop() {
			if !drops.insert(ty) || !ty.needs_drop(tcx, TypingEnv::fully_monomorphized()) {
				continue;
			}
			let mut visit = |inner| types.push((inner, span));
			match *ty.kind() {
				ty::Array(element, _) => visit(element),
				ty::Tuple(fields) => fields.iter().for_each(visit),
				ty::Closure(_, args) => args.as_closure().upvar_tys().iter().for_each(visit),
				ty::Adt(adt, args)
					if tcx.is_diagnostic_item(sym::Vec, adt.did())
						|| tcx.is_diagnostic_item(rustc_span::Symbol::intern("ArrayIntoIter"), adt.did()) =>
				{
					visit(args.type_at(0))
				}
				ty::Adt(adt, args) if !adt.is_union() => {
					if adt.did().is_local()
						&& let Some(dtor) = adt.destructor(tcx)
					{
						enqueue(Instance::new_raw(dtor.did, args), span);
					}
					for field in adt.all_fields() {
						visit(tcx.normalize_erasing_regions(TypingEnv::fully_monomorphized(), field.ty(tcx, args)));
					}
				}
				_ => {}
			}
		}
		for (block, data) in body.basic_blocks.iter_enumerated() {
			for statement in &data.statements {
				match &statement.kind {
					S::Assign(pair) => match &pair.1 {
						Rvalue::Cast(
							mir::CastKind::PointerCoercion(
								ty::adjustment::PointerCoercion::ReifyFnPointer(_)
								| ty::adjustment::PointerCoercion::ClosureFnPointer(_),
								_,
							),
							op,
							_,
						) => {
							let ty = op.ty(&body, tcx);
							let Some(Some(target)) = callable(tcx, ty) else {
								return reject!(statement.source_info.span, format!("unsupported pointer target {ty}"));
							};
							enqueue(target, statement.source_info.span);
							pointers.entry(ty).or_insert_with(|| {
								let index = targets.len();
								targets.push((ty, target));
								index
							});
						}
						Rvalue::Aggregate(kind, _) if matches!(**kind, mir::AggregateKind::RawPtr(..)) => {
							return reject!(statement.source_info.span, "raw pointer construction");
						}
						Rvalue::BinaryOp(_, pair) if pair.0.ty(&body, tcx).is_raw_ptr() => {
							return reject!(statement.source_info.span, "raw pointer operation");
						}
						Rvalue::Cast(
							mir::CastKind::PointerCoercion(ty::adjustment::PointerCoercion::Unsize, _),
							op,
							target,
						) if op.ty(&body, tcx).peel_refs().is_array() && target.peel_refs().is_slice() => (),
						Rvalue::Use(..)
						| Rvalue::RawPtr(mir::RawPtrKind::FakeForPtrMetadata, _)
						| Rvalue::Ref(..)
						| Rvalue::CopyForDeref(..)
						| Rvalue::BinaryOp(..)
						| Rvalue::UnaryOp(..)
						| Rvalue::Aggregate(..)
						| Rvalue::Discriminant(_)
						| Rvalue::Cast(mir::CastKind::IntToInt, ..)
						| Rvalue::Repeat(..) => (),
						other => {
							return reject!(statement.source_info.span, format!("unsupported rvalue {other:?}"));
						}
					},
					S::StorageLive(_)
					| S::StorageDead(_)
					| S::FakeRead(_)
					| S::Nop
					| S::PlaceMention(_)
					| S::AscribeUserType(..)
					| S::ConstEvalCounter
					| S::BackwardIncompatibleDropHint { .. } => (),
					other => {
						return reject!(statement.source_info.span, format!("unsupported statement {other:?}"),);
					}
				}
			}
			let term = data.terminator();
			let span = term.source_info.span;
			match &term.kind {
				T::Call {
					func, args: operands, ..
				} => {
					if let ty::FnPtr(_, header) = *func.ty(&body, tcx).kind() {
						if !header.abi().is_rustic_abi() {
							return reject!(span, "foreign ABI call");
						}
						calls.insert(block, Call::Indirect);
						continue;
					}
					let ty::FnDef(id, signature) = *func.ty(&body, tcx).kind() else {
						return reject!(span, "indirect call");
					};
					let Some(args) = signature.no_bound_vars() else {
						return reject!(span, "higher-ranked function");
					};
					if !tcx.fn_sig(id).skip_binder().skip_binder().abi().is_rustic_abi() {
						return reject!(span, "foreign ABI call");
					}
					let path = tcx.def_path_str(id);
					let call = if tcx
						.is_diagnostic_item(rustc_span::Symbol::intern("box_assume_init_into_vec_unsafe"), id)
					{
						Call::Literal
					} else if let Some(tr) = tcx.trait_of_assoc(id)
						&& tcx.is_fn_trait(tr)
					{
						let receiver = args.type_at(0);
						let target = match callable(tcx, receiver.peel_refs()) {
							Some(target) => target,
							None => return reject!(span, format!("unsupported callable {receiver}")),
						};
						if let Some(callee) = target {
							enqueue(callee, span);
						}
						Call::Invoke {
							receiver,
							target,
							owned: Some(tr) == tcx.lang_items().fn_once_trait(),
						}
					} else if let Some(op) =
						match format::resolve(tcx, &body, id, args, operands, &mut methods, |callee| {
							enqueue(callee, span)
						}) {
							Ok(op) => op,
							Err(reason) => return reject!(span, reason),
						} {
						op
					} else if let Some(shim) = shim(tcx, id, args) {
						shim
					} else {
						let Ok(Some(callee)) = Instance::try_resolve(tcx, TypingEnv::fully_monomorphized(), id, args)
						else {
							return reject!(span, format!("unresolved call {path}"));
						};
						if !matches!(callee.def, ty::InstanceKind::Item(_)) || !tcx.is_mir_available(callee.def_id()) {
							return reject!(span, format!("unsupported call {path}"));
						}
						enqueue(callee, span);
						Call::Function(callee)
					};
					if let Call::SeqEq { ne: Some(callee), .. } = call {
						enqueue(callee, span);
					}
					calls.insert(block, call);
				}
				T::Drop { .. }
				| T::Goto { .. }
				| T::SwitchInt { .. }
				| T::Return
				| T::Unreachable
				| T::Assert { .. }
				| T::FalseEdge { .. }
				| T::FalseUnwind { .. }
				| T::UnwindResume
				| T::UnwindTerminate { .. } => (),
				T::InlineAsm { .. } => return reject!(span, "inline assembly"),
				other => return reject!(span, format!("unsupported terminator {other:?}")),
			}
		}
		graph.insert(
			instance,
			Function {
				body: std::rc::Rc::new(body),
				calls,
			},
		);
	}
	if mode == Mode::Check {
		return true;
	}
	let mut machine = Machine {
		tcx,
		graph,
		pointers,
		targets,
		methods,
		arena: Arena::new(),
		span: rustc_span::DUMMY_SP,
	};
	for test in tests {
		let instance = Instance::mono(tcx, test.id.to_def_id());
		match machine.call(instance, vec![]) {
			Ok(_) if !test.panic => (),
			Err(Failure::Panic) if test.panic => (),
			Ok(_) => return refuse(tcx, tcx.def_span(test.id), format!("{} did not panic", test.name)),
			Err(Failure::Trap(trap)) => return refuse(tcx, machine.span, format!("{}: {trap:?}", test.name)),
			Err(err) => return refuse(tcx, machine.span, format!("{}: {err:?}", test.name)),
		}
	}
	true
}

fn refuse(tcx: TyCtxt<'_>, span: Span, message: impl Into<String>) -> bool {
	tcx.dcx().span_err(span, message.into());
	false
}

fn body<'tcx>(tcx: TyCtxt<'tcx>, instance: Instance<'tcx>, mode: Mode) -> Body<'tcx> {
	let id = instance.def_id();
	// Promotion extends the lifetime of rvalue borrows. CTFE or opaque type inference
	// can already have consumed this body, in which case rustc owns its runtime MIR.
	let body = if matches!(mode, Mode::Yolo | Mode::Prove)
		&& let Some(local) = id.as_local()
		&& !tcx.is_constructor(id)
		&& let (promoted, _) = tcx.mir_promoted(local)
		&& !promoted.is_stolen()
	{
		promoted.borrow().clone()
	} else {
		tcx.instance_mir(instance.def).clone()
	};
	instance.instantiate_mir_and_normalize_erasing_regions(
		tcx,
		TypingEnv::fully_monomorphized(),
		ty::EarlyBinder::bind(tcx, body),
	)
}

#[derive(Debug)]
enum Failure {
	Panic,
	DoublePanic,
	Trap(Trap),
	InvalidMir,
}

impl From<Trap> for Failure {
	fn from(value: Trap) -> Self {
		Self::Trap(value)
	}
}

type Result<T> = std::result::Result<T, Failure>;

#[derive(Clone, Debug)]
enum Value {
	Writer(String),
	Argument(usize, Address),
	Arguments(std::rc::Rc<[format::Piece]>, Vec<Value>),
	Utf8Error(std::string::FromUtf8Error),
	FnPtr(usize),
	Bits(u128),
	Ref(Address),
	Fields(Vec<Address>),
	Vector(Vec<Address>),
	Enum(VariantIdx, Vec<Address>),
	ArrayIter(std::collections::VecDeque<Address>),
	SliceIter(Slice),
	Slice(Slice),
}

struct Machine<'tcx> {
	tcx: TyCtxt<'tcx>,
	graph: Graph<'tcx>,
	pointers: HashMap<ty::Ty<'tcx>, usize>,
	targets: Vec<(ty::Ty<'tcx>, Instance<'tcx>)>,
	methods: Vec<format::Method<'tcx>>,
	arena: Arena<Value>,
	span: Span,
}

impl Value {
	fn bits(self) -> Result<u128> {
		match self {
			Self::Bits(n) => Ok(n),
			_ => Err(Failure::InvalidMir),
		}
	}
}

impl<'tcx> Machine<'tcx> {
	fn place(&self, locals: &[Address], place: Place<'tcx>) -> Result<Address> {
		let mut at = locals[place.local.as_usize()];
		let mut view = None;
		for projection in place.projection {
			at = match (projection, self.arena.read(at)?) {
				(ProjectionElem::Deref, Value::Ref(target)) => *target,
				(ProjectionElem::Deref, Value::Slice(slice)) => {
					self.arena.resolve(*slice)?;
					view = Some(*slice);
					slice.owner
				}
				(ProjectionElem::Index(index), Value::Vector(fields) | Value::Fields(fields)) => {
					let i = self.arena.read(locals[index.as_usize()])?.clone().bits()? as usize;
					let start = view.take().map_or(0, |s| s.start);
					*fields.get(start + i).ok_or(Failure::Panic)?
				}
				(
					ProjectionElem::ConstantIndex { offset, from_end, .. },
					Value::Vector(fields) | Value::Fields(fields),
				) => {
					let (start, len) = view.take().map_or((0, fields.len()), |s| (s.start, s.len));
					let index = if from_end {
						len.checked_sub(offset as usize).ok_or(Failure::Panic)?
					} else {
						offset as usize
					};
					*fields.get(start + index).ok_or(Failure::Panic)?
				}
				(ProjectionElem::Field(field, _), Value::Fields(fields) | Value::Enum(_, fields)) => {
					*fields.get(field.as_usize()).ok_or(Failure::InvalidMir)?
				}
				(ProjectionElem::Downcast(_, expected), Value::Enum(actual, _)) if expected != *actual => {
					return Err(Trap::UseAfterMove.into());
				}
				(ProjectionElem::Downcast(..), _) => at,
				_ => return Err(Failure::InvalidMir),
			};
		}
		Ok(at)
	}

	fn copy(&mut self, at: Address) -> Result<Value> {
		match self.arena.read(at)?.clone() {
			Value::Enum(variant, fields) => {
				let mut copied = Vec::new();
				for field in fields {
					let value = self.copy(field)?;
					copied.push(self.arena.alloc(Some(value)));
				}
				Ok(Value::Enum(variant, copied))
			}
			Value::Fields(fields) => {
				let values = fields
					.into_iter()
					.map(|field| self.copy(field))
					.collect::<Result<_>>()?;
				Ok(self.fields(values))
			}
			value => Ok(value),
		}
	}

	fn release(&mut self, at: Address) -> Result<()> {
		if let Some(Value::Fields(fields) | Value::Vector(fields) | Value::Enum(_, fields)) = self.arena.end(at)? {
			for field in fields {
				self.release(field)?;
			}
		}
		Ok(())
	}

	fn operand(&mut self, locals: &[Address], op: &Operand<'tcx>) -> Result<Value> {
		match op {
			Operand::Copy(place) => self.copy(self.place(locals, *place)?),
			Operand::Move(place) => Ok(self.arena.take(self.place(locals, *place)?)?),
			Operand::RuntimeChecks(flag) => Ok(Value::Bits(flag.value(self.tcx.sess).into())),
			Operand::Constant(c) if c.const_.ty().is_unit() || matches!(c.const_.ty().kind(), ty::FnDef(..)) => {
				Ok(Value::Fields(Vec::new()))
			}
			Operand::Constant(c) => {
				let val = c
					.const_
					.eval(self.tcx, TypingEnv::fully_monomorphized(), c.span)
					.map_err(|_| Failure::InvalidMir)?;
				self.constant(val, c.const_.ty())
			}
		}
	}

	fn constant(&mut self, val: mir::ConstValue, ty: ty::Ty<'tcx>) -> Result<Value> {
		use mir::ConstValue;
		let tcx = self.tcx;
		if matches!(ty.kind(), ty::Array(..) | ty::Adt(..) | ty::Tuple(_)) {
			// Let rustc decode layout, niches and field order for promoted aggregates.
			let data = tcx
				.try_destructure_mir_constant_for_user_output(val, ty)
				.ok_or(Failure::InvalidMir)?;
			let mut fields = Vec::with_capacity(data.fields.len());
			for &(value, field_ty) in data.fields {
				let field = self.constant(value, field_ty)?;
				fields.push(self.arena.alloc(Some(field)));
			}
			return Ok(match (ty.kind(), data.variant) {
				(ty::Adt(adt, _), Some(variant)) if adt.is_enum() => Value::Enum(variant, fields),
				_ => Value::Fields(fields),
			});
		}
		if let ConstValue::Slice { .. } = val
			&& matches!(ty.peel_refs().kind(), ty::Str | ty::Slice(_))
		{
			let bytes = val
				.try_get_slice_bytes_for_diagnostics(tcx)
				.ok_or(Failure::InvalidMir)?;
			let array = self.fields(bytes.iter().map(|&n| Value::Bits(n.into())).collect());
			let at = self.arena.alloc(Some(array));
			return Ok(Value::Slice(self.arena.slice(at, 0, bytes.len())?));
		}
		let layout = tcx
			.layout_of(TypingEnv::fully_monomorphized().as_query_input(ty))
			.map_err(|_| Failure::InvalidMir)?;
		if layout.is_zst() {
			return Ok(Value::Fields(Vec::new()));
		}
		let scalar = match val {
			ConstValue::Scalar(scalar) => scalar,
			ConstValue::Indirect { alloc_id, offset } if layout.size.bytes() <= 16 => {
				let GlobalAlloc::Memory(memory) = tcx.global_alloc(alloc_id) else {
					return Err(Failure::InvalidMir);
				};
				memory
					.inner()
					.read_scalar(&tcx, alloc_range(offset, layout.size), ty.is_ref())
					.map_err(|_| Failure::InvalidMir)?
			}
			_ => return Err(Failure::InvalidMir),
		};
		match (scalar, *ty.kind()) {
			(Scalar::Ptr(ptr, _), ty::Ref(_, inner, _)) => {
				let (prov, offset) = ptr.prov_and_relative_offset();
				let value = self.constant(
					ConstValue::Indirect {
						alloc_id: prov.alloc_id(),
						offset,
					},
					inner,
				)?;
				Ok(Value::Ref(self.arena.alloc(Some(value))))
			}
			(Scalar::Int(bits), _) => Ok(Value::Bits(bits.to_bits(layout.size))),
			_ => Err(Failure::InvalidMir),
		}
	}

	fn fields(&mut self, values: Vec<Value>) -> Value {
		Value::Fields(values.into_iter().map(|value| self.arena.alloc(Some(value))).collect())
	}

	fn rvalue(&mut self, locals: &[Address], rv: &Rvalue<'tcx>, body: &Body<'tcx>) -> Result<Value> {
		match rv {
			Rvalue::Use(op, _) => self.operand(locals, op),
			Rvalue::Cast(
				mir::CastKind::PointerCoercion(
					ty::adjustment::PointerCoercion::ReifyFnPointer(_)
					| ty::adjustment::PointerCoercion::ClosureFnPointer(_),
					_,
				),
				op,
				_,
			) => {
				self.operand(locals, op)?;
				Ok(Value::FnPtr(self.pointers[&op.ty(body, self.tcx)]))
			}
			Rvalue::Ref(_, _, p) | Rvalue::RawPtr(mir::RawPtrKind::FakeForPtrMetadata, p) => {
				if let Some((base, ProjectionElem::Deref)) = p.as_ref().last_projection()
					&& let Value::Slice(slice) = self.arena.read(self.place(locals, base.to_place(self.tcx))?)?
				{
					self.arena.resolve(*slice)?;
					return Ok(Value::Slice(*slice));
				}
				Ok(Value::Ref(self.place(locals, *p)?))
			}
			Rvalue::CopyForDeref(p) => Ok(self.arena.read(self.place(locals, *p)?)?.clone()),
			Rvalue::Discriminant(place) => {
				let at = self.place(locals, *place)?;
				let Value::Enum(variant, _) = self.arena.read(at)? else {
					return Err(Failure::InvalidMir);
				};
				let ty::Adt(adt, _) = *place.ty(body, self.tcx).ty.kind() else {
					return Err(Failure::InvalidMir);
				};
				Ok(Value::Bits(adt.discriminant_for_variant(self.tcx, *variant).val))
			}
			Rvalue::Cast(mir::CastKind::IntToInt, op, target) => {
				let source = op.ty(body, self.tcx);
				let mut bits = self.operand(locals, op)?.bits()?;
				if source.is_signed() {
					let shift = 128 - self.width(source)?;
					bits = ((bits << shift) as i128 >> shift) as u128;
				}
				Ok(Value::Bits(bits & mask(self.width(*target)?)))
			}
			Rvalue::Cast(mir::CastKind::PointerCoercion(ty::adjustment::PointerCoercion::Unsize, _), op, _) => {
				let Value::Ref(owner) = self.operand(locals, op)? else {
					return Err(Failure::InvalidMir);
				};
				let Value::Fields(fields) = self.arena.read(owner)? else {
					return Err(Failure::InvalidMir);
				};
				Ok(Value::Slice(self.arena.slice(owner, 0, fields.len())?))
			}
			Rvalue::Repeat(op, count) => {
				let value = self.operand(locals, op)?;
				let at = self.arena.alloc(Some(value));
				let len = count.try_to_target_usize(self.tcx).ok_or(Failure::InvalidMir)?;
				let values = (0..len).map(|_| self.copy(at)).collect::<Result<_>>()?;
				self.release(at)?;
				Ok(self.fields(values))
			}
			Rvalue::Aggregate(kind, ops) => {
				let values: Vec<_> = ops.iter().map(|op| self.operand(locals, op)).collect::<Result<_>>()?;
				if let mir::AggregateKind::Adt(id, variant, ..) = **kind
					&& self.tcx.adt_def(id).is_enum()
				{
					return Ok(Value::Enum(
						variant,
						values.into_iter().map(|v| self.arena.alloc(Some(v))).collect(),
					));
				}
				Ok(self.fields(values))
			}
			Rvalue::BinaryOp(op, operands) => {
				let ty = operands.0.ty(body, self.tcx);
				let a = self.operand(locals, &operands.0)?.bits()?;
				let b = self.operand(locals, &operands.1)?.bits()?;
				self.binary(*op, ty, a, b)
			}
			Rvalue::UnaryOp(op, operand) => {
				let ty = operand.ty(body, self.tcx);
				let value = self.operand(locals, operand)?;
				if let (mir::UnOp::PtrMetadata, Value::Slice(slice)) = (op, &value) {
					self.arena.resolve(*slice)?;
					return Ok(Value::Bits(slice.len as u128));
				}
				let a = value.bits()?;
				let n = match op {
					mir::UnOp::Not => !a,
					mir::UnOp::Neg => a.wrapping_neg(),
					_ => return Err(Failure::InvalidMir),
				};
				Ok(Value::Bits(n & mask(self.width(ty)?)))
			}
			_ => Err(Failure::InvalidMir),
		}
	}

	fn width(&self, ty: ty::Ty<'tcx>) -> Result<u32> {
		if ty.is_bool() {
			return Ok(1);
		}
		let layout = self
			.tcx
			.layout_of(TypingEnv::fully_monomorphized().as_query_input(ty))
			.map_err(|_| Failure::InvalidMir)?;
		Ok(layout.size.bits() as u32)
	}

	fn binary(&mut self, op: mir::BinOp, ty: ty::Ty<'tcx>, a: u128, b: u128) -> Result<Value> {
		use mir::BinOp::*;
		let width = self.width(ty)?;
		let mask = mask(width);
		let signed = ty.is_signed();
		let extend = |n: u128| ((n << (128 - width)) as i128) >> (128 - width);
		let (x, y) = (extend(a), extend(b));
		let order = if signed { x.cmp(&y) } else { a.cmp(&b) };
		let shift = (b % u128::from(width)) as u32;
		let value = match op {
			Eq => (a == b) as u128,
			Ne => (a != b) as u128,
			Lt => order.is_lt() as u128,
			Le => order.is_le() as u128,
			Gt => order.is_gt() as u128,
			Ge => order.is_ge() as u128,
			BitAnd => a & b,
			BitOr => a | b,
			BitXor => a ^ b,
			Shl | ShlUnchecked => a << shift,
			Shr | ShrUnchecked if signed => (x >> shift) as u128,
			Shr | ShrUnchecked => a >> shift,
			Add | AddUnchecked => a.wrapping_add(b),
			Sub | SubUnchecked => a.wrapping_sub(b),
			Mul | MulUnchecked => a.wrapping_mul(b),
			Div if signed => x.checked_div(y).ok_or(Failure::Panic)? as u128,
			Rem if signed => x.checked_rem(y).ok_or(Failure::Panic)? as u128,
			Div => a.checked_div(b).ok_or(Failure::Panic)?,
			Rem => a.checked_rem(b).ok_or(Failure::Panic)?,
			AddWithOverflow | SubWithOverflow | MulWithOverflow => {
				let (n, overflow) = if signed {
					let (n, overflow) = match op {
						AddWithOverflow => x.overflowing_add(y),
						SubWithOverflow => x.overflowing_sub(y),
						_ => x.overflowing_mul(y),
					};
					(n as u128, overflow || extend(n as u128) != n)
				} else {
					let (n, overflow) = match op {
						AddWithOverflow => a.overflowing_add(b),
						SubWithOverflow => a.overflowing_sub(b),
						_ => a.overflowing_mul(b),
					};
					(n, overflow || n > mask)
				};
				return Ok(self.fields(vec![Value::Bits(n & mask), Value::Bits(overflow.into())]));
			}
			_ => return Err(Failure::InvalidMir),
		};
		Ok(Value::Bits(value & mask))
	}

	fn drop_place(&mut self, at: Address, ty: ty::Ty<'tcx>) -> Result<()> {
		if matches!(self.arena.read(at), Err(Trap::UseAfterMove)) {
			return Ok(());
		}
		let mut panic = None;
		if let ty::Adt(adt, args) = *ty.kind()
			&& adt.did().is_local()
			&& let Some(dtor) = adt.destructor(self.tcx)
		{
			match self.call(Instance::new_raw(dtor.did, args), vec![Value::Ref(at)]) {
				Err(Failure::Panic) => panic = Some(self.span),
				result => {
					result?;
				}
			}
		}
		match self.arena.take(at)? {
			Value::Fields(fields) => {
				for (i, field) in fields.into_iter().enumerate() {
					let field_ty = match *ty.kind() {
						ty::Tuple(types) => types[i],
						ty::Closure(_, args) => args.as_closure().upvar_tys()[i],
						ty::Adt(adt, args) if adt.is_struct() => self.tcx.normalize_erasing_regions(
							TypingEnv::fully_monomorphized(),
							adt.non_enum_variant().fields[rustc_abi::FieldIdx::from_usize(i)].ty(self.tcx, args),
						),
						ty::Array(element, _) => element,
						_ => return Err(Failure::InvalidMir),
					};
					self.drop_field(field, field_ty, &mut panic)?;
				}
			}
			Value::Enum(variant, fields) => {
				let ty::Adt(adt, args) = *ty.kind() else {
					return Err(Failure::InvalidMir);
				};
				for (field, def) in fields.into_iter().zip(adt.variant(variant).fields.iter()) {
					let ty = self
						.tcx
						.normalize_erasing_regions(TypingEnv::fully_monomorphized(), def.ty(self.tcx, args));
					self.drop_field(field, ty, &mut panic)?;
				}
			}
			Value::ArrayIter(items) => {
				let ty::Adt(_, args) = *ty.kind() else {
					return Err(Failure::InvalidMir);
				};
				for field in items {
					self.drop_field(field, args.type_at(0), &mut panic)?;
				}
			}
			Value::Vector(fields) => {
				let ty::Adt(adt, args) = *ty.kind() else {
					return Err(Failure::InvalidMir);
				};
				let element = if self.tcx.lang_items().string() == Some(adt.did()) {
					self.tcx.types.u8
				} else {
					args.type_at(0)
				};
				for field in fields {
					self.drop_field(field, element, &mut panic)?;
				}
			}
			_ => (),
		}
		if let Some(span) = panic {
			self.span = span;
			return Err(Failure::Panic);
		}
		Ok(())
	}

	// A panicking destructor still owes the remaining fields their drops.
	fn drop_field(&mut self, field: Address, ty: ty::Ty<'tcx>, panic: &mut Option<Span>) -> Result<()> {
		match self.drop_place(field, ty) {
			Err(Failure::Panic) if panic.is_some() => return Err(Failure::DoublePanic),
			Err(Failure::Panic) => *panic = Some(self.span),
			other => other?,
		}
		self.arena.end(field)?;
		Ok(())
	}

	fn indirect(&mut self, pointer: Value, args: Vec<Value>) -> Result<Value> {
		let Value::FnPtr(index) = pointer else {
			return Err(Failure::InvalidMir);
		};
		let (ty, target) = self.targets[index];
		self.invoke(ty, Some(target), true, Value::Fields(Vec::new()), args)
	}

	fn invoke(
		&mut self,
		receiver: ty::Ty<'tcx>,
		target: Option<Instance<'tcx>>,
		owned: bool,
		mut env: Value,
		mut args: Vec<Value>,
	) -> Result<Value> {
		let mut ty = receiver;
		let mut borrowed = !owned;
		while let ty::Ref(_, inner, _) = *ty.kind() {
			if borrowed {
				let Value::Ref(at) = env else {
					return Err(Failure::InvalidMir);
				};
				env = self.arena.read(at)?.clone();
			}
			borrowed = true;
			ty = inner;
		}
		let Some(target) = target else {
			if borrowed {
				let Value::Ref(at) = env else {
					return Err(Failure::InvalidMir);
				};
				env = self.arena.read(at)?.clone();
			}
			return self.indirect(env, args);
		};
		if let ty::Closure(_, params) = *ty.kind() {
			if !borrowed && params.as_closure().kind() != ty::ClosureKind::FnOnce {
				let at = self.arena.alloc(Some(env));
				args.insert(0, Value::Ref(at));
				let result = self.call(target, args)?;
				self.drop_place(at, ty)?;
				self.arena.end(at)?;
				return Ok(result);
			}
			args.insert(0, env);
		}
		self.call(target, args)
	}

	fn call(&mut self, instance: Instance<'tcx>, args: Vec<Value>) -> Result<Value> {
		let shared = self.graph.get(&instance).ok_or(Failure::InvalidMir)?.body.clone();
		let body = &*shared;
		let mut locals: Vec<_> = body.local_decls.iter().map(|_| self.arena.alloc(None)).collect();
		for (at, arg) in locals.iter().skip(1).zip(args) {
			self.arena.replace(*at, Some(arg))?;
		}
		let mut unwinding = None;
		let mut block = mir::START_BLOCK;
		loop {
			let data = &body.basic_blocks[block];
			for statement in &data.statements {
				self.span = statement.source_info.span;
				match &statement.kind {
					S::Assign(pair) => {
						let value = self.rvalue(&locals, &pair.1, body)?;
						let at = self.place(&locals, pair.0)?;
						self.arena.replace(at, Some(value))?;
					}
					S::StorageDead(local) | S::StorageLive(local) => {
						let at = &mut locals[local.as_usize()];
						self.release(*at)?;
						*at = self.arena.alloc(None);
					}
					_ => (),
				}
			}
			let term = data.terminator();
			self.span = term.source_info.span;
			if matches!(term.kind, T::Return | T::UnwindResume) {
				let result = if let Some(span) = unwinding {
					self.span = span;
					Err(Failure::Panic)
				} else if body.return_ty().is_unit() {
					Ok(Value::Fields(Vec::new()))
				} else {
					Ok(self.arena.take(locals[0])?)
				};
				for at in locals {
					self.release(at)?;
				}
				return result;
			}
			let next = self.terminator(instance, &locals, block, body);
			block = match next {
				Err(Failure::Panic) if unwinding.is_some() => return Err(Failure::DoublePanic),
				Err(Failure::Panic) => {
					if let Some(mir::UnwindAction::Cleanup(target)) = term.unwind() {
						unwinding = Some(self.span);
						*target
					} else {
						for at in locals {
							self.release(at)?;
						}
						return Err(Failure::Panic);
					}
				}
				other => other?,
			};
		}
	}

	fn terminator(
		&mut self,
		instance: Instance<'tcx>,
		locals: &[Address],
		block: mir::BasicBlock,
		body: &Body<'tcx>,
	) -> Result<mir::BasicBlock> {
		let term = body.basic_blocks[block].terminator();
		Ok(match &term.kind {
			T::Goto { target, .. }
			| T::FalseEdge {
				real_target: target, ..
			}
			| T::FalseUnwind {
				real_target: target, ..
			} => *target,
			T::SwitchInt { discr, targets } => targets.target_for_value(self.operand(locals, discr)?.bits()?),
			T::Assert {
				cond, expected, target, ..
			} => {
				if self.operand(locals, cond)?.bits()? != u128::from(*expected) {
					return Err(Failure::Panic);
				}
				*target
			}
			T::Drop { place, target, .. } => {
				let at = self.place(locals, *place)?;
				self.drop_place(at, place.ty(body, self.tcx).ty)?;
				*target
			}
			T::Call {
				func,
				args,
				destination,
				target,
				..
			} => {
				let call = self.graph[&instance].calls[&block].clone();
				if matches!(call, Call::Panic) {
					return Err(Failure::Panic);
				}
				let args = args
					.iter()
					.map(|arg| self.operand(locals, &arg.node))
					.collect::<Result<_>>()?;
				let result = match call {
					Call::Function(callee) => self.call(callee, args)?,
					Call::Format(op) => self.format_op(op, args)?,
					Call::Panic => return Err(Failure::Panic),
					Call::ColdPath => Value::Fields(vec![]),
					Call::VecNew => Value::Vector(Vec::new()),
					Call::Literal => {
						let Some(Value::Fields(fields)) = args.into_iter().next() else {
							return Err(Failure::InvalidMir);
						};
						Value::Vector(fields)
					}
					Call::Pop => {
						let [Value::Ref(at)] = args.as_slice() else {
							return Err(Failure::InvalidMir);
						};
						let Value::Vector(mut items) = self.arena.take(*at)? else {
							return Err(Failure::InvalidMir);
						};
						let item = items.pop();
						self.arena.replace(*at, Some(Value::Vector(items)))?;
						Value::Enum(
							VariantIdx::from_usize(usize::from(item.is_some())),
							item.into_iter().collect(),
						)
					}
					Call::SliceOp(op) => self.slice_op(op, &args)?,
					Call::SliceIter => Value::SliceIter(self.view(&args[0])?),
					Call::SliceNext => {
						let [Value::Ref(at)] = args.as_slice() else {
							return Err(Failure::InvalidMir);
						};
						let Value::SliceIter(mut slice) = self.arena.read(*at)?.clone() else {
							return Err(Failure::InvalidMir);
						};
						if let Some(&first) = self.elements(slice)?.first() {
							slice.start += 1;
							slice.len -= 1;
							self.arena.replace(*at, Some(Value::SliceIter(slice)))?;
							Value::Enum(
								VariantIdx::from_usize(1),
								vec![self.arena.alloc(Some(Value::Ref(first)))],
							)
						} else {
							Value::Enum(VariantIdx::from_usize(0), vec![])
						}
					}
					Call::SeqEq { ne, negate } => {
						let left = self.view(&args[0])?;
						let right = self.view(&args[1])?;
						let mut equal = left.len == right.len;
						if equal {
							for i in 0..left.len {
								let a = self.elements(left)?[i];
								let b = self.elements(right)?[i];
								let differs = if let Some(callee) = ne {
									self.call(callee, vec![Value::Ref(a), Value::Ref(b)])?.bits()? != 0
								} else {
									self.arena.read(a)?.clone().bits()? != self.arena.read(b)?.clone().bits()?
								};
								if differs {
									equal = false;
									break;
								}
							}
						}
						Value::Bits((equal != negate).into())
					}
					Call::ToVec | Call::Concat => {
						let mut source = self.elements(self.view(&args[0])?)?.to_vec();
						if matches!(call, Call::Concat) {
							let mut result = Vec::new();
							for part in source {
								result.extend_from_slice(self.elements(self.view(&Value::Ref(part))?)?);
							}
							source = result;
						}
						let mut values = Vec::with_capacity(source.len());
						for field in source {
							let value = self.copy(field)?;
							values.push(self.arena.alloc(Some(value)));
						}
						Value::Vector(values)
					}
					Call::Identity => args.into_iter().next().ok_or(Failure::InvalidMir)?,
					Call::RangeNext => {
						let [Value::Ref(at)] = args.as_slice() else {
							return Err(Failure::InvalidMir);
						};
						let Value::Fields(fields) = self.arena.read(*at)? else {
							return Err(Failure::InvalidMir);
						};
						let (lo, hi) = (fields[0], fields[1]);
						let start = self.arena.read(lo)?.clone().bits()?;
						let end = self.arena.read(hi)?.clone().bits()?;
						if start < end {
							self.arena.replace(lo, Some(Value::Bits(start + 1)))?;
							Value::Enum(
								VariantIdx::from_usize(1),
								vec![self.arena.alloc(Some(Value::Bits(start)))],
							)
						} else {
							Value::Enum(VariantIdx::from_usize(0), Vec::new())
						}
					}
					Call::Max | Call::Min | Call::SaturatingAdd(_) => {
						let [Value::Bits(a), Value::Bits(b)] = args.as_slice() else {
							return Err(Failure::InvalidMir);
						};
						Value::Bits(match call {
							Call::Max => *a.max(b),
							Call::Min => *a.min(b),
							Call::SaturatingAdd(width) => a.saturating_add(*b).min(mask(width)),
							_ => return Err(Failure::InvalidMir),
						})
					}
					Call::LeadingOnes(width) => {
						Value::Bits((args[0].clone().bits()? << (128 - width)).leading_ones().into())
					}
					Call::ArrayIter => {
						let Some(Value::Fields(items)) = args.into_iter().next() else {
							return Err(Failure::InvalidMir);
						};
						Value::ArrayIter(items.into())
					}
					Call::ArrayNext => {
						let [Value::Ref(owner)] = args.as_slice() else {
							return Err(Failure::InvalidMir);
						};
						let Value::ArrayIter(mut items) = self.arena.take(*owner)? else {
							return Err(Failure::InvalidMir);
						};
						let next = items.pop_front();
						self.arena.replace(*owner, Some(Value::ArrayIter(items)))?;
						Value::Enum(
							VariantIdx::from_usize(usize::from(next.is_some())),
							next.into_iter().collect(),
						)
					}
					Call::Invoke {
						receiver,
						target,
						owned,
					} => {
						let mut values = args.into_iter();
						let env = values.next().ok_or(Failure::InvalidMir)?;
						let Some(Value::Fields(tuple)) = values.next() else {
							return Err(Failure::InvalidMir);
						};
						let args = tuple
							.into_iter()
							.map(|at| self.arena.end(at)?.ok_or(Failure::InvalidMir))
							.collect::<Result<Vec<_>>>()?;
						self.invoke(receiver, target, owned, env, args)?
					}
					Call::Indirect => {
						let pointer = self.operand(locals, func)?;
						self.indirect(pointer, args)?
					}
					Call::Unwrap(index) => {
						let Some(Value::Enum(variant, fields)) = args.into_iter().next() else {
							return Err(Failure::InvalidMir);
						};
						if variant.as_u32() != index {
							return Err(Failure::Panic);
						}
						self.arena
							.end(*fields.first().ok_or(Failure::InvalidMir)?)?
							.ok_or(Failure::InvalidMir)?
					}
					Call::ToBeBytes(len) => {
						let bits = args.into_iter().next().ok_or(Failure::InvalidMir)?.bits()?;
						self.fields(
							bits.to_be_bytes()[16 - len..]
								.iter()
								.map(|&n| Value::Bits(n.into()))
								.collect(),
						)
					}
					Call::FromBeBytes => {
						let Some(Value::Fields(bytes)) = args.into_iter().next() else {
							return Err(Failure::InvalidMir);
						};
						let mut bits = 0;
						for byte in bytes {
							bits = (bits << 8) | self.arena.end(byte)?.ok_or(Failure::InvalidMir)?.bits()?;
						}
						Value::Bits(bits)
					}
					Call::Extend | Call::Truncate(_) => {
						let mut args = args.into_iter();
						let Some(Value::Ref(owner)) = args.next() else {
							return Err(Failure::InvalidMir);
						};
						let Value::Vector(mut fields) = self.arena.take(owner)? else {
							return Err(Failure::InvalidMir);
						};
						match (call, args.next()) {
							(Call::Truncate(element), Some(Value::Bits(n))) => {
								let tail = fields.split_off((n as usize).min(fields.len()));
								self.arena.replace(owner, Some(Value::Vector(fields)))?;
								let mut panic = None;
								for field in tail {
									self.drop_field(field, element, &mut panic)?;
								}
								if let Some(span) = panic {
									self.span = span;
									return Err(Failure::Panic);
								}
							}
							(Call::Extend, Some(Value::Slice(slice))) => {
								// Copying elements allocates slots and may relocate the arena.
								let source = self.elements(slice)?.to_vec();
								for field in source {
									let value = self.copy(field)?;
									fields.push(self.arena.alloc(Some(value)));
								}
								self.arena.replace(owner, Some(Value::Vector(fields)))?;
							}
							_ => return Err(Failure::InvalidMir),
						}
						Value::Fields(Vec::new())
					}
					Call::Replace => {
						// mem::take runs Default in the guest, then transfers both values without dropping either.
						let mut args = args.into_iter();
						let Some(Value::Ref(at)) = args.next() else {
							return Err(Failure::InvalidMir);
						};
						self.arena.replace(at, args.next())?.ok_or(Trap::UseAfterMove)?
					}
					Call::Drop => {
						let at = self.arena.alloc(args.into_iter().next());
						let (_, generic) = func.const_fn_def().ok_or(Failure::InvalidMir)?;
						self.drop_place(at, generic.type_at(0))?;
						self.arena.end(at)?;
						Value::Fields(Vec::new())
					}
					Call::Push | Call::Slice | Call::Len => {
						let mut args = args.into_iter();
						let Some(Value::Ref(at)) = args.next() else {
							return Err(Failure::InvalidMir);
						};
						let Value::Vector(items) = self.arena.read(at)? else {
							return Err(Failure::InvalidMir);
						};
						let len = items.len();
						match call {
							Call::Push => {
								let Value::Vector(mut items) = self.arena.take(at)? else {
									return Err(Failure::InvalidMir);
								};
								items.push(self.arena.alloc(args.next()));
								self.arena.replace(at, Some(Value::Vector(items)))?;
								Value::Fields(Vec::new())
							}
							Call::Len => Value::Bits(len as u128),
							_ => Value::Slice(self.arena.slice(at, 0, len)?),
						}
					}
				};
				self.span = term.source_info.span;
				let at = self.place(locals, *destination)?;
				self.arena.replace(at, Some(result))?;
				target.ok_or(Failure::InvalidMir)?
			}
			_ => return Err(Failure::InvalidMir),
		})
	}
}

fn mask(width: u32) -> u128 {
	u128::MAX >> (128 - width)
}
