//! Resolve calls and reject unsupported MIR across the selected graph before any test runs.

mod format;
mod slice;
use slice::Operation;
use std::collections::{HashMap, HashSet};

use rustc_middle::mir::interpret::{GlobalAlloc, Scalar, alloc_range};
use rustc_middle::mir::{self, Body, Operand, Place, ProjectionElem, Rvalue, StatementKind as S, TerminatorKind as T};
use rustc_middle::ty::{self, Instance, TyCtxt, TypingEnv};
use rustc_span::{Span, sym};
use serde::{Deserialize, Serialize};

use crate::Mode;
use crate::arena::{Address, Arena, Slice, Trap};
use crate::compiler::Test;

mod atomic;
mod buffer;
mod constant;
mod hash;
mod iter;
mod lower;
mod map;
mod ops;
mod scalar;
mod shared;

use lower::{DropPlan, Lower};
use ops::*;

type DropId = Option<usize>;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
struct VariantIdx(usize);

impl From<rustc_abi::VariantIdx> for VariantIdx {
	fn from(v: rustc_abi::VariantIdx) -> Self {
		Self(v.as_usize())
	}
}
impl VariantIdx {
	fn from_usize(i: usize) -> Self {
		Self(i)
	}
	fn as_usize(self) -> usize {
		self.0
	}
}

#[derive(Clone, Copy, Serialize, Deserialize)]
struct Receiver {
	depth: usize,
	closure: Option<(bool, DropId)>,
}

#[derive(Clone, Serialize, Deserialize)]
enum Call {
	Map(map::Layout, map::Op),
	SplitBytes(bool),
	MapEntry(Option<usize>, DropId),
	MapLen,
	Dynamic,
	Position(usize),
	Shared(shared::Op),
	Hash(hash::Op),
	Iter(iter::Op),
	Function(usize),
	Format(format::Op),
	Panic,
	PanicLiteral(String),
	ColdPath,
	VecNew,
	Literal,
	Pop,
	Push,
	Slice,
	Len,
	Drop(DropId),
	BoxNew,
	BoxFree,
	Atomic(scalar::Int, atomic::Op),
	Replace,
	Tag(Vec<u128>),
	ArrayMap(usize),
	NonZeroGet,
	NonZeroNew,
	TrailingZeros(u32),
	Unreachable,
	ArrayIter,
	ArrayNext,
	Unwrap(Option<(DropId, Option<usize>)>),
	Invoke {
		receiver: Receiver,
		target: Option<usize>,
		owned: bool,
	},
	Indirect(Input),
	ToBeBytes(usize),
	FromBeBytes,
	Extend(Option<usize>),
	Truncate(DropId),
	SliceOp(Operation),
	Max,
	Min,
	SaturatingAdd(u32),
	LeadingOnes(u32),
	RangeNext(scalar::Int),
	Identity,
	SeqEq {
		ne: Option<usize>,
		negate: bool,
	},
	SliceIter,
	SliceNext,
	SliceBack,
	ToVec(DropId, Option<usize>),
	Concat,
}

fn nonzero(tcx: TyCtxt<'_>, ty: ty::Ty<'_>) -> bool {
	matches!(ty.kind(),ty::Adt(adt,_) if tcx.crate_name(adt.did().krate).as_str()=="core" && tcx.item_name(adt.did()).as_str()=="NonZero")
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

fn shim<'tcx>(lower: &mut Lower<'tcx>, id: rustc_span::def_id::DefId, args: ty::GenericArgs<'tcx>) -> Option<Call> {
	let tcx = lower.tcx;
	if id.is_local() {
		return None;
	}
	// Only the default Iterator::collect delegates to FromIterator.
	if tcx.item_name(id).as_str() == "collect"
		&& tcx
			.trait_of_assoc(id)
			.is_some_and(|tr| tcx.is_diagnostic_item(sym::Iterator, tr))
	{
		let instance = Instance::try_resolve(tcx, TypingEnv::fully_monomorphized(), id, args).ok()??;
		if instance.def_id() != id {
			return Some(Call::Function(lower.register(instance)));
		}
	}
	if let Some(call) = buffer::resolve(tcx, id, args)
		.or_else(|| map::resolve(lower, id, args))
		.or_else(|| shared::resolve(lower, id, args))
		.or_else(|| hash::resolve(lower, id, args))
		.or_else(|| iter::resolve(lower, id, args))
	{
		return Some(call);
	}
	if tcx
		.intrinsic(id)
		.is_some_and(|i| i.name.as_str() == "discriminant_value")
		&& let ty::Adt(adt, _) = *args.type_at(0).kind()
		&& adt.is_enum()
		&& !lower::opaque(tcx, args.type_at(0))
	{
		return Some(Call::Tag(adt.discriminants(tcx).map(|(_, d)| d.val).collect()));
	}
	if tcx.intrinsic(id).is_some_and(|i| i.name.as_str() == "unreachable") {
		return Some(Call::Unreachable);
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
		if path == "core::str::converts::from_utf8_unchecked" || path == "core::str::from_utf8_unchecked" {
			return Some(Call::SliceOp(Operation::Utf8));
		}
		if path.starts_with("core::panicking::") && path.ends_with("_default_msg") {
			return Some(Call::PanicLiteral(
				match tcx.item_name(id).as_str() {
					"panic_default_msg" => "explicit panic",
					"unreachable_default_msg" => "internal error: entered unreachable code",
					"unimplemented_default_msg" => "not implemented",
					"todo_default_msg" => "not yet implemented",
					_ => return None,
				}
				.into(),
			));
		}
		if path.starts_with("core::panicking::") || tcx.lang_items().panic_fmt() == Some(id) {
			return Some(Call::Panic);
		}
		if tcx.is_diagnostic_item(sym::mem_drop, id) {
			return Some(Call::Drop(lower.drop_id(args.type_at(0)).ok()?));
		}
		if tcx.is_diagnostic_item(rustc_span::Symbol::intern("mem_replace"), id) {
			return Some(Call::Replace);
		}
	}
	let name = tcx.item_name(id);
	if let Some(tr) = tcx.trait_of_assoc(id) {
		let owner = args.types().next()?;
		if tcx.lang_items().drop_trait() == Some(tr) && owner.is_box_global(tcx) {
			return Some(Call::BoxFree);
		}
		let string = is_string(tcx, owner);
		let vec = matches!(owner.kind(),ty::Adt(adt,_) if tcx.is_diagnostic_item(sym::Vec,adt.did()));
		if Some(id) == tcx.lang_items().clone_fn() {
			if string {
				return Some(Call::ToVec(None, None));
			}
			if vec && let ty::Adt(_, params) = *owner.kind() {
				let element = params.type_at(0);
				return Some(Call::ToVec(lower.drop_id(element).ok()?, lower.clone_method(element)?));
			}
		}
		let range = matches!(owner.kind(),ty::Adt(adt,params) if Some(adt.did()) == tcx.lang_items().range_struct() && params.type_at(0).is_integral());
		if tcx.crate_name(tr.krate).as_str() == "core" {
			let element = |ty: ty::Ty<'tcx>| match *ty.peel_refs().kind() {
				ty::Array(t, _) | ty::Slice(t) => Some(t),
				ty::Str => Some(tcx.types.u8),
				ty::Adt(_, _) if buffer::is_buffer(tcx, ty.peel_refs()) => Some(tcx.types.u8),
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
					return Some(Call::ToVec(None, None));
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
				("Iterator", "position")
					if slice_iter && !args.type_at(1).needs_drop(tcx, TypingEnv::fully_monomorphized()) =>
				{
					return Some(Call::Position(lower.pointer(args.type_at(1)).ok()?));
				}
				("Ord", "cmp")
					if owner.peel_refs().is_str()
						|| matches!(owner.peel_refs().kind(), ty::Slice(t) if t.is_bool() || *t == tcx.types.u8) =>
				{
					return Some(Call::SliceOp(Operation::Compare));
				}
				("Index", "index") if owner.is_str() => {
					return Some(Call::SliceOp(Operation::StrIndex(slice::Bounds::new(
						tcx,
						args.type_at(1),
					)?)));
				}
				("Iterator", "next") if slice_iter => return Some(Call::SliceNext),
				("Iterator", "next") if range => {
					let ty::Adt(_, params) = *owner.kind() else { return None };
					return Some(Call::RangeNext(scalar::Int::new(tcx, params.type_at(0))?));
				}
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
	if owner.is_array() && name.as_str() == "map" {
		let f = args.types().nth(1)?;
		let env = TypingEnv::fully_monomorphized();
		if args.types().any(|t| t.needs_drop(tcx, env)) {
			return None;
		}
		return Some(Call::ArrayMap(lower.pointer(f).ok()?));
	}
	if nonzero(tcx, owner) {
		match name.as_str() {
			"get" => return Some(Call::NonZeroGet),
			"new" => return Some(Call::NonZeroNew),
			_ => (),
		}
	}
	if owner.is_box() && name.as_str() == "new" {
		return Some(Call::BoxNew);
	}
	if owner.is_str()
		&& matches!(name.as_str(), "contains" | "starts_with" | "ends_with" | "split_once")
		&& let Some(p) = args.types().next()
		&& (p.is_char() || p.peel_refs().is_str())
	{
		return Some(Call::SliceOp(match name.as_str() {
			"split_once" => Operation::SplitOnce,
			"contains" => Operation::Contains,
			"starts_with" => Operation::Starts,
			_ => Operation::Ends,
		}));
	}
	if owner.is_str() && name.as_str() == "as_bytes" {
		return Some(Call::Identity);
	}
	if matches!(owner.kind(), ty::Slice(_)) {
		return Some(Call::SliceOp(match name.as_str() {
			"to_vec" => {
				let element = args.type_at(0);
				return Some(Call::ToVec(lower.drop_id(element).ok()?, lower.clone_method(element)?));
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
			"get" if args.types().last()? == tcx.types.usize => Operation::Get,
			"split_first" => Operation::First,
			"split_at" => Operation::SplitAt(false),
			"split_at_checked" => Operation::SplitAt(true),
			"split_first_chunk" => Operation::Chunk(args.consts().next()?.try_to_target_usize(tcx)? as usize),
			"reverse" => Operation::Reverse,
			"sort_unstable" => Operation::Sort(
				lower
					.method(
						tcx.get_diagnostic_item(rustc_span::Symbol::intern("Ord"))?,
						"cmp",
						&[args.type_at(0)],
					)?
					.0,
			),
			"contains" if args.type_at(0).is_bool() => Operation::HasBool,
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
			"trailing_zeros" => Some(Call::TrailingZeros(width)),
			"saturating_add" if !owner.is_signed() => Some(Call::SaturatingAdd(width)),
			_ => None,
		};
	}
	let ty::Adt(adt, _) = *owner.kind() else {
		return None;
	};
	if tcx.is_diagnostic_item(sym::Result, adt.did()) || tcx.is_diagnostic_item(sym::Option, adt.did()) {
		return match name.as_str() {
			"unwrap" | "expect" => Some(Call::Unwrap(if tcx.is_diagnostic_item(sym::Result, adt.did()) {
				let ty = args.type_at(1);
				let method = if lower.observe_message {
					Some(format::method(lower, ty, true).ok()?)
				} else {
					None
				};
				Some((lower.drop_id(ty).ok()?, method))
			} else {
				None
			})),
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
		"truncate" => Some(Call::Truncate(lower.drop_id(args.type_at(0)).ok()?)),
		"as_slice" => Some(Call::Slice),
		"len" => Some(Call::Len),
		_ => None,
	}
}

pub fn lower(tcx: TyCtxt<'_>, tests: &[Test], mode: Mode, report: &mut crate::compiler::Report) -> Option<Program> {
	let mut graph = Vec::new();
	let mut lower = Lower::new(tcx);
	let mut parents: HashMap<_, Option<(Instance<'_>, Span)>> = HashMap::new();
	// Lower the closure of tests that observe panic text first. Other tests
	// only report the site, and don't need Debug implementations for every
	// possible assertion failure. Shared functions keep the richer operation.
	for observe in [true, false] {
		lower.observe_message = observe;
		for t in tests.iter().filter(|t| matches!(t.panic, Some(Some(_))) == observe) {
			let root = Instance::mono(tcx, t.id.to_def_id());
			lower.register(root);
			parents.insert(root, None);
		}
		while graph.len() < lower.callees.len() {
			let instance = lower.callees[graph.len()].0;
			let first = lower.callees.len();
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
			let built = build();
			let function = match built {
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
					return None;
				}
			};
			for &(callee, span) in &lower.callees[first..] {
				parents.insert(callee, Some((instance, span)));
			}
			graph.push(std::rc::Rc::new(function));
		}
	}
	let entries = tests
		.iter()
		.map(|t| Entry {
			target: lower.register(Instance::mono(tcx, t.id.to_def_id())),
			name: t.name.clone(),
			panic: t.panic.clone(),
			span: lower.location(tcx.def_span(t.id)),
		})
		.collect();
	let mut spans = vec![String::new(); lower.spans.len()];
	for (span, index) in lower.spans {
		spans[index] = tcx.sess.source_map().span_to_diagnostic_string(span.source_callsite());
	}
	Some(Program {
		output: None,
		graph,
		entries,
		spans,
		targets: lower.targets,
		methods: lower.methods,
		arena: lower.arena,
		drops: lower.drops,
		span: 0,
		panic_message: None,
		unwinding: 0,
		frames: Vec::new(),
	})
}

#[derive(Serialize, Deserialize)]
struct Entry {
	target: usize,
	name: String,
	panic: Option<Option<String>>,
	span: usize,
}

impl Program {
	fn panic<T>(&mut self, message: impl Into<String>) -> Result<T> {
		self.panic_message = Some(message.into());
		Err(Failure::Panic)
	}

	pub fn execute(mut self, mode: Mode, report: &mut crate::compiler::Report, output: Option<std::fs::File>) -> bool {
		self.output = output;
		let mut passed = true;
		let machine = &mut self;
		for test in std::mem::take(&mut machine.entries) {
			let span = test.span;
			machine.panic_message = None;
			machine.unwinding = 0;
			let result = machine.call(test.target, vec![]).and_then(|value| {
				let failed = matches!(&value,Value::Enum(index,_) if index.as_usize()!=0);
				let at = machine.arena.alloc(Some(value));
				let dropped = machine.drop_place(at, machine.graph[test.target].output);
				machine.arena.release(at)?;
				dropped?;
				Ok(failed)
			});
			let failure = match result {
				Ok(true) => Some((span, "ReturnedErr".to_owned())),
				Ok(false) if test.panic.is_some() => Some((span, "MissingPanic".to_owned())),
				Ok(false) => None,
				Err(Failure::Panic)
					if test.panic.as_ref().is_some_and(|expected| {
						expected
							.as_ref()
							.is_none_or(|s| machine.panic_message.as_ref().is_some_and(|m| m.contains(s)))
					}) =>
				{
					None
				}
				Err(Failure::Trap(trap)) => Some((machine.span, format!("{trap:?}"))),
				Err(err) => Some((machine.span, format!("{err:?}"))),
			};
			report.outcome(&test.name, failure.is_none(), test.panic.is_some());
			if let Some((span, kind)) = failure {
				if passed {
					report.failure(&machine.spans[span], &kind, &test.name);
					passed = false;
				}
				eprintln!("{}: {}: {kind}", machine.spans[span], test.name);
				if mode == Mode::Prove {
					break;
				}
			}
		}
		passed
	}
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
	Output,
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

#[derive(Clone, Debug, Serialize, Deserialize)]
enum Value {
	Writer(String),
	Argument(usize, Address),
	Arguments(std::rc::Rc<[format::Piece]>, Vec<Value>),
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
	// Runtime-only variants follow all serialized discriminants.
	#[serde(skip)]
	Utf8Error(std::string::FromUtf8Error),
	#[serde(skip)]
	Hasher(Box<hash::State>),
	#[serde(skip)]
	Table(Box<hashbrown::HashTable<Address>>),
	#[serde(skip)]
	Vacant(crate::arena::Container, u64),
	#[serde(skip)]
	Shared(std::rc::Rc<Address>),
	#[serde(skip)]
	Mutex(shared::Lock),
	#[serde(skip)]
	RefCell(Address, isize),
	#[serde(skip)]
	Borrow(Address, isize),
	#[serde(skip)]
	Guard(Address, bool),
	#[serde(skip)]
	Dyn(usize, Address, DropId),
	#[serde(skip)]
	Map(Vec<map::Node>),
	#[serde(skip)]
	Entry(Box<map::Entry>),
}

#[derive(Serialize, Deserialize)]
pub(crate) struct Program {
	#[serde(skip)]
	output: Option<std::fs::File>,
	graph: Vec<std::rc::Rc<Function>>,
	entries: Vec<Entry>,
	drops: Vec<DropPlan>,
	targets: Vec<(Receiver, Call)>,
	methods: Vec<format::Method>,
	arena: Arena<Value>,
	spans: Vec<String>,
	#[serde(skip)]
	span: usize,
	#[serde(skip)]
	panic_message: Option<String>,
	#[serde(skip)]
	unwinding: usize,
	#[serde(skip)]
	frames: Vec<Vec<Address>>,
}

impl Value {
	fn bits(self) -> Result<u128> {
		match self {
			Self::Bits(n) => Ok(n),
			_ => Err(Failure::InvalidMir),
		}
	}
}

impl Program {
	fn copy(&mut self, at: Address) -> Result<Value> {
		let value = self.arena.read(at)?;
		match value {
			Value::Bits(n) => return Ok(Value::Bits(*n)),
			Value::Ref(p) => return Ok(Value::Ref(*p)),
			_ => (),
		}
		match value.clone() {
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

	fn option(&mut self, value: Option<Value>) -> Value {
		Value::Enum(
			VariantIdx(value.is_some() as usize),
			value.map(|v| self.arena.alloc(Some(v))).into_iter().collect(),
		)
	}
	fn fields(&mut self, values: Vec<Value>) -> Value {
		Value::Fields(values.into_iter().map(|value| self.arena.alloc(Some(value))).collect())
	}

	fn drop_slot(&mut self, at: Address, ty: DropId) -> Result<()> {
		let mut panic = None;
		self.drop_field(at, ty, &mut panic)?;
		if let Some(span) = panic {
			self.span = span;
			return Err(Failure::Panic);
		}
		Ok(())
	}
	fn drop_place(&mut self, at: Address, ty: DropId) -> Result<()> {
		if matches!(self.arena.read(at), Err(Trap::UseAfterMove)) {
			return Ok(());
		}
		let mut panic = None;

		if let Value::Boxed(inner) = self.arena.read(at)?
			&& let Ok(Value::Dyn(_, env, drop)) = self.arena.read(*inner)
		{
			let (inner, env, drop) = (*inner, *env, *drop);
			self.arena.take(at)?;
			self.arena.end(inner)?;
			self.drop_field(env, drop, &mut panic)?;
			if let Some(span) = panic {
				self.span = span;
				return Err(Failure::Panic);
			}
			return Ok(());
		}
		let Some(id) = ty else {
			let value = self.arena.take(at)?;
			return self.arena.discard(value);
		};
		if let Some(dtor) = self.drops[id].destructor {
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
			Value::Shared(ptr) => (0, std::rc::Rc::into_inner(ptr).into_iter().collect()),
			Value::Mutex(lock) => (0, vec![lock.field]),
			Value::RefCell(field, _) => (0, vec![field]),
			Value::Borrow(owner, delta) => {
				let Value::RefCell(field, count) = self.arena.read(owner)? else {
					return Err(Failure::InvalidMir);
				};
				self.arena
					.replace(owner, Some(Value::RefCell(*field, *count - delta)))?;
				(0, vec![])
			}
			Value::Guard(at, was_panicking) => {
				let Value::Mutex(mut lock) = self.arena.take(at)? else {
					return Err(Failure::InvalidMir);
				};
				lock.held = false;
				lock.poisoned |= self.unwinding != 0 && !was_panicking;
				self.arena.store(at, Value::Mutex(lock))?;
				(0, vec![])
			}
			Value::Table(table) => (0, table.iter().copied().collect()),
			Value::Map(nodes) => {
				for node in nodes {
					self.drop_field(node.key, self.drops[id].fields[0][0], &mut panic)?;
					if let Some(at) = node.value {
						self.drop_field(at, self.drops[id].fields[0][1], &mut panic)?
					}
				}
				(0, vec![])
			}
			Value::Entry(entry) if entry.found.is_err() => (0, vec![entry.key]),
			_ => (0, vec![]),
		};
		for (i, field) in fields.into_iter().enumerate() {
			let plan = &self.drops[id];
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
	fn drop_field(&mut self, field: Address, ty: DropId, panic: &mut Option<usize>) -> Result<()> {
		let pending = usize::from(panic.is_some());
		self.unwinding += pending;
		let result = self.drop_place(field, ty);
		self.unwinding -= pending;
		match result {
			Err(Failure::Panic) if panic.is_some() => return Err(Failure::DoublePanic),
			Err(Failure::Panic) => *panic = Some(self.span),
			other => other?,
		}
		self.arena.end(field)?;
		Ok(())
	}

	// A shim owns its temporaries until it returns them to the MIR caller.
	fn cleanup(&mut self, slots: impl IntoIterator<Item = (Address, DropId)>) -> Result<()> {
		let span = self.span;
		let mut panic = Some(span);
		for (at, drop) in slots {
			self.drop_field(at, drop, &mut panic)?;
		}
		self.span = span;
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
		receiver: Receiver,
		target: Option<usize>,
		owned: bool,
		mut env: Value,
		mut args: Vec<Value>,
	) -> Result<Value> {
		let mut borrowed = !owned;
		for _ in 0..receiver.depth {
			if borrowed {
				let Value::Ref(at) = env else {
					return Err(Failure::InvalidMir);
				};
				env = self.arena.read(at)?.clone();
			}
			borrowed = true;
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
		if let Some((once, ty)) = receiver.closure {
			if !borrowed && !once {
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

	fn call(&mut self, instance: usize, args: Vec<Value>) -> Result<Value> {
		let frame = self.frame(instance);
		for (at, arg) in frame.iter().skip(1).zip(args) {
			self.arena.store(*at, arg)?
		}
		self.execute_frame(instance, frame)
	}

	fn frame(&mut self, instance: usize) -> Vec<Address> {
		let mut frame = self.frames.pop().unwrap_or_default();
		let len = self.graph[instance].locals;
		if frame.len() < len {
			frame.resize_with(len, || self.arena.alloc(None));
		}
		frame
	}

	fn execute_frame(&mut self, instance: usize, mut frame: Vec<Address>) -> Result<Value> {
		let function = self.graph[instance].clone();
		let locals = &mut frame[..function.locals];
		let mut unwinding = None;
		let mut pc = 0;
		let result = loop {
			let op = &function.code[pc];
			self.span = op.span;
			pc += 1;
			let (end, cleanup) = match &op.kind {
				Instruction::Move(dst, src) => {
					let value = self.arena.take(locals[*src])?;
					self.arena.store(locals[*dst], value)?;
					continue;
				}
				Instruction::Borrow(dst, src) => {
					self.arena.store(locals[*dst], Value::Ref(locals[*src]))?;
					continue;
				}
				Instruction::Assign(index) => {
					let (path, expr) = &function.assignments[*index];
					let value = self.rvalue(locals, expr)?;
					self.write(locals, path, value)?;
					continue;
				}
				Instruction::Assume(arg) => {
					if self.scalar(locals, arg)? == 0 {
						return Err(Trap::InvalidAssumption.into());
					}
					continue;
				}
				Instruction::Reset(local) => {
					if let Some(old) = self.arena.reset(&mut locals[*local])? {
						self.arena.discard(old)?
					}
					continue;
				}
				Instruction::End(index, cleanup) => (&function.ends[*index], *cleanup),
			};
			if matches!(end, End::Return) {
				break if let Some(span) = unwinding {
					self.span = span;
					Err(Failure::Panic)
				} else if function.unit {
					Ok(Value::Fields(vec![]))
				} else {
					Ok(self.arena.take(locals[0])?)
				};
			}
			pc = match self.terminator(locals, end) {
				Err(Failure::Panic) if unwinding.is_some() => break Err(Failure::DoublePanic),
				Err(Failure::Panic) if let Some(target) = cleanup => {
					unwinding = Some(self.span);
					self.unwinding += 1;
					target
				}
				Err(e) => break Err(e),
				Ok(next) => next,
			};
		};
		if unwinding.is_some() {
			self.unwinding -= 1;
		}
		for at in locals {
			if let Some(old) = self.arena.reset(at)? {
				self.arena.discard(old)?
			}
		}
		self.frames.push(frame);
		result
	}

	fn terminator(&mut self, locals: &[Address], end: &End) -> Result<usize> {
		Ok(match end {
			End::Jump(next) => *next,
			End::Switch(input, targets, otherwise) => {
				let value = self.scalar(locals, input)?;
				targets
					.iter()
					.find(|(n, _)| *n == value)
					.map_or(*otherwise, |(_, b)| *b)
			}
			End::Assert(input, expected, next, assertion) => {
				if self.scalar(locals, input)? != u128::from(*expected) {
					self.panic_message = Some(match &**assertion {
						Assertion::Message(m) => m.clone(),
						Assertion::Bounds(len, index) => format!(
							"index out of bounds: the len is {} but the index is {}",
							self.scalar(locals, len)?,
							self.scalar(locals, index)?
						),
					});
					return Err(Failure::Panic);
				}
				*next
			}
			End::Drop(path, ty, next) => {
				match self.locate(locals, path)? {
					Location::Slot(at) => self.drop_place(at, *ty)?,
					Location::View(s) => {
						let inner = ty.and_then(|id| self.drops[id].element.flatten());
						for at in self.elements(s)?.to_vec() {
							self.drop_place(at, inner)?
						}
					}
				}
				*next
			}
			End::Call(call, inputs, dest) => {
				let site = self.span;
				let result = if let Call::Function(callee) = call {
					let frame = self.frame(*callee);
					for (i, input) in inputs.iter().enumerate() {
						let arg = self.operand(locals, input)?;
						self.arena.store(frame[i + 1], arg)?;
					}
					self.execute_frame(*callee, frame)?
				} else {
					let mut args = Vec::with_capacity(inputs.len());
					for input in inputs {
						args.push(self.operand(locals, input)?)
					}
					self.dispatch(call.clone(), locals, args)?
				};
				self.span = site;
				let (path, next) = dest.as_ref().ok_or(Failure::InvalidMir)?;
				self.write(locals, path, result)?;
				*next
			}
			End::Abort | End::Return => return Err(Failure::InvalidMir),
		})
	}

	fn dispatch(&mut self, call: Call, locals: &[Address], args: Vec<Value>) -> Result<Value> {
		Ok(match call {
			Call::SplitBytes(advance) => self.split_bytes(advance, args)?,
			Call::Map(layout, op) => self.map_op(layout, op, args)?,
			Call::MapEntry(default, drop) => self.map_entry(default, drop, args)?,
			Call::MapLen => {
				let Value::Ref(at) = args[0] else {
					return Err(Failure::InvalidMir);
				};
				let Value::Map(v) = self.arena.read(at)? else {
					return Err(Failure::InvalidMir);
				};
				Value::Bits(v.len() as u128)
			}
			Call::Shared(op) => self.shared(op, args)?,
			Call::Hash(op) => self.hash_op(op, args)?,
			Call::Iter(op) => self.iter(op, args)?,
			Call::BoxFree => {
				let Value::Ref(at) = args[0] else {
					return Err(Failure::InvalidMir);
				};
				let value = self.arena.take(at)?;
				self.arena.discard(value)?;
				Value::Fields(vec![])
			}
			Call::BoxNew => Value::Boxed(self.arena.alloc(args.into_iter().next())),
			Call::Atomic(int, op) => self.atomic(int, op, &args)?,
			Call::Function(callee) => self.call(callee, args)?,
			Call::Format(op) => self.format_op(op, args)?,
			Call::PanicLiteral(message) => {
				self.panic_message = Some(message);
				return Err(Failure::Panic);
			}
			Call::Panic => {
				self.panic_message = match args.first() {
					Some(arg @ Value::Arguments(..)) => Some(self.format_args(arg)?),
					Some(arg @ Value::Slice(_)) => {
						Some(String::from_utf8(self.bytes(arg)?).map_err(|_| Failure::InvalidMir)?)
					}
					_ => None,
				};
				return Err(Failure::Panic);
			}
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
			Call::Position(target) => {
				let mut args = args.into_iter();
				let iter = args.next().ok_or(Failure::InvalidMir)?;
				let env = self.arena.alloc(args.next());
				let mut i = 0;
				let result = loop {
					let Value::Enum(index, fields) = self.dispatch(Call::SliceNext, &[], vec![iter.clone()])? else {
						return Err(Failure::InvalidMir);
					};
					if index.0 == 0 {
						break None;
					}
					let arg = self.arena.end(fields[0])?.ok_or(Trap::UseAfterMove)?;
					if self
						.invoke(self.targets[target].0, Some(target), false, Value::Ref(env), vec![arg])?
						.bits()?
						!= 0
					{
						break Some(Value::Bits(i));
					}
					i += 1;
				};
				self.arena.release(env)?;
				self.option(result)
			}
			Call::SliceIter => Value::SliceIter(self.view(&args[0])?),
			Call::SliceNext | Call::SliceBack => {
				let [Value::Ref(at)] = args.as_slice() else {
					return Err(Failure::InvalidMir);
				};
				let Value::SliceIter(mut slice) = self.arena.read(*at)?.clone() else {
					return Err(Failure::InvalidMir);
				};
				let back = matches!(call, Call::SliceBack);
				let elements = self.elements(slice)?;
				if let Some(&first) = if back { elements.last() } else { elements.first() } {
					if !back {
						slice.start += 1;
					}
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
			Call::RangeNext(int) => {
				let [Value::Ref(at)] = args.as_slice() else {
					return Err(Failure::InvalidMir);
				};
				let Value::Fields(fields) = self.arena.read(*at)? else {
					return Err(Failure::InvalidMir);
				};
				let (lo, hi) = (fields[0], fields[1]);
				let start = self.arena.read(lo)?.clone().bits()?;
				let end = self.arena.read(hi)?.clone().bits()?;
				let more = if int.signed {
					int.extend(start) < int.extend(end)
				} else {
					start < end
				};
				if more {
					self.arena
						.replace(lo, Some(Value::Bits(int.truncate(start.wrapping_add(1)))))?;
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
			Call::Tag(tags) => {
				let Value::Ref(at) = args[0] else {
					return Err(Failure::InvalidMir);
				};
				let Value::Enum(index, _) = self.arena.read(at)? else {
					return Err(Failure::InvalidMir);
				};
				Value::Bits(tags[index.0])
			}
			Call::Unreachable => return Err(Trap::InvalidAssumption.into()),
			Call::TrailingZeros(width) => Value::Bits(args[0].clone().bits()?.trailing_zeros().min(width).into()),
			Call::NonZeroNew => {
				let n = args[0].clone().bits()?;
				if n == 0 {
					Value::Enum(VariantIdx(0), vec![])
				} else {
					Value::Enum(VariantIdx(1), vec![self.arena.alloc(Some(Value::Bits(n)))])
				}
			}
			Call::NonZeroGet => {
				let mut value = args.into_iter().next().ok_or(Failure::InvalidMir)?;
				while let Value::Fields(fields) = value {
					value = self.arena.end(fields[0])?.ok_or(Trap::UseAfterMove)?;
				}
				Value::Bits(value.bits()?)
			}
			Call::ArrayMap(target) => {
				let mut args = args.into_iter();
				let Some(Value::Fields(items)) = args.next() else {
					return Err(Failure::InvalidMir);
				};
				let env = self.arena.alloc(args.next());
				let mut mapped = Vec::new();
				for at in items {
					let value = self.arena.end(at)?.ok_or(Trap::UseAfterMove)?;
					mapped.push(self.invoke(
						self.targets[target].0,
						Some(target),
						false,
						Value::Ref(env),
						vec![value],
					)?);
				}
				self.arena.release(env)?;
				self.fields(mapped)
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
			Call::Dynamic | Call::Invoke { .. } => {
				let dispatch = call;
				let mut values = args.into_iter();
				let env = values.next().ok_or(Failure::InvalidMir)?;
				let Some(Value::Fields(tuple)) = values.next() else {
					return Err(Failure::InvalidMir);
				};
				let args = tuple
					.into_iter()
					.map(|at| self.arena.end(at)?.ok_or(Failure::InvalidMir))
					.collect::<Result<Vec<_>>>()?;
				if let Call::Invoke {
					receiver,
					target,
					owned,
				} = dispatch
				{
					self.invoke(receiver, target, owned, env, args)?
				} else {
					let Value::Ref(mut at) = env else {
						return Err(Failure::InvalidMir);
					};
					while let Value::Ref(next) | Value::Boxed(next) = self.arena.read(at)? {
						at = *next;
					}
					let Value::Dyn(index, address, _) = *self.arena.read(at)? else {
						return Err(Failure::InvalidMir);
					};
					self.invoke(self.targets[index].0, Some(index), false, Value::Ref(address), args)?
				}
			}
			Call::Indirect(func) => {
				let pointer = self.operand(locals, &func)?;
				self.indirect(pointer, args)?
			}
			Call::Unwrap(error) => {
				let mut args = args.into_iter();
				let Some(Value::Enum(variant, fields)) = args.next() else {
					return Err(Failure::InvalidMir);
				};
				if variant.as_usize() != usize::from(error.is_none()) {
					let mut message: String = if let Some(message) = args.next() {
						String::from_utf8(self.bytes(&message)?).map_err(|_| Failure::InvalidMir)?
					} else if error.is_some() {
						"called `Result::unwrap()` on an `Err` value".into()
					} else {
						"called `Option::unwrap()` on a `None` value".into()
					};
					if let Some((ty, method)) = error {
						if let Some(method) = method {
							let site = self.span;
							message.push_str(": ");
							message.push_str(&self.render(method, fields[0], std::fmt::FormattingOptions::new())?);
							self.span = site;
						}
						let mut panic = Some(self.span);
						self.drop_field(fields[0], ty, &mut panic)?;
						self.span = panic.unwrap();
					}
					self.panic_message = Some(message);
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
			Value::Boxed(at) | Value::Dyn(_, at, _) => self.release(at)?,
			Value::Shared(ptr) => {
				if let Some(inner) = std::rc::Rc::into_inner(ptr) {
					self.release(inner)?
				}
			}
			Value::Mutex(lock) => self.release(lock.field)?,
			Value::RefCell(field, _) => self.release(field)?,
			Value::Map(nodes) => {
				for n in nodes {
					self.release(n.key)?;
					if let Some(at) = n.value {
						self.release(at)?
					}
				}
			}
			Value::Entry(entry) if entry.found.is_err() => self.release(entry.key)?,
			Value::Table(table) => {
				for &at in table.iter() {
					self.release(at)?
				}
			}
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
