//! The facts a check proves about an API's items, which the bindings call faster by, and why
//! each it could not prove fails: what the API lock names when a new export loses one.

use std::collections::{BTreeMap, BTreeSet};

use crate::SourceSpan;
use crate::ir::{Api, Function, Profile, Traits, function_key, type_key};

/// A fact about an item, as `api.json` holds it.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Fact {
	NoBlock,
	NoForeignCallback,
	TrivialDrop,
	LeafEq,
	LeafHash,
	SystemAllocator,
}

impl Fact {
	/// Its field in `api.json`.
	pub fn name(self) -> &'static str {
		match self {
			Self::NoBlock => "no_block",
			Self::NoForeignCallback => "no_foreign_callback",
			Self::TrivialDrop => "trivial_drop",
			Self::LeafEq => "leaf_eq",
			Self::LeafHash => "leaf_hash",
			Self::SystemAllocator => "system_allocator",
		}
	}

	/// The bindings whose generated code is faster with it.
	pub fn bindings(self) -> &'static [&'static str] {
		match self {
			Self::NoBlock => &["Kotlin", "Node", "Python"],
			Self::SystemAllocator => &["Node", "Python"],
			Self::NoForeignCallback | Self::TrivialDrop | Self::LeafEq | Self::LeafHash => &["Python"],
		}
	}
}

/// The key [`Fact::SystemAllocator`] is known by, which is the library's and no item's.
pub const LIBRARY: &str = "library";

/// Each item's proven facts, by the key the API lock knows it by.
pub type Proven = BTreeMap<String, BTreeSet<Fact>>;

/// What `api` proves of each item: an item it proves nothing of has an empty set.
pub fn proven(api: &Api) -> Proven {
	fn functions(proven: &mut Proven, functions: &[Function]) {
		for f in functions {
			let facts = [
				(Fact::NoBlock, f.no_block),
				(Fact::NoForeignCallback, f.no_foreign_callback),
			];
			proven.insert(function_key(f), held(&facts));
		}
	}
	fn held(facts: &[(Fact, bool)]) -> BTreeSet<Fact> {
		facts.iter().filter(|(_, held)| *held).map(|(fact, _)| *fact).collect()
	}
	let traits = |t: Traits, trivial_drop: bool| {
		held(&[
			(Fact::TrivialDrop, trivial_drop),
			(Fact::LeafEq, t.leaf_eq),
			(Fact::LeafHash, t.leaf_hash),
		])
	};
	let mut proven = Proven::new();
	proven.insert(LIBRARY.into(), held(&[(Fact::SystemAllocator, api.system_allocator)]));
	for r in &api.records {
		proven.insert(type_key(&r.shown), traits(r.traits, false));
		functions(&mut proven, &r.methods);
	}
	for e in &api.enums {
		proven.insert(type_key(&e.shown), traits(e.traits, false));
		functions(&mut proven, &e.methods);
	}
	for o in &api.objects {
		proven.insert(type_key(&o.shown), traits(o.traits, o.trivial_drop));
		functions(&mut proven, &o.methods);
	}
	functions(&mut proven, &api.functions);
	proven
}

/// Why each unproven fact fails: the first thing that broke its proof, reached by a chain of
/// calls the items' chains share. A staged API carries it, and `api.json` never does, as it
/// moves with any body.
#[derive(Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct Causes {
	steps: Vec<Step>,
	/// The first step of each item's unproven fact, by the item's key.
	items: BTreeMap<String, BTreeMap<Fact, usize>>,
}

/// One step of a chain: what a body does, and where.
#[derive(Clone, serde::Serialize, serde::Deserialize)]
pub struct Step {
	pub span: SourceSpan,
	/// What happens there, as `calls ...`.
	pub what: String,
	/// The step in the body it calls, if it is not what broke the proof.
	pub next: Option<usize>,
}

impl Causes {
	/// Add a step whose `next` is already added, giving its index.
	pub fn step(&mut self, step: Step) -> usize {
		assert!(
			step.next.is_none_or(|next| next < self.steps.len()),
			"a step follows its next"
		);
		self.steps.push(step);
		self.steps.len() - 1
	}

	/// Say that the chain from `step` broke the proof of `fact` for the item of `key`.
	pub fn item(&mut self, key: String, fact: Fact, step: usize) {
		self.items.entry(key).or_default().insert(fact, step);
	}

	/// The chain that broke the proof of `fact` for the item of `key`, from the item's own body.
	/// Empty where the check recorded none.
	pub fn chain(&self, key: &str, fact: Fact) -> Vec<&Step> {
		let first = self.items.get(key).and_then(|facts| facts.get(&fact)).copied();
		let mut chain = Vec::new();
		let mut at = first.and_then(|first| self.steps.get(first).map(|step| (first, step)));
		while let Some((index, step)) = at {
			chain.push(step);
			// A chain only goes back, so a malformed staged file cannot loop.
			let next = step.next.filter(|&next| next < index);
			at = next.and_then(|next| self.steps.get(next).map(|step| (next, step)));
		}
		chain
	}

	/// Every span it holds.
	pub fn spans_mut(&mut self) -> impl Iterator<Item = &mut SourceSpan> {
		self.steps.iter_mut().map(|step| &mut step.span)
	}
}

/// What one target's check proved, and why it could not prove the rest.
#[derive(Clone, serde::Serialize, serde::Deserialize)]
pub struct Proofs {
	pub proven: Proven,
	pub causes: Causes,
}

/// Whether two checks compiled the same code of one source, so a fact one proves and the
/// other does not was lost to an edit: the same profile and the settings that shape it. A
/// directory either check leaves out, as it shares it with another profile, tells nothing.
/// Nor are the cfgs compared, though they can select other code: a compiler release that adds
/// one would then turn the comparison off without a word.
pub fn same_profile(a: &Profile, b: &Profile) -> bool {
	let named = match (&a.dir, &b.dir) {
		(Some(a), Some(b)) => a == b,
		_ => true,
	};
	named
		&& (&a.root, &a.opt_level, a.debug_assertions, &a.panic)
			== (&b.root, &b.opt_level, b.debug_assertions, &b.panic)
}
