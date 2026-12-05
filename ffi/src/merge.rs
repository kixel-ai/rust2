//! One API for several targets: each target's, collected by its own check, merged into the
//! union of their items, each marked with the targets it compiles on.
//!
//! An item two targets both compile must be the same on each, since one binding declares
//! it once; one that differs, such as a function taking `u32` on one and `u64` on another,
//! a record with a field only one has, or a constant of another value, is refused at its
//! span, naming both targets. An enum's variants merge as its items do, each on its own
//! targets, so a value of a variant its target lacks is refused when it crosses.

use std::path::{Path, PathBuf};

use rustc_span::{DUMMY_SP, Span};

use crate::ir::{
	Access, Api, Callback, Constant, Enum, Field, Function, Home, Object, On, Read, Record, TaskKind, Traits, Type,
	Variant,
};

/// A target's API, as a check writes it for the export of several targets.
#[derive(serde::Serialize, serde::Deserialize)]
pub(crate) struct Target {
	/// Names are present only in a complete export, after all targets merge.
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub(crate) names: Option<crate::lock::Names>,
	/// The facade's package, which every target's must share.
	pub(crate) package: String,
	/// The features the facade compiled with, which every target's must share, since the
	/// crate enables one set.
	pub(crate) features: Vec<String>,
	/// The C ABI's rules the export followed, [`crate::abi::RULES`] when it wrote this; 0 in
	/// one from before they were stamped.
	#[serde(default)]
	pub(crate) rules: u32,
	pub(crate) api: Api,
}

impl Target {
	/// Write it to `path`, with each span as its file and offsets, the file relative to the
	/// first of the roots it is in.
	pub(crate) fn write(&self, path: &Path, spans: &span::Spans<'_>) -> Result<(), String> {
		let json = span::with(spans, || serde_json::to_string(self))
			.map_err(|err| format!("writing {}: {err}", path.display()))?;
		crate::driver::write(path, &json)
	}

	/// Read what [`Self::write`] wrote, with each span loaded from its file, or none where
	/// its file is not on this host as it was.
	pub(crate) fn read(path: &Path, spans: &span::Spans<'_>) -> Result<Self, String> {
		let json = std::fs::read_to_string(path).map_err(|err| format!("reading {}: {err}", path.display()))?;
		span::with(spans, || serde_json::from_str(&json)).map_err(|err| format!("reading {}: {err}", path.display()))
	}
}

/// An item two targets compile differently, which one binding cannot serve: what it is,
/// then each target with its span there.
pub(crate) struct Differs {
	pub(crate) what: String,
	pub(crate) first: (String, Span),
	pub(crate) second: (String, Span),
}

/// The APIs of several targets, one each, merged into one serving them all, with every
/// item that differs between two of them.
pub(crate) fn merge(mut apis: Vec<Api>) -> (Api, Vec<Differs>) {
	apis.sort_by(|a, b| a.targets.cmp(&b.targets));
	let targets: Vec<String> = apis.iter().flat_map(|api| api.targets.clone()).collect();
	let mut apis = apis.into_iter().enumerate().map(|(i, mut api)| {
		mark(&mut api, On(1 << i));
		api
	});
	let mut merged = Merged {
		api: apis.next().expect("an export has a target"),
		differs: Vec::new(),
		renumbered: Vec::new(),
	};
	merged.api.targets = targets;
	for api in apis {
		merged.add(api);
	}
	merged.finish()
}

/// Mark every item of `api` as on `on`.
fn mark(api: &mut Api, on: On) {
	let functions = |methods: &mut [Function]| methods.iter_mut().for_each(|m| m.on = on);
	for record in &mut api.records {
		record.on = on;
		functions(&mut record.methods);
	}
	for e in &mut api.enums {
		e.on = on;
		e.variants.iter_mut().for_each(|v| v.on = on);
		functions(&mut e.methods);
	}
	for object in &mut api.objects {
		object.on = on;
		object.variants.iter_mut().for_each(|v| v.on = on);
		functions(&mut object.methods);
	}
	for callback in &mut api.callbacks {
		callback.on = on;
		functions(&mut callback.methods);
	}
	functions(&mut api.functions);
	api.constants.iter_mut().for_each(|c| c.on = on);
}

struct Merged {
	api: Api,
	differs: Vec<Differs>,
	/// Each variant whose discriminant differs between two targets, with its enum: an
	/// error only if the merged enum is plain, whose C values are its discriminants.
	renumbered: Vec<(usize, Differs)>,
}

/// Where each type of the API being added lands among the merged API's.
#[derive(Default)]
pub(crate) struct Maps {
	pub(crate) records: Vec<usize>,
	pub(crate) enums: Vec<usize>,
	pub(crate) objects: Vec<usize>,
	pub(crate) callbacks: Vec<usize>,
}

impl Maps {
	/// Each index `find` finds an equal item at, and past `len` for each it does not, in order.
	fn of<T>(items: &[T], len: usize, find: impl Fn(&T) -> Option<usize>) -> Vec<usize> {
		let mut next = len;
		(items.iter())
			.map(|item| {
				find(item).unwrap_or_else(|| {
					next += 1;
					next - 1
				})
			})
			.collect()
	}

	pub(crate) fn ty(&self, ty: &mut Type) {
		match ty {
			Type::Record(i) => *i = self.records[*i],
			Type::Enum(i) => *i = self.enums[*i],
			Type::Object(i) => *i = self.objects[*i],
			Type::Callback(i, _) => *i = self.callbacks[*i],
			Type::List(_, inner) | Type::Option(inner) | Type::Box(inner) | Type::Ref(_, inner) => self.ty(inner),
			Type::Closure(closure) => {
				closure.params.iter_mut().for_each(|p| self.ty(p));
				self.ty(&mut closure.ok);
				if let Some(err) = &mut closure.err {
					self.ty(err);
				}
			}
			Type::Tuple(elements) => elements.iter_mut().for_each(|e| self.ty(e)),
			_ => {}
		}
	}

	pub(crate) fn types(&self, types: &mut [Type]) {
		types.iter_mut().for_each(|ty| self.ty(ty));
	}

	pub(crate) fn fields(&self, fields: &mut [Field]) {
		fields.iter_mut().for_each(|f| self.ty(&mut f.ty));
	}

	pub(crate) fn function(&self, f: &mut Function) {
		f.params.iter_mut().for_each(|p| self.ty(&mut p.ty));
		self.ty(&mut f.ok);
		if let Some(err) = &mut f.err {
			self.ty(err);
		}
		if let Some(TaskKind::Made { object, .. }) = f.task.as_mut().map(|task| &mut task.kind) {
			*object = self.objects[*object];
		}
		if let Some(instance) = &mut f.instance {
			instance.args.iter_mut().flatten().for_each(|ty| self.ty(ty));
			self.types(&mut instance.named);
		}
	}

	pub(crate) fn functions(&self, functions: &mut [Function]) {
		functions.iter_mut().for_each(|f| self.function(f));
	}
}

/// `ours` with each link `theirs` resolves too: a link to an item one target lacks resolves
/// only where it has it, and each binding drops the links it cannot follow. Docs that
/// differ in more than links, as `cfg_attr` can make them, keep the side that resolves more.
fn linked(ours: &mut String, theirs: String) {
	if let Some(merged) = crate::doc::merge(ours, &theirs) {
		*ours = merged;
		return;
	}
	let links = |docs: &str| docs.matches(crate::doc::LINK).count();
	if links(&theirs) > links(ours) {
		*ours = theirs;
	}
}

/// `item` with what may differ between targets alike cleared: its span, docs, deprecation, targets,
/// and `clear`'s, which clears its members, compared on their own.
fn bare<T: Clone>(item: &T, clear: impl Fn(&mut T)) -> T {
	let mut item = item.clone();
	clear(&mut item);
	item
}

/// Whether two functions read alike, which a field's two targets do whichever way its
/// layout makes each getter read it.
fn same_access(a: &Access, b: &Access) -> bool {
	match (a, b) {
		(
			Access::Field { set, through, .. },
			Access::Field {
				set: other,
				through: through_other,
				..
			},
		) => set == other && through == through_other,
		_ => a == b,
	}
}

pub(crate) fn bare_function(f: &Function) -> Function {
	bare(f, |f| {
		f.span = DUMMY_SP;
		f.docs.clear();
		f.deprecated = None;
		f.on = On::ALL;
		// Merged apart, as a trait's leaves are.
		f.leaf = false;
		// Merged to the greatest, as a target's layout may decide it.
		if let Access::Field {
			read, unfrozen, copy, ..
		} = &mut f.access
		{
			*read = Read::Borrow;
			*unfrozen = false;
			*copy = false;
		}
	})
}

pub(crate) fn bare_record(r: &Record) -> Record {
	bare(r, |r| {
		r.span = DUMMY_SP;
		r.docs.clear();
		r.deprecated = None;
		r.on = On::ALL;
		r.methods.clear();
		r.fields.iter_mut().for_each(|f| {
			f.docs.clear();
			f.deprecated = None;
		});
		// Merged apart: one binding holds the largest, and each target asserts its own size.
		if let Some(opaque) = &mut r.opaque {
			opaque.size = 0;
			opaque.align = 0;
			opaque.dense = true;
		}
		r.sizes.clear();
		unleaf(&mut r.traits);
	})
}

pub(crate) fn bare_enum(e: &Enum) -> Enum {
	bare(e, |e| {
		e.span = DUMMY_SP;
		e.docs.clear();
		e.deprecated = None;
		e.on = On::ALL;
		e.methods.clear();
		e.variants.clear();
		unleaf(&mut e.traits);
	})
}

pub(crate) fn bare_variant(v: &Variant) -> Variant {
	bare(v, |v| {
		v.on = On::ALL;
		// Compared apart, as only a plain enum's matter.
		v.discriminant = 0;
		v.fields.iter_mut().for_each(|f| {
			f.docs.clear();
			f.deprecated = None;
		});
	})
}

pub(crate) fn bare_object(o: &Object) -> Object {
	bare(o, |o| {
		o.span = DUMMY_SP;
		o.docs.clear();
		o.deprecated = None;
		o.on = On::ALL;
		o.methods.clear();
		o.variants.clear();
		unleaf(&mut o.traits);
	})
}

/// `traits` without whether each is a leaf, which merges apart: a leaf on every target is
/// one, as a binding calls it the same on each.
fn unleaf(traits: &mut Traits) {
	traits.leaf_eq = false;
	traits.leaf_hash = false;
	traits.leaf_sized = false;
}

/// Merge into `ours` whether `theirs`, another target's, are leaves.
fn leaves(ours: &mut Traits, theirs: Traits) {
	ours.leaf_eq &= theirs.leaf_eq;
	ours.leaf_hash &= theirs.leaf_hash;
	ours.leaf_sized &= theirs.leaf_sized;
}

pub(crate) fn bare_callback(c: &Callback) -> Callback {
	bare(c, |c| {
		c.span = DUMMY_SP;
		c.docs.clear();
		c.deprecated = None;
		c.on = On::ALL;
		c.methods = c.methods.iter().map(bare_function).collect();
	})
}

pub(crate) fn bare_constant(c: &Constant) -> Constant {
	bare(c, |c| {
		c.span = DUMMY_SP;
		c.docs.clear();
		c.deprecated = None;
		c.on = On::ALL;
	})
}

impl Merged {
	/// The first target `on` names.
	fn first(&self, on: On) -> String {
		self.api.named(on).first().expect("an item is on a target").to_string()
	}

	/// Refuse `what`, which the merged API has on `ours` at `span` and `other` on its target
	/// at `theirs`.
	fn differ(&mut self, what: String, ours: (On, Span), theirs: (On, Span)) {
		let differs = self.differs(what, ours, theirs);
		self.differs.push(differs);
	}

	fn differs(&self, what: String, (ours, span): (On, Span), (other, theirs): (On, Span)) -> Differs {
		let first = (self.first(ours), span);
		let second = (self.first(other), theirs);
		Differs { what, first, second }
	}

	/// Refuse each item whose path's second segment names a reached crate on a target that
	/// does not reach it: there it is a facade module of the same name, which the glue
	/// would route to the reached crate, a dependency of the other targets only.
	fn collisions(&mut self) {
		let api = &self.api;
		let mut items: Vec<(&Vec<String>, On, Span)> = Vec::new();
		fn functions<'a>(fs: &'a [Function], items: &mut Vec<(&'a Vec<String>, On, Span)>) {
			fs.iter().for_each(|f| items.push((&f.path, f.on, f.span)))
		}
		for r in &api.records {
			items.push((&r.path, r.on, r.span));
			functions(&r.methods, &mut items);
		}
		for e in &api.enums {
			items.push((&e.path, e.on, e.span));
			functions(&e.methods, &mut items);
		}
		for o in &api.objects {
			items.push((&o.path, o.on, o.span));
			functions(&o.methods, &mut items);
		}
		for c in &api.callbacks {
			items.push((&c.path, c.on, c.span));
			functions(&c.methods, &mut items);
		}
		functions(&api.functions, &mut items);
		api.constants.iter().for_each(|c| items.push((&c.path, c.on, c.span)));
		let mut differs = Vec::new();
		for r in &api.reached {
			let reaches = On((api.targets.iter().enumerate())
				.filter(|(_, t)| r.targets.contains(t))
				.fold(0, |on, (i, _)| on | 1 << i));
			for &(path, on, span) in &items {
				let elsewhere = On(on.0 & !reaches.0);
				if path.get(1) == Some(&r.krate) && elsewhere.0 != 0 {
					let what = format!(
						"`{}`, whose `{}` is a crate on one and a module on the other",
						path.join("::"),
						r.krate
					);
					differs.push(self.differs(what, (reaches, span), (elsewhere, span)));
				}
			}
		}
		self.differs.extend(differs);
	}

	/// The merged API, and what differs between its targets, once every target is added.
	fn finish(mut self) -> (Api, Vec<Differs>) {
		let renumbered = std::mem::take(&mut self.renumbered);
		for (at, differs) in renumbered {
			if self.api.enums[at].plain() {
				self.differs.push(differs);
			}
		}
		// A C enum's values name its variants on every target alike.
		for e in &self.api.enums {
			if !e.plain() {
				continue;
			}
			let what = format!("enum `{}`", e.shown.join("::"));
			for (i, a) in e.variants.iter().enumerate() {
				if let Some(b) = e.variants[i + 1..].iter().find(|b| b.discriminant == a.discriminant) {
					let differs = self.differs(what.clone(), (a.on, e.span), (b.on, e.span));
					self.differs.push(differs);
					break;
				}
			}
		}
		self.collisions();
		match order_crates(&self.api) {
			Ok(crates) => self.api.crates = crates,
			Err(cycle) => {
				let names: Vec<String> = cycle.crates.iter().map(|c| format!("`{c}`")).collect();
				let what = format!("the order of crates {}", names.join(" and "));
				let differs = self.differs(what, cycle.first, cycle.second);
				self.differs.push(differs);
			}
		}
		(self.api, self.differs)
	}

	/// Add `api`'s items, of one target, to the merged API's.
	fn add(&mut self, mut api: Api) {
		self.api.links.append(&mut api.links);
		self.api.profiles.append(&mut api.profiles);
		let maps = Maps {
			records: Maps::of(&api.records, self.api.records.len(), |r| {
				(self.api.records.iter()).position(|m| m.shown == r.shown)
			}),
			enums: Maps::of(&api.enums, self.api.enums.len(), |e| {
				(self.api.enums.iter()).position(|m| m.shown == e.shown)
			}),
			objects: Maps::of(&api.objects, self.api.objects.len(), |o| {
				(self.api.objects.iter()).position(|m| m.shown == o.shown && m.foreign == o.foreign)
			}),
			callbacks: Maps::of(&api.callbacks, self.api.callbacks.len(), |c| {
				(self.api.callbacks.iter()).position(|m| m.path == c.path)
			}),
		};
		for record in &mut api.records {
			maps.fields(&mut record.fields);
			maps.types(&mut record.args);
			maps.functions(&mut record.methods);
		}
		for e in &mut api.enums {
			e.variants.iter_mut().for_each(|v| maps.fields(&mut v.fields));
			maps.types(&mut e.args);
			maps.functions(&mut e.methods);
		}
		for object in &mut api.objects {
			maps.types(&mut object.args);
			maps.functions(&mut object.methods);
		}
		for callback in &mut api.callbacks {
			maps.functions(&mut callback.methods);
		}
		maps.functions(&mut api.functions);
		// In dependency order, as each list is: one only this target has goes before the
		// first crate after it here that the merged list has already.
		for (i, krate) in api.crates.iter().enumerate() {
			if self.api.crates.contains(krate) {
				continue;
			}
			let at = (api.crates[i + 1..].iter())
				.find_map(|next| self.api.crates.iter().position(|c| c == next))
				.unwrap_or(self.api.crates.len());
			self.api.crates.insert(at, krate.clone());
		}
		for reached in api.reached {
			match self.api.reached.iter_mut().find(|r| r.krate == reached.krate) {
				Some(ours) => {
					ours.targets.extend(reached.targets);
					ours.targets.sort();
					ours.targets.dedup();
				}
				None => self.api.reached.push(reached),
			}
		}
		for (record, at) in api.records.into_iter().zip(maps.records) {
			let Some(ours) = self.api.records.get(at) else {
				self.api.records.push(record);
				continue;
			};
			if bare_record(ours) != bare_record(&record) {
				let what = format!("struct `{}`", record.shown.join("::"));
				self.differ(what, (ours.on, ours.span), (record.on, record.span));
			}
			let ours = &mut self.api.records[at];
			linked(&mut ours.docs, record.docs);
			for (field, theirs) in ours.fields.iter_mut().zip(record.fields) {
				linked(&mut field.docs, theirs.docs);
			}
			self.api.records[at].on.0 |= record.on.0;
			leaves(&mut self.api.records[at].traits, record.traits);
			if let (Some(ours), Some(theirs)) = (&mut self.api.records[at].opaque, record.opaque) {
				ours.size = ours.size.max(theirs.size);
				ours.align = ours.align.max(theirs.align);
				ours.dense &= theirs.dense;
			}
			self.api.records[at].sizes.extend(record.sizes);
			let methods = std::mem::take(&mut self.api.records[at].methods);
			self.api.records[at].methods = self.functions(methods, record.methods);
		}
		for (e, at) in api.enums.into_iter().zip(maps.enums) {
			let Some(ours) = self.api.enums.get(at) else {
				self.api.enums.push(e);
				continue;
			};
			let what = format!("enum `{}`", e.shown.join("::"));
			if bare_enum(ours) != bare_enum(&e) {
				self.differ(what.clone(), (ours.on, ours.span), (e.on, e.span));
			}
			self.variants(at, &e, what);
			linked(&mut self.api.enums[at].docs, e.docs);
			self.api.enums[at].on.0 |= e.on.0;
			leaves(&mut self.api.enums[at].traits, e.traits);
			let methods = std::mem::take(&mut self.api.enums[at].methods);
			self.api.enums[at].methods = self.functions(methods, e.methods);
		}
		for (object, at) in api.objects.into_iter().zip(maps.objects) {
			let Some(ours) = self.api.objects.get(at) else {
				self.api.objects.push(object);
				continue;
			};
			if bare_object(ours) != bare_object(&object) {
				let what = format!("type `{}`", object.shown.join("::"));
				self.differ(what, (ours.on, ours.span), (object.on, object.span));
			}
			linked(&mut self.api.objects[at].docs, object.docs);
			self.api.objects[at].on.0 |= object.on.0;
			// Each variant is on the targets it is, after the one it follows in theirs.
			let mut after = 0;
			for variant in object.variants {
				let ours = &mut self.api.objects[at].variants;
				match ours.iter().position(|v| v.name == variant.name) {
					Some(found) => {
						ours[found].on.0 |= variant.on.0;
						after = found + 1;
					}
					None => {
						ours.insert(after, variant);
						after += 1;
					}
				}
			}
			leaves(&mut self.api.objects[at].traits, object.traits);
			let methods = std::mem::take(&mut self.api.objects[at].methods);
			self.api.objects[at].methods = self.functions(methods, object.methods);
		}
		for (callback, at) in api.callbacks.into_iter().zip(maps.callbacks) {
			let Some(ours) = self.api.callbacks.get(at) else {
				self.api.callbacks.push(callback);
				continue;
			};
			if bare_callback(ours) != bare_callback(&callback) {
				let what = format!("trait `{}`", callback.path.join("::"));
				self.differ(what, (ours.on, ours.span), (callback.on, callback.span));
			}
			let ours = &mut self.api.callbacks[at];
			linked(&mut ours.docs, callback.docs);
			for (method, theirs) in ours.methods.iter_mut().zip(callback.methods) {
				linked(&mut method.docs, theirs.docs);
			}
			ours.on.0 |= callback.on.0;
			ours.methods.iter_mut().for_each(|m| m.on.0 |= callback.on.0);
		}
		let functions = std::mem::take(&mut self.api.functions);
		self.api.functions = self.functions(functions, api.functions);
		for constant in api.constants {
			let Some(at) = self.api.constants.iter().position(|c| c.path == constant.path) else {
				self.api.constants.push(constant);
				continue;
			};
			let ours = &self.api.constants[at];
			if bare_constant(ours) != bare_constant(&constant) {
				let what = format!("const `{}`", constant.path.join("::"));
				self.differ(what, (ours.on, ours.span), (constant.on, constant.span));
			}
			linked(&mut self.api.constants[at].docs, constant.docs);
			self.api.constants[at].on.0 |= constant.on.0;
		}
	}

	/// `theirs` merged into `ours`, each function matched by its path with its instance's
	/// arguments, and what it reads.
	fn functions(&mut self, mut ours: Vec<Function>, theirs: Vec<Function>) -> Vec<Function> {
		for function in theirs {
			// A field's getter and setter share its path.
			let Some(at) = ours
				.iter()
				.position(|f| f.shown == function.shown && same_access(&f.access, &function.access))
			else {
				ours.push(function);
				continue;
			};
			if bare_function(&ours[at]) != bare_function(&function) {
				let what = format!("fn `{}`", function.shown.join("::"));
				self.differ(what, (ours[at].on, ours[at].span), (function.on, function.span));
			}
			// One getter serves a field on every target, though `repr(packed)` may make one
			// target's layout need another read than the next's: it reads by the mode that
			// accepts both, whose value is the same, unless that is an unaligned read of what
			// a target holds an `UnsafeCell` in, which would race there. A target that
			// borrows a field that is not `Copy` there is not served by a `Copy` read, so
			// that merges to `Take`.
			let races = match (&mut ours[at].access, &function.access) {
				(
					Access::Field {
						set,
						read: ours,
						unfrozen: ours_unfrozen,
						copy: ours_copy,
						..
					},
					Access::Field {
						read: theirs,
						unfrozen: theirs_unfrozen,
						copy: theirs_copy,
						..
					},
				) => {
					let mut read = (*ours).max(*theirs);
					if read == Read::Copy
						&& ((*ours == Read::Borrow && !*ours_copy) || (*theirs == Read::Borrow && !*theirs_copy))
					{
						read = Read::Take;
					}
					// A setter assigns and never reads the field, so it cannot race.
					let races = !*set
						&& read == Read::Take
						&& ((*ours != read && *ours_unfrozen) || (*theirs != read && *theirs_unfrozen));
					if !races {
						*ours = read;
						*ours_unfrozen |= *theirs_unfrozen;
						*ours_copy &= *theirs_copy;
					}
					races
				}
				_ => false,
			};
			if races {
				let what = format!(
					"fn `{}`, which one target reads out unaligned and another holds an atomic or `Cell` in",
					function.shown.join("::")
				);
				self.differ(what, (ours[at].on, ours[at].span), (function.on, function.span));
			}
			ours[at].on.0 |= function.on.0;
			ours[at].leaf &= function.leaf;
			linked(&mut ours[at].docs, function.docs);
		}
		ours
	}

	/// The variants of `theirs` merged into the merged API's enum `at`, each after the one
	/// it follows in `theirs`.
	fn variants(&mut self, at: usize, theirs: &Enum, what: String) {
		let span = self.api.enums[at].span;
		let mut after = 0;
		for variant in &theirs.variants {
			let ours = &mut self.api.enums[at].variants;
			match ours.iter().position(|v| v.name == variant.name) {
				Some(found) => {
					let on = ours[found].on;
					if bare_variant(&ours[found]) != bare_variant(variant) {
						self.differ(what.clone(), (on, span), (variant.on, theirs.span));
					} else if ours[found].discriminant != variant.discriminant {
						let differs = self.differs(what.clone(), (on, span), (variant.on, theirs.span));
						self.renumbered.push((at, differs));
					}
					self.api.enums[at].variants[found].on.0 |= variant.on.0;
					after = found + 1;
				}
				None => {
					ours.insert(after, variant.clone());
					after += 1;
				}
			}
		}
	}
}

/// `api`'s crates in an order where each follows every crate whose types its items name,
/// on any target, as each target's order has it; else in the order they were merged in.
/// Two targets may order crates differently where neither names the other's types.
///
/// An instance lives in the last crate of its own and its arguments' on its target, which
/// on another target, where those crates' order differs, may name types of crates after
/// it. Then crates name each other's types, which none of their orders serves: that is
/// the error, with an item of each crate that names the other's.
fn order_crates(api: &Api) -> Result<Vec<String>, Cycle> {
	let crates = &api.crates;
	let index = |krate: &str| crates.iter().position(|c| c == krate);
	// Each type an item names, with the item's crate, targets, and span.
	let mut uses: Vec<(&Home, On, Span, &Type)> = Vec::new();
	fn functions<'a>(uses: &mut Vec<(&'a Home, On, Span, &'a Type)>, functions: &'a [Function]) {
		for f in functions {
			let types = f.params.iter().map(|p| &p.ty).chain([&f.ok]).chain(&f.err);
			uses.extend(types.map(|ty| (&f.home, f.on, f.span, ty)));
		}
	}
	for r in &api.records {
		let types = r.fields.iter().map(|f| &f.ty).chain(&r.args);
		uses.extend(types.map(|ty| (&r.home, r.on, r.span, ty)));
		functions(&mut uses, &r.methods);
	}
	for e in &api.enums {
		for v in &e.variants {
			uses.extend(v.fields.iter().map(|f| (&e.home, v.on, e.span, &f.ty)));
		}
		uses.extend(e.args.iter().map(|ty| (&e.home, e.on, e.span, ty)));
		functions(&mut uses, &e.methods);
	}
	for o in &api.objects {
		uses.extend(o.args.iter().map(|ty| (&o.home, o.on, o.span, ty)));
		functions(&mut uses, &o.methods);
	}
	for c in &api.callbacks {
		functions(&mut uses, &c.methods);
	}
	functions(&mut uses, &api.functions);
	// Each crate's predecessors, each with the first item naming its types.
	let mut before = vec![std::collections::BTreeMap::new(); crates.len()];
	for (home, on, span, ty) in uses {
		let Some(home) = index(&home.krate) else { continue };
		crate::ir::each(ty, &mut |named| {
			let krate = match named {
				Type::Record(i) => &api.records[*i].home.krate,
				Type::Enum(i) => &api.enums[*i].home.krate,
				Type::Object(i) => &api.objects[*i].home.krate,
				Type::Callback(i, _) => &api.callbacks[*i].home.krate,
				_ => return,
			};
			if let Some(named) = index(krate).filter(|&named| named != home) {
				before[home].entry(named).or_insert((on, span));
			}
		});
	}
	let mut placed = vec![false; crates.len()];
	let mut order = Vec::with_capacity(crates.len());
	while order.len() < crates.len() {
		let ready = (0..crates.len()).find(|&i| !placed[i] && before[i].keys().all(|&j| placed[j]));
		let Some(next) = ready else {
			return Err(cycle(crates, &before, &placed));
		};
		placed[next] = true;
		order.push(crates[next].clone());
	}
	Ok(order)
}

/// Crates whose items name each other's types, across targets: their names, each naming
/// the next's types and the last the first's; then the first's item naming the next's,
/// and another crate's item naming its next's on a target the first item is not on.
struct Cycle {
	crates: Vec<String>,
	first: (On, Span),
	second: (On, Span),
}

/// A cycle among the crates not `placed`, each of which has a predecessor not placed.
fn cycle(crates: &[String], before: &[std::collections::BTreeMap<usize, (On, Span)>], placed: &[bool]) -> Cycle {
	let unplaced = |i: usize| {
		(before[i].iter())
			.find(|&(&j, _)| !placed[j])
			.map(|(&j, &item)| (j, item))
	};
	let mut path = vec![placed.iter().position(|p| !p).expect("a crate not placed")];
	let start = loop {
		let (next, _) = unplaced(*path.last().unwrap()).expect("a crate not placed has one before it");
		if let Some(at) = path.iter().position(|&i| i == next) {
			break at;
		}
		path.push(next);
	};
	let path = &path[start..];
	// Each crate's item naming its predecessor's types, along the cycle.
	let items: Vec<(On, Span)> = path.iter().map(|&i| unplaced(i).unwrap().1).collect();
	let first = items[0];
	// No one target has the whole cycle, so an item on a target the first is not on.
	let lowest = first.0.0 & first.0.0.wrapping_neg();
	let second = (items[1..].iter())
		.find(|(on, _)| on.0 & lowest == 0)
		.copied()
		.unwrap_or(items[items.len() - 1]);
	Cycle {
		crates: path.iter().map(|&i| crates[i].clone()).collect(),
		first,
		second,
	}
}

/// Spans as their file and byte offsets, which a later session loads that file for.
pub(crate) mod span {
	use std::cell::{Cell, RefCell};
	use std::collections::HashMap;
	use std::path::{Path, PathBuf};
	use std::sync::Arc;

	use rustc_span::source_map::SourceMap;
	use rustc_span::{BytePos, DUMMY_SP, FileName, RealFileName, RemapPathScopeComponents, SourceFile, Span};
	use serde::{Deserialize, Deserializer, Serialize, Serializer};

	/// What spans are read and written through: the session's source map, the roots their
	/// files are relative to, and the files its reads loaded.
	pub(crate) struct Spans<'a> {
		source_map: &'a SourceMap,
		roots: &'a [PathBuf],
		/// Each of `roots` resolved, as the working directory a relative path joins is, which
		/// cargo's spelling of a root need not be, as `/tmp` is `/private/tmp` on macOS.
		resolved: Vec<PathBuf>,
		/// The root mbx's workspace placeholder stands for: its session's, which may hold the
		/// workspace, else the workspace's own.
		mbx_root: Option<PathBuf>,
		files: RefCell<HashMap<PathBuf, Option<Arc<SourceFile>>>>,
		/// A merge of 15 targets reads about 75,000 spans. Cache directory lookups so
		/// another host's checkout costs one look at its first missing directory.
		dirs: RefCell<HashMap<PathBuf, bool>>,
	}

	impl<'a> Spans<'a> {
		/// Spans in `source_map`, relative to `roots`.
		pub(crate) fn new(source_map: &'a SourceMap, roots: &'a [PathBuf]) -> Self {
			let resolved = roots
				.iter()
				.map(|root| std::fs::canonicalize(root).unwrap_or_else(|_| root.clone()))
				.collect();
			let mbx_root = std::env::var_os("MBX_WORKSPACE_ROOT")
				.filter(|root| !root.is_empty())
				.map(PathBuf::from)
				.or_else(|| roots.first().cloned());
			Self {
				source_map,
				roots,
				resolved,
				mbx_root,
				files: Default::default(),
				dirs: Default::default(),
			}
		}

		/// The file at `path`, loaded on its first look.
		pub(super) fn load(&self, path: PathBuf) -> Option<Arc<SourceFile>> {
			if let Some(file) = self.files.borrow().get(&path) {
				return file.clone();
			}
			let file = match path.parent().is_none_or(|dir| self.dir(dir)) {
				true => self.source_map.load_file(&path).ok(),
				false => None,
			};
			self.files.borrow_mut().insert(path, file.clone());
			file
		}

		/// Point a diagnostic at the local copy of an imported mbx source file.
		pub(crate) fn diagnostic(&self, span: Span) -> Span {
			if span.is_dummy() {
				return span;
			}
			// Moving an imported expansion into a local file prevents rustc from picking
			// its call site. Recover the invocation before moving the expansion itself.
			let callsite = span.source_callsite();
			if let Some(local) = self.local_diagnostic(callsite) {
				return local;
			}
			if callsite == span {
				return span;
			}
			match self.local_diagnostic(span) {
				Some(local) if callsite.is_dummy() => local,
				Some(_) => callsite,
				None => span,
			}
		}

		fn local_diagnostic(&self, span: Span) -> Option<Span> {
			if span.is_dummy() {
				return None;
			}
			let imported = self.source_map.lookup_source_file(span.lo());
			if let FileName::Real(real) = &imported.name
				&& real.local_path().is_none()
				&& span.hi() <= imported.end_position()
				&& let Some(path) = self.mbx_path(real.path(RemapPathScopeComponents::DIAGNOSTICS))
				&& let Some(local) = self.load(path)
				// A stale checkout can have a file of the same length with different text.
				&& local.src_hash == imported.src_hash
			{
				let at = |pos| local.start_pos + (pos - imported.start_pos);
				return Some(Span::new(at(span.lo()), at(span.hi()), span.ctxt(), span.parent()));
			}
			None
		}

		/// Undo mbx's workspace-root remap against the build session's local root.
		fn mbx_path(&self, path: &Path) -> Option<PathBuf> {
			let rest = path.strip_prefix("${workspace}").ok()?;
			Some(self.mbx_root.as_ref()?.join(rest))
		}

		/// Whether the directory `dir` is on this host, looked for only below a parent that is.
		/// The empty one, a relative path's last parent, is the working directory.
		fn dir(&self, dir: &Path) -> bool {
			if dir.as_os_str().is_empty() {
				return true;
			}
			if let Some(&found) = self.dirs.borrow().get(dir) {
				return found;
			}
			let found = dir.parent().is_none_or(|parent| self.dir(parent)) && dir.is_dir();
			self.dirs.borrow_mut().insert(dir.to_path_buf(), found);
			found
		}
	}

	thread_local! {
		static CONTEXT: Cell<Option<*const Spans<'static>>> = const { Cell::new(None) };
		/// Whether spans are written as none, for a key that an edit moving them keeps.
		static BLANK: Cell<bool> = const { Cell::new(false) };
	}

	/// Run `f` with every span written as none, as a dummy span is.
	pub(crate) fn blank<R>(f: impl FnOnce() -> R) -> R {
		let previous = BLANK.replace(true);
		let result = f();
		BLANK.set(previous);
		result
	}

	/// Run `f` with spans read and written through `spans`.
	pub(crate) fn with<R>(spans: &Spans<'_>, f: impl FnOnce() -> R) -> R {
		let previous = CONTEXT.replace(Some((spans as *const Spans<'_>).cast()));
		let result = f();
		CONTEXT.set(previous);
		result
	}

	fn context<R>(f: impl FnOnce(&Spans<'_>) -> R) -> R {
		let spans = CONTEXT
			.get()
			.expect("a span is read or written only within `span::with`");
		// SAFETY: `with` sets it to a reference that outlives `f`'s run, then restores it.
		f(unsafe { &*spans })
	}

	/// A span's file, relative to the root at its index if it is in one, with `/` between
	/// its components whatever the host, else absolute; its offsets; and the file's length,
	/// which tells a file changed since, or checked out with other line endings.
	#[derive(Serialize, Deserialize)]
	struct Located {
		root: Option<usize>,
		file: PathBuf,
		lo: u32,
		hi: u32,
		len: u32,
	}

	/// `path` relative to the first of the roots it is in, by either spelling of it.
	fn relative(path: &Path, spans: &Spans<'_>) -> Option<(usize, PathBuf)> {
		let roots = spans.roots.iter().zip(&spans.resolved);
		roots.enumerate().find_map(|(i, (root, resolved))| {
			let rest = path.strip_prefix(root).or_else(|_| path.strip_prefix(resolved)).ok()?;
			let parts: Option<Vec<&str>> = rest.components().map(|c| c.as_os_str().to_str()).collect();
			Some((i, PathBuf::from(parts?.join("/"))))
		})
	}

	/// Where `real` is on this host, absolute: its local path, against the working directory
	/// if relative, or for a file from another crate's metadata, which keeps only the remapped
	/// name, that name with mbx's workspace placeholder put back as the root it stands for.
	fn local(real: &RealFileName, spans: &Spans<'_>) -> Option<PathBuf> {
		let Some(path) = real.local_path() else {
			// Absolute, as a relative name stays one when only the working directory remaps.
			let (_, remapped) = real.embeddable_name(RemapPathScopeComponents::DIAGNOSTICS);
			return spans.mbx_path(remapped);
		};
		match spans.source_map.working_dir().local_path() {
			Some(dir) if path.is_relative() => Some(dir.join(path)),
			_ => Some(path.to_path_buf()),
		}
	}

	pub(crate) fn serialize<S: Serializer>(span: &Span, s: S) -> Result<S::Ok, S::Error> {
		if BLANK.get() {
			return None::<Located>.serialize(s);
		}
		let located = context(|spans| {
			// A staged span whose file was not on this host as it was: no file names it.
			if span.is_dummy() {
				return None;
			}
			let span = span.source_callsite();
			let file = spans.source_map.lookup_source_file(span.lo());
			let FileName::Real(real) = &file.name else {
				return None;
			};
			let path = local(real, spans)?;
			let (root, path) = match relative(&path, spans) {
				Some((root, path)) => (Some(root), path),
				None => (None, path),
			};
			Some(Located {
				root,
				file: path,
				lo: (span.lo() - file.start_pos).0,
				hi: (span.hi() - file.start_pos).0,
				len: (file.end_position() - file.start_pos).0,
			})
		});
		located.serialize(s)
	}

	pub(crate) fn deserialize<'de, D: Deserializer<'de>>(d: D) -> Result<Span, D::Error> {
		let Some(located) = Option::<Located>::deserialize(d)? else {
			return Ok(DUMMY_SP);
		};
		Ok(context(|spans| {
			// One under the working directory loads by its path from there, as cargo names a
			// workspace crate's files to rustc, so a diagnostic names it as rustc's own do.
			let dir = spans.source_map.working_dir().local_path();
			let under_dir = |path: &Path| Some(dir.and_then(|dir| path.strip_prefix(dir).ok())?.to_path_buf());
			let path = match located.root {
				Some(root) => match (spans.roots.get(root), spans.resolved.get(root)) {
					(Some(root), Some(resolved)) => {
						let path = root.join(&located.file);
						under_dir(&path)
							.or_else(|| under_dir(&resolved.join(&located.file)))
							.unwrap_or(path)
					}
					_ => return DUMMY_SP,
				},
				None => under_dir(&located.file).unwrap_or(located.file),
			};
			match spans.load(path) {
				Some(file) if (file.end_position() - file.start_pos).0 == located.len && located.hi <= located.len => {
					Span::with_root_ctxt(
						file.start_pos + BytePos(located.lo),
						file.start_pos + BytePos(located.hi),
					)
				}
				// Its file is not on this host, or not as it was.
				_ => DUMMY_SP,
			}
		}))
	}
}

/// The path a target's API is staged at in `dir`.
pub(crate) fn staged(dir: &Path, target: &str) -> PathBuf {
	dir.join(format!("{target}.json"))
}

#[cfg(test)]
mod tests {
	use std::collections::BTreeMap;

	use rustc_span::DUMMY_SP;

	use super::{On, cycle, linked, order_crates};
	use crate::ir::{Access, Api, Enum, Field, Function, Home, Read, Traits, Type, Variant};

	/// A staged span's file loads relative to the working directory, whose path's last
	/// parent is empty, as well as absolute, and not from another host's checkout.
	#[test]
	fn spans_load_files_on_this_host() {
		use std::path::PathBuf;
		use std::sync::Arc;

		use rustc_span::source_map::{FilePathMapping, SourceMap};

		use super::span::Spans;

		rustc_span::create_default_session_globals_then(|| {
			let map = SourceMap::new(FilePathMapping::empty());
			let spans = Spans::new(&map, &[]);
			let load = |path: &str| spans.load(PathBuf::from(path));
			let own = load("src/merge.rs").unwrap();
			assert!(own.end_position() > own.start_pos);
			assert!(load(concat!(env!("CARGO_MANIFEST_DIR"), "/src/merge.rs")).is_some());
			assert!(load("/rust2-ffi-elsewhere/src/lib.rs").is_none());
			// Twice, the second from what the first found.
			assert!(Arc::ptr_eq(&load("src/merge.rs").unwrap(), &own));
		});
	}

	/// Docs keep the target's whose links resolve more, as one lacking an item does not.
	#[test]
	fn docs_keep_the_most_links() {
		let mut docs = "Joins a `Spawned`.".to_string();
		linked(&mut docs, "Joins a [`Spawned`](rust2:api::Spawned).".to_string());
		assert_eq!(docs, "Joins a [`Spawned`](rust2:api::Spawned).");
		linked(&mut docs, "Joins a `Spawned`.".to_string());
		assert_eq!(docs, "Joins a [`Spawned`](rust2:api::Spawned).");
	}

	#[test]
	fn names_a_cycle_across_targets() {
		// `a` names `c`'s types on the first target and `c` names `a`'s on the second, while
		// `b`, which `a` also names, is placed.
		let crates = ["a", "b", "c"].map(String::from);
		let before = [
			BTreeMap::from([(1, (On(1), DUMMY_SP)), (2, (On(1), DUMMY_SP))]),
			BTreeMap::new(),
			BTreeMap::from([(0, (On(2), DUMMY_SP))]),
		];
		let cycle = cycle(&crates, &before, &[false, true, false]);
		assert_eq!(cycle.crates, ["a", "c"]);
		assert_eq!((cycle.first.0.0, cycle.second.0.0), (1, 2));
	}

	#[test]
	fn names_a_variants_own_targets() {
		// `a`'s enum, on both targets, names `c`'s only in a variant on the second; `c`'s,
		// on the first, names `a`'s.
		let enumeration = |krate: &str, on: u64, variant: u64, ty: usize| Enum {
			path: vec![krate.into()],
			home: Home {
				krate: krate.into(),
				outside: 0,
			},
			shown: vec![krate.into()],
			args: Vec::new(),
			span: DUMMY_SP,
			on: On(on),
			docs: String::new(),
			deprecated: None,
			variants: vec![Variant {
				name: "V".into(),
				discriminant: 0,
				fields: vec![Field {
					name: "0".into(),
					docs: String::new(),
					deprecated: None,
					ty: Type::Enum(ty),
				}],
				tuple: true,
				on: On(variant),
			}],
			exhaustive: true,
			methods: Vec::new(),
			traits: Traits::default(),
			foreign: false,
		};
		let api = Api {
			records: Vec::new(),
			enums: vec![enumeration("a", 3, 2, 1), enumeration("c", 1, 1, 0)],
			objects: Vec::new(),
			callbacks: Vec::new(),
			functions: Vec::new(),
			constants: Vec::new(),
			crates: ["a", "c"].map(String::from).to_vec(),
			reached: Vec::new(),
			targets: ["x", "y"].map(String::from).to_vec(),
			links: Default::default(),
			profiles: Default::default(),
		};
		let Err(cycle) = order_crates(&api) else {
			panic!("a cycle")
		};
		assert_eq!((cycle.first.0.0, cycle.second.0.0), (2, 1));
	}

	#[test]
	fn refuses_a_facade_module_named_as_another_targets_reached_crate() {
		// On `x`, `f::kio` is the reached crate `kio`; on `y`, a module of the facade.
		let api = |target: &str, reached: bool| Api {
			records: Vec::new(),
			enums: Vec::new(),
			objects: Vec::new(),
			callbacks: Vec::new(),
			functions: Vec::new(),
			constants: vec![crate::ir::Constant {
				path: ["f", "kio", "N"].map(String::from).to_vec(),
				home: Home::default(),
				span: DUMMY_SP,
				on: On::ALL,
				docs: String::new(),
				deprecated: None,
				value: crate::ir::Literal::Bool(true),
			}],
			crates: vec!["f".into()],
			reached: (reached.then(|| crate::ir::Reached {
				krate: "kio".into(),
				targets: vec![target.into()],
			}))
			.into_iter()
			.collect(),
			targets: vec![target.into()],
			links: Default::default(),
			profiles: Default::default(),
		};
		let (_, differs) = super::merge(vec![api("x", true), api("y", false)]);
		assert_eq!(differs.len(), 1);
		assert_eq!((differs[0].first.0.as_str(), differs[0].second.0.as_str()), ("x", "y"));
		let (_, differs) = super::merge(vec![api("x", true), api("y", true)]);
		assert!(differs.is_empty());
	}

	/// A packed struct's field may read another way on each target, by its layout there: the
	/// merge keeps one getter for it, reading the way both accept, and no difference.
	#[test]
	fn merges_a_fields_getter_across_read_modes() {
		let getter = |read: Read, unfrozen: bool| Function {
			path: ["f", "Regs", "n"].map(String::from).to_vec(),
			shown: ["f", "Regs", "n"].map(String::from).to_vec(),
			span: DUMMY_SP,
			on: On::ALL,
			docs: String::new(),
			deprecated: None,
			receiver: Some(crate::ir::Receiver::Ref),
			params: Vec::new(),
			units: Vec::new(),
			ok: Type::Int(crate::ir::Int::Usize),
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
			leaf: true,
			ties: false,
			access: Access::Field {
				set: false,
				through: false,
				read,
				unfrozen,
				copy: read != Read::Take,
			},
			instance: None,
			home: Home::default(),
		};
		let api = |target: &str, read: Read, unfrozen: bool| {
			let path = ["f", "Regs"].map(String::from).to_vec();
			let record = crate::ir::Record {
				path: path.clone(),
				home: Home::default(),
				shown: path,
				args: Vec::new(),
				span: DUMMY_SP,
				on: On::ALL,
				docs: String::new(),
				deprecated: None,
				fields: Vec::new(),
				tuple: false,
				methods: vec![getter(read, unfrozen)],
				traits: Traits::default(),
				opaque: None,
				sizes: BTreeMap::new(),
			};
			Api {
				records: vec![record],
				enums: Vec::new(),
				objects: Vec::new(),
				callbacks: Vec::new(),
				functions: Vec::new(),
				constants: Vec::new(),
				crates: vec!["f".into()],
				reached: Vec::new(),
				profiles: Default::default(),
				targets: vec![target.into()],
				links: Default::default(),
			}
		};
		for (first, second) in [(Read::Borrow, Read::Copy), (Read::Copy, Read::Borrow)] {
			let (merged, differs) = super::merge(vec![api("x", first, false), api("y", second, false)]);
			assert!(differs.is_empty());
			let methods = &merged.records[0].methods;
			assert_eq!(methods.len(), 1, "one getter for the field");
			assert_eq!(methods[0].on.0, 3);
			assert!(matches!(methods[0].access, Access::Field { read: Read::Copy, .. }));
		}
		// An unaligned read of what one target holds an atomic in would race there.
		let (merged, differs) = super::merge(vec![api("x", Read::Borrow, false), api("y", Read::Take, false)]);
		assert!(differs.is_empty());
		assert!(matches!(
			merged.records[0].methods[0].access,
			Access::Field { read: Read::Take, .. }
		));
		for (first, second) in [
			(api("x", Read::Borrow, true), api("y", Read::Take, false)),
			(api("x", Read::Take, false), api("y", Read::Borrow, true)),
		] {
			let (merged, differs) = super::merge(vec![first, second]);
			assert_eq!(differs.len(), 1);
			assert_eq!((differs[0].first.0.as_str(), differs[0].second.0.as_str()), ("x", "y"));
			assert_eq!(merged.records[0].methods.len(), 1);
		}
		// A target that borrows what is not `Copy` there is not served by a `Copy` read: the
		// merge reads by `Take`, and it still reports a field the other target holds an atomic in.
		let uncopied = |mut api: Api| {
			if let Access::Field { copy, .. } = &mut api.records[0].methods[0].access {
				*copy = false;
			}
			api
		};
		for (first, second) in [
			(uncopied(api("x", Read::Borrow, false)), api("y", Read::Copy, false)),
			(api("x", Read::Copy, false), uncopied(api("y", Read::Borrow, false))),
		] {
			let (merged, differs) = super::merge(vec![first, second]);
			assert!(differs.is_empty());
			assert!(matches!(
				merged.records[0].methods[0].access,
				Access::Field {
					read: Read::Take,
					copy: false,
					..
				}
			));
		}
		let (merged, differs) = super::merge(vec![
			uncopied(api("x", Read::Borrow, true)),
			api("y", Read::Copy, false),
		]);
		assert_eq!(differs.len(), 1);
		assert_eq!(merged.records[0].methods.len(), 1);
		// A setter never reads the field, so the same pair merges without a difference.
		let setter = |mut api: Api| {
			if let Access::Field { set, .. } = &mut api.records[0].methods[0].access {
				*set = true;
			}
			api
		};
		for (first, second) in [
			(api("x", Read::Borrow, true), api("y", Read::Take, true)),
			(api("x", Read::Take, true), api("y", Read::Borrow, true)),
		] {
			let (merged, differs) = super::merge(vec![setter(first), setter(second)]);
			assert!(differs.is_empty());
			assert_eq!(merged.records[0].methods.len(), 1);
		}
	}
}
