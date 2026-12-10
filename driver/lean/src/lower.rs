//! MIR to Lean: each reached function's blocks become straight-line Lean statements
//! between branches, which [`crate::structure`] nests into a `do` block.
//!
//! The subset is value-style code: a shared reference is the value it points to, and a
//! mutable reference is the place it borrows, written back after each call it is passed
//! to, or a [`Lens`] into it, such as the value at a map's key. Borrowck's exclusivity makes
//! all three exact. Anything else is refused with its span.

use std::collections::{BTreeSet, HashMap, HashSet, VecDeque};

use rustc_abi::{ExternAbi, FieldIdx, VariantIdx};
use rustc_hir::def::DefKind;
use rustc_hir::def_id::{CrateNum, DefId, DefIndex, LOCAL_CRATE};
use rustc_hir::definitions::DefPathData;
use rustc_middle::mir::interpret::{GlobalAlloc, GlobalId, Scalar};
use rustc_middle::mir::{
	self, AggregateKind, AssertKind, BasicBlock, BinOp, Body, BorrowKind, CastKind, Local, Operand, Place,
	ProjectionElem, Rvalue, StatementKind, TerminatorKind, UnOp, VarDebugInfoContents,
};
use rustc_middle::ty::adjustment::PointerCoercion;
use rustc_middle::ty::{self, CallerBoundsIterator as _, Interner as _, Ty, TyCtxt, TypeVisitableExt, TypingEnv};

type GenericArgsRef<'tcx> = ty::GenericArgs<'tcx>;
use rustc_span::Span;

use rust2_driver::builtin_derived;

use crate::structure::{self, Ex, Node, Op, Term, Var};

mod compare;
mod fmt;
mod model;
mod utf8;

/// A construct outside the subset, at its span.
pub struct Refusal {
	pub span: Span,
	pub msg: String,
}

type R<T> = Result<T, Refusal>;

fn refuse<T>(span: Span, msg: impl Into<String>) -> R<T> {
	Err(Refusal { span, msg: msg.into() })
}

/// What a crate's translation found.
pub struct Extraction {
	/// Each crate it reached, after the crates it calls.
	pub crates: Vec<Module>,
	/// How many functions it reached.
	pub reached: usize,
	/// Each reached function's Rust path, and whether it translated.
	pub outcomes: Vec<(String, bool)>,
	pub refusals: Vec<Refusal>,
	/// The roots that named no function, which is an error.
	pub unmatched: Vec<String>,
}

/// One crate's translation, written to its own file.
pub struct Module {
	/// The crate's name, which its items are named under.
	pub krate: String,
	/// Whether it is the package's.
	pub local: bool,
	/// The crates whose items it names.
	pub imports: Vec<String>,
	/// Its types' and traits' Lean definitions.
	pub types: Vec<String>,
	/// The functions it translated, each after those it calls, as Lean definitions.
	pub fns: Vec<String>,
}

/// Translate every function `roots` names, in the package as `crate::path` or in a
/// dependency as `dep::path`, and what they reach.
pub fn extract(tcx: TyCtxt<'_>, roots: &[String]) -> Extraction {
	let mut cx = Cx {
		tcx,
		krate: LOCAL_CRATE,
		adts: Vec::new(),
		adt_seen: HashSet::new(),
		adt_visiting: HashSet::new(),
		traits: HashMap::new(),
		dyn_traits: HashSet::new(),
		modules: HashMap::new(),
		classes: HashMap::new(),
		imports: Default::default(),
		root_names: Default::default(),
		shapes: HashMap::new(),
		refusals: Vec::new(),
		recursive: HashSet::new(),
		lowering: HashSet::new(),
		order: Vec::new(),
		implicit_calls: HashMap::new(),
		instanced: HashSet::new(),
		waiting: Vec::new(),
		utf8_fields: HashMap::new(),
		lens_closures: HashMap::new(),
		stateful: HashSet::new(),
		env: TypingEnv::fully_monomorphized(),
		owner: None,
	};
	// The package's functions, and each dependency's a root names by its crate.
	let mut candidates: Vec<DefId> = tcx.hir_body_owners().map(|d| d.to_def_id()).collect();
	for &krate in tcx.crates(()) {
		let name = tcx.crate_name(krate);
		if sysroot(tcx, krate) || !roots.iter().any(|r| r.split("::").next() == Some(name.as_str())) {
			continue;
		}
		let n = rustc_metadata::creader::CStore::from_tcx(tcx).num_def_ids_untracked(krate);
		candidates.extend((0..n).map(|i| DefId {
			krate,
			index: DefIndex::from_usize(i),
		}));
	}
	let mut start = Vec::new();
	let mut matched = vec![false; roots.len()];
	for did in candidates {
		if !matches!(tcx.def_kind(did), DefKind::Fn | DefKind::AssocFn) {
			continue;
		}
		if cx.skipped(did) {
			continue;
		}
		// A dependency's bodiless function, which only a path naming it exactly reaches, to be
		// refused at its span.
		let no_body = bodiless(tcx, did);
		let path = match did.is_local() {
			true => format!("crate::{}", cx.rust_path(did)),
			false => cx.rust_path(did),
		};
		let mut hit = false;
		for (root, m) in roots.iter().zip(&mut matched) {
			if path == *root || (!no_body && path.starts_with(&format!("{root}::"))) {
				*m = true;
				hit = true;
			}
		}
		if hit {
			start.push(did);
		}
	}
	for did in start {
		cx.lower(did);
	}
	let order = std::mem::take(&mut cx.order);
	// A function calling one refused, or one written in it, such as a closure, is refused too,
	// since it stands on a translation the census cannot vouch for: one in a recursion cycle
	// with it, or translated before it, is not yet.
	// Each records the refused callee it stands on, which the census names.
	let callees: HashMap<DefId, Vec<DefId>> = order
		.iter()
		.map(|&did| {
			let mut callees = cx.callees(did);
			callees.extend(cx.implicit_calls.get(&did).into_iter().flatten());
			(did, callees)
		})
		.collect();
	let mut through: HashMap<DefId, DefId> = HashMap::new();
	loop {
		let mut changed = false;
		for &did in &order {
			if cx.shapes[&did].failed {
				continue;
			}
			if let Some(&callee) = callees[&did]
				.iter()
				.find(|c| cx.shapes.get(c).is_some_and(|s| s.failed))
			{
				cx.shapes.get_mut(&did).expect("ordered functions have shapes").failed = true;
				through.insert(did, callee);
				changed = true;
			}
		}
		if !changed {
			break;
		}
	}
	// A closure counts toward the function it is written in, and names it as the callee it
	// stands on.
	let named = |mut did: DefId| {
		while tcx.is_closure_like(did) {
			did = tcx.parent(did);
		}
		cx.rust_path(did)
	};
	let outcomes: Vec<(String, bool)> = order
		.iter()
		.filter(|&&did| !tcx.is_closure_like(did))
		.map(|&did| {
			let path = cx.rust_path(did);
			// Through its own closures to the first refused callee outside it; one refused by
			// its own closure's refusal has that line instead.
			let mut callee = through.get(&did).copied();
			let mut seen = HashSet::new();
			while let Some(c) = callee
				&& named(c) == path
				&& seen.insert(c)
			{
				callee = through.get(&c).copied();
			}
			match callee.map(named).filter(|c| *c != path) {
				Some(callee) => (format!("{path} (calls {callee})"), false),
				None => (path, !cx.shapes[&did].failed),
			}
		})
		.collect();
	for did in cx.adts.clone() {
		cx.krate = did.krate;
		match cx.adt_text(did) {
			Ok(text) => cx.module(did.krate).types.push(text),
			Err(refusal) => cx.refusals.push(refusal),
		}
	}
	// Classes after the types they name, which a crate's own types are.
	let mut modules: Vec<(CrateNum, Module)> = cx.modules.drain().collect();
	modules.sort_by(|a, b| a.1.krate.cmp(&b.1.krate));
	for (krate, module) in &mut modules {
		module.types.extend(cx.classes.remove(krate).unwrap_or_default());
	}
	let imports = cx.imports.into_inner();
	let mut crates = Vec::new();
	// Each after the crates it names, which name no crate that names them.
	while !modules.is_empty() {
		let ready = modules
			.iter()
			.position(|(krate, _)| {
				imports
					.get(krate)
					.is_none_or(|i| i.iter().all(|d| !modules.iter().any(|(k, _)| k == d)))
			})
			.expect("crates name each other acyclically");
		let (krate, mut module) = modules.remove(ready);
		let mut names: Vec<String> = imports
			.get(&krate)
			.into_iter()
			.flatten()
			.map(|d| tcx.crate_name(*d).to_string())
			.collect();
		names.sort();
		module.imports = names;
		crates.push(module);
	}
	Extraction {
		crates,
		reached: outcomes.len(),
		outcomes,
		refusals: cx.refusals,
		unmatched: roots
			.iter()
			.zip(&matched)
			.filter(|(_, m)| !**m)
			.map(|(r, _)| r.clone())
			.collect(),
	}
}

/// How a translated function is called.
struct Shape {
	/// Whether its Lean definition runs in `Rust.M`.
	monadic: bool,
	failed: bool,
	clones: BTreeSet<u32>,
}

/// The `Iterator` methods that read every item, which drain an iterator written in a translated
/// crate through its `next`.
const DRAINS: [&str; 5] = ["count", "collect", "sum", "min", "min_by_key"];

/// How a value becomes the list of what it iterates.
#[derive(Clone, Copy)]
enum Items {
	/// An iterator, which is its list.
	Same,
	/// A range, which a function makes the list of its items.
	Range(&'static str),
	/// A collection, whose items a method suffix on it reads, such as `.toList`, and a function.
	Collection(&'static str, &'static str),
}

pub(crate) struct Cx<'tcx> {
	pub tcx: TyCtxt<'tcx>,
	/// The crate whose file is being written, which names its own items without its name.
	krate: CrateNum,
	adts: Vec<DefId>,
	/// Types queued with every field checked.
	adt_seen: HashSet<DefId>,
	/// Types whose fields are being checked.
	adt_visiting: HashSet<DefId>,
	shapes: HashMap<DefId, Shape>,
	refusals: Vec<Refusal>,
	/// Functions that call themselves, which are refused.
	recursive: HashSet<DefId>,
	/// Translated traits a bound names, each translated to a Lean class, or refused.
	traits: HashMap<DefId, bool>,
	/// Traits used through a shared reference or an `Arc`.
	dyn_traits: HashSet<DefId>,
	/// Each crate's translation so far.
	modules: HashMap<CrateNum, Module>,
	/// Each crate's classes, after its types, which they name.
	classes: HashMap<CrateNum, Vec<String>>,
	/// The crates each crate's file names items of, which it imports.
	imports: std::cell::RefCell<HashMap<CrateNum, BTreeSet<CrateNum>>>,
	/// Each crate's names a variable would shadow: its root's items', which begin the Lean
	/// names of its other items, and every dependency's, which begins the names of its items.
	root_names: std::cell::RefCell<HashMap<CrateNum, HashSet<String>>>,
	/// For each closure that returns a `&mut` into its `&mut` argument, the steps from that
	/// argument to what it returns, as [`Lens::steps`], each key one the closure returns.
	lens_closures: HashMap<DefId, Vec<Proj>>,
	/// The closures that change what they capture, whose definitions return what they capture
	/// after their result, as a function's `&mut` parameters.
	stateful: HashSet<DefId>,
	/// Definitions being lowered and the order in which their dependencies finished.
	lowering: HashSet<DefId>,
	order: Vec<DefId>,
	/// Calls made through a dictionary built during lowering, or a Lean instance.
	implicit_calls: HashMap<DefId, Vec<DefId>>,
	/// The types whose hand-written comparisons' instances are written.
	instanced: HashSet<DefId>,
	/// The types holding one with a hand-written comparison whose derived instances wait for
	/// its instances.
	waiting: Vec<DefId>,
	/// Whether every value of a type holds UTF-8 in a byte array up to a length, by `utf8.rs`.
	utf8_fields: HashMap<utf8::Field, Result<(), String>>,
	/// The typing environment of the function being translated, whose bounds a projection on
	/// its type parameters normalizes under, such as `K: Sized` for `<Keys<K, V> as Iterator>::Item`.
	env: TypingEnv<'tcx>,
	/// The function whose environment [`Self::env`] is, whose own parameters bounded by `Fn` are
	/// Lean functions.
	owner: Option<DefId>,
}

impl<'tcx> Cx<'tcx> {
	fn skipped(&self, did: DefId) -> bool {
		skipped(self.tcx, did)
	}

	/// Whether `did` is translated from its MIR rather than modeled.
	fn translated(&self, did: DefId) -> bool {
		translated(self.tcx, did)
	}

	fn destructor(&self, ty: Ty<'tcx>) -> Option<DefId> {
		match ty.kind() {
			ty::Adt(def, _) if self.translated(def.did()) => self.tcx.adt_destructor(def.did()).map(|d| d.did),
			_ => None,
		}
	}

	fn contains_destructor(&self, ty: Ty<'tcx>) -> bool {
		ty.walk()
			.any(|a| a.as_type().is_some_and(|t| self.destructor(t).is_some()))
	}

	/// The translation of crate `krate` so far.
	fn module(&mut self, krate: CrateNum) -> &mut Module {
		let tcx = self.tcx;
		self.modules.entry(krate).or_insert_with(|| Module {
			krate: tcx.crate_name(krate).to_string(),
			local: krate == LOCAL_CRATE,
			imports: Vec::new(),
			types: Vec::new(),
			fns: Vec::new(),
		})
	}

	/// `name`, of an item of crate `krate`, as the crate being written names it: under the
	/// crate's name from the root namespace, if it is another's, which its file then imports.
	/// From the root, since a module of the writing crate may share the crate's name.
	fn qualify(&self, krate: CrateNum, name: String) -> String {
		if krate == self.krate {
			return name;
		}
		self.imports.borrow_mut().entry(self.krate).or_default().insert(krate);
		format!(
			"_root_.{}.{name}",
			structure::ident(self.tcx.crate_name(krate).as_str())
		)
	}

	/// The names a variable in crate `krate`'s translation would shadow.
	fn root_names(&self, krate: CrateNum) -> std::cell::Ref<'_, HashSet<String>> {
		let tcx = self.tcx;
		if !self.root_names.borrow().contains_key(&krate) {
			self.root_names.borrow_mut().entry(krate).or_insert_with(|| {
				let first = |did: DefId| Some(tcx.def_path(did).data.first()?.data.get_opt_name()?.to_string());
				let mut names: HashSet<String> = match krate == LOCAL_CRATE {
					true => tcx
						.hir_crate_items(())
						.definitions()
						.filter_map(|d| first(d.to_def_id()))
						.collect(),
					false => {
						let n = rustc_metadata::creader::CStore::from_tcx(tcx).num_def_ids_untracked(krate);
						(0..n)
							.filter_map(|i| {
								first(DefId {
									krate,
									index: DefIndex::from_usize(i),
								})
							})
							.collect()
					}
				};
				names.extend(
					tcx.crates(())
						.iter()
						.filter(|&&k| !sysroot(tcx, k))
						.map(|&k| structure::ident(tcx.crate_name(k).as_str())),
				);
				names
			});
		}
		std::cell::Ref::map(self.root_names.borrow(), |r| &r[&krate])
	}

	/// Generic parameter `name` of an item of crate `krate`, as that crate's translation names
	/// it: with a `''` where it would hide a name the emitted code uses unqualified, a Lean
	/// name such as `Char` or an item at the crate's root such as a type. Only a generic takes
	/// two: an item of a Lean name takes one, and a Rust name none.
	fn param(&self, krate: CrateNum, name: rustc_span::Symbol) -> String {
		let lean = structure::ident(name.as_str());
		let hides = structure::LEAN_NAMES.contains(&lean.as_str()) || self.root_names(krate).contains(&lean);
		// The suffix goes inside a keyword's escape: `«local»''` is not one identifier.
		match hides {
			true => structure::ident(&format!("{name}''")),
			false => lean,
		}
	}

	/// The Lean names of the type and const parameters [`Cx::binders`] binds at `did`, in order.
	fn generic_names(&self, did: DefId) -> Vec<String> {
		all_params(self.tcx, did)
			.iter()
			.filter(|p| !matches!(p.kind, ty::GenericParamDefKind::Lifetime) && !self.fn_param(did, p))
			.map(|p| self.param(did.krate, p.name))
			.collect()
	}

	/// The item's Rust path, as `--start-from` names it: within the package for the package's,
	/// and from its crate's name for a dependency's.
	fn rust_path(&self, did: DefId) -> String {
		if self.tcx.is_closure_like(did) {
			let n = self.tcx.def_key(did).disambiguated_data.disambiguator;
			return format!("{}::{{closure#{n}}}", self.rust_path(self.tcx.parent(did)));
		}
		let mut parts = self.module_path(did);
		if let Some(impl_id) = self.tcx.impl_of_assoc(did) {
			let self_ty = self.tcx.type_of(impl_id).instantiate_identity().skip_norm_wip();
			if let ty::Adt(def, _) = self_ty.kind() {
				// A method is named under its type, wherever in the type's crate its `impl` is.
				if def.did().krate == did.krate {
					parts = self.module_path(def.did());
				}
				parts.push(self.tcx.item_name(def.did()).to_string());
			}
		}
		parts.push(self.tcx.item_name(did).to_string());
		if !did.is_local() {
			parts.insert(0, self.tcx.crate_name(did.krate).to_string());
		}
		parts.join("::")
	}

	/// The modules the item is in, from the crate root.
	fn module_path(&self, did: DefId) -> Vec<String> {
		let path = self.tcx.def_path(did);
		let mut parts = Vec::new();
		for data in &path.data[..path.data.len().saturating_sub(1)] {
			match data.data {
				DefPathData::TypeNs(sym) => parts.push(sym.to_string()),
				DefPathData::Impl => break,
				_ => {}
			}
		}
		parts
	}

	/// The Lean name of a translated type or trait, as the crate being written names it.
	pub fn adt_name(&self, did: DefId) -> String {
		self.qualify(did.krate, self.crate_adt_name(did))
	}

	/// The Lean name of a translated type or trait within its crate.
	fn crate_adt_name(&self, did: DefId) -> String {
		let mut parts: Vec<String> = self.module_path(did).iter().map(|p| structure::ident(p)).collect();
		let item = self.tcx.item_name(did);
		let mut last = structure::ident(item.as_str());
		// A name the emitted code uses unqualified, which a body in its namespace would
		// resolve to this type instead.
		if structure::LEAN_NAMES.contains(&item.as_str()) {
			structure::prime(&mut last);
		}
		parts.push(last);
		parts.join(".")
	}

	/// The Lean name of a translated function, as the crate being written names it.
	pub fn fn_name(&self, did: DefId) -> String {
		let tcx = self.tcx;
		if tcx.is_closure_like(did) {
			let n = tcx.def_key(did).disambiguated_data.disambiguator;
			return format!("{}.closure{n}", self.fn_name(tcx.parent(did)));
		}
		let mut name = match tcx.impl_of_assoc(did) {
			Some(impl_id) => {
				let self_ty = tcx.type_of(impl_id).instantiate_identity().skip_norm_wip();
				let mut base = match self_ty.kind() {
					ty::Adt(def, _) if def.did().krate == did.krate => self.crate_adt_name(def.did()),
					_ => self.module_path(did).join("."),
				};
				if tcx.trait_impl_of_assoc(did).is_some() {
					let trait_id = tcx
						.impl_trait_ref(impl_id)
						.instantiate_identity()
						.skip_norm_wip()
						.def_id;
					base = format!("{base}.{}", tcx.item_name(trait_id));
				}
				base
			}
			// A trait's method, under its class's name, which a name Lean takes primes.
			None => match tcx.trait_of_assoc(did) {
				Some(trait_id) => self.crate_adt_name(trait_id),
				None => self.module_path(did).join("."),
			},
		};
		if !name.is_empty() {
			name.push('.');
		}
		let item = tcx.item_name(did);
		name.push_str(&structure::ident(item.as_str()));
		// A structure's own names: its fields' projections and what Lean generates.
		// Or a name the emitted code uses unqualified, which a body in this namespace would
		// resolve to the function instead.
		let clash = structure::LEAN_NAMES.contains(&item.as_str())
			|| tcx.impl_of_assoc(did).is_some_and(|imp| {
				match tcx.type_of(imp).instantiate_identity().skip_norm_wip().kind() {
					ty::Adt(def, _) => {
						def.variants().iter().any(|v| {
							v.fields
								.iter()
								.any(|f| field_ident(f) == structure::ident(item.as_str()))
								|| v.name == item
						}) || ["mk", "rec", "recOn", "casesOn", "noConfusion", "ctorIdx"].contains(&item.as_str())
					}
					_ => false,
				}
			});
		if clash {
			structure::prime(&mut name);
		}
		self.qualify(did.krate, name)
	}

	/// Write a definition after both the functions its MIR names and the ones its dictionaries use.
	fn lower(&mut self, did: DefId) {
		if self.shapes.contains_key(&did) {
			if self.lowering.contains(&did) && self.recursive.insert(did) {
				self.refusals.push(Refusal {
					span: self.tcx.def_span(did),
					msg: "recursion is not supported".into(),
				});
			}
			return;
		}
		self.shapes.insert(
			did,
			Shape {
				monadic: true,
				failed: false,
				clones: BTreeSet::new(),
			},
		);
		self.lowering.insert(did);
		for callee in self.callees(did) {
			self.lower(callee);
		}
		if !self.recursive.contains(&did) {
			let outer = (self.krate, self.env, self.owner);
			let lowered = self.function(did);
			(self.krate, self.env, self.owner) = outer;
			match lowered {
				Ok(text) => {
					self.module(did.krate).fns.push(text);
					self.instances_after(did);
				}
				Err(refusal) => {
					self.refusals.push(refusal);
					self.shapes.get_mut(&did).expect("reached function has a shape").failed = true;
				}
			}
		}
		if self.recursive.contains(&did) {
			self.shapes
				.get_mut(&did)
				.expect("recursive function has a shape")
				.failed = true;
		}
		self.lowering.remove(&did);
		self.order.push(did);
	}

	/// The translated functions `did`'s body calls: none if it has no body to translate,
	/// which [`Self::function`] refuses.
	fn callees(&self, did: DefId) -> Vec<DefId> {
		let tcx = self.tcx;
		if !tcx.is_mir_available(did) {
			return Vec::new();
		}
		let body = tcx.optimized_mir(did);
		let env = TypingEnv::post_analysis(tcx, did);
		// Every function the body names, called or passed by name, as `o.map(helper)` does.
		let mut named = FnUses {
			tcx,
			env,
			out: Vec::new(),
		};
		mir::visit::Visitor::visit_body(&mut named, body);
		let mut out = named.out;
		out.extend(self.comparison_callees(body));
		for bb in body.basic_blocks.iter() {
			// A closure's body is a function of its own, which the function hands on.
			for stmt in &bb.statements {
				if let StatementKind::Assign(assign) = &stmt.kind
					&& let Rvalue::Aggregate(kind, _) = &assign.1
					&& let AggregateKind::Closure(closure, _) = **kind
					&& self.translated(closure)
				{
					out.push(closure);
				}
			}
			// A closure called directly, from wherever it was made, is translated first, so the
			// call knows whether it can fail.
			if let TerminatorKind::Call { func, .. } = &bb.terminator().kind
				&& let ty::FnDef(callee, args) = *func.ty(body, tcx).kind()
				&& tcx.trait_of_assoc(callee).is_some_and(|t| tcx.is_fn_trait(t))
				&& let ty::Closure(closure, _) = *args.skip_binder().type_at(0).peel_refs().kind()
				&& self.translated(closure)
			{
				out.push(closure);
			}
			if let TerminatorKind::Call { func, destination, .. } = &bb.terminator().kind
				&& let ty::FnDef(callee, args) = *func.ty(body, tcx).kind()
				&& resolve_local(tcx, env, callee, args.skip_binder()).is_none()
				&& self.makes_default(callee)
			{
				// `or_default` and the like call the `Default` of what they return.
				let ty = destination.ty(body, tcx).ty;
				let ty = match ty.kind() {
					ty::Ref(_, inner, _) => *inner,
					_ => ty,
				};
				self.default_callees(env, ty, &mut out, &mut HashSet::new());
			}
		}
		// `mem::take`, called or passed by name as `o.as_mut().map(mem::take)` does, makes the
		// `Default` of what it takes.
		let mut taken = TakenByName { tcx, tys: Vec::new() };
		mir::visit::Visitor::visit_body(&mut taken, body);
		for ty in taken.tys {
			self.default_callees(env, ty, &mut out, &mut HashSet::new());
		}
		out
	}

	/// Whether `callee` is a `std` function that makes a `Default` of what it returns, which a
	/// local impl may write by hand: `Default::default` itself, or one that calls it.
	fn makes_default(&self, callee: DefId) -> bool {
		let tcx = self.tcx;
		let default = tcx.get_diagnostic_item(rustc_span::sym::Default);
		(default.is_some() && tcx.trait_of_assoc(callee) == default)
			|| (self.is_std(callee)
				&& matches!(
					tcx.item_name(callee).as_str(),
					"or_default" | "unwrap_or_default" | "get_or_insert_default"
				))
	}

	/// The translated `Default` impls written by hand that a `Default` of `ty` calls, through
	/// derived ones and tuples.
	fn default_callees(&self, env: TypingEnv<'tcx>, ty: Ty<'tcx>, out: &mut Vec<DefId>, seen: &mut HashSet<Ty<'tcx>>) {
		if !seen.insert(ty) {
			return;
		}
		match ty.kind() {
			ty::Tuple(tys) => tys.iter().for_each(|t| self.default_callees(env, t, out, seen)),
			ty::Adt(def, args) if self.translated(def.did()) => {
				if let Some((did, _)) = self.default_impl(env, ty) {
					out.push(did);
				} else if self.derives(def.did(), self.tcx.get_diagnostic_item(rustc_span::sym::Default)) {
					for f in def.all_fields() {
						self.default_callees(env, f.ty(self.tcx, *args).skip_norm_wip(), out, seen);
					}
				}
			}
			_ => {}
		}
	}

	/// The translated `Default::default` written by hand for `ty`, and its generic arguments.
	fn default_impl(&self, env: TypingEnv<'tcx>, ty: Ty<'tcx>) -> Option<(DefId, GenericArgsRef<'tcx>)> {
		let tcx = self.tcx;
		let default = tcx.get_diagnostic_item(rustc_span::sym::Default)?;
		let method = tcx
			.associated_items(default)
			.filter_by_name_unhygienic(rustc_span::Symbol::intern("default"))
			.next()?
			.def_id;
		resolve_local(tcx, env, method, tcx.mk_args(&[ty.into()]))
	}

	/// Whether a value of `ty` holds a `&mut`, or a map's entry, which is one. A closure holds
	/// what it captures, not the types its signature names.
	fn holds_mut(&self, ty: Ty<'tcx>) -> bool {
		let mut walk = ty.walk();
		while let Some(arg) = walk.next() {
			let Some(t) = arg.as_type() else { continue };
			match t.kind() {
				ty::Ref(_, _, ty::Mutability::Mut) => return true,
				ty::Closure(_, args) => {
					walk.skip_current_subtree();
					if args.as_closure().upvar_tys().iter().any(|u| self.holds_mut(u)) {
						return true;
					}
				}
				ty::Adt(def, _)
					if self.entry_handle(t)
						|| (self.std_name(def.did()) == "Entry"
							&& self.tcx.def_path_str(def.did()).contains("btree_map::")) =>
				{
					return true;
				}
				_ => {}
			}
		}
		false
	}

	/// Whether `ty` is a closure that changes what it captures, which [`Cx::stateful`] records.
	fn stateful_closure(&self, ty: Ty<'tcx>) -> bool {
		matches!(ty.kind(), ty::Closure(did, _) if self.stateful.contains(did))
	}

	/// Whether `ty` is a `btree_map::VacantEntry` or `OccupiedEntry`, which a match on an
	/// `Entry` takes out: a handle on the map, whose lens is all it is.
	fn entry_handle(&self, ty: Ty<'tcx>) -> bool {
		matches!(ty.kind(), ty::Adt(def, _)
			if matches!(self.std_name(def.did()).as_str(), "VacantEntry" | "OccupiedEntry")
				&& self.tcx.def_path_str(def.did()).contains("btree_map::"))
	}

	/// Whether the type's `PartialEq` is what Lean's instances compute: structural equality,
	/// which a derived `DecidableEq` is, down to any type whose `PartialEq` is written by hand,
	/// whose `BEq` instance calls it.
	fn structural_eq(&self, ty: Ty<'tcx>) -> bool {
		self.structural_eq_in(ty, &mut HashSet::new())
	}

	/// `structural_eq`, skipping types in `seen`, which are being checked already.
	fn structural_eq_in(&self, ty: Ty<'tcx>, seen: &mut HashSet<Ty<'tcx>>) -> bool {
		match ty.kind() {
			ty::Bool | ty::Int(_) | ty::Uint(_) | ty::Char | ty::Param(_) => true,
			ty::Tuple(tys) => tys.iter().all(|t| self.structural_eq_in(t, seen)),
			ty::Array(t, _) | ty::Slice(t) | ty::Ref(_, t, _) => self.structural_eq_in(*t, seen),
			// Its `PartialEq` compares the strings the model holds.
			ty::Str => true,
			ty::Adt(def, args) => {
				if !seen.insert(ty) {
					return true;
				}
				if self.translated(def.did()) {
					// A derived `PartialEq` calls each field's, which must be structural too, or
					// written by hand, as the Lean instance it has.
					self.custom_eq(def.did()).is_some()
						|| self.derives_partial_eq(def.did())
							&& def
								.all_fields()
								.all(|f| self.structural_eq_in(f.ty(self.tcx, *args).skip_norm_wip(), seen))
				} else {
					self.std_container(def.did(), args)
						.is_some_and(|mut tys| tys.all(|t| self.structural_eq_in(t, seen)))
				}
			}
			_ => false,
		}
	}

	/// Whether `did` is `BTreeMap` or `BTreeSet`, whose model records whether it ever held an
	/// item.
	fn btree(&self, did: DefId) -> bool {
		matches!(self.std_name(did).as_str(), "BTreeMap" | "BTreeSet")
	}

	/// Whether `ty`'s Lean type has no `DecidableEq` and is compared by `==`: it holds a
	/// `BTreeMap` or `BTreeSet`, whose `==` skips the flag Lean's `=` sees, or a type whose
	/// `PartialEq` or `Ord` is written by hand.
	fn beq_only(&self, ty: Ty<'tcx>) -> bool {
		self.holds_map_in(ty, &mut HashSet::new()) || self.holds_custom(ty)
	}

	fn holds_map_in(&self, ty: Ty<'tcx>, seen: &mut HashSet<DefId>) -> bool {
		ty.walk().filter_map(|a| a.as_type()).any(|t| match t.kind() {
			ty::Adt(def, _) if self.btree(def.did()) => true,
			ty::Adt(def, _) if self.translated(def.did()) => {
				let tcx = self.tcx;
				let args = ty::GenericArgs::identity_for_item(tcx, def.did());
				// A field an associated type names is the type it normalizes to, as Lean's is.
				let env = TypingEnv::post_analysis(tcx, def.did());
				seen.insert(def.did())
					&& def.all_fields().any(|f| {
						let fty = f.ty(tcx, args).skip_norm_wip();
						let fty = tcx
							.try_normalize_erasing_regions(env, ty::Unnormalized::new_wip(fty))
							.unwrap_or(fty);
						self.holds_map_in(fty, seen)
					})
			}
			_ => false,
		})
	}

	/// Whether the type's `Ord` is the lexicographic order Lean derives, and its
	/// `PartialOrd` agrees, so a comparison and a `BTreeMap` key order as Lean's `compare`,
	/// down to any type whose `Ord` is written by hand, whose `Ord` instance calls it.
	fn structural_ord(&self, ty: Ty<'tcx>) -> bool {
		self.structural_ord_in(ty, &mut HashSet::new())
	}

	fn structural_ord_in(&self, ty: Ty<'tcx>, seen: &mut HashSet<Ty<'tcx>>) -> bool {
		match ty.kind() {
			ty::Bool | ty::Int(_) | ty::Uint(_) | ty::Char | ty::Param(_) => true,
			ty::Tuple(tys) => tys.iter().all(|t| self.structural_ord_in(t, seen)),
			ty::Array(t, _) | ty::Slice(t) | ty::Ref(_, t, _) => self.structural_ord_in(*t, seen),
			// Byte order on UTF-8, which is Lean's code point order on a `String`, as a `String`'s
			// `Ord` orders it.
			ty::Str => true,
			ty::Adt(..) if self.string(ty) => true,
			ty::Adt(def, args) => {
				if !seen.insert(ty) {
					return true;
				}
				let tcx = self.tcx;
				if self.translated(def.did()) {
					self.custom_cmp(def.did()).is_some()
						|| self.derives(def.did(), tcx.get_diagnostic_item(rustc_span::sym::Ord))
							&& self.derives(def.did(), tcx.lang_items().partial_ord_trait())
							&& self.discriminants_in_order(*def)
							&& def
								.all_fields()
								.all(|f| self.structural_ord_in(f.ty(tcx, *args).skip_norm_wip(), seen))
				} else if self.is_cmp_ordering(def.did()) {
					true
				} else if self.std_name(def.did()) == "Result" {
					// Lean's `Except` has no `Ord`.
					false
				} else {
					self.std_container(def.did(), args)
						.is_some_and(|mut tys| tys.all(|t| self.structural_ord_in(t, seen)))
				}
			}
			_ => false,
		}
	}

	/// Whether an enum's discriminants rise in declaration order: a derived `Ord` orders
	/// variants by discriminant, and Lean's by declaration.
	fn discriminants_in_order(&self, def: ty::AdtDef<'tcx>) -> bool {
		if !def.is_enum() {
			return true;
		}
		let tcx = self.tcx;
		// Each as a `u128` that orders as the discriminant does: a signed one's sign bit flipped.
		let values: Vec<u128> = def
			.discriminants(tcx)
			.map(|(_, d)| {
				let (size, signed) = d.ty.int_size_and_signed(tcx);
				let shift = 128 - size.bits();
				match signed {
					true => ((((d.val << shift) as i128) >> shift) as u128) ^ (1 << 127),
					false => d.val,
				}
			})
			.collect();
		values.windows(2).all(|w| w[0] < w[1])
	}

	/// The traits that bound type parameter `index` of `did`.
	fn param_bounds(&self, did: DefId, index: u32) -> Vec<DefId> {
		let tcx = self.tcx;
		tcx.param_env(did)
			.caller_bounds()
			.all_clauses(tcx)
			.iter()
			.filter_map(|p| p.as_trait_clause())
			.filter(|t| matches!(t.self_ty().skip_binder().kind(), ty::Param(p) if p.index == index))
			.map(|t| t.def_id())
			.collect()
	}

	fn trait_binder(&self, did: DefId, index: u32, tr: DefId) -> String {
		let n = self
			.param_bounds(did, index)
			.iter()
			.position(|b| *b == tr)
			.expect("trait bound");
		format!("rustTrait'{index}'{n}")
	}

	/// The inputs and output of type parameter `index`'s `Fn` bound under `env`, if it has one: a
	/// value of that type is a Lean function, rather than a type the function is generic over.
	fn fn_bound(&self, env: ty::ParamEnv<'tcx>, index: u32) -> Option<(Vec<Ty<'tcx>>, Ty<'tcx>)> {
		let tcx = self.tcx;
		let fn_trait = tcx.lang_items().fn_trait()?;
		let output = tcx.lang_items().fn_once_output()?;
		let ours = |t: Ty<'tcx>| matches!(t.kind(), ty::Param(p) if p.index == index);
		let clauses: Vec<ty::Clause<'tcx>> = env.caller_bounds().all_clauses(tcx).iter().collect();
		let inputs = clauses.iter().find_map(|c| {
			let t = tcx.instantiate_bound_regions_with_erased(c.as_trait_clause()?);
			(t.def_id() == fn_trait && ours(t.self_ty())).then(|| t.trait_ref.args.type_at(1).tuple_fields().to_vec())
		})?;
		let out = clauses.iter().find_map(|c| {
			let p = tcx.instantiate_bound_regions_with_erased(c.as_projection_clause()?);
			let def_id: DefId = match p.projection_term.kind {
				ty::AliasTermKind::ProjectionTy { def_id } => def_id,
				_ => return None,
			};
			(def_id == output && ours(p.self_ty())).then(|| p.term.as_type())?
		})?;
		Some((inputs, out))
	}

	/// The inputs and output of type parameter `index` of function `did`, or the function a
	/// closure `did` is written in, if a value of it is a Lean function: the function declares it
	/// bounded by `Fn`, and takes values of it only as arguments of their own, by value or shared
	/// reference, which a caller passes as Lean functions. Anywhere else, such as in an `Option`,
	/// the caller's value would be a closure's captures.
	fn fn_param_of(&self, did: DefId, index: u32) -> Option<(Vec<Ty<'tcx>>, Ty<'tcx>)> {
		let tcx = self.tcx;
		let root = tcx.typeck_root_def_id(did);
		if !matches!(tcx.def_kind(root), DefKind::Fn | DefKind::AssocFn)
			|| (index as usize) < tcx.generics_of(root).parent_count
		{
			return None;
		}
		let bound = self.fn_bound(tcx.param_env(root), index)?;
		// A Lean function has no instance of another trait, such as `PartialEq`.
		let lang = tcx.lang_items();
		let callable = |t: DefId| {
			tcx.is_fn_trait(t)
				|| tcx.trait_is_auto(t)
				|| [lang.sized_trait(), lang.meta_sized_trait(), lang.pointee_sized_trait()].contains(&Some(t))
		};
		if !self.param_bounds(root, index).into_iter().all(callable) {
			return None;
		}
		// Its own inputs and output name no parameter bounded by a `Fn` trait, so expanding its
		// type never reaches itself again.
		let fn_param = |t: Ty<'tcx>| matches!(t.kind(), ty::Param(p) if self.param_bounds(root, p.index).into_iter().any(|b| tcx.is_fn_trait(b)));
		if bound
			.0
			.iter()
			.chain([&bound.1])
			.any(|t| t.walk().any(|a| a.as_type().is_some_and(fn_param)))
		{
			return None;
		}
		let ours = |t: Ty<'tcx>| matches!(t.kind(), ty::Param(p) if p.index == index);
		let alone = |t: Ty<'tcx>| ours(t) || matches!(t.kind(), ty::Ref(_, inner, ty::Mutability::Not) if ours(*inner));
		let names = |t: Ty<'tcx>| t.walk().any(|a| a.as_type().is_some_and(ours));
		let sig = tcx.fn_sig(root).instantiate_identity().skip_norm_wip().skip_binder();
		(!names(sig.output()) && sig.inputs().iter().all(|t| alone(*t) || !names(*t))).then_some(bound)
	}

	/// Whether generic parameter `param` of `did` is one [`Self::fn_param_of`] makes a Lean
	/// function, so no Lean binder or argument names it.
	fn fn_param(&self, did: DefId, param: &ty::GenericParamDef) -> bool {
		matches!(param.kind, ty::GenericParamDefKind::Type { .. }) && self.fn_param_of(did, param.index).is_some()
	}

	/// The Lean type of a function with `inputs` and `output`, as a closure's definition is one:
	/// in `Rust.M`, returning its result, then the value each `&mut` input points at after,
	/// the result left out when it is `()` and an input is written. One of no inputs takes `()`.
	fn fn_ty(&mut self, inputs: &[Ty<'tcx>], output: Ty<'tcx>, span: Span) -> R<String> {
		let mut parts = Vec::new();
		let mut wrote = Vec::new();
		for input in inputs {
			if self.holds_mut(input.peel_refs()) {
				return refuse(
					span,
					format!("a function taking `{input}`, a value that holds a mutable reference, is not supported"),
				);
			}
			let lean = self.ty(*input, span)?;
			if matches!(input.kind(), ty::Ref(_, _, ty::Mutability::Mut)) {
				wrote.push(lean.clone());
			}
			parts.push(lean);
		}
		if parts.is_empty() {
			parts.push("Unit".into());
		}
		if self.holds_mut(output) {
			return refuse(span, "a function returning a mutable reference is not supported");
		}
		let mut rets = Vec::new();
		if !output.is_unit() || wrote.is_empty() {
			rets.push(self.ty(output, span)?);
		}
		rets.extend(wrote);
		let ret = match rets.as_slice() {
			[one] => one.clone(),
			_ => format!("({})", rets.join(" × ")),
		};
		Ok(format!("({} → Rust.M {ret})", parts.join(" → ")))
	}

	fn pointer_sig(&self, t: Ty<'tcx>, span: Span) -> R<ty::FnSig<'tcx>> {
		let sig = self.tcx.instantiate_bound_regions_with_erased(t.fn_sig(self.tcx));
		if sig.abi() != ExternAbi::Rust
			|| sig.c_variadic()
			|| sig.safety().is_unsafe()
			|| sig.inputs().iter().any(|t| self.holds_mut(*t))
			|| self.holds_mut(sig.output())
		{
			return refuse(span, format!("function pointer `{t}` is not supported"));
		}
		Ok(sig)
	}

	/// The names `did`'s parameters' Lean types mention, lowered in its own environment, so a
	/// caller passes explicitly each generic argument they erase, such as `V` of a
	/// `Keys<K, V>`, which lowers to a `List K`. A type that does not lower mentions none.
	fn input_names(&mut self, did: DefId, span: Span) -> HashSet<String> {
		let tcx = self.tcx;
		let outer = std::mem::replace(&mut self.env, TypingEnv::post_analysis(tcx, did));
		let owner = self.owner.replace(did);
		// Its parameters as its own crate names them.
		let krate = std::mem::replace(&mut self.krate, did.krate);
		let sig = tcx.instantiate_bound_regions_with_erased(tcx.fn_sig(did).instantiate_identity().skip_norm_wip());
		let mut names = HashSet::new();
		for input in sig.inputs() {
			let Ok(lean) = self.ty(*input, span) else { continue };
			for word in lean.split(|c: char| c.is_whitespace() || "()×→".contains(c)) {
				// An array length is its parameter's `.toNat`.
				names.insert(word.strip_suffix(".toNat").unwrap_or(word).to_string());
			}
		}
		self.env = outer;
		self.owner = owner;
		self.krate = krate;
		names
	}

	/// Whether cloning a value of `ty` copies it, as the translation's value semantics assume.
	/// A `Copy` type can still have a hand-written `Clone`.
	fn clone_copies(&self, ty: Ty<'tcx>) -> bool {
		self.clone_copies_in(ty, &mut HashSet::new())
	}

	/// `clone_copies`, refusing a type in `active`, the types being checked further up, since
	/// recursive types are refused anyway.
	fn clone_copies_in(&self, ty: Ty<'tcx>, active: &mut HashSet<Ty<'tcx>>) -> bool {
		match ty.kind() {
			ty::Bool | ty::Int(_) | ty::Uint(_) | ty::Char | ty::FnPtr(..) | ty::Ref(_, _, ty::Mutability::Not) => true,
			ty::Tuple(tys) => tys.iter().all(|t| self.clone_copies_in(t, active)),
			// Cloning an `Arc` shares what it holds, which nothing writes in place.
			ty::Adt(def, args) if self.std_name(def.did()) == "Arc" && self.global_at(args, 1) => true,
			ty::Array(t, _) => self.clone_copies_in(*t, active),
			// An empty one clones to a fresh one, which forgets that it held an item.
			ty::Adt(def, _) if self.btree(def.did()) => false,
			ty::Adt(def, args) => {
				if !active.insert(ty) {
					return false;
				}
				let copies = if self.translated(def.did()) {
					let derived = self
						.clone_instance(ty)
						.and_then(|i| self.tcx.trait_impl_of_assoc(i.def_id()))
						.is_some_and(|i| builtin_derived(self.tcx, i));
					// A derived `TrivialClone` copies even when a field's `Clone` does not.
					derived
						&& (self.derives(def.did(), self.tcx.lang_items().trivial_clone_trait())
							|| def
								.all_fields()
								.all(|f| self.clone_copies_in(f.ty(self.tcx, *args).skip_norm_wip(), active)))
				} else {
					self.std_name(def.did()) == "String"
						|| self
							.std_container(def.did(), args)
							.is_some_and(|mut tys| tys.all(|t| self.clone_copies_in(t, active)))
				};
				// A type met again outside its own fields is repeated, not recursive.
				active.remove(&ty);
				copies
			}
			_ => false,
		}
	}

	/// The implementation Rust selects for this exact receiver type.
	fn clone_instance(&self, ty: Ty<'tcx>) -> Option<ty::Instance<'tcx>> {
		let tcx = self.tcx;
		let clone = tcx.lang_items().clone_trait()?;
		let method = tcx
			.associated_items(clone)
			.in_definition_order()
			.find(|item| item.name() == rustc_span::sym::clone)?;
		let args = tcx.mk_args(&[ty.into()]);
		ty::Instance::try_resolve(tcx, self.env, method.def_id, args)
			.ok()
			.flatten()
	}

	/// The element types of a `std` container whose `Clone` and `PartialEq` are structural, or
	/// `None` for any other type. A `Vec`'s allocator is not an element: the only one modeled is
	/// `Global`, which holds no data, and any other's `Clone` may do anything.
	fn std_container(
		&self,
		did: DefId,
		args: &'tcx ty::GenericArgs<'tcx>,
	) -> Option<impl Iterator<Item = Ty<'tcx>> + use<'tcx>> {
		if self.allocator(did).is_some_and(|i| !self.global_at(args, i)) {
			return None;
		}
		let n = match self.std_name(did).as_str() {
			// Seconds and nanoseconds, with a derived `Clone`, `PartialEq`, and `Ord`.
			"Duration" => 0,
			"Option" | "Vec" | "VecDeque" | "Arc" | "Reverse" | "BTreeSet" => 1,
			"Result" | "BTreeMap" => 2,
			_ => return None,
		};
		Some(args.types().take(n))
	}

	/// Whether the local type's `PartialEq` impl is derived.
	fn derives_partial_eq(&self, adt: DefId) -> bool {
		self.derives(adt, self.tcx.lang_items().eq_trait())
	}

	/// Whether the local type's impl of `tr` is derived.
	fn derives(&self, adt: DefId, tr: Option<DefId>) -> bool {
		let tcx = self.tcx;
		let Some(tr) = tr else {
			return false;
		};
		tcx.all_impls(tr).any(|imp| {
			matches!(tcx.type_of(imp).instantiate_identity().skip_norm_wip().kind(), ty::Adt(d, _) if d.did() == adt)
				&& builtin_derived(tcx, imp)
		})
	}

	/// The item's name if it is from `core` or `alloc`, whose models match it by name.
	fn std_name(&self, did: DefId) -> String {
		if !self.is_std(did) {
			return String::new();
		}
		self.tcx.item_name(did).to_string()
	}

	fn is_clone_method(&self, did: DefId) -> bool {
		let tcx = self.tcx;
		let clone = tcx.lang_items().clone_trait();
		tcx.item_name(did) == rustc_span::sym::clone
			&& clone.is_some()
			&& (tcx.trait_of_assoc(did) == clone
				|| tcx.trait_impl_of_assoc(did).is_some_and(|imp| {
					Some(tcx.impl_trait_ref(imp).instantiate_identity().skip_norm_wip().def_id) == clone
				}))
	}

	/// A key naming a standard library function by its impl, such as `Vec::push` or
	/// `Deref::deref for Vec`.
	fn std_key(&self, did: DefId) -> String {
		let tcx = self.tcx;
		if self.is_clone_method(did) {
			return "Clone::clone".into();
		}
		let name = tcx.item_name(did);
		if !self.is_std(did) {
			return String::new();
		}
		if let Some(trait_id) = tcx.trait_of_assoc(did) {
			return format!("{}::{name}", tcx.item_name(trait_id));
		}
		let Some(impl_id) = tcx.impl_of_assoc(did) else {
			return tcx.def_path_str(did);
		};
		let head = match tcx.type_of(impl_id).instantiate_identity().skip_norm_wip().kind() {
			ty::Adt(def, _) => tcx.item_name(def.did()).to_string(),
			ty::Slice(_) => "slice".into(),
			ty::Str => "str".into(),
			ty::Array(..) => "array".into(),
			ty::Bool => "bool".into(),
			ty::Uint(_) | ty::Int(_) => self_ty_name(tcx.type_of(impl_id).instantiate_identity().skip_norm_wip()),
			_ => "?".into(),
		};
		let trait_id = tcx
			.trait_impl_of_assoc(did)
			.map(|imp| tcx.impl_trait_ref(imp).instantiate_identity().skip_norm_wip().def_id);
		match trait_id {
			Some(t) => format!("{}::{name} for {head}", tcx.item_name(t)),
			None => format!("{head}::{name}"),
		}
	}

	/// Whether the item is from the sysroot's `core` or `alloc`, found by their lang items, so a
	/// crate that only shares their names is not.
	fn is_std(&self, did: DefId) -> bool {
		let items = self.tcx.lang_items();
		[items.sized_trait(), items.owned_box()]
			.into_iter()
			.flatten()
			.any(|lang| lang.krate == did.krate)
	}

	/// The Lean type of `ty`, queueing each translated type it names.
	pub fn ty(&mut self, ty: Ty<'tcx>, span: Span) -> R<String> {
		let tcx = self.tcx;
		Ok(match ty.kind() {
			ty::Bool => "Bool".into(),
			ty::Char => "Char".into(),
			ty::Uint(u) => match u.bit_width().unwrap_or(self.pointer_bits()) {
				8 => "UInt8".into(),
				16 => "UInt16".into(),
				32 => "UInt32".into(),
				64 => "UInt64".into(),
				128 => "Rust.UInt128".into(),
				_ => return refuse(span, format!("`{ty}` has no Lean model")),
			},
			ty::Int(i) => match i.bit_width().unwrap_or(self.pointer_bits()) {
				8 => "Int8".into(),
				16 => "Int16".into(),
				32 => "Int32".into(),
				64 => "Int64".into(),
				128 => "Rust.Int128".into(),
				_ => return refuse(span, format!("`{ty}` has no Lean model")),
			},
			ty::Tuple(tys) if tys.is_empty() => "Unit".into(),
			ty::Tuple(tys) => {
				let parts = tys.iter().map(|t| self.ty(t, span)).collect::<R<Vec<_>>>()?;
				format!("({})", parts.join(" × "))
			}
			ty::Array(elem, len) => format!("(Vector {} {})", self.ty(*elem, span)?, self.len(*len, span)?),
			ty::Slice(elem) => format!("(Array {})", self.ty(*elem, span)?),
			ty::Str => "String".into(),
			ty::Ref(_, inner, _) => self.ty(*inner, span)?,
			ty::Param(p) => match self.owner.and_then(|o| self.fn_param_of(o, p.index)) {
				Some((inputs, output)) => self.fn_ty(&inputs, output, span)?,
				None => self.param(self.krate, p.name),
			},
			ty::Adt(def, args) if self.translated(def.did()) => {
				if def.is_union() {
					return refuse(span, format!("union `{ty}` is not supported"));
				}
				if self.destructor(ty).is_some()
					&& def.all_fields().any(|f| {
						let t = f.ty(tcx, *args).skip_norm_wip();
						t.needs_drop(tcx, self.env) || self.holds_mut(t)
					}) {
					return refuse(
						span,
						format!("`{ty}` has a `Drop` impl and fields requiring drop or holding a mutable reference"),
					);
				}
				if !ty.is_freeze(tcx, TypingEnv::fully_monomorphized()) && !ty.has_param() {
					return refuse(span, format!("`{ty}` has interior mutability, which is not supported"));
				}
				self.queue_adt(def.did(), span)?;
				let mut out = self.adt_name(def.did());
				for arg in args.iter() {
					if let Some(t) = arg.as_type() {
						out = format!("{out} {}", self.ty(t, span)?);
					} else if let Some(c) = arg.as_const() {
						out = format!("{out} {}", self.const_value(c, span)?);
					}
				}
				if args.iter().any(|a| a.as_type().is_some() || a.as_const().is_some()) {
					out = format!("({out})");
				}
				out
			}
			ty::Adt(..) if !ty.is_freeze(tcx, TypingEnv::fully_monomorphized()) && !ty.has_param() => {
				return refuse(span, format!("`{ty}` has interior mutability, which is not supported"));
			}
			ty::Adt(def, args) if self.allocator(def.did()).is_some_and(|i| !self.global_at(args, i)) => {
				return refuse(
					span,
					format!("`{ty}` has an allocator other than `Global`, which is not supported"),
				);
			}
			ty::Adt(..) if let Some(item) = self.iter_item(ty) => {
				format!("(Rust.Iter {} {})", self.iter_state(ty, span)?, self.ty(item, span)?)
			}
			ty::Adt(..) if self.iterator(ty).is_some() => {
				let (item, deferred) = self.iterator(ty).expect("checked");
				let item = self.ty(item, span)?;
				if self.stepped(ty) {
					format!("(Rust.Steps {item})")
				} else if deferred {
					format!("(List (Rust.Lazy {item}))")
				} else {
					format!("(List {item})")
				}
			}
			ty::Adt(def, _) if let Some(item) = self.fmt_item(def.did()) => Self::fmt_ty(item).into(),
			ty::Adt(def, args) => match self.std_name(def.did()).as_str() {
				"Option" => format!("(Option {})", self.ty(args.type_at(0), span)?),
				"Bound" if self.ops_bound(def.did()) => format!("(Rust.Bound {})", self.ty(args.type_at(0), span)?),
				"Vec" => format!("(Array {})", self.ty(args.type_at(0), span)?),
				// Shared and never written in place, so the value it holds.
				"Arc" => self.ty(args.type_at(0), span)?,
				"Reverse" => format!("(Rust.Reverse {})", self.ty(args.type_at(0), span)?),
				"BTreeMap" => format!(
					"(Rust.BTreeMap {} {})",
					self.ty(args.type_at(0), span)?,
					self.ty(args.type_at(1), span)?
				),
				"BTreeSet" => format!("(Rust.BTreeSet {})", self.ty(args.type_at(0), span)?),
				"Duration" => "Rust.Duration".into(),
				// A map's entry, as a copy of the value at its key, which only a match reads; its
				// lens writes the map. Its arguments are its lifetime, then `K` and `V`.
				"Entry" if tcx.def_path_str(def.did()).contains("btree_map::") => {
					format!("(Option {})", self.ty(args.type_at(2), span)?)
				}
				"VacantEntry" | "OccupiedEntry" if self.entry_handle(ty) => "Unit".into(),
				"VecDeque" => format!("(Rust.VecDeque {})", self.ty(args.type_at(0), span)?),
				"Ordering" if self.is_cmp_ordering(def.did()) => "Ordering".into(),
				// UTF-8 text, which a Lean `String` holds exactly.
				"String" => "String".into(),
				// A range as slicing takes it: its bounds.
				_ if matches!(self.ops_range(def.did()), Some("RangeTo" | "RangeFrom")) => {
					self.ty(args.type_at(0), span)?
				}
				// Its bounds.
				_ if self.ops_range(def.did()) == Some("Range") => {
					let t = self.ty(args.type_at(0), span)?;
					format!("({t} × {t})")
				}
				// Its bounds and whether it is exhausted, which a caller that stepped it past its
				// last item may pass, though nothing here steps one.
				_ if self.ops_range(def.did()) == Some("RangeInclusive") => {
					let t = self.ty(args.type_at(0), span)?;
					format!("({t} × {t} × Bool)")
				}
				_ if self.ops_range(def.did()) == Some("RangeFull") => "Unit".into(),
				"Result" => format!(
					"(Except {} {})",
					self.ty(args.type_at(1), span)?,
					self.ty(args.type_at(0), span)?
				),
				"ControlFlow" => format!(
					"(Rust.ControlFlow {} {})",
					self.ty(args.type_at(0), span)?,
					self.ty(args.type_at(1), span)?
				),
				"Infallible" => "Empty".into(),
				// What a failed integer conversion holds: nothing.
				"TryFromIntError" => "Unit".into(),
				_ => return refuse(span, format!("`{ty}` has no Lean model")),
			},
			ty::Never => "Empty".into(),
			// A function item is its type alone: [`Fx::closure`] reads which function it is.
			ty::FnDef(..) => "Unit".into(),
			ty::FnPtr(..) => {
				let sig = self.pointer_sig(ty, span)?;
				self.fn_ty(sig.inputs(), sig.output(), span)?
			}
			ty::Dynamic(..) => {
				let tr = self.dyn_trait(ty, span)?;
				format!("{}.Dyn'", self.adt_name(tr))
			}
			// A closure is what it captures, a `&mut` as the value it points at; its body is a
			// function of its own.
			ty::Closure(_, args) => {
				let closure = args.as_closure();
				let mut parts = Vec::new();
				for up in closure.upvar_tys() {
					parts.push(self.ty(up, span)?);
				}
				match parts.as_slice() {
					[] => "Unit".into(),
					[one] => one.clone(),
					_ => format!("({})", parts.join(" × ")),
				}
			}
			// An `impl Trait` or a projection, as the type it stands for.
			ty::Alias(..) => match tcx.try_normalize_erasing_regions(self.env, ty::Unnormalized::new_wip(ty)) {
				Ok(hidden) if hidden != ty => self.ty(hidden, span)?,
				_ => return refuse(span, format!("`{ty}` has no Lean model")),
			},
			_ => return refuse(span, format!("`{ty}` has no Lean model")),
		})
	}

	/// Which type argument of a `std` container is its allocator, if it has one.
	fn allocator(&self, did: DefId) -> Option<usize> {
		match self.std_name(did).as_str() {
			"Vec" | "Arc" | "BTreeSet" | "VecDeque" => Some(1),
			"BTreeMap" => Some(2),
			_ => None,
		}
	}

	/// Whether type argument `i` names the `Global` allocator, the only one modeled.
	fn global_at(&self, args: &'tcx ty::GenericArgs<'tcx>, i: usize) -> bool {
		matches!(args.type_at(i).kind(), ty::Adt(a, _) if self.std_name(a.did()) == "Global")
	}

	/// The name of `core::ops`'s range type `did` is, if it is one.
	fn ops_range(&self, did: DefId) -> Option<&'static str> {
		let path = self.tcx.def_path_str(did);
		["Range", "RangeTo", "RangeFrom", "RangeFull", "RangeInclusive"]
			.into_iter()
			.find(|name| {
				["std::ops::", "core::ops::"]
					.iter()
					.any(|p| path.strip_prefix(p) == Some(*name))
			})
	}

	/// Whether `did` is `core::ops::Bound`, a bound of a range.
	fn ops_bound(&self, did: DefId) -> bool {
		let path = self.tcx.def_path_str(did);
		path == "std::ops::Bound" || path == "core::ops::Bound"
	}

	/// Whether `did` is `core::cmp::Ordering`, not the atomic one.
	fn is_cmp_ordering(&self, did: DefId) -> bool {
		matches!(
			self.tcx.def_path_str(did).as_str(),
			"std::cmp::Ordering" | "core::cmp::Ordering"
		)
	}

	/// A `std` iterator's item type, and whether its items are lazy, each the action that makes
	/// it, which a closure that may panic among its adaptors makes them. `None` for any other type.
	fn iterator(&self, ty: Ty<'tcx>) -> Option<(Ty<'tcx>, bool)> {
		let tcx = self.tcx;
		let ty::Adt(def, args) = ty.kind() else {
			return None;
		};
		// A range is a value too, which slicing takes.
		if !self.is_std(def.did()) || self.ops_range(def.did()).is_some() {
			return None;
		}
		// Only the finite iterators the models make or take: a list cannot hold `Repeat`'s.
		let path = tcx.def_path_str(def.did());
		let name = self.std_name(def.did());
		let inner: &[usize] = match name.as_str() {
			"Iter" | "Windows" if path.contains("slice::") => &[],
			"Iter" | "IntoIter" | "Range" if path.contains("btree_set::") || path.contains("btree_map::") => &[],
			"Keys" | "Values" | "IntoKeys" | "IntoValues" if path.contains("btree_map::") => &[],
			"Iter" | "IntoIter" if path.contains("vec_deque::") => &[],
			"Iter" if path.contains("option::") => &[],
			"IntoIter" if ["vec::", "option::", "array::"].iter().any(|m| path.contains(m)) => &[],
			"Once" => &[],
			"Map" | "Filter" | "FilterMap" | "FlatMap" | "Flatten" | "Peekable" | "Copied" | "Cloned" | "Enumerate"
			| "Rev" | "TakeWhile" => &[0],
			"Chain" => &[0, 1],
			_ => return None,
		};
		let mut source = None;
		for &i in inner {
			let shape = self.iterable(args.type_at(i))?;
			if i == 0 {
				source = Some(shape);
			}
		}
		// An adaptor's closure must be one translated here, whose panics the list's shape records,
		// or a `std` function modeled as one that cannot panic.
		let closure = match name.as_str() {
			"Map" | "Filter" | "FilterMap" | "TakeWhile" => Some(1),
			"FlatMap" => Some(2),
			_ => None,
		};
		if closure.is_some_and(|i| !self.adaptor_fn(args.type_at(i))) {
			return None;
		}
		let item = self.item(ty)?;
		// What a flat map makes of each item must be a list too.
		let made = match name.as_str() {
			"FlatMap" => Some(args.type_at(1)),
			"Flatten" => Some(self.iterator(args.type_at(0))?.0),
			_ => None,
		};
		if let Some(made) = made {
			let into = self.iterable(made)?;
			if name == "FlatMap"
				&& let (Some((Items::Same, outer)), (Items::Same, inner)) = (source, into)
				&& self.flat_map_needs_iter(args.type_at(0), outer, inner, args.type_at(2))
			{
				return None;
			}
		}
		// Steps make each item only when a consumer reaches it, as lazy items do.
		let deferred = self.stepped(ty) || ty.walk().any(|a| a.as_type().is_some_and(|t| self.may_panic(t)));
		Some((item, deferred))
	}

	/// The `Item` of iterator type `ty`.
	fn item(&self, ty: Ty<'tcx>) -> Option<Ty<'tcx>> {
		let tcx = self.tcx;
		let iterator = tcx.get_diagnostic_item(rustc_span::sym::Iterator)?;
		let item = tcx
			.associated_items(iterator)
			.filter_by_name_unhygienic(rustc_span::sym::Item)
			.next()?
			.def_id;
		let projection = Ty::new_projection(tcx, ty::IsRigid::No, item, [ty]);
		tcx.try_normalize_erasing_regions(self.env, ty::Unnormalized::new_wip(projection))
			.ok()
	}

	/// A run cannot make these inner items eagerly without changing which panic is reached first.
	fn flat_map_needs_iter(&self, from: Ty<'tcx>, outer: bool, inner: bool, f: Ty<'tcx>) -> bool {
		let action = self.may_panic(f);
		(inner && outer) || (action && (inner || self.runs(from)))
	}

	/// Whether an iterator of type `ty` iterates any range a flat map makes, as its inner
	/// iterator, whose list holds every item at once, where Rust steps the range only as far as a
	/// consumer reads: a flat map may make one per item. A source range wider than 16 bits is
	/// [`Self::stepped`] instead, and a narrower one's list is at most 65,536 items.
	fn ranged(&self, ty: Ty<'tcx>) -> bool {
		self.ranged_in(ty, false)
	}

	/// [`Self::ranged`], where `flat` says whether a flat map makes `ty` for each item.
	fn ranged_in(&self, ty: Ty<'tcx>, flat: bool) -> bool {
		let ty::Adt(def, args) = ty.kind() else {
			return false;
		};
		if self.ops_range(def.did()).is_some() {
			return flat;
		}
		if !self.is_std(def.did()) {
			return false;
		}
		match self.std_name(def.did()).as_str() {
			"Map" | "Filter" | "FilterMap" | "Peekable" | "Copied" | "Cloned" | "Enumerate" | "Rev" | "TakeWhile" => {
				self.ranged_in(args.type_at(0), flat)
			}
			"Chain" => self.ranged_in(args.type_at(0), flat) || self.ranged_in(args.type_at(1), flat),
			"FlatMap" => self.ranged_in(args.type_at(0), flat) || self.ranged_in(args.type_at(1), true),
			// Its inner iterators are its source's items.
			"Flatten" => {
				let source = args.type_at(0);
				self.ranged_in(source, flat) || self.item(source).is_some_and(|t| self.ranged_in(t, true))
			}
			_ => false,
		}
	}

	/// Whether an iterator of type `ty` has an integer range of a type wider than 16 bits as its
	/// source, through any adaptors, which its Lean value keeps as its bounds, a `Rust.Steps`, so
	/// a consumer steps it only as far as Rust's does.
	fn stepped(&self, ty: Ty<'tcx>) -> bool {
		let ty::Adt(def, args) = ty.kind() else {
			return false;
		};
		if let Some("Range" | "RangeInclusive") = self.ops_range(def.did()) {
			return match args.type_at(0).kind() {
				ty::Int(t) => t.bit_width().is_none_or(|b| b > 16),
				ty::Uint(t) => t.bit_width().is_none_or(|b| b > 16),
				_ => false,
			};
		}
		if !self.is_std(def.did()) {
			return false;
		}
		match self.std_name(def.did()).as_str() {
			"Map" | "Filter" | "FilterMap" | "FlatMap" | "Flatten" | "Peekable" | "Copied" | "Cloned" | "Enumerate"
			| "Rev" | "TakeWhile" => self.stepped(args.type_at(0)),
			"Chain" => self.stepped(args.type_at(0)) || self.stepped(args.type_at(1)),
			_ => false,
		}
	}

	/// The item of an iterator of type `ty` that is a `Rust.Iter`, stepped by its `next` as Rust
	/// steps it: a `scan`, whose closure decides as it goes where the items end, and a `map` or a
	/// `chain` over one or over an iterator written in a translated crate, whose `next` may never
	/// return `None`, so no list of its items can be made ahead. `None` for any other type.
	fn iter_item(&self, ty: Ty<'tcx>) -> Option<Ty<'tcx>> {
		let ty::Adt(def, args) = ty.kind() else {
			return None;
		};
		if !self.is_std(def.did()) {
			return None;
		}
		let driven = |t: Ty<'tcx>| self.iter_item(t).is_some() || self.own_iter(t);
		let source = |t: Ty<'tcx>| driven(t) || self.iterable(t).is_some();
		let modeled = match self.std_name(def.did()).as_str() {
			"Scan" => source(args.type_at(0)) && self.adaptor_fn(args.type_at(2)),
			"Map" => driven(args.type_at(0)) && self.adaptor_fn(args.type_at(1)),
			"FlatMap" => {
				let (from, into, f) = (args.type_at(0), args.type_at(1), args.type_at(2));
				let (Some((_, outer)), Some((_, inner))) = (self.iterator(from), self.iterator(into)) else {
					return None;
				};
				self.adaptor_fn(f) && self.flat_map_needs_iter(from, outer, inner, f)
			}
			"Chain" => {
				let (a, b) = (args.type_at(0), args.type_at(1));
				let (da, db) = (driven(a), driven(b));
				(da || self.iterable(a).is_some()) && (db || self.iterable(b).is_some()) && (da || db)
			}
			_ => false,
		};
		modeled.then(|| self.item(ty)).flatten()
	}

	/// Whether `ty` is an iterator written in a translated crate whose impl writes no method but
	/// `next`, which an adaptor's `Rust.Iter` steps it by.
	fn own_iter(&self, ty: Ty<'tcx>) -> bool {
		own_next(self.tcx, self.env, ty).is_some_and(|(next, _)| beside_next(self.tcx, next).is_none())
	}

	/// The Lean type of the state of [`Self::iter_item`] iterator `ty`, or of a source it steps:
	/// a translated iterator's own value, and a list's or steps', as `Rust.Iter.ofList` and the
	/// like make it.
	fn iter_state(&mut self, ty: Ty<'tcx>, span: Span) -> R<String> {
		if self.iter_item(ty).is_some() {
			let ty::Adt(def, args) = ty.kind() else {
				unreachable!("a `Rust.Iter` is a std adaptor");
			};
			return Ok(match self.std_name(def.did()).as_str() {
				"Scan" => format!(
					"({} × {})",
					self.iter_state(args.type_at(0), span)?,
					self.ty(args.type_at(1), span)?
				),
				"Map" => self.iter_state(args.type_at(0), span)?,
				"FlatMap" => format!(
					"(Option {} × Option (Rust.Iter {} {}))",
					self.iter_state(args.type_at(0), span)?,
					self.iter_state(args.type_at(1), span)?,
					self.ty(self.item(ty).expect("modeled iterator"), span)?,
				),
				_ => format!(
					"(Option {} × {})",
					self.iter_state(args.type_at(0), span)?,
					self.iter_state(args.type_at(1), span)?
				),
			});
		}
		if self.own_iter(ty) {
			return self.ty(ty, span);
		}
		let (Some((_, deferred)), Some(item)) = (self.iterable(ty), self.item(ty)) else {
			return refuse(span, format!("`{ty}` has no Lean model"));
		};
		let item = self.ty(item, span)?;
		Ok(match (self.stepped(ty), deferred) {
			(true, _) => format!("(Rust.Steps {item})"),
			(false, true) => format!("(List (Rust.Lazy {item}))"),
			(false, false) => format!("(List {item})"),
		})
	}

	/// Whether a [`Self::stepped`] iterator of type `ty` hints its wide range's length as its
	/// least size, which a `Vec` collecting or extended by it reserves before the first item, so
	/// Rust may panic or abort on the allocation where Lean would step.
	fn reserves(&self, ty: Ty<'tcx>) -> bool {
		let ty::Adt(def, args) = ty.kind() else {
			return false;
		};
		if self.ops_range(def.did()).is_some() {
			return self.stepped(ty);
		}
		if !self.is_std(def.did()) {
			return false;
		}
		match self.std_name(def.did()).as_str() {
			"Map" | "Peekable" | "Copied" | "Cloned" | "Enumerate" | "Rev" => self.reserves(args.type_at(0)),
			"Chain" => self.reserves(args.type_at(0)) || self.reserves(args.type_at(1)),
			// An array per item hints its length times the source's.
			"FlatMap" => self.reserves(args.type_at(0)) && self.nonempty_array(args.type_at(1)),
			"Flatten" => {
				let source = args.type_at(0);
				self.reserves(source) && self.item(source).is_some_and(|t| self.nonempty_array(t))
			}
			_ => false,
		}
	}

	/// Whether `ty`, behind any references, is an array of a length that may not be zero.
	fn nonempty_array(&self, ty: Ty<'tcx>) -> bool {
		matches!(ty.peel_refs().kind(), ty::Array(_, len) if len.try_to_target_usize(self.tcx) != Some(0))
	}

	/// Whether an adaptor may take a function of type `ty`: a translated closure, or a `std`
	/// function a model passes as a Lean function, which cannot panic.
	fn adaptor_fn(&self, ty: Ty<'tcx>) -> bool {
		match *ty.kind() {
			ty::Closure(did, _) => self.translated(did),
			ty::FnDef(f, _) if self.is_clone_method(f) => true,
			ty::FnDef(f, args) => {
				let did = ty::Instance::try_resolve(self.tcx, self.env, f, args.skip_binder())
					.ok()
					.flatten()
					.map_or(f, |i| i.def_id());
				let key = self.std_key(did);
				model::unary_model(&key).or_else(|| model::passed_model(&key)).is_some()
			}
			_ => false,
		}
	}

	/// Whether this part of an iterator type can panic when making an item.
	fn may_panic(&self, ty: Ty<'tcx>) -> bool {
		match ty.kind() {
			ty::Closure(did, _) => self.shapes.get(did).is_none_or(|s| s.monadic || s.failed),
			ty::FnDef(f, args) if self.is_clone_method(*f) && self.tcx.trait_of_assoc(*f).is_some() => {
				!self.clone_copies(args.skip_binder().type_at(0))
			}
			ty::Adt(def, _) if self.std_name(def.did()) == "Cloned" => {
				self.item(ty).is_some_and(|t| !self.clone_copies(t))
			}
			_ => false,
		}
	}

	/// How a value of `ty` becomes the list of what it iterates, as `IntoIterator` makes it, and
	/// whether its items are lazy: an iterator is its list, and an integer range, an array, a
	/// slice, a `Vec`, an `Option`, a `VecDeque`, a `BTreeMap`, or a `BTreeSet`, or a reference
	/// to one, converts.
	fn iterable(&self, ty: Ty<'tcx>) -> Option<(Items, bool)> {
		if let Some((_, deferred)) = self.iterator(ty) {
			return Some((Items::Same, deferred));
		}
		let items = match ty.peel_refs().kind() {
			ty::Array(..) => Items::Collection(".toList", "Vector.toList"),
			ty::Slice(_) => Items::Collection(".toList", "Array.toList"),
			ty::Adt(def, args) => match (self.ops_range(def.did()), self.std_name(def.did()).as_str()) {
				// Only by value: a `&Range` is not an iterator.
				(Some("Range"), _) if !ty.is_ref() && args.type_at(0).is_integral() => Items::Range("Rust.rangeItems"),
				(Some("RangeInclusive"), _) if !ty.is_ref() && args.type_at(0).is_integral() => {
					Items::Range("Rust.rangeInclusiveItems")
				}
				(Some(_), _) => return None,
				(None, "Vec") => Items::Collection(".toList", "Array.toList"),
				(None, "Option") => Items::Collection(".toList", "Option.toList"),
				(None, "VecDeque") => Items::Collection(".items", "Rust.VecDeque.items"),
				(None, "BTreeSet") => Items::Collection(".items", "Rust.BTreeSet.items"),
				(None, "BTreeMap") => Items::Collection(".entries", "Rust.BTreeMap.entries"),
				_ => return None,
			},
			_ => return None,
		};
		Some((items, false))
	}

	/// Whether a lazy iterator of type `ty` may make several items at once, where a flat map's
	/// source's items or closure may panic, so a closure that may panic over its items would
	/// run on the whole run where Rust stops at the item a consumer reaches.
	fn runs(&self, ty: Ty<'tcx>) -> bool {
		let ty::Adt(def, args) = ty.kind() else {
			return false;
		};
		// A wide range's items are made one index at a time, each index's run at once.
		let lazy = |t: Ty<'tcx>| self.stepped(t) || self.iterator(t).is_some_and(|(_, d)| d);
		match self.std_name(def.did()).as_str() {
			"FlatMap" => {
				let source = args.type_at(0);
				lazy(source) || self.may_panic(args.type_at(2)) || self.runs(source) || self.runs(args.type_at(1))
			}
			"Flatten" => {
				let source = args.type_at(0);
				lazy(source) || self.runs(source) || self.iterator(source).is_some_and(|(t, _)| self.runs(t))
			}
			"Map" | "Filter" | "FilterMap" | "Peekable" | "Copied" | "Cloned" | "Enumerate" | "Rev" | "TakeWhile" => {
				self.runs(args.type_at(0))
			}
			"Chain" => self.runs(args.type_at(0)) || self.runs(args.type_at(1)),
			_ => false,
		}
	}

	fn pointer_bits(&self) -> u64 {
		self.tcx.data_layout.pointer_size().bits()
	}

	/// An array length as a Lean `Nat`.
	fn len(&self, len: ty::Const<'tcx>, span: Span) -> R<String> {
		match len.kind() {
			ty::ConstKind::Param(p) => Ok(format!("{}.toNat", self.param(self.krate, p.name))),
			_ => {
				// A named constant, evaluated.
				let len = self
					.tcx
					.try_normalize_erasing_regions(TypingEnv::fully_monomorphized(), ty::Unnormalized::new_wip(len))
					.unwrap_or(len);
				match len.try_to_target_usize(self.tcx) {
					Some(n) => Ok(n.to_string()),
					None => refuse(span, format!("array length `{len}` is not supported")),
				}
			}
		}
	}

	/// A const generic argument as a Lean value.
	fn const_value(&self, c: ty::Const<'tcx>, span: Span) -> R<String> {
		match c.kind() {
			ty::ConstKind::Param(p) => Ok(self.param(self.krate, p.name)),
			_ => match c.try_to_target_usize(self.tcx) {
				Some(n) => Ok(n.to_string()),
				None => refuse(span, format!("const argument `{c}` is not supported")),
			},
		}
	}

	fn queue_adt(&mut self, did: DefId, span: Span) -> R<()> {
		if self.adt_seen.contains(&did) {
			return Ok(());
		}
		// A type reached again while its fields are checked is recursive, directly or not.
		if !self.adt_visiting.insert(did) {
			return refuse(
				span,
				format!("recursive type `{}` is not supported", self.tcx.item_name(did)),
			);
		}
		// Only a type whose fields all pass is kept, so a refused one is refused at each use.
		// Its parameters are its own, never a function's whose index they share.
		let owner = self.owner.replace(did);
		let res = self.queue_fields(did);
		self.owner = owner;
		self.adt_visiting.remove(&did);
		if res.is_ok() {
			self.adt_seen.insert(did);
			self.queue_comparisons(did);
		}
		res
	}

	fn queue_fields(&mut self, did: DefId) -> R<()> {
		// Its fields' types first, so Lean sees each before its use.
		let tcx = self.tcx;
		let def = tcx.adt_def(did);
		let args = ty::GenericArgs::identity_for_item(tcx, did);
		for variant in def.variants() {
			for field in &variant.fields {
				let fty = field.ty(tcx, args).skip_norm_wip();
				// A type derives `Repr` and `DecidableEq`, which a `next` function has neither of,
				// such as one an associated type names.
				let normal = tcx
					.try_normalize_erasing_regions(TypingEnv::post_analysis(tcx, did), ty::Unnormalized::new_wip(fty))
					.unwrap_or(fty);
				if self.contains_destructor(normal) {
					return refuse(
						tcx.def_span(field.did),
						"a field containing a type with a `Drop` impl is not supported",
					);
				}
				if normal
					.walk()
					.any(|a| a.as_type().is_some_and(|t| self.iter_item(t).is_some()))
				{
					return refuse(
						tcx.def_span(field.did),
						format!("`{fty}`, an iterator stepped by its `next`, held in a field is not supported"),
					);
				}
				if normal.walk().any(|a| {
					a.as_type()
						.is_some_and(|t| matches!(t.kind(), ty::FnPtr(..) | ty::Dynamic(..)))
				}) {
					return refuse(
						tcx.def_span(field.did),
						"a field holding a function pointer or trait object is not supported",
					);
				}
				// Each is a Lean function, which a structure's derived `DecidableEq` cannot compare.
				if normal.walk().any(|a| {
					a.as_type().is_some_and(|t| {
						matches!(t.kind(), ty::Adt(d, _) if matches!(self.fmt_item(d.did()), Some("Arguments" | "Argument" | "Formatter")))
					})
				}) {
					return refuse(
						tcx.def_span(field.did),
						format!("`{fty}`, a formatting value, held in a field is not supported"),
					);
				}
				self.ty(fty, tcx.def_span(field.did))?;
			}
		}
		self.adts.push(did);
		Ok(())
	}

	/// A local type's Lean definition: a `structure`, or an `inductive` for an enum.
	fn adt_text(&mut self, did: DefId) -> R<String> {
		let tcx = self.tcx;
		let def = tcx.adt_def(did);
		let args = ty::GenericArgs::identity_for_item(tcx, did);
		let mut params = String::new();
		for param in &tcx.generics_of(did).own_params {
			let name = self.param(did.krate, param.name);
			match param.kind {
				ty::GenericParamDefKind::Lifetime => {}
				ty::GenericParamDefKind::Const { .. } => {
					let ty = tcx.type_of(param.def_id).instantiate_identity().skip_norm_wip();
					params += &format!(" ({name} : {})", self.ty(ty, tcx.def_span(param.def_id))?);
				}
				ty::GenericParamDefKind::Type { .. } => params += &format!(" ({name} : Type)"),
			}
		}
		let name = self.adt_name(did);
		let mut out = format!("/-- `{}` -/\n", self.rust_path(did));
		if def.is_struct() {
			out += &format!("structure {name}{params} where\n");
			for field in &def.non_enum_variant().fields {
				let fty = self.ty(field.ty(tcx, args).skip_norm_wip(), tcx.def_span(field.did))?;
				out += &format!("  {} : {fty}\n", field_ident(field));
			}
		} else {
			out += &format!("inductive {name}{params} where\n");
			for variant in def.variants() {
				out += &format!("  | {}", structure::ident(variant.name.as_str()));
				for field in &variant.fields {
					let fty = self.ty(field.ty(tcx, args).skip_norm_wip(), tcx.def_span(field.did))?;
					out += &format!(" ({} : {fty})", field_ident(field));
				}
				out += "\n";
			}
		}
		// A map's `==` is not Lean's `=`, so a type holding one derives `BEq` alone. A generic
		// type derives both, since its parameter may hold one.
		let ty = tcx.type_of(did).instantiate_identity().skip_norm_wip();
		// A hand-written comparison's instances call its translation, after the types, and the
		// instances of a type holding it wait for them there.
		if self.holds_custom(ty) {
			return Ok(out + "deriving Repr, Inhabited\n");
		}
		out += if self.beq_only(ty) {
			"deriving Repr, BEq, Inhabited"
		} else if args.types().next().is_some() {
			"deriving Repr, DecidableEq, BEq, Inhabited"
		} else {
			"deriving Repr, DecidableEq, Inhabited"
		};
		// Only an order Rust's agrees with: Lean orders variants by declaration and Rust's
		// derive by discriminant, so an enum whose two disagree gets none.
		if self.structural_ord(ty) {
			out += ", Ord";
		}
		out += "\n";
		Ok(out)
	}

	/// The Lean binders of `did`'s generics: `{N : UInt64}` and `{T : Type} [...]`.
	pub fn binders(&mut self, did: DefId) -> R<String> {
		let tcx = self.tcx;
		let mut out = String::new();
		let params = all_params(tcx, did);
		let eq = tcx.lang_items().eq_trait();
		let ord = tcx.get_diagnostic_item(rustc_span::sym::Ord);
		let env = tcx.param_env(did);
		// Lean binds an instance per parameter, so a bound such as `Option<T>: Ord`, or one on
		// a trait with `Ord` above it, has none to give a body that orders an `Option<T>`.
		let instanced = [
			eq,
			ord,
			tcx.lang_items().partial_ord_trait(),
			tcx.get_diagnostic_item(rustc_span::sym::Eq),
		];
		let mut owner = Some(did);
		while let Some(d) = owner {
			let clauses = tcx.clauses_of(d);
			for (clause, span) in clauses.clauses {
				let Some(t) = clause.as_trait_clause() else { continue };
				let self_ty = t.self_ty().skip_binder();
				if self_ty.has_param()
					&& !matches!(self_ty.kind(), ty::Param(_))
					&& tcx
						.supertrait_def_ids(t.def_id())
						.any(|s| self.translated(s) || instanced.contains(&Some(s)))
				{
					return refuse(
						*span,
						format!(
							"a bound on `{self_ty}` is not supported, since Lean binds instances only on type parameters"
						),
					);
				}
			}
			owner = clauses.parent;
		}
		for param in params {
			let name = self.param(did.krate, param.name);
			match param.kind {
				ty::GenericParamDefKind::Lifetime => {}
				// A value of it is a Lean function, whose type the parameter's own type names.
				ty::GenericParamDefKind::Type { .. } if self.fn_param(did, &param) => {}
				ty::GenericParamDefKind::Const { .. } => {
					let ty = tcx.type_of(param.def_id).instantiate_identity().skip_norm_wip();
					out += &format!(" {{{name} : {}}}", self.ty(ty, tcx.def_span(param.def_id))?);
				}
				ty::GenericParamDefKind::Type { .. } => {
					out += &format!(" {{{name} : Type}} [Inhabited {name}]");
					let mut bounds: Vec<DefId> = env
						.caller_bounds()
						.all_clauses(tcx)
						.iter()
						.filter_map(|p| p.as_trait_clause())
						.filter(
							|t| matches!(t.self_ty().skip_binder().kind(), ty::Param(pp) if pp.index == param.index),
						)
						.map(|t| t.def_id())
						.collect();
					let mut seen = HashSet::new();
					bounds.retain(|b| seen.insert(*b));
					if bounds.iter().any(|b| Some(*b) == eq) {
						out += &format!(" [DecidableEq {name}]");
					}
					if bounds.iter().any(|b| Some(*b) == ord) {
						out += &format!(" [Ord {name}]");
					}
					for b in bounds {
						if self.translated(b) && self.class(b, tcx.def_span(did))? {
							let binder = self.trait_binder(did, param.index, b);
							out += &format!(" [{binder} : {} {name}]", self.adt_name(b));
						}
					}
				}
			}
		}
		Ok(out)
	}

	/// Translate trait `did` to a Lean class once, each method a field in `Rust.M`, since an
	/// impl may panic; `false` for a trait with no methods, which needs none.
	fn class(&mut self, did: DefId, span: Span) -> R<bool> {
		// Named as the trait's own crate names it, in whose file it is written.
		let outer = std::mem::replace(&mut self.krate, did.krate);
		let owner = self.owner.replace(did);
		let class = self.class_in(did, span);
		self.owner = owner;
		self.krate = outer;
		class
	}

	fn trait_field(&self, method: DefId) -> String {
		self.fn_name(method)
			.rsplit('.')
			.next()
			.expect("names have parts")
			.to_string()
	}

	fn class_in(&mut self, did: DefId, span: Span) -> R<bool> {
		let tcx = self.tcx;
		let methods: Vec<DefId> = tcx
			.associated_items(did)
			.in_definition_order()
			.filter(|i| i.is_fn())
			.map(|i| i.def_id)
			.collect();
		if methods.is_empty() && tcx.associated_items(did).in_definition_order().next().is_none() {
			return Ok(false);
		}
		match self.traits.get(&did) {
			Some(true) => return Ok(true),
			Some(false) => return refuse(span, format!("trait `{}` is not supported", tcx.item_name(did))),
			None => {}
		}
		self.traits.insert(did, false);
		let name = self.adt_name(did);
		let mut out = format!("/-- `{}` -/\nclass {name} (Self : Type) where\n", self.rust_path(did));
		if tcx.generics_of(did).own_params.len() > 1 {
			return refuse(span, format!("generic trait `{}` is not supported", tcx.item_name(did)));
		}
		for item in tcx.associated_items(did).in_definition_order() {
			let m = item.def_id;
			let at = tcx.def_span(m);
			if !item.is_fn() {
				return refuse(at, "a trait's associated type or constant is not supported");
			}
			if tcx
				.generics_of(m)
				.own_params
				.iter()
				.any(|p| !matches!(p.kind, ty::GenericParamDefKind::Lifetime))
			{
				return refuse(at, "a generic trait method is not supported");
			}
			let sig = tcx.fn_sig(m).instantiate_identity().skip_norm_wip().skip_binder();
			let mut parts = Vec::new();
			for input in sig.inputs() {
				if matches!(input.kind(), ty::Ref(_, _, ty::Mutability::Mut)) {
					return refuse(at, "a trait method taking a mutable reference is not supported");
				}
				parts.push(self.ty(*input, at)?);
			}
			parts.push(format!("Rust.M {}", self.ty(sig.output(), at)?));
			let field = self.trait_field(m);
			out += &format!("  {field} : {}\n", parts.join(" → "));
		}
		self.traits.insert(did, true);
		self.module(did.krate);
		self.classes.entry(did.krate).or_default().push(out);
		Ok(true)
	}

	/// A shared trait object stores each method already bound to the value it borrows.
	fn dyn_trait(&mut self, ty: Ty<'tcx>, span: Span) -> R<DefId> {
		let tcx = self.tcx;
		let ty::Dynamic(preds, ..) = ty.kind() else {
			unreachable!("trait object")
		};
		let Some(tr) = preds.principal_def_id().filter(|&tr| self.translated(tr)) else {
			return refuse(span, format!("`{ty}` has no Lean model"));
		};
		let has_super_methods = tcx
			.supertrait_def_ids(tr)
			.any(|t| t != tr && tcx.associated_items(t).in_definition_order().any(|item| item.is_fn()));
		if has_super_methods || !self.class(tr, span)? {
			return refuse(
				span,
				format!("`{ty}` needs a trait with methods and no supertrait methods"),
			);
		}
		if !self.dyn_traits.contains(&tr) {
			let outer = std::mem::replace(&mut self.krate, tr.krate);
			let text = self.dyn_declaration(tr);
			self.krate = outer;
			self.classes.entry(tr.krate).or_default().push(text?);
			self.dyn_traits.insert(tr);
		}
		Ok(tr)
	}

	fn dyn_declaration(&mut self, tr: DefId) -> R<String> {
		let tcx = self.tcx;
		let mut text = format!("structure {}.Dyn' where\n", self.adt_name(tr));
		for item in tcx.associated_items(tr).in_definition_order() {
			let sig = tcx
				.fn_sig(item.def_id)
				.instantiate_identity()
				.skip_norm_wip()
				.skip_binder();
			let span = tcx.def_span(item.def_id);
			let unsupported = |t: Ty<'tcx>| {
				t.has_param()
					|| self.holds_mut(t)
					|| t.walk()
						.any(|a| a.as_type().is_some_and(|t| matches!(t.kind(), ty::Dynamic(..))))
			};
			if !matches!(sig.inputs().first().map(|t| t.kind()), Some(ty::Ref(_, t, ty::Mutability::Not))
				if matches!(t.kind(), ty::Param(p) if p.index == 0))
				|| sig.inputs()[1..].iter().copied().any(unsupported)
				|| unsupported(sig.output())
			{
				return refuse(
					span,
					"a trait object method needs `&self` and supported arguments and result",
				);
			}
			let ty = self.fn_ty(&sig.inputs()[1..], sig.output(), span)?;
			text += &format!("  {} : {ty}\n", self.trait_field(item.def_id));
		}
		text += "  deriving Inhabited\n";
		Ok(text)
	}

	/// Translate one function to its Lean definitions.
	fn function(&mut self, did: DefId) -> R<String> {
		let tcx = self.tcx;
		let span = tcx.def_span(did);
		if bodiless(tcx, did) {
			let kind = match tcx.is_foreign_item(did) {
				true => "an `extern` function",
				false => "a trait's required method",
			};
			return refuse(
				span,
				format!("`{}`, {kind}, has no body to translate", self.rust_path(did)),
			);
		}
		if !tcx.is_mir_available(did) {
			return refuse(
				span,
				format!(
					"`{}` has no MIR to translate, as in a crate built without rust2-lean's profile",
					self.rust_path(did)
				),
			);
		}
		let body = tcx.optimized_mir(did);
		self.krate = did.krate;
		if body.coroutine.is_some() {
			return refuse(span, "async functions and coroutines are not supported");
		}
		self.env = TypingEnv::post_analysis(tcx, did);
		self.owner = Some(did);
		let text = self.function_in_env(did, body, span);
		self.env = TypingEnv::fully_monomorphized();
		self.owner = None;
		text
	}

	fn function_in_env(&mut self, did: DefId, body: &'tcx Body<'tcx>, span: Span) -> R<String> {
		// The declaration's refusals first, so a bound it cannot bind is named there rather than
		// at a use in the body.
		let mut binders = self.binders(did)?;
		for (i, local) in std::iter::once(mir::RETURN_PLACE).chain(body.args_iter()).enumerate() {
			let decl = &body.local_decls[local];
			if self.contains_destructor(decl.ty) && !(i == 1 && self.destructor(decl.ty.peel_refs()) == Some(did)) {
				return refuse(
					decl.source_info.span,
					"a parameter or result containing a type with a `Drop` impl is not supported",
				);
			}
		}
		let mut fx = Fx::new(self, did, body)?;
		let nodes = fx.nodes()?;
		if fx.stateful() {
			fx.cx.stateful.insert(did);
		}
		let sig = match fx.lens_closure() {
			true => fx.lens_signature(&nodes)?,
			false => fx.signature()?,
		};
		// A trait's default body, whose name the class's field takes: a call through the bound
		// reaches the field.
		let mut name = fx.cx.fn_name(did);
		if trait_method(fx.cx.tcx, did) {
			structure::prime(&mut name);
		}
		let mut generics = fx.cx.generic_names(did);
		for p in all_params(fx.cx.tcx, did) {
			if fx.clones.contains(&p.index) {
				let name = clone_binder(p.index);
				let ty = fx.cx.param(did.krate, p.name);
				binders += &format!(" [{name} : Rust.Clone {ty}]");
				generics.push(name);
			}
		}
		let clones = fx.clones;
		let lowered = structure::Function {
			name,
			binders,
			params: sig.params,
			ret: sig.ret,
			ret_value: sig.ret_value,
			vars: fx.vars,
			nodes,
			reserved: fx.reserved,
			generics,
		};
		let (text, monadic) = structure::emit(lowered).map_err(|msg| Refusal { span, msg })?;
		let shape = self.shapes.get_mut(&did).expect("ordered functions have shapes");
		shape.monadic = monadic;
		shape.clones = clones;
		Ok(text)
	}
}

/// Every generic parameter in scope at `did`, outermost first. A closure's are its
/// function's.
fn all_params(tcx: TyCtxt<'_>, did: DefId) -> Vec<ty::GenericParamDef> {
	let mut params = Vec::new();
	let mut g = Some(tcx.generics_of(did));
	let mut own = !tcx.is_closure_like(did);
	while let Some(gen_) = g {
		if own {
			params.splice(0..0, gen_.own_params.iter().cloned());
		}
		own = true;
		g = gen_.parent.map(|p| tcx.generics_of(p));
	}
	params
}

/// A name Rust identifiers cannot shadow.
fn clone_binder(index: u32) -> String {
	format!("rustClone'{index}")
}

/// A field's Lean name: a tuple field `0` is `x0`.
fn field_ident(field: &ty::FieldDef) -> String {
	match field.name.as_str() {
		n if n.chars().all(|c| c.is_ascii_digit()) => format!("x{n}"),
		n => structure::ident(n),
	}
}

/// The translated function a call of `callee` with `args` runs, if it resolves to one.
fn resolve_local<'tcx>(
	tcx: TyCtxt<'tcx>,
	env: TypingEnv<'tcx>,
	callee: DefId,
	args: GenericArgsRef<'tcx>,
) -> Option<(DefId, GenericArgsRef<'tcx>)> {
	let instance = ty::Instance::try_resolve(tcx, env, callee, args).ok().flatten()?;
	let did = instance.def_id();
	(translated(tcx, did)
		&& matches!(instance.def, ty::InstanceKind::Item(_))
		&& matches!(tcx.def_kind(did), DefKind::Fn | DefKind::AssocFn)
		&& !skipped(tcx, did))
	.then_some((did, instance.args))
}

/// The translated `next` that `Iterator` method `callee` drains, when it reads every item of an
/// iterator written in a translated crate, such as `count`, with its generic arguments.
fn drained_next<'tcx>(
	tcx: TyCtxt<'tcx>,
	env: TypingEnv<'tcx>,
	callee: DefId,
	args: GenericArgsRef<'tcx>,
) -> Option<(DefId, GenericArgsRef<'tcx>)> {
	let iterator = tcx.get_diagnostic_item(rustc_span::sym::Iterator)?;
	if tcx.trait_of_assoc(callee) != Some(iterator) || !DRAINS.contains(&tcx.item_name(callee).as_str()) {
		return None;
	}
	if delegates_translated(tcx, env, callee, args) {
		return None;
	}
	own_next(tcx, env, args.type_at(0))
}

/// The translated `next` of `ty`, an iterator written in a translated crate, with its generic
/// arguments.
fn own_next<'tcx>(tcx: TyCtxt<'tcx>, env: TypingEnv<'tcx>, ty: Ty<'tcx>) -> Option<(DefId, GenericArgsRef<'tcx>)> {
	let iterator = tcx.get_diagnostic_item(rustc_span::sym::Iterator)?;
	let ty::Adt(def, _) = ty.kind() else {
		return None;
	};
	if !translated(tcx, def.did()) {
		return None;
	}
	let next = tcx
		.associated_items(iterator)
		.filter_by_name_unhygienic(rustc_span::sym::next)
		.next()?
		.def_id;
	resolve_local(tcx, env, next, tcx.mk_args(&[ty.into()]))
}

/// The translated `next` of each iterator written in a translated crate that `Iterator` method
/// `callee` adapts into a `Rust.Iter`, which steps it by that `next`: `scan`'s, `map`'s, and
/// `chain`'s sources.
fn adapted_nexts<'tcx>(
	tcx: TyCtxt<'tcx>,
	env: TypingEnv<'tcx>,
	callee: DefId,
	args: GenericArgsRef<'tcx>,
) -> Vec<DefId> {
	let Some(iterator) = tcx.get_diagnostic_item(rustc_span::sym::Iterator) else {
		return Vec::new();
	};
	if tcx.trait_of_assoc(callee) != Some(iterator) {
		return Vec::new();
	}
	let sources: &[usize] = match tcx.item_name(callee).as_str() {
		"scan" | "map" => &[0],
		"chain" => &[0, 1],
		_ => &[],
	};
	sources
		.iter()
		.filter_map(|&i| own_next(tcx, env, args.type_at(i)))
		.filter_map(|(next, _)| beside_next(tcx, next).is_none().then_some(next))
		.collect()
}

/// Whether consumer `callee` hands its iterator to an impl that may never call `next`, as
/// `collect` does to its target's `FromIterator` and `sum` to its `Sum`: any but `std`'s for the
/// targets the models drain, a `Vec`, an `Arc`, or a `BTreeSet`, or an integer. Another target's,
/// such as `Option`'s, hands a lazy adaptor on to its own target's, and one a translated crate
/// writes, or one that does not resolve, may ignore it.
fn delegates_translated<'tcx>(
	tcx: TyCtxt<'tcx>,
	env: TypingEnv<'tcx>,
	callee: DefId,
	args: GenericArgsRef<'tcx>,
) -> bool {
	// `count`, `min`, and `min_by_key` read every item themselves.
	let drained = match tcx.item_name(callee).as_str() {
		"collect" => matches!(args.type_at(1).kind(), ty::Adt(def, _)
			if tcx.lang_items().owned_box().is_some_and(|b| b.krate == def.did().krate)
				&& matches!(tcx.item_name(def.did()).as_str(), "Vec" | "Arc" | "BTreeSet")),
		"sum" => args.type_at(1).is_integral(),
		_ => return false,
	};
	if !drained {
		return true;
	}
	// The bound on the consumer's own parameter, `B: FromIterator<Self::Item>` or
	// `S: Sum<Self::Item>`, with the trait's one method.
	let Some((bound, method)) = tcx
		.param_env(callee)
		.caller_bounds()
		.all_clauses(tcx)
		.iter()
		.filter_map(|c| c.as_trait_clause())
		.filter(|t| matches!(t.self_ty().skip_binder().kind(), ty::Param(p) if p.index == 1))
		.find_map(|t| {
			let method = tcx
				.associated_items(t.def_id())
				.in_definition_order()
				.find(|i| i.is_fn())?;
			Some((t.skip_binder().trait_ref, method.def_id))
		})
	else {
		return true;
	};
	let trait_args = ty::EarlyBinder::bind(tcx, bound.args)
		.instantiate(tcx, args)
		.skip_norm_wip();
	// The method's own parameter is the iterator.
	let method_args = tcx.mk_args_from_iter(trait_args.iter().chain([args[0]]));
	let Ok(method_args) = tcx.try_normalize_erasing_regions(env, ty::Unnormalized::new_wip(method_args)) else {
		return true;
	};
	ty::Instance::try_resolve(tcx, env, method, method_args)
		.ok()
		.flatten()
		.is_none_or(|i| translated(tcx, i.def_id()))
}

/// A method the `Iterator` impl of translated `next` writes beside it, such as `fold`, which a
/// consumer reaches instead of calling `next` alone.
fn beside_next(tcx: TyCtxt<'_>, next: DefId) -> Option<rustc_span::Symbol> {
	let imp = tcx.impl_of_assoc(next)?;
	tcx.associated_items(imp)
		.in_definition_order()
		.find(|i| i.is_fn() && i.name() != rustc_span::sym::next)
		.map(|i| i.name())
}

/// The translated functions a body names, called or not, with the generic arguments it passes,
/// and the `next` of an iterator written in a translated crate that a consumer drains.
struct FnUses<'tcx> {
	tcx: TyCtxt<'tcx>,
	env: TypingEnv<'tcx>,
	out: Vec<DefId>,
}

impl<'tcx> mir::visit::Visitor<'tcx> for FnUses<'tcx> {
	fn visit_const_operand(&mut self, c: &mir::ConstOperand<'tcx>, _: mir::Location) {
		let ty::FnDef(callee, args) = *c.ty().kind() else {
			return;
		};
		let args = args.skip_binder();
		if let Some((did, _)) = resolve_local(self.tcx, self.env, callee, args) {
			self.out.push(did);
		}
		if let Some((next, _)) = drained_next(self.tcx, self.env, callee, args)
			&& beside_next(self.tcx, next).is_none()
		{
			self.out.push(next);
		}
		self.out.extend(adapted_nexts(self.tcx, self.env, callee, args));
	}
}

/// The types each `mem::take` a body names takes, called or passed by name.
struct TakenByName<'tcx> {
	tcx: TyCtxt<'tcx>,
	tys: Vec<Ty<'tcx>>,
}

impl<'tcx> mir::visit::Visitor<'tcx> for TakenByName<'tcx> {
	fn visit_const_operand(&mut self, c: &mir::ConstOperand<'tcx>, _: mir::Location) {
		if let ty::FnDef(callee, args) = *c.ty().kind()
			&& matches!(
				self.tcx.def_path_str(callee).as_str(),
				"std::mem::take" | "core::mem::take"
			) {
			self.tys.push(args.skip_binder().type_at(0));
		}
	}
}

/// Whether `did` is translated from its MIR: the package's, or a dependency's outside the
/// sysroot, whose `core`, `alloc`, and `std` keep their models.
fn translated(tcx: TyCtxt<'_>, did: DefId) -> bool {
	did.is_local() || !sysroot(tcx, did.krate)
}

/// Whether crate `krate` came prebuilt with the toolchain, so its MIR was not kept.
fn sysroot(tcx: TyCtxt<'_>, krate: CrateNum) -> bool {
	let roots: Vec<&std::path::Path> = tcx.sess.opts.sysroot.all_paths().collect();
	tcx.used_crate_source(krate)
		.paths()
		.any(|p| roots.iter().any(|r| p.starts_with(r)))
}

/// Whether `did` is a trait's own method, not an impl's: a call reaches its class's field, and a
/// default body is a definition of its own.
fn trait_method(tcx: TyCtxt<'_>, did: DefId) -> bool {
	tcx.trait_of_assoc(did).is_some() && tcx.impl_of_assoc(did).is_none()
}

/// Whether `did` is a function without a body: an `extern` one, or a trait's without a default.
fn bodiless(tcx: TyCtxt<'_>, did: DefId) -> bool {
	tcx.is_foreign_item(did) || (tcx.trait_of_assoc(did).is_some() && !tcx.defaultness(did).has_value())
}

/// Whether a function is left out of the translation: a derived impl's, which is modeled
/// structurally where it is called, or `Debug` formatting, which the translation leaves out.
fn skipped(tcx: TyCtxt<'_>, did: DefId) -> bool {
	tcx.impl_of_assoc(did).is_some_and(|imp| builtin_derived(tcx, imp))
		|| tcx.trait_impl_of_assoc(did).is_some_and(|imp| {
			Some(tcx.impl_trait_ref(imp).instantiate_identity().skip_norm_wip().def_id)
				== tcx.get_diagnostic_item(rustc_span::sym::Debug)
		})
}

/// What a mutable reference local stands for.
#[derive(Clone, Copy)]
enum Mutable<'tcx> {
	/// A parameter: its pointee is a Lean variable, returned at the end.
	Param,
	/// A borrow of this place, written to directly.
	Borrow(Place<'tcx>),
	/// A `&mut` a call returned, or taken out of a value that holds one: a [`Lens`], which
	/// the call's model fills in [`Fx::lenses`].
	Lens,
}

/// Where a `&mut` that no MIR place names points: a place, then steps no place has, such as
/// the value at a key of a map. Reading through it is the steps' getters, and writing is
/// their setters, back into the place, so value semantics hold without backward functions.
#[derive(Clone)]
struct Lens<'tcx> {
	base: Place<'tcx>,
	steps: Vec<Proj>,
}

/// A function applied to its arguments, as a call lowers it.
struct Application<'tcx> {
	call: Ex,
	/// Whether it runs in `Rust.M`.
	monadic: bool,
	/// Whether its result is `()`, which it leaves out when it writes something back.
	unit: bool,
	/// The places it took a `&mut` of, whose values it returns after its result, in order.
	writebacks: Vec<Place<'tcx>>,
}

/// A function's Lean signature.
struct Signature {
	params: Vec<(String, String)>,
	ret: String,
	/// What the function returns: its result, then each mutable parameter's final value.
	ret_value: Ex,
}

/// One function's lowering.
struct Fx<'a, 'tcx> {
	cx: &'a mut Cx<'tcx>,
	did: DefId,
	body: &'tcx Body<'tcx>,
	env: TypingEnv<'tcx>,
	vars: Vec<Var>,
	/// Each MIR local's variable, if it has one.
	local_var: Vec<Option<usize>>,
	mutable: HashMap<Local, Mutable<'tcx>>,
	/// How many times each local is read.
	uses: Vec<usize>,
	/// How many times each local is assigned whole.
	defs: Vec<usize>,
	/// How many times each local is written through a projection.
	partial: Vec<usize>,
	/// How many times each local is read through a projection.
	projected: Vec<usize>,
	/// Temporaries that copy a local that never changes, which reads of them read.
	copies: HashMap<Local, Local>,
	/// Checked operations' locals once asserted, which hold the result alone.
	asserted: HashSet<Local>,
	/// The node each block lowers into.
	node_of: Vec<Option<usize>>,
	/// The variables a match on a place's variant binds its fields to.
	pattern: HashMap<(Place<'tcx>, VariantIdx), Vec<usize>>,
	/// Locals holding a place's discriminant, which only a switch reads.
	discr: HashMap<Local, Place<'tcx>>,
	/// Locals holding `(result, overflowed)` of a checked operation, until its assert.
	checked: HashMap<Local, (BinOp, Ex, Ex)>,
	/// Temporaries whose one read follows their one write in the same node, by value.
	pending: HashMap<Local, Ex>,
	/// The node being lowered, and the place writes so far in it.
	written: HashSet<usize>,
	/// What each [`Mutable::Lens`] local points at, once its call is lowered.
	lenses: HashMap<Local, Lens<'tcx>>,
	/// Values holding a `&mut` that a lens model made, such as `get_mut`'s `Option<&mut V>`
	/// or `entry`'s `Entry`: the lens a `&mut` taken out of each is. The value itself is a
	/// copy of what it points at, which only a match reads.
	carriers: HashMap<Local, Lens<'tcx>>,
	/// Names a variable would shadow: the first part of a qualified name the emitted code uses,
	/// and the generic parameters in scope.
	reserved: HashSet<String>,
	/// The tuples of arguments a call through `Fn` takes, made just before it, as the operands
	/// they are made of, which the call passes one by one, a `&mut` among them written back.
	spread: HashMap<Local, Vec<Operand<'tcx>>>,
	/// Type parameters this body or one of its callees needs to clone.
	clones: BTreeSet<u32>,
	/// Each `fmt::Arguments::new` call's template, by the block it ends, as its pieces.
	templates: HashMap<BasicBlock, Result<Vec<fmt::Piece>, String>>,
	/// The temporaries holding a template, which only its call reads.
	template_locals: HashSet<Local>,
	/// The `fmt::Argument`s a translated `Display` impl formats, which a panic's message refuses.
	displayed: HashSet<Local>,
}

impl<'a, 'tcx> Fx<'a, 'tcx> {
	/// Lower a definition reached by selecting an implementation, as a direct call would.
	fn implementation(&mut self, did: DefId, span: Span) -> R<()> {
		if self.cx.lowering.contains(&did) {
			return refuse(span, "recursion through a trait implementation is not supported");
		}
		self.cx.implicit_calls.entry(self.did).or_default().push(did);
		self.cx.lower(did);
		Ok(())
	}

	/// The instantiated clone operation, or no function when cloning is the identity.
	fn clone_fn(&mut self, ty: Ty<'tcx>, span: Span) -> R<Option<String>> {
		if self.cx.clone_copies(ty) {
			return Ok(None);
		}
		let tcx = self.cx.tcx;
		let clone = tcx.lang_items().clone_trait().expect("Clone lang item");
		if let ty::Param(p) = ty.kind()
			&& self.cx.param_bounds(self.did, p.index).contains(&clone)
			&& self.cx.fn_param_of(self.did, p.index).is_none()
		{
			self.clones.insert(p.index);
			return Ok(Some(format!("(@Rust.Clone.clone _ {})", clone_binder(p.index))));
		}
		if let Some(instance) = self.cx.clone_instance(ty)
			&& matches!(instance.def, ty::InstanceKind::Item(_))
			&& self.cx.translated(instance.def_id())
		{
			let did = instance.def_id();
			self.implementation(did, span)?;
			return self
				.monadic_function(did, instance.args, span)
				.map(|f| Some(format!("({f})")));
		}
		if let ty::Adt(def, args) = ty.kind()
			&& let Some(elems) = self.cx.std_container(def.did(), args)
		{
			let mut elems = elems.collect::<Vec<_>>();
			let map = match self.cx.std_name(def.did()).as_str() {
				"Option" => "Option.mapM",
				"Result" => "Rust.cloneResult",
				"Vec" => "Array.mapM",
				"VecDeque" => "Rust.VecDeque.cloneM",
				// An empty one clones to a fresh one.
				"BTreeMap" | "BTreeSet" if elems.iter().all(|t| self.cx.clone_copies(*t)) => {
					let ns = self.cx.std_name(def.did());
					return Ok(Some(format!("(pure ∘ Rust.{ns}.clone)")));
				}
				"BTreeMap" if self.cx.clone_copies(args.type_at(0)) => {
					elems.remove(0);
					"Rust.BTreeMap.cloneValues"
				}
				"BTreeMap" | "BTreeSet" => {
					return refuse(span, "cloning ordered keys that may change is not supported");
				}
				"Reverse" => "Rust.Reverse.cloneM",
				_ => return refuse(span, format!("cloning `{ty}` has no Lean model")),
			};
			let mut text = map.to_string();
			for elem in elems {
				let f = self.clone_fn(elem, span)?.unwrap_or_else(|| "pure".into());
				text += &format!(" {f}");
			}
			return Ok(Some(format!("({text})")));
		}
		if let ty::Array(elem, _) = ty.kind() {
			let f = self.clone_fn(*elem, span)?.unwrap_or_else(|| "pure".into());
			return Ok(Some(format!("(Vector.mapM {f})")));
		}
		if let ty::Tuple(fields) = ty.kind() {
			let mut values = Vec::new();
			for (i, field) in fields.iter().enumerate() {
				let x = tuple_field("x₀", i, fields.len());
				values.push(match self.clone_fn(field, span)? {
					Some(f) => format!("(← {f} {x})"),
					None => x,
				});
			}
			return Ok(Some(format!("(fun x₀ => do pure ({}))", values.join(", "))));
		}
		refuse(span, format!("cloning `{ty}` may not copy it"))
	}

	/// Instantiate the clone arguments the callee needs at this use of its definition.
	fn clone_args(&mut self, did: DefId, args: GenericArgsRef<'tcx>, span: Span) -> R<String> {
		let mut text = String::new();
		// A call through a trait's bound reaches its class's field, which takes none of a default
		// body's clones.
		if trait_method(self.cx.tcx, did) {
			return Ok(text);
		}
		let clones = self
			.cx
			.shapes
			.get(&did)
			.map(|shape| shape.clones.clone())
			.unwrap_or_default();
		for index in clones {
			let ty = args.type_at(index as usize);
			let f = match ty.kind() {
				ty::Param(p) => {
					self.clone_fn(ty, span)?;
					clone_binder(p.index)
				}
				_ => format!("⟨{}⟩", self.clone_fn(ty, span)?.unwrap_or_else(|| "pure".into())),
			};
			text += &format!(" ({} := {f})", clone_binder(index));
		}
		Ok(text)
	}

	/// The methods of a concrete Rust impl, partially applied to their generic arguments.
	fn trait_methods(&mut self, tr: DefId, ty: Ty<'tcx>, span: Span) -> R<Vec<(String, String)>> {
		let tcx = self.cx.tcx;
		let mut methods = Vec::new();
		for m in tcx.associated_items(tr).in_definition_order() {
			// `Self`, and each of the method's own lifetimes erased.
			let mut generic = None;
			let args = ty::GenericArgs::for_item(tcx, m.def_id, |param, _| match param.kind {
				ty::GenericParamDefKind::Lifetime => tcx.lifetimes.re_erased.into(),
				_ => {
					if param.index != 0 {
						generic = Some(param.name);
					}
					ty.into()
				}
			});
			if let Some(name) = generic {
				return refuse(
					span,
					format!(
						"building a dictionary for `{}`, generic over `{name}`, is not supported",
						tcx.def_path_str(m.def_id)
					),
				);
			}
			let Some((did, args)) = resolve_local(tcx, self.env, m.def_id, args) else {
				return refuse(
					span,
					format!(
						"`{ty}` has no translated implementation of `{}`",
						tcx.def_path_str(m.def_id)
					),
				);
			};
			if tcx.impl_of_assoc(did).is_none() {
				return refuse(
					span,
					format!(
						"building a dictionary using default method `{}` is not supported",
						tcx.def_path_str(m.def_id)
					),
				);
			}
			self.implementation(did, span)?;
			let value = self.monadic_function(did, args, span)?;
			methods.push((self.cx.trait_field(m.def_id), value));
		}
		Ok(methods)
	}

	fn monadic_function(&mut self, did: DefId, args: GenericArgsRef<'tcx>, span: Span) -> R<String> {
		let text = self.callee_text(did, args, span)?;
		if self.cx.shapes[&did].monadic {
			return Ok(text);
		}
		let sig = self
			.cx
			.tcx
			.fn_sig(did)
			.instantiate_identity()
			.skip_norm_wip()
			.skip_binder();
		if sig.inputs().is_empty() {
			return Ok(format!("pure ({text})"));
		}
		let vars = (0..sig.inputs().len())
			.map(|i| format!("x'{i}"))
			.collect::<Vec<_>>()
			.join(" ");
		Ok(format!("fun {vars} => pure ({text} {vars})"))
	}

	fn function_pointer(&mut self, f: DefId, args: GenericArgsRef<'tcx>, ty: Ty<'tcx>, span: Span) -> R<Ex> {
		let sig = self.cx.pointer_sig(ty, span)?;
		let Some((did, args)) = resolve_local(self.cx.tcx, self.env, f, args) else {
			return refuse(span, "a function pointer needs a translated function");
		};
		self.implementation(did, span)?;
		let f = self.monadic_function(did, args, span)?;
		Ok(atom(if sig.inputs().is_empty() {
			format!("(fun _ => {f})")
		} else {
			format!("({f})")
		}))
	}

	fn trait_object(&mut self, src: Ty<'tcx>, dest: Ty<'tcx>, v: Ex, span: Span) -> R<Ex> {
		let tr = self.cx.dyn_trait(dest, span)?;
		let fields = self.trait_methods(tr, src, span)?;
		let tcx = self.cx.tcx;
		let mut out = Vec::new();
		for ((name, f), item) in fields.into_iter().zip(tcx.associated_items(tr).in_definition_order()) {
			let sig = tcx
				.fn_sig(item.def_id)
				.instantiate_identity()
				.skip_norm_wip()
				.skip_binder();
			let params = (1..sig.inputs().len())
				.map(|i| format!("a'{i}"))
				.collect::<Vec<_>>()
				.join(" ");
			let binder = if params.is_empty() { "_" } else { &params };
			out.push(format!("{name} := fun {binder} => ({f}) obj' {params}"));
		}
		let dest = self.cx.ty(dest, span)?;
		Ok(compound(
			format!("(let obj' := {}; ({{ {} }} : {dest}))", v.text, out.join(", ")),
			&[&v],
		))
	}

	fn new(cx: &'a mut Cx<'tcx>, did: DefId, body: &'tcx Body<'tcx>) -> R<Self> {
		let tcx = cx.tcx;
		let n = body.local_decls.len();
		let mut reserved = cx.root_names(did.krate).clone();
		reserved.extend(cx.generic_names(did));
		let mut fx = Fx {
			cx,
			did,
			body,
			env: TypingEnv::post_analysis(tcx, did),
			vars: Vec::new(),
			local_var: vec![None; n],
			mutable: HashMap::new(),
			uses: vec![0; n],
			defs: vec![0; n],
			partial: vec![0; n],
			projected: vec![0; n],
			copies: HashMap::new(),
			asserted: HashSet::new(),
			node_of: vec![None; body.basic_blocks.len()],
			pattern: HashMap::new(),
			discr: HashMap::new(),
			checked: HashMap::new(),
			pending: HashMap::new(),
			written: HashSet::new(),
			lenses: HashMap::new(),
			carriers: HashMap::new(),
			reserved,
			spread: HashMap::new(),
			clones: BTreeSet::new(),
			templates: HashMap::new(),
			template_locals: HashSet::new(),
			displayed: HashSet::new(),
		};
		fx.count();
		fx.find_spread();
		fx.find_templates();
		fx.find_mutable()?;
		fx.find_copies();
		fx.make_vars()?;
		Ok(fx)
	}

	/// Count each local's reads and writes.
	fn count(&mut self) {
		struct Counter<'b> {
			uses: &'b mut Vec<usize>,
			defs: &'b mut Vec<usize>,
			partial: &'b mut Vec<usize>,
			projected: &'b mut Vec<usize>,
		}
		impl<'tcx> mir::visit::Visitor<'tcx> for Counter<'_> {
			fn visit_local(&mut self, local: Local, ctx: mir::visit::PlaceContext, _: mir::Location) {
				use mir::visit::{MutatingUseContext, NonUseContext, PlaceContext};
				match ctx {
					PlaceContext::NonUse(
						NonUseContext::StorageDead | NonUseContext::StorageLive | NonUseContext::VarDebugInfo,
					) => {}
					PlaceContext::MutatingUse(MutatingUseContext::Store | MutatingUseContext::Call) => {
						self.defs[local.as_usize()] += 1
					}
					PlaceContext::MutatingUse(MutatingUseContext::Drop) | PlaceContext::NonUse(_) => {}
					_ => self.uses[local.as_usize()] += 1,
				}
			}
			fn visit_place(&mut self, place: &Place<'tcx>, ctx: mir::visit::PlaceContext, loc: mir::Location) {
				use mir::visit::{MutatingUseContext, PlaceContext};
				// A write through a projection reads the rest of its base.
				if !place.projection.is_empty()
					&& matches!(
						ctx,
						PlaceContext::MutatingUse(MutatingUseContext::Store | MutatingUseContext::Call)
					) {
					self.uses[place.local.as_usize()] += 1;
					self.partial[place.local.as_usize()] += 1;
					for elem in place.projection {
						if let ProjectionElem::Index(i) = elem {
							self.uses[i.as_usize()] += 1;
						}
					}
					return;
				}
				if !place.projection.is_empty() {
					self.projected[place.local.as_usize()] += 1;
				}
				self.super_place(place, ctx, loc);
			}
		}
		let mut counter = Counter {
			uses: &mut self.uses,
			defs: &mut self.defs,
			partial: &mut self.partial,
			projected: &mut self.projected,
		};
		mir::visit::Visitor::visit_body(&mut counter, self.body);
		// An overflow assert reads the flag, which no variable holds.
		for bb in self.body.basic_blocks.iter() {
			if let TerminatorKind::Drop { place, .. } = bb.terminator().kind
				&& self.cx.destructor(place.ty(self.body, self.cx.tcx).ty).is_some()
			{
				self.uses[place.local.as_usize()] += 1;
			}
			if let TerminatorKind::Assert {
				cond: Operand::Move(p) | Operand::Copy(p),
				msg,
				..
			} = &bb.terminator().kind
				&& matches!(**msg, AssertKind::Overflow(..))
			{
				self.uses[p.local.as_usize()] -= 1;
			}
		}
	}

	/// Find what each mutable reference local stands for.
	fn find_mutable(&mut self) -> R<()> {
		let body = self.body;
		// A `&mut` inside what the function returns, such as `get_mut`'s `Option<&mut V>`, which
		// a caller would take for a copy.
		let ret = &body.local_decls[mir::RETURN_PLACE];
		if self.cx.holds_mut(ret.ty) && !self.lens_closure() {
			// A closure's return place has no span of its own.
			let span = match ret.source_info.span.is_empty() {
				true => self.cx.tcx.def_span(self.did),
				false => ret.source_info.span,
			};
			return refuse(span, "returning a mutable reference is not supported");
		}
		// An entry's handle is only its lens, which a parameter arrives without.
		for local in body.args_iter() {
			let decl = &body.local_decls[local];
			if self.cx.entry_handle(decl.ty) {
				return refuse(decl.source_info.span, "passing a map entry's handle is not supported");
			}
		}
		for (local, decl) in body.local_decls.iter_enumerated() {
			if !matches!(decl.ty.kind(), ty::Ref(_, _, ty::Mutability::Mut)) {
				continue;
			}
			if local.as_usize() >= 1 && local.as_usize() <= body.arg_count {
				self.mutable.insert(local, Mutable::Param);
				continue;
			}
		}
		for bb in body.basic_blocks.iter() {
			for stmt in &bb.statements {
				let StatementKind::Assign(assign) = &stmt.kind else {
					continue;
				};
				let (place, rvalue) = &**assign;
				if !matches!(
					place.ty(body, self.cx.tcx).ty.kind(),
					ty::Ref(_, _, ty::Mutability::Mut)
				) {
					continue;
				}
				if !place.projection.is_empty() {
					return refuse(stmt.source_info.span, "storing a mutable reference is not supported");
				}
				let target = match rvalue {
					// A write through it could replace the lens the value holds, such as
					// `mem::replace(&mut slot, other.get_mut(&k))`, which lowering cannot follow.
					Rvalue::Ref(_, BorrowKind::Mut { .. }, borrowed)
						if self.cx.holds_mut(borrowed.ty(body, self.cx.tcx).ty) =>
					{
						return refuse(
							stmt.source_info.span,
							"borrowing a value that holds a mutable reference mutably is not supported",
						);
					}
					Rvalue::Ref(_, BorrowKind::Mut { .. }, borrowed) => *borrowed,
					Rvalue::Use(Operand::Move(from) | Operand::Copy(from), _) if from.projection.is_empty() => {
						Place::from(from.local).project_deeper(&[ProjectionElem::Deref], self.cx.tcx)
					}
					// A `&mut` copied out from behind a shared reference, as `**r` of an `r: &&mut V`
					// reads it, which only a read goes through, or out of what a closure captures,
					// which its environment holds the value of.
					Rvalue::Use(Operand::Copy(from), _) | Rvalue::CopyForDeref(from)
						if (matches!(from.projection.last(), Some(ProjectionElem::Deref))
							&& matches!(
								place_ty(body, self.cx.tcx, *from, from.projection.len() - 1).ty.kind(),
								ty::Ref(_, _, ty::Mutability::Not)
							))
							|| (self.closure_env(from.local)
								&& matches!(
									from.projection.as_slice(),
									[ProjectionElem::Deref, ProjectionElem::Field(..)]
								)) =>
					{
						from.project_deeper(&[ProjectionElem::Deref], self.cx.tcx)
					}
					// Out of a value that holds it, such as `Some(r)` of `get_mut`'s result:
					// a lens if a lens model made that value, which lowering checks.
					Rvalue::Use(Operand::Move(from) | Operand::Copy(from), _)
						if matches!(
							from.projection.as_slice(),
							[ProjectionElem::Downcast(..), ProjectionElem::Field(..)]
						) =>
					{
						if self.defs[place.local.as_usize()] != 1 {
							return refuse(
								stmt.source_info.span,
								"a mutable reference assigned twice is not supported",
							);
						}
						self.mutable.insert(place.local, Mutable::Lens);
						continue;
					}
					_ => return refuse(stmt.source_info.span, "this mutable reference is not supported"),
				};
				if self.defs[place.local.as_usize()] != 1 {
					return refuse(
						stmt.source_info.span,
						"a mutable reference assigned twice is not supported",
					);
				}
				for elem in target.projection {
					if let ProjectionElem::Index(i) = elem
						&& self.defs[i.as_usize()] > 1
					{
						return refuse(
							stmt.source_info.span,
							"borrowing at an index that changes is not supported",
						);
					}
				}
				self.mutable.insert(place.local, Mutable::Borrow(target));
			}
			// A lens, if a lens model covers the call, which lowering checks.
			if let TerminatorKind::Call {
				destination, fn_span, ..
			} = &bb.terminator().kind
				&& matches!(
					body.local_decls[destination.local].ty.kind(),
					ty::Ref(_, _, ty::Mutability::Mut)
				) {
				if !destination.projection.is_empty() || self.defs[destination.local.as_usize()] != 1 {
					return refuse(*fn_span, "a call returning a mutable reference is not supported");
				}
				self.mutable.insert(destination.local, Mutable::Lens);
			}
		}
		Ok(())
	}

	/// Find temporaries that copy a local that never changes once set.
	fn find_copies(&mut self) {
		for bb in self.body.basic_blocks.iter() {
			for stmt in &bb.statements {
				let StatementKind::Assign(assign) = &stmt.kind else {
					continue;
				};
				let (place, rvalue) = &**assign;
				let Rvalue::Use(Operand::Copy(from) | Operand::Move(from), _) = rvalue else {
					continue;
				};
				let (t, l) = (place.local, from.local);
				if place.projection.is_empty()
					&& from.projection.is_empty()
					&& t.as_usize() > self.body.arg_count
					&& self.defs[t.as_usize()] == 1
					&& self.partial[t.as_usize()] == 0
					&& self.defs[l.as_usize()] <= 1
					// A parameter arrives set, so any assignment changes it.
					&& (l.as_usize() > self.body.arg_count || self.defs[l.as_usize()] == 0)
					// Nor may a mutable borrow write either, since the copy is a separate value.
					&& !self.mutable.values().any(|m| matches!(m, Mutable::Borrow(b) if b.local == l || b.local == t))
					&& self.partial[l.as_usize()] == 0
					&& !self.mutable.contains_key(&l)
					&& !self.mutable.contains_key(&t)
					&& !self
						.body
						.var_debug_info
						.iter()
						.any(|i| matches!(i.value, VarDebugInfoContents::Place(p) if p.local == t))
				{
					self.copies.insert(t, l);
				}
			}
		}
		// A copy of a copy reads the first.
		let keys: Vec<Local> = self.copies.keys().copied().collect();
		for k in keys {
			let mut l = self.copies[&k];
			let mut hops = 0;
			while let Some(&next) = self.copies.get(&l) {
				l = next;
				hops += 1;
				if hops > self.copies.len() {
					break;
				}
			}
			self.copies.insert(k, l);
		}
	}

	/// Find the tuples of arguments that calls through `Fn` take, each made once, last in the
	/// call's own block, so nothing changes what its operands read before the call.
	fn find_spread(&mut self) {
		let tcx = self.cx.tcx;
		for bb in self.body.basic_blocks.iter() {
			let TerminatorKind::Call { func, args, .. } = &bb.terminator().kind else {
				continue;
			};
			let ty::FnDef(callee, _) = *func.ty(self.body, tcx).kind() else {
				continue;
			};
			if !tcx.trait_of_assoc(callee).is_some_and(|t| tcx.is_fn_trait(t)) {
				continue;
			}
			let Some(Operand::Move(tuple)) = args.get(1).map(|a| &a.node) else {
				continue;
			};
			if !tuple.projection.is_empty()
				|| self.defs[tuple.local.as_usize()] != 1
				|| self.uses[tuple.local.as_usize()] != 1
			{
				continue;
			}
			let made = bb.statements.iter().rposition(|s| {
				!matches!(
					s.kind,
					StatementKind::StorageLive(_) | StatementKind::StorageDead(_) | StatementKind::Nop
				)
			});
			if let Some(i) = made
				&& let StatementKind::Assign(assign) = &bb.statements[i].kind
				&& assign.0 == *tuple
				&& let Rvalue::Aggregate(kind, ops) = &assign.1
				&& matches!(**kind, AggregateKind::Tuple)
			{
				self.spread.insert(tuple.local, ops.iter().cloned().collect());
			}
		}
	}

	/// Name a variable for each local that holds a value.
	fn make_vars(&mut self) -> R<()> {
		let body = self.body;
		let mut names: Vec<Option<String>> = vec![None; body.local_decls.len()];
		for info in &body.var_debug_info {
			if let VarDebugInfoContents::Place(p) = info.value
				&& p.projection.is_empty()
				&& names[p.local.as_usize()].is_none()
			{
				names[p.local.as_usize()] = Some(info.name.to_string());
			}
		}
		for (local, decl) in body.local_decls.iter_enumerated() {
			let i = local.as_usize();
			if matches!(self.mutable.get(&local), Some(Mutable::Borrow(_) | Mutable::Lens))
				|| self.copies.contains_key(&local)
				|| self.spread.contains_key(&local)
				|| self.template_locals.contains(&local)
				|| self.cx.entry_handle(decl.ty)
			{
				continue;
			}
			let (name, user) = match (&names[i], i) {
				(Some(n), _) => (n.clone(), true),
				(None, 0) => ("ret".into(), false),
				(None, i) if i <= body.arg_count => (format!("arg{i}"), true),
				(None, i) => (format!("t{i}"), false),
			};
			let ty = match decl.ty.kind() {
				ty::Ref(_, inner, ty::Mutability::Mut) => *inner,
				_ => decl.ty,
			};
			// A checked operation's local holds its result alone.
			let ty = match ty.kind() {
				ty::Tuple(tys) if tys.len() == 2 && tys[1].is_bool() && self.is_checked(local) => tys[0],
				_ => ty,
			};
			let lean_ty = match self.cx.ty(ty, decl.source_info.span) {
				Ok(t) => t,
				// A local only a refused construct uses is refused there, with a better span.
				Err(_) if !user && i > body.arg_count => "Unit".into(),
				Err(err) => return Err(err),
			};
			self.local_var[i] = Some(self.var(&name, lean_ty, user));
		}
		Ok(())
	}

	/// Whether this is a closure returning an `Option<&mut W>` into its one argument, a `&mut V`,
	/// which lowers to the steps from that argument to what it returns, for `Option::and_then` to
	/// add to its argument's lens.
	fn lens_closure(&self) -> bool {
		let tcx = self.cx.tcx;
		let lone_mut =
			|ty: Ty<'tcx>| matches!(ty.kind(), ty::Ref(_, inner, ty::Mutability::Mut) if !self.cx.holds_mut(*inner));
		tcx.is_closure_like(self.did)
			&& self.body.arg_count == 2
			&& lone_mut(self.body.local_decls[Local::from_usize(2)].ty)
			&& matches!(self.body.local_decls[mir::RETURN_PLACE].ty.kind(),
				ty::Adt(def, args) if self.cx.std_name(def.did()) == "Option" && lone_mut(args.type_at(0)))
	}

	/// A lens closure's signature: what it returns, a copy of what it points at, then each key its
	/// steps read, which [`Cx::lens_closures`] records the steps of. The steps start at its
	/// argument, which it may not write, since its caller writes nothing back.
	fn lens_signature(&mut self, nodes: &[Node]) -> R<Signature> {
		let span = self.cx.tcx.def_span(self.did);
		let Some(lens) = self.carriers.get(&mir::RETURN_PLACE).cloned() else {
			return refuse(span, "returning this mutable reference is not supported");
		};
		let arg = self.local_var[2].expect("parameters have variables");
		if nodes
			.iter()
			.any(|n| n.ops.iter().any(|op| matches!(op, Op::Set { var, .. } if *var == arg)))
		{
			return refuse(
				span,
				"a closure that writes through its argument and returns a mutable reference into it is not supported",
			);
		}
		let (base, mut steps, _) = self.resolve(lens.base, span, false)?;
		if base != arg || steps.iter().any(|p| !matches!(p, Proj::Field(_) | Proj::Tuple(..))) {
			return refuse(
				span,
				"returning a mutable reference other than into the closure's argument is not supported",
			);
		}
		steps.extend(lens.steps);
		let ret = self.local_var[0].expect("the return place has a variable");
		let mut tys = vec![self.vars[ret].ty.clone()];
		let mut texts = vec![self.vars[ret].name.clone()];
		let mut reads: BTreeSet<usize> = [ret].into();
		for step in &steps {
			if let Proj::At(k, ty, _) = step {
				tys.push(ty.clone());
				texts.push(k.text.clone());
				reads.extend(&k.reads);
			}
		}
		self.cx.lens_closures.insert(self.did, steps);
		let mut sig = self.signature()?;
		let one = tys.len() == 1;
		sig.ret = if one {
			tys.remove(0)
		} else {
			format!("({})", tys.join(" × "))
		};
		sig.ret_value = Ex {
			text: if one {
				texts.remove(0)
			} else {
				format!("({})", texts.join(", "))
			},
			atom: true,
			monadic: false,
			reads,
			prop: None,
			lit: None,
		};
		Ok(sig)
	}

	/// Whether this is a closure that changes what it captures: it captures a `&mut`, or writes
	/// or mutably borrows what it holds, so its definition returns its environment after its
	/// result, recorded in [`Cx::stateful`].
	fn stateful(&self) -> bool {
		let env = Local::from_usize(1);
		if !self.closure_env(env) || !matches!(self.body.local_decls[env].ty.kind(), ty::Ref(_, _, ty::Mutability::Mut))
		{
			return false;
		}
		let ty::Ref(_, closure, _) = self.body.local_decls[env].ty.kind() else {
			unreachable!("matched")
		};
		let ty::Closure(_, args) = closure.kind() else {
			return false;
		};
		args.as_closure()
			.upvar_tys()
			.iter()
			.any(|u| matches!(u.kind(), ty::Ref(_, _, ty::Mutability::Mut)))
			|| self.partial[1] > 0
			|| self.body.basic_blocks.iter().any(|bb| {
				bb.statements.iter().any(|s| {
					matches!(&s.kind, StatementKind::Assign(a)
						if matches!(a.1, Rvalue::Ref(_, BorrowKind::Mut { .. }, p) if p.local == env))
				})
			})
	}

	/// Whether `local` is a closure body's environment.
	fn closure_env(&self, local: Local) -> bool {
		local.as_usize() == 1 && self.cx.tcx.is_closure_like(self.did)
	}

	fn is_checked(&self, local: Local) -> bool {
		self.body.basic_blocks.iter().any(|bb| {
			bb.statements.iter().any(|s| {
				matches!(&s.kind, StatementKind::Assign(a) if a.0.local == local && a.0.projection.is_empty()
					&& matches!(a.1, Rvalue::BinaryOp(op, _) if op.overflowing_to_wrapping().is_some()))
			})
		})
	}

	fn var(&mut self, name: &str, ty: String, user: bool) -> usize {
		let raw = name.strip_prefix("r#").unwrap_or(name);
		let mut unique = structure::ident(raw);
		let mut n = 1;
		// Numbered before escaping, as `«by»1` is two tokens.
		while self.vars.iter().any(|v| v.name == unique) || structure::shadows(&unique, &self.reserved) {
			unique = structure::ident(&format!("{raw}{n}"));
			n += 1;
		}
		self.vars.push(Var { name: unique, ty, user });
		self.vars.len() - 1
	}

	fn signature(&mut self) -> R<Signature> {
		let body = self.body;
		let mut params = Vec::new();
		let mut mutated = Vec::new();
		for local in body.args_iter() {
			let v = self.local_var[local.as_usize()].expect("parameters have variables");
			params.push((self.vars[v].name.clone(), self.vars[v].ty.clone()));
			if matches!(self.mutable.get(&local), Some(Mutable::Param)) && (!self.closure_env(local) || self.stateful())
			{
				mutated.push(v);
			}
		}
		let ret_var = self.local_var[0].expect("the return place has a variable");
		let ret_unit = body.local_decls[mir::RETURN_PLACE].ty.is_unit();
		let mut tys = Vec::new();
		let mut vals = Vec::new();
		if !ret_unit || mutated.is_empty() {
			tys.push(self.vars[ret_var].ty.clone());
			vals.push(ret_var);
		}
		for &v in &mutated {
			tys.push(self.vars[v].ty.clone());
			vals.push(v);
		}
		let ret = if tys.len() == 1 {
			tys[0].clone()
		} else {
			format!("({})", tys.join(" × "))
		};
		let text = if vals.len() == 1 {
			self.vars[vals[0]].name.clone()
		} else {
			format!(
				"({})",
				vals.iter()
					.map(|&v| self.vars[v].name.clone())
					.collect::<Vec<_>>()
					.join(", ")
			)
		};
		Ok(Signature {
			params,
			ret,
			ret_value: Ex {
				text,
				atom: true,
				monadic: false,
				reads: vals.into_iter().collect(),
				prop: None,
				lit: None,
			},
		})
	}

	/// The blocks reachable from the entry without unwinding, as nodes: chains of blocks
	/// each the only successor of the last.
	fn nodes(&mut self) -> R<Vec<Node>> {
		let body = self.body;
		for bb in body.basic_blocks.iter().filter(|b| b.is_cleanup) {
			let term = bb.terminator();
			if let TerminatorKind::Drop { place, .. } = term.kind
				&& self.cx.contains_destructor(place.ty(body, self.cx.tcx).ty)
			{
				return refuse(term.source_info.span, "a destructor during unwinding is not supported");
			}
		}
		let mut preds = vec![0usize; body.basic_blocks.len()];
		let mut reachable = vec![false; body.basic_blocks.len()];
		let mut work = vec![mir::START_BLOCK];
		reachable[0] = true;
		while let Some(bb) = work.pop() {
			for succ in successors(body, bb) {
				preds[succ.as_usize()] += 1;
				if !reachable[succ.as_usize()] {
					reachable[succ.as_usize()] = true;
					work.push(succ);
				}
			}
		}
		// Chain heads: the entry, and every block not the one straight successor of another.
		let mut chains: Vec<Vec<BasicBlock>> = Vec::new();
		let mut in_chain = vec![false; body.basic_blocks.len()];
		let mut heads: VecDeque<BasicBlock> = VecDeque::from([mir::START_BLOCK]);
		while let Some(head) = heads.pop_front() {
			if in_chain[head.as_usize()] {
				continue;
			}
			let mut chain = vec![head];
			in_chain[head.as_usize()] = true;
			let mut cur = head;
			loop {
				match straight(body, cur) {
					Some(next)
						if preds[next.as_usize()] == 1 && next != mir::START_BLOCK && !in_chain[next.as_usize()] =>
					{
						chain.push(next);
						in_chain[next.as_usize()] = true;
						cur = next;
					}
					_ => break,
				}
			}
			for succ in successors(body, cur) {
				if !in_chain[succ.as_usize()] {
					heads.push_back(succ);
				}
			}
			let idx = chains.len();
			for bb in &chain {
				self.node_of[bb.as_usize()] = Some(idx);
			}
			chains.push(chain);
		}
		let mut nodes = Vec::new();
		for chain in &chains {
			nodes.push(self.node(chain)?);
		}
		Ok(nodes)
	}

	fn node(&mut self, chain: &[BasicBlock]) -> R<Node> {
		self.pending.clear();
		self.written.clear();
		let mut ops = Vec::new();
		let last = *chain.last().expect("chains are not empty");
		for &bb in chain {
			let data = &self.body.basic_blocks[bb];
			for stmt in &data.statements {
				self.statement(stmt, &mut ops)?;
			}
			if bb != last {
				self.straight_terminator(bb, &mut ops)?;
			}
		}
		let term = self.terminator(last, &mut ops)?;
		self.flush_all(&mut ops);
		Ok(Node { ops, term })
	}

	fn target(&self, bb: BasicBlock) -> usize {
		self.node_of[bb.as_usize()].expect("reachable blocks have nodes")
	}

	/// Emit every pending temporary, keeping its value: something it reads is about to change.
	fn flush(&mut self, ops: &mut Vec<Op>, when: impl Fn(&Ex) -> bool) {
		let mut ready: Vec<Local> = self.pending.iter().filter(|(_, e)| when(e)).map(|(l, _)| *l).collect();
		ready.sort();
		for local in ready {
			let ex = self.pending.remove(&local).expect("listed");
			let var = self.local_var[local.as_usize()].expect("temporaries have variables");
			push_set(ops, var, ex);
		}
	}

	fn flush_all(&mut self, ops: &mut Vec<Op>) {
		self.flush(ops, |_| true);
	}

	/// Before `ops` gets an operation that writes `var` or has an effect, emit the pending
	/// values that read `var` or have effects of their own.
	fn before(&mut self, ops: &mut Vec<Op>, var: Option<usize>, effect: bool) {
		self.flush(ops, |e| {
			var.is_some_and(|v| e.reads.contains(&v)) || (effect && e.monadic)
		});
	}

	fn inlinable(&self, local: Local) -> bool {
		let i = local.as_usize();
		i > self.body.arg_count
			&& self.local_var[i].is_some_and(|v| !self.vars[v].user)
			&& self.defs[i] == 1
			&& self.uses[i] == 1
			&& self.projected[i] == 0
			// A copy of it is read through its variable, which a held value never sets.
			&& !self.copies.values().any(|l| *l == local)
			// A write through a mutable borrow reads and sets the variable itself.
			&& !self.mutable.values().any(|m| matches!(m, Mutable::Borrow(b) if b.local == local))
	}

	fn statement(&mut self, stmt: &mir::Statement<'tcx>, ops: &mut Vec<Op>) -> R<()> {
		let span = stmt.source_info.span;
		match &stmt.kind {
			StatementKind::Assign(assign) => {
				let (place, rvalue) = &**assign;
				if place.projection.is_empty() {
					// Passed one by one by the call that takes it, or read by its call as a template.
					if self.spread.contains_key(&place.local) || self.template_locals.contains(&place.local) {
						return Ok(());
					}
					if matches!(self.mutable.get(&place.local), Some(Mutable::Lens))
						|| self.cx.entry_handle(place.ty(self.body, self.cx.tcx).ty)
					{
						return self.take_lens(place.local, rvalue, span);
					}
					if matches!(self.mutable.get(&place.local), Some(Mutable::Borrow(_)))
						|| self.copies.contains_key(&place.local)
					{
						return Ok(());
					}
					// A value holding a `&mut` moved whole keeps its lens.
					if let Rvalue::Use(Operand::Move(from) | Operand::Copy(from), _) = rvalue
						&& from.projection.is_empty()
						&& let Some(lens) = self.carrier(from.local)
					{
						self.hold(place.local, lens, span)?;
					}
					match rvalue {
						Rvalue::Discriminant(p) => {
							self.discr.insert(place.local, *p);
							return Ok(());
						}
						Rvalue::BinaryOp(op, ops2) if op.overflowing_to_wrapping().is_some() => {
							let a = self.operand(&ops2.0, span)?;
							let b = self.operand(&ops2.1, span)?;
							self.checked
								.insert(place.local, (op.overflowing_to_wrapping().expect("checked"), a, b));
							return Ok(());
						}
						_ => {}
					}
				}
				let value = self.rvalue(rvalue, place.ty(self.body, self.cx.tcx).ty, span)?;
				self.assign(*place, value, span, ops)
			}
			StatementKind::StorageLive(_)
			| StatementKind::StorageDead(_)
			| StatementKind::Nop
			| StatementKind::FakeRead(_)
			| StatementKind::AscribeUserType(..)
			| StatementKind::PlaceMention(_)
			| StatementKind::Coverage(_)
			| StatementKind::ConstEvalCounter
			| StatementKind::BackwardIncompatibleDropHint { .. } => Ok(()),
			_ => refuse(span, format!("statement `{stmt:?}` is not supported")),
		}
	}

	/// Write `value` to `place`, or hold it for the temporary's one read.
	fn assign(&mut self, place: Place<'tcx>, value: Ex, span: Span, ops: &mut Vec<Op>) -> R<()> {
		if place.projection.is_empty() && self.inlinable(place.local) {
			// One pending effect at a time keeps effects in order.
			if value.monadic {
				self.flush(ops, |e| e.monadic);
			}
			self.pending.insert(place.local, value);
			return Ok(());
		}
		let (var, update) = self.write(place, value, span)?;
		self.before(ops, Some(var), update.monadic);
		push_set(ops, var, update);
		self.written.insert(var);
		Ok(())
	}

	/// The variable a write to `place` changes, and its value after.
	fn write(&mut self, place: Place<'tcx>, value: Ex, span: Span) -> R<(usize, Ex)> {
		let (base, projs, _) = self.resolve(place, span, true)?;
		Ok((base, self.update_at(base, projs, value)))
	}

	/// Variable `base` with `value` written at the end of `projs` from it.
	fn update_at(&self, base: usize, projs: Vec<Proj>, value: Ex) -> Ex {
		let mut steps: Vec<(Ex, Proj)> = Vec::new();
		let mut cur = var_ex(&self.vars, base);
		for proj in projs {
			steps.push((cur.clone(), proj.clone()));
			cur = project(&cur, &proj);
		}
		let mut new = value;
		for (container, proj) in steps.into_iter().rev() {
			new = update(&container, &proj, new);
		}
		new
	}

	/// A place as a variable and the projections from it. A write may not go through a
	/// variant's field.
	fn resolve(&mut self, place: Place<'tcx>, span: Span, write: bool) -> R<(usize, Vec<Proj>, Ty<'tcx>)> {
		let tcx = self.cx.tcx;
		let mut projs = Vec::new();
		let (mut base, mut rest): (usize, &[mir::PlaceElem<'tcx>]) = match self.mutable.get(&place.local).copied() {
			Some(Mutable::Borrow(target)) => {
				let [ProjectionElem::Deref, rest @ ..] = place.projection.as_slice() else {
					return refuse(span, "a mutable reference used as a value is not supported");
				};
				let (b, p, _) = self.resolve(target, span, write)?;
				projs = p;
				(b, rest)
			}
			Some(Mutable::Lens) => {
				let [ProjectionElem::Deref, rest @ ..] = place.projection.as_slice() else {
					return refuse(span, "a mutable reference used as a value is not supported");
				};
				let Some(lens) = self.lenses.get(&place.local).cloned() else {
					return refuse(span, "this mutable reference is not supported");
				};
				let (b, mut p, _) = self.resolve(lens.base, span, write)?;
				p.extend(lens.steps);
				projs = p;
				(b, rest)
			}
			Some(Mutable::Param) => {
				let [ProjectionElem::Deref, rest @ ..] = place.projection.as_slice() else {
					return refuse(span, "a mutable reference used as a value is not supported");
				};
				(
					self.local_var[place.local.as_usize()].expect("parameters have variables"),
					rest,
				)
			}
			None => {
				let local = self.copies.get(&place.local).copied().unwrap_or(place.local);
				// An entry's handle is only the lens a match on `entry` fills, with no variable.
				let Some(var) = self.local_var[local.as_usize()] else {
					let msg = match self.cx.entry_handle(self.body.local_decls[local].ty) {
						true => "a map entry's handle not taken by a match on `entry` is not supported",
						false => "this value is not supported",
					};
					return refuse(span, msg);
				};
				(var, place.projection.as_slice())
			}
		};
		let mut ty = place_ty(self.body, tcx, place, place.projection.len() - rest.len());
		// Behind a shared reference, a `&mut` is read alone, as the value it points at: a value
		// holding one is a copy that nothing writes while it can be read.
		let mut shared = false;
		// A `&mut` a closure captures, which its environment holds the value of.
		let mut captured = false;
		while let [elem, tail @ ..] = rest {
			rest = tail;
			let capture = std::mem::take(&mut captured);
			match *elem {
				ProjectionElem::Deref => match ty.ty.kind() {
					ty::Ref(_, _, ty::Mutability::Not) => shared = true,
					ty::Ref(_, _, ty::Mutability::Mut) if (shared && !write) || capture => {}
					_ => return refuse(span, format!("dereferencing `{}` is not supported", ty.ty)),
				},
				ProjectionElem::Field(f, _) => {
					captured = matches!(ty.ty.kind(), ty::Closure(..));
					projs.push(self.field(ty.ty, ty.variant_index, f, span)?)
				}
				ProjectionElem::Downcast(_, v) => {
					if write {
						return refuse(span, "writing a variant's field in place is not supported");
					}
					let [ProjectionElem::Field(f, _), tail2 @ ..] = rest else {
						return refuse(span, "a variant read without a field is not supported");
					};
					let consumed = place.projection.len() - rest.len() - 1;
					let prefix = Place {
						local: place.local,
						projection: tcx.mk_place_elems(&place.projection[..consumed]),
					};
					let Some(&var) = self.pattern.get(&(prefix, v)).and_then(|vars| vars.get(f.as_usize())) else {
						return refuse(span, "a variant's field read away from its match is not supported");
					};
					base = var;
					projs.clear();
					if self.written.contains(&base) {
						return refuse(span, "a variant's field read after its place changed is not supported");
					}
					rest = tail2;
					ty = place_ty(self.body, tcx, place, place.projection.len() - rest.len());
					continue;
				}
				ProjectionElem::Index(i) => {
					let idx = self.read_local(i, span)?;
					projs.push(Proj::Index(idx));
				}
				ProjectionElem::ConstantIndex {
					offset,
					from_end: false,
					..
				} => projs.push(Proj::Index(lit(offset.to_string(), "UInt64"))),
				ProjectionElem::ConstantIndex {
					offset, from_end: true, ..
				} if !write => projs.push(Proj::FromEnd(offset)),
				ProjectionElem::Subslice { from, to, from_end } if !write => {
					projs.push(Proj::Subslice { from, to, from_end })
				}
				_ => return refuse(span, format!("place `{place:?}` is not supported")),
			}
			ty = ty.projection_ty(tcx, *elem);
		}
		Ok((base, projs, ty.ty))
	}

	/// A field projection from a value of type `ty`.
	fn field(&mut self, ty: Ty<'tcx>, variant: Option<VariantIdx>, f: FieldIdx, span: Span) -> R<Proj> {
		match ty.kind() {
			ty::Tuple(tys) => Ok(Proj::Tuple(f.as_usize(), tys.len())),
			// What a closure captures, in its body.
			ty::Closure(_, args) => Ok(Proj::Tuple(f.as_usize(), args.as_closure().upvar_tys().len())),
			ty::Adt(def, _) if def.is_struct() && variant.is_none() && self.cx.translated(def.did()) => {
				Ok(Proj::Field(field_ident(&def.non_enum_variant().fields[f])))
			}
			ty::Adt(def, _) if variant.is_none() => {
				match self.cx.ops_range(def.did()).unwrap_or(&self.cx.std_name(def.did())) {
					"Reverse" => Ok(Proj::Field("x0".into())),
					"Range" => Ok(Proj::Tuple(f.as_usize(), 2)),
					"RangeTo" | "RangeFrom" => Ok(Proj::Tuple(0, 1)),
					_ => refuse(span, format!("a field of `{ty}` is not supported")),
				}
			}
			_ => refuse(span, format!("a field of `{ty}` is not supported")),
		}
	}

	fn read_place(&mut self, place: Place<'tcx>, span: Span) -> R<Ex> {
		if place.projection.is_empty() {
			return self.read_local(place.local, span);
		}
		if self.asserted.contains(&place.local)
			&& let [ProjectionElem::Field(f, _)] = place.projection.as_slice()
			&& f.as_usize() == 0
		{
			return self.read_local(place.local, span);
		}
		let (base, projs, _) = self.resolve(place, span, false)?;
		let mut ex = var_ex(&self.vars, base);
		for proj in projs {
			ex = project(&ex, &proj);
		}
		Ok(ex)
	}

	fn read_local(&mut self, local: Local, span: Span) -> R<Ex> {
		let local = self.copies.get(&local).copied().unwrap_or(local);
		if self.mutable.contains_key(&local) {
			return refuse(span, "a mutable reference used as a value is not supported");
		}
		if self.local_var[local.as_usize()].is_none() {
			return refuse(span, "a map's entry used as a value is not supported");
		}
		if let Some(ex) = self.pending.remove(&local) {
			return Ok(ex);
		}
		// Only a `match` reads it, by its variant; no variable holds it.
		if self.discr.contains_key(&local) {
			return refuse(
				span,
				"an enum's discriminant read as a value, as an `as` cast reads it, is not supported",
			);
		}
		if self.checked.contains_key(&local) {
			return refuse(span, "an overflow flag read outside its assert is not supported");
		}
		let var = self.local_var[local.as_usize()].expect("value locals have variables");
		Ok(var_ex(&self.vars, var))
	}

	fn operand(&mut self, op: &Operand<'tcx>, span: Span) -> R<Ex> {
		match op {
			Operand::Copy(p) | Operand::Move(p) => {
				// `(result, overflowed).0` after its assert.
				if let [ProjectionElem::Field(f, _)] = p.projection.as_slice()
					&& f.as_usize() == 0
					&& self.checked.contains_key(&p.local)
				{
					return refuse(span, "a checked result read before its assert is not supported");
				}
				self.read_place(*p, span)
			}
			Operand::Constant(c) => self.constant(c, span),
			Operand::RuntimeChecks(_) => refuse(span, "runtime check intrinsics are not supported"),
		}
	}

	fn constant(&mut self, c: &mir::ConstOperand<'tcx>, span: Span) -> R<Ex> {
		let tcx = self.cx.tcx;
		let ty = c.ty();
		if let mir::Const::Ty(_, ct) = c.const_
			&& let ty::ConstKind::Param(p) = ct.kind()
		{
			return Ok(atom(self.cx.param(self.did.krate, p.name)));
		}
		if ty.is_unit() || matches!(ty.kind(), ty::FnDef(..)) {
			return Ok(atom("()".into()));
		}
		if ty.is_fn_ptr() {
			if let Some(Scalar::Ptr(ptr, _)) = c.const_.try_eval_scalar(tcx, self.env) {
				let (prov, offset) = ptr.prov_and_relative_offset();
				if offset.bytes() == 0
					&& let GlobalAlloc::Function { instance } = tcx.global_alloc(prov.alloc_id())
					&& matches!(instance.def, ty::InstanceKind::Item(_))
				{
					return self.function_pointer(instance.def_id(), instance.args, ty, span);
				}
			}
			return refuse(span, format!("function pointer constant `{c}` is not supported"));
		}
		if ty.peel_refs().is_str()
			&& let mir::Const::Val(val @ mir::ConstValue::Slice { .. }, _) = c.const_
			&& let Some(bytes) = val.try_get_slice_bytes_for_diagnostics(tcx)
		{
			return match std::str::from_utf8(bytes) {
				Ok(s) => Ok(atom(model::lean_string(s))),
				Err(_) => refuse(span, "a string constant that is not UTF-8"),
			};
		}
		let lean_ty = self.cx.ty(ty, span)?;
		// A one-field struct evaluates to a scalar too.
		let scalar = (ty.is_integral() || ty.is_bool() || ty.is_char())
			.then(|| c.const_.try_eval_scalar_int(tcx, self.env))
			.flatten();
		if ty.is_char()
			&& let Some(c) = scalar.and_then(|i| char::from_u32(i.to_u32()))
		{
			return Ok(atom(char_lit(c)));
		}
		let Some(int) = scalar else {
			let valtree = match c.const_ {
				mir::Const::Ty(_, ct) => match ct.kind() {
					ty::ConstKind::Value(v) => Some(v.valtree),
					_ => None,
				},
				mir::Const::Unevaluated(uv, _) => match ty::Instance::try_resolve(tcx, self.env, uv.def, uv.args) {
					Ok(Some(instance)) => {
						let cid = GlobalId {
							instance,
							promoted: uv.promoted,
						};
						match tcx.const_eval_global_id_for_typeck(self.env, cid, span) {
							Ok(Ok(vt)) => Some(vt),
							_ => None,
						}
					}
					_ => None,
				},
				mir::Const::Val(..) => None,
			};
			return match valtree {
				Some(vt) => self.valtree(ty, vt, span),
				None => refuse(span, format!("constant `{c}` is not supported")),
			};
		};
		let size = int.size();
		let bits = int.to_bits(size);
		let text = match ty.kind() {
			ty::Bool => return Ok(atom(if bits != 0 { "true" } else { "false" }.into())),
			ty::Int(_) => size.sign_extend(bits).to_string(),
			_ => bits.to_string(),
		};
		Ok(lit(text, &lean_ty))
	}

	/// A constant's value tree as a Lean value of type `ty`.
	fn valtree(&mut self, ty: Ty<'tcx>, vt: ty::ValTree<'tcx>, span: Span) -> R<Ex> {
		let children = |v: ty::ValTree<'tcx>| -> Vec<(Ty<'tcx>, ty::ValTree<'tcx>)> {
			match &*v {
				ty::ValTreeKind::Branch(consts) => consts
					.iter()
					.filter_map(|c| match c.kind() {
						ty::ConstKind::Value(value) => Some((value.ty, value.valtree)),
						_ => None,
					})
					.collect(),
				ty::ValTreeKind::Leaf(_) => Vec::new(),
			}
		};
		// The unsigned integer a leaf holds, or a struct of one field around one.
		fn leaf(mut v: ty::ValTree<'_>) -> Option<u128> {
			loop {
				match &*v {
					ty::ValTreeKind::Leaf(int) => return Some(int.to_bits_unchecked()),
					ty::ValTreeKind::Branch(consts) => match consts.as_slice() {
						[one] => match one.kind() {
							ty::ConstKind::Value(value) => v = value.valtree,
							_ => return None,
						},
						_ => return None,
					},
				}
			}
		}
		match ty.kind() {
			ty::Ref(_, inner, _) => self.valtree(*inner, vt, span),
			ty::Bool => Ok(atom(
				if vt.try_to_leaf().is_some_and(|l| l.to_bits_unchecked() != 0) {
					"true"
				} else {
					"false"
				}
				.into(),
			)),
			ty::Int(_) | ty::Uint(_) => {
				let Some(int) = vt.try_to_leaf() else {
					return refuse(span, "an integer constant without a value");
				};
				let bits = int.to_bits(int.size());
				let text = if ty.is_signed() {
					int.size().sign_extend(bits).to_string()
				} else {
					bits.to_string()
				};
				Ok(lit(text, &self.cx.ty(ty, span)?))
			}
			ty::Tuple(tys) if tys.is_empty() => Ok(atom("()".into())),
			ty::Tuple(_) => {
				let parts = children(vt)
					.into_iter()
					.map(|(t, v)| self.valtree(t, v, span))
					.collect::<R<Vec<_>>>()?;
				Ok(atom(format!(
					"({})",
					parts.iter().map(|p| p.text.clone()).collect::<Vec<_>>().join(", ")
				)))
			}
			ty::Array(..) => {
				let parts = children(vt)
					.into_iter()
					.map(|(t, v)| self.valtree(t, v, span))
					.collect::<R<Vec<_>>>()?;
				Ok(atom(format!(
					"#v[{}]",
					parts.iter().map(|p| p.text.clone()).collect::<Vec<_>>().join(", ")
				)))
			}
			// Seconds, then nanoseconds in a `Nanoseconds`, which holds them in a pattern type.
			ty::Adt(def, _) if self.cx.std_name(def.did()) == "Duration" => match children(vt).as_slice() {
				[(_, secs), (_, nanos)] => match (leaf(*secs), leaf(*nanos)) {
					(Some(s), Some(n)) => Ok(atom(format!("(⟨{s}, {n}⟩ : Rust.Duration)"))),
					_ => refuse(span, format!("a constant of type `{ty}` is not supported")),
				},
				_ => refuse(span, format!("a constant of type `{ty}` is not supported")),
			},
			ty::Adt(def, _) => {
				let fields = children(vt);
				let (variant, fields) = if def.is_enum() {
					let Some(((_, discr), rest)) = fields.split_first() else {
						return refuse(span, "an enum constant without a variant");
					};
					let Some(discr) = discr.try_to_leaf() else {
						return refuse(span, "an enum constant whose variant is not a scalar");
					};
					(VariantIdx::from_u32(discr.to_u32()), rest.to_vec())
				} else {
					(VariantIdx::from_u32(0), fields)
				};
				let values = fields
					.into_iter()
					.map(|(t, v)| self.valtree(t, v, span))
					.collect::<R<Vec<_>>>()?;
				let kind = AggregateKind::Adt(def.did(), variant, ty::GenericArgs::empty(), None, None);
				self.aggregate_values(&kind, values, ty, span)
			}
			_ => refuse(span, format!("a constant of type `{ty}` is not supported")),
		}
	}

	fn rvalue(&mut self, rvalue: &Rvalue<'tcx>, ty: Ty<'tcx>, span: Span) -> R<Ex> {
		let tcx = self.cx.tcx;
		match rvalue {
			Rvalue::Use(op, _) => self.operand(op, span),
			Rvalue::CopyForDeref(p) => self.read_place(*p, span),
			Rvalue::Ref(_, BorrowKind::Shared | BorrowKind::Fake(_), p) => self.read_place(*p, span),
			Rvalue::Ref(..) => refuse(span, "this mutable borrow is not supported"),
			Rvalue::Repeat(op, count) => {
				let v = self.operand(op, span)?;
				Ok(compound(
					format!("Vector.replicate {} {}", self.cx.len(*count, span)?, v.paren()),
					&[&v],
				))
			}
			Rvalue::Cast(CastKind::IntToInt, op, to) => {
				let mut v = self.operand(op, span)?;
				let mut from = op.ty(self.body, tcx);
				let to_lean = self.cx.ty(*to, span)?;
				// A `char` casts as its code point, which a Lean `Char` holds as a `UInt32`.
				if from.is_char() {
					v = compound(format!("{}.val", v.paren()), &[&v]);
					from = tcx.types.u32;
				}
				// Only a `u8` casts to a `char`, and every one is a code point.
				if to.is_char() {
					return Ok(compound(format!("Char.ofNat {}.toNat", v.paren()), &[&v]));
				}
				if from.is_bool() {
					return Ok(compound(format!("if {} then (1 : {to_lean}) else 0", v.text), &[&v]));
				}
				// `usize` and `u64` are both `UInt64`, which has no conversion to itself.
				if from == *to || self.cx.ty(from, span)? == to_lean {
					return Ok(v);
				}
				// Between Lean's own unsigned integers, its conversion; the runtime's 128-bit ones
				// convert through `Rust.cast`.
				if from.is_integral()
					&& !from.is_signed()
					&& !to.is_signed()
					&& builtin(&to_lean)
					&& builtin(&self.cx.ty(from, span)?)
				{
					return Ok(compound(format!("{}.to{to_lean}", v.paren()), &[&v]));
				}
				Ok(compound(format!("Rust.cast {to_lean} {}", v.paren()), &[&v]))
			}
			Rvalue::Cast(CastKind::PointerCoercion(PointerCoercion::ReifyFnPointer(_), _), op, to) => {
				let ty::FnDef(did, args) = *op.ty(self.body, tcx).kind() else {
					return refuse(span, "only function items can be turned into function pointers");
				};
				self.function_pointer(did, args.skip_binder(), *to, span)
			}
			Rvalue::Cast(CastKind::PointerCoercion(PointerCoercion::Unsize, _), op, to) => {
				let v = self.operand(op, span)?;
				let from = op.ty(self.body, tcx);
				let shared = |t: Ty<'tcx>| match t.kind() {
					ty::Ref(_, inner, ty::Mutability::Not) => Some(*inner),
					ty::Adt(def, args) if self.cx.std_name(def.did()) == "Arc" && self.cx.global_at(args, 1) => {
						Some(args.type_at(0))
					}
					_ => None,
				};
				if let Some(dest) = shared(*to)
					&& matches!(dest.kind(), ty::Dynamic(..))
					&& let Some(src) = shared(from)
					&& !matches!(src.kind(), ty::Dynamic(..))
				{
					if !from.is_ref() && self.cx.contains_destructor(src) {
						return refuse(span, "an owning trait object with a destructor is not supported");
					}
					return self.trait_object(src, dest, v, span);
				}
				// Behind a reference, or an `Arc`, which is the value it holds.
				let pointee = from.builtin_deref(true).or_else(|| match from.kind() {
					ty::Adt(def, args) if self.cx.std_name(def.did()) == "Arc" => Some(args.type_at(0)),
					_ => None,
				});
				match pointee.map(|t| t.kind()) {
					Some(ty::Array(..)) => Ok(compound(format!("{}.toArray", v.paren()), &[&v])),
					_ => refuse(span, "this unsizing coercion is not supported"),
				}
			}
			Rvalue::Cast(kind, ..) => refuse(span, format!("cast `{kind:?}` is not supported")),
			Rvalue::BinaryOp(op, ops) => {
				let a = self.operand(&ops.0, span)?;
				let b = self.operand(&ops.1, span)?;
				let ta = ops.0.ty(self.body, tcx);
				let tb = ops.1.ty(self.body, tcx);
				self.binop(*op, a, b, ta, tb, span)
			}
			Rvalue::UnaryOp(UnOp::Not, op) => {
				let v = self.operand(op, span)?;
				if op.ty(self.body, tcx).is_bool() {
					let mut ex = compound(format!("!{}", v.paren()), &[&v]);
					ex.prop = Some(match &v.prop {
						Some(p) => format!("¬({p})"),
						None => format!("¬{}", v.paren()),
					});
					Ok(ex)
				} else {
					Ok(compound(format!("~~~{}", v.paren()), &[&v]))
				}
			}
			Rvalue::UnaryOp(UnOp::Neg, op) => {
				let v = self.operand(op, span)?;
				Ok(compound(format!("-{}", v.paren()), &[&v]))
			}
			Rvalue::UnaryOp(UnOp::PtrMetadata, op) => {
				let v = self.operand(op, span)?;
				Ok(compound(format!("UInt64.ofNat {}.size", v.paren()), &[&v]))
			}
			Rvalue::Aggregate(kind, ops) => self.aggregate(kind, &ops.raw, ty, span),
			Rvalue::RawPtr(..) => refuse(span, "raw pointers are not supported"),
			_ => refuse(span, format!("`{rvalue:?}` is not supported")),
		}
	}

	fn binop(&mut self, op: BinOp, a: Ex, b: Ex, ta: Ty<'tcx>, tb: Ty<'tcx>, span: Span) -> R<Ex> {
		// A shift's amount may differ in type from what it shifts, where a literal keeps its own.
		let amount = b.clone();
		let (a, b) = strip_lits(a, b);
		let infix = |sym: &str| compound(format!("{} {sym} {}", a.paren(), b.paren()), &[&a, &b]);
		let cmp = |sym: &str| {
			let prop = format!("{} {sym} {}", a.paren(), b.paren());
			let mut ex = compound(format!("decide ({prop})"), &[&a, &b]);
			ex.prop = Some(prop);
			ex
		};
		Ok(match op {
			BinOp::Add | BinOp::AddUnchecked => infix("+"),
			BinOp::Sub | BinOp::SubUnchecked => infix("-"),
			BinOp::Mul | BinOp::MulUnchecked => infix("*"),
			BinOp::Div => infix("/"),
			BinOp::Rem => infix("%"),
			BinOp::BitAnd if ta.is_bool() => infix("&&"),
			BinOp::BitOr if ta.is_bool() => infix("||"),
			BinOp::BitXor if ta.is_bool() => infix("^^"),
			BinOp::BitAnd => infix("&&&"),
			BinOp::BitOr => infix("|||"),
			BinOp::BitXor => infix("^^^"),
			BinOp::Shl | BinOp::ShlUnchecked | BinOp::Shr | BinOp::ShrUnchecked => {
				let sym = if matches!(op, BinOp::Shl | BinOp::ShlUnchecked) {
					"<<<"
				} else {
					">>>"
				};
				let lean_a = self.cx.ty(ta, span)?;
				let lean_b = self.cx.ty(tb, span)?;
				let a = match &a.lit {
					Some(l) => atom(format!("({l} : {lean_a})")),
					None => a.clone(),
				};
				let b = if ta == tb { b.clone() } else { amount };
				let amount = if ta == tb {
					b.paren()
				} else if !tb.is_signed() && builtin(&lean_a) && builtin(&lean_b) {
					format!("{}.to{lean_a}", b.paren())
				} else {
					format!("(Rust.cast {lean_a} {})", b.paren())
				};
				compound(format!("{} {sym} {amount}", a.paren()), &[&a, &b])
			}
			BinOp::Eq => cmp("="),
			BinOp::Ne => cmp("≠"),
			BinOp::Lt => cmp("<"),
			BinOp::Le => cmp("≤"),
			BinOp::Gt => cmp(">"),
			BinOp::Ge => cmp("≥"),
			_ => return refuse(span, format!("operator `{op:?}` is not supported")),
		})
	}

	fn aggregate(&mut self, kind: &AggregateKind<'tcx>, ops: &[Operand<'tcx>], ty: Ty<'tcx>, span: Span) -> R<Ex> {
		let tcx = self.cx.tcx;
		let vals = ops
			.iter()
			.map(|op| match (kind, op.ty(self.body, tcx).kind()) {
				// A closure's `&mut` capture holds the value it borrows, which a model that calls
				// the closure writes back.
				(AggregateKind::Closure(..), ty::Ref(_, _, ty::Mutability::Mut)) => {
					let place = self.mutable_arg(op, span)?;
					self.read_place(place, span)
				}
				_ => self.operand(op, span),
			})
			.collect::<R<Vec<_>>>()?;
		self.aggregate_values(kind, vals, ty, span)
	}

	fn aggregate_values(&mut self, kind: &AggregateKind<'tcx>, vals: Vec<Ex>, ty: Ty<'tcx>, span: Span) -> R<Ex> {
		let refs: Vec<&Ex> = vals.iter().collect();
		match kind {
			AggregateKind::Tuple if vals.is_empty() => Ok(atom("()".into())),
			AggregateKind::Tuple => Ok(atom_of(
				format!(
					"({})",
					vals.iter().map(|v| v.text.clone()).collect::<Vec<_>>().join(", ")
				),
				&refs,
			)),
			AggregateKind::Array(_) => Ok(atom_of(
				format!(
					"#v[{}]",
					vals.iter().map(|v| v.text.clone()).collect::<Vec<_>>().join(", ")
				),
				&refs,
			)),
			AggregateKind::Adt(did, variant, _, _, None) => {
				let tcx = self.cx.tcx;
				let def = tcx.adt_def(*did);
				let lean_ty = self.cx.ty(ty, span)?;
				let var = def.variant(*variant);
				if def.is_struct() && !self.cx.translated(*did) {
					if self.cx.fmt_item(*did) == Some("Error") {
						return Ok(atom("()".into()));
					}
					let name = self.cx.std_name(*did);
					return match (self.cx.ops_range(*did).unwrap_or(&name), vals.as_slice()) {
						("Reverse", [v]) => Ok(atom_of(format!("({{ x0 := {} }} : {lean_ty})", v.text), &refs)),
						("RangeTo" | "RangeFrom", [v]) => Ok(v.clone()),
						("Range", [a, b]) => Ok(atom_of(format!("({}, {})", a.text, b.text), &refs)),
						("RangeFull", []) => Ok(atom("()".into())),
						_ => refuse(span, format!("`{ty}` has no Lean model")),
					};
				}
				if def.is_struct() {
					let fields: Vec<String> = var
						.fields
						.iter()
						.zip(&vals)
						.map(|(f, v)| format!("{} := {}", field_ident(f), v.text))
						.collect();
					if fields.is_empty() {
						return Ok(atom(format!("({{}} : {lean_ty})")));
					}
					return Ok(atom_of(format!("({{ {} }} : {lean_ty})", fields.join(", ")), &refs));
				}
				let ctor = match (
					self.cx.translated(*did),
					self.cx.std_name(*did).as_str(),
					var.name.as_str(),
				) {
					(false, "Option", "Some") => "some".to_string(),
					(false, "Option", "None") => return Ok(atom(format!("(none : {lean_ty})"))),
					(false, "Result", "Ok") => "Except.ok".to_string(),
					(false, "Result", "Err") => "Except.error".to_string(),
					(false, "Bound", name) if self.cx.ops_bound(*did) => format!("Rust.Bound.{}", name.to_lowercase()),
					(true, _, name) => format!("{}.{}", self.cx.adt_name(*did), structure::ident(name)),
					_ => return refuse(span, format!("`{ty}` has no Lean model")),
				};
				if vals.is_empty() {
					return Ok(atom(format!("({ctor} : {lean_ty})")));
				}
				let args: Vec<String> = vals.iter().map(|v| v.paren()).collect();
				Ok(atom_of(format!("({ctor} {} : {lean_ty})", args.join(" ")), &refs))
			}
			AggregateKind::Closure(..) => {
				self.cx.ty(ty, span)?;
				Ok(match vals.as_slice() {
					[] => atom("()".into()),
					[one] => one.clone(),
					_ => atom_of(
						format!(
							"({})",
							vals.iter().map(|v| v.text.clone()).collect::<Vec<_>>().join(", ")
						),
						&refs,
					),
				})
			}
			_ => refuse(span, format!("aggregate `{kind:?}` is not supported")),
		}
	}

	/// A terminator in the middle of a chain: its effect, before the next block.
	fn straight_terminator(&mut self, bb: BasicBlock, ops: &mut Vec<Op>) -> R<()> {
		let term = self.body.basic_blocks[bb].terminator();
		let span = term.source_info.span;
		match &term.kind {
			TerminatorKind::Goto { .. } | TerminatorKind::FalseEdge { .. } | TerminatorKind::FalseUnwind { .. } => {
				Ok(())
			}
			TerminatorKind::Drop { place, .. } => self.drop(*place, span, ops),
			TerminatorKind::Assert {
				cond, expected, msg, ..
			} => self.assert(cond, *expected, msg, span, ops),
			TerminatorKind::Call { .. } => self.call(bb, ops).map(|_| ()),
			_ => unreachable!("only straight terminators continue a chain"),
		}
	}

	fn drop(&mut self, place: Place<'tcx>, span: Span, ops: &mut Vec<Op>) -> R<()> {
		let ty = place.ty(self.body, self.cx.tcx).ty;
		let Some(drop) = self.cx.destructor(ty) else {
			if self.cx.contains_destructor(ty) {
				return refuse(span, format!("drop glue for `{ty}` is not supported"));
			}
			return Ok(());
		};
		let tcx = self.cx.tcx;
		let method = tcx
			.associated_item(drop)
			.trait_item_def_id()
			.expect("the destructor implements Drop::drop");
		let args = tcx.mk_args(&[ty.into()]);
		let Some((did, args)) = resolve_local(tcx, self.env, method, args) else {
			return refuse(span, format!("drop glue for `{ty}` is not supported"));
		};
		self.implementation(did, span)?;
		if self.cx.shapes[&did].monadic {
			let f = self.callee_text(did, args, span)?;
			let v = self.read_place(place, span)?;
			let action = bound(compound(format!("{f} {}", v.paren()), &[&v]));
			let var = self.var("dropped", String::new(), false);
			self.before(ops, None, true);
			push_set(ops, var, action);
		}
		Ok(())
	}

	fn assert(
		&mut self,
		cond: &Operand<'tcx>,
		expected: bool,
		msg: &AssertKind<Operand<'tcx>>,
		span: Span,
		ops: &mut Vec<Op>,
	) -> R<()> {
		if let AssertKind::Overflow(..) = msg
			&& let Operand::Move(p) | Operand::Copy(p) = cond
			&& let Some((op, a, b)) = self.checked.remove(&p.local)
		{
			let sym = match op {
				BinOp::Add => "+?",
				BinOp::Sub => "-?",
				BinOp::Mul => "*?",
				_ => return refuse(span, format!("checked `{op:?}` is not supported")),
			};
			let (a, b) = strip_lits(a, b);
			let ex = compound(format!("{} {sym} {}", a.paren(), b.paren()), &[&a, &b]);
			let ex = Ex { monadic: true, ..ex };
			let var = self.local_var[p.local.as_usize()].expect("checked locals have variables");
			self.asserted.insert(p.local);
			self.before(ops, None, true);
			if self.uses[p.local.as_usize()] == 1 && !self.vars[var].user {
				self.pending.insert(p.local, bound(ex));
			} else {
				ops.push(Op::Set {
					var,
					value: ex,
					bind: true,
				});
			}
			return Ok(());
		}
		let mut c = self.operand(cond, span)?;
		if !expected {
			let prop = c.prop.clone().map(|p| format!("¬({p})"));
			c = compound(format!("!{}", c.paren()), &[&c]);
			c.prop = prop;
		}
		// Rust's own panic message, as a Lean `String` term.
		let msg = match msg {
			AssertKind::BoundsCheck { len, index } => {
				let len = self.operand(len, span)?;
				let index = self.operand(index, span)?;
				c.reads.extend(len.reads.iter().copied());
				c.reads.extend(index.reads.iter().copied());
				format!(
					"s!\"index out of bounds: the len is {{{}}} but the index is {{{}}}\"",
					len.text, index.text
				)
			}
			AssertKind::Overflow(op, ..) => {
				let verb = match op {
					BinOp::Add | BinOp::AddUnchecked => "add",
					BinOp::Sub | BinOp::SubUnchecked => "subtract",
					BinOp::Mul | BinOp::MulUnchecked => "multiply",
					BinOp::Div => "divide",
					BinOp::Rem => "calculate the remainder",
					BinOp::Shl | BinOp::ShlUnchecked => "shift left",
					BinOp::Shr | BinOp::ShrUnchecked => "shift right",
					_ => return refuse(span, format!("an overflow check of `{op:?}` is not supported")),
				};
				format!("\"attempt to {verb} with overflow\"")
			}
			AssertKind::OverflowNeg(_) => "\"attempt to negate with overflow\"".into(),
			AssertKind::DivisionByZero(_) => "\"attempt to divide by zero\"".into(),
			AssertKind::RemainderByZero(_) => "\"attempt to calculate the remainder with a divisor of zero\"".into(),
			_ => return refuse(span, "this assertion is not supported"),
		};
		self.before(ops, None, true);
		ops.push(Op::Check { cond: c, msg });
		Ok(())
	}

	/// Lower a call; `true` if it never returns.
	fn call(&mut self, bb: BasicBlock, ops: &mut Vec<Op>) -> R<bool> {
		let tcx = self.cx.tcx;
		let TerminatorKind::Call {
			func,
			args,
			destination,
			target,
			fn_span,
			..
		} = &self.body.basic_blocks[bb].terminator().kind
		else {
			unreachable!("a call")
		};
		let span = *fn_span;
		let ty = func.ty(self.body, tcx);
		if ty.is_fn_ptr() {
			self.cx.pointer_sig(ty, span)?;
			let f = self.operand(func, span)?;
			let mut text = f.paren();
			let mut values = vec![f];
			for arg in args {
				let v = self.operand(&arg.node, span)?;
				text += &format!(" {}", v.paren());
				values.push(v);
			}
			if args.is_empty() {
				text += " ()";
			}
			let reads: Vec<_> = values.iter().collect();
			self.assign(*destination, bound(compound(text, &reads)), span, ops)?;
			return Ok(target.is_none());
		}
		let ty::FnDef(callee, gargs) = *ty.kind() else {
			return refuse(span, "calling a function pointer or closure is not supported");
		};
		let gargs = gargs.skip_binder();
		if let Some(tr) = tcx.trait_of_assoc(callee)
			&& matches!(gargs.type_at(0).kind(), ty::Dynamic(..))
		{
			if self.cx.dyn_trait(gargs.type_at(0), span)? != tr {
				return refuse(span, "calling a trait object's supertrait method is not supported");
			}
			let mut values = Vec::new();
			for arg in args {
				values.push(self.operand(&arg.node, span)?);
			}
			let field = self.cx.trait_field(callee);
			let mut text = format!("{}.{field}", values[0].paren());
			if values.len() == 1 {
				text += " ()";
			}
			for v in &values[1..] {
				text += &format!(" {}", v.paren());
			}
			let reads: Vec<_> = values.iter().collect();
			self.assign(*destination, bound(compound(text, &reads)), span, ops)?;
			return Ok(target.is_none());
		}
		// `f(x)` calls `f` through `Fn`, with its arguments in a tuple.
		if tcx.trait_of_assoc(callee).is_some_and(|t| tcx.is_fn_trait(t)) {
			if matches!(self.mutable.get(&destination.local), Some(Mutable::Lens)) {
				return refuse(span, "a call returning a mutable reference is not supported");
			}
			return self
				.call_fn(gargs.type_at(0), args, *destination, span, ops)
				.map(|_| target.is_none());
		}
		let path = tcx.def_path_str(callee);
		if ["core::panicking::", "std::panicking::", "std::rt::"]
			.iter()
			.any(|p| path.starts_with(p))
		{
			self.panic(callee, args, span, ops)?;
			return Ok(true);
		}
		// Structural equality, which Lean's derived `DecidableEq` decides.
		let eq_trait = tcx.lang_items().eq_trait();
		if tcx.trait_of_assoc(callee) == eq_trait && eq_trait.is_some() {
			let self_ty = gargs.type_at(0);
			let rhs_ty = gargs.type_at(1);
			// Lean's `=` needs both sides of one type.
			if tcx.erase_and_anonymize_regions(self_ty) != tcx.erase_and_anonymize_regions(rhs_ty) {
				return refuse(span, format!("comparing `{self_ty}` with `{rhs_ty}` is not supported"));
			}
			let name = tcx.item_name(callee);
			// A hand-written `eq`, called itself, and `ne` as its default, `!eq`.
			if let Some(f) = self.cx.hand_eq(self_ty) {
				let a = self.operand(&args[0].node, span)?;
				let b = self.operand(&args[1].node, span)?;
				let v = self.hand_compare(f, &a, &b, span)?;
				let v = match name.as_str() {
					"eq" => v,
					"ne" => compound(format!("!{}", v.paren()), &[&v]),
					_ => return refuse(span, format!("`PartialEq::{name}` is not supported")),
				};
				self.assign(*destination, v, span, ops)?;
				return Ok(false);
			}
			if !self.cx.structural_eq(self_ty) {
				return refuse(span, format!("`PartialEq` of `{self_ty}` is not structural equality"));
			}
			let a = self.operand(&args[0].node, span)?;
			let b = self.operand(&args[1].node, span)?;
			let (a, b) = strip_lits(a, b);
			let (sym, beq) = match name.as_str() {
				"eq" => ("=", "=="),
				"ne" => ("≠", "!="),
				_ => return refuse(span, format!("`PartialEq::{name}` is not supported")),
			};
			let ex = if self.cx.beq_only(self_ty) {
				compound(format!("{} {beq} {}", a.paren(), b.paren()), &[&a, &b])
			} else {
				let prop = format!("{} {sym} {}", a.paren(), b.paren());
				let mut ex = compound(format!("decide ({prop})"), &[&a, &b]);
				ex.prop = Some(prop);
				ex
			};
			self.assign(*destination, ex, span, ops)?;
			return Ok(false);
		}
		let lens = matches!(self.mutable.get(&destination.local), Some(Mutable::Lens));
		if let Some((local, gargs)) = resolve_local(tcx, self.env, callee, gargs) {
			if lens {
				return refuse(span, "a call returning a mutable reference is not supported");
			}
			return self
				.local_call(local, gargs, args, *destination, span, ops)
				.map(|_| target.is_none());
		}
		// A derived `Default`, which is left out like every derived impl, as its fields' defaults.
		let default = tcx.get_diagnostic_item(rustc_span::sym::Default);
		if default.is_some() && tcx.trait_of_assoc(callee) == default {
			let v = self.default_value(gargs.type_at(0), span)?;
			self.assign(*destination, v, span, ops)?;
			return Ok(target.is_none());
		}
		if let Some(tr) = tcx.trait_of_assoc(callee)
			&& self.cx.translated(tr)
		{
			// A translated trait's method on a type parameter: its class's field.
			self.cx.class(tr, span)?;
			return self
				.local_call(callee, gargs, args, *destination, span, ops)
				.map(|_| target.is_none());
		}
		let instance = ty::Instance::try_resolve(tcx, self.env, callee, gargs).ok().flatten();
		let did = instance.map_or(callee, |i| i.def_id());
		let key = self.cx.std_key(did);
		if gargs.types().any(|t| self.cx.contains_destructor(t)) {
			return refuse(
				span,
				"a standard library call on a type with a `Drop` impl is not supported",
			);
		}
		let call = model::Call {
			callee,
			gargs,
			args,
			destination: *destination,
			span,
			block: bb,
		};
		if self.lens_model(&key, &call, ops)? {
			return Ok(target.is_none());
		}
		if self.fmt_model(&key, &call, ops)? {
			return Ok(target.is_none());
		}
		if lens {
			return refuse(span, "a call returning a mutable reference is not supported");
		}
		if self.model(&key, &call, ops)? {
			self.carry(args, *destination, span)?;
			return Ok(target.is_none());
		}
		let arg = |fx: &mut Self, i: usize| fx.operand(&args[i].node, span);
		match key.as_str() {
			"Clone::clone" => {
				let t = gargs.type_at(0);
				let v = arg(self, 0)?;
				// An empty one clones to a fresh one, which needs no bind when its items copy.
				let v = match t.kind() {
					ty::Adt(def, args)
						if self.cx.btree(def.did())
							&& self
								.cx
								.std_container(def.did(), args)
								.is_some_and(|mut tys| tys.all(|t| self.cx.clone_copies(t))) =>
					{
						let ns = self.cx.std_name(def.did());
						compound(format!("Rust.{ns}.clone {}", v.paren()), &[&v])
					}
					_ => match self.clone_fn(t, span)? {
						Some(f) => bound(compound(format!("{f} {}", v.paren()), &[&v])),
						None => v,
					},
				};
				self.assign(*destination, v, span, ops)?;
			}
			"Vec::new" => {
				let lean_ty = self.cx.ty(destination.ty(self.body, tcx).ty, span)?;
				self.assign(*destination, atom(format!("(#[] : {lean_ty})")), span, ops)?;
			}
			"Vec::len" | "slice::len" => {
				let v = arg(self, 0)?;
				self.assign(
					*destination,
					compound(format!("UInt64.ofNat {}.size", v.paren()), &[&v]),
					span,
					ops,
				)?;
			}
			"Deref::deref for Vec" | "Deref::deref for String" | "String::as_str" => {
				let v = arg(self, 0)?;
				self.assign(*destination, v, span, ops)?;
			}
			"Option::is_some" | "Option::is_none" => {
				let v = arg(self, 0)?;
				let m = if key.ends_with("some") { "isSome" } else { "isNone" };
				self.assign(*destination, compound(format!("{}.{m}", v.paren()), &[&v]), span, ops)?;
			}
			"Try::branch for Option" => {
				let v = arg(self, 0)?;
				self.assign(
					*destination,
					compound(format!("Rust.branch {}", v.paren()), &[&v]),
					span,
					ops,
				)?;
			}
			"FromResidual::from_residual for Option" => {
				let lean_ty = self.cx.ty(destination.ty(self.body, tcx).ty, span)?;
				self.assign(*destination, atom(format!("(none : {lean_ty})")), span, ops)?;
			}
			"Try::branch for Result" => {
				let v = arg(self, 0)?;
				self.assign(
					*destination,
					compound(format!("Rust.branchExcept {}", v.paren()), &[&v]),
					span,
					ops,
				)?;
			}
			// `Err(From::from(e))`, where `From` of the same type is all that is modeled.
			"FromResidual::from_residual for Result" => {
				let to = destination.ty(self.body, tcx).ty;
				let from = args[0].node.ty(self.body, tcx);
				let (ty::Adt(_, to_args), ty::Adt(_, from_args)) = (to.kind(), from.kind()) else {
					return refuse(span, format!("`?` into `{to}` is not supported"));
				};
				let (e, f) = (from_args.type_at(1), to_args.type_at(1));
				if tcx.erase_and_anonymize_regions(e) != tcx.erase_and_anonymize_regions(f) {
					return refuse(span, format!("converting `{e}` to `{f}` with `?` is not supported"));
				}
				let v = arg(self, 0)?;
				let lean_ty = self.cx.ty(to, span)?;
				self.assign(
					*destination,
					atom_of(format!("(Rust.fromResidualExcept {} : {lean_ty})", v.paren()), &[&v]),
					span,
					ops,
				)?;
			}
			"u8::checked_add" | "u16::checked_add" | "u32::checked_add" | "u64::checked_add" | "u128::checked_add"
			| "usize::checked_add" | "u8::checked_sub" | "u16::checked_sub" | "u32::checked_sub"
			| "u64::checked_sub" | "u128::checked_sub" | "usize::checked_sub" => {
				let (a, b) = (arg(self, 0)?, arg(self, 1)?);
				let f = if key.ends_with("add") {
					"checkedAdd"
				} else {
					"checkedSub"
				};
				self.assign(
					*destination,
					compound(format!("Rust.{f} {} {}", a.paren(), b.paren()), &[&a, &b]),
					span,
					ops,
				)?;
			}
			"Vec::truncate" => {
				let place = self.mutable_arg(&args[0].node, span)?;
				let n = arg(self, 1)?;
				let cur = self.read_place(place, span)?;
				let new = compound(format!("{}.extract 0 {}.toNat", cur.paren(), n.paren()), &[&cur, &n]);
				self.assign(place, new, span, ops)?;
			}
			"Vec::push" | "Vec::extend_from_slice" => {
				let place = self.mutable_arg(&args[0].node, span)?;
				let x = arg(self, 1)?;
				let cur = self.read_place(place, span)?;
				let new = if key == "Vec::push" {
					compound(format!("{}.push {}", cur.paren(), x.paren()), &[&cur, &x])
				} else {
					let x = match self.clone_fn(gargs.type_at(0), span)? {
						Some(f) => bound(compound(format!("Array.mapM {f} {}", x.paren()), &[&x])),
						None => x,
					};
					compound(format!("{} ++ {}", cur.paren(), x.paren()), &[&cur, &x])
				};
				self.assign(place, new, span, ops)?;
			}
			_ => return refuse(span, format!("`{}` has no Lean model", tcx.def_path_str(did))),
		}
		self.carry(args, *destination, span)?;
		Ok(target.is_none())
	}

	/// A value holding a `&mut` that a model made from another, such as `ok_or` or `?` of
	/// `get_mut`'s result, holds its lens.
	fn carry(&mut self, args: &[rustc_span::Spanned<Operand<'tcx>>], destination: Place<'tcx>, span: Span) -> R<()> {
		let ty = destination.ty(self.body, self.cx.tcx).ty;
		if let Some(first) = args.first()
			&& destination.projection.is_empty()
			&& let Some(lens) = self.carrier_arg(&first.node)
			&& self.cx.holds_mut(ty)
		{
			self.hold(destination.local, lens, span)?;
		}
		Ok(())
	}

	/// Record that `local` holds `lens`, which lowering knows once: a local set twice could
	/// hold another lens on each path, as two branches' `get_mut`s.
	fn hold(&mut self, local: Local, lens: Lens<'tcx>, span: Span) -> R<()> {
		if self.defs[local.as_usize()] != 1 {
			return refuse(span, "a value holding a mutable reference set twice is not supported");
		}
		self.carriers.insert(local, lens);
		Ok(())
	}

	/// Fill the lens of `local`, a `&mut` or an entry's handle, from the value holding it that
	/// `rvalue` takes it out of, which a lens model made.
	fn take_lens(&mut self, local: Local, rvalue: &Rvalue<'tcx>, span: Span) -> R<()> {
		if let Rvalue::Use(Operand::Move(from) | Operand::Copy(from), _) = rvalue
			&& matches!(
				from.projection.as_slice(),
				[] | [ProjectionElem::Downcast(..), ProjectionElem::Field(..)]
			)
			&& let Some(lens) = self.carrier(from.local)
		{
			if matches!(self.mutable.get(&local), Some(Mutable::Lens)) {
				self.lenses.insert(local, lens);
			} else {
				self.hold(local, lens, span)?;
			}
			return Ok(());
		}
		refuse(span, "this mutable reference is not supported")
	}

	/// The lens of the value holding a `&mut` that `op` moves, if a lens model made it.
	fn carrier_arg(&self, op: &Operand<'tcx>) -> Option<Lens<'tcx>> {
		match op {
			Operand::Move(p) | Operand::Copy(p) if p.projection.is_empty() => self.carrier(p.local),
			_ => None,
		}
	}

	/// The lens `local` holds, or the local it copies.
	fn carrier(&self, local: Local) -> Option<Lens<'tcx>> {
		let local = self.copies.get(&local).copied().unwrap_or(local);
		self.carriers.get(&local).cloned()
	}

	/// `key` as a lens holds it: as it is if it reads only parameters that never change, else in
	/// a variable of its own, since the place it was read from may change while the lens lives.
	fn capture(&mut self, key: Ex, ty: String, ops: &mut Vec<Op>) -> Ex {
		if !key.monadic
			&& key.reads.iter().all(|&v| {
				(0..self.body.local_decls.len())
					.any(|i| self.local_var[i] == Some(v) && self.stable(Local::from_usize(i), 0))
			}) {
			return key;
		}
		let v = self.var("key", ty, false);
		self.before(ops, Some(v), key.monadic);
		push_set(ops, v, key);
		self.written.insert(v);
		var_ex(&self.vars, v)
	}

	/// `ex` as a value read once, here: bound to a variable of Lean type `ty` if it may panic,
	/// so a branch or thunk it lands in does not move or skip its panic.
	fn eager(&mut self, ex: Ex, ty: Ty<'tcx>, span: Span, ops: &mut Vec<Op>) -> R<Ex> {
		if !ex.monadic {
			return Ok(ex);
		}
		let lean = self.cx.ty(ty, span)?;
		let v = self.var("arg", lean, false);
		self.before(ops, Some(v), true);
		push_set(ops, v, ex);
		self.written.insert(v);
		Ok(var_ex(&self.vars, v))
	}

	/// Whether `local` always holds what it held when last set: a parameter nothing changes, or
	/// a temporary set once from stable ones alone.
	fn stable(&self, local: Local, depth: usize) -> bool {
		let i = local.as_usize();
		if self.defs[i] > 1
			|| self.partial[i] > 0
			|| self.mutable.contains_key(&local)
			|| self
				.mutable
				.values()
				.any(|m| matches!(m, Mutable::Borrow(b) if b.local == local))
		{
			return false;
		}
		if i >= 1 && i <= self.body.arg_count {
			return self.defs[i] == 0;
		}
		if depth > 4 {
			return false;
		}
		let place = |p: &Place<'tcx>| {
			p.projection
				.iter()
				.all(|e| matches!(e, ProjectionElem::Field(..) | ProjectionElem::Deref))
				&& self.stable(p.local, depth + 1)
		};
		let operand = |op: &Operand<'tcx>| match op {
			Operand::Copy(p) | Operand::Move(p) => place(p),
			Operand::Constant(_) => true,
			Operand::RuntimeChecks(_) => false,
		};
		self.body.basic_blocks.iter().any(|bb| {
			bb.statements.iter().any(|s| match &s.kind {
				StatementKind::Assign(a) if a.0.local == local && a.0.projection.is_empty() => match &a.1 {
					Rvalue::Ref(_, BorrowKind::Shared, p) | Rvalue::CopyForDeref(p) => place(p),
					Rvalue::Use(op, _) | Rvalue::Cast(_, op, _) | Rvalue::UnaryOp(_, op) => operand(op),
					Rvalue::BinaryOp(op, ops) => {
						op.overflowing_to_wrapping().is_none() && operand(&ops.0) && operand(&ops.1)
					}
					Rvalue::Aggregate(_, ops) => ops.iter().all(operand),
					_ => false,
				},
				_ => false,
			})
		})
	}

	/// What `Default::default` makes for `ty`: a `std` type's empty or zero value, a derived
	/// impl's fields' defaults, or a call of a local impl written by hand.
	fn default_value(&mut self, ty: Ty<'tcx>, span: Span) -> R<Ex> {
		let tcx = self.cx.tcx;
		let none = || refuse(span, format!("the `Default` of `{ty}` has no Lean model"));
		let lean = self.cx.ty(ty, span)?;
		Ok(match ty.kind() {
			ty::Bool => atom("false".into()),
			ty::Int(_) | ty::Uint(_) => lit("0".into(), &lean),
			ty::Tuple(tys) if tys.is_empty() => atom("()".into()),
			ty::Tuple(tys) => {
				let parts = tys.iter().map(|t| self.default_value(t, span)).collect::<R<Vec<_>>>()?;
				let refs: Vec<&Ex> = parts.iter().collect();
				atom_of(
					format!(
						"({})",
						parts.iter().map(|p| p.text.clone()).collect::<Vec<_>>().join(", ")
					),
					&refs,
				)
			}
			ty::Adt(def, args) if self.cx.translated(def.did()) => {
				if let Some((did, gargs)) = self.cx.default_impl(self.env, ty) {
					let text = self.callee_text(did, gargs, span)?;
					let call = atom(format!("({text})"));
					match self.cx.shapes.get(&did).is_none_or(|s| s.monadic || s.failed) {
						true => bound(Ex { monadic: true, ..call }),
						false => call,
					}
				} else if def.is_struct()
					&& self
						.cx
						.derives(def.did(), tcx.get_diagnostic_item(rustc_span::sym::Default))
				{
					let fields = def
						.non_enum_variant()
						.fields
						.iter()
						.map(|f| {
							Ok((
								field_ident(f),
								self.default_value(f.ty(tcx, *args).skip_norm_wip(), span)?,
							))
						})
						.collect::<R<Vec<_>>>()?;
					if fields.is_empty() {
						return Ok(atom(format!("({{}} : {lean})")));
					}
					let refs: Vec<&Ex> = fields.iter().map(|f| &f.1).collect();
					let text = fields
						.iter()
						.map(|(n, v)| format!("{n} := {}", v.text))
						.collect::<Vec<_>>()
						.join(", ");
					atom_of(format!("({{ {text} }} : {lean})"), &refs)
				} else {
					return none();
				}
			}
			ty::Adt(def, _) => match self.cx.std_name(def.did()).as_str() {
				"Option" => atom(format!("(none : {lean})")),
				"Vec" => atom(format!("(#[] : {lean})")),
				"String" => atom("\"\"".into()),
				"BTreeMap" | "BTreeSet" | "VecDeque" => {
					atom(format!("(Rust.{}.empty : {lean})", self.cx.std_name(def.did())))
				}
				"Duration" => atom("Rust.Duration.ZERO".into()),
				_ => return none(),
			},
			_ => return none(),
		})
	}

	/// The place a `&mut` argument borrows.
	fn mutable_arg(&self, op: &Operand<'tcx>, span: Span) -> R<Place<'tcx>> {
		let (Operand::Move(p) | Operand::Copy(p)) = op else {
			return refuse(span, "this mutable argument is not supported");
		};
		if !p.projection.is_empty() {
			return refuse(span, "this mutable argument is not supported");
		}
		match self.mutable.get(&p.local) {
			Some(Mutable::Borrow(target)) => Ok(*target),
			Some(Mutable::Param | Mutable::Lens) => {
				Ok(Place::from(p.local).project_deeper(&[ProjectionElem::Deref], self.cx.tcx))
			}
			None => refuse(span, "this mutable argument is not supported"),
		}
	}

	/// The Lean name of translated function `callee`, with each generic argument Lean cannot infer
	/// from its arguments' Lean types, refusing an argument its bounds cannot take.
	fn callee_text(&mut self, callee: DefId, gargs: GenericArgsRef<'tcx>, span: Span) -> R<String> {
		let tcx = self.cx.tcx;
		// A generic argument Lean cannot infer from the arguments' Lean types.
		let mut text = self.cx.fn_name(callee);
		let generics = tcx.generics_of(callee);
		let mut all = Vec::new();
		let mut g = Some(generics);
		while let Some(gen_) = g {
			all.splice(0..0, gen_.own_params.iter().cloned());
			g = gen_.parent.map(|p| tcx.generics_of(p));
		}
		let eq = tcx.lang_items().eq_trait();
		let shown = self.cx.input_names(callee, span);
		for param in &all {
			let arg = gargs[param.index as usize];
			// An argument the callee takes as a Lean function, which [`Self::fn_arg`] passes.
			if self.cx.fn_param(callee, param) {
				continue;
			}
			if let ty::GenericParamDefKind::Type { .. } = param.kind
				&& let Some(t) = arg.as_type()
			{
				if self.cx.contains_destructor(t) {
					return refuse(span, "a type with a `Drop` impl as a generic argument is not supported");
				}
				let bounds = self.cx.param_bounds(callee, param.index);
				if eq.is_some_and(|eq| bounds.contains(&eq)) {
					if !self.cx.structural_eq(t) {
						return refuse(span, format!("`{t}` passed where `PartialEq` must be structural"));
					}
					// The bound is a `DecidableEq`, which a map has none of, nor a type whose
					// comparison is written by hand.
					if self.cx.beq_only(t) {
						let holds = match self.cx.holds_custom(t) {
							true => "a type whose comparison is written by hand",
							false => "a map or set",
						};
						return refuse(
							span,
							format!("`{t}`, which holds {holds}, passed where `PartialEq` is bound is not supported"),
						);
					}
				}
				// For a concrete type, fill the dictionary where Rust selects its implementation.
				let ours = match t.kind() {
					ty::Param(p) => self.cx.param_bounds(self.did, p.index),
					_ => Vec::new(),
				};
				let mut seen = HashSet::new();
				for tr in bounds.iter().copied().filter(|tr| seen.insert(*tr)) {
					if !self.cx.translated(tr) || self.cx.traits.get(&tr) != Some(&true) || ours.contains(&tr) {
						continue;
					}
					let fields = self
						.trait_methods(tr, t, span)?
						.into_iter()
						.map(|(field, value)| format!("{field} := {value}"))
						.collect::<Vec<_>>()
						.join(", ");
					let binder = self.cx.trait_binder(callee, param.index, tr);
					text += &format!(" ({binder} := {{ {fields} }})");
				}
				let ord = [
					tcx.get_diagnostic_item(rustc_span::sym::Ord),
					tcx.lang_items().partial_ord_trait(),
				];
				if bounds.iter().any(|b| ord.contains(&Some(*b))) && !self.cx.structural_ord(t) {
					return refuse(span, format!("`{t}` passed where `Ord` must match a Lean order"));
				}
			}
			let name = self.cx.param(callee.krate, param.name);
			if shown.contains(&name) {
				continue;
			}
			let value = match (&param.kind, arg.as_type(), arg.as_const()) {
				(ty::GenericParamDefKind::Type { .. }, Some(t), _) => self.cx.ty(t, span)?,
				(ty::GenericParamDefKind::Const { .. }, _, Some(c)) => self.cx.const_value(c, span)?,
				_ => continue,
			};
			text += &format!(" ({name} := {value})");
		}
		text += &self.clone_args(callee, gargs, span)?;
		Ok(text)
	}

	/// Refuse where `declared`, a type in `callee`'s signature, holds an iterator whose items are
	/// lazy and the type `gargs` makes of it does not, or the other way: an iterator's items are
	/// lazy when making one may panic, as a type parameter's clone may and the caller's may not,
	/// so the two Lean types would differ.
	fn same_laziness(
		&mut self,
		callee: DefId,
		declared: Ty<'tcx>,
		gargs: GenericArgsRef<'tcx>,
		verb: &str,
		span: Span,
	) -> R<()> {
		let tcx = self.cx.tcx;
		let callee_env = TypingEnv::post_analysis(tcx, callee);
		// An `impl Iterator` as the type it stands for, in the callee and as the caller instantiates it.
		let declared = tcx
			.try_normalize_erasing_regions(callee_env, ty::Unnormalized::new_wip(declared))
			.unwrap_or(declared);
		let mut walk = declared.walk();
		while let Some(arg) = walk.next() {
			let Some(t) = arg.as_type() else { continue };
			// A closure's Lean type is what it captures; its signature is checked where it is called.
			if let ty::Closure(_, cargs) = *t.kind() {
				walk.skip_current_subtree();
				self.same_laziness(callee, cargs.as_closure().tupled_upvars_ty(), gargs, verb, span)?;
				continue;
			}
			let given = ty::EarlyBinder::bind(tcx, t).instantiate(tcx, gargs).skip_norm_wip();
			let given = match given.has_escaping_bound_vars() {
				true => given,
				false => tcx
					.try_normalize_erasing_regions(self.cx.env, ty::Unnormalized::new_wip(given))
					.unwrap_or(given),
			};
			let outer = std::mem::replace(&mut self.cx.env, callee_env);
			let lazy = self.cx.iterator(t).map(|(_, lazy)| lazy);
			self.cx.env = outer;
			if lazy.is_some_and(|lazy| self.cx.iterator(given).map(|(_, l)| l) != Some(lazy)) {
				return refuse(
					span,
					format!(
						"{verb} `{given}` where the callee declares `{t}`, whose items differ in whether they are lazy, is not supported"
					),
				);
			}
		}
		Ok(())
	}

	/// [`Self::same_laziness`] of closure `did`'s own signature against `cargs`, the instance of it
	/// called here or passed to a model that calls it.
	fn closure_laziness(&mut self, did: DefId, cargs: GenericArgsRef<'tcx>, span: Span) -> R<()> {
		let tcx = self.cx.tcx;
		let ty::Closure(_, own) = *tcx.type_of(did).instantiate_identity().skip_norm_wip().kind() else {
			unreachable!("a closure's type is a closure")
		};
		let sig = tcx.instantiate_bound_regions_with_erased(own.as_closure().sig());
		for t in sig.inputs() {
			self.same_laziness(did, *t, cargs, "passing", span)?;
		}
		self.same_laziness(did, sig.output(), cargs, "returning", span)
	}

	fn local_call(
		&mut self,
		callee: DefId,
		gargs: GenericArgsRef<'tcx>,
		args: &[rustc_span::Spanned<Operand<'tcx>>],
		destination: Place<'tcx>,
		span: Span,
		ops: &mut Vec<Op>,
	) -> R<()> {
		let tcx = self.cx.tcx;
		let shape = self.cx.shapes.get(&callee);
		// A call through a trait's bound reaches its class's field, which is always in `Rust.M`,
		// whatever the shape of a default body.
		let through_class = trait_method(tcx, callee);
		let monadic = through_class || shape.is_none_or(|s| s.monadic || s.failed);
		let sig = tcx.instantiate_bound_regions_with_erased(tcx.fn_sig(callee).instantiate_identity().skip_norm_wip());
		for pty in sig.inputs() {
			self.same_laziness(callee, *pty, gargs, "passing", span)?;
		}
		self.same_laziness(callee, sig.output(), gargs, "returning", span)?;
		let mut text = self.callee_text(callee, gargs, span)?;
		let mut reads = Vec::new();
		let mut writebacks = Vec::new();
		for (arg, pty) in args.iter().zip(sig.inputs()) {
			let by_value = match pty.kind() {
				ty::Ref(_, t, ty::Mutability::Not) => *t,
				_ => *pty,
			};
			if let ty::Param(p) = by_value.kind()
				&& let Some((inputs, output)) = self.cx.fn_param_of(callee, p.index)
			{
				let v = self.fn_arg(&arg.node, (&inputs, output), gargs, span, ops)?;
				text += &format!(" {}", v.paren());
				reads.push(v);
			} else if matches!(pty.kind(), ty::Ref(_, _, ty::Mutability::Mut)) {
				let place = self.mutable_arg(&arg.node, span)?;
				let cur = self.read_place(place, span)?;
				text += &format!(" {}", cur.paren());
				reads.push(cur);
				writebacks.push(place);
			} else {
				let v = self.operand(&arg.node, span)?;
				text += &format!(" {}", v.paren());
				reads.push(v);
			}
		}
		let refs: Vec<&Ex> = reads.iter().collect();
		// `self.method args` where Lean can find it from the receiver's type.
		// A trait method keeps its full name: dot notation would find an inherent one first.
		let method = tcx.opt_associated_item(callee).is_some_and(|i| i.is_method())
			&& tcx.trait_impl_of_assoc(callee).is_none()
			&& !text.contains(":=")
			&& reads.first().is_some_and(|r| r.atom && !r.text.starts_with('('))
			&& matches!(sig.inputs().first().map(|t| t.peel_refs().kind()), Some(ty::Adt(d, _)) if self.cx.translated(d.did()));
		let text = if method {
			let name = self.cx.fn_name(callee);
			let short = name.rsplit('.').next().expect("names have parts");
			let mut out = format!("{}.{short}", reads[0].text);
			for r in &reads[1..] {
				out += &format!(" {}", r.paren());
			}
			out
		} else {
			text
		};
		let app = Application {
			call: compound(text, &refs),
			monadic,
			unit: sig.output().is_unit(),
			writebacks,
		};
		self.apply(app, destination, span, ops)
	}

	/// Assign the result of `app` to `destination`, and the value it returns after it for each
	/// place it took a `&mut` of to that place.
	fn apply(&mut self, app: Application<'tcx>, destination: Place<'tcx>, span: Span, ops: &mut Vec<Op>) -> R<()> {
		let Application {
			call,
			monadic,
			unit,
			writebacks,
		} = app;
		if writebacks.is_empty() {
			let value = if monadic {
				bound(Ex { monadic: true, ..call })
			} else {
				call
			};
			return self.assign(destination, value, span, ops);
		}
		// `let r ← f ..`, then the result and each mutable argument from it.
		let mut parts = Vec::new();
		if !unit {
			parts.push(destination);
		}
		parts.extend(writebacks);
		let r = self.var("r", String::new(), false);
		self.before(ops, None, monadic);
		ops.push(Op::Set {
			var: r,
			value: Ex { monadic, ..call },
			bind: monadic,
		});
		let n = parts.len();
		for (i, place) in parts.into_iter().enumerate() {
			let text = tuple_field(&self.vars[r].name, i, n);
			let mut ex = atom(text);
			ex.reads.insert(r);
			let (var, update) = self.write(place, ex, span)?;
			self.before(ops, Some(var), false);
			push_set(ops, var, update);
			self.written.insert(var);
		}
		Ok(())
	}

	/// Operand `op`, passed for a parameter bounded by `Fn` whose bound the callee declares as
	/// `declared`, its inputs and output, under the call's `gargs`, as the Lean function
	/// [`Cx::fn_ty`] types: a closure's or a function's definition, lifted into `Rust.M` if it
	/// cannot panic, or the caller's own such parameter.
	fn fn_arg(
		&mut self,
		op: &Operand<'tcx>,
		declared: (&[Ty<'tcx>], Ty<'tcx>),
		gargs: GenericArgsRef<'tcx>,
		span: Span,
		ops: &mut Vec<Op>,
	) -> R<Ex> {
		let tcx = self.cx.tcx;
		let (inputs, output) = declared;
		// A type parameter of the callee stands for each input that is not itself a `&mut`, so
		// one it makes a `&mut` would be written where the callee only passes a value.
		for input in inputs {
			let given = ty::EarlyBinder::bind(tcx, *input)
				.instantiate(tcx, gargs)
				.skip_norm_wip();
			if !matches!(input.kind(), ty::Ref(_, _, ty::Mutability::Mut)) && self.cx.holds_mut(given) {
				return refuse(
					span,
					format!("passing a function taking `{given}` where the callee declares `{input}` is not supported"),
				);
			}
		}
		// The function's text, whether it is in `Rust.M`, and whether its own type, which may be
		// generic, keeps a `()` result beside a `&mut` it writes, as the callee's type may not.
		let ty = op.ty(self.body, tcx);
		let (f, monadic, unit) = match ty.peel_refs().kind() {
			ty::Param(p) if let Some((_, own)) = self.cx.fn_param_of(self.did, p.index) => {
				// Made before the call, as Rust makes it, never inside an adapting lambda.
				let g = self.operand(op, span)?;
				(self.eager(g, ty, span, ops)?, true, own.is_unit())
			}
			_ => {
				let f = self.closure_in(op, span, Some(ops), model::Takes::Fn)?;
				(f.f, f.monadic, f.unit)
			}
		};
		if inputs.is_empty() {
			let text = match monadic {
				_ if matches!(ty.peel_refs().kind(), ty::Param(_)) => return Ok(f),
				true => format!("(fun _ => {})", f.text),
				false => format!("(fun _ => pure {})", f.paren()),
			};
			return Ok(atom_of(text, &[&f]));
		}
		let wrote = inputs
			.iter()
			.any(|t| matches!(t.kind(), ty::Ref(_, _, ty::Mutability::Mut)));
		let keeps = |unit: bool| !(wrote && unit);
		// Names no Rust identifier takes, so the function's own text never names them.
		let xs = (1..=inputs.len())
			.map(|i| format!("a{}", char::from_u32(0x2080 + i as u32).unwrap_or('_')))
			.collect::<Vec<_>>()
			.join(" ");
		let got = match monadic {
			true => format!("(← {} {xs})", f.text),
			false => format!("({} {xs})", f.text),
		};
		let body = match (keeps(output.is_unit()), keeps(unit)) {
			(true, false) => format!("((), {got})"),
			(false, true) => format!("{got}.2"),
			_ if monadic => return Ok(f),
			_ => got,
		};
		let text = format!("(fun {xs} => do pure {body})");
		Ok(atom_of(text, &[&f]))
	}

	/// A call through `Fn`, `FnMut`, or `FnOnce` of a value of type `callee`: a translated closure,
	/// as its definition applied to what it captures, or a parameter bounded by `Fn`, which is a
	/// Lean function. Its arguments are passed one by one, each `&mut` written back after.
	fn call_fn(
		&mut self,
		callee: Ty<'tcx>,
		args: &[rustc_span::Spanned<Operand<'tcx>>],
		destination: Place<'tcx>,
		span: Span,
		ops: &mut Vec<Op>,
	) -> R<()> {
		let tcx = self.cx.tcx;
		let (Some(f), Some(Operand::Move(tuple))) = (args.first(), args.get(1).map(|a| &a.node)) else {
			return refuse(span, "this call is not supported");
		};
		let Some(spread) = self.spread.get(&tuple.local).cloned() else {
			return refuse(span, "a call whose arguments are made elsewhere is not supported");
		};
		// The callee itself, behind any number of references, or a `&mut` for `FnMut`.
		let receiver = |fx: &mut Self| match f.node.ty(fx.body, tcx).kind() {
			ty::Ref(_, _, ty::Mutability::Mut) => {
				let place = fx.mutable_arg(&f.node, span)?;
				fx.read_place(place, span)
			}
			_ => fx.operand(&f.node, span),
		};
		let (mut text, monadic, mut reads) = match *callee.peel_refs().kind() {
			ty::Closure(did, cargs) => {
				if !self.cx.translated(did) {
					return refuse(span, "calling a closure no translated crate writes is not supported");
				}
				if self.cx.stateful.contains(&did) {
					return refuse(span, "calling a closure that changes what it captures is not supported");
				}
				self.cx.ty(callee, span)?;
				self.closure_laziness(did, cargs, span)?;
				let env = receiver(self)?;
				let text = format!("{} {}", self.closure_name(did, cargs, span)?, env.paren());
				let monadic = self.cx.shapes.get(&did).is_none_or(|s| s.monadic || s.failed);
				(text, monadic, vec![env])
			}
			ty::Param(p) if self.cx.fn_param_of(self.did, p.index).is_some() => {
				let g = receiver(self)?;
				(g.text.clone(), true, vec![g])
			}
			ty::Param(p) if self.cx.fn_bound(self.env.param_env, p.index).is_some() => {
				return refuse(
					span,
					format!(
						"calling `{callee}`, which the function takes other than as an argument of its own, or bounds by a trait other than `Fn`, is not supported"
					),
				);
			}
			ty::Param(_) => {
				return refuse(
					span,
					format!("calling `{callee}`, bounded by `FnMut` or `FnOnce` but not `Fn`, is not supported"),
				);
			}
			_ => return refuse(span, format!("calling `{callee}` is not supported")),
		};
		let mut writebacks = Vec::new();
		for op in &spread {
			let ty = op.ty(self.body, tcx);
			let v = match ty.kind() {
				ty::Ref(_, inner, ty::Mutability::Mut) if !self.cx.holds_mut(*inner) => {
					let place = self.mutable_arg(op, span)?;
					writebacks.push(place);
					self.read_place(place, span)?
				}
				_ if self.cx.holds_mut(ty.peel_refs()) => {
					return refuse(
						span,
						"passing a value that holds a mutable reference to a closure is not supported",
					);
				}
				_ => self.operand(op, span)?,
			};
			text += &format!(" {}", v.paren());
			reads.push(v);
		}
		// A closure of no arguments is a thunk; a parameter's function of none takes `()`.
		if spread.is_empty() && matches!(callee.peel_refs().kind(), ty::Param(_)) {
			text += " ()";
		}
		let refs: Vec<&Ex> = reads.iter().collect();
		let app = Application {
			call: compound(text, &refs),
			monadic,
			unit: destination.ty(self.body, tcx).ty.is_unit(),
			writebacks,
		};
		self.apply(app, destination, span, ops)
	}

	fn terminator(&mut self, bb: BasicBlock, ops: &mut Vec<Op>) -> R<Term> {
		let term = self.body.basic_blocks[bb].terminator();
		let span = term.source_info.span;
		Ok(match &term.kind {
			TerminatorKind::Goto { target, .. } => Term::Goto(self.target(*target)),
			TerminatorKind::FalseEdge { real_target, .. } => Term::Goto(self.target(*real_target)),
			TerminatorKind::FalseUnwind { real_target, .. } => Term::Goto(self.target(*real_target)),
			TerminatorKind::Return => Term::Return,
			TerminatorKind::Unreachable => Term::Unreachable,
			TerminatorKind::Drop { place, target, .. } => {
				self.drop(*place, span, ops)?;
				Term::Goto(self.target(*target))
			}
			TerminatorKind::Assert {
				cond,
				expected,
				msg,
				target,
				..
			} => {
				self.assert(cond, *expected, msg, span, ops)?;
				Term::Goto(self.target(*target))
			}
			TerminatorKind::Call { target, .. } => {
				let diverges = self.call(bb, ops)?;
				match (target, diverges) {
					(Some(t), false) => Term::Goto(self.target(*t)),
					_ => {
						if !matches!(ops.last(), Some(Op::Throw(_))) {
							return refuse(span, "calling a function that never returns is not supported");
						}
						let Some(Op::Throw(msg)) = ops.pop() else {
							unreachable!("checked")
						};
						Term::Throw(msg)
					}
				}
			}
			TerminatorKind::SwitchInt { discr, targets } => self.switch(discr, targets, span, ops)?,
			TerminatorKind::UnwindResume | TerminatorKind::UnwindTerminate(_) => Term::Unreachable,
			_ => return refuse(span, format!("`{:?}` is not supported", term.kind)),
		})
	}

	/// The pattern matching `place` as variant `v`, and the variables it binds.
	fn pattern_for(
		&mut self,
		place: Place<'tcx>,
		def: ty::AdtDef<'tcx>,
		v: VariantIdx,
		scrut: &str,
		span: Span,
	) -> R<(String, Vec<usize>)> {
		// A map's entry is a copy of the value at its key: `Occupied` where there is one. What
		// a variant holds is a handle, whose lens is all it is.
		if !self.cx.translated(def.did()) && self.cx.std_name(def.did()) == "Entry" {
			let pat = match def.variant(v).name.as_str() {
				"Occupied" => "some _",
				_ => "none",
			};
			return Ok((pat.into(), Vec::new()));
		}
		let fields = def.variant(v).fields.len();
		let vars = match self.pattern.get(&(place, v)) {
			Some(vars) => vars.clone(),
			None => {
				let stem = scrut
					.split('.')
					.rev()
					.find(|s| {
						!s.is_empty()
							&& s.chars().all(|c| c.is_alphanumeric() || c == '_')
							&& !s.starts_with(|c: char| c.is_ascii_digit())
					})
					.unwrap_or("x")
					.to_string();
				let vars: Vec<usize> = (0..fields)
					.map(|i| self.var(&format!("{stem}_{i}"), String::new(), false))
					.collect();
				self.pattern.insert((place, v), vars.clone());
				vars
			}
		};
		let names: Vec<String> = vars.iter().map(|&x| self.vars[x].name.clone()).collect();
		let ctor = match (
			self.cx.translated(def.did()),
			self.cx.std_name(def.did()).as_str(),
			def.variant(v).name.as_str(),
		) {
			(false, "Option", "Some") => "some".to_string(),
			(false, "Option", "None") => "none".to_string(),
			(false, "Result", "Ok") => ".ok".to_string(),
			(false, "Result", "Err") => ".error".to_string(),
			(false, "ControlFlow", name) => format!(".{name}"),
			(false, "Bound", name) if self.cx.ops_bound(def.did()) => format!(".{}", name.to_lowercase()),
			(true, _, name) => format!(".{}", structure::ident(name)),
			_ => {
				return refuse(
					span,
					format!("matching on `{}` is not supported", self.cx.tcx.item_name(def.did())),
				);
			}
		};
		Ok((
			if names.is_empty() {
				ctor
			} else {
				format!("{ctor} {}", names.join(" "))
			},
			vars,
		))
	}

	fn switch(
		&mut self,
		discr: &Operand<'tcx>,
		targets: &mir::SwitchTargets,
		span: Span,
		ops: &mut Vec<Op>,
	) -> R<Term> {
		let tcx = self.cx.tcx;
		if let Operand::Move(p) | Operand::Copy(p) = discr
			&& p.projection.is_empty()
			&& let Some(place) = self.discr.get(&p.local).copied()
		{
			let ty = place.ty(self.body, tcx).ty;
			let ty::Adt(def, _) = ty.kind() else {
				return refuse(span, format!("matching on `{ty}` is not supported"));
			};
			let scrut = self.read_place(place, span)?;
			self.before(ops, None, scrut.monadic);
			let mut arms = Vec::new();
			let mut covered = HashSet::new();
			for (value, target) in targets.iter() {
				let Some((v, _)) = def.discriminants(tcx).find(|(_, d)| d.val == value) else {
					return refuse(span, "a discriminant no variant has");
				};
				covered.insert(v);
				let (pat, vars) = self.pattern_for(place, *def, v, &scrut.text, span)?;
				arms.push((pat, vars, self.target(target)));
			}
			let otherwise = targets.otherwise();
			// One variant left: the default arm is its arm, binding its fields.
			let left: Vec<VariantIdx> = def.variants().indices().filter(|v| !covered.contains(v)).collect();
			if let [v] = left.as_slice() {
				let v = *v;
				let (pat, vars) = self.pattern_for(place, *def, v, &scrut.text, span)?;
				arms.push((pat, vars, self.target(otherwise)));
				return Ok(Term::Match {
					scrut,
					arms,
					default: None,
				});
			}
			let all = covered.len() == def.variants().len();
			let default = if all { None } else { Some(self.target(otherwise)) };
			return Ok(Term::Match { scrut, arms, default });
		}
		let d = self.operand(discr, span)?;
		self.before(ops, None, d.monadic);
		let d = if d.monadic {
			let ty = self.cx.ty(discr.ty(self.body, tcx), span)?;
			let v = self.var("d", ty, false);
			push_set(ops, v, d);
			var_ex(&self.vars, v)
		} else {
			d
		};
		if discr.ty(self.body, tcx).is_bool() {
			// `switchInt(b) -> [0: else, otherwise: then]`
			let Some((_, els)) = targets.iter().next() else {
				return Ok(Term::Goto(self.target(targets.otherwise())));
			};
			return Ok(Term::Cases {
				arms: vec![(d, self.target(targets.otherwise()))],
				default: self.target(els),
			});
		}
		// A `char`'s values are its code points, which a Lean `Char` matches as literals.
		let chars = discr.ty(self.body, tcx).is_char();
		let mut arms = Vec::new();
		for (value, target) in targets.iter() {
			let value = match chars {
				true => {
					let c = u32::try_from(value).ok().and_then(char::from_u32);
					char_lit(c.expect("a `char` switch's values are code points"))
				}
				false => value.to_string(),
			};
			let prop = format!("{} = {value}", d.paren());
			let mut c = compound(format!("decide ({prop})"), &[&d]);
			c.prop = Some(prop);
			arms.push((c, self.target(target)));
		}
		Ok(Term::Cases {
			arms,
			default: self.target(targets.otherwise()),
		})
	}
}

/// The type of `place` after its first `n` projections.
fn place_ty<'tcx>(body: &Body<'tcx>, tcx: TyCtxt<'tcx>, place: Place<'tcx>, n: usize) -> mir::PlaceTy<'tcx> {
	let mut ty = mir::PlaceTy::from_ty(body.local_decls[place.local].ty);
	for elem in &place.projection[..n] {
		ty = ty.projection_ty(tcx, *elem);
	}
	ty
}

/// A projection from a Lean value.
#[derive(Clone)]
enum Proj {
	Field(String),
	/// Field `.0` of a tuple of this many.
	Tuple(usize, usize),
	Index(Ex),
	/// Element `k` from the end, which a slice pattern's length check bounds.
	FromEnd(u64),
	/// A slice pattern's rest: from `from`, to `to` or `to` before the end.
	Subslice {
		from: u64,
		to: u64,
		from_end: bool,
	},
	/// The value at this key of a `BTreeMap`, which holds it wherever a lens reads it, the
	/// key's Lean type, and, for a borrowed form of the key, the function lending it.
	At(Ex, String, Option<String>),
	/// What an `Option` holds, which is `Some` wherever a lens reads it.
	Some,
	/// Items `b..e` of an array, which `index_mut` checked when it made the lens.
	Range(Ex, Ex),
}

fn project(base: &Ex, proj: &Proj) -> Ex {
	match proj {
		Proj::Field(f) => {
			let mut ex = atom_of(format!("{}.{f}", base.paren()), &[base]);
			ex.atom = true;
			ex
		}
		Proj::Tuple(_, 1) => base.clone(),
		Proj::Tuple(i, n) => atom_of(format!("{}.{}", base.paren(), tuple_path(*i, *n)), &[base]),
		Proj::Index(i) => atom_of(format!("{}[{}.toNat]!", base.paren(), i.paren()), &[base, i]),
		Proj::FromEnd(k) => atom_of(format!("{}[{}.size - {k}]!", base.paren(), base.paren()), &[base]),
		Proj::Subslice { from, to, from_end } => {
			let end = if *from_end {
				format!("({}.size - {to})", base.paren())
			} else {
				to.to_string()
			};
			compound(format!("{}.extract {from} {end}", base.paren()), &[base])
		}
		Proj::At(k, _, by) => compound(
			format!("{}.valueAt{} {}", base.paren(), by_fn(by), k.paren()),
			&[base, k],
		),
		Proj::Some => atom_of(format!("{}.get!", base.paren()), &[base]),
		Proj::Range(b, e) => compound(
			format!("Rust.rangeAt {} {} {}", base.paren(), b.paren(), e.paren()),
			&[base, b, e],
		),
	}
}

fn update(container: &Ex, proj: &Proj, value: Ex) -> Ex {
	match proj {
		Proj::Tuple(_, 1) => value,
		Proj::FromEnd(_) | Proj::Subslice { .. } => unreachable!("writes through a slice pattern are refused"),
		Proj::Field(f) => atom_of(
			format!("{{ {} with {f} := {} }}", container.text, value.text),
			&[container, &value],
		),
		Proj::Tuple(i, n) => {
			let parts: Vec<String> = (0..*n)
				.map(|j| {
					if j == *i {
						value.text.clone()
					} else {
						format!("{}.{}", container.paren(), tuple_path(j, *n))
					}
				})
				.collect();
			atom_of(format!("({})", parts.join(", ")), &[container, &value])
		}
		Proj::Index(i) => compound(
			format!("{}.set! {}.toNat {}", container.paren(), i.paren(), value.paren()),
			&[container, i, &value],
		),
		Proj::At(k, _, by) => compound(
			format!(
				"{}.setAt{} {} {}",
				container.paren(),
				by_fn(by),
				k.paren(),
				value.paren()
			),
			&[container, k, &value],
		),
		Proj::Some => compound(format!("some {}", value.paren()), &[&value]),
		Proj::Range(b, _) => compound(
			format!("Rust.setRange {} {} {}", container.paren(), b.paren(), value.paren()),
			&[container, b, &value],
		),
	}
}

/// The suffix of a map's `valueAt` or `setAt` by a borrowed form of its key, which `by` lends.
fn by_fn(by: &Option<String>) -> String {
	by.as_ref().map(|f| format!("By {f}")).unwrap_or_default()
}

/// The Lean path to field `i` of a right-nested tuple of `n`.
fn tuple_path(i: usize, n: usize) -> String {
	let mut parts = vec!["2"; i];
	if i + 1 < n {
		parts.push("1");
	}
	parts.join(".")
}

fn tuple_field(base: &str, i: usize, n: usize) -> String {
	if n == 1 {
		base.to_string()
	} else {
		format!("{base}.{}", tuple_path(i, n))
	}
}

fn successors(body: &Body<'_>, bb: BasicBlock) -> Vec<BasicBlock> {
	let term = body.basic_blocks[bb].terminator();
	match &term.kind {
		TerminatorKind::Goto { target, .. } => vec![*target],
		TerminatorKind::SwitchInt { targets, .. } => targets.all_targets().to_vec(),
		TerminatorKind::Assert { target, .. } | TerminatorKind::Drop { target, .. } => vec![*target],
		TerminatorKind::Call { target, .. } => target.iter().copied().collect(),
		TerminatorKind::FalseEdge { real_target, .. } | TerminatorKind::FalseUnwind { real_target, .. } => {
			vec![*real_target]
		}
		_ => vec![],
	}
}

/// The one successor of a terminator that falls through to it, with an effect at most.
fn straight(body: &Body<'_>, bb: BasicBlock) -> Option<BasicBlock> {
	match &body.basic_blocks[bb].terminator().kind {
		TerminatorKind::Goto { target, .. }
		| TerminatorKind::Assert { target, .. }
		| TerminatorKind::Drop { target, .. }
		| TerminatorKind::FalseEdge {
			real_target: target, ..
		}
		| TerminatorKind::FalseUnwind {
			real_target: target, ..
		} => Some(*target),
		TerminatorKind::Call {
			target: Some(target), ..
		} => Some(*target),
		_ => None,
	}
}

fn push_set(ops: &mut Vec<Op>, var: usize, value: Ex) {
	ops.push(Op::Set {
		var,
		value,
		bind: false,
	});
}

fn atom(text: String) -> Ex {
	Ex {
		text,
		atom: true,
		monadic: false,
		reads: BTreeSet::new(),
		prop: None,
		lit: None,
	}
}

fn lit(text: String, ty: &str) -> Ex {
	let shown = if text.starts_with('-') {
		format!("({text})")
	} else {
		text.clone()
	};
	Ex {
		text: format!("({shown} : {ty})"),
		atom: true,
		monadic: false,
		reads: BTreeSet::new(),
		prop: None,
		lit: Some(shown),
	}
}

/// Show a literal bare beside a typed operand, which Lean infers its type from.
fn strip_lits(a: Ex, b: Ex) -> (Ex, Ex) {
	match (&a.lit, &b.lit) {
		(Some(l), None) => (atom(l.clone()), b),
		(None, Some(l)) => (a, atom(l.clone())),
		_ => (a, b),
	}
}

fn var_ex(vars: &[Var], v: usize) -> Ex {
	let mut ex = atom(vars[v].name.clone());
	ex.reads.insert(v);
	ex
}

fn compound(text: String, parts: &[&Ex]) -> Ex {
	let mut ex = atom_of(text, parts);
	ex.atom = false;
	ex
}

fn atom_of(text: String, parts: &[&Ex]) -> Ex {
	Ex {
		text,
		atom: true,
		monadic: parts.iter().any(|p| p.monadic),
		reads: parts.iter().flat_map(|p| p.reads.iter().copied()).collect(),
		prop: None,
		lit: None,
	}
}

/// An action's result inside an expression: `(← action)`.
fn bound(action: Ex) -> Ex {
	Ex {
		text: format!("(← {})", action.text),
		atom: true,
		monadic: true,
		reads: action.reads,
		prop: None,
		lit: None,
	}
}

/// Whether a Lean integer type is Lean's own, with its `toUInt64` and the like, rather than
/// the runtime's.
fn builtin(lean: &str) -> bool {
	!lean.starts_with("Rust.")
}

/// `c` as a Lean `Char`: a literal for a printable ASCII character, else by its code point.
fn char_lit(c: char) -> String {
	match c {
		' '..='~' if c != '\'' && c != '\\' => format!("'{c}'"),
		_ => format!("(Char.ofNat {})", c as u32),
	}
}

/// A primitive integer type's Rust name, as its inherent impl's functions are keyed.
fn self_ty_name(ty: Ty<'_>) -> String {
	ty.to_string()
}
