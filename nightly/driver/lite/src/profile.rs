//! `--profile`: what each selected crate monomorphizes, as rustc collects it for codegen, and
//! the ranked report the CLI builds from every crate's.
//!
//! A crate's compile reports its items as one note, which cargo replays while the crate is
//! fresh, so a repeated run profiles without compiling again.

use std::collections::{BTreeMap, HashMap, HashSet};
use std::fmt::Write as _;
use std::path::Path;

use rustc_hir::def::DefKind;
use rustc_hir::def_id::{DefId, LOCAL_CRATE};
use rustc_middle::mir::TerminatorKind;
use rustc_middle::mono::MonoItem;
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
	/// The crate's own calls of a generic function, by where they are.
	pub(crate) sites: Vec<Site>,
}

/// A function's instances in one crate.
#[derive(Serialize, Deserialize, Clone)]
pub(crate) struct Item {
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
	/// Whether it, or the function whose body holds it, is `pub`.
	pub(crate) public: bool,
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
}

/// A crate's calls at one place of one generic function.
#[derive(Serialize, Deserialize, Clone)]
pub(crate) struct Site {
	/// The function's path, as its [`Item`] names it.
	pub(crate) callee: String,
	/// Where the call is, as `file:line:column`.
	pub(crate) span: String,
	/// How many of the callee's instances the call compiles.
	pub(crate) instances: u64,
}

/// Collect what the crate monomorphizes, as its codegen would.
pub(crate) fn collect(tcx: TyCtxt<'_>) -> Crate {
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
	let mut items: HashMap<DefId, Item> = HashMap::new();
	let mut sites: HashMap<(String, String), u64> = HashMap::new();
	// The order of a hash set is the process's: sort so a crate's note is the same each compile.
	let mut instances: Vec<_> = instances.into_iter().collect();
	instances.sort_by_cached_key(|instance| instance.to_string());
	for instance in instances {
		let def_id = instance.def_id();
		let body = tcx.instance_mir(instance.def);
		let blocks = body.basic_blocks.len() as u64;
		let statements = body
			.basic_blocks
			.iter()
			.map(|block| block.statements.len() as u64 + 1)
			.sum::<u64>();
		let state_bytes = match tcx.coroutine_kind(def_id) {
			Some(kind) if kind.is_async_desugaring() => {
				let ty = instance.instantiate_mir_and_normalize_erasing_regions(tcx, env, tcx.type_of(def_id));
				Some(
					tcx.layout_of(env.as_query_input(ty))
						.map_or(0, |layout| layout.size.bytes()),
				)
			}
			_ => None,
		};
		let item = items.entry(def_id).or_insert_with(|| Item {
			path: path(tcx, instance.def),
			krate: tcx.crate_name(def_id.krate).to_string(),
			span: location(tcx, tcx.def_span(def_id)),
			kind: match state_bytes {
				Some(_) => Kind::Async { state_bytes: 0 },
				None => Kind::Fn,
			},
			generic: generic(tcx, instance.def),
			local: def_id.is_local(),
			public: matches!(instance.def, InstanceKind::Item(_))
				&& tcx.visibility(tcx.typeck_root_def_id(def_id)).is_public(),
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
		// Only this crate's own code holds a call its author can change.
		if !def_id.is_local() {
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
			if !generic(tcx, callee.def) {
				continue;
			}
			let span = location(tcx, terminator.source_info.span);
			*sites.entry((path(tcx, callee.def), span)).or_default() += 1;
		}
	}
	let mut items: Vec<Item> = items.into_values().collect();
	items.sort_by(|a, b| (&a.path, &a.span).cmp(&(&b.path, &b.span)));
	let mut sites: Vec<Site> = sites
		.into_iter()
		.map(|((callee, span), instances)| Site {
			callee,
			span,
			instances,
		})
		.collect();
	sites.sort_by(|a, b| (&a.callee, &a.span).cmp(&(&b.callee, &b.span)));
	let bin = match tcx.crate_types().contains(&CrateType::Executable) {
		true => " (bin)",
		false => "",
	};
	Crate {
		name: format!("{}{bin}", tcx.crate_name(LOCAL_CRATE)),
		items,
		sites,
	}
}

/// A function's path, or for a shim, such as drop glue, the shim's kind and its function's.
fn path(tcx: TyCtxt<'_>, def: InstanceKind<'_>) -> String {
	let path = tcx.def_path_str(def.def_id());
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

/// Where `span` is, as `file:line:column`, at the macro call it came from, if any.
fn location(tcx: TyCtxt<'_>, span: Span) -> String {
	let span = span.ctxt().outer_expn().expansion_cause().unwrap_or(span);
	let pos = tcx.sess.source_map().lookup_char_pos(span.lo());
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
	/// The profiled crates' calls of it, most instances first.
	pub(crate) sites: Vec<Site>,
	/// The `rust_lite` lint whose fix removes the cost, where one applies.
	#[serde(skip_serializing_if = "Option::is_none")]
	pub(crate) hint: Option<&'static str>,
	/// Whether a crate other than its own compiles it.
	#[serde(skip)]
	crosses: bool,
	/// Whether it, or the function whose body holds it, is `pub`.
	#[serde(skip)]
	public: bool,
}

impl Report {
	pub(crate) fn new(crates: &[Crate]) -> Self {
		let mut totals = Vec::new();
		let mut defining: BTreeMap<&str, Total> = BTreeMap::new();
		let mut functions: BTreeMap<(&str, &str, &str), Function> = BTreeMap::new();
		for krate in crates {
			let mut total = CrateTotal {
				name: krate.name.clone(),
				instances: 0,
				statements: 0,
				generic_statements: 0,
			};
			for item in &krate.items {
				total.instances += item.instances;
				total.statements += item.statements;
				let async_body = matches!(item.kind, Kind::Async { .. });
				if !item.generic && !async_body {
					continue;
				}
				total.generic_statements += item.statements;
				let share = Total {
					krate: krate.name.clone(),
					instances: item.instances,
					statements: item.statements,
				};
				let defined = defining.entry(&item.krate).or_insert_with(|| Total {
					krate: item.krate.clone(),
					instances: 0,
					statements: 0,
				});
				defined.instances += item.instances;
				defined.statements += item.statements;
				let function = functions
					.entry((&item.path, &item.krate, &item.span))
					.or_insert_with(|| Function {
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
						crosses: false,
						public: item.public,
					});
				function.crosses |= !item.local;
				function.instances += item.instances;
				function.blocks += item.blocks;
				function.statements += item.statements;
				if let (Kind::Async { state_bytes: max }, Kind::Async { state_bytes }) = (&mut function.kind, item.kind)
				{
					*max = (*max).max(state_bytes);
				}
				function.instantiated_by.push(share);
			}
			totals.push(total);
		}
		let mut functions: Vec<Function> = functions.into_values().collect();
		let by_path: HashMap<&str, Vec<usize>> =
			functions.iter().enumerate().fold(HashMap::new(), |mut map, (i, f)| {
				map.entry(f.path.as_str()).or_insert_with(Vec::new).push(i);
				map
			});
		let mut sites: Vec<(usize, Site)> = Vec::new();
		for krate in crates {
			for site in &krate.sites {
				// A path names one function, but two crates of one name may each define one.
				for &i in by_path.get(site.callee.as_str()).into_iter().flatten() {
					sites.push((i, site.clone()));
				}
			}
		}
		for (i, site) in sites {
			functions[i].sites.push(site);
		}
		for function in &mut functions {
			function
				.instantiated_by
				.sort_by(|a, b| b.statements.cmp(&a.statements).then(a.krate.cmp(&b.krate)));
			function
				.sites
				.sort_by(|a, b| b.instances.cmp(&a.instances).then(a.span.cmp(&b.span)));
			function.hint = hint(function);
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
		let generic = self.functions.iter().filter(|f| f.kind == Kind::Fn);
		for f in generic.take(TOP) {
			function(&mut out, f, None);
		}
		let _ = writeln!(
			out,
			"\n# async state machines: statements, instances, largest state, path, defined at"
		);
		let async_bodies = self.functions.iter().filter_map(|f| match f.kind {
			Kind::Async { state_bytes } => Some((f, state_bytes)),
			Kind::Fn => None,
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

/// The lint whose fix removes `f`'s cost: a `pub` workspace function another crate
/// instantiates is a boundary, as is tokio's task machinery. Rustc names a workspace crate's source by a
/// path relative to the workspace, and a dependency's or the sysroot's by an absolute one.
fn hint(f: &Function) -> Option<&'static str> {
	if f.krate == "tokio" && (f.path.contains("::task::") || f.path.contains("spawn")) {
		return Some("unboxed_spawn");
	}
	let workspace = Path::new(f.span.rsplitn(3, ':').last().unwrap_or_default()).is_relative();
	let crosses = f.crosses && f.public && workspace;
	match (crosses, f.kind) {
		(false, _) => None,
		(true, Kind::Async { .. }) => Some("unboxed_async_boundary"),
		(true, Kind::Fn) => Some("generic_boundary"),
	}
}
