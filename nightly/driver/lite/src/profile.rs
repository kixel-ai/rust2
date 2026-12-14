//! `--profile`: what each selected crate monomorphizes, as rustc collects it for codegen, and
//! the ranked report the CLI builds from every crate's.
//!
//! A crate's compile reports its items as one note, which cargo replays while the crate is
//! fresh, so a repeated run profiles without compiling again.

use std::collections::{BTreeMap, HashMap, HashSet};
use std::fmt::Write as _;

use rustc_hir::def::DefKind;
use rustc_hir::def_id::{DefId, LOCAL_CRATE};
use rustc_middle::mir::TerminatorKind;
use rustc_middle::mono::MonoItem;
use rustc_middle::ty::print::{with_no_trimmed_paths, with_no_visible_paths, with_resolve_crate_name};
use rustc_middle::ty::{self, Instance, InstanceKind, ShimKind, TyCtxt, TypingEnv};
use rustc_span::Span;
use rustc_structures::CrateType;
use serde::{Deserialize, Serialize};

/// What a profiled crate's note starts with, before its JSON.
pub(crate) const NOTE: &str = "rust2-lite profile: ";

/// How many rows each table of the text report shows.
const TOP: usize = 20;

/// One crate's monomorphized items, grouped by the function each instantiates.
#[derive(Serialize, Deserialize)]
pub(crate) struct Crate {
	/// The crate's name, with ` (bin)` for an executable, apart from its package's library.
	pub(crate) name: String,
	pub(crate) items: Vec<Item>,
	/// Calls in workspace code of a generic function, by where they are.
	pub(crate) sites: Vec<Site>,
	/// The boundary lints a library's own functions break, which a dependent's instances of
	/// them point to.
	pub(crate) boundaries: Vec<Boundary>,
}

/// A function's instances in one crate.
#[derive(Serialize, Deserialize, Clone)]
pub(crate) struct Item {
	/// What names the function in every crate: its definition's stable hash, and the shim's
	/// kind, if it is one.
	pub(crate) key: String,
	/// The function whose body holds it, as [`Boundary::owner`] names it.
	pub(crate) owner: Option<String>,
	/// The function's path, without its instance's arguments.
	pub(crate) path: String,
	/// The crate that defines it.
	pub(crate) krate: String,
	/// Where it is defined, as `file:line:column`.
	pub(crate) span: String,
	pub(crate) kind: Kind,
	/// Whether each use with new type or const arguments compiles it again.
	pub(crate) generic: bool,
	/// Whether the crate compiling it defines it.
	pub(crate) local: bool,
	pub(crate) instances: u64,
	/// MIR basic blocks, summed over the instances.
	pub(crate) blocks: u64,
	/// MIR statements and terminators, summed over the instances: a proxy for the LLVM IR
	/// each emits and the CPU optimizing it costs.
	pub(crate) statements: u64,
}

/// What kind of function an item is.
#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Eq)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub(crate) enum Kind {
	Fn,
	/// An `async` body's state machine, its `poll`, with the largest instance's size.
	Async {
		state_bytes: u64,
	},
	/// Drop glue, or another shim rustc builds per type.
	Shim,
}

/// The calls at one place of one generic function.
#[derive(Serialize, Deserialize, Clone)]
pub(crate) struct Site {
	source: u64,
	unboxed_spawn: bool,
	/// The function's [`Item::key`].
	pub(crate) callee: String,
	/// Where the call is, as `file:line:column`.
	pub(crate) span: String,
	/// How many of the callee's instances the call compiles in the crate.
	pub(crate) instances: u64,
}

/// A boundary lint a library's function breaks.
#[derive(Serialize, Deserialize, Clone)]
pub(crate) struct Boundary {
	/// The function's [`Item::key`].
	pub(crate) owner: String,
	pub(crate) lint: BoundaryLint,
}

#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Eq, Hash)]
#[serde(rename_all = "snake_case")]
pub(crate) enum BoundaryLint {
	GenericBoundary,
	UnboxedAsyncBoundary,
}

/// Collect what the crate monomorphizes, as its codegen does.
pub(crate) fn collect(tcx: TyCtxt<'_>) -> Member {
	Member {
		id: tcx.stable_crate_id(LOCAL_CRATE).as_u64(),
		profile: std::env::var_os("CARGO_PRIMARY_PACKAGE").map(|_| profile(tcx)),
	}
}

/// The workspace wrapper also identifies unselected members whose generic bodies are
/// instantiated elsewhere. A member's sources can be outside the workspace directory.
#[derive(Serialize, Deserialize)]
pub(crate) struct Member {
	id: u64,
	profile: Option<Crate>,
}

fn profile(tcx: TyCtxt<'_>) -> Crate {
	let env = TypingEnv::fully_monomorphized();
	let partitions = tcx.collect_and_partition_mono_items(());
	// An inlined item is copied into each codegen unit that uses it, but optimized as one.
	let mut instances = HashSet::new();
	for unit in partitions.codegen_units {
		for item in unit.items().keys() {
			if let MonoItem::Fn(instance) = item {
				instances.insert(*instance);
			}
		}
	}
	let mut items: HashMap<String, Item> = HashMap::new();
	let mut sites: HashMap<(u64, String, String), HashSet<Instance<'_>>> = HashMap::new();
	for &instance in &instances {
		let (def_id, key) = subject(tcx, instance.def);
		let body = tcx.instance_mir(instance.def);
		let blocks = body.basic_blocks.len() as u64;
		let statements = body
			.basic_blocks
			.iter()
			.map(|block| block.statements.len() as u64 + 1)
			.sum::<u64>();
		let state_bytes = match (instance.def, tcx.coroutine_kind(def_id)) {
			(InstanceKind::Item(_), Some(kind)) if kind.is_async_desugaring() => {
				let ty = instance.instantiate_mir_and_normalize_erasing_regions(tcx, env, tcx.type_of(def_id));
				Some(
					tcx.layout_of(env.as_query_input(ty))
						.map_or(0, |layout| layout.size.bytes()),
				)
			}
			_ => None,
		};
		let item = items.entry(key.clone()).or_insert_with(|| Item {
			owner: matches!(instance.def, InstanceKind::Item(_)).then(|| hash(tcx, tcx.typeck_root_def_id(def_id))),
			path: path(tcx, instance.def, def_id),
			krate: tcx.crate_name(def_id.krate).to_string(),
			span: location(tcx, tcx.def_span(def_id)),
			kind: match (instance.def, state_bytes) {
				(InstanceKind::Item(_), Some(_)) => Kind::Async { state_bytes: 0 },
				(InstanceKind::Item(_), None) => Kind::Fn,
				_ => Kind::Shim,
			},
			generic: generic(tcx, instance.def),
			local: def_id.is_local(),
			key,
			instances: 0,
			blocks: 0,
			statements: 0,
		});
		item.instances += 1;
		item.blocks += blocks;
		item.statements += statements;
		if let (Kind::Async { state_bytes: max }, Some(bytes)) = (&mut item.kind, state_bytes) {
			*max = (*max).max(bytes);
		}
		// Only workspace code holds a call its author can change, wherever it compiles.
		if !matches!(instance.def, InstanceKind::Item(_)) {
			continue;
		}
		for block in body.basic_blocks.iter() {
			let terminator = block.terminator();
			let (TerminatorKind::Call { func, .. } | TerminatorKind::TailCall { func, .. }) = &terminator.kind else {
				continue;
			};
			let ty = instance.instantiate_mir_and_normalize_erasing_regions(
				tcx,
				env,
				ty::EarlyBinder::bind(tcx, func.ty(body, tcx)),
			);
			let ty::FnDef(callee, args) = *ty.kind() else {
				continue;
			};
			let Some(args) = args.no_bound_vars() else {
				continue;
			};
			if !matches!(tcx.def_kind(callee), DefKind::Fn | DefKind::AssocFn) {
				continue;
			}
			let Ok(Some(callee)) = Instance::try_resolve(tcx, env, callee, args) else {
				continue;
			};
			// An instance a dependency shares, or one this crate does not compile, costs nothing here.
			if !generic(tcx, callee.def) || !instances.contains(&callee) {
				continue;
			}
			let span = origin(terminator.source_info.span);
			if span.is_dummy() {
				continue;
			}
			let source = tcx.sess.source_map().lookup_source_file(span.lo()).cnum;
			let source = tcx.stable_crate_id(source).as_u64();
			let span = location(tcx, span);
			sites
				.entry((source, subject(tcx, callee.def).1, span))
				.or_default()
				.insert(callee);
		}
	}
	let mut items: Vec<Item> = items.into_values().collect();
	items.sort_by(|a, b| (&a.path, &a.key).cmp(&(&b.path, &b.key)));
	let mut sites: Vec<Site> = sites
		.into_iter()
		.map(|((source, callee, span), callees)| Site {
			source,
			unboxed_spawn: callees.iter().any(
				|i| matches!(i.def, InstanceKind::Item(id) if crate::rules::unboxed_spawn(tcx, id, i.args).is_some()),
			),
			callee,
			span,
			instances: callees.len() as u64,
		})
		.collect();
	sites.sort_by(|a, b| (&a.callee, &a.span, a.source).cmp(&(&b.callee, &b.span, b.source)));
	let types = tcx.crate_types();
	let library = types.iter().any(|t| matches!(t, CrateType::Rlib | CrateType::Dylib));
	let mut boundaries = Vec::new();
	for owner in tcx.hir_crate_items(()).definitions() {
		if !library || !matches!(tcx.def_kind(owner), DefKind::Fn | DefKind::AssocFn) {
			continue;
		}
		let Some(boundary) = crate::rules::boundary(tcx, owner) else {
			continue;
		};
		let owner = hash(tcx, owner.to_def_id());
		let lints = [
			(boundary.generic, BoundaryLint::GenericBoundary),
			(boundary.unboxed_async, BoundaryLint::UnboxedAsyncBoundary),
		];
		for (_, lint) in lints.into_iter().filter(|(breaks, _)| *breaks) {
			boundaries.push(Boundary {
				owner: owner.clone(),
				lint,
			});
		}
	}
	boundaries.sort_by(|a, b| a.owner.cmp(&b.owner));
	let bin = match types.contains(&CrateType::Executable) {
		true => " (bin)",
		false => "",
	};
	Crate {
		name: format!("{}{bin}", tcx.crate_name(LOCAL_CRATE)),
		items,
		sites,
		boundaries,
	}
}

/// What an instance's cost is charged to, and its key: a function's own definition, or for
/// drop glue, the dropped type's, which names what to change.
fn subject<'tcx>(tcx: TyCtxt<'tcx>, def: InstanceKind<'tcx>) -> (DefId, String) {
	let (def_id, suffix) = match def {
		InstanceKind::Item(def_id) => (def_id, ""),
		InstanceKind::Shim(ShimKind::DropGlue(_, Some(ty)) | ShimKind::AsyncDropGlueCtor(_, ty)) => {
			let dropped = match *ty.kind() {
				ty::Adt(adt, _) => adt.did(),
				ty::Closure(def_id, _) | ty::Coroutine(def_id, _) | ty::CoroutineClosure(def_id, _) => def_id,
				_ => def.def_id(),
			};
			(dropped, ":drop")
		}
		_ => (def.def_id(), ":shim"),
	};
	(def_id, format!("{}{suffix}", hash(tcx, def_id)))
}

/// A definition's name in every crate.
fn hash(tcx: TyCtxt<'_>, def_id: DefId) -> String {
	tcx.def_path_hash(def_id).0.to_hex()
}

/// The path of what an instance is charged to, by its defining crate's name, apart from any
/// re-export the compiling crate sees, and what kind of shim it is, if one.
fn path<'tcx>(tcx: TyCtxt<'tcx>, def: InstanceKind<'tcx>, def_id: DefId) -> String {
	let path = with_resolve_crate_name!(with_no_visible_paths!(with_no_trimmed_paths!(tcx.def_path_str(def_id))));
	match def {
		InstanceKind::Item(_) => path,
		InstanceKind::Shim(ShimKind::DropGlue(..) | ShimKind::AsyncDropGlueCtor(..)) => format!("{path} (drop glue)"),
		_ => format!("{path} (shim)"),
	}
}

/// Whether each new set of type or const arguments compiles the function again. Every shim's
/// does: drop glue, for one, is per type.
fn generic(tcx: TyCtxt<'_>, def: InstanceKind<'_>) -> bool {
	match def {
		InstanceKind::Item(def_id) => tcx.generics_of(def_id).requires_monomorphization(tcx),
		_ => true,
	}
}

fn origin(span: Span) -> Span {
	span.ctxt().outer_expn().expansion_cause().unwrap_or(span)
}

/// Where `span` is, as `file:line:column`, at the macro call it came from, if any. The
/// column counts a tab as 4, which rustc reads from the file's source, so a dependency's file,
/// imported without it, is loaded first.
fn location(tcx: TyCtxt<'_>, span: Span) -> String {
	let span = origin(span);
	let map = tcx.sess.source_map();
	map.ensure_source_file_source_present(&map.lookup_source_file(span.lo()));
	let pos = map.lookup_char_pos(span.lo());
	format!(
		"{}:{}:{}",
		pos.file.name.prefer_local_unconditionally(),
		pos.line,
		pos.col_display + 1
	)
}

/// Every profiled crate's items, ranked.
#[derive(Serialize)]
pub(crate) struct Report {
	/// What each profiled crate compiles, most statements first.
	pub(crate) crates: Vec<CrateTotal>,
	/// What each defining crate's generic functions cost the profiled crates, most first.
	pub(crate) defining: Vec<Total>,
	/// Generic functions and every async body, most statements first.
	pub(crate) functions: Vec<Function>,
}

/// A profiled crate's totals.
#[derive(Serialize)]
pub(crate) struct CrateTotal {
	pub(crate) name: String,
	pub(crate) instances: u64,
	pub(crate) statements: u64,
	/// Of those, the generic functions' and async bodies'.
	pub(crate) generic_statements: u64,
}

/// A crate's share of some instances.
#[derive(Serialize, Clone)]
pub(crate) struct Total {
	#[serde(rename = "crate")]
	pub(crate) krate: String,
	pub(crate) instances: u64,
	pub(crate) statements: u64,
}

/// One function's instances across the profiled crates.
#[derive(Serialize)]
pub(crate) struct Function {
	pub(crate) path: String,
	#[serde(rename = "crate")]
	pub(crate) krate: String,
	pub(crate) span: String,
	#[serde(flatten)]
	pub(crate) kind: Kind,
	pub(crate) instances: u64,
	pub(crate) blocks: u64,
	pub(crate) statements: u64,
	/// The profiled crates that compile it, most statements first.
	pub(crate) instantiated_by: Vec<Total>,
	/// Its calls in workspace code, most instances first.
	pub(crate) sites: Vec<At>,
	/// The `rust_lite` lint whose fix removes the cost, where one applies.
	#[serde(skip_serializing_if = "Option::is_none")]
	pub(crate) hint: Option<&'static str>,
	#[serde(skip)]
	owner: Option<String>,
	/// Whether a crate other than its own compiles it.
	#[serde(skip)]
	crosses: bool,
}

/// The calls at one place, in every profiled crate.
#[derive(Serialize)]
pub(crate) struct At {
	pub(crate) span: String,
	pub(crate) instances: u64,
}

impl Report {
	pub(crate) fn new(members: &[Member]) -> Self {
		let workspace: HashSet<_> = members.iter().map(|m| m.id).collect();
		let crates = members.iter().filter_map(|m| m.profile.as_ref());
		let mut totals = Vec::new();
		let mut defining: BTreeMap<&str, Total> = BTreeMap::new();
		let mut functions: BTreeMap<&str, Function> = BTreeMap::new();
		for krate in crates.clone() {
			let mut total = CrateTotal {
				name: krate.name.clone(),
				instances: 0,
				statements: 0,
				generic_statements: 0,
			};
			for item in &krate.items {
				total.instances += item.instances;
				total.statements += item.statements;
				if !item.generic && !matches!(item.kind, Kind::Async { .. }) {
					continue;
				}
				total.generic_statements += item.statements;
				let defined = defining.entry(&item.krate).or_insert_with(|| Total {
					krate: item.krate.clone(),
					instances: 0,
					statements: 0,
				});
				defined.instances += item.instances;
				defined.statements += item.statements;
				let function = functions.entry(&item.key).or_insert_with(|| Function {
					path: item.path.clone(),
					krate: item.krate.clone(),
					span: item.span.clone(),
					kind: item.kind,
					instances: 0,
					blocks: 0,
					statements: 0,
					instantiated_by: Vec::new(),
					sites: Vec::new(),
					hint: None,
					owner: item.owner.clone(),
					crosses: false,
				});
				function.crosses |= !item.local;
				function.instances += item.instances;
				function.blocks += item.blocks;
				function.statements += item.statements;
				if let (Kind::Async { state_bytes: max }, Kind::Async { state_bytes }) = (&mut function.kind, item.kind)
				{
					*max = (*max).max(state_bytes);
				}
				function.instantiated_by.push(Total {
					krate: krate.name.clone(),
					instances: item.instances,
					statements: item.statements,
				});
			}
			totals.push(total);
		}
		let mut sites: HashMap<(&str, &str), u64> = HashMap::new();
		for site in crates
			.clone()
			.flat_map(|c| &c.sites)
			.filter(|s| workspace.contains(&s.source))
		{
			if site.unboxed_spawn
				&& let Some(f) = functions.get_mut(site.callee.as_str())
			{
				f.hint = Some("unboxed_spawn");
			}
			*sites.entry((&site.callee, &site.span)).or_default() += site.instances;
		}
		for ((callee, span), instances) in sites {
			if let Some(function) = functions.get_mut(callee) {
				function.sites.push(At {
					span: span.to_owned(),
					instances,
				});
			}
		}
		let boundaries: HashSet<(&str, BoundaryLint)> = crates
			.flat_map(|c| &c.boundaries)
			.map(|b| (b.owner.as_str(), b.lint))
			.collect();
		let mut functions: Vec<Function> = functions.into_values().collect();
		for function in &mut functions {
			function
				.instantiated_by
				.sort_by(|a, b| b.statements.cmp(&a.statements).then(a.krate.cmp(&b.krate)));
			function
				.sites
				.sort_by(|a, b| b.instances.cmp(&a.instances).then(a.span.cmp(&b.span)));
			function.hint = function.hint.or_else(|| hint(function, &boundaries));
		}
		functions.sort_by(|a, b| b.statements.cmp(&a.statements).then(a.path.cmp(&b.path)));
		totals.sort_by(|a, b| b.statements.cmp(&a.statements).then(a.name.cmp(&b.name)));
		let mut defining: Vec<Total> = defining.into_values().collect();
		defining.sort_by(|a, b| b.statements.cmp(&a.statements).then(a.krate.cmp(&b.krate)));
		Report {
			crates: totals,
			defining,
			functions,
		}
	}

	/// The report as ranked tables, each its top rows.
	pub(crate) fn text(&self) -> String {
		let mut out = String::new();
		let _ = writeln!(out, "# profiled crates: statements (generic and async), instances");
		for c in self.crates.iter().take(TOP) {
			let _ = writeln!(
				out,
				"{} ({}) {} {}",
				c.statements, c.generic_statements, c.instances, c.name
			);
		}
		let _ = writeln!(
			out,
			"\n# defining crates of generic and async code: statements, instances"
		);
		for d in self.defining.iter().take(TOP) {
			let _ = writeln!(out, "{} {} {}", d.statements, d.instances, d.krate);
		}
		let _ = writeln!(out, "\n# generic functions: statements, instances, path, defined at");
		let generic = self.functions.iter().filter(|f| !matches!(f.kind, Kind::Async { .. }));
		for f in generic.take(TOP) {
			function(&mut out, f, None);
		}
		let _ = writeln!(
			out,
			"\n# async state machines: statements, instances, largest state, path, defined at"
		);
		let async_bodies = self.functions.iter().filter_map(|f| match f.kind {
			Kind::Async { state_bytes } => Some((f, state_bytes)),
			Kind::Fn | Kind::Shim => None,
		});
		for (f, bytes) in async_bodies.take(TOP) {
			function(&mut out, f, Some(bytes));
		}
		out
	}
}

/// A function's row, its instantiating crates, and its top call sites.
fn function(out: &mut String, f: &Function, state_bytes: Option<u64>) {
	let bytes = state_bytes.map(|b| format!(" {b}B")).unwrap_or_default();
	let _ = write!(out, "{} {}{bytes} {} {}", f.statements, f.instances, f.path, f.span);
	if let Some(hint) = f.hint {
		let _ = write!(out, " [rust_lite::{hint}]");
	}
	let _ = writeln!(out);
	let by: Vec<String> = f
		.instantiated_by
		.iter()
		.take(3)
		.map(|t| format!("{} ({})", t.krate, t.instances))
		.collect();
	let _ = writeln!(out, "  in {}", by.join(", "));
	for site in f.sites.iter().take(3) {
		let _ = writeln!(out, "  at {} ({})", site.span, site.instances);
	}
}

/// A boundary lint the defining library found for a function another crate instantiates.
fn hint(f: &Function, boundaries: &HashSet<(&str, BoundaryLint)>) -> Option<&'static str> {
	let lint = match f.kind {
		Kind::Fn => BoundaryLint::GenericBoundary,
		Kind::Async { .. } => BoundaryLint::UnboxedAsyncBoundary,
		Kind::Shim => return None,
	};
	let owner = f.owner.as_deref()?;
	(f.crosses && boundaries.contains(&(owner, lint))).then_some(match lint {
		BoundaryLint::GenericBoundary => "generic_boundary",
		BoundaryLint::UnboxedAsyncBoundary => "unboxed_async_boundary",
	})
}
