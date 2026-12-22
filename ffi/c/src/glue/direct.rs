//! The Rust of a binding whose glue is Rust too, calling the API itself rather than the C
//! ABI: what a call checks, moves and borrows, as the C functions do, but of Rust values.
//!
//! Such a binding makes each call in three steps:
//!
//! 1. It parses each argument into the Rust value it is, or where that needs a check or the
//!    API's own code, into its parsed form ([`Direct::parsed`]): a handle for an object's
//!    value, and the items of a map or a set, whose keys hash and compare as the API says.
//! 2. It runs a [`Body`]: every check, then every move, as [`Steps`] orders them, then the call,
//!    and whatever its result borrows made owned. A failed check returns with nothing moved.
//! 3. It turns the result into its language's value, which runs none of the API's code.
//!
//! So a binding whose language has a lock holds it for the first and the last, and may
//! release it for the second alone.

use super::{
	Collection, Function, Gen, Mutability, Receiver, Steps, TaskKind, TwinAt, Type, abi, array, collection, ident,
	pinned, receiver_mutability,
};
use crate::abi::{Abi, Ty};
use crate::ir::{Dyn, Field, FutureOutput, Task, Variant};
use rust2_ir::Package;

/// The code of a call's second step: statements then its value, an expression.
pub struct Body {
	/// Each argument is read from the local `p0`, `p1`, and so on, its receiver from
	/// `this`. `w` names the call to an abort, `finish` ends a future's body, and `View` and
	/// `waker` are the binding's own.
	pub code: String,
	/// Whether it returns a failed check, as an `rt::Status`, with `?`.
	pub fallible: bool,
	/// Whether an object in its value is its new handle already.
	pub handles: bool,
}

/// What a [`Body`] calls.
pub struct Call<'a> {
	pub function: &'a Function,
	/// The type it is a method of.
	pub owner: Option<(&'a Ty, Type)>,
	/// Its `_ref` twin, if the binding calls that.
	pub twin: Option<abi::Twin>,
	/// What holds a borrow the call takes past it, as a check meeting that borrow says.
	pub holder: String,
}

/// Emits the second step's Rust for `abi`'s API, whose crate names the runtime `rt`.
pub struct Direct<'a> {
	g: Gen<'a>,
}

impl<'a> Direct<'a> {
	pub fn new(abi: &'a Abi<'a>, facade: &Package) -> Self {
		let mut g = Gen::new(abi, facade);
		g.direct = true;
		// A twin's rules: a returned borrow of a `Copy` value is its copy, not its clone.
		g.c_only = true;
		Self { g }
	}

	/// The Rust spelling of `ty`, with an object's own type.
	pub fn rust(&self, ty: &Type) -> String {
		self.g.rust(ty)
	}

	/// Whether `ty` is parsed into a form of its own, rather than into its Rust value.
	pub fn deferred(&self, ty: &Type) -> bool {
		self.g.deferred(ty, &mut Vec::new())
	}

	/// The type `ty` is parsed into, owning what it holds.
	pub fn parsed(&self, ty: &Type) -> String {
		self.g.parsed(ty)
	}

	/// The items a deferred record's or enum's parsed form is, for each in the API: its
	/// type `P_<name>`, `reserve_P_<name>`, and `take_P_<name>`.
	pub fn items(&mut self) -> String {
		let api = self.g.abi.api;
		for i in 0..api.records.len() {
			self.g.parsed_item(&Type::Record(i));
		}
		for i in 0..api.enums.len() {
			self.g.parsed_item(&Type::Enum(i));
		}
		std::mem::take(&mut self.g.out)
	}

	/// The value of record `i` whose fields are `values`, or, deferred, its parsed form's.
	pub fn record(&self, i: usize, values: &[String]) -> String {
		let record = &self.g.abi.api.records[i];
		let ty = Type::Record(i);
		match self.deferred(&ty) {
			true => positional(&self.parsed(&ty), values),
			false => fields(
				&self.rust(&ty),
				record.tuple,
				record.fields.iter().map(|f| &f.name),
				values,
			),
		}
	}

	/// The pattern of record `i` that binds its fields to `f0`, `f1`, and so on.
	pub fn record_pattern(&self, i: usize) -> String {
		let record = &self.g.abi.api.records[i];
		let path = self.rust(&Type::Record(i));
		let names = locals(record.fields.len());
		fields(&path, record.tuple, record.fields.iter().map(|f| &f.name), &names)
	}

	/// The value of variant `n` of enum `i` whose fields are `values`, or, deferred, its
	/// parsed form's.
	pub fn variant(&self, i: usize, n: usize, values: &[String]) -> String {
		let ty = Type::Enum(i);
		match self.deferred(&ty) {
			true => positional(&format!("{}::V{n}", self.parsed(&ty)), values),
			false => self.g.variant_of(i, n, values),
		}
	}

	/// The match arms of enum `i`, each variant's by `arm`, which reads its fields from `f0`,
	/// `f1`, and so on, with one for a variant the export does not know.
	pub fn arms(&self, i: usize, mut arm: impl FnMut(usize) -> String) -> String {
		let e = &self.g.abi.api.enums[i];
		let arms: String = (e.variants.iter().enumerate())
			.map(|(n, v)| {
				let pattern = self.g.variant_of(i, n, &locals(v.fields.len()));
				format!("{}\n\t\t{pattern} => {},", self.g.arm(v.on), arm(n))
			})
			.collect();
		match e.exhaustive {
			true => arms,
			false => format!("{arms}\n\t\t_ => unreachable!(\"a variant this export does not know\"),"),
		}
	}

	/// The expression making a handle of `e`, a value of object `i`.
	pub fn handle(&self, i: usize, e: &str) -> String {
		self.g.lower(&Type::Object(i), e)
	}

	/// The expression making a handle of `e`, an `Arc` of object `i`.
	pub fn handle_arc(&self, i: usize, e: &str) -> String {
		self.g.lower(&Type::Arc(Box::new(Type::Object(i))), e)
	}

	/// The function that frees a handle of object `i`.
	pub fn free(&self, i: usize) -> String {
		format!("{}::free", self.g.handle(i))
	}

	/// The expression that lends `e`, a borrow of object `i` that a callback takes as `m`
	/// says, to `f`, which reads it as a handle from `h`.
	pub fn lend(&self, i: usize, m: Mutability, e: &str, h: &str, f: &str) -> String {
		let object = &self.g.abi.api.objects[i];
		let lend = match (m, object.send) {
			(Mutability::Mut, false) => "lend_mut_unsent",
			(Mutability::Mut, true) => "lend_mut",
			(Mutability::Not, false) => "lend_unsent",
			(Mutability::Not, true) if object.sync => "lend",
			(Mutability::Not, true) => "lend_local",
		};
		format!("rt::Object::<{}>::{lend}({e}, w, |{h}| {f})", self.g.object_path(i))
	}

	/// The expression of the value of `ty` that `e`, a local of its parsed form, is, taking what
	/// it moves from its handles: for what the language hands back to Rust, whose failed check
	/// has no caller to return to, so aborts.
	pub fn taken(&self, ty: &Type, e: &str) -> String {
		if !self.g.reserves(ty) {
			return self.g.lift(ty, e, "true");
		}
		let reserve = self.g.reserve(ty, e);
		self.g.reserved.set(true);
		let lifted = self.g.lift(ty, e, "true");
		self.g.reserved.set(false);
		format!(
			"{{ let mut reserved = rt::Takes::default(); let takes = &mut reserved; {reserve} takes.commit(); let v = {lifted}; drop(reserved); v }}"
		)
	}

	/// The expression making `Some` or `None` of `ty` of an option `e` that may be the filter
	/// of a foreign enum, as `tracing::LevelFilter` is of `tracing::Level`.
	pub fn option(&self, ty: &Type, e: &str) -> String {
		match self.g.filtered(ty) {
			true => format!("::std::option::Option::<{}>::from({e})", self.rust(ty)),
			false => e.to_string(),
		}
	}

	/// The expression, of a list's parsed form, of what `e`, a `Vec` of its parsed items, makes: a
	/// block is the collection it is, as making one runs no key's own code.
	pub fn collected(&self, ty: &Type, e: &str) -> String {
		match ty {
			Type::List(
				Collection::Box | Collection::VecDeque | Collection::BinaryHeap | Collection::SmallVec(_),
				_,
			) if !self.deferred(ty) => format!("<{}>::from({e})", self.rust(ty)),
			_ => e.to_string(),
		}
	}

	/// The Rust type of what an awaitable of `output` yields.
	pub fn output(&self, output: &FutureOutput) -> String {
		self.g.output_rust(output)
	}

	/// What a parameter of a callback of `form` takes, of `e`, the implementation.
	pub fn callback(&self, form: Dyn, e: &str) -> String {
		abi::dyn_wrap(form, e)
	}

	/// The `impl` of callback `i`'s trait for `name`, each method's body by `body`, which reads
	/// its parameters from `c0`, `c1`, and so on.
	pub fn implement(&self, i: usize, name: &str, mut body: impl FnMut(usize) -> String) -> String {
		let callback = &self.g.abi.api.callbacks[i];
		let methods: String = (callback.methods.iter().enumerate())
			.map(|(n, method)| {
				let receiver = match method.receiver {
					Some(Receiver::Mut) => "&mut self",
					_ => "&self",
				};
				let params: String = (method.params.iter().enumerate())
					.map(|(n, p)| format!(", c{n}: {}", self.rust(&p.ty)))
					.collect();
				format!(
					"\tfn {}({receiver}{params}) -> {} {{\n\t\t{}\n\t}}\n",
					ident(method.name()),
					self.rust(&method.ok),
					body(n)
				)
			})
			.collect();
		format!("impl {} for {name} {{\n{methods}}}\n", self.g.path(&callback.path))
	}

	/// The body that calls what `call` names.
	pub fn call(&self, call: Call<'_>) -> Body {
		self.g.call_body(call)
	}

	/// The body reading `operands`, each a value of `ty` in a local of its name, or with `twin`
	/// a `std_ref` of one, and evaluating `f` of the borrows of them.
	pub fn reading(&self, ty: &Type, twin: bool, operands: &[&str], f: impl FnOnce(&[String]) -> String) -> Body {
		self.body(|g| {
			let mut steps = Steps::default();
			let mut args = Vec::new();
			for p in operands {
				let local = format!("a_{p}");
				let made = match (ty, twin) {
					(Type::Object(i), true) => g.held(*i, Mutability::Not, p, &local, false),
					(ty, true) => g.held_value(ty, Mutability::Not, p, &local, false),
					(ty, false) => g.arg(&Type::Ref(Mutability::Not, Box::new(ty.clone())), p, &local, false),
				};
				steps.sort(true, &made);
				args.push(match ty {
					// What its handle holds, through its `rt::Unsent` if it is not `Send`.
					Type::Object(i) if g.abi.api.objects[*i].send => format!("&*{local}"),
					Type::Object(_) => format!("&**{local}"),
					_ => made.2,
				});
			}
			let stmts = steps.finish(true).join("\n\t");
			format!("{stmts}\n\t{}", f(&args))
		})
	}

	/// The body cloning `this`, a handle of object `i` or with `twin` a `std_ref` of one, into a
	/// new handle.
	pub fn clone(&self, i: usize, twin: bool) -> Body {
		let ty = Type::Object(i);
		let path = self.rust(&ty);
		let object = &self.g.abi.api.objects[i];
		let held = self.g.abi.held[i];
		let mut body = self.reading(&ty, twin, &["this"], |args| {
			let clone = format!("<{path} as ::std::clone::Clone>::clone({})", args[0]);
			// A clone of a value holding an exclusive lend shares it, as Rust's clones of a
			// borrowing value share their borrow.
			match (held, object.send) {
				(true, true) => format!("rt::Object::holding({clone}, a_this.loan())"),
				(true, false) => format!("rt::Object::holding_unsent({clone}, a_this.loan())"),
				// Another reference to an opaque value, which only its handle holds.
				(false, _) if object.opaque.is_some() => self.g.new_object(i, &clone),
				(false, _) => clone,
			}
		});
		body.handles = held || object.opaque.is_some();
		body
	}

	/// The body moving the value `p0` of `ty` into a node of its own that a borrow of it names,
	/// `&mut` where `exclusive`: its `rt::Ref`. It copies a `Copy` handle the value holds rather
	/// than moving it unless `moves`.
	pub fn convert(&mut self, ty: &Type, exclusive: bool, moves: bool) -> Body {
		self.g.move_copies = match moves {
			true => "true",
			false => "false",
		};
		let kind = match exclusive {
			true => "rt::OWNED_MUT",
			false => "0",
		};
		let storage = self.storage(ty);
		let body = self.body(|g| {
			let mut steps = Steps::default();
			let made = g.arg(ty, "p0", "a0", false);
			steps.sort(true, &made);
			let stmts = steps.finish(true).join("\n\t");
			format!(
				"{stmts}\n\tlet ptr = rt::Object::<{storage}>::new({});\n\trt::Ref {{ ptr, epoch_and_kind: {kind}, ..rt::Ref::none() }}",
				made.2
			)
		});
		self.g.move_copies = "false";
		body
	}

	/// The function that frees the node [`Self::convert`] made of a value of `ty`.
	pub fn free_converted(&self, ty: &Type) -> String {
		format!("rt::Object::<{}>::free", self.storage(ty))
	}

	fn storage(&self, ty: &Type) -> String {
		match ty {
			Type::List(Collection::Slice, item) => self.rust(&Type::List(Collection::Vec, item.clone())),
			_ => self.rust(ty),
		}
	}

	/// The match arms telling which variant the object `i`, an enum, holds, by its index plus
	/// one, or `0` for one the export knows no name of, as its own crate may add.
	pub fn variants(&self, i: usize) -> String {
		let object = &self.g.abi.api.objects[i];
		let path = self.rust(&Type::Object(i));
		let arms: String = (object.variants.iter().enumerate())
			.map(|(n, v)| {
				format!(
					"{}\n\t\t{path}::{} {{ .. }} => {}u64,",
					self.g.arm(v.on),
					ident(&v.name),
					n + 1
				)
			})
			.collect();
		format!("{arms}\n\t\t#[allow(unreachable_patterns, reason = \"an exhaustive enum's wildcard\")]\n\t\t_ => 0,")
	}

	fn body(&self, code: impl FnOnce(&Gen<'a>) -> String) -> Body {
		self.g.checking.set(true);
		self.g.fallible.set(false);
		let code = code(&self.g);
		self.g.checking.set(false);
		Body {
			code,
			fallible: self.g.fallible.get(),
			handles: false,
		}
	}
}

/// A record, or a variant of an enum, as its parsed form holds it.
struct Case<'a> {
	fields: &'a [Field],
	/// Its path in the parsed form.
	name: String,
	/// The `#[cfg]` of its match arm.
	arm: String,
}

/// The names `f0`, `f1`, and so on, of `n` locals.
fn locals(n: usize) -> Vec<String> {
	(0..n).map(|n| format!("f{n}")).collect()
}

/// The value or pattern of `path` whose fields `names`, in order, are `values`.
fn fields<'n>(path: &str, tuple: bool, names: impl Iterator<Item = &'n String>, values: &[String]) -> String {
	match tuple {
		true => format!("{path}({})", values.join(", ")),
		false => {
			let fields: Vec<String> = (names.zip(values))
				.map(|(f, v)| match ident(f) {
					f if f == *v => f,
					f => format!("{f}: {v}"),
				})
				.collect();
			format!("{path} {{ {} }}", fields.join(", "))
		}
	}
}

/// The value or pattern of a parsed form's `path`, whose fields are `values`.
fn positional(path: &str, values: &[String]) -> String {
	match values.is_empty() {
		true => path.to_string(),
		false => format!("{path}({})", values.join(", ")),
	}
}

/// Whether building a collection `c` of `inner` runs its items' own `Hash` or `Ord`.
fn keyed(c: Collection) -> bool {
	matches!(
		c,
		Collection::BTreeMap
			| Collection::BTreeSet
			| Collection::HashMap
			| Collection::HashSet
			| Collection::JsonMap
			| Collection::BinaryHeap
	)
}

impl Gen<'_> {
	fn deferred(&self, ty: &Type, seen: &mut Vec<Type>) -> bool {
		let api = self.abi.api;
		match ty {
			Type::Object(_)
			| Type::Arc(_)
			| Type::Callback(..)
			| Type::Future
			| Type::PayloadFuture(_)
			| Type::ValueFuture(_)
			| Type::Reader
			| Type::List(Collection::Iter | Collection::IterRef, _) => true,
			Type::List(c, _) if keyed(*c) && ty.block().is_none() => true,
			Type::Option(inner) if self.filtered(inner) => true,
			Type::Option(inner) | Type::Box(inner) | Type::Ref(_, inner) | Type::List(_, inner) => {
				self.deferred(inner, seen)
			}
			Type::Result(ok, err) => self.deferred(ok, seen) || self.deferred(err, seen),
			Type::Tuple(elements) => elements.iter().any(|ty| self.deferred(ty, seen)),
			Type::Record(i) if !seen.contains(ty) => {
				seen.push(ty.clone());
				api.records[*i].fields.iter().any(|f| self.deferred(&f.ty, seen))
			}
			Type::Enum(i) if !seen.contains(ty) => {
				seen.push(ty.clone());
				(api.enums[*i].variants.iter().flat_map(|v| &v.fields)).any(|f| self.deferred(&f.ty, seen))
			}
			_ => false,
		}
	}

	fn parsed(&self, ty: &Type) -> String {
		match ty {
			Type::Ref(_, inner) => match &**inner {
				Type::Str => "::std::string::String".to_string(),
				Type::Slice => "::std::vec::Vec<u8>".to_string(),
				Type::Path => "::std::path::PathBuf".to_string(),
				Type::List(Collection::Slice, item) => self.parsed(&Type::List(Collection::Vec, item.clone())),
				inner => self.parsed(inner),
			},
			ty if !self.deferred(ty, &mut Vec::new()) => self.rust(ty),
			Type::Object(_) | Type::Arc(_) => "*const ::std::ffi::c_void".to_string(),
			Type::Option(inner) if matches!(inner.base(), Type::Object(_)) => "*const ::std::ffi::c_void".to_string(),
			Type::Option(inner) => format!("Option<{}>", self.parsed(inner)),
			Type::Box(inner) => self.parsed(inner),
			Type::List(_, inner) => format!("::std::vec::Vec<{}>", self.parsed(inner)),
			Type::Result(ok, err) => super::result_type(self.parsed(ok), self.parsed(err)),
			Type::Tuple(elements) => {
				let elements: String = elements.iter().map(|ty| self.parsed(ty) + ", ").collect();
				format!("({elements})")
			}
			Type::Record(i) => format!("P_{}", self.abi.record(*i)),
			Type::Enum(i) => format!("P_{}", self.abi.enumeration(*i)),
			other => unreachable!("{other:?} is no part of a value"),
		}
	}

	/// The value or pattern of variant `n` of enum `i`, its fields `values`.
	fn variant_of(&self, i: usize, n: usize, values: &[String]) -> String {
		let e = &self.abi.api.enums[i];
		let v: &Variant = &e.variants[n];
		let path = self.rust(&Type::Enum(i));
		match (e.foreign, v.fields.is_empty()) {
			// A foreign enum's variants are its type's constants.
			(true, _) => format!("{path}::{}", abi::snake(&v.name).to_uppercase()),
			// Named with its braces, which a unit, tuple, or struct one takes alike, as a tuple
			// one whose fields a `cfg` leaves out needs.
			(false, true) => format!("{path}::{} {{}}", ident(&v.name)),
			(false, false) => fields(
				&format!("{path}::{}", ident(&v.name)),
				v.tuple,
				v.fields.iter().map(|f| &f.name),
				values,
			),
		}
	}

	/// [`Direct::items`] of the record or enum `ty`, if deferred.
	fn parsed_item(&mut self, ty: &Type) {
		if !self.deferred(ty, &mut Vec::new()) {
			return;
		}
		let api = self.abi.api;
		let name = self.parsed(ty);
		let path = self.rust(ty);
		let cases: Vec<Case<'_>> = match ty {
			Type::Record(i) => {
				let record = &api.records[*i];
				self.on = record.on;
				vec![Case {
					fields: &record.fields,
					name: name.clone(),
					arm: String::new(),
				}]
			}
			Type::Enum(i) => {
				let e = &api.enums[*i];
				self.on = e.on;
				(e.variants.iter().enumerate())
					.map(|(n, v)| Case {
						fields: &v.fields,
						name: format!("{name}::V{n}"),
						arm: self.arm(v.on),
					})
					.collect()
			}
			other => unreachable!("{other:?} has no parsed form of its own"),
		};
		// The Rust value of case `n` whose fields are `values`.
		let of = |g: &Self, n: usize, values: &[String]| match ty {
			Type::Record(i) => {
				let record = &api.records[*i];
				fields(&path, record.tuple, record.fields.iter().map(|f| &f.name), values)
			}
			Type::Enum(i) => g.variant_of(*i, n, values),
			other => unreachable!("{other:?} has no parsed form of its own"),
		};
		let types = |fields: &[Field]| -> String {
			let types: Vec<String> = fields.iter().map(|f| self.parsed(&f.ty)).collect();
			match types.is_empty() {
				true => String::new(),
				false => format!("({})", types.join(", ")),
			}
		};
		let item = match ty {
			Type::Record(_) => format!("pub struct {name}{};\n", types(cases[0].fields)),
			_ => {
				let variants: String = (cases.iter().enumerate())
					.map(|(n, case)| format!("{}\n\tV{n}{},", case.arm, types(case.fields)))
					.collect();
				format!("pub enum {name} {{{variants}\n}}\n")
			}
		};
		self.move_copies = "MOVE";
		self.checking.set(true);
		let reserves: String = (cases.iter())
			.map(|case| {
				let reserves: Vec<String> = (case.fields.iter().enumerate())
					.filter(|(_, f)| self.reserves(&f.ty))
					.map(|(n, f)| self.reserve(&f.ty, &format!("(*f{n})")))
					.collect();
				format!(
					"{}\n\t\t{} => {{ {} }}",
					case.arm,
					positional(&case.name, &locals(case.fields.len())),
					reserves.join(" ")
				)
			})
			.collect();
		self.checking.set(false);
		self.reserved.set(true);
		let takes: String = (cases.iter().enumerate())
			.map(|(n, case)| {
				let lifted: Vec<String> = (case.fields.iter().enumerate())
					.map(|(n, f)| self.lift(&f.ty, &format!("f{n}"), "true"))
					.collect();
				format!(
					"{}\n\t\t{} => {},",
					case.arm,
					positional(&case.name, &locals(case.fields.len())),
					of(self, n, &lifted)
				)
			})
			.collect();
		self.reserved.set(false);
		self.move_copies = "false";
		let reserves_any = self.reserves(ty);
		self.item(item);
		if reserves_any {
			self.item(format!(
				"fn reserve_{name}<const MOVE: bool>(v: &{name}, takes: &mut rt::Takes<'_>, w: &str) -> ::std::result::Result<(), rt::Status> {{\n\tlet _ = (&takes, w);\n\tmatch v {{{reserves}\n\t}}\n\tOk(())\n}}\n"
			));
		}
		self.item(format!(
			"fn take_{name}<const MOVE: bool>(v: {name}, w: &str) -> {path} {{\n\tlet _ = w;\n\tmatch v {{{takes}\n\t}}\n}}\n"
		));
	}

	/// [`Gen::reserve`] of a parsed value `e`, a place, unless its handle is reserved alike.
	pub(super) fn reserve_parsed(&self, ty: &Type, e: &str) -> Option<String> {
		let move_copies = self.move_copies;
		Some(match ty {
			Type::Object(_) | Type::Arc(_) | Type::Box(_) | Type::Ref(..) => return None,
			Type::Option(inner) if matches!(inner.base(), Type::Object(_)) => return None,
			_ if !self.reserves(ty) => String::new(),
			Type::Option(inner) => format!("if let Some(v) = &{e} {{ {} }}", self.reserve(inner, "(*v)")),
			Type::Record(_) | Type::Enum(_) => {
				self.checked(&format!("reserve_{}::<{move_copies}>(&{e}, takes, w)", self.parsed(ty))) + ";"
			}
			Type::Result(ok, err) => format!(
				"match &{e} {{ Ok(v) => {{ {} }} Err(v) => {{ {} }} }}",
				self.reserve(ok, "(*v)"),
				self.reserve(err, "(*v)")
			),
			Type::List(_, inner) => format!("for v in &{e} {{ {} }}", self.reserve(inner, "(*v)")),
			Type::Tuple(elements) => (elements.iter().enumerate())
				.map(|(n, ty)| self.reserve(ty, &format!("{e}.{n}")))
				.collect::<Vec<_>>()
				.join(" "),
			_ => String::new(),
		})
	}

	/// [`Gen::lift`] of a parsed value `e`, which it takes, unless its handle is lifted alike.
	pub(super) fn lift_parsed(&self, ty: &Type, e: &str) -> Option<String> {
		if !self.deferred(ty, &mut Vec::new()) {
			return Some(e.to_string());
		}
		Some(match ty {
			Type::Object(_) | Type::Arc(_) => return None,
			Type::Option(inner) if matches!(inner.base(), Type::Object(_)) => return None,
			Type::List(Collection::Iter, inner) => format!(
				"::std::iter::IntoIterator::into_iter({})",
				self.lift(&Type::List(Collection::Vec, inner.clone()), e, "true")
			),
			Type::List(c, inner) => {
				let lifted = self.lift(inner, "v", "true");
				let items = format!("::std::iter::IntoIterator::into_iter({e})");
				let items = match lifted == "v" {
					true => items,
					false => format!("{items}.map(|v| {lifted})"),
				};
				let collected = match c {
					Collection::BTreeMap | Collection::HashMap | Collection::JsonMap => {
						format!("{}<_, _>", collection(*c))
					}
					Collection::Box => format!("{}<[_]>", collection(*c)),
					Collection::SmallVec(n) => format!("{}<[_; {n}]>", collection(*c)),
					Collection::Vec | Collection::Slice | Collection::Array(_) => {
						format!("{}<_>", collection(Collection::Vec))
					}
					_ => format!("{}<_>", collection(*c)),
				};
				let made = format!("{items}.collect::<{collected}>()");
				match c {
					Collection::Array(n) => array(*n, &made),
					_ => made,
				}
			}
			Type::Option(inner) => {
				let option = format!(
					"match {e} {{ Some(v) => Some({}), None => None }}",
					self.lift(inner, "v", "true")
				);
				match self.filtered(inner) {
					true => format!("::std::convert::From::from({option})"),
					false => option,
				}
			}
			Type::Box(inner) => format!("::std::boxed::Box::new({})", self.lift(inner, e, "true")),
			Type::Ref(_, inner) => self.lift(inner, e, "true"),
			Type::Result(ok, err) => format!(
				"match {e} {{ Ok(v) => Ok({}), Err(v) => Err({}) }}",
				self.lift(ok, "v", "true"),
				self.lift(err, "v", "true")
			),
			Type::Tuple(elements) => {
				let names: String = (0..elements.len()).map(|n| format!("t{n}, ")).collect();
				let lifted: String = (elements.iter().enumerate())
					.map(|(n, ty)| self.lift(ty, &format!("t{n}"), "true") + ", ")
					.collect();
				format!("{{ let ({names}) = {e}; ({lifted}) }}")
			}
			Type::Record(_) | Type::Enum(_) => {
				format!("take_{}::<{}>({e}, w)", self.parsed(ty), self.move_copies)
			}
			// What the language implements, which its glue makes Rust's own.
			Type::Callback(..) | Type::Future | Type::PayloadFuture(_) | Type::ValueFuture(_) | Type::Reader => {
				format!("{e}.lift(w)")
			}
			other => unreachable!("{other:?} is parsed into its own value"),
		})
	}

	/// [`Gen::arg_of`] of a parsed value `c`, for what is lent as it was parsed.
	pub(super) fn arg_parsed(&self, ty: &Type, c: &str, local: &str, future: bool) -> Option<(String, String)> {
		let lent = |inner: &Type| match inner {
			Type::Str => true,
			Type::Slice | Type::Path => true,
			Type::List(Collection::Slice, _) => inner.block().is_some(),
			_ => false,
		};
		Some(match ty {
			Type::Ref(Mutability::Not, inner) if !future && lent(inner) => (
				String::new(),
				match **inner {
					Type::Str => c.to_string(),
					_ => format!("&*{c}"),
				},
			),
			Type::Ref(Mutability::Mut, inner) if !future && ty.written() => (
				format!("let mut {local} = {};", self.lift(inner, c, "true")),
				format!("&mut {local}"),
			),
			Type::Option(some)
				if let Type::Ref(Mutability::Not, inner) = &**some
					&& !future
					&& lent(inner) =>
			{
				(
					String::new(),
					match **inner {
						Type::Str => c.to_string(),
						_ => format!("{c}.as_deref()"),
					},
				)
			}
			Type::List(Collection::IterRef, _) => (
				format!("let {local} = {c}.iter().map(|v| &v[..]).collect::<::std::vec::Vec<_>>();"),
				format!("::std::iter::IntoIterator::into_iter({local})"),
			),
			_ => return None,
		})
	}

	/// The body [`Direct::call`] makes.
	fn call_body(&self, call: Call<'_>) -> Body {
		let Call {
			function,
			owner,
			twin,
			holder,
		} = call;
		*self.holder.borrow_mut() = Some(holder);
		self.checking.set(true);
		self.fallible.set(false);
		let twin = twin.map(|twin| {
			let at = TwinAt {
				receiver: twin.receiver,
				params: twin.params,
				returns: twin.returns,
			};
			(twin.export, at)
		});
		let (views, twin) = match twin {
			Some((export, at)) => (export.call.params, Some(at)),
			None => (Vec::new(), None),
		};
		// Whether it returns the handle of a borrow, as no `std_ref` makes it.
		let lends = function.lends && twin.is_none();
		let borrowed_self = twin.as_ref().and_then(|t| t.receiver.as_ref());
		let borrowed = |n: usize| twin.as_ref().and_then(|t| t.params[n].as_ref());
		let future = function.future && (!function.eager || function.holds);
		let mut steps = Steps::default();
		let mut args = Vec::new();
		let receiver = owner.as_ref().zip(function.receiver);
		let mut written = Vec::new();
		if let Some(((_, ty), receiver)) = &receiver {
			match ty {
				Type::Object(i) => args.push(self.object_receiver(
					function,
					*i,
					*receiver,
					borrowed_self.is_some(),
					"this",
					future,
					&mut steps,
				)),
				value => {
					let m = receiver_mutability(*receiver);
					let made = match (borrowed_self, receiver) {
						(Some(_), _) => self.held_value(value, m, "this", "a_self", function.future),
						(None, Receiver::Owned) => self.arg(value, "this", "a_self", future),
						(None, _) => self.arg(&Type::Ref(m, Box::new(value.clone())), "this", "a_self", future),
					};
					steps.sort(borrowed_self.is_some() || self.checks(value), &made);
					args.push(made.2);
					if function.holds && *receiver != Receiver::Owned {
						steps.held.push("a_self".to_string());
					}
					if borrowed_self.is_none() && *receiver == Receiver::Mut {
						written.push("a_self".to_string());
					}
				}
			}
		}
		let omitted = |at: &usize| {
			function.units.contains(at)
				|| (function.future && function.task.as_ref().is_some_and(|task| task.at == *at))
		};
		let mut places = (0..).filter(|at| !omitted(at));
		for (n, param) in function.params.iter().enumerate() {
			let place = places.next().expect("a place for each parameter");
			let made = match &function.task {
				// A context made of the language's waker, lent for the call.
				Some(Task {
					at,
					kind: TaskKind::Context(m),
				}) if *at == place && !function.future => {
					let (binding, pass) = match m {
						Mutability::Mut => ("let mut", format!("&mut a{n}")),
						Mutability::Not => ("let", format!("&a{n}")),
					};
					(
						String::new(),
						format!("{binding} a{n} = ::std::task::Context::from_waker(&p{n});"),
						pass,
					)
				}
				_ if param.interned => {
					let intern = match param.ty.base() {
						Type::Slice => "intern_bytes",
						_ => "intern",
					};
					(
						String::new(),
						format!("let a{n} = rt::{intern}(&p{n});"),
						format!("a{n}"),
					)
				}
				// A future made of a `Poll` owns the future it takes, and lends it pinned to each
				// poll.
				Some(_) if function.future && param.ty == Type::Future => (
					String::new(),
					format!("let mut a{n} = p{n}.lift(w);"),
					format!("::std::pin::Pin::new(&mut a{n})"),
				),
				_ => {
					let name = abi::escape(&param.name);
					let view = (views.iter()).any(|(at, ty)| *at == name && matches!(ty, Ty::View(_)));
					match (&param.ty, borrowed(n)) {
						(Type::Ref(_, inner), Some(_)) if view => self.viewed(inner, n),
						_ => self.param(function, n, borrowed(n), false, &format!("p{n}"), future, &mut steps),
					}
				}
			};
			if borrowed(n).is_none() && param.ty.written() {
				written.push(format!("a{n}"));
			}
			if !made.0.is_empty() || !made.1.is_empty() {
				steps.sort(borrowed(n).is_some() || self.checks(&param.ty), &made);
			}
			args.push(made.2);
		}
		let (held, ended) = (std::mem::take(&mut steps.held), std::mem::take(&mut steps.ended));
		// Taken only once every check passed: a refused call drops what it parsed, such as a future
		// or a closure, as never given to Rust. A C caller has given it already.
		steps.moves.splice(0..0, std::mem::take(&mut steps.stmts));
		let mut stmts = steps.finish(true);
		pinned(&held, &mut stmts, &mut args);
		let body: String = stmts.iter().map(|stmt| format!("{stmt}\n\t")).collect();
		let call = self.invoke(function, owner.as_ref().map(|(_, ty)| ty), args);
		let code = match function.future {
			true => {
				let (now, later) = self.awaited(function, call, &held);
				// Owned before the future ends, as what it returns may borrow what it holds.
				let output = self.owned(function, &later);
				format!(
					"{body}{now}\n\trt::Future::{}(async move {{ {output} }}, finish)",
					self.spawns(function)
				)
			}
			false => {
				let ended: String = ended.iter().map(|end| format!("\n\t{end}")).collect();
				let call = Self::collected(function, call);
				let lender = match lends {
					true => self.lender(owner.as_ref().map(|(_, ty)| ty)) + "\n\t",
					false => String::new(),
				};
				self.lends.set(lends);
				self.holding.set(function.lends_mut);
				let result = match twin.as_ref().filter(|t| t.returns.iter().any(Option::is_some)) {
					Some(twin) => self.lent_result(function, twin),
					None => self.owned(function, "result"),
				};
				self.lends.set(false);
				self.holding.set(false);
				let result = match written.is_empty() {
					true => result,
					// Read once the result borrows nothing of it.
					false => format!("let result = {result};\n\t(result, {},)", written.join(", ")),
				};
				format!("{body}{lender}let result = {call};{ended}\n\t{result}")
			}
		};
		self.checking.set(false);
		*self.holder.borrow_mut() = None;
		Body {
			code,
			fallible: self.fallible.get(),
			handles: function.lends_mut || lends,
		}
	}

	/// [`Gen::call_view`] of the parsed parameter `n`, a `View` of a value or of a loan of one.
	fn viewed(&self, ty: &Type, n: usize) -> (String, String, String) {
		let guard = self.value_guard(ty, Mutability::Not, "at", false);
		let value = match ty {
			Type::Str => "value".to_string(),
			Type::Slice | Type::List(Collection::Slice, _) => "&value[..]".to_string(),
			_ => "&value".to_string(),
		};
		let value_of = self.lift(ty, "v", "true");
		let rust = self.rust(ty);
		let stmt = format!(
			"let (value, loan);\n\tlet a{n}: &{rust} = match p{n} {{\n\t\tView::Value(v) => {{ value = {value_of}; {value} }}\n\t\tView::Loan(at) => {{ loan = {guard}; &*loan }}\n\t}};"
		);
		(String::new(), stmt, format!("a{n}"))
	}

	/// What `function` returned, in `result`, an expression evaluated once, with each borrow in it
	/// owned, and each object of an exclusive lend its handle.
	fn owned(&self, function: &Function, result: &str) -> String {
		let ok = self.own(&function.ok, "v");
		// What an exclusive lend fails with holds no borrow.
		let (lends, holding) = (self.lends.replace(false), self.holding.replace(false));
		let err = function.err.as_ref().map(|err| match err {
			// Its message, as it may stand for another crate's, which may borrow. A synchronous
			// call's is one already.
			Type::String if function.future => Some("::std::string::ToString::to_string(&e)".to_string()),
			Type::String => None,
			err => self.own(err, "e"),
		});
		self.lends.set(lends);
		self.holding.set(holding);
		match (ok, err) {
			(None, None | Some(None)) => result.to_string(),
			(Some(ok), None) => format!("{{ let v = {result}; {ok} }}"),
			(ok, Some(err)) => format!(
				"match {result} {{ Ok(v) => Ok({}), Err(e) => Err({}) }}",
				ok.unwrap_or_else(|| "v".to_string()),
				err.unwrap_or_else(|| "e".to_string())
			),
		}
	}

	/// The value of `ty` in `v` that borrows nothing, if it may: each reference's copy, each
	/// `Cow` what it owns, and a lend's object the handle holding it.
	fn own(&self, ty: &Type, v: &str) -> Option<String> {
		match ty {
			Type::Ref(_, inner) => Some(match &**inner {
				inner if self.abi.api.auto_copy(inner) => format!("*{v}"),
				Type::Object(_) if self.lends.get() => self.lower(ty, v),
				// The handle of a clone, or a copy that may borrow yet, as a slice of `&str` does.
				inner => {
					let copy = format!("::std::borrow::ToOwned::to_owned({v})");
					match self.own(inner, "v") {
						Some(own) => format!("{{ let v = {copy}; {own} }}"),
						None => copy,
					}
				}
			}),
			Type::Box(inner) => {
				(self.own(inner, "v")).map(|own| format!("{{ let v = *{v}; ::std::boxed::Box::new({own}) }}"))
			}
			Type::Object(_) if self.holding.get() => Some(self.lower(ty, v)),
			// It, or a context of it.
			Type::Waker => Some(format!("waker({v})")),
			// A `Cow`'s, or an owned one already.
			Type::String => Some(format!("::std::string::String::from({v})")),
			Type::Vec => Some(format!("::std::vec::Vec::<u8>::from({v})")),
			Type::List(Collection::Vec, item) if ty.block().is_some() => {
				Some(format!("::std::vec::Vec::<{}>::from({v})", self.rust(item)))
			}
			Type::Option(inner) if self.filtered(inner) => {
				Some(format!("::std::option::Option::<{}>::from({v})", self.rust(inner)))
			}
			Type::Option(inner) => (self.own(inner, "v")).map(|own| format!("{v}.map(|v| {own})")),
			Type::List(_, inner) => (self.own(inner, "v")).map(|own| {
				format!("::std::iter::IntoIterator::into_iter({v}).map(|v| {own}).collect::<::std::vec::Vec<_>>()")
			}),
			Type::Result(ok, err) => {
				let (ok, err) = (self.own(ok, "v"), self.own(err, "v"));
				if ok.is_none() && err.is_none() {
					return None;
				}
				let side = |own: Option<String>| own.unwrap_or_else(|| "v".to_string());
				Some(format!(
					"match {v} {{ Ok(v) => Ok({}), Err(v) => Err({}) }}",
					side(ok),
					side(err)
				))
			}
			Type::Tuple(elements) => {
				let names: Vec<String> = (0..elements.len()).map(|n| format!("t{n}")).collect();
				let owned: Vec<Option<String>> = (elements.iter().zip(&names)).map(|(ty, t)| self.own(ty, t)).collect();
				if owned.iter().all(Option::is_none) {
					return None;
				}
				let owned: String = (owned.into_iter().zip(&names))
					.map(|(own, t)| own.unwrap_or_else(|| t.clone()) + ", ")
					.collect();
				Some(format!("{{ let ({},) = {v}; ({owned}) }}", names.join(", ")))
			}
			_ => None,
		}
	}

	/// What `function` returned, in `result`, with each borrow `twin` returns its `rt::Ref`, all
	/// read before any lender lends, as [`Gen::finish_lent`] orders them.
	fn lent_result(&self, function: &Function, twin: &TwinAt) -> String {
		let tuple = matches!(function.ok, Type::Tuple(_));
		let (mut reads, mut values) = (String::new(), Vec::new());
		let mut error = "e".to_string();
		for (n, ((ty, lenders, _), back)) in function.slots().zip(&twin.returns).enumerate() {
			let err = function.err.is_some() && n + 1 == twin.returns.len();
			let v = match (err, tuple) {
				(true, _) => "e".to_string(),
				(false, true) => format!("v.{n}"),
				(false, false) => "v".to_string(),
			};
			let (read, made) = match back {
				Some(back) => {
					let (read, _, made) = self.lent(function, twin, back, lenders);
					(
						format!("let slot{n} = {{ let v = {v}; {read} }}; "),
						format!("{{ let slot = slot{n}; {made} }}"),
					)
				}
				None if err && *ty == Type::String => (String::new(), v),
				None => {
					let own = self.own(ty, "v").unwrap_or_else(|| "v".to_string());
					(format!("let slot{n} = {{ let v = {v}; {own} }}; "), format!("slot{n}"))
				}
			};
			match err {
				true => error = format!("{{ {read}{made} }}"),
				false => {
					reads.push_str(&read);
					values.push(made);
				}
			}
		}
		let value = match tuple {
			true => format!("({},)", values.join(", ")),
			false => values.concat(),
		};
		match function.err {
			None => format!("{{ let v = result; {reads}{value} }}"),
			Some(_) => format!("match result {{ Ok(v) => {{ {reads}Ok({value}) }} Err(e) => Err({error}) }}"),
		}
	}
}
