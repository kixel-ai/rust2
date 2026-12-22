//! The `rust_pure` lints, the levels the source gives them, and the sites it accepts.
use rustc_attr_ir::find_attr;
use rustc_data_structures::fx::{FxHashMap, FxHashSet, FxIndexMap};
use rustc_errors::{Diag, DiagCtxtHandle, Diagnostic, Level as Severity};
use rustc_hir::HirId;
use rustc_lint::{Level, Lint, LintId, LintStore, declare_tool_lint};
use rustc_lint_defs::StableLintExpectationId;
use rustc_middle::lint::{LevelSpec, LintExpectation, LintLevelSource, StableLevelSpec, emit_lint_base};
use rustc_middle::mir::{self, ConstOperand, SourceInfo, SourceScope, VarDebugInfo, VarDebugInfoContents};
use rustc_middle::ty::TyCtxt;
use rustc_span::{Span, Symbol, def_id::LocalDefId};
use std::sync::OnceLock;

declare_tool_lint! {
	/// An index that may be out of bounds.
	pub rust_pure::BOUNDS, Deny, "an index that may be out of bounds", report_in_external_macro: true
}
declare_tool_lint! {
	/// A slice or string range that may not fit.
	pub rust_pure::SLICE, Deny, "a slice range that may not fit", report_in_external_macro: true
}
declare_tool_lint! {
	/// Checked arithmetic that may overflow.
	pub rust_pure::OVERFLOW, Deny, "arithmetic that may overflow", report_in_external_macro: true
}
declare_tool_lint! {
	/// A division or remainder whose divisor may be zero.
	pub rust_pure::DIVISION, Deny, "a division that may be by zero", report_in_external_macro: true
}
declare_tool_lint! {
	/// An `unwrap` or `expect` that may fail.
	pub rust_pure::UNWRAP, Deny, "an unwrap that may fail", report_in_external_macro: true
}
declare_tool_lint! {
	/// A `panic!`, a failed assertion, or a library function's own panic.
	pub rust_pure::EXPLICIT, Deny, "an explicit panic", report_in_external_macro: true
}
declare_tool_lint! {
	/// A growing collection whose capacity may overflow.
	pub rust_pure::CAPACITY, Deny, "a capacity that may overflow", report_in_external_macro: true
}
declare_tool_lint! {
	/// A call the driver cannot follow, such as one through `dyn`, a function pointer or an import.
	pub rust_pure::UNPROVEN, Deny, "a call that cannot be followed", report_in_external_macro: true
}
// Never reported. rustc must know the names that the audits of the other checks use.
declare_tool_lint! { pub rust_pure::IMPURE, Allow, "an audited host call" }
declare_tool_lint! { pub rust_pure::ALLOC, Allow, "an audited allocation" }
declare_tool_lint! { pub rust_pure::LOCK, Allow, "an audited lock" }
declare_tool_lint! { pub rust_pure::LINEAR, Allow, "an audited linear consumer" }

/// The group of every kind of panic.
pub(crate) const GROUP: &str = "rust_pure::panic";

/// One kind of panic, each its own lint.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub(crate) enum Kind {
	Bounds,
	Slice,
	Overflow,
	Division,
	Unwrap,
	Explicit,
	Capacity,
	Unproven,
}

impl Kind {
	pub(crate) const ALL: [Self; 8] = [
		Self::Bounds,
		Self::Slice,
		Self::Overflow,
		Self::Division,
		Self::Unwrap,
		Self::Explicit,
		Self::Capacity,
		Self::Unproven,
	];

	pub(crate) fn lint(self) -> &'static Lint {
		match self {
			Self::Bounds => BOUNDS,
			Self::Slice => SLICE,
			Self::Overflow => OVERFLOW,
			Self::Division => DIVISION,
			Self::Unwrap => UNWRAP,
			Self::Explicit => EXPLICIT,
			Self::Capacity => CAPACITY,
			Self::Unproven => UNPROVEN,
		}
	}

	/// The lint's name without its tool.
	pub(crate) fn name(self) -> &'static str {
		match self {
			Self::Bounds => "bounds",
			Self::Slice => "slice",
			Self::Overflow => "overflow",
			Self::Division => "division",
			Self::Unwrap => "unwrap",
			Self::Explicit => "explicit",
			Self::Capacity => "capacity",
			Self::Unproven => "unproven",
		}
	}

	pub(crate) fn named(name: &str) -> Option<Self> {
		Self::ALL.into_iter().find(|kind| kind.name() == name)
	}

	/// The kind of the panic entry point at `path`.
	pub(crate) fn of(path: &str) -> Self {
		if path.contains("panic_bounds_check") {
			Self::Bounds
		} else if path.contains("capacity_overflow") {
			Self::Capacity
		} else if path.contains("_by_zero") {
			Self::Division
		} else if path.contains("overflow") {
			Self::Overflow
		} else if path.contains("index_fail") || path.contains("slice_") && path.contains("_fail") {
			Self::Slice
		} else if path.contains("unwrap_failed") || path.contains("expect_failed") {
			Self::Unwrap
		} else {
			Self::Explicit
		}
	}

	pub(crate) fn problem(self) -> &'static str {
		match self {
			Self::Bounds => "an index may be out of bounds",
			Self::Slice => "a slice range may not fit",
			Self::Overflow => "arithmetic may overflow",
			Self::Division => "a divisor may be zero",
			Self::Unwrap => "an unwrap may fail",
			Self::Explicit => "an explicit panic may be reached",
			Self::Capacity => "a capacity may overflow",
			Self::Unproven => "the driver cannot follow this",
		}
	}

	pub(crate) fn fix(self) -> Option<&'static str> {
		Some(match self {
			Self::Bounds => "use `get`",
			Self::Slice => "use `get` with the range, or `split_at_checked`",
			Self::Overflow => "use `checked_add` or its like, or the `wrapping_` or `saturating_` form",
			Self::Division => "use `checked_div` or `checked_rem`, or a `NonZero` divisor",
			Self::Unwrap => "return the error with `?`, or match it",
			Self::Capacity => "use `try_reserve` first",
			Self::Explicit | Self::Unproven => return None,
		})
	}
}

/// A set of kinds.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub(crate) struct Kinds(u8);

impl Kinds {
	pub(crate) const NONE: Self = Self(0);
	pub(crate) const ALL: Self = Self(u8::MAX);

	pub(crate) fn contains(self, kind: Kind) -> bool {
		self.0 & (1 << kind as u8) != 0
	}

	/// Add `kind`, returning whether it is new.
	pub(crate) fn insert(&mut self, kind: Kind) -> bool {
		let before = self.0;
		self.0 |= 1 << kind as u8;
		self.0 != before
	}

	pub(crate) fn union(self, other: Self) -> Self {
		Self(self.0 | other.0)
	}

	pub(crate) fn without(self, other: Self) -> Self {
		Self(self.0 & !other.0)
	}

	pub(crate) fn is_empty(self) -> bool {
		self.0 == 0
	}

	pub(crate) fn iter(self) -> impl Iterator<Item = Kind> {
		Kind::ALL.into_iter().filter(move |&kind| self.contains(kind))
	}
}

impl FromIterator<Kind> for Kinds {
	fn from_iter<I: IntoIterator<Item = Kind>>(kinds: I) -> Self {
		let mut set = Self::default();
		kinds.into_iter().for_each(|kind| {
			set.insert(kind);
		});
		set
	}
}

/// Make the lints known to rustc, which then resolves their levels.
pub(crate) fn register(store: &mut LintStore) {
	let kinds = Kind::ALL.map(Kind::lint);
	store.register_lints(&kinds);
	store.register_lints(&[IMPURE, ALLOC, LOCK, LINEAR]);
	store.register_group(true, GROUP, None, kinds.map(LintId::of).to_vec());
}

/// The level the source sets for each kind at one node, before any `--cap-lints`.
#[derive(Clone, Copy)]
pub(crate) struct Levels([Option<StableLevelSpec>; Kind::ALL.len()]);

impl Levels {
	pub(crate) fn at(tcx: TyCtxt<'_>, node: HirId) -> Self {
		let mut levels = Self([None; Kind::ALL.len()]);
		for id in std::iter::once(node).chain(tcx.hir_parent_id_iter(node)) {
			if let Some(specs) = tcx.shallow_lint_levels_on(id.owner).specs.get(&id.local_id) {
				for kind in Kind::ALL {
					let level = &mut levels.0[kind as usize];
					*level = level.or_else(|| specs.get(&LintId::of(kind.lint())).copied());
				}
			}
		}
		levels
	}

	pub(crate) fn get(&self, kind: Kind) -> Option<StableLevelSpec> {
		self.0[kind as usize]
	}

	fn filter(&self, keep: impl Fn(Level) -> bool) -> Kinds {
		let set = |kind: &Kind| self.get(*kind).is_some_and(|spec| keep(spec.level()));
		Kind::ALL.into_iter().filter(set).collect()
	}

	/// The kinds the code may do, which its callers trust it with.
	pub(crate) fn accepted(&self) -> Kinds {
		self.filter(|level| matches!(level, Level::Allow | Level::Expect))
	}

	/// The kinds the code promises not to do, reporting any itself.
	pub(crate) fn promised(&self) -> Kinds {
		self.filter(|level| matches!(level, Level::Deny | Level::Forbid))
	}

	/// The kinds with a level of their own.
	pub(crate) fn set(&self) -> Kinds {
		self.filter(|_| true)
	}
}

fn ours(specs: &FxIndexMap<LintId, StableLevelSpec>, keep: impl Fn(Level) -> bool) -> bool {
	let set = |kind: Kind| {
		specs
			.get(&LintId::of(kind.lint()))
			.is_some_and(|spec| keep(spec.level()))
	};
	Kind::ALL.into_iter().any(set)
}

/// Whether the source asks for `id`, or any code in it, to be checked.
pub(crate) fn asked(tcx: TyCtxt<'_>, id: LocalDefId) -> bool {
	let node = tcx.local_def_id_to_hir_id(id);
	let asks = |level| level != Level::Allow;
	let mut within = tcx.shallow_lint_levels_on(node.owner).specs.iter();
	!Levels::at(tcx, node).filter(asks).is_empty() || within.any(|(_, specs)| ours(specs, asks))
}

/// Refuse a level from a flag, which can give no reason.
pub(crate) fn validate(tcx: TyCtxt<'_>) {
	for (name, _) in &tcx.sess.opts.lint_opts {
		if name.starts_with("rust_pure::") {
			tcx.dcx()
				.err(format!("rust2-pure: set the level of {name} in the source, not a flag"));
		}
	}
}

fn expectations(tcx: TyCtxt<'_>, tool: bool) -> Vec<(StableLintExpectationId, LintExpectation)> {
	let owners = tcx.hir_crate_items(()).owners();
	owners
		.flat_map(|owner| tcx.shallow_lint_levels_on(owner).expectations.iter().cloned())
		.filter(|(_, expected)| expected.lint_tool.is_some_and(|tool| tool.as_str() == "rust_pure") == tool)
		.collect()
}

/// Fail each `expect` of a panic that nothing in `fulfilled` matched.
pub(crate) fn unfulfilled(tcx: TyCtxt<'_>, mut fulfilled: FxHashSet<StableLintExpectationId>) {
	// An attribute on a `let` is on both the statement and what it declares.
	let attribute = |id: &StableLintExpectationId| {
		let checks = find_attr!(tcx, id.hir_id, LintCheck(checks) => checks).expect("an expectation has a level");
		(checks[id.lint_index as usize].attr_id.attr_id, id.lint_index)
	};
	let expectations = expectations(tcx, true);
	for (id, _) in &expectations {
		// Calling a declaration outside the sysroot is always unproven.
		if tcx.is_foreign_item(id.hir_id.owner) {
			let spec = Levels::at(tcx, id.hir_id).get(Kind::Unproven);
			fulfilled.extend(spec.and_then(|spec| spec.lint_id()));
		}
	}
	let mut seen: FxHashSet<_> = fulfilled.iter().map(attribute).collect();
	for (id, expected) in expectations {
		if seen.insert(attribute(&id)) {
			let mut err = tcx
				.dcx()
				.struct_span_err(expected.emission_span, "rust2-pure: this expectation is unfulfilled");
			if let Some(reason) = expected.reason {
				err.note(reason.to_string());
			}
			err.is_lint("unfulfilled_lint_expectations".into(), false, None);
			err.emit();
		}
	}
}

/// What a site that may panic reports.
pub(crate) struct Report {
	pub text: String,
	pub notes: Vec<String>,
	pub help: Option<&'static str>,
}

impl<'a> Diagnostic<'a> for Report {
	fn into_diag(self, dcx: DiagCtxtHandle<'a>, level: Severity) -> Diag<'a> {
		let mut diag = Diag::new(dcx, level, self.text);
		for note in self.notes {
			diag.note(note);
		}
		if let Some(help) = self.help {
			diag.help(help);
		}
		diag
	}
}

/// Report `kind` at the level its source set, which `--cap-lints` cannot lower, or else as an error.
pub(crate) fn emit(tcx: TyCtxt<'_>, kind: Kind, spec: Option<StableLevelSpec>, span: Span, report: Report) {
	let spec = spec.unwrap_or_else(|| LevelSpec::new(Level::Deny, None, LintLevelSource::Default));
	emit_lint_base(tcx.sess, kind.lint(), spec, Some(span.into()), report);
}

// rustc strips lint levels from metadata. Accepted sites cross crates in the body they are in,
// as debug info under a name no variable can have, so that a compile cache restores them with it.
const MARK: &str = "rust_pure::accepted ";

type Provider = for<'tcx> fn(TyCtxt<'tcx>, LocalDefId) -> &'tcx mir::Body<'tcx>;
static ORIGINAL: OnceLock<Provider> = OnceLock::new();

pub(crate) fn install(providers: &mut rustc_middle::util::Providers) {
	let q = &mut providers.queries;
	// rustc only warns of an unfulfilled `expect`, and of every one where nothing was checked.
	q.lint_expectations = |tcx, ()| expectations(tcx, false);
	ORIGINAL.set(q.optimized_mir).expect("one compiler per crate");
	q.optimized_mir = |tcx, id| {
		let body = ORIGINAL.get().unwrap()(tcx, id);
		static ANY: OnceLock<bool> = OnceLock::new();
		if !ANY.get_or_init(|| {
			let mut owners = tcx.hir_crate_items(()).owners();
			owners.any(|owner| {
				let mut specs = tcx.shallow_lint_levels_on(owner).specs.iter();
				specs.any(|(_, specs)| ours(specs, |level| matches!(level, Level::Allow | Level::Expect)))
			})
		}) {
			return body;
		}
		let mut nodes = FxHashMap::default();
		let mut accepted = |scope: SourceScope| {
			let node = scope.lint_root(&body.source_scopes)?;
			Some(nodes.entry(node).or_insert_with(|| reasons(tcx, node)).clone())
		};
		let mut marks = Vec::new();
		for (scope, data) in body.source_scopes.iter_enumerated() {
			let here = accepted(scope).unwrap_or_default();
			let outer = data.parent_scope.and_then(&mut accepted).unwrap_or_default();
			if here != outer {
				let list = serde_json::to_string(&here).expect("strings serialize");
				marks.push(VarDebugInfo {
					name: Symbol::intern(&format!("{MARK}{list}")),
					source_info: SourceInfo { span: data.span, scope },
					composite: None,
					value: VarDebugInfoContents::Const(ConstOperand {
						span: data.span,
						user_ty: None,
						const_: mir::Const::zero_sized(tcx.types.unit),
					}),
					argument_index: None,
				});
			}
		}
		if marks.is_empty() {
			return body;
		}
		let mut body = body.clone();
		body.var_debug_info.extend(marks);
		tcx.arena.alloc(body)
	};
}

fn reasons(tcx: TyCtxt<'_>, node: HirId) -> Vec<(String, String)> {
	let levels = Levels::at(tcx, node);
	let accepted = levels.accepted().iter();
	accepted
		.map(|kind| (kind.name().to_string(), reason(levels.get(kind)).to_string()))
		.collect()
}

/// The reason `spec` gives.
pub(crate) fn reason(spec: Option<StableLevelSpec>) -> Symbol {
	match spec.map(|spec| spec.src) {
		Some(LintLevelSource::Node {
			reason: Some(reason), ..
		}) => reason,
		_ => rustc_span::sym::empty,
	}
}

/// The kinds a dependency's body accepts in each scope that differs from its parent, with why.
pub(crate) type Marks = FxHashMap<SourceScope, FxHashMap<Kind, String>>;

pub(crate) fn marks(body: &mir::Body<'_>) -> Marks {
	let mark = |info: &VarDebugInfo<'_>| {
		let list: Vec<(String, String)> = serde_json::from_str(info.name.as_str().strip_prefix(MARK)?).ok()?;
		let kinds = list
			.into_iter()
			.filter_map(|(kind, reason)| Some((Kind::named(&kind)?, reason)));
		Some((info.source_info.scope, kinds.collect()))
	};
	body.var_debug_info.iter().filter_map(mark).collect()
}

/// The kinds accepted in `scope` of a dependency's body, with why.
pub(crate) fn marked<'a>(
	body: &mir::Body<'_>,
	marks: &'a Marks,
	scope: SourceScope,
) -> Option<&'a FxHashMap<Kind, String>> {
	std::iter::successors(Some(scope), |&scope| body.source_scopes[scope].parent_scope)
		.find_map(|scope| marks.get(&scope))
}
