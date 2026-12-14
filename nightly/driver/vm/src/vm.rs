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

mod atomic;
mod constant;
mod lower;
mod ops;
mod scalar;

use lower::{DropPlan, Lower};
use ops::*;

type Graph<'tcx> = HashMap<Instance<'tcx>, std::rc::Rc<Function<'tcx>>>;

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
	Drop(ty::Ty<'tcx>),
	BoxNew,
	Atomic(scalar::Int, atomic::Op),
	Replace,
	ArrayIter,
	ArrayNext,
	Unwrap(Option<ty::Ty<'tcx>>),
	Invoke {
		receiver: ty::Ty<'tcx>,
		target: Option<usize>,
		owned: bool,
	},
	Indirect(Input),
	ToBeBytes(usize),
	FromBeBytes,
	Extend(Option<usize>),
	Truncate(ty::Ty<'tcx>),
	SliceOp(Operation),
	Max,
	Min,
	SaturatingAdd(u32),
	LeadingOnes(u32),
	RangeNext,
	Identity,
	SeqEq {
		ne: Option<usize>,
		negate: bool,
	},
	SliceIter,
	SliceNext,
	ToVec(ty::Ty<'tcx>, Option<usize>),
	Concat,
}

fn is_string(tcx: TyCtxt<'_>, ty: ty::Ty<'_>) -> bool {
	matches!(ty.kind(), ty::Adt(adt, _) if tcx.lang_items().string() == Some(adt.did()))
}

// Core specializes on TrivialClone, not Copy. A Copy type can still have a
// user-written Clone that changes the result, has side effects, or panics.
fn trivial_clone<'tcx>(tcx: TyCtxt<'tcx>, element: ty::Ty<'tcx>) -> Option<bool> {
	use rustc_infer::infer::TyCtxtInferExt;
	use rustc_trait_selection::infer::InferCtxtExt;
	let env = TypingEnv::fully_monomorphized();
	let (infcx, param_env) = tcx.infer_ctxt().build_with_typing_env(env);
	Some(
		infcx
			.type_implements_trait(tcx.lang_items().trivial_clone_trait()?, [element], param_env)
			.must_apply_modulo_regions(),
	)
}

fn shim<'tcx>(
	lower: &mut Lower<'tcx>,
	id: rustc_span::def_id::DefId,
	args: ty::GenericArgs<'tcx>,
) -> Option<Call<'tcx>> {
	let tcx = lower.tcx;
	if id.is_local() {
		return None;
	}
	// This branch hint has an empty reference implementation in core.
	if tcx.intrinsic(id).is_some_and(|i| i.name.as_str() == "cold_path") {
		return Some(Call::ColdPath);
	}
	if tcx.crate_name(id.krate).as_str() == "core" {
		let path = rustc_middle::ty::print::with_no_visible_paths!(tcx.def_path_str(id));
		if matches!(
			path.as_str(),
			"core::sync::atomic::fence" | "core::sync::atomic::compiler_fence"
		) {
			return Some(Call::Atomic(
				scalar::Int {
					width: 1,
					signed: false,
				},
				atomic::Op::Fence,
			));
		}
		if path.starts_with("core::panicking::")
			|| tcx.lang_items().panic_fmt() == Some(id)
			|| tcx.lang_items().panic_display() == Some(id)
		{
			return Some(Call::Panic);
		}
		if tcx.is_diagnostic_item(sym::mem_drop, id) {
			return Some(Call::Drop(args.type_at(0)));
		}
		if tcx.is_diagnostic_item(rustc_span::Symbol::intern("mem_replace"), id) {
			return Some(Call::Replace);
		}
	}
	let name = tcx.item_name(id);
	if let Some(tr) = tcx.trait_of_assoc(id) {
		let owner = args.types().next()?;
		let string = is_string(tcx, owner);
		let vec = matches!(owner.kind(),ty::Adt(adt,_) if tcx.is_diagnostic_item(sym::Vec,adt.did()));
		if Some(id) == tcx.lang_items().clone_fn() {
			if string {
				return Some(Call::ToVec(tcx.types.u8, None));
			}
			if vec && let ty::Adt(_, params) = *owner.kind() {
				let element = params.type_at(0);
				return Some(Call::ToVec(element, lower.clone_method(element)?));
			}
		}
		let range = matches!(owner.kind(),ty::Adt(adt,params) if Some(adt.did()) == tcx.lang_items().range_struct() && matches!(params.type_at(0).kind(),ty::Uint(_)));
		if tcx.crate_name(tr.krate).as_str() == "core" {
			let element = |ty: ty::Ty<'tcx>| match *ty.peel_refs().kind() {
				ty::Array(t, _) | ty::Slice(t) => Some(t),
				ty::Str => Some(tcx.types.u8),
				ty::Adt(adt, _) if tcx.lang_items().string() == Some(adt.did()) => Some(tcx.types.u8),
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
					let source = ty::Ty::new_fn_def(tcx, method.def_id, ty::Binder::dummy(params));
					Some(lower.pointer(source).ok()?)
				};
				return Some(Call::SeqEq {
					ne,
					negate: name.as_str() == "ne",
				});
			}
			match (tcx.item_name(tr).as_str(), name.as_str()) {
				("Deref" | "DerefMut", "deref" | "deref_mut") if vec || string => return Some(Call::Slice),
				("Default", "default") if string => return Some(Call::VecNew),
				("From", "from")
					if string && matches!(args.type_at(1).kind(), ty::Ref(_, inner, _) if inner.is_str()) =>
				{
					return Some(Call::ToVec(tcx.types.u8, None));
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
	if let Some(int) = atomic::integer(tcx, owner) {
		return atomic::Op::resolve(int, name.as_str());
	}
	if owner.is_box() && name.as_str() == "new" {
		return Some(Call::BoxNew);
	}
	if owner.is_str() && name.as_str() == "as_bytes" {
		return Some(Call::Identity);
	}
	if matches!(owner.kind(), ty::Slice(_)) {
		return Some(Call::SliceOp(match name.as_str() {
			"to_vec" => {
				let element = args.type_at(0);
				return Some(Call::ToVec(element, lower.clone_method(element)?));
			}
			"concat"
				if matches!(args.type_at(0).kind(), ty::Array(..) | ty::Slice(_) | ty::Ref(..))
					&& trivial_clone(tcx, args.type_at(1))? =>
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
	if matches!(owner.kind(), ty::Float(ty::FloatTy::F32 | ty::FloatTy::F64))
		&& matches!(name.as_str(), "to_bits" | "from_bits")
	{
		return Some(Call::Identity);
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
			"unwrap" | "expect" => Some(Call::Unwrap(
				tcx.is_diagnostic_item(sym::Result, adt.did()).then(|| args.type_at(1)),
			)),
			_ => None,
		};
	}
	if tcx.lang_items().string() == Some(adt.did()) {
		return match name.as_str() {
			"new" => Some(Call::VecNew),
			"as_str" | "as_bytes" | "as_mut_str" => Some(Call::Slice),
			"into_bytes" => Some(Call::Identity),
			"len" => Some(Call::Len),
			"is_empty" => Some(Call::SliceOp(Operation::Empty)),
			"push_str" => Some(Call::Extend(None)),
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
		"extend_from_slice" => Some(Call::Extend(lower.clone_method(args.type_at(0))?)),
		"truncate" => Some(Call::Truncate(args.type_at(0))),
		"as_slice" => Some(Call::Slice),
		"len" => Some(Call::Len),
		_ => None,
	}
}

pub fn evaluate(tcx: TyCtxt<'_>, tests: &[Test], mode: Mode, report: &mut crate::compiler::Report) -> bool {
	let mut graph = Graph::new();
	let mut lower = Lower::new(tcx);
	let mut pending: Vec<_> = tests.iter().map(|t| Instance::mono(tcx, t.id.to_def_id())).collect();
	let mut parents: HashMap<_, Option<(Instance<'_>, Span)>> = pending.iter().map(|&root| (root, None)).collect();
	while let Some(instance) = pending.pop() {
		let mut build = || {
			lower.span = parents[&instance].map_or_else(|| tcx.def_span(instance.def_id()), |(_, site)| site);
			if !matches!(instance.def, ty::InstanceKind::Item(_)) || !tcx.is_mir_available(instance.def_id()) {
				return Err(format!("unsupported call {instance}"));
			}
			let mut body = body(tcx, instance, mode);
			if let Err(span) = rust2_driver::normalize_vec_literals(tcx, &mut body) {
				lower.span = span;
				return Err("unrecognized vector literal".into());
			}
			if let Err(span) = crate::tracing::intercept(tcx, &mut body) {
				lower.span = span;
				return Err("tracing event with no unique continuation".into());
			}
			lower.function(&mut body)
		};
		let function = match build() {
			Ok(f) => f,
			Err(reason) => {
				let mut chain = vec![instance.to_string()];
				let mut child = instance;
				let mut local = None;
				while let Some(&Some((parent, site))) = parents.get(&child) {
					chain.push(parent.to_string());
					if local.is_none() && parent.def_id().is_local() {
						local = Some(site)
					}
					child = parent;
				}
				chain.reverse();
				let span = if instance.def_id().is_local() {
					lower.span
				} else {
					local.unwrap_or(lower.span)
				};
				report.error(tcx, span, "Refusal", &reason);
				let mut diag = tcx.dcx().struct_span_err(lower.span, reason);
				diag.note(chain.join(" -> "));
				if let Some(site) = local {
					diag.span_note(site, "called here");
				}
				diag.emit();
				return false;
			}
		};
		for (callee, span) in lower.callees.drain(..) {
			if let std::collections::hash_map::Entry::Vacant(entry) = parents.entry(callee) {
				entry.insert(Some((instance, span)));
				pending.push(callee);
			}
		}
		graph.insert(instance, std::rc::Rc::new(function));
	}
	if mode == Mode::Check {
		return true;
	}
	let mut machine = Machine {
		tcx,
		graph,
		targets: lower.targets,
		methods: lower.methods,
		arena: lower.arena,
		drops: lower.drops,
		span: rustc_span::DUMMY_SP,
	};
	let mut passed = true;
	for test in tests {
		let instance = Instance::mono(tcx, test.id.to_def_id());
		let span = tcx.def_span(test.id);
		let result = machine.call(instance, vec![]).and_then(|value| {
			let failed = matches!(&value,Value::Enum(index,_) if index.as_usize()!=0);
			let at = machine.arena.alloc(Some(value));
			let dropped = machine.drop_place(at, test.output(tcx));
			machine.arena.release(at)?;
			dropped?;
			Ok(failed)
		});
		let failure = match result {
			Ok(true) => Some((span, "ReturnedErr".to_owned())),
			Ok(false) if test.panic => Some((span, "MissingPanic".to_owned())),
			Ok(false) => None,
			Err(Failure::Panic) if test.panic => None,
			Err(Failure::Trap(trap)) => Some((machine.span, format!("{trap:?}"))),
			Err(err) => Some((machine.span, format!("{err:?}"))),
		};
		report.outcome(&test.name, failure.is_none(), test.panic);
		if let Some((span, kind)) = failure {
			if passed {
				report.error(tcx, span, &kind, &test.name);
				passed = false;
			}
			tcx.dcx().span_err(span, format!("{}: {kind}", test.name));
			if mode == Mode::Prove {
				break;
			}
		}
	}
	passed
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
	Boxed(Address),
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
	drops: HashMap<ty::Ty<'tcx>, DropPlan<'tcx>>,
	targets: Vec<(ty::Ty<'tcx>, Call<'tcx>)>,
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
	fn copy(&mut self, at: Address) -> Result<Value> {
		match self.arena.read(at)?.clone() {
			// Box is never Copy in Rust. A MIR copy is rustc's temporary
			// for a subsequent dereference and borrows the allocation.
			Value::Boxed(inner) => Ok(Value::Ref(inner)),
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

	fn fields(&mut self, values: Vec<Value>) -> Value {
		Value::Fields(values.into_iter().map(|value| self.arena.alloc(Some(value))).collect())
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

	fn drop_place(&mut self, at: Address, ty: ty::Ty<'tcx>) -> Result<()> {
		if matches!(self.arena.read(at), Err(Trap::UseAfterMove)) {
			return Ok(());
		}
		let mut panic = None;

		let Some(plan) = self.drops.get(&ty) else {
			let value = self.arena.take(at)?;
			return self.arena.discard(value);
		};
		if let Some(dtor) = plan.destructor {
			match self.call(dtor, vec![Value::Ref(at)]) {
				Err(Failure::Panic) => panic = Some(self.span),
				other => {
					other?;
				}
			}
		}
		let (variant, fields) = match self.arena.take(at)? {
			Value::Fields(v) | Value::Vector(v) => (0, v),
			Value::Enum(i, v) => (i.as_usize(), v),
			Value::ArrayIter(v) => (0, v.into()),
			Value::Boxed(inner) => (0, vec![inner]),
			_ => (0, vec![]),
		};
		for (i, field) in fields.into_iter().enumerate() {
			let plan = &self.drops[&ty];
			let inner = plan.element.unwrap_or_else(|| plan.fields[variant][i]);
			self.drop_field(field, inner, &mut panic)?;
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

	fn call_target(&mut self, index: usize, args: Vec<Value>) -> Result<Value> {
		// Only direct MIR call sites can refer to the caller's local slots.
		self.dispatch(self.targets[index].1.clone(), &[], args)
	}

	fn indirect(&mut self, pointer: Value, args: Vec<Value>) -> Result<Value> {
		let Value::FnPtr(index) = pointer else {
			return Err(Failure::InvalidMir);
		};
		let ty = self.targets[index].0;
		self.invoke(ty, Some(index), true, Value::Fields(Vec::new()), args)
	}

	fn invoke(
		&mut self,
		receiver: ty::Ty<'tcx>,
		target: Option<usize>,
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
				let result = self.call_target(target, args);
				let mut panic = matches!(result, Err(Failure::Panic)).then_some(self.span);
				self.drop_field(at, ty, &mut panic)?;
				if let Some(span) = panic {
					self.span = span;
					return Err(Failure::Panic);
				}
				return result;
			}
			args.insert(0, env);
		}
		self.call_target(target, args)
	}

	fn call(&mut self, instance: Instance<'tcx>, args: Vec<Value>) -> Result<Value> {
		let function = self.graph[&instance].clone();
		let mut locals: Vec<_> = (0..function.locals).map(|_| self.arena.alloc(None)).collect();
		for (at, arg) in locals.iter().skip(1).zip(args) {
			self.arena.store(*at, arg)?
		}
		let mut unwinding = None;
		let mut block = 0;
		let result = loop {
			let data = &function.blocks[block];
			for (span, stmt) in &data.statements {
				self.span = *span;
				match stmt {
					Statement::Assign(path, expr) => {
						let value = self.rvalue(&locals, expr)?;
						self.write(&locals, path, value)?;
					}
					Statement::Assume(arg) => {
						if self.operand(&locals, arg)?.bits()? == 0 {
							return Err(Trap::InvalidAssumption.into());
						}
					}
					Statement::Reset(local) => {
						self.arena.release(locals[*local])?;
						locals[*local] = self.arena.alloc(None);
					}
				}
			}
			self.span = data.span;
			if matches!(data.end, End::Return) {
				break if let Some(span) = unwinding {
					self.span = span;
					Err(Failure::Panic)
				} else if function.unit {
					Ok(Value::Fields(vec![]))
				} else {
					Ok(self.arena.take(locals[0])?)
				};
			}
			block = match self.terminator(&locals, &data.end) {
				Err(Failure::Panic) if unwinding.is_some() => break Err(Failure::DoublePanic),
				Err(Failure::Panic) if let Some(target) = data.cleanup => {
					unwinding = Some(self.span);
					target
				}
				Err(e) => break Err(e),
				Ok(next) => next,
			};
		};
		for at in locals {
			self.arena.release(at)?
		}
		result
	}

	fn terminator(&mut self, locals: &[Address], end: &End<'tcx>) -> Result<usize> {
		Ok(match end {
			End::Jump(next) => *next,
			End::Switch(input, targets, otherwise) => {
				let value = self.operand(locals, input)?.bits()?;
				targets
					.iter()
					.find(|(n, _)| *n == value)
					.map_or(*otherwise, |(_, b)| *b)
			}
			End::Assert(input, expected, next) => {
				if self.operand(locals, input)?.bits()? != u128::from(*expected) {
					return Err(Failure::Panic);
				}
				*next
			}
			End::Drop(path, ty, next) => {
				match self.locate(locals, path)? {
					Location::Slot(at) => self.drop_place(at, *ty)?,
					Location::View(s) => {
						let inner = ty.sequence_element_type(self.tcx);
						for at in self.elements(s)?.to_vec() {
							self.drop_place(at, inner)?
						}
					}
				}
				*next
			}
			End::Call(call, inputs, dest) => {
				let site = self.span;
				let args = inputs
					.iter()
					.map(|input| self.operand(locals, input))
					.collect::<Result<_>>()?;
				let result = self.dispatch(call.clone(), locals, args)?;
				self.span = site;
				let (path, next) = dest.as_ref().ok_or(Failure::InvalidMir)?;
				self.write(locals, path, result)?;
				*next
			}
			End::Abort | End::Return => return Err(Failure::InvalidMir),
		})
	}

	fn dispatch(&mut self, call: Call<'tcx>, locals: &[Address], args: Vec<Value>) -> Result<Value> {
		Ok(match call {
			Call::BoxNew => Value::Boxed(self.arena.alloc(args.into_iter().next())),
			Call::Atomic(int, op) => self.atomic(int, op, &args)?,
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
			Call::SliceOp(op) => {
				let result = self.slice_op(op, &args);
				for arg in args {
					self.arena.discard(arg)?
				}
				result?
			}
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
							self.call_target(callee, vec![Value::Ref(a), Value::Ref(b)])?.bits()? != 0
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
			Call::ToVec(..) | Call::Concat => {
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
					let value = if let Call::ToVec(element, Some(target)) = call {
						match self.call_target(target, vec![Value::Ref(field)]) {
							Ok(v) => v,
							Err(err) => {
								let mut panic = Some(self.span);
								for at in values {
									self.drop_field(at, element, &mut panic)?
								}
								self.span = panic.unwrap();
								return Err(err);
							}
						}
					} else {
						self.copy(field)?
					};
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
			Call::LeadingOnes(width) => Value::Bits((args[0].clone().bits()? << (128 - width)).leading_ones().into()),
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
			Call::Indirect(func) => {
				let pointer = self.operand(locals, &func)?;
				self.indirect(pointer, args)?
			}
			Call::Unwrap(error) => {
				let Some(Value::Enum(variant, fields)) = args.into_iter().next() else {
					return Err(Failure::InvalidMir);
				};
				if variant.as_u32() != u32::from(error.is_none()) {
					if let Some(ty) = error {
						let mut panic = Some(self.span);
						self.drop_field(fields[0], ty, &mut panic)?;
						self.span = panic.unwrap();
					}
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
			Call::Extend(_) | Call::Truncate(_) => {
				let mut args = args.into_iter();
				let Some(Value::Ref(owner)) = args.next() else {
					return Err(Failure::InvalidMir);
				};

				match (call, args.next()) {
					(Call::Truncate(element), Some(Value::Bits(n))) => {
						let Value::Vector(mut fields) = self.arena.take(owner)? else {
							return Err(Failure::InvalidMir);
						};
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
					(Call::Extend(clone), Some(value)) => {
						let source = self.elements(self.view(&value)?)?.to_vec();
						for field in source {
							let value = if let Some(target) = clone {
								self.call_target(target, vec![Value::Ref(field)])?
							} else {
								self.copy(field)?
							};
							let Value::Vector(mut fields) = self.arena.take(owner)? else {
								return Err(Failure::InvalidMir);
							};
							fields.push(self.arena.alloc(Some(value)));
							self.arena.replace(owner, Some(Value::Vector(fields)))?;
						}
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
			Call::Drop(ty) => {
				let at = self.arena.alloc(args.into_iter().next());

				let result = self.drop_place(at, ty);
				self.arena.release(at)?;
				result?;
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
		})
	}
}

fn mask(width: u32) -> u128 {
	u128::MAX >> (128 - width)
}

impl Arena<Value> {
	fn release(&mut self, at: Address) -> Result<()> {
		if let Some(value) = self.end(at)? {
			self.discard(value)?
		}
		Ok(())
	}
	// MIR has already run any owed Drop. Reclaim the displaced storage only.
	fn discard(&mut self, value: Value) -> Result<()> {
		match value {
			Value::Fields(fields) | Value::Enum(_, fields) | Value::Vector(fields) => {
				for field in fields {
					self.release(field)?
				}
			}
			Value::ArrayIter(items) => {
				for field in items {
					self.release(field)?
				}
			}
			Value::Boxed(at) => self.release(at)?,
			_ => (),
		}
		Ok(())
	}
	fn store(&mut self, at: Address, value: Value) -> Result<()> {
		if let Some(old) = self.replace(at, Some(value))? {
			self.discard(old)?
		}
		Ok(())
	}
}

#[cfg(test)]
mod test;
