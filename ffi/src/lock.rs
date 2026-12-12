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

use std::collections::{BTreeMap, BTreeSet};

use rust2_ir::SourceSpan;

use crate::abi::{Abi, Ty};
use crate::ir::{Access, Api, Constant, Function, Literal, On, Opaque, Order, Traits, Type};
use crate::merge::{self, Maps};

pub(crate) use rust2_ir::Names;

/// A generator's names for exported types, translated from C keys to stable item keys.
pub(crate) fn types(abi: &Abi<'_>, classes: &std::collections::HashMap<String, String>) -> BTreeMap<String, String> {
	let api = abi.api;
	let records = api.records.iter().enumerate().map(|(i, r)| (abi.record(i), &r.shown));
	let enums = api
		.enums
		.iter()
		.enumerate()
		.map(|(i, e)| (abi.enumeration(i), &e.shown));
	let objects = api.objects.iter().enumerate().map(|(i, o)| (abi.object(i), &o.shown));
	let callbacks = api
		.callbacks
		.iter()
		.enumerate()
		.map(|(i, c)| (abi.callback(i), &c.path));
	records
		.chain(enums)
		.chain(objects)
		.chain(callbacks)
		.filter_map(|(c, path)| classes.get(&c).map(|name| (type_key(path), name.clone())))
		.collect()
}

/// Record names made for enum variants by a generator's collision rules.
///
/// `variant` gives a variant's name by its enum's C name and its Rust name, if it has one.
pub(crate) fn variants(
	abi: &Abi<'_>,
	names: &mut BTreeMap<String, String>,
	variant: impl Fn(&str, &str) -> Option<String>,
) {
	for (i, e) in abi.api.enums.iter().enumerate() {
		for v in &e.variants {
			if let Some(name) = variant(&abi.enumeration(i), &v.name) {
				self::variant(names, &e.shown, &v.name, &name);
			}
		}
	}
}

/// Record the name a binding gives the field `field` of the record at `owner`.
pub(crate) fn field(names: &mut BTreeMap<String, String>, owner: &[String], field: &str, name: &str) {
	names.insert(field_key(owner, field), name.to_string());
}

/// The key [`field`] records the name of the field `field` of the record at `owner` under.
pub(crate) fn field_key(owner: &[String], field: &str) -> String {
	format!("{} / field {field}", type_key(owner))
}

/// Record the name a binding gives the variant `variant` of the enum at `owner`.
pub(crate) fn variant(names: &mut BTreeMap<String, String>, owner: &[String], variant: &str, name: &str) {
	names.insert(format!("{} / variant {variant}", type_key(owner)), name.to_string());
}

/// Record the name a binding gives the field `field` of the data variant `variant`.
pub(crate) fn variant_field(
	names: &mut BTreeMap<String, String>,
	owner: &[String],
	variant: &str,
	field: &str,
	name: &str,
) {
	let key = format!("{} / variant {variant} / field {field}", type_key(owner));
	names.insert(key, name.to_string());
}

/// Record the name a binding gives the member of the std trait `t`, such as `Clone`, on the
/// type at `owner`, keyed by the trait, since each exports one member a binding names.
pub(crate) fn trait_member(names: &mut BTreeMap<String, String>, owner: &[String], t: &str, name: &str) {
	names.insert(format!("{} / {t}", type_key(owner)), name.to_string());
}

/// Record the name a binding gives the tuple of `elements`, keyed by its Rust spelling.
pub(crate) fn tuple(names: &mut BTreeMap<String, String>, abi: &Abi<'_>, elements: &[Type], name: &str) {
	let key = format!("tuple {}", abi.spell(&Type::Tuple(elements.to_vec())));
	names.insert(key, name.to_string());
}

/// Record the final public name of a function or field accessor.
pub(crate) fn function(names: &mut BTreeMap<String, String>, function: &Function, name: &str) {
	names.insert(function_key(function), name.to_string());
}

/// The shared exception identity after references lose ownership. `Abi::key` already folds
/// references and borrowed strings everywhere but a tuple, which `Abi::spell` spells itself.
pub(crate) fn error_key(abi: &Abi<'_>, ty: &Type) -> String {
	fn owned(ty: &Type) -> Type {
		match ty {
			Type::Ref(_, inner) => owned(inner),
			Type::Tuple(elements) => Type::Tuple(elements.iter().map(owned).collect()),
			ty => ty.clone(),
		}
	}
	format!("error {}", abi.spell(&owned(ty)))
}

/// Record `name`, the exception class an error of type `err` throws as, which the language
/// holds as `native`. One error key may name several classes, as Kotlin's `UShortArray` and
/// `List<UShort>` both spell `vec_u16`, so each is known by its native type too: a type
/// added beside it adds a class rather than renaming one, and a class that loses its name to
/// it is a rename. The key alone names the last, as a baseline from before knew it. A
/// generator's spelling of `native` may change, so [`name_breaks`] holds the key alone, or a
/// native type gone from it, kept while any class of the key still bears its name.
pub(crate) fn exception(names: &mut BTreeMap<String, String>, abi: &Abi<'_>, err: &Type, native: &str, name: &str) {
	let key = error_key(abi, err);
	names.insert(format!("{key} / as {native}"), name.to_string());
	names.insert(key, name.to_string());
}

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
				&& (current.range(format!("{owner} / as ")..))
					.take_while(|(k, _)| k.starts_with(&format!("{owner} / as ")))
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
	/// The item's span in the export, or the baseline's if the export lacks it, or none.
	pub(crate) span: SourceSpan,
	/// The item, then each way it breaks.
	pub(crate) what: String,
}

/// Every break of `base`, the baseline exported under the C ABI's rules `rules` (see
/// [`crate::abi::RULES`]), by `now`, the export's API, both prefixed `prefix`.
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
			span: SourceSpan::DUMMY,
			what: format!("library `{root}`: it is now `{prefix}`, which every path and C name starts with"),
		}];
	}
	let base = Index::new(base, prefix);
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
			breaks.push(Break { span, what });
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
				"what crosses as a std_ref: {}, and now {}",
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
			breaks.push(Break { span: *span, what });
		}
	}
	// A function whose signature changed reports that; one that kept it reports each future
	// whose stem, the C names its caller's poll and setter spell, moved.
	for (key, (ours, _)) in &base.futures {
		let Some((theirs, span)) = now.futures.get(key).filter(|(theirs, _)| theirs.len() == ours.len()) else {
			continue;
		};
		let moved: Vec<String> = (ours.iter().zip(theirs))
			.filter(|(a, b)| a != b)
			.map(|(a, b)| format!("`{a}` is now `{b}`"))
			.collect();
		if !moved.is_empty() {
			breaks.push(Break {
				span: *span,
				what: format!(
					"{key}: the stem of the C names of a future it takes: {}",
					moved.join(", ")
				),
			});
		}
	}
	breaks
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
	/// For a `_ref` twin, which of its arguments and return cross as a `std_ref`.
	refs: String,
}

/// An API's items, each by its key: its kind and Rust path with its instance's arguments.
struct Index<'a> {
	api: &'a Api,
	entries: BTreeMap<String, Entry<'a>>,
	/// Each tuple's struct by its Rust spelling: its C name, and a function that takes or
	/// returns it.
	tuples: BTreeMap<String, (String, SourceSpan)>,
	/// Each function taking a future C implements of a value, by its key: the stem of each
	/// such future's C names, in the order its signature names them, and its span. Two
	/// outputs a stem spells alike are numbered in the order the export meets them, so one
	/// may take another's.
	futures: BTreeMap<String, (Vec<String>, SourceSpan)>,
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
						c: crate::abi::join(&c, made),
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
		let futures = (api.functions.iter())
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
			futures,
			checked: abi.checked.clone(),
			structs: crate::swift::structs(abi),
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
		let mut refs: Vec<&str> = (call.params.iter())
			.filter(|(_, ty)| *ty == Ty::Ref)
			.map(|(name, _)| name.as_str())
			.collect();
		if call.ret == Ty::Ref || call.params.iter().any(|(_, ty)| *ty == Ty::Out(Box::new(Ty::Ref))) {
			refs.push("what it returns");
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

/// A type's key: one for every kind, so a type that becomes another kind is changed.
pub(crate) fn type_key(path: &[String]) -> String {
	format!("type {}", path.join("::"))
}

/// A function or accessor identity, independent of its generated name.
pub(crate) fn function_key(function: &Function) -> String {
	let kind = match function.access {
		Access::Field { set: false, .. } => "get",
		Access::Field { set: true, .. } => "set",
		_ => "fn",
	};
	format!("{kind} {}", function.shown.join("::"))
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
				leaf: false,
				ties: false,
				lenders: Vec::new(),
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
			breaks(&base, crate::abi::RULES, &now, "lock").is_empty(),
			"a target with it passes"
		);
		now.constants[0].on = On(0b01);
		let whats = |found: Vec<Break>| found.into_iter().map(|b| b.what).collect::<Vec<_>>();
		let found = whats(breaks(&base, crate::abi::RULES, &now, "lock"));
		assert!(
			found
				.iter()
				.any(|w| w.contains("it is now on a, so a binding declares it as a getter")),
			"{found:?}"
		);
		let found = whats(breaks(&now, crate::abi::RULES, &base, "lock"));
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
			breaks(&base, crate::abi::RULES, &now, "lock").is_empty(),
			"an added variant passes"
		);
		now.objects[0].variants.remove(1);
		let found = breaks(&base, crate::abi::RULES, &now, "lock");
		assert!(
			found.iter().any(|b| b.what.contains("variant `Lost` is removed")),
			"{:?}",
			found.iter().map(|b| &b.what).collect::<Vec<_>>()
		);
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
		let old = crate::python::generate(&Abi::new(&base, "lock"), "lock", 0).unwrap();
		assert_eq!(old.names["error Fault / variant Foo_Bar"], "FaultException.FooBar");
		// `FooBar` added, which Python spells as its Rust, takes `FooBar` from the kept
		// variant, whichever comes first.
		let mut now = base.clone();
		now.objects[0].variants.push(variant("FooBar"));

		assert!(
			breaks(&base, crate::abi::RULES, &now, "lock").is_empty(),
			"an added variant passes structurally"
		);
		let abi = Abi::new(&now, "lock");
		let new = crate::python::generate(&abi, "lock", 0).unwrap();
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
		let python = crate::python::generate(&abi, "lock", 0).unwrap().names;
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
			breaks(&base, crate::abi::RULES, &now, "lock").is_empty(),
			"an added trait passes structurally"
		);
		let names = |api: &Api| crate::swift::generate(&Abi::new(api, "lock"), "lock", 0).unwrap().names;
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
			breaks(&base, crate::abi::RULES, &now, "lock").is_empty(),
			"an added method passes structurally"
		);
		let names = |api: &Api| {
			crate::kotlin::generate(&Abi::new(api, "lock"), "lock", 0)
				.unwrap()
				.names
		};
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
			lifetimes: 0,
			methods: vec![],
			traits: Traits::default(),
			variants: vec![],
			foreign: false,
			opaque: None,
		}
	}

	#[test]
	fn tuple_c_rename_is_reported_once() {
		let mut base = api();
		base.objects.push(object("A_B"));
		base.functions[0].ok = Type::Option(Box::new(Type::Tuple(vec![Type::Object(0), Type::Int(Int::U64)])));
		let old = crate::swift::generate(&Abi::new(&base, "lock"), "lock", 0).unwrap();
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
		let abi = Abi::new(&now, "lock");
		let new = crate::swift::generate(&abi, "lock", 0).unwrap();
		let key = "tuple (A_B, u64)";
		assert_ne!(old.names[key], new.names[key]);
		let structural = breaks(&base, crate::abi::RULES, &now, "lock");
		assert_eq!(structural.len(), 1);
		assert!(structural[0].what.contains("its C name"));
		let extra = name_breaks(
			&BTreeMap::from([("Swift".into(), old.names)]),
			&BTreeMap::from([("Swift".into(), new.names)]),
			&base,
			&abi,
		);
		assert!(
			extra.is_empty(),
			"{:?}",
			extra.iter().map(|b| &b.what).collect::<Vec<_>>()
		);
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
		let structural = breaks(&base, crate::abi::RULES, &now, "lock");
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
		let structural = breaks(&base, crate::abi::RULES, &now, "lock");
		assert!(
			structural.is_empty(),
			"{:?}",
			structural.iter().map(|b| &b.what).collect::<Vec<_>>()
		);
	}

	#[test]
	fn go_error_owner_is_locked() {
		let mut base = api();
		base.records = vec![record("A", "lock_a"), record("B", "lock_b")];
		base.functions[0].err = Some(Type::Tuple(vec![Type::Record(0), Type::Record(1)]));
		let old = crate::go::generate(&Abi::new(&base, "lock"), "lock", 0, "lock").unwrap();
		let mut now = base.clone();
		now.crates.reverse();
		let abi = Abi::new(&now, "lock");
		let new = crate::go::generate(&abi, "lock", 0, "lock").unwrap();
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
		assert!(breaks(&base, crate::abi::RULES, &now, "lock").is_empty());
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
		assert!(!trap(breaks(&base, crate::abi::RULES, &now, "lock")));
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
		assert!(whats(breaks(&base, crate::abi::RULES, &base, "lock")).is_empty());

		let mut copied = base.clone();
		copied.objects[0].copy = true;
		let found = whats(breaks(&base, crate::abi::RULES, &copied, "lock"));
		for lost in [
			"fn `as_ref` of type `lock::Book`: it is removed",
			"the `_ref` twin of fn `lock::Book::pick`: it is removed",
		] {
			assert!(found.iter().any(|w| w.contains(lost)), "{found:?}");
		}

		let mut widened = base.clone();
		widened.objects[0].methods[0].lenders.push(crate::ir::Arg::Param(0));
		let found = whats(breaks(&base, crate::abi::RULES, &widened, "lock"));
		assert!(
			found
				.iter()
				.any(|w| w.contains("what crosses as a std_ref: self, what it returns, and now self")),
			"{found:?}"
		);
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
		let abi = Abi::new(&api, "lock");
		assert_eq!(abi.object(0), "lock_Logger");
		let owner = Ty::Handle {
			name: abi.object(0),
			constant: false,
		};
		let method = &api.objects[0].methods[0];
		let twin = abi.twin(method, Some(&owner)).expect("a twin of a `&self` method");
		assert_eq!(abi.export(method, Some(&owner)).call.name, "lock_Logger_debug_2");
		assert_eq!(twin.export.call.name, "lock_Logger_debug_2_ref");
	}

	#[test]
	fn ties_is_not_a_break() {
		let base = api();
		let mut now = base.clone();
		now.functions[0].ties = true;
		assert!(breaks(&base, crate::abi::RULES, &now, "lock").is_empty());
	}
}
