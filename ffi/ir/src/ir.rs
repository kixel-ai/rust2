//! The exported API, as each generator reads it: what the exported crates' `pub` items
//! became, with no language's names or calling convention decided yet.
//!
//! Every item keeps its Rust path, so a generator names it by its own rule, and its span,
//! so a generator refuses it with one.

use crate::span::SourceSpan;

/// The exported crates' API.
#[derive(Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Api {
	pub records: Vec<Record>,
	pub enums: Vec<Enum>,
	pub objects: Vec<Object>,
	pub callbacks: Vec<Callback>,
	pub functions: Vec<Function>,
	pub constants: Vec<Constant>,
	/// The crates items belong to, each after every crate it depends on.
	pub crates: Vec<String>,
	/// The crates the facade does not re-export whose types an export names, which the
	/// glue depends on directly. An API from before it reached none.
	#[serde(default)]
	pub reached: Vec<Reached>,
	/// The targets it serves, sorted: one for a single target's, several merged.
	pub targets: Vec<String>,
	/// By target, the system libraries a static library of the export links beside it, as
	/// rustc's `--print native-static-libs` prints them. An API from before it holds none.
	#[serde(default)]
	pub links: std::collections::BTreeMap<String, Vec<String>>,
	/// By target, the profile its check compiled with, whose bodies its leaves are proven
	/// against. An API from before it holds none, so it proves no leaf.
	#[serde(default)]
	pub profiles: std::collections::BTreeMap<String, Profile>,
	/// Whether no crate of it sets a `#[global_allocator]`, on every target, so allocating and
	/// freeing runs only the system's allocator. An API from before it proves none.
	#[serde(default)]
	pub system_allocator: bool,
}

/// What of a check's profile can change the code a crate compiles, as the glue's build
/// script reads it: what cargo tells a build script and the directory it builds in, and the
/// panic strategy and debug assertions, which `cfg`s tell the crate. Overflow checks, which neither can see, the check always makes, so its
/// MIR asserts every overflow a build might.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Profile {
	/// Cargo's `PROFILE`: `release` for a profile that is or inherits from `release`, else
	/// `debug`.
	pub root: String,
	/// The directory cargo builds the profile in, which a build script finds above its
	/// `OUT_DIR`: the profile's name, but `debug` for `dev` and `test` and `release` for
	/// `release` and `bench`. Its per-package overrides, which a build script cannot see,
	/// are then the check's, as the glue carries the workspace's profiles. `None` where the
	/// manifest sets `test` or `bench`, which share that directory, so no build is proven.
	pub dir: Option<String>,
	/// Cargo's `OPT_LEVEL`.
	pub opt_level: String,
	pub debug_assertions: bool,
	/// `cfg(panic)`'s value.
	pub panic: String,
	/// Cargo's `DEBUG`, which a build script may read: whether cargo passed the facade debug
	/// info, as it does under `cargo check` too, apart from any `RUSTFLAGS` add.
	#[serde(default)]
	pub debug: bool,
	/// The target's `cfg`s as cargo gives a build script them, `CARGO_CFG_<NAME>` with its
	/// values joined, by `<NAME>`: all but the crate's own features and debug assertions,
	/// which the profile picks. The check's `RUSTFLAGS`, such as a `-C target-feature`,
	/// change them. Each as cargo's rustc lists them, and as it does acting as a stable
	/// release, which lists no unstable `cfg` or target feature, where that differs.
	#[serde(default)]
	pub cfgs: Vec<std::collections::BTreeMap<String, String>>,
	/// Each `CARGO_PROFILE_*` variable that may override the profile, with its value in the
	/// check's environment. A build script sees each, but not cargo's config, whose package
	/// overrides no variable can set.
	#[serde(default)]
	pub vars: std::collections::BTreeMap<String, Option<String>>,
}

/// A crate the glue depends on beside the facade, as the facade resolves it.
#[derive(Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Reached {
	/// Its crate name, its items' second path segment.
	pub krate: String,
	/// The targets whose API names its types, sorted.
	pub targets: Vec<String>,
}

impl Api {
	/// Use a second availability bit for a staged default build. Every target-indexed
	/// proof must follow it so no build borrows a different variant's layout or leaves.
	pub fn mark_default(&mut self) {
		let target = &mut self.targets[0];
		let name = format!("{target}@default");
		if let Some(profile) = self.profiles.remove(target) {
			self.profiles.insert(name.clone(), profile);
		}
		if let Some(links) = self.links.remove(target) {
			self.links.insert(name.clone(), links);
		}
		for record in &mut self.records {
			if let Some(size) = record.sizes.remove(target) {
				record.sizes.insert(name.clone(), size);
			}
		}
		for reached in &mut self.reached {
			for t in &mut reached.targets {
				t.clone_from(&name);
			}
		}
		*target = name;
	}

	/// Every span its items hold, each item's and each method's.
	pub fn spans_mut(&mut self) -> impl Iterator<Item = &mut SourceSpan> {
		fn methods(methods: &mut [Function]) -> impl Iterator<Item = &mut SourceSpan> {
			methods.iter_mut().map(|f| &mut f.span)
		}
		let records =
			(self.records.iter_mut()).flat_map(move |r| std::iter::once(&mut r.span).chain(methods(&mut r.methods)));
		let enums =
			(self.enums.iter_mut()).flat_map(move |e| std::iter::once(&mut e.span).chain(methods(&mut e.methods)));
		let objects =
			(self.objects.iter_mut()).flat_map(move |o| std::iter::once(&mut o.span).chain(methods(&mut o.methods)));
		let callbacks =
			(self.callbacks.iter_mut()).flat_map(move |c| std::iter::once(&mut c.span).chain(methods(&mut c.methods)));
		let functions = self.functions.iter_mut().map(|f| &mut f.span);
		let constants = self.constants.iter_mut().map(|c| &mut c.span);
		records
			.chain(enums)
			.chain(objects)
			.chain(callbacks)
			.chain(functions)
			.chain(constants)
	}

	/// The path an exported record, enum, or object is shown at, which keys its names.
	pub fn shown(&self, ty: &Type) -> &Path {
		match ty {
			Type::Record(i) => &self.records[*i].shown,
			Type::Enum(i) => &self.enums[*i].shown,
			Type::Object(i) => &self.objects[*i].shown,
			ty => unreachable!("only an exported type is shown: {ty:?}"),
		}
	}

	/// The defining crate home of a named exported type, if `ty` names one.
	pub fn type_home(&self, ty: &Type) -> Option<&Home> {
		match ty {
			Type::Record(i) => Some(&self.records[*i].home),
			Type::Enum(i) => Some(&self.enums[*i].home),
			Type::Object(i) => Some(&self.objects[*i].home),
			Type::Callback(i, _) => Some(&self.callbacks[*i].home),
			_ => None,
		}
	}

	/// Each object whose handle a call borrows or moves as it lifts a value of `ty`, into
	/// `out`: its own, and those its records and enums hold. `seen` holds the records and
	/// enums already walked, as `(is_enum, index)`.
	pub fn handles(&self, ty: &Type, out: &mut Vec<usize>, seen: &mut Vec<(bool, usize)>) {
		match ty {
			Type::Object(i) => out.push(*i),
			Type::Option(inner) | Type::Box(inner) | Type::Ref(_, inner) | Type::List(_, inner) | Type::Arc(inner) => {
				self.handles(inner, out, seen)
			}
			Type::Result(ok, err) => {
				self.handles(ok, out, seen);
				self.handles(err, out, seen);
			}
			Type::Tuple(elements) => elements.iter().for_each(|ty| self.handles(ty, out, seen)),
			Type::Record(i) if !seen.contains(&(false, *i)) => {
				seen.push((false, *i));
				(self.records[*i].fields.iter()).for_each(|f| self.handles(&f.ty, out, seen));
			}
			Type::Enum(i) if !seen.contains(&(true, *i)) => {
				seen.push((true, *i));
				(self.enums[*i].variants.iter().flat_map(|v| &v.fields)).for_each(|f| self.handles(&f.ty, out, seen));
			}
			_ => {}
		}
	}

	/// Whether a shared borrow may cross by copying its referent, provided no escaping loan needs its storage.
	pub fn auto_copy(&self, ty: &Type) -> bool {
		match ty {
			Type::Record(i) => self.records[*i].traits.auto_copy(),
			Type::Enum(i) => self.enums[*i].traits.auto_copy(),
			Type::Object(i) => self.objects[*i].copy && !self.objects[*i].traits.borrows,
			Type::List(Collection::Array(_), inner) | Type::Option(inner) => self.auto_copy(inner),
			Type::Tuple(fields) => fields.iter().all(|ty| self.auto_copy(ty)),
			Type::Result(ok, err) => self.auto_copy(ok) && self.auto_copy(err),
			Type::Unit
			| Type::Bool
			| Type::Int(_)
			| Type::NonZero(_)
			| Type::U128
			| Type::I128
			| Type::NonZeroU128
			| Type::NonZeroI128
			| Type::F32
			| Type::F64
			| Type::Char
			| Type::Duration
			| Type::Array(_)
			| Type::SocketAddr(_)
			| Type::IpAddr(_)
			| Type::Bound(_)
			| Type::Bounds(_) => true,
			_ => false,
		}
	}

	/// Whether a shared parameter can borrow a caller's value just for this call.
	/// The extractor interns or rejects stored inputs and traces outlives bounds
	/// to each result slot, including converted returns and borrowed errors.
	pub fn call_view(&self, function: &Function, n: usize) -> bool {
		let param = &function.params[n];
		let Type::Ref(Mutability::Not, inner) = &param.ty else {
			return false;
		};
		// Only a scalar has the older single lender list. A missing tuple
		// component or error in an extracted signature is not proof of absence.
		// Synthetic FromStr calls cannot lend their input by the trait signature.
		if function.future
			|| param.interned
			|| (function.access == Access::Call
				&& (matches!(function.ok, Type::Tuple(_)) || function.err.is_some())
				&& function.loans.len() != function.slots().count())
			|| function.slots().any(|(_, lenders, _)| lenders.contains(&Arg::Param(n)))
		{
			return false;
		}
		match &**inner {
			Type::Str | Type::Slice => true,
			Type::Record(_) | Type::List(Collection::Slice, _) => {
				!self.auto_copy(inner) && self.view_value(inner, &mut std::collections::HashSet::new())
			}
			_ => false,
		}
	}

	// Reconstruct only values whose entire representation can be read without
	// moving a handle, borrowing hidden storage or running foreign code.
	fn view_value(&self, ty: &Type, seen: &mut std::collections::HashSet<(bool, usize)>) -> bool {
		match ty {
			Type::Record(i) => {
				let record = &self.records[*i];
				!record.traits.borrows
					&& (!seen.insert((false, *i)) || record.fields.iter().all(|f| self.view_value(&f.ty, seen)))
			}
			Type::Enum(i) => {
				let e = &self.enums[*i];
				!e.traits.borrows
					&& (!seen.insert((true, *i))
						|| e.variants
							.iter()
							.flat_map(|v| &v.fields)
							.all(|f| self.view_value(&f.ty, seen)))
			}
			// Rebuilding a map, set or heap can reorder items and call user Hash or Ord.
			Type::List(
				Collection::Vec
				| Collection::Slice
				| Collection::Box
				| Collection::Array(_)
				| Collection::VecDeque
				| Collection::SmallVec(_),
				t,
			)
			| Type::Box(t)
			| Type::Option(t) => self.view_value(t, seen),
			Type::Result(ok, err) => self.view_value(ok, seen) && self.view_value(err, seen),
			Type::Tuple(parts) => parts.iter().all(|t| self.view_value(t, seen)),
			Type::String | Type::Vec | Type::Bytes | Type::PathBuf | Type::Range(_) => true,
			Type::Object(_) => false,
			_ => self.auto_copy(ty),
		}
	}

	/// Whether a value of `ty` holds a float anywhere, its records' and enums' included, so a
	/// language comparing it itself must use IEEE `==`, as Rust does: NaN unequal even to
	/// itself, and -0.0 equal to 0.0.
	pub fn holds_float(&self, ty: &Type) -> bool {
		self.floats(ty, &mut std::collections::HashSet::new())
	}

	fn floats(&self, ty: &Type, seen: &mut std::collections::HashSet<(bool, usize)>) -> bool {
		match ty {
			Type::F32 | Type::F64 => true,
			Type::Option(inner) | Type::Box(inner) | Type::Ref(_, inner) | Type::List(_, inner) => {
				self.floats(inner, seen)
			}
			Type::Result(ok, err) => self.floats(ok, seen) || self.floats(err, seen),
			Type::Tuple(elements) => elements.iter().any(|e| self.floats(e, seen)),
			// A type already seen is being looked through, so it adds nothing new.
			Type::Record(i) => {
				seen.insert((false, *i)) && self.records[*i].fields.iter().any(|f| self.floats(&f.ty, seen))
			}
			Type::Enum(i) => {
				seen.insert((true, *i))
					&& (self.enums[*i].variants.iter())
						.flat_map(|v| &v.fields)
						.any(|f| self.floats(&f.ty, seen))
			}
			_ => false,
		}
	}

	/// This API with only the functions `keep` keeps, as a binding exports it: what takes a
	/// JNI value only Kotlin's does, and what takes or returns a JavaScript object only the
	/// web's, so every other exports only what is [`Function::native`].
	pub fn only(&self, keep: fn(&Function) -> bool) -> Api {
		let mut api = self.clone();
		let keep = |methods: &mut Vec<Function>| methods.retain(keep);
		api.records.iter_mut().for_each(|r| keep(&mut r.methods));
		api.enums.iter_mut().for_each(|e| keep(&mut e.methods));
		api.objects.iter_mut().for_each(|o| keep(&mut o.methods));
		keep(&mut api.functions);
		api
	}

	/// Whether a call may make a value that is not `Send`, an object or a future, whose
	/// thread a binding running a loop gives a wake to drain its frees elsewhere.
	pub fn unsent(&self) -> bool {
		let records = self.records.iter().flat_map(|r| &r.methods);
		let enums = self.enums.iter().flat_map(|e| &e.methods);
		let objects = self.objects.iter().flat_map(|o| &o.methods);
		self.objects.iter().any(|o| !o.send)
			|| records
				.chain(enums)
				.chain(objects)
				.chain(&self.functions)
				.any(|f| f.future && !f.send)
	}

	/// Whether a function takes a future C implements of a payload, which C's runtime then
	/// declares, with its payload and the adapter that hands a future's own data over as one.
	pub fn payloads(&self) -> bool {
		let records = self.records.iter().flat_map(|r| &r.methods);
		let enums = self.enums.iter().flat_map(|e| &e.methods);
		let objects = self.objects.iter().flat_map(|o| &o.methods);
		(records.chain(enums).chain(objects).chain(&self.functions))
			.any(|f| f.params.iter().any(|p| matches!(p.ty, Type::PayloadFuture(_))))
	}

	/// Whether an item on `on` is on every target the API serves.
	pub fn everywhere(&self, on: On) -> bool {
		on.0 & self.all().0 == self.all().0
	}

	/// A static consumer always links the full archive for its platform.
	pub fn on_all_static_targets(&self, on: On) -> bool {
		self.targets
			.iter()
			.enumerate()
			.all(|(i, target)| target.ends_with("@default") || on.0 & (1 << i) != 0)
	}

	/// Every target the API serves.
	pub fn all(&self) -> On {
		On(u64::MAX >> (64 - self.targets.len()))
	}

	/// The targets of `on`, by name.
	pub fn named(&self, on: On) -> Vec<&str> {
		(self.targets.iter().enumerate())
			.filter(|(i, _)| on.0 >> i & 1 == 1)
			.map(|(_, target)| target.as_str())
			.collect()
	}

	/// A type's Rust path with its instance's arguments, such as
	/// `moq_mux::catalog::Producer<moq_mux::catalog::hang::Extra>`.
	pub fn rust(&self, path: &Path, args: &[Type]) -> String {
		let path = path.join("::");
		match args {
			[] => path,
			args => {
				let args: Vec<String> = args.iter().map(|arg| self.arg(arg)).collect();
				format!("{path}<{}>", args.join(", "))
			}
		}
	}

	/// A type argument, as [`Self::rust`] spells it.
	fn arg(&self, ty: &Type) -> String {
		match ty {
			Type::Unit => "()".to_string(),
			Type::Bool => "bool".to_string(),
			Type::Int(int) => int.rust().to_string(),
			Type::NonZero(int) => format!("std::num::NonZero<{}>", int.rust()),
			Type::F32 => "f32".to_string(),
			Type::F64 => "f64".to_string(),
			Type::Char => "char".to_string(),
			Type::String => "String".to_string(),
			Type::Bytes => "bytes::Bytes".to_string(),
			Type::Duration => "std::time::Duration".to_string(),
			Type::Record(i) => self.rust(&self.records[*i].path, &self.records[*i].args),
			Type::Enum(i) => self.rust(&self.enums[*i].path, &self.enums[*i].args),
			Type::Object(i) => self.rust(&self.objects[*i].path, &self.objects[*i].args),
			Type::Const(value) => value.to_string(),
			other => unreachable!("no type argument is {other:?}"),
		}
	}
}

/// The targets an item compiles on, as a bit for each index into [`Api::targets`]: at
/// most 64 targets.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, serde::Serialize, serde::Deserialize)]
pub struct On(pub u64);

impl On {
	/// On every target, as a single target's API is.
	pub const ALL: On = On(u64::MAX);
}

/// A Rust path: its export's package name in snake case, unique among the exports, then
/// the path from that crate's root, such as `["moq_net", "track", "Producer", "append_group"]`.
pub type Path = Vec<String>;

/// The crate an item belongs to, and how much of its path lies outside that crate.
#[derive(Clone, Default, PartialEq, Eq, Debug, serde::Serialize, serde::Deserialize)]
pub struct Home {
	/// The crate's name, followed by `#` and a number for a later crate of a name an
	/// earlier one has: the one defining the item, or for an instance, the last of its own
	/// and its arguments' crates in [`Api::crates`], so a crate's items name only types of
	/// crates before it.
	pub krate: String,
	/// How many leading segments of its `shown` path, the facade's root among them, name
	/// no module of that crate: the facade's own modules.
	pub outside: usize,
}

/// A struct whose fields are all `pub`, or a `Copy` type C cannot see inside: a value,
/// copied across.
#[derive(Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Record {
	pub path: Path,
	pub home: Home,
	/// Its path with its instance's arguments, which the config names it by, such as
	/// `moq_mux::catalog::Producer<moq_mux::catalog::hang::Extra>`.
	pub shown: Path,
	/// The type and const arguments of the instance it is, empty unless the type is generic.
	pub args: Vec<Type>,
	pub span: SourceSpan,
	/// The targets it compiles on.
	pub on: On,
	pub docs: String,
	/// Its `#[deprecated]` note, if it is deprecated: empty for none. A baseline written
	/// before it has none.
	#[serde(default)]
	pub deprecated: Option<String>,
	pub fields: Vec<Field>,
	/// Whether its fields are positional, named `0`, `1`, ...
	pub tuple: bool,
	pub methods: Vec<Function>,
	pub traits: Traits,
	/// For a `Copy` type with private fields, which has no `fields`: its bytes, which only
	/// Rust reads or writes, its `pub` fields through accessors among its `methods`.
	pub opaque: Option<Opaque>,
	/// For an opaque value, its size on each target, by target, which the glue asserts, as
	/// a value has no padding only at that size. A baseline written before it existed has
	/// none, as its records had.
	#[serde(default)]
	pub sizes: std::collections::BTreeMap<String, u64>,
}

/// A `Copy` type held as its bytes, which every language copies and none reads.
#[derive(Clone, Copy, PartialEq, Eq, Debug, serde::Serialize, serde::Deserialize)]
pub struct Opaque {
	/// Its size and alignment: on several targets, the largest of each, so one binding
	/// holds it on all of them.
	pub size: u64,
	pub align: u64,
	/// Whether its bytes are its fields' with no padding between them, each an integer, a
	/// `bool`, or a `char`, and each struct's `PartialEq` in it, if any, a built-in derive
	/// or std's, so two values Rust calls equal have equal bytes: on several targets, on all of them.
	pub dense: bool,
	/// How many lifetime parameters it has, each `'static` in the export, as an object's.
	pub lifetimes: usize,
	/// Whether it is a foreign type the facade maps, such as `std::time::Instant`: its path
	/// is the type's in its own crate.
	pub foreign: bool,
}

impl Opaque {
	/// Whether it fits a 64-bit word, which a language may hold it in with no allocation.
	pub fn word(&self) -> bool {
		self.size <= 8
	}

	/// Whether a language may hold it in a word and compare that word: it fits one and is
	/// dense, so values Rust calls equal have equal bits. Kotlin's type for it turns on
	/// this, so a change of it breaks Kotlin's compiled callers.
	pub fn compared(&self) -> bool {
		self.word() && self.dense
	}

	/// The bytes of each unit its C struct holds it in, by its alignment, at most 8.
	pub fn unit(&self) -> u64 {
		self.align.clamp(1, 8)
	}

	/// How many units its C struct holds: at least one, as C has no empty struct.
	pub fn units(&self) -> u64 {
		self.size.div_ceil(self.unit()).max(1)
	}

	/// How many 64-bit words hold its C struct.
	pub fn words(&self) -> u64 {
		(self.units() * self.unit()).div_ceil(8)
	}
}

#[derive(Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Field {
	/// Its Rust name: a number for a positional field.
	pub name: String,
	pub docs: String,
	/// Its `#[deprecated]` note, if it is deprecated: empty for none. A baseline written
	/// before it has none.
	#[serde(default)]
	pub deprecated: Option<String>,
	pub ty: Type,
}

/// An enum: a value, copied across. Without fields in any variant, it is a plain
/// enumeration.
#[derive(Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Enum {
	pub path: Path,
	pub home: Home,
	pub shown: Path,
	pub args: Vec<Type>,
	pub span: SourceSpan,
	/// The targets it compiles on.
	pub on: On,
	pub docs: String,
	/// Its `#[deprecated]` note, if it is deprecated: empty for none. A baseline written
	/// before it has none.
	#[serde(default)]
	pub deprecated: Option<String>,
	pub variants: Vec<Variant>,
	/// Whether another crate can match it without a wildcard arm.
	pub exhaustive: bool,
	pub methods: Vec<Function>,
	pub traits: Traits,
	/// Whether it is a foreign type the facade maps rather than exports, such as
	/// `tracing::Level`: its path is the type's in its own crate, and each variant is the
	/// type's constant of that name in upper snake case.
	pub foreign: bool,
}

#[derive(Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Variant {
	pub name: String,
	/// Its discriminant, for an enum without fields.
	pub discriminant: i128,
	pub fields: Vec<Field>,
	pub tuple: bool,
	/// The targets it compiles on.
	pub on: On,
}

impl Enum {
	/// Whether no variant has fields.
	pub fn plain(&self) -> bool {
		self.variants.iter().all(|v| v.fields.is_empty())
	}
}

/// Any other type: a handle to a value the foreign side never sees inside, shared behind
/// an `Arc`, whose receivers borrow it as Rust's do, checked at run time.
#[derive(Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Object {
	/// Drop glue is bounded and callback-free, with only system deallocation.
	#[serde(default)]
	pub trivial_drop: bool,
	pub path: Path,
	pub home: Home,
	pub shown: Path,
	pub args: Vec<Type>,
	pub span: SourceSpan,
	/// The targets it compiles on.
	pub on: On,
	pub docs: String,
	/// Its `#[deprecated]` note, if it is deprecated: empty for none. A baseline written
	/// before it has none.
	#[serde(default)]
	pub deprecated: Option<String>,
	/// Whether it is `Sync`: if not, `&self` borrows it on one thread at a time. One that is
	/// not `Send` is not, as only its thread borrows it.
	pub sync: bool,
	/// Whether it is `Send`: if not, its value stays on the thread that made it, which alone
	/// borrows, moves, or drops it. A baseline written before it has none, as every
	/// object was.
	#[serde(default = "yes")]
	pub send: bool,
	/// Whether it is `Copy`, which only one that may have padding under some layout is, any
	/// other being a value: taken by value, it is copied out of its handle, as Rust copies
	/// it, rather than moved out.
	pub copy: bool,
	/// Whether copies of its handle may share one value, since no call tells that apart
	/// from `Clone` but by an `Arc`'s or `Rc`'s count: it is `Clone` and `Sync`, its clone owns no state that changes
	/// behind `&` or counts clones, and no export borrows it mutably.
	pub shared: bool,
	/// How many lifetime parameters it has, each `'static` in the export.
	pub lifetimes: usize,
	pub methods: Vec<Function>,
	pub traits: Traits,
	/// The variants of the enum it is, by name alone, as none of their fields reaches the
	/// API: Python raises a subclass per variant of an error. A baseline written before it
	/// has none.
	#[serde(default)]
	pub variants: Vec<Variant>,
	/// Whether it is a foreign type, such as `url::Url`, that the facade maps rather than
	/// exports: its path is the type's in its own crate, not in the facade.
	pub foreign: bool,
	/// What its handle holds of another crate's type, held erased, which the glue never
	/// names: a handle with none of its API. A baseline written before the by-value form
	/// has a `bool`, the `Arc` form's.
	#[serde(deserialize_with = "held")]
	pub opaque: Option<Held>,
}

/// An [`Object::opaque`], read from a baseline written before the by-value form as the
/// `bool` the `Arc` form was.
fn held<'de, D: serde::Deserializer<'de>>(de: D) -> Result<Option<Held>, D::Error> {
	#[derive(serde::Deserialize)]
	#[serde(untagged)]
	enum Either {
		Arc(bool),
		Held(Option<Held>),
	}
	Ok(match serde::Deserialize::deserialize(de)? {
		Either::Arc(arc) => arc.then_some(Held::Arc),
		Either::Held(held) => held,
	})
}

/// What an opaque handle holds of another crate's type.
#[derive(Clone, Copy, PartialEq, Eq, Debug, serde::Serialize, serde::Deserialize)]
pub enum Held {
	/// An `Arc` of it, which Rust takes back as the `Arc`, and clones share.
	Arc,
	/// The value itself, which Rust takes back by value or borrows.
	Value,
}

/// A `pub` trait: implemented by the foreign side, through a table of functions.
#[derive(Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Callback {
	pub path: Path,
	pub home: Home,
	pub span: SourceSpan,
	/// The targets it compiles on.
	pub on: On,
	pub docs: String,
	/// Its `#[deprecated]` note, if it is deprecated: empty for none. A baseline written
	/// before it has none.
	#[serde(default)]
	pub deprecated: Option<String>,
	/// Its required methods, each taking `&self` or `&mut self`.
	pub methods: Vec<Function>,
}

/// The std traits a type's impls export.
#[derive(Default, Clone, Copy, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Traits {
	/// rustc proved Copy for this instance. Clone alone can run arbitrary code.
	#[serde(default)]
	pub copy: bool,
	/// A lifetime or a reference field, including one hidden in a private Copy value.
	#[serde(default)]
	pub borrows: bool,
	pub clone: bool,
	pub eq: bool,
	/// `Hash`, which a language hashes a value by where its equality is Rust's `PartialEq`.
	/// A baseline written before it has none.
	#[serde(default)]
	pub hash: bool,
	/// `PartialOrd` with itself, and whether it is a total order too, `Ord`. A baseline
	/// written before it has none.
	#[serde(default)]
	pub ord: Order,
	pub display: bool,
	pub debug: bool,
	pub default: bool,
	/// Whether Rust's built-in derive supplied the type's own PartialEq implementation.
	#[serde(default)]
	pub derived_eq: bool,
	/// Whether Rust's built-in derive supplied the type's own Hash implementation.
	#[serde(default)]
	pub derived_hash: bool,
	/// Whether its `PartialEq` runs only derived impls and std's over primitives, so a call
	/// of it is a leaf, as `Abi::trait_class` says. A baseline written before it has none.
	#[serde(default)]
	pub leaf_eq: bool,
	/// The same of its `Hash`, through the glue's hasher.
	#[serde(default)]
	pub leaf_hash: bool,
	/// Whether each of those leaves walks a size fixed by the type, no string, slice, `Vec`,
	/// or type holding itself, whose length the caller picks.
	#[serde(default)]
	pub leaf_sized: bool,
}

impl Traits {
	fn auto_copy(self) -> bool {
		self.copy && !self.borrows
	}
}

/// How a type orders its values.
#[derive(Default, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug, serde::Serialize, serde::Deserialize)]
pub enum Order {
	/// No `PartialOrd`.
	#[default]
	None,
	/// `PartialOrd` alone: two values may be unordered, so a binding exports only the
	/// partial comparison, never its language's total one.
	Partial,
	/// `Ord` as well, a total order agreeing with `PartialOrd`.
	Total,
}

/// The borrow in one top-level return slot, independent of its siblings.
#[derive(Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Loan {
	pub lenders: Vec<Arg>,
	/// The exported referent needs a conversion, so its storage cannot be lent as the mapped type.
	#[serde(default, skip_serializing_if = "std::ops::Not::not")]
	pub converted: bool,
	/// Whether the legacy form cannot clone this borrow.
	pub strict: bool,
}

/// A function or method.
#[derive(Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Function {
	/// Its path, ending in its own name: a method's goes through its type's.
	pub path: Path,
	/// Its path with the arguments of its type's instance and its own, which the config
	/// names it by: `moq_mux::catalog::Producer<moq_mux::catalog::hang::Extra>::stats`.
	pub shown: Path,
	pub span: SourceSpan,
	/// The targets it compiles on.
	pub on: On,
	/// Its doc comment, as Markdown.
	pub docs: String,
	/// Its `#[deprecated]` note, if it is deprecated: empty for none. A baseline written
	/// before it has none.
	#[serde(default)]
	pub deprecated: Option<String>,
	pub receiver: Option<Receiver>,
	pub params: Vec<Param>,
	/// Where among Rust's parameters each `()` one sits, which C does not pass.
	pub units: Vec<usize>,
	/// What it returns, or for a future, what the future does.
	pub ok: Type,
	/// The error of a `Result` it returns: `String` for another crate's error, as its message.
	pub err: Option<Type>,
	/// Whether it returns a future: an `async fn`, or a value that implements `Future`.
	pub future: bool,
	/// For a future, whether the call itself runs code, as a function that is not
	/// `async` returning one does: the export calls it at once, and polls what it returns.
	pub eager: bool,
	/// For an eager future, whether what it returns borrows its arguments: the export owns
	/// them, as it does an `async fn`'s, and keeps them until the future is dropped. A
	/// baseline written before it has none.
	#[serde(default)]
	pub holds: bool,
	/// The parameter it polls its task through, if any: C passes a waker for it or, for a
	/// future made of a returned `Poll`, the future's poll supplies it.
	pub task: Option<Task>,
	/// For a future, whether it is `Send`: if not, it stays on the thread that made it,
	/// which alone polls or drops it. A baseline written before it has none, as every
	/// future was.
	#[serde(default = "yes")]
	pub send: bool,
	/// Whether it returns another crate's iterator, whose items the export collects into
	/// the array it returns.
	pub collect: bool,
	/// Whether it returns a borrow of an object that is not `Clone`, which C holds as a handle
	/// lent from its receiver's: shared, until the receiver's value is borrowed
	/// exclusively, moved out, or freed.
	pub lends: bool,
	/// Whether it is a `&mut self` method of an object returning an object that borrows its
	/// receiver, which C holds as a handle owning that value and the receiver's exclusive
	/// borrow, given back once the value drops. A baseline written before it has none.
	#[serde(default)]
	pub lends_mut: bool,
	/// For a method of a type its receiver's type derefs to, how many `Deref`s reach it from
	/// the receiver's handle, each a `DerefMut` for `&mut self`, as Rust's auto-deref does.
	#[serde(default)]
	pub derefs: usize,
	/// No reachable MIR can invoke foreign code, including indirectly.
	#[serde(default)]
	pub no_foreign_callback: bool,
	/// Bounded MIR with no blocking or foreign calls: a method's body, or a field's read or
	/// write, and each `Deref` on the way to it. `Abi::call_class` proves the glue's part.
	#[serde(default)]
	pub no_block: bool,
	/// Whether a lifetime of an object it takes is `'static`, or names something else in the
	/// signature, so the value may outlive the call or carry its borrow out of it: a handle an
	/// exclusive lend returned fails it, since its borrow is the lend's.
	#[serde(default)]
	pub ties: bool,
	/// The arguments what it returns borrows from, as rustc's region constraints relate their
	/// lifetimes to the return's: each that borrows or holds a lifetime it names, or one that
	/// outlives it by the signature's bounds or its types' well-formedness, and [`Arg::Static`]
	/// for a borrow of `'static` or of a lifetime no argument names. Empty for a return
	/// borrowing nothing, a future's, and a constant's. A baseline written before it has none.
	#[serde(default, skip_serializing_if = "Vec::is_empty")]
	pub lenders: Vec<Arg>,
	/// For a tuple or Result, one entry per success element (one for a scalar),
	/// followed by the error, if present. Older baselines have no slot information.
	#[serde(default, skip_serializing_if = "Vec::is_empty")]
	pub loans: Vec<Loan>,
	/// Whether only C's `std_ref` carries it: it returns a borrow of an object that is not
	/// `Clone` that no handle lent from its receiver alone stands for, so a binding still on
	/// lent handles refuses it. A baseline written before it has none.
	#[serde(default, skip_serializing_if = "std::ops::Not::not")]
	pub strict: bool,
	/// What it reads: Rust's function, a field it reads or writes, or a constant named as it is.
	pub access: Access,
	/// The instance it is, if a type parameter exports at several.
	pub instance: Option<Instance>,
	/// Where it belongs: a method with its type, unless its instance names a later crate's
	/// type, which it then belongs with.
	pub home: Home,
}

/// An instance of a generic function or method, at one of the arguments a type or const
/// parameter exports at.
#[derive(Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Instance {
	/// The arguments of its declared type and const parameters, which the call names, as
	/// Rust cannot infer one no argument names; its argument infers an `impl Trait` one,
	/// and one left `None`, which takes a lent closure or a foreign implementation.
	pub args: Vec<Option<Type>>,
	/// The arguments that tell it from its other instances, which name it.
	pub named: Vec<Type>,
}

/// A type's key: one for every kind, so a type that becomes another kind is changed.
pub fn type_key(path: &[String]) -> String {
	format!("type {}", path.join("::"))
}

/// A function or accessor identity, independent of its generated name.
pub fn function_key(function: &Function) -> String {
	let kind = match function.access {
		Access::Field { set: false, .. } => "get",
		Access::Field { set: true, .. } => "set",
		_ => "fn",
	};
	format!("{kind} {}", function.shown.join("::"))
}

/// What an exported function reads.
#[derive(Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Access {
	/// It calls the function.
	Call,
	/// It reads a `pub` field of its receiver, or with `set` assigns it; `through` the
	/// reference the field holds, which then has no setter.
	Field {
		set: bool,
		#[serde(default, skip_serializing_if = "std::ops::Not::not")]
		through: bool,
		#[serde(default, skip_serializing_if = "Read::is_borrow")]
		read: Read,
		/// Whether the field holds an `UnsafeCell` inline, so that reading it unaligned, as
		/// `Take` does, would race: no target where it does may merge with one reading it that
		/// way, as its struct's packing may differ between targets.
		#[serde(default, skip_serializing_if = "std::ops::Not::not")]
		unfrozen: bool,
		/// Whether the field's type is `Copy` on its target, which `Copy` reads it by: a merge
		/// reads it that way for a target that borrows it only where that target has it so.
		#[serde(default, skip_serializing_if = "std::ops::Not::not")]
		copy: bool,
	},
	/// It reads a constant that is not a `bool` or integer.
	Const,
	/// It parses its receiver's type from text, with `FromStr`, failing with the parse
	/// error's message: a foreign type exported as an object.
	Parse,
	/// It writes its receiver as text, with `Display`: a foreign type exported as an object.
	Text,
}

/// How a getter reads a field in Rust, which the field's struct decides: a `repr(packed)`
/// one's field may lie unaligned, which rustc refuses a reference to.
///
/// A getter's value is the same through any mode that compiles, and the order is how far one
/// reaches: `Take` reads any field on any layout, `Copy` any `Copy` one. The merge of two
/// targets' getters of a field reads it the greater of theirs, but by `Take` rather than `Copy`
/// where a target that borrows the field does not have it `Copy` (`Access::Field`'s `copy`),
/// and not at all where that reads out unaligned what the other target holds an `UnsafeCell`
/// in (`unfrozen`), which is a difference between the targets.
#[derive(Clone, Copy, Default, PartialEq, Eq, PartialOrd, Ord, serde::Serialize, serde::Deserialize)]
pub enum Read {
	/// It borrows the field.
	#[default]
	Borrow,
	/// It copies the field out, as `Copy` allows of an unaligned one.
	Copy,
	/// It reads the field out unaligned into a `ManuallyDrop`, which never drops it: the
	/// struct still owns and drops the original.
	Take,
}

impl Read {
	fn is_borrow(&self) -> bool {
		*self == Self::Borrow
	}
}

impl Function {
	/// The success slots in order, followed by the error, with their own lenders.
	pub fn slots(&self) -> impl Iterator<Item = (&Type, &[Arg], bool)> {
		let ok = match &self.ok {
			Type::Tuple(fields) => fields.as_slice(),
			ty => std::slice::from_ref(ty),
		};
		ok.iter().chain(&self.err).enumerate().map(move |(n, ty)| {
			if let Some(loan) = self.loans.get(n) {
				(ty, loan.lenders.as_slice(), loan.strict)
			} else if n == 0 && !matches!(self.ok, Type::Tuple(_)) {
				(ty, self.lenders.as_slice(), self.strict)
			} else {
				(ty, &[][..], false)
			}
		})
	}

	pub fn name(&self) -> &str {
		self.path.last().expect("a function has a name")
	}

	/// Each error a binding raises or catches for it: its own, then that of each future of a
	/// `Result` it takes, whose implementation raises it for Rust to read.
	pub fn errors(&self) -> impl Iterator<Item = &Type> {
		let taken = self.params.iter().filter_map(|p| match &p.ty {
			Type::ValueFuture(output) => output.err.as_ref(),
			_ => None,
		});
		self.err.iter().chain(taken)
	}

	/// Whether it takes a JNI value, which only Kotlin has to pass: no other language
	/// exports it.
	pub fn jni(&self) -> bool {
		self.params.iter().any(|p| matches!(p.ty, Type::Jni(_)))
	}

	/// Whether it takes or returns a JavaScript object, which only the web binding holds: no
	/// other language exports it.
	pub fn js(&self) -> bool {
		let params = self.params.iter().map(|p| &p.ty);
		(params.chain([&self.ok]).chain(&self.err)).any(|ty| matches!(ty.base(), Type::Js(_)))
	}

	/// Whether every binding but Kotlin's and the web's exports it: it takes no JNI value and
	/// takes or returns no JavaScript object.
	pub fn native(&self) -> bool {
		!self.jni() && !self.js()
	}

	/// Whether Kotlin's binding exports it: it takes or returns no JavaScript object.
	pub fn kotlin(&self) -> bool {
		!self.js()
	}

	/// Whether the web binding exports it: it takes no JNI value.
	pub fn web(&self) -> bool {
		!self.jni()
	}

	/// What it yields as a stream, if it is one: a method `next` of `&self` or `&mut self`,
	/// taking nothing else, whose future outputs `Option<T>` or `Result<Option<T>, E>`. Each
	/// binding adds an adapter iterating it in its language's own protocol, beside it.
	pub fn stream(&self) -> Option<&Type> {
		let Type::Option(item) = &self.ok else { return None };
		let receiver = matches!(self.receiver, Some(Receiver::Ref | Receiver::Mut));
		(self.future && receiver && self.params.is_empty() && self.name() == "next").then_some(item)
	}
}

/// A parameter a function polls its task through.
#[derive(Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Task {
	/// Its place among the parameters after `self`.
	pub at: usize,
	pub kind: TaskKind,
}

/// What a [`Task`] parameter is.
#[derive(Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub enum TaskKind {
	/// `&Context` or `&mut Context`: made from C's waker, or the future's own.
	Context(Mutability),
	/// A reference to an object made from a `Waker` by its associated function `make`, which
	/// the future makes from its waker at each poll and keeps until the next.
	Made { object: usize, make: String },
}

/// An argument of a call, which what it returns may borrow from.
#[derive(Clone, Copy, PartialEq, Eq, Debug, serde::Serialize, serde::Deserialize)]
pub enum Arg {
	/// Its `self`.
	Receiver,
	/// Its parameter at this place among [`Function::params`].
	Param(usize),
	/// An argument C does not pass, such as a `()` or a task's context, which lends nothing
	/// C holds.
	Unpassed,
	/// `'static`, which no argument lends, so a borrow of it names no lender and outlives
	/// every value: of a `'static` lifetime, or of one no argument names, which a caller may
	/// take as `'static`. A lifetime an object holds, which the export names `'static`, is
	/// lent from that object instead, as it may be an exclusive lend's.
	Static,
}

/// How a method takes `self`.
#[derive(Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Receiver {
	/// `&self`
	Ref,
	/// `&mut self`
	Mut,
	/// `self`
	Owned,
}

#[derive(Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Param {
	pub name: String,
	pub ty: Type,
	/// Whether it is a `&str` or `&[u8]` that must be `'static`, which the glue interns: it
	/// leaks each distinct value once and lends that copy to every later call with equal
	/// content.
	pub interned: bool,
}

/// A `pub const`.
#[derive(Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Constant {
	pub path: Path,
	pub home: Home,
	pub span: SourceSpan,
	/// The targets it compiles on.
	pub on: On,
	pub docs: String,
	/// Its `#[deprecated]` note, if it is deprecated: empty for none. A baseline written
	/// before it has none.
	#[serde(default)]
	pub deprecated: Option<String>,
	pub value: Literal,
}

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, serde::Serialize, serde::Deserialize)]
pub enum Literal {
	Bool(bool),
	Int(Int, i128),
}

impl std::fmt::Display for Literal {
	/// The value as Rust writes it.
	fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
		match self {
			Literal::Bool(b) => write!(f, "{b}"),
			Literal::Int(_, v) => write!(f, "{v}"),
		}
	}
}

/// A type as the API uses it, in the exact form the Rust side takes or returns.
#[derive(Clone, PartialEq, Eq, Hash, Debug, serde::Serialize, serde::Deserialize)]
pub enum Type {
	Unit,
	Bool,
	Int(Int),
	/// `std::num::NonZero<T>` of an integer, which crosses as `T`: a zero passed in fails
	/// the binding's check.
	NonZero(Int),
	/// `u128`, which C passes as its two `u64` halves.
	U128,
	/// `i128`, which C passes as the two `u64` halves of its two's-complement bits, as a
	/// `u128`'s.
	I128,
	/// `std::num::NonZero<u128>`, which crosses as a `u128`: a zero passed in fails the
	/// binding's check.
	NonZeroU128,
	/// `std::num::NonZero<i128>`, which crosses as an `i128`: a zero passed in fails the
	/// binding's check.
	NonZeroI128,
	F32,
	F64,
	Char,
	/// `str`, only behind a reference.
	Str,
	String,
	/// `[u8]`, only behind a reference.
	Slice,
	/// `Vec<u8>`
	Vec,
	/// `bytes::Bytes`
	Bytes,
	/// `std::time::Duration`
	Duration,
	/// `[u8; N]`, which C passes by value in a struct of its `N` bytes.
	Array(usize),
	/// `std::path::Path`, only behind a reference.
	Path,
	/// `std::path::PathBuf`
	PathBuf,
	/// `std::net::SocketAddr`, or `SocketAddrV4` or `SocketAddrV6` for one family.
	SocketAddr(Family),
	/// `std::net::IpAddr`, or `Ipv4Addr` or `Ipv6Addr` for one family.
	IpAddr(Family),
	/// A collection of `T`, which C passes and returns as an array of its items: `Vec<T>` of
	/// any `T` but `u8`, which is [`Type::Vec`], and behind a reference, `[T]` too; a boxed
	/// slice; a set; or a map, whose `T` is the tuple of a key and its value.
	List(Collection, Box<Type>),
	/// `std::task::Waker`, only as a parameter taken by value or a return: a returned
	/// `&Waker` is its clone, and a returned `Context` its waker's.
	Waker,
	/// A future the foreign side implements, of `()`, which Rust polls and frees: only as a
	/// parameter, which Rust takes as `Pin<Box<dyn Future<Output = ()> + Send>>`. A
	/// function returning a `Poll` takes it as `Pin<&mut _>`, which its future owns and
	/// lends to each poll.
	Future,
	/// A future the foreign side implements whose output is a [`Type::Payload`]: only as a
	/// parameter, which Rust takes as `Pin<Box<dyn Future<Output = Box<dyn Any + Send +
	/// Sync>> + Send>>` for a type parameter's unconstrained `Future::Output`: whether the
	/// future the call returns produces its output, which every input of that type parameter
	/// then shares, or Rust only drops it.
	PayloadFuture(bool),
	/// A future the foreign side implements whose output is a concrete value Rust reads, not
	/// `()`: only as a parameter, which Rust takes as `Pin<Box<dyn Future<Output = T> +
	/// Send>>`. Its ready poll sets the output in the slot it is lent, through a setter that
	/// takes the value as a parameter by value takes it.
	ValueFuture(Box<FutureOutput>),
	/// What a [`Type::PayloadFuture`] produced, which Rust only holds and hands back: the
	/// foreign side's data and the function that releases it, only as a return.
	Payload,
	/// A reader the foreign side implements, `io::Read` and `io::Seek`: only behind `&mut`
	/// as a parameter, lent for the call.
	Reader,
	/// A JNI value, only as a parameter of a function Kotlin alone exports.
	Jni(Jni),
	/// `rust2_web_host::Js<C>`, an object of the JavaScript class `C`'s `Class::NAME` names,
	/// which crosses as its token in the web module's table: only as a parameter, by value or
	/// behind `&`, or a return, of a function the web binding alone exports, which checks an
	/// object it takes is an instance of that class.
	Js(JsClass),
	Option(Box<Type>),
	/// `Result<T, E>` inside another type, or as a parameter: a value of its own, which C
	/// passes as a struct of whether it is `Ok`, its value, and its error. A function's or a
	/// closure's own `Result` is its [`Function::ok`] and [`Function::err`] instead. A `()`
	/// value or error is [`Type::Unit`], which the struct leaves out.
	Result(Box<Type>, Box<Type>),
	/// `Arc<T>` of an exported object, a [`Type::Object`], which crosses as that object's
	/// handle: returned, a handle sharing the `Arc`; taken, the `Arc` of the handle C lends,
	/// which an owned handle's value moves into once, and shares from then on.
	Arc(Box<Type>),
	/// `Box<T>`, of a non-trait type.
	Box(Box<Type>),
	Ref(Mutability, Box<Type>),
	Record(usize),
	Enum(usize),
	Object(usize),
	/// A foreign implementation of a callback trait, in the form the parameter takes.
	Callback(usize, Dyn),
	/// A closure the foreign side implements as a function and its data.
	Closure(Box<Closure>),
	/// `std::ops::Range` of an integer.
	Range(Int),
	/// `std::ops::Bound` of an integer.
	Bound(Int),
	/// `(Bound<T>, Bound<T>)` of an integer, the form a `RangeBounds<T>` parameter takes.
	Bounds(Int),
	/// A tuple of one element or more.
	Tuple(Vec<Type>),
	/// A const argument of an instance, such as the `8` of `Buffer<8>`.
	Const(Literal),
}

/// A [`Type::Closure`]: what it takes and returns.
#[derive(Clone, PartialEq, Eq, Hash, Debug, serde::Serialize, serde::Deserialize)]
pub struct Closure {
	/// Each value it takes, which Rust lends for the call: a value or a borrowed object.
	pub params: Vec<Type>,
	/// The owned return or success value, handed to Rust through a slot for ordinary records.
	pub ok: Type,
	/// The error of a `Result` it returns: a `String`.
	pub err: Option<Type>,
	/// Whether Rust keeps it past the call, calling it from any thread until it frees it,
	/// rather than only during the call.
	pub kept: bool,
}

/// What a foreign future's ready poll or a record-returning closure sets in a slot.
#[derive(Clone, PartialEq, Eq, Hash, Debug, serde::Serialize, serde::Deserialize)]
pub struct FutureOutput {
	/// What it produces, or for a `Result`, its value: a value the foreign side hands Rust
	/// as a parameter taken by value, or `()` beside an error.
	pub ok: Type,
	/// The error of a `Result` it produces, which the foreign side hands Rust as it does the
	/// value.
	pub err: Option<Type>,
}

/// The JavaScript class of a [`Type::Js`], as its `rust2_web_host::Class` impl says.
#[derive(Clone, PartialEq, Eq, Hash, Debug, serde::Serialize, serde::Deserialize)]
pub struct JsClass {
	/// Its `Class::NAME`: the global constructor `instanceof` checks against, an identifier.
	pub name: String,
	/// Its `Class::CLOSE`: whether an object Rust owns closes as it drops, and so as the
	/// module unloads while Rust still holds it.
	pub close: bool,
}

/// A [`Type::Jni`]: what of the calling Java thread a function takes.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, serde::Serialize, serde::Deserialize)]
pub enum Jni {
	/// `&mut jni::Env`: the env of the thread calling, which Kotlin passes for it.
	Env,
	/// `jni::objects::JObject`: a reference to any Java object, or null, which Kotlin passes
	/// as an `Any?`, valid for the call.
	Object,
}

/// The Rust collection a [`Type::List`] is, which Rust builds from its items in order.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, serde::Serialize, serde::Deserialize)]
pub enum Collection {
	/// `Vec<T>`
	Vec,
	/// `[T]`, only behind a reference.
	Slice,
	/// `Box<[T]>`
	Box,
	/// `std::collections::BTreeSet<T>`
	BTreeSet,
	/// `std::collections::BTreeMap<K, V>`
	BTreeMap,
	/// `serde_json::Map`, of `String` keys and `serde_json::Value`s.
	JsonMap,
	/// `[T; N]` of any `T` but `u8`, which is [`Type::Array`]: C passes and Rust returns its
	/// `N` items, whose count the binding checks where it converts a list into one.
	Array(usize),
	/// `std::collections::HashSet<T>`, of std's `RandomState`.
	HashSet,
	/// `std::collections::HashMap<K, V>`, of std's `RandomState`.
	HashMap,
	/// `std::collections::VecDeque<T>`
	VecDeque,
	/// `std::collections::BinaryHeap<T>`, whose items cross in the order `into_vec` gives,
	/// from which Rust builds it again.
	BinaryHeap,
	/// `smallvec::SmallVec<[T; N]>`, of smallvec 1, holding up to `N` inline.
	SmallVec(usize),
	/// `std::vec::IntoIter<T>`, which an `impl Iterator` parameter takes: only a parameter.
	Iter,
	/// `std::vec::IntoIter<&str>` or `std::vec::IntoIter<&[u8]>`, of a [`Type::String`] or
	/// [`Type::Vec`], each lent for the call: only a parameter.
	IterRef,
}

/// The addresses a socket or IP address type holds.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, serde::Serialize, serde::Deserialize)]
pub enum Family {
	/// IPv4 or IPv6: `SocketAddr` or `IpAddr`.
	Any,
	V4,
	V6,
}

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, serde::Serialize, serde::Deserialize)]
pub enum Mutability {
	Not,
	Mut,
}

/// How a parameter takes a foreign implementation of a trait.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, serde::Serialize, serde::Deserialize)]
pub enum Dyn {
	/// A type parameter or `impl Trait`, given the foreign type.
	Impl,
	/// `Box<dyn Trait>`
	Box,
	/// `Arc<dyn Trait>`
	Arc,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash, serde::Serialize, serde::Deserialize)]
pub enum Int {
	U8,
	U16,
	U32,
	U64,
	Usize,
	I8,
	I16,
	I32,
	I64,
	Isize,
}

impl Int {
	/// Its Rust name.
	pub fn rust(self) -> &'static str {
		match self {
			Int::U8 => "u8",
			Int::U16 => "u16",
			Int::U32 => "u32",
			Int::U64 => "u64",
			Int::Usize => "usize",
			Int::I8 => "i8",
			Int::I16 => "i16",
			Int::I32 => "i32",
			Int::I64 => "i64",
			Int::Isize => "isize",
		}
	}
}

/// Call `f` on `ty` and on every type within it.
pub fn each(ty: &Type, f: &mut dyn FnMut(&Type)) {
	f(ty);
	match ty {
		Type::List(_, inner) | Type::Option(inner) | Type::Box(inner) | Type::Ref(_, inner) | Type::Arc(inner) => {
			each(inner, f)
		}
		Type::Result(ok, err) => {
			each(ok, f);
			each(err, f);
		}
		Type::Closure(closure) => {
			for param in &closure.params {
				each(param, f);
			}
			each(&closure.ok, f);
			if let Some(err) = &closure.err {
				each(err, f);
			}
		}
		Type::Tuple(elements) => {
			for element in elements {
				each(element, f);
			}
		}
		Type::ValueFuture(output) => {
			each(&output.ok, f);
			if let Some(err) = &output.err {
				each(err, f);
			}
		}
		_ => {}
	}
}

impl Type {
	/// Whether it crosses as one C scalar, which no code but the glue's lifts or lowers.
	pub fn scalar(&self) -> bool {
		matches!(
			self,
			Type::Bool | Type::Int(_) | Type::NonZero(_) | Type::F32 | Type::F64 | Type::Char
		)
	}

	/// Whether a parameter of this type is a value C passes in that Rust writes back
	/// through an out pointer: `&mut` of anything but an object, whose handle it borrows,
	/// or a reader, which C implements.
	pub fn written(&self) -> bool {
		matches!(self, Type::Ref(Mutability::Mut, inner) if !matches!(**inner, Type::Object(_) | Type::Reader))
	}

	/// The type behind any reference, `Box`, or `Arc`.
	pub fn base(&self) -> &Type {
		match self {
			Type::Ref(_, inner) | Type::Box(inner) | Type::Arc(inner) => inner.base(),
			ty => ty,
		}
	}

	/// The element of a list that crosses as one block of its C values, which a binding
	/// holds as the language's primitive array: a `Vec`, slice, or boxed slice of a
	/// fixed-width integer or a float. `usize` and `isize` differ in width by target, so no
	/// one array type holds them on every target.
	pub fn block(&self) -> Option<&Type> {
		match self {
			Type::List(
				Collection::Vec
				| Collection::Slice
				| Collection::Box
				| Collection::Array(_)
				| Collection::VecDeque
				| Collection::BinaryHeap
				| Collection::SmallVec(_),
				inner,
			) => match &**inner {
				Type::Int(Int::Usize | Int::Isize) => None,
				Type::Int(_) | Type::F32 | Type::F64 => Some(inner),
				_ => None,
			},
			_ => None,
		}
	}

	/// Whether this type holds a block anywhere but in a record or enum, which compare their own.
	pub fn holds_block(&self) -> bool {
		match self {
			_ if self.block().is_some() => true,
			Type::Option(inner) | Type::Box(inner) | Type::Ref(_, inner) | Type::List(_, inner) => inner.holds_block(),
			Type::Result(ok, err) => ok.holds_block() || err.holds_block(),
			Type::Tuple(elements) => elements.iter().any(Type::holds_block),
			_ => false,
		}
	}

	/// What the buffer C passes for this type holds, in whatever form Rust takes it: a
	/// string, bytes, or a path, or an `Option` of one, which C passes as a null buffer.
	pub fn buffer(&self) -> Option<Type> {
		match self.base() {
			Type::Str | Type::String => Some(Type::String),
			Type::Slice | Type::Vec | Type::Bytes => Some(Type::Bytes),
			Type::Path | Type::PathBuf => Some(Type::PathBuf),
			// An `Option` of an `Option` is a struct of whether it is `Some`, not a buffer.
			Type::Option(inner) if matches!(inner.base(), Type::Option(_)) => None,
			Type::Option(inner) => inner.buffer().map(|buffer| Type::Option(Box::new(buffer))),
			_ => None,
		}
	}
}

/// `true`, the default of a flag a baseline written before it lacks.
fn yes() -> bool {
	true
}

/// Constructors for tests, which the generators' tests share, and for the functions a
/// generator makes of its own, as the glue's slot setters.
impl Function {
	/// A free function `name` of the crate `ns`, taking and returning nothing.
	pub fn bare(name: &str) -> Self {
		Function {
			path: vec!["ns".into(), name.into()],
			shown: vec!["ns".into(), name.into()],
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
			no_foreign_callback: false,
			no_block: false,
			derefs: 0,
			ties: false,
			lenders: Vec::new(),
			loans: Vec::new(),
			strict: false,
			access: Access::Call,
			instance: None,
			home: Home {
				krate: "ns".into(),
				outside: 1,
			},
		}
	}
}

impl Api {
	/// The API of the crate `ns` of `functions` alone, for tests.
	pub fn of(functions: Vec<Function>) -> Self {
		Api {
			records: vec![],
			enums: vec![],
			objects: vec![],
			callbacks: vec![],
			functions,
			constants: vec![],
			crates: vec!["ns".into()],
			targets: vec!["host".into()],
			links: Default::default(),
			reached: Vec::new(),
			profiles: Default::default(),
			system_allocator: false,
		}
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	#[derive(serde::Deserialize)]
	struct Opaque {
		#[serde(deserialize_with = "held")]
		opaque: Option<Held>,
	}

	#[test]
	fn held_reads_an_earlier_baseline() {
		let read = |json: &str| serde_json::from_str::<Opaque>(json).unwrap().opaque;
		assert_eq!(read(r#"{"opaque":true}"#), Some(Held::Arc));
		assert_eq!(read(r#"{"opaque":false}"#), None);
		assert_eq!(read(r#"{"opaque":"Value"}"#), Some(Held::Value));
		assert_eq!(read(r#"{"opaque":null}"#), None);
	}
}
