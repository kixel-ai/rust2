//! The API lock: the export's API checked against a baseline an earlier export wrote, so a
//! break of it fails the export once, in the API every binding is generated from, rather
//! than once per language.
//!
//! An item is known by its kind and Rust path, as the config names it. One the baseline has
//! that the export lacks, or has on fewer of the baseline's targets, is removed; one whose
//! signature, fields, or variants differ is changed; and one whose C name differs is renamed,
//! as an item added beside it makes it when their names clash, since a C caller of the old
//! name then calls the new item. A tuple's struct is known by its Rust spelling, and is
//! renamed the same way. An addition passes: a new item, method, trait impl, or a
//! variant of an enum another crate cannot match exhaustively.
//!
//! An item that keeps its API can still lose a fact its committed baseline proves, which only
//! slows its bindings: a loss, reported apart from the breaks.

use std::collections::{BTreeMap, BTreeSet};

use rust2_ir::SourceSpan;
use rust2_ir::facts::{self, Fact, Proofs};

use crate::ir::{Access, Api, Collection, Constant, Function, Literal, On, Opaque, Order, Traits, Type};
use crate::merge::{self, Maps};
use rust2_c::abi::{Abi, Ty};
use rust2_c::keys::{error_key, function_key, type_key};

pub(crate) use rust2_ir::Names;

/// Compare the names the generators actually emitted, retaining the current item's span.
///
/// An item whose C name `base_api`, the baseline's API, gave it changed is already a structural
/// break, so its binding names, which follow from the C name, are not reported again.
pub(crate) fn name_breaks(base: &Names, now: &Names, base_api: &Api, abi: &Abi<'_>) -> Vec<Break> {
	let api = abi.api;
	let index = Index::with(abi);
	let baseline = Index::new(base_api, &abi.prefix);
	let maps = baseline.maps(&index);
	let mut renamed: BTreeSet<String> = baseline
		.entries
		.iter()
		.filter(|(key, entry)| index.entries.get(*key).is_some_and(|now| now.c != entry.c))
		.map(|(key, _)| key.clone())
		.collect();
	renamed.extend(baseline.tuples.iter().filter_map(|(spelled, (c, _))| {
		index
			.tuples
			.get(spelled)
			.filter(|(now, _)| now != c)
			.map(|_| format!("tuple {spelled}"))
	}));
	let mut locations: BTreeMap<String, (SourceSpan, String)> = index
		.entries
		.iter()
		.map(|(key, entry)| (key.clone(), (entry.span, entry.what.clone())))
		.collect();
	for (spelled, (_, span)) in &index.tuples {
		locations.insert(format!("tuple {spelled}"), (*span, format!("tuple `{spelled}`")));
	}
	for callback in &api.callbacks {
		for method in &callback.methods {
			locations.insert(
				function_key(method),
				(method.span, format!("fn `{}`", method.shown.join("::"))),
			);
		}
	}
	let functions = api
		.functions
		.iter()
		.chain(api.records.iter().flat_map(|r| &r.methods))
		.chain(api.enums.iter().flat_map(|e| &e.methods))
		.chain(api.objects.iter().flat_map(|o| &o.methods));
	for function in functions {
		let mut record = |err: &Type| {
			let key = error_key(abi, err);
			locations.entry(key.clone()).or_insert((
				function.span,
				format!("exception class for `{}`", key.strip_prefix("error ").unwrap()),
			));
		};
		// A call's error, and each a future it takes fails with.
		for err in function.errors() {
			record(err);
		}
		for param in &function.params {
			crate::ir::each(&param.ty, &mut |ty| {
				if let Type::Closure(closure) = ty
					&& let Some(err) = &closure.err
				{
					record(err);
				}
			});
		}
	}
	let homes = api
		.records
		.iter()
		.map(|r| (&r.home, r.span))
		.chain(api.enums.iter().map(|e| (&e.home, e.span)))
		.chain(api.objects.iter().map(|o| (&o.home, o.span)))
		.chain(api.callbacks.iter().map(|c| (&c.home, c.span)))
		.chain(api.functions.iter().map(|f| (&f.home, f.span)))
		.chain(api.constants.iter().map(|c| (&c.home, c.span)));
	for krate in &api.crates {
		locations.insert(
			format!("crate {krate}"),
			(SourceSpan::DUMMY, format!("crate `{krate}`")),
		);
	}
	for (home, span) in homes {
		locations.insert(
			format!("crate {}", home.krate),
			(span, format!("crate `{}`", home.krate)),
		);
	}
	let mut breaks = Vec::new();
	for (language, names) in base {
		// A language the export writes no binding for at all, as one rust2-ffi dropped, renames
		// nothing: a target the export no longer serves is a structural break.
		let Some(current) = now.get(language) else {
			continue;
		};
		for (key, old) in names {
			let owner = key.split_once(" / ").map_or(key.as_str(), |(owner, _)| owner);
			let Some((span, what)) = locations.get(owner) else {
				continue;
			};
			if renamed.contains(owner) {
				continue;
			}
			let new = current.get(key);
			// An exception known by its key alone names one class of several the key may have,
			// as a baseline from before they were known apart wrote it, and one known by a
			// native type no class has now was respelled or dropped: kept while one has it.
			if key.starts_with("error ")
				&& (key == owner || new.is_none())
				&& (current.range(format!("{owner} / ")..))
					.take_while(|(k, _)| k.starts_with(&format!("{owner} / ")))
					.any(|(_, name)| name == old)
			{
				continue;
			}
			// Missing parts need a name diagnostic unless the owner's structural change
			// already reports the break, such as a removed variant or changed signature.
			if new.is_none()
				&& key != owner
				&& baseline
					.entries
					.get(owner)
					.zip(index.entries.get(owner))
					.is_some_and(|(old, new)| !changed(&baseline, &index, &maps, &old.item, &new.item).is_empty())
			{
				continue;
			}
			if new != Some(old) {
				let change = match new {
					Some(new) => format!("is now `{new}`"),
					None => "is no longer exported".to_string(),
				};
				let suffix = key.strip_prefix(owner).unwrap_or("");
				let suffix = match suffix.strip_prefix(" / omitted ") {
					Some("") => " / overload with all Rust parameters".to_string(),
					Some(indices) => format!(" / overload omitting Rust parameter indices {indices} (zero-based)"),
					None => suffix.to_string(),
				};
				breaks.push(Break {
					key: Some(owner.to_string()),
					span: *span,
					what: format!("{}{}: its {language} name `{old}` {change}", what, suffix),
				});
			}
		}
	}
	breaks
}

/// An item the export's API breaks the baseline's at: where, and how.
pub(crate) struct Break {
	/// The item's key, unless it is the library, a target, or a tuple that breaks.
	key: Option<String>,
	/// The item's span in the export, or the baseline's if the export lacks it, or none.
	pub(crate) span: SourceSpan,
	/// The item, then each way it breaks.
	pub(crate) what: String,
}

/// Every break of `base`, the baseline exported under the C ABI's rules `rules` (see
/// [`rust2_c::abi::RULES`]), by `now`, the export's API, both prefixed `prefix`.
pub(crate) fn breaks(base: &Api, rules: u32, now: &Api, prefix: &str) -> Vec<Break> {
	// Every path starts with the facade's root, which prefixes every C name.
	let root = (base.records.iter().map(|r| &r.shown))
		.chain(base.enums.iter().map(|e| &e.shown))
		.chain(base.objects.iter().map(|o| &o.shown))
		.chain(base.functions.iter().map(|f| &f.shown))
		.chain(base.constants.iter().map(|c| &c.path))
		.chain(base.callbacks.iter().map(|c| &c.path))
		.find_map(|path| path.first());
	if let Some(root) = root.filter(|root| *root != prefix) {
		return vec![Break {
			key: None,
			span: SourceSpan::DUMMY,
			what: format!("library `{root}`: it is now `{prefix}`, which every path and C name starts with"),
		}];
	}
	let base = Index::with(&Abi::baseline(base, prefix, rules));
	let now = Index::new(now, prefix);
	let mut breaks = Vec::new();
	let dropped: Vec<&String> = base
		.api
		.targets
		.iter()
		.filter(|t| !now.api.targets.contains(t))
		.collect();
	for target in &dropped {
		breaks.push(Break {
			key: None,
			span: SourceSpan::DUMMY,
			what: format!("target `{target}`: the export no longer serves it; give it as a --target"),
		});
	}
	let maps = base.maps(&now);
	for (key, ours) in &base.entries {
		let Some(theirs) = now.entries.get(key) else {
			let mut what = format!("{}: it is removed", ours.what);
			if let Some(other) = now.named(&ours.c) {
				what += &format!(", and its C name `{}` names {}", ours.c, other.what);
			}
			// Where it was, else the type it was a member of.
			let span = match ours.span.is_dummy() {
				false => ours.span,
				true => {
					(ours.owner.as_ref().and_then(|owner| now.entries.get(owner))).map_or(SourceSpan::DUMMY, |o| o.span)
				}
			};
			breaks.push(Break {
				key: Some(key.clone()),
				span,
				what,
			});
			continue;
		};
		let mut changes = Vec::new();
		let lost: Vec<&str> = (base.api.named(ours.on).into_iter())
			.filter(|t| now.api.targets.iter().any(|n| n == t))
			.filter(|t| !now.api.named(theirs.on).contains(t))
			.collect();
		if !lost.is_empty() {
			changes.push(format!("it is no longer on {}", lost.join(", ")));
		}
		changes.extend(changed(&base, &now, &maps, &ours.item, &theirs.item));
		if let (Item::Object(i), Item::Object(j)) = (ours.item, theirs.item) {
			// Before rules 1, a call took a status only for a handle checked at run time.
			if rules < 1 && !base.checked[i] {
				changes.push(
					"the baseline predates a status on every call taking a handle, so each call taking it gains one, and throws in Swift"
						.to_string(),
				);
			}
			// One newly checked only gains `_drop`, an addition.
			if base.checked[i] && !now.checked[j] {
				changes.push("its handle is no longer checked at run time, so it loses `_drop`".to_string());
			}
		}
		if rules < 6
			&& let Item::Function(f) = ours.item
			&& f.params.iter().any(|p| p.interned)
		{
			changes.push("the baseline predates StaticStr and StaticBytes for interned parameters".to_string());
		}
		if rules < 7 {
			changes.extend(unchecked(&base, ours));
		}
		// Before rules 1, Swift's members a protocol requires threw where a check could fail.
		if rules < 1 && traps(&base, &ours.item, &now, &theirs.item) {
			changes.push(
				"the baseline predates Swift trapping in a protocol's member, so its `==`, `hash(into:)`, `<`, `description`, or `debugDescription` may trap on a failed check instead of throwing"
					.to_string(),
			);
		}
		if ours.refs != theirs.refs {
			let refs = |refs: &str| match refs {
				"" => "nothing".to_string(),
				refs => refs.to_string(),
			};
			changes.push(format!(
				"checked borrows: {}, and now {}",
				refs(&ours.refs),
				refs(&theirs.refs)
			));
		}
		if ours.c != theirs.c {
			let mut renamed = format!("its C name `{}` is now `{}`", ours.c, theirs.c);
			if let Some(other) = now.named(&ours.c) {
				renamed += &format!(", and `{}` names {}", ours.c, other.what);
			}
			changes.push(renamed);
		}
		if !changes.is_empty() {
			breaks.push(Break {
				key: Some(key.clone()),
				span: theirs.span,
				what: format!("{}: {}", ours.what, changes.join("; ")),
			});
		}
	}
	// A tuple the export no longer uses is no break: what used it reports its own change.
	for (spelled, (c, _)) in &base.tuples {
		let Some((theirs, span)) = now.tuples.get(spelled) else {
			continue;
		};
		if c != theirs {
			let mut what = format!("tuple `{spelled}`: its C name `{c}` is now `{theirs}`");
			if let Some((other, _)) = now.tuples.iter().find(|(_, (n, _))| n == c) {
				what += &format!(", and `{c}` names tuple `{other}`");
			}
			breaks.push(Break {
				key: None,
				span: *span,
				what,
			});
		}
	}
	// A function that kept its signature still reports any renamed output slots.
	for (key, (ours, _)) in &base.slots {
		let Some((theirs, span)) = now.slots.get(key).filter(|(theirs, _)| theirs.len() == ours.len()) else {
			continue;
		};
		let moved: Vec<String> = (ours.iter().zip(theirs))
			.filter(|(a, b)| a != b)
			.map(|(a, b)| format!("`{a}` is now `{b}`"))
			.collect();
		if !moved.is_empty() {
			breaks.push(Break {
				key: Some(key.clone()),
				span: *span,
				what: format!("{key}: the stem of an output slot it uses: {}", moved.join(", ")),
			});
		}
	}
	breaks
}

/// Where, and what happens there.
type Note = (SourceSpan, String);

/// Facts of one item the export no longer proves, though the item keeps its API.
pub(crate) struct Loss {
	/// The item's span in the export, or none for the library's.
	pub(crate) span: SourceSpan,
	/// The item, the facts, the targets that lost them, and the bindings they sped up.
	pub(crate) what: String,
	/// Each chain from the item's body to what broke a proof: where, and what happens there.
	pub(crate) notes: Vec<Note>,
}

/// Every fact `base`, the committed baseline, proves of an item and `now`'s check of one of
/// the baseline's targets no longer does, by `proofs`, each target's of the export. An item
/// among `breaks`, its structural breaks, reports only that. A target the baseline checked
/// under another profile, whose code may differ, is not compared.
pub(crate) fn losses(
	base: &Api,
	now: &Api,
	prefix: &str,
	proofs: &BTreeMap<String, Proofs>,
	breaks: &[Break],
) -> Vec<Loss> {
	let broken: BTreeSet<&str> = (breaks.iter().filter_map(|b| b.key.as_deref()))
		// A `_ref` twin's break is its function's.
		.map(|key| key.split_once(" / ").map_or(key, |(owner, _)| owner))
		.collect();
	let shared: Vec<(&str, &Proofs)> = (proofs.iter())
		.filter(|(target, _)| {
			(base.profiles.get(*target).zip(now.profiles.get(*target)))
				.is_some_and(|(then, now)| facts::same_profile(then, now))
		})
		.map(|(target, proofs)| (target.as_str(), proofs))
		.collect();
	let before = Index::new(base, prefix);
	let after = Index::new(now, prefix);
	let mut losses = Vec::new();
	for (key, held) in facts::proven(base) {
		if broken.contains(key.as_str()) {
			continue;
		}
		let (what, span, on) = match (before.entries.get(&key), after.entries.get(&key)) {
			(Some(then), Some(now)) => (now.what.clone(), now.span, base.named(then.on)),
			_ if key == facts::LIBRARY => (
				format!("library `{prefix}`"),
				SourceSpan::DUMMY,
				base.targets.iter().map(String::as_str).collect(),
			),
			// Removed, which is a break.
			_ => continue,
		};
		// The facts lost on the same targets, which mostly break together.
		let mut lost: BTreeMap<Vec<&str>, Vec<Fact>> = BTreeMap::new();
		for fact in held {
			let targets: Vec<&str> = (shared.iter())
				.filter(|(target, _)| on.contains(target))
				.filter(|(_, proofs)| proofs.proven.get(&key).is_some_and(|proven| !proven.contains(&fact)))
				.map(|(target, _)| *target)
				.collect();
			if !targets.is_empty() {
				lost.entry(targets).or_default().push(fact);
			}
		}
		for (targets, facts) in lost {
			let quoted = |facts: &[Fact]| {
				let names: Vec<String> = facts.iter().map(|fact| format!("`{}`", fact.name())).collect();
				names.join(", ")
			};
			let bindings: BTreeSet<&str> = facts.iter().flat_map(|fact| fact.bindings()).copied().collect();
			let bindings: Vec<&str> = bindings.into_iter().collect();
			let slower = match bindings[..] {
				[one] => format!("{one} binding"),
				_ => format!("{} bindings", bindings.join(", ")),
			};
			// Each chain once, with the facts it broke, as the first target's check found it.
			let mut chains: Vec<(Vec<Fact>, Vec<Note>)> = Vec::new();
			for &fact in &facts {
				let chain: Vec<Note> = (proofs[targets[0]].causes.chain(&key, fact).into_iter())
					.map(|step| (step.span, step.what.clone()))
					.collect();
				match chains.iter_mut().find(|(_, other)| *other == chain) {
					Some((facts, _)) => facts.push(fact),
					None => chains.push((vec![fact], chain)),
				}
			}
			let notes = chains.into_iter().flat_map(|(facts, chain)| {
				let first = format!("{} breaks here: it ", quoted(&facts));
				(chain.into_iter().enumerate()).map(move |(at, (span, step))| match at {
					0 => (span, format!("{first}{step}")),
					_ => (span, format!("which {step}")),
				})
			});
			losses.push(Loss {
				span,
				what: format!(
					"{what} is no longer proven {} on {}, which can slow its {slower}",
					quoted(&facts),
					targets.join(", "),
				),
				notes: notes.collect(),
			});
		}
	}
	losses
}

/// How `ours`, of a baseline from before rules 7, breaks for naming a type C++ or Go now checks
/// once, as a caller makes a value, or, in Go, for a call's parameter or receiver holding one,
/// however deep, since the call returned an error a value of one could be.
fn unchecked(base: &Index<'_>, ours: &Entry<'_>) -> Vec<String> {
	let fields = |item: &Item<'_>| -> Vec<&Type> {
		match *item {
			Item::Record(i) => (base.api.records[i].fields.iter().map(|f| &f.ty)).collect(),
			Item::Enum(i) => (base.api.enums[i].variants.iter())
				.flat_map(|v| &v.fields)
				.map(|f| &f.ty)
				.collect(),
			Item::Object(i) => (base.api.objects[i].variants.iter())
				.flat_map(|v| &v.fields)
				.map(|f| &f.ty)
				.collect(),
			_ => Vec::new(),
		}
	};
	let functions: &[Function] = match &ours.item {
		Item::Function(f) => std::slice::from_ref(*f),
		Item::Callback(i) => &base.api.callbacks[*i].methods,
		_ => &[],
	};
	// What a call lowers, then what else a declaration names.
	let mut lowered = fields(&ours.item);
	lowered.extend(functions.iter().flat_map(|f| &f.params).map(|p| &p.ty));
	let returned = functions.iter().flat_map(|f| f.err.iter().chain([&f.ok]));
	let named: Vec<&Type> = lowered.iter().copied().chain(returned).collect();
	if let Item::Function(f) = &ours.item
		&& f.receiver.is_some()
		&& let Some(owner) = ours.owner.as_ref().and_then(|owner| base.entries.get(owner))
	{
		lowered.extend(fields(&owner.item));
	}
	// Its `Display` and `Debug` return text.
	let traits = match ours.item {
		Item::Record(i) => base.api.records[i].traits,
		Item::Enum(i) => base.api.enums[i].traits,
		Item::Object(i) => base.api.objects[i].traits,
		_ => Traits::default(),
	};
	let checked = |ty: &Type| matches!(ty, Type::Path | Type::PathBuf | Type::List(Collection::Array(_), _));
	let mut cpp = traits.display || traits.debug;
	let mut go = lowered
		.iter()
		.any(|ty| holds(base.api, ty, &checked, &mut BTreeSet::new()));
	for ty in named {
		crate::ir::each(ty, &mut |ty| {
			go |= checked(ty);
			cpp |= matches!(
				ty,
				Type::Str
					| Type::String
					| Type::Path
					| Type::PathBuf
					| Type::Char
					| Type::Duration
					| Type::NonZero(_)
					| Type::NonZeroU128
					| Type::NonZeroI128
					// Whose errors are text.
					| Type::Reader
			);
		});
	}
	let mut changes = Vec::new();
	if cpp {
		changes.push(
			"the baseline predates C++'s checked `str`, `path`, `scalar`, `non_zero`, and `duration`, which it names"
				.to_string(),
		);
	}
	if go {
		changes.push(
			"the baseline predates Go's `std.Path` and `[N]T` arrays, which it names or holds, so a call taking it may no longer return an error"
				.to_string(),
		);
	}
	changes
}

/// Whether a value of `ty` holds a type `is` accepts, its records' and enums' fields included.
/// `seen` holds those already walked, as `(is_enum, index)`.
fn holds(api: &Api, ty: &Type, is: &dyn Fn(&Type) -> bool, seen: &mut BTreeSet<(bool, usize)>) -> bool {
	let mut found = false;
	crate::ir::each(ty, &mut |ty| {
		found |= is(ty)
			|| match ty {
				Type::Record(i) if seen.insert((false, *i)) => {
					(api.records[*i].fields.iter()).any(|f| holds(api, &f.ty, is, seen))
				}
				Type::Enum(i) if seen.insert((true, *i)) => (api.enums[*i].variants.iter())
					.flat_map(|v| &v.fields)
					.any(|f| holds(api, &f.ty, is, seen)),
				_ => false,
			};
	});
	found
}

/// Whether a Swift member of `ours`, which threw on a failed check before rules 1 as it
/// held a checked handle, now witnesses a protocol as `now`'s `theirs` and traps: `==` (and
/// `hash(into:)` with it), and on a copyable type `description`, `debugDescription`, and a
/// total order's `<`. The baseline decides only what threw, since a type the export starts
/// throwing as an error turns from a noncopyable struct into a class.
fn traps(base: &Index<'_>, ours: &Item<'_>, now: &Index<'_>, theirs: &Item<'_>) -> bool {
	let (Some((was, _)), Some((t, unique))) = (base.swift(ours, true), now.swift(theirs, false)) else {
		return false;
	};
	(was.eq && t.eq)
		|| (!unique
			&& ((was.display && t.display)
				|| (was.debug && t.debug)
				|| (was.ord != Order::None && t.ord == Order::Total)))
}

/// An item of an API.
#[derive(Clone, Copy)]
enum Item<'a> {
	Record(usize),
	Enum(usize),
	Object(usize),
	Callback(usize),
	Function(&'a Function),
	Constant(&'a Constant),
	/// A C function only a `std_ref` makes: a `_ref` twin, or an object's `as_ref` or
	/// `as_mut`, whose item reports any other change.
	Ref,
}

struct Entry<'a> {
	item: Item<'a>,
	/// How an error names it, such as ``fn `moq::track::Producer::append` ``.
	what: String,
	/// Its C name, the one every other is made from.
	c: String,
	span: SourceSpan,
	on: On,
	/// A method's type's key.
	owner: Option<String>,
	/// For a `_ref` twin, which positions take a loan, with or without a view arm, or return one.
	refs: String,
}

/// An API's items, each by its key: its kind and Rust path with its instance's arguments.
struct Index<'a> {
	api: &'a Api,
	entries: BTreeMap<String, Entry<'a>>,
	/// Each tuple's struct by its Rust spelling: its C name, and a function that takes or
	/// returns it.
	tuples: BTreeMap<String, (String, SourceSpan)>,
	/// Each function using output slots, by its key, with its span and the stem of
	/// each slot in the order its signature names them. Two
	/// outputs a stem spells alike are numbered in the order the export meets them, so one
	/// may take another's.
	slots: BTreeMap<String, (Vec<String>, SourceSpan)>,
	/// Whether each object's handle is checked at run time, which gives it `_drop`, and
	/// before rules 1 gave each call taking it a status.
	checked: Vec<bool>,
	/// The objects Swift holds as noncopyable structs, which conform to no protocol but
	/// `Equatable` and `Hashable`.
	structs: BTreeSet<usize>,
}

impl<'a> Index<'a> {
	fn new(api: &'a Api, prefix: &str) -> Self {
		Self::with(&Abi::new(api, prefix))
	}

	/// `item`'s traits and whether Swift holds it as a noncopyable struct, if it holds a
	/// handle, and one checked at run time where `checked`.
	fn swift(&self, item: &Item, checked: bool) -> Option<(Traits, bool)> {
		let (ty, t, unique) = match *item {
			Item::Record(i) => (Type::Record(i), self.api.records[i].traits, false),
			Item::Enum(i) => (Type::Enum(i), self.api.enums[i].traits, false),
			Item::Object(i) => (Type::Object(i), self.api.objects[i].traits, self.structs.contains(&i)),
			_ => return None,
		};
		let mut handles = Vec::new();
		self.api.handles(&ty, &mut handles, &mut Vec::new());
		let held = match checked {
			true => handles.iter().any(|&i| self.checked[i]),
			false => !handles.is_empty(),
		};
		held.then_some((t, unique))
	}

	/// The index of `abi`'s API, reusing its C names.
	fn with(abi: &Abi<'a>) -> Self {
		let api = abi.api;
		let mut entries = BTreeMap::new();
		let shown = |shown: &[String]| shown.join("::");
		let mut types = Vec::new();
		for (i, r) in api.records.iter().enumerate() {
			types.push((
				Item::Record(i),
				"struct",
				&r.shown,
				abi.record(i),
				r.span,
				r.on,
				&r.methods,
			));
		}
		for (i, e) in api.enums.iter().enumerate() {
			types.push((
				Item::Enum(i),
				"enum",
				&e.shown,
				abi.enumeration(i),
				e.span,
				e.on,
				&e.methods,
			));
		}
		for (i, o) in api.objects.iter().enumerate() {
			types.push((
				Item::Object(i),
				"type",
				&o.shown,
				abi.object(i),
				o.span,
				o.on,
				&o.methods,
			));
		}
		for (item, kind, path, c, span, on, methods) in types {
			let key = type_key(path);
			// A method's C name goes through its type's, as the C header declares it.
			let owner = match item {
				Item::Record(_) => Ty::Struct(c.clone()),
				Item::Enum(i) if api.enums[i].plain() => Ty::Enum(c.clone()),
				Item::Enum(_) => Ty::Struct(c.clone()),
				_ => Ty::Handle {
					name: c.clone(),
					constant: false,
				},
			};
			for method in methods {
				let c = abi.export(method, Some(&owner)).call.name;
				let entry = Entry::function(method, c, Some(key.clone()));
				entries.extend(Entry::twin(abi, method, Some(&owner), &entry));
				entries.insert(function_key(method), entry);
			}
			// A borrow of an owned handle, as a `_ref` twin takes it.
			if let Item::Object(i) = item
				&& abi.refable(i)
			{
				for made in ["as_ref", "as_mut"] {
					let entry = Entry {
						item: Item::Ref,
						what: format!("fn `{}` of type `{}`", made, shown(path)),
						c: rust2_c::abi::join(&c, made),
						span,
						on,
						owner: Some(key.clone()),
						refs: String::new(),
					};
					entries.insert(format!("{key} / {made}"), entry);
				}
			}
			let what = format!("{kind} `{}`", shown(path));
			entries.insert(
				key,
				Entry {
					item,
					what,
					c,
					span,
					on,
					owner: None,
					refs: String::new(),
				},
			);
		}
		for (i, callback) in api.callbacks.iter().enumerate() {
			let entry = Entry {
				item: Item::Callback(i),
				what: format!("trait `{}`", shown(&callback.path)),
				c: abi.callback(i),
				span: callback.span,
				on: callback.on,
				owner: None,
				refs: String::new(),
			};

			entries.insert(type_key(&callback.path), entry);
		}
		for function in &api.functions {
			let c = abi.export(function, None).call.name;
			let entry = Entry::function(function, c, None);
			entries.extend(Entry::twin(abi, function, None, &entry));
			entries.insert(function_key(function), entry);
		}
		for constant in &api.constants {
			let entry = Entry {
				item: Item::Constant(constant),
				what: format!("const `{}`", shown(&constant.path)),
				c: abi.constant(&constant.path),
				span: constant.span,
				on: constant.on,
				owner: None,
				refs: String::new(),
			};
			entries.insert(format!("const {}", shown(&constant.path)), entry);
		}
		let mut tuples: BTreeMap<String, (String, SourceSpan)> = (abi.tuples.iter())
			.map(|(c, elements)| {
				(
					abi.spell(&Type::Tuple(elements.clone())),
					(c.clone(), SourceSpan::DUMMY),
				)
			})
			.collect();
		// Each item that names a type, with its span: a function by its signature, a
		// record or enum by its fields.
		let functions = (api.functions.iter())
			.chain(api.records.iter().flat_map(|r| &r.methods))
			.chain(api.enums.iter().flat_map(|e| &e.methods))
			.chain(api.objects.iter().flat_map(|o| &o.methods))
			.chain(api.callbacks.iter().flat_map(|c| &c.methods))
			.map(|f| {
				let types: Vec<&Type> = f.params.iter().map(|p| &p.ty).chain([&f.ok]).chain(&f.err).collect();
				(f.span, types)
			});
		let slots = (api.functions.iter())
			.chain(api.records.iter().flat_map(|r| &r.methods))
			.chain(api.enums.iter().flat_map(|e| &e.methods))
			.chain(api.objects.iter().flat_map(|o| &o.methods))
			.chain(api.callbacks.iter().flat_map(|c| &c.methods))
			.filter_map(|f| {
				let mut stems = Vec::new();
				for ty in f.params.iter().map(|p| &p.ty).chain([&f.ok]).chain(&f.err) {
					crate::ir::each(ty, &mut |ty| {
						if let Type::ValueFuture(output) = ty {
							stems.push(abi.output(output));
						} else if let Type::Closure(closure) = ty
							&& let Some(output) = abi.closure_output(closure)
						{
							stems.push(abi.output(&output));
						}
					});
				}
				(!stems.is_empty()).then(|| (function_key(f), (stems, f.span)))
			})
			.collect();
		let records = (api.records.iter()).map(|r| (r.span, r.fields.iter().map(|f| &f.ty).collect()));
		let enums = (api.enums.iter()).map(|e| {
			(
				e.span,
				e.variants.iter().flat_map(|v| &v.fields).map(|f| &f.ty).collect(),
			)
		});
		for (at, types) in functions.chain(records).chain(enums) {
			for ty in types {
				crate::ir::each(ty, &mut |ty| {
					if let Type::Tuple(elements) = ty {
						let name = abi.tuple(elements);
						if let Some((_, span)) = tuples.values_mut().find(|(c, span)| *c == name && span.is_dummy()) {
							*span = at;
						}
					}
				});
			}
		}
		Self {
			api,
			entries,
			tuples,
			slots,
			checked: abi.checked.clone(),
			structs: rust2_swift::structs(abi),
		}
	}

	/// The item whose C name is `c`.
	fn named(&self, c: &str) -> Option<&Entry<'a>> {
		self.entries.values().find(|entry| entry.c == c)
	}

	/// Where each of this API's types lands among `now`'s, by key, or past every index
	/// `now` has, each apart, for one it lacks or has as another kind.
	fn maps(&self, now: &Index<'_>) -> Maps {
		let mut missing = usize::MAX;
		let mut at = |key: String, kind: fn(&Item<'_>) -> Option<usize>| {
			(now.entries.get(&key).and_then(|entry| kind(&entry.item))).unwrap_or_else(|| {
				missing -= 1;
				missing
			})
		};
		let api = self.api;
		let record = |item: &Item<'_>| match item {
			Item::Record(i) => Some(*i),
			_ => None,
		};
		let enumeration = |item: &Item<'_>| match item {
			Item::Enum(i) => Some(*i),
			_ => None,
		};
		let object = |item: &Item<'_>| match item {
			Item::Object(i) => Some(*i),
			_ => None,
		};
		let callback = |item: &Item<'_>| match item {
			Item::Callback(i) => Some(*i),
			_ => None,
		};
		Maps {
			records: api.records.iter().map(|r| at(type_key(&r.shown), record)).collect(),
			enums: api.enums.iter().map(|e| at(type_key(&e.shown), enumeration)).collect(),
			objects: api.objects.iter().map(|o| at(type_key(&o.shown), object)).collect(),
			callbacks: api.callbacks.iter().map(|c| at(type_key(&c.path), callback)).collect(),
		}
	}
}

impl<'a> Entry<'a> {
	fn function(function: &'a Function, c: String, owner: Option<String>) -> Self {
		let what = match function.access {
			Access::Field { set: false, .. } => "field",
			Access::Field { set: true, .. } => "setter of field",
			_ => "fn",
		};
		Self {
			item: Item::Function(function),
			what: format!("{what} `{}`", function.shown.join("::")),
			c,
			span: function.span,
			on: function.on,
			owner,
			refs: String::new(),
		}
	}

	/// The `_ref` twin of `function`, whose entry is `of`, if it has one.
	fn twin(abi: &Abi<'_>, function: &'a Function, owner: Option<&Ty>, of: &Self) -> Option<(String, Self)> {
		let twin = abi.twin(function, owner)?;
		let call = twin.export.call;
		let mut refs: Vec<String> = call
			.params
			.iter()
			.filter_map(|(name, ty)| match ty {
				Ty::View(_) => Some(format!("{name} (view or loan)")),
				Ty::Ref(_) | Ty::BytesRef | Ty::StrRef => Some(name.clone()),
				_ => None,
			})
			.collect();
		let carried = |ty: &Ty| matches!(ty, Ty::Ref(_) | Ty::BytesRef | Ty::StrRef);
		let ret_desc = |name: &str, ty: &Ty| match ty {
			Ty::BytesRef => format!("{name} (bytes)"),
			_ => name.into(),
		};
		if carried(&call.ret) {
			refs.push(ret_desc("what it returns", &call.ret));
		}
		for (name, ty) in &call.params {
			if let Ty::Out(inner) = ty
				&& carried(inner)
			{
				refs.push(ret_desc(name, inner));
			}
		}
		let entry = Self {
			item: Item::Ref,
			what: format!("the `_ref` twin of {}", of.what),
			c: call.name,
			span: of.span,
			on: of.on,
			owner: of.owner.clone(),
			refs: refs.join(", "),
		};
		Some((format!("{} / _ref", function_key(function)), entry))
	}
}

/// How `ours`, of the baseline, and `theirs`, of the export, both of one key, differ, with
/// the baseline's types mapped by `maps` to the export's.
fn changed(base: &Index<'_>, now: &Index<'_>, maps: &Maps, ours: &Item<'_>, theirs: &Item<'_>) -> Vec<String> {
	let (b, n) = (base.api, now.api);
	let mut changes = Vec::new();
	let mut traits = |ours: Traits, theirs: Traits| {
		let lost: Vec<&str> = [
			("Clone", ours.clone && !theirs.clone),
			("PartialEq", ours.eq && !theirs.eq),
			("Hash", ours.hash && !theirs.hash),
			("PartialOrd", ours.ord != Order::None && theirs.ord == Order::None),
			("Ord", ours.ord == Order::Total && theirs.ord != Order::Total),
			("Display", ours.display && !theirs.display),
			("Debug", ours.debug && !theirs.debug),
			("Default", ours.default && !theirs.default),
		]
		.into_iter()
		.filter_map(|(name, lost)| lost.then_some(name))
		.collect();
		if !lost.is_empty() {
			changes.push(format!("it no longer implements {}", lost.join(", ")));
		}
	};
	match (*ours, *theirs) {
		(Item::Record(i), Item::Record(j)) => {
			traits(b.records[i].traits, n.records[j].traits);
			// An opaque value's bytes are its C struct, which every binding sizes, and
			// whether a word holds it and compares it is Kotlin's type for it.
			if let (Some(o), Some(p)) = (b.records[i].opaque, n.records[j].opaque) {
				if (o.size, o.align) != (p.size, p.align) {
					changes.push(format!(
						"its bytes: {} aligned to {}, and now {} aligned to {}",
						o.size, o.align, p.size, p.align
					));
				}
				let held = |o: Opaque| match o.compared() {
					true => "a word compared by its bits",
					false => "bytes compared by Rust",
				};
				if o.compared() != p.compared() {
					changes.push(format!("how it is held: {}, and now {}", held(o), held(p)));
				}
			}
			let mut ours = merge::bare_record(&b.records[i]);
			maps.fields(&mut ours.fields);
			maps.types(&mut ours.args);
			let mut theirs = merge::bare_record(&n.records[j]);
			(ours.traits, theirs.traits) = (Traits::default(), Traits::default());
			if ours.fields != theirs.fields {
				changes.extend(fields("field", &ours.fields, &theirs.fields));
			}
			(ours.fields, theirs.fields) = (Vec::new(), Vec::new());
			if ours != theirs {
				changes.push("how it exports".to_string());
			}
		}
		(Item::Enum(i), Item::Enum(j)) => {
			let (e, f) = (&b.enums[i], &n.enums[j]);
			traits(e.traits, f.traits);
			if e.exhaustive && !f.exhaustive {
				changes.push("it is now `#[non_exhaustive]`".to_string());
			}
			// A plain enum is a C enum, and one with fields a struct of a tag and a payload.
			match (e.plain(), f.plain()) {
				(true, false) => changes.push("a variant with fields makes it a struct in C".to_string()),
				(false, true) => changes.push("no variant has fields, which makes it an enum in C".to_string()),
				_ => {}
			}
			for (at, variant) in e.variants.iter().enumerate() {
				let Some((to, other)) = f.variants.iter().enumerate().find(|(_, v)| v.name == variant.name) else {
					changes.push(format!("variant `{}` is removed", variant.name));
					continue;
				};
				// The tag of an enum with fields is the variant's place.
				if !e.plain() && !f.plain() && at != to {
					changes.push(format!("variant `{}`'s tag {at} is now {to}", variant.name));
				}
				let mut ours = merge::bare_variant(variant);
				maps.fields(&mut ours.fields);
				let theirs = merge::bare_variant(other);
				if ours.fields != theirs.fields {
					let what = format!("variant `{}`'s field", variant.name);
					changes.extend(fields(&what, &ours.fields, &theirs.fields));
				} else if ours != theirs {
					changes.push(format!("variant `{}` changed", variant.name));
				}
				if e.plain() && f.plain() && variant.discriminant != other.discriminant {
					changes.push(format!(
						"variant `{}`'s value {} is now {}",
						variant.name, variant.discriminant, other.discriminant
					));
				}
				let lost: Vec<&str> = (b.named(variant.on).into_iter())
					.filter(|t| n.targets.iter().any(|n| n == t) && !n.named(other.on).contains(t))
					.collect();
				if !lost.is_empty() {
					changes.push(format!(
						"variant `{}` is no longer on {}",
						variant.name,
						lost.join(", ")
					));
				}
			}
			// Another crate matching an exhaustive enum has no arm for a new variant.
			if e.exhaustive {
				for variant in f
					.variants
					.iter()
					.filter(|v| !e.variants.iter().any(|o| o.name == v.name))
				{
					changes.push(format!("variant `{}` is added to an exhaustive enum", variant.name));
				}
			}
			let mut ours = merge::bare_enum(e);
			maps.types(&mut ours.args);
			let mut theirs = merge::bare_enum(f);
			for e in [&mut ours, &mut theirs] {
				e.traits = Traits::default();
				e.exhaustive = false;
			}
			if ours != theirs {
				changes.push("how it exports".to_string());
			}
		}
		(Item::Object(i), Item::Object(j)) => {
			traits(b.objects[i].traits, n.objects[j].traits);
			// A binding names an enum object's variants, as Python's exception subclasses.
			for variant in &b.objects[i].variants {
				let Some(other) = n.objects[j].variants.iter().find(|v| v.name == variant.name) else {
					changes.push(format!("variant `{}` is removed", variant.name));
					continue;
				};
				let lost: Vec<&str> = (b.named(variant.on).into_iter())
					.filter(|t| n.targets.iter().any(|n| n == t) && !n.named(other.on).contains(t))
					.collect();
				if !lost.is_empty() {
					changes.push(format!(
						"variant `{}` is no longer on {}",
						variant.name,
						lost.join(", ")
					));
				}
			}
			let mut ours = merge::bare_object(&b.objects[i]);
			maps.types(&mut ours.args);
			let mut theirs = merge::bare_object(&n.objects[j]);
			// An added `Clone` may let copies of a handle share one value: what it adds.
			if !ours.traits.clone && theirs.traits.clone && !ours.shared {
				theirs.shared = false;
			}
			(ours.traits, theirs.traits) = (Traits::default(), Traits::default());
			if ours != theirs {
				changes.push("how it exports".to_string());
			}
		}
		(Item::Callback(i), Item::Callback(j)) => {
			let mut ours = merge::bare_callback(&b.callbacks[i]);
			maps.functions(&mut ours.methods);
			let theirs = merge::bare_callback(&n.callbacks[j]);
			let names = |methods: &[Function]| methods.iter().map(|m| m.name().to_string()).collect::<Vec<_>>();
			for method in &ours.methods {
				match theirs.methods.iter().find(|m| m.name() == method.name()) {
					None => changes.push(format!("method `{}` is removed", method.name())),
					Some(other) if other != method => {
						changes.extend(
							signature(method, other)
								.into_iter()
								.map(|c| format!("method `{}`'s {c}", method.name())),
						);
					}
					Some(_) => {}
				}
			}
			// A foreign implementation lacks a method the trait now requires.
			for name in names(&theirs.methods)
				.iter()
				.filter(|m| !names(&ours.methods).contains(m))
			{
				changes.push(format!(
					"method `{name}` is added, which every implementation must have"
				));
			}
			if changes.is_empty() && ours != theirs {
				changes.push("how it exports".to_string());
			}
		}
		(Item::Function(f), Item::Function(g)) => {
			let mut ours = merge::bare_function(f);
			maps.function(&mut ours);
			let theirs = merge::bare_function(g);
			changes.extend(signature(&ours, &theirs).into_iter().map(|c| format!("its {c}")));
		}
		(Item::Constant(c), Item::Constant(d)) => {
			// Its value may change: what a constant is called and its type are its API.
			let bare = |c: &Constant| {
				let mut c = merge::bare_constant(c);
				c.value = match c.value {
					Literal::Bool(_) => Literal::Bool(false),
					Literal::Int(int, _) => Literal::Int(int, 0),
				};
				c
			};
			let ty = |c: &Constant| match c.value {
				Literal::Bool(_) => "bool",
				Literal::Int(int, _) => int.rust(),
			};
			if ty(c) != ty(d) {
				changes.push(format!("its type: it was `{}`, and is now `{}`", ty(c), ty(d)));
			} else if bare(c) != bare(d) {
				changes.push("how it exports".to_string());
			}
			// A binding declares one only some of the export's targets have in another form.
			// Node's, whose one package serves only its own targets, refuses such a constant.
			let (was, is) = (base.api.everywhere(c.on), now.api.everywhere(d.on));
			let form = |plain: bool| match plain {
				true => "a constant",
				false => "a getter reading it through a check of the library's target",
			};
			if was != is {
				changes.push(format!(
					"it is now on {}, so a binding declares it as {} rather than {}",
					now.api.named(d.on).join(", "),
					form(is),
					form(was)
				));
			}
		}
		(Item::Ref, Item::Ref) => {}
		_ => changes.push("it is another kind of item".to_string()),
	}
	changes
}

/// How the fields `ours` became `theirs`, each named as `what`.
fn fields(what: &str, ours: &[crate::ir::Field], theirs: &[crate::ir::Field]) -> Vec<String> {
	let mut changes = Vec::new();
	for (i, field) in ours.iter().enumerate() {
		match theirs.iter().position(|f| f.name == field.name) {
			None => changes.push(format!("{what} `{}` is removed", field.name)),
			Some(j) if theirs[j].ty != field.ty => changes.push(format!("{what} `{}`'s type changed", field.name)),
			// A value's fields are laid out in order, in C as in every binding's struct.
			Some(j) if j != i => changes.push(format!("{what} `{}` moved", field.name)),
			Some(_) => {}
		}
	}
	for field in theirs.iter().filter(|f| !ours.iter().any(|o| o.name == f.name)) {
		changes.push(format!(
			"{what} `{}` is added, which every value must now give",
			field.name
		));
	}
	changes
}

/// What of the function `ours` changed in `theirs`, both bare and of one key.
fn signature(ours: &Function, theirs: &Function) -> Vec<String> {
	let (mut ours, mut theirs) = (ours.clone(), theirs.clone());
	// Not whether a held handle fails it, which only a newer export lends and a baseline
	// written before it lacks.
	for f in [&mut ours, &mut theirs] {
		f.ties = false;
	}
	if ours.loans.is_empty() {
		// A baseline predating slot lenders knew only the whole success value.
		theirs.loans.clear();
	}
	let mut changes = Vec::new();
	if ours.receiver != theirs.receiver {
		changes.push("receiver".to_string());
	}
	if ours.params.len() != theirs.params.len() {
		changes.push(format!(
			"parameters: it took {}, and now takes {}",
			ours.params.len(),
			theirs.params.len()
		));
	} else {
		for (p, q) in ours.params.iter().zip(&theirs.params) {
			if p.name != q.name {
				changes.push(format!("parameter `{}`, now `{}`", p.name, q.name));
			} else if p != q {
				changes.push(format!("parameter `{}`'s type", p.name));
			}
		}
	}
	if ours.ok != theirs.ok {
		changes.push("return type".to_string());
	}
	if ours.err != theirs.err {
		changes.push("error type".to_string());
	}
	if ours.future != theirs.future {
		changes.push("whether it is async".to_string());
	}
	if changes.is_empty() && ours != theirs {
		changes.push("how it exports".to_string());
	}
	changes
}

#[cfg(test)]
mod tests {
	use super::*;
	use crate::ir::{Home, Int, Record};

	fn api() -> Api {
		Api {
			records: vec![],
			enums: vec![],
			objects: vec![],
			callbacks: vec![],
			functions: vec![Function {
				path: vec!["lock".into(), "check".into()],
				shown: vec!["lock".into(), "check".into()],
				span: SourceSpan::DUMMY,
				on: On::ALL,
				docs: String::new(),
				deprecated: None,
				receiver: None,
				params: vec![],
				units: vec![],
				ok: Type::Unit,
				err: None,
				future: false,
				eager: false,
				holds: false,
				task: None,
				send: true,
				collect: false,
				lends: false,
				lends_mut: false,
				derefs: 0,
				no_foreign_callback: false,
				no_block: false,
				ties: false,
				lenders: Vec::new(),
				loans: Vec::new(),
				strict: false,
				access: Access::Call,
				instance: None,
				home: Home {
					krate: "lock_a".into(),
					outside: 1,
				},
			}],
			constants: vec![],
			crates: vec!["lock_a".into(), "lock_b".into()],
			targets: vec!["host".into()],
			links: Default::default(),
			profiles: Default::default(),
			system_allocator: false,
			reached: Vec::new(),
		}
	}

	fn record(name: &str, krate: &str) -> Record {
		Record {
			path: vec!["lock".into(), name.into()],
			shown: vec!["lock".into(), name.into()],
			home: Home {
				krate: krate.into(),
				outside: 1,
			},
			args: vec![],
			span: SourceSpan::DUMMY,
			on: On::ALL,
			docs: String::new(),
			deprecated: None,
			fields: vec![],
			tuple: false,
			methods: vec![],
			traits: Traits::default(),
			opaque: None,
			sizes: Default::default(),
		}
	}

	/// A fact is lost on a target the baseline has too, under one profile, and not where the
	/// item breaks: a target the export adds, or one checked otherwise, loses nothing.
	#[test]
	fn facts_lose_on_shared_targets() {
		let profile = |opt_level: &str| crate::ir::Profile {
			root: "release".into(),
			dir: Some("release".into()),
			opt_level: opt_level.into(),
			debug_assertions: false,
			panic: "unwind".into(),
			debug: false,
			cfgs: Vec::new(),
			vars: Default::default(),
		};
		let mut base = api();
		base.targets = vec!["a".into()];
		base.profiles = [("a".to_string(), profile("3"))].into();
		base.functions[0].no_block = true;
		let mut now = base.clone();
		now.targets.push("b".into());
		now.profiles.insert("b".into(), profile("3"));
		now.functions[0].no_block = false;
		// What each target's check proved, which the merge of them no longer tells.
		let proofs = |lost: &str| {
			let target = |name: &str| {
				let api = if name == lost { &now } else { &base };
				let proofs = Proofs {
					proven: facts::proven(api),
					causes: Default::default(),
				};
				(name.to_string(), proofs)
			};
			BTreeMap::from([target("a"), target("b")])
		};
		let whats = |found: Vec<Loss>| found.into_iter().map(|loss| loss.what).collect::<Vec<_>>();
		assert_eq!(
			whats(losses(&base, &now, "lock", &proofs("a"), &[])),
			["fn `lock::check` is no longer proven `no_block` on a, which can slow its Kotlin, Node, Python bindings"]
		);
		assert!(losses(&base, &now, "lock", &proofs("b"), &[]).is_empty());
		let mut other = now.clone();
		other.profiles.insert("a".into(), profile("0"));
		assert!(losses(&base, &other, "lock", &proofs("a"), &[]).is_empty());
		// A compiler that adds a cfg, or a variable that overrides the profile, still compares.
		let mut reset = now.clone();
		let checked = reset.profiles.get_mut("a").unwrap();
		checked.cfgs.push([("new".to_string(), String::new())].into());
		checked
			.vars
			.insert("CARGO_PROFILE_RELEASE_LTO".into(), Some("fat".into()));
		assert_eq!(losses(&base, &reset, "lock", &proofs("a"), &[]).len(), 1);
		let mut retyped = now.clone();
		retyped.functions[0].ok = Type::Bool;
		let broken = breaks(&base, rust2_c::abi::RULES, &retyped, "lock");
		assert_eq!(broken.len(), 1);
		assert!(losses(&base, &retyped, "lock", &proofs("a"), &broken).is_empty());
	}

	/// A constant that was on every target and is now only on some, as when an export adds a
	/// target lacking it, breaks, as a binding then declares it in another form; so does the
	/// reverse.
	#[test]
	fn constant_on_some_targets_breaks() {
		let mut base = api();
		base.targets = vec!["a".into()];
		base.constants = vec![Constant {
			path: vec!["lock".into(), "WORD".into()],
			home: Home {
				krate: "lock".into(),
				outside: 1,
			},
			span: SourceSpan::DUMMY,
			on: On::ALL,
			docs: String::new(),
			deprecated: None,
			value: Literal::Int(Int::Usize, 1),
		}];
		let mut now = base.clone();
		now.targets.push("b".into());
		assert!(
			breaks(&base, rust2_c::abi::RULES, &now, "lock").is_empty(),
			"a target with it passes"
		);
		now.constants[0].on = On(0b01);
		let whats = |found: Vec<Break>| found.into_iter().map(|b| b.what).collect::<Vec<_>>();
		let found = whats(breaks(&base, rust2_c::abi::RULES, &now, "lock"));
		assert!(
			found
				.iter()
				.any(|w| w.contains("it is now on a, so a binding declares it as a getter")),
			"{found:?}"
		);
		let found = whats(breaks(&now, rust2_c::abi::RULES, &base, "lock"));
		assert!(
			found
				.iter()
				.any(|w| w.contains("so a binding declares it as a constant rather than")),
			"{found:?}"
		);
	}

	#[test]
	fn enum_object_variant_removal_breaks() {
		let variant = |name: &str| crate::ir::Variant {
			name: name.into(),
			discriminant: 0,
			fields: vec![],
			tuple: false,
			on: On::ALL,
		};
		let mut base = api();
		base.objects.push(object("Fault"));
		base.objects[0].variants = vec![variant("Busy"), variant("Lost")];
		base.functions[0].err = Some(Type::Object(0));
		let mut now = base.clone();
		now.objects[0].variants.push(variant("Late"));
		assert!(
			breaks(&base, rust2_c::abi::RULES, &now, "lock").is_empty(),
			"an added variant passes"
		);
		now.objects[0].variants.remove(1);
		let found = breaks(&base, rust2_c::abi::RULES, &now, "lock");
		assert!(
			found.iter().any(|b| b.what.contains("variant `Lost` is removed")),
			"{:?}",
			found.iter().map(|b| &b.what).collect::<Vec<_>>()
		);
	}

	fn python(abi: &Abi<'_>) -> Result<rust2_py::Output, String> {
		let facade = rust2_ir::Package {
			name: "lock".into(),
			lib: "lock".into(),
			version: "0.1.0".into(),
			dir: "lock".into(),
			features: vec![],
		};
		rust2_py::generate(abi, "lock", &facade, 0)
	}

	#[test]
	fn python_variant_rename_breaks() {
		let variant = |name: &str| crate::ir::Variant {
			name: name.into(),
			discriminant: 0,
			fields: vec![],
			tuple: false,
			on: On::ALL,
		};
		let mut base = api();
		base.objects.push(object("Fault"));
		base.objects[0].variants = vec![variant("Foo_Bar")];
		base.functions[0].err = Some(Type::Object(0));
		let old = python(&Abi::new(&base, "lock")).unwrap();
		assert_eq!(old.names["error Fault / variant Foo_Bar"], "FaultException.FooBar");
		// `FooBar` added, which Python spells as its Rust, takes `FooBar` from the kept
		// variant, whichever comes first.
		let mut now = base.clone();
		now.objects[0].variants.push(variant("FooBar"));

		assert!(
			breaks(&base, rust2_c::abi::RULES, &now, "lock").is_empty(),
			"an added variant passes structurally"
		);
		let abi = Abi::new(&now, "lock");
		let new = python(&abi).unwrap();
		let changes = name_breaks(
			&BTreeMap::from([("Python".into(), old.names)]),
			&BTreeMap::from([("Python".into(), new.names)]),
			&base,
			&abi,
		);
		assert!(
			changes.iter().any(|c| c
				.what
				.contains("`FaultException.FooBar` is now `FaultException.FooBar_`")),
			"{:?}",
			changes.iter().map(|c| &c.what).collect::<Vec<_>>()
		);
	}

	/// A baseline's names of a language the export no longer writes, as one rust2-ffi dropped,
	/// break nothing, while a name the export still writes in a kept language does.
	#[test]
	fn a_dropped_language_breaks_no_name() {
		let mut base = api();
		base.objects.push(object("Fault"));
		base.objects[0].variants = vec![crate::ir::Variant {
			name: "Foo".into(),
			discriminant: 0,
			fields: vec![],
			tuple: false,
			on: On::ALL,
		}];
		base.functions[0].err = Some(Type::Object(0));
		let abi = Abi::new(&base, "lock");
		let python = python(&abi).unwrap().names;
		let dropped = python.clone();
		let changes = |now: BTreeMap<String, String>| {
			name_breaks(
				&BTreeMap::from([("Python".into(), python.clone()), ("Dropped".into(), dropped.clone())]),
				&BTreeMap::from([("Python".into(), now)]),
				&base,
				&abi,
			)
			.into_iter()
			.map(|c| c.what)
			.collect::<Vec<_>>()
		};
		assert_eq!(changes(python.clone()), Vec::<String>::new());
		let mut renamed = python.clone();
		renamed.insert("error Fault / variant Foo".into(), "Renamed".into());
		let found = changes(renamed);
		assert!(
			found
				.iter()
				.any(|w| w.contains("its Python name") && w.contains("is now `Renamed`")),
			"{found:?}"
		);
	}

	/// A case named as a member a trait gives the enum moves out of its way once the enum
	/// has the trait, which the structure accepts and the names report.
	#[test]
	fn a_trait_renaming_a_case_breaks() {
		let variant = |name: &str| crate::ir::Variant {
			name: name.into(),
			discriminant: 0,
			fields: vec![],
			tuple: false,
			on: On::ALL,
		};
		let mut base = api();
		base.enums.push(crate::ir::Enum {
			path: vec!["lock".into(), "Mode".into()],
			shown: vec!["lock".into(), "Mode".into()],
			home: Home {
				krate: "lock_a".into(),
				outside: 1,
			},
			args: vec![],
			span: SourceSpan::DUMMY,
			on: On::ALL,
			docs: String::new(),
			deprecated: None,
			variants: vec![variant("Default"), variant("Debug")],
			exhaustive: true,
			methods: vec![],
			traits: Traits::default(),
			foreign: false,
		});
		base.functions[0].ok = Type::Enum(0);
		let mut now = base.clone();
		now.enums[0].traits.default = true;
		now.enums[0].traits.debug = true;
		assert!(
			breaks(&base, rust2_c::abi::RULES, &now, "lock").is_empty(),
			"an added trait passes structurally"
		);
		let names = |api: &Api| rust2_swift::generate(&Abi::new(api, "lock"), "lock", 0).unwrap().names;
		let changes = name_breaks(
			&BTreeMap::from([("Swift".into(), names(&base))]),
			&BTreeMap::from([("Swift".into(), names(&now))]),
			&base,
			&Abi::new(&now, "lock"),
		);
		assert!(
			changes.iter().any(|c| c.what.contains("`default` is now `default_`")),
			"{:?}",
			changes.iter().map(|c| &c.what).collect::<Vec<_>>()
		);
	}

	/// A method whose JVM name moves past `Object`'s `wait(long)` moves again once a method
	/// added before it takes that name, which only the JVM name the lock records reports. They
	/// take `self`, as a borrow's `_ref` twin of `wait_` would take `wait`'s C twin's name.
	#[test]
	fn a_jvm_rename_breaks() {
		let method = |name: &str| Function {
			path: vec!["lock".into(), "Store".into(), name.into()],
			shown: vec!["lock".into(), "Store".into(), name.into()],
			receiver: Some(crate::ir::Receiver::Owned),
			params: vec![crate::ir::Param {
				name: "ms".into(),
				ty: Type::Int(Int::I64),
				interned: false,
			}],
			..api().functions[0].clone()
		};
		let mut base = api();
		base.objects.push(object("Store"));
		base.objects[0].methods = vec![method("wait")];
		let mut now = base.clone();
		now.objects[0].methods.insert(0, method("wait_"));
		assert!(
			breaks(&base, rust2_c::abi::RULES, &now, "lock").is_empty(),
			"an added method passes structurally"
		);
		let names = |api: &Api| rust2_kt::generate(&Abi::new(api, "lock"), "lock", 0).unwrap().names;
		let changes = name_breaks(
			&BTreeMap::from([("Kotlin".into(), names(&base))]),
			&BTreeMap::from([("Kotlin".into(), names(&now))]),
			&base,
			&Abi::new(&now, "lock"),
		);
		assert!(
			changes
				.iter()
				.any(|c| c.what.contains("/ jvm: its Kotlin name `wait_` is now `wait__`")),
			"{:?}",
			changes.iter().map(|c| &c.what).collect::<Vec<_>>()
		);
	}

	fn object(name: &str) -> crate::ir::Object {
		crate::ir::Object {
			path: vec!["lock".into(), name.into()],
			shown: vec!["lock".into(), name.into()],
			home: Home {
				krate: "lock_a".into(),
				outside: 1,
			},
			args: vec![],
			span: SourceSpan::DUMMY,
			on: On::ALL,
			docs: String::new(),
			deprecated: None,
			sync: true,
			send: true,
			copy: false,
			shared: false,
			trivial_drop: false,
			lifetimes: 0,
			methods: vec![],
			traits: Traits::default(),
			variants: vec![],
			foreign: false,
			opaque: None,
		}
	}

	#[test]
	fn tuple_c_rename_breaks() {
		let mut base = api();
		base.objects.push(object("A_B"));
		base.functions[0].ok = Type::Option(Box::new(Type::Tuple(vec![Type::Object(0), Type::Int(Int::U64)])));
		let mut now = base.clone();
		now.records.push(record("B_u64", "lock_a"));
		let mut object = now.objects[0].clone();
		object.path[1] = "A".into();
		object.shown = object.path.clone();
		now.objects.push(object);
		let mut function = now.functions[0].clone();
		function.path[1] = "extra".into();
		function.shown = function.path.clone();
		function.ok = Type::Option(Box::new(Type::Tuple(vec![Type::Object(1), Type::Record(0)])));
		now.functions.push(function);
		let structural = breaks(&base, rust2_c::abi::RULES, &now, "lock");
		assert_eq!(structural.len(), 1);
		assert!(structural[0].what.contains("its C name"));
	}

	/// A future whose output's stem another output takes, as a record `tuple_u8_X` spells
	/// that of `(u8, X_)`, breaks: C's calls of its setter now set another type.
	#[test]
	fn output_stem_taken_breaks() {
		let future = |ok: Type| Type::ValueFuture(Box::new(crate::ir::FutureOutput { ok, err: None }));
		let mut base = api();
		base.records = vec![record("X_", "lock_a"), record("tuple_u8_X", "lock_a")];
		base.functions[0].params = vec![crate::ir::Param {
			name: "future".into(),
			ty: future(Type::Tuple(vec![Type::Int(Int::U8), Type::Record(0)])),
			interned: false,
		}];
		let mut now = base.clone();
		let mut function = now.functions[0].clone();
		function.path[1] = "first".into();
		function.shown = function.path.clone();
		function.params[0].ty = future(Type::Record(1));
		now.functions.push(function);
		let structural = breaks(&base, rust2_c::abi::RULES, &now, "lock");
		assert!(
			structural
				.iter()
				.any(|b| b.what.contains("`lock_tuple_u8_X` is now `lock_tuple_u8_X_2`")),
			"{:?}",
			structural.iter().map(|b| &b.what).collect::<Vec<_>>()
		);
	}

	/// A future of an output whose spelling another's shares, as `Vec<u8>`'s and `Bytes`'s,
	/// added beside it, is no break: each keeps its stem.
	#[test]
	fn an_added_output_spelled_alike_is_no_break() {
		let future = |ok: Type| Type::ValueFuture(Box::new(crate::ir::FutureOutput { ok, err: None }));
		let mut base = api();
		base.functions[0].params = vec![crate::ir::Param {
			name: "future".into(),
			ty: future(Type::Bytes),
			interned: false,
		}];
		let mut now = base.clone();
		let mut function = now.functions[0].clone();
		function.path[1] = "framed".into();
		function.shown = function.path.clone();
		function.params[0].ty = future(Type::Vec);
		now.functions.push(function);
		let structural = breaks(&base, rust2_c::abi::RULES, &now, "lock");
		assert!(
			structural.is_empty(),
			"{:?}",
			structural.iter().map(|b| &b.what).collect::<Vec<_>>()
		);
	}

	#[test]
	fn go_package_names_are_locked() {
		let mut api = Api::of(vec![]);
		api.crates = vec!["lock_foobar".into()];
		let base = api.clone();
		let old = rust2_go::generate(&Abi::new(&api, "lock"), "lock", 0, "lock").unwrap();
		assert_eq!(old.names["crate lock_foobar"], "foobar");
		api.crates.insert(0, "lock_foo_bar".into());
		let abi = Abi::new(&api, "lock");
		let new = rust2_go::generate(&abi, "lock", 0, "lock").unwrap();
		assert_eq!(new.names["crate lock_foobar"], "foobar_");
		assert!(new.files.iter().any(|(path, _)| path == "foobar_/foobar_.go"));
		let breaks = name_breaks(
			&BTreeMap::from([("Go".into(), old.names)]),
			&BTreeMap::from([("Go".into(), new.names)]),
			&base,
			&abi,
		);
		assert_eq!(breaks.len(), 1);
		assert!(breaks[0].what.contains("its Go name `foobar` is now `foobar_`"));
	}

	#[test]
	fn go_error_owner_is_locked() {
		let mut base = api();
		base.records = vec![record("A", "lock_a"), record("B", "lock_b")];
		base.functions[0].err = Some(Type::Tuple(vec![Type::Record(0), Type::Record(1)]));
		let old = rust2_go::generate(&Abi::new(&base, "lock"), "lock", 0, "lock").unwrap();
		let mut now = base.clone();
		now.crates.reverse();
		let abi = Abi::new(&now, "lock");
		let new = rust2_go::generate(&abi, "lock", 0, "lock").unwrap();
		let wrapper = |files: &Vec<(String, String)>| {
			files
				.iter()
				.find(|(_, code)| code.contains("type TupleABError struct"))
				.unwrap()
				.0
				.clone()
		};
		assert_eq!(wrapper(&old.files), "b/b.go");
		assert_eq!(wrapper(&new.files), "a/a.go");
		assert!(breaks(&base, rust2_c::abi::RULES, &now, "lock").is_empty());
		let changes = name_breaks(
			&BTreeMap::from([("Go".into(), old.names)]),
			&BTreeMap::from([("Go".into(), new.names)]),
			&base,
			&abi,
		);
		assert_eq!(changes.len(), 1);
		assert!(changes[0].what.contains("lock_b"));
		assert!(changes[0].what.contains("lock_a"));
	}

	/// Against an unstamped baseline, a checked noncopyable type's `debugDescription` threw;
	/// once the export throws the type as an error, Swift makes it a class whose
	/// `debugDescription` witnesses `CustomDebugStringConvertible` and traps, which breaks.
	#[test]
	fn legacy_throw_becoming_a_trap_breaks() {
		let mut base = api();
		let mut gauge = object("Gauge");
		gauge.sync = false;
		gauge.traits.debug = true;
		base.objects.push(gauge);
		let trap = |found: Vec<Break>| found.iter().any(|b| b.what.contains("predates Swift trapping"));
		assert!(
			!trap(breaks(&base, 0, &base, "lock")),
			"a noncopyable struct's text throws still"
		);
		let mut now = base.clone();
		now.functions[0].err = Some(Type::Object(0));
		assert!(trap(breaks(&base, 0, &now, "lock")));
		assert!(!trap(breaks(&base, rust2_c::abi::RULES, &now, "lock")));
	}

	/// Against a baseline from before rules 7, whatever names a type C++ now checks once
	/// breaks, and in Go, whatever names or takes a path or an array, however deep.
	#[test]
	fn legacy_unchecked_types_break() {
		let array = |inner| Type::List(Collection::Array(2), Box::new(inner));
		let field = |ty: Type| crate::ir::Field {
			name: "held".into(),
			docs: String::new(),
			deprecated: None,
			ty,
		};
		let param = |ty: Type| crate::ir::Param {
			name: "v".into(),
			ty,
			interned: false,
		};
		let found = |api: &Api, rules: u32| {
			let found: Vec<String> = breaks(api, rules, api, "lock").into_iter().map(|b| b.what).collect();
			let names = |what: &str, language: &str| {
				(found.iter()).any(|b| b.starts_with(what) && b.contains(&format!("predates {language}'s")))
			};
			let of = |what: &str| (names(what, "C++"), names(what, "Go"));
			let function = format!("fn `{}`", api.functions[0].shown.join("::"));
			(of(&function), of("struct `lock::Held`"))
		};
		for (ty, cpp, go) in [
			(Type::String, true, false),
			(Type::Char, true, false),
			(Type::Duration, true, false),
			(Type::NonZero(Int::U8), true, false),
			(Type::NonZeroU128, true, false),
			(Type::Reader, true, false),
			(Type::Option(Box::new(Type::PathBuf)), true, true),
			(array(Type::Int(Int::U16)), false, true),
			(array(Type::String), true, true),
			(Type::Array(2), false, false),
			(Type::Vec, false, false),
			(Type::Int(Int::U8), false, false),
		] {
			let mut base = api();
			base.functions[0].ok = ty.clone();
			assert_eq!(found(&base, 6).0, (cpp, go), "a return of {ty:?}");
			assert_eq!(
				found(&base, rust2_c::abi::RULES).0,
				(false, false),
				"a current baseline's {ty:?}"
			);
			// Taken in a record, whose own field names it, and which only Go's call checked.
			let mut base = api();
			base.records = vec![record("Held", "lock_a")];
			base.records[0].fields = vec![field(ty.clone())];
			base.functions[0].params = vec![param(Type::Record(0))];
			base.functions[0].ok = Type::Unit;
			assert_eq!(found(&base, 6), ((false, go), (cpp, go)), "a record of {ty:?}");
			// Returned in one, which its call never checked.
			base.functions[0].params.clear();
			base.functions[0].ok = Type::Record(0);
			assert_eq!(found(&base, 6).0, (false, false), "a returned record of {ty:?}");
		}
	}

	/// A `_ref` twin and `<T>_as_ref` depend on facts of the object and the lenders, so an
	/// edit that deletes them or moves what crosses as a `std_ref` breaks.
	#[test]
	fn a_lost_or_reshaped_twin_breaks() {
		let mut base = api();
		let mut book = object("Book");
		let mut pick = base.functions[0].clone();
		pick.path = vec!["lock".into(), "Book".into(), "pick".into()];
		pick.shown = pick.path.clone();
		pick.receiver = Some(crate::ir::Receiver::Ref);
		pick.params = vec![crate::ir::Param {
			name: "key".into(),
			ty: Type::Ref(crate::ir::Mutability::Not, Box::new(Type::Str)),
			interned: false,
		}];
		pick.ok = Type::Ref(crate::ir::Mutability::Not, Box::new(Type::Object(0)));
		pick.lenders = vec![crate::ir::Arg::Receiver];
		book.methods.push(pick);
		base.objects.push(book);
		let whats = |found: Vec<Break>| found.into_iter().map(|b| b.what).collect::<Vec<_>>();
		assert!(whats(breaks(&base, rust2_c::abi::RULES, &base, "lock")).is_empty());
		let old = whats(breaks(&base, 1, &base, "lock"));
		assert!(
			old.iter().any(|w| w
				.contains("checked borrows: self, what it returns, and now self, key (view or loan), what it returns")),
			"{old:?}"
		);

		let old = whats(breaks(&base, 3, &base, "lock"));
		assert!(
			old.iter()
				.any(|w| w.contains("self, key, what it returns, and now self, key (view or loan), what it returns")),
			"{old:?}"
		);
		let mut tied = base.clone();
		tied.objects[0].methods[0].lenders.push(crate::ir::Arg::Param(0));
		let found = whats(breaks(&base, rust2_c::abi::RULES, &tied, "lock"));
		assert!(
			found
				.iter()
				.any(|w| w.contains("self, key (view or loan), what it returns, and now self, key, what it returns")),
			"{found:?}"
		);

		let mut copied = base.clone();
		copied.objects[0].copy = true;
		let found = whats(breaks(&base, rust2_c::abi::RULES, &copied, "lock"));
		for lost in [
			"fn `as_ref` of type `lock::Book`: it is removed",
			"checked borrows: self, key (view or loan), what it returns, and now key (view or loan)",
		] {
			assert!(found.iter().any(|w| w.contains(lost)), "{found:?}");
		}

		let mut widened = base.clone();
		widened.objects[0].methods[0].lenders.push(crate::ir::Arg::Unpassed);
		let found = whats(breaks(&base, rust2_c::abi::RULES, &widened, "lock"));
		assert!(
			found.iter().any(|w| w.contains(
				"checked borrows: self, key (view or loan), what it returns, and now self, key (view or loan)"
			)),
			"{found:?}"
		);

		let mut bytes_ret = base.clone();
		bytes_ret.objects[0].methods[0].ok = Type::Ref(crate::ir::Mutability::Not, Box::new(Type::Bytes));
		let old = whats(breaks(&bytes_ret, 4, &bytes_ret, "lock"));
		assert!(
			old.iter().any(|w| w.contains(
				"checked borrows: self, key (view or loan), what it returns, and now self, key (view or loan), what it returns (bytes)"
			)),
			"{old:?}"
		);
	}

	#[test]
	fn slot_lenders_compare_when_known() {
		use crate::ir::{Arg, Loan};
		let mut f = api().functions.remove(0);
		f.ok = Type::Tuple(vec![Type::Ref(crate::ir::Mutability::Not, Box::new(Type::Str)); 2]);
		let old = f.clone();
		f.loans = vec![
			Loan {
				lenders: vec![Arg::Param(0)],
				converted: false,
				strict: false,
			},
			Loan {
				lenders: vec![Arg::Param(1)],
				converted: false,
				strict: false,
			},
		];
		assert!(signature(&old, &f).is_empty());
		let mut swapped = f.clone();
		swapped.loans.reverse();
		assert!(!signature(&f, &swapped).is_empty());
	}

	/// A method named as a std trait's function steps past it, and its `_ref` twin past the
	/// trait's twin, while the type keeps its name.
	#[test]
	fn a_trait_twin_keeps_its_type_s_name() {
		let mut api = api();
		let mut logger = object("Logger");
		logger.traits.debug = true;
		let mut debug = api.functions[0].clone();
		debug.path = vec!["lock".into(), "Logger".into(), "debug".into()];
		debug.shown = debug.path.clone();
		debug.receiver = Some(crate::ir::Receiver::Ref);
		logger.methods.push(debug);
		api.objects.push(logger);
		// Use the owning crate's prefix so its method and the generated
		// trait helper compete for the same name.
		let abi = Abi::new(&api, "lock_a");
		assert_eq!(abi.object(0), "lock_a_Logger");
		let owner = Ty::Handle {
			name: abi.object(0),
			constant: false,
		};
		let method = &api.objects[0].methods[0];
		let twin = abi.twin(method, Some(&owner)).expect("a twin of a `&self` method");
		assert_eq!(abi.export(method, Some(&owner)).call.name, "lock_a_Logger_debug_2");
		assert_eq!(twin.export.call.name, "lock_a_Logger_debug_2_ref");
	}

	#[test]
	fn ties_is_not_a_break() {
		let base = api();
		let mut now = base.clone();
		now.functions[0].ties = true;
		assert!(breaks(&base, rust2_c::abi::RULES, &now, "lock").is_empty());
	}
}
