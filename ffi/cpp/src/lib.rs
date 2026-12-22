//! The C++ header: header-only classes over the C header's declarations, from C++23, with
//! exceptions and RTTI on or off.
//!
//! The C prefix names the namespace. Functions use their Rust paths without a defining
//! crate added for C linkage. Methods use their local names. A keyword, or a member
//! named as its class, a field, or a trait's member, takes a trailing `_`, a name C++
//! reserves drops its `__`s (`__all__` is `all_`), and one an escape makes another's takes
//! `2` (`delete` beside `delete_` is `delete_2`), since `__` is reserved; so does a parameter
//! named as a member or as anything in the namespace, which it would hide. An object is a class owning
//! its handle through a `std::unique_ptr`, so it moves, or where `Clone` makes a value no
//! call tells apart but by an `Arc`'s or `Rc`'s count, a `std::shared_ptr` its copies
//! share; a record a struct, and a `Copy` type with private fields a class over its C
//! struct's bytes, which only Rust makes or reads; an enum an
//! `enum class`, or for one with data a `std::variant` of a struct per variant, with its
//! methods free functions; a closure, a future, or a reader C++ implements a template
//! parameter. The runtime every export shares, [`c/runtime/std.hpp`](../../c/runtime/std.hpp), holds
//! the handles, bytes, results, wakers, futures, and readers in the namespace `rs`, which the
//! export's namespace brings in.
//!
//! The items are split into a header per crate, each including the export's `rt.hpp`, which
//! includes the runtime and declares every type, and the headers of the crates its items name,
//! all before it in dependency order: a class declares each of its methods, and the header
//! of the crate the method belongs to, which an instance makes a later one, defines it.
//! `<prefix>.hpp` includes them all.

use std::collections::{BTreeMap, BTreeSet};

use rust2_c::abi::{self, Abi, Ty};
use rust2_c::doc;
use rust2_c::header::decl;
use rust2_c::header::strip_refs;
use rust2_ir::ir::{
	self, Closure, Collection, Function, FutureOutput, Int, Literal, Mutability, Order, Receiver, Traits, Type,
};

/// The runtime's payloads, for an export with a function generic over its input future's
/// output, with its C prefix as `RUST2_FFI_PREFIX`.
pub const PAYLOAD: &str = include_str!("../runtime/payload.hpp");
/// Where the runtime's table of holders goes, once every function names its own.
const HOLDERS: &str = "\u{1}holders\u{1}";

/// The generated C++ headers and their public names.
pub struct Output {
	/// Each header by its path under `include/`.
	pub files: Vec<(String, String)>,
	/// Public names by API lock key.
	pub names: BTreeMap<String, String>,
}

/// A comparison operator and its definition.
struct Operator {
	head: String,
	body: String,
}

impl Operator {
	fn define(&self, prefix: &str) -> String {
		format!("{prefix}{} {{\n{}}}", self.head, self.body)
	}
}

/// Each crate's header's name in `include/<prefix>/`, by crate: its Go package's, but where a
/// family whose prefix is `rust2` names a crate `std`, whose header would be rust2-std's own
/// `rust2/std.hpp`, which takes `std_`.
fn header_files(abi: &Abi<'_>) -> BTreeMap<String, String> {
	let mut files = abi.packages(&["rt"]);
	if abi.prefix == "rust2" {
		let taken: BTreeSet<String> = files.values().cloned().collect();
		for name in files.values_mut().filter(|name| *name == "std") {
			let mut free = "std_".to_string();
			while taken.contains(&free) {
				free.push('_');
			}
			*name = free;
		}
	}
	files
}

/// The headers for `abi`: the umbrella `<prefix>.hpp`, the shared `<prefix>/rt.hpp`, and a
/// `<prefix>/<package>.hpp` per crate; or the members two items name alike.
pub fn generate(abi: &Abi<'_>, packages: &str) -> Result<Output, String> {
	let p = &abi.prefix;
	let stems: Vec<_> = abi.values.keys().map(|s| s[p.len() + 1..].to_owned()).collect();
	let value_names = abi
		.values
		.keys()
		.cloned()
		.zip(named(&stems, |name| {
			matches!(
				name,
				"str" | "slice_u8" | "as_ref" | "as_mut" | "clone" | "raw_" | "reborrow_" | "clone_ref_"
			)
		}))
		.collect();
	let mut h = Header {
		value_names,
		locked: BTreeMap::new(),
		holders: BTreeMap::new(),
		abi,
		ns: abi::namespace(p),
		krate: String::new(),
		files: header_files(abi),
		out: String::new(),
		defs: String::new(),
		hashes: String::new(),
		defined: BTreeSet::new(),
		globals: runtime_names().map(str::to_string).collect(),
		names: BTreeMap::new(),
		errors: Vec::new(),
		proxies: BTreeMap::new(),
		payload: "T".to_string(),
	};
	// Every name the namespace declares, by its C name and spelled as its Rust: those of C's
	// own, and each constant's, whose C name is in capitals, so a constant `a_b` and a
	// function `a::b` stay two.
	let mut declared: BTreeMap<String, String> = (abi.declared().into_iter())
		.filter(|c| c.strip_prefix(p.as_str()).is_some_and(|rest| rest.starts_with('_')))
		.map(|c| (c.to_string(), c[p.len() + 1..].to_string()))
		.chain(abi.api.constants.iter().map(|constant| {
			(
				abi.constant(&constant.path),
				abi.name(&constant.path)[p.len() + 1..].to_string(),
			)
		}))
		.collect();
	// Free functions and enum methods share the namespace with types and constants.
	// Keep the C symbol as the lookup key while resolving collisions on the Rust spelling.
	let mut public = |f: &Function, owner: Option<&Ty>| {
		if abi.function_namespace(f).is_some() {
			let export = abi.export(f, owner);
			declared.insert(export.call.name, export.named[p.len() + 1..].to_string());
		}
	};
	for f in &abi.api.functions {
		public(f, None);
	}
	for (i, e) in abi.api.enums.iter().enumerate() {
		let owner = abi.ty(&Type::Enum(i));
		for f in &e.methods {
			public(f, Some(&owner));
		}
	}
	let rust: Vec<String> = declared.values().cloned().collect();
	let runtime: BTreeSet<String> = (runtime_names().map(str::to_string))
		.chain(fixed_aliases(abi).into_iter().map(|(alias, _)| alias))
		.collect();
	h.names = declared
		.into_keys()
		.zip(named(&rust, |n| runtime.contains(n)))
		.collect();
	// A C++ class is named by its C name alone.
	let api = abi.api;
	let classes = (0..api.records.len())
		.map(|i| abi.record(i))
		.chain((0..api.enums.len()).map(|i| abi.enumeration(i)))
		.chain((0..api.objects.len()).map(|i| abi.object(i)))
		.chain((0..api.callbacks.len()).map(|i| abi.callback(i)))
		.map(|c| {
			let name = h.name(&c);
			(c, name)
		})
		.collect();
	h.locked = rust2_c::keys::types(abi, &classes);
	// Each name a trait or a name escaping alike can move, so a change that moves one, such
	// as a reorder or a derived `Debug` beside a field `debug`, breaks the lock.
	for (i, record) in api.records.iter().enumerate() {
		for (field, name) in record.fields.iter().zip(h.fields(i).0) {
			rust2_c::keys::field(&mut h.locked, &record.shown, &field.name, &name);
		}
	}
	for (i, e) in api.enums.iter().enumerate() {
		if e.plain() {
			for (v, value) in e.variants.iter().zip(h.values(i)) {
				rust2_c::keys::variant(&mut h.locked, &e.shown, &v.name, &value);
			}
		}
		for v in &e.variants {
			for (field, name) in v.fields.iter().zip(field_names(&v.fields)) {
				rust2_c::keys::variant_field(&mut h.locked, &e.shown, &v.name, &field.name, &name);
			}
		}
	}
	let mut headers = vec![(format!("{p}/rt.hpp"), h.shared(packages))];
	let guard = format!("{}_HPP", p.to_uppercase());
	let mut umbrella = format!(
		"// Generated by rust2-ffi: C++ over the C ABI of the pub API of {packages}, every crate's\n// header. Do not edit.\n\n#ifndef {guard}\n#define {guard}\n\n#include \"{p}/rt.hpp\"\n"
	);
	for krate in &abi.api.crates {
		let name = h.files[krate].clone();
		headers.push((format!("{p}/{name}.hpp"), h.krate(krate, packages)));
		umbrella.push_str(&format!("#include \"{p}/{name}.hpp\"\n"));
	}
	umbrella.push_str(&format!("\n#endif // {guard}\n"));
	// Each holder once every function is written, into the runtime's check.
	let holders: String = (h.holders.iter())
		.map(|(c, holder)| format!("\tif (::std::strcmp(c, \"{c}\") == 0) {{\n\t\treturn \"{holder}\";\n\t}}\n"))
		.collect();
	headers[0].1 = headers[0].1.replace(HOLDERS, &holders);
	headers.insert(0, (format!("{p}.hpp"), umbrella));
	// Each link once every name is final, and the headers' own uses of what they deprecate
	// kept from warning, which a consumer's still do.
	let deprecates = headers.iter().any(|(_, text)| text.contains("[[deprecated"));
	for (_, text) in &mut headers {
		let render = |link: &doc::Link<'_>| {
			let target = h.link(link.target)?;
			Some(match link.text {
				Some(text) => format!("@ref {} \"{text}\"", target.trim_end_matches("()")),
				None => target,
			})
		};
		*text = doc::links(text, abi, render);
		if deprecates {
			*text = quiet(text);
		}
	}
	match h.errors.is_empty() {
		true => Ok(Output {
			files: headers,
			names: h.locked,
		}),
		false => Err(h.errors.join("\n")),
	}
}

/// A method its class declares, rather than a free function: an enum's methods take it first.
#[derive(Clone, Copy)]
struct Member<'t> {
	/// Its name in the class.
	name: &'t str,
	/// The class's other names, which a parameter named alike would hide.
	taken: &'t [String],
}

struct Header<'a> {
	value_names: BTreeMap<String, String>,
	locked: BTreeMap<String, String>,
	/// What holds a borrow each function's call takes past it, as an abort names it, by
	/// the function's C name, which `<prefix>_status_holder` gives.
	holders: BTreeMap<String, String>,
	abi: &'a Abi<'a>,
	ns: String,
	/// The crate whose header this writes, or none for the shared one.
	krate: String,
	/// Each crate's header's name, by crate.
	files: BTreeMap<String, String>,
	/// The declarations, in the order C++ needs them.
	out: String,
	/// The definitions, after every type is complete.
	defs: String,
	/// `std::hash` of each class Rust hashes, after the namespace.
	hashes: String,
	/// The value types written so far, so each is written after what it holds.
	defined: BTreeSet<String>,
	/// The names declared in the namespace, which a parameter named alike would hide.
	globals: BTreeSet<String>,
	/// Each proxy belongs with its referent. An instance involving a later
	/// crate declares its method here and defines it with that crate's types.
	proxies: BTreeMap<String, Vec<String>>,
	/// The C++ name of each C name the API declares, kept apart from each other's and the
	/// runtime's, as escaping may make two alike (`__all__` and `all_`).
	names: BTreeMap<String, String>,
	errors: Vec<String>,
	/// How a [`Type::Payload`] is spelled where it is written: `T` in a future's operations,
	/// or the output of the input future a function's template parameter names.
	payload: String,
}

impl<'a> Header<'a> {
	fn line(&mut self, line: impl AsRef<str>) {
		self.out.push_str(line.as_ref());
		self.out.push('\n');
	}

	fn def(&mut self, line: impl AsRef<str>) {
		self.defs.push_str(line.as_ref());
		self.defs.push('\n');
	}

	/// A C name without the prefix, as C++ names it.
	fn name(&self, c: &str) -> String {
		match self.names.get(c) {
			Some(name) => name.clone(),
			None => abi::cpp_escape(&c[self.abi.prefix.len() + 1..]),
		}
	}

	/// A C name's C++ name, qualified.
	fn q(&self, c: &str) -> String {
		format!("::{}::{}", self.ns, self.name(c))
	}

	/// The namespace's `detail`, qualified.
	fn d(&self) -> String {
		format!("::{}::detail", self.ns)
	}

	/// The names of `==`'s two arguments, apart from every name in the namespace, which
	/// they would hide.
	fn operands(&self) -> (String, String) {
		let a = parameter("a", |n| self.globals.contains(n));
		let b = parameter("b", |n| self.globals.contains(n) || n == a);
		(a, b)
	}

	/// The comparison operators of a type ordered by `ord`, each taking `params`, whose
	/// body runs the first of what `call` gives of a C suffix and returns through the
	/// second, the C call: `<` and its kin from `partial_cmp`, as Rust's are, and from
	/// C++20 `<=>`, from `cmp` with `Ord` and else from `partial_cmp`.
	fn orders(&self, ord: Order, params: &str, call: &dyn Fn(&str) -> (String, String)) -> Vec<Operator> {
		let d = self.d();
		let (pre, partial) = call("partial_cmp");
		let mut ops: Vec<Operator> = [
			("<", "less"),
			("<=", "less_equal"),
			(">", "greater"),
			(">=", "greater_equal"),
		]
		.into_iter()
		.map(|(op, test)| Operator {
			head: format!("bool operator{op}({params})"),
			body: format!("{pre}\treturn {d}::{test}({partial});\n"),
		})
		.collect();
		let (ordering, suffix) = match ord {
			Order::Total => ("weak_ordering", "cmp"),
			_ => ("partial_ordering", "partial_cmp"),
		};
		let (pre, compare) = call(suffix);
		ops.push(Operator {
			head: format!("::std::{ordering} operator<=>({params})"),
			body: format!("{pre}\treturn {d}::{ordering}({compare});\n"),
		});
		ops
	}

	/// `name`, declared in the namespace.
	fn global(&mut self, name: &str) -> String {
		self.globals.insert(name.to_string());
		name.to_string()
	}

	/// The C++ type of `ty` as a value: a field, or what a function returns, owning what
	/// it holds.
	fn owned(&self, ty: &Type) -> String {
		let abi = self.abi;
		match ty {
			Type::Const(_) => unreachable!("a const argument is no value"),
			Type::Jni(_) => unreachable!("only Kotlin exports what takes a JNI value"),
			Type::Js(_) => unreachable!("only the web binding exports what takes or returns a JavaScript object"),
			Type::Array(n) => format!("::std::array<::std::uint8_t, {n}>"),
			Type::I128 => format!("::{}::i128", self.ns),
			Type::NonZero(int) => format!("::{}::non_zero<{}>", self.ns, cpp_int(*int)),
			Type::NonZeroU128 => format!("::{ns}::non_zero<::{ns}::u128>", ns = self.ns),
			Type::NonZeroI128 => format!("::{ns}::non_zero<::{ns}::i128>", ns = self.ns),
			Type::Result(ok, err) => format!("::{}::result<{}, {}>", self.ns, self.owned(ok), self.error(err)),
			// An object's handle, as the object.
			Type::Arc(inner) => self.owned(inner),
			Type::Unit => "void".to_string(),
			Type::Bool => "bool".to_string(),
			Type::Int(int) => cpp_int(*int).to_string(),
			Type::F32 => "float".to_string(),
			Type::F64 => "double".to_string(),
			Type::Char => format!("::{}::scalar", self.ns),
			Type::Str | Type::String | Type::Slice | Type::Vec | Type::Bytes | Type::Path | Type::PathBuf => {
				format!("::{}::{}", self.ns, buffer(ty).owned)
			}
			Type::U128 => format!("::{}::u128", self.ns),
			Type::Duration => format!("::{}::duration", self.ns),
			Type::SocketAddr(family) => format!("::{}::{}", self.ns, rust2_c::abi::addr(true, *family)),
			Type::IpAddr(family) => format!("::{}::{}", self.ns, rust2_c::abi::addr(false, *family)),
			Type::List(Collection::Array(n), inner) => format!("::std::array<{}, {n}>", self.owned(inner)),
			Type::List(Collection::HashMap, inner) if hashed(ty) => {
				let Type::Tuple(pair) = &**inner else {
					unreachable!("a map holds pairs")
				};
				format!(
					"::std::unordered_map<{}, {}>",
					self.owned(&pair[0]),
					self.owned(&pair[1])
				)
			}
			Type::List(_, inner) if hashed(ty) => format!("::std::unordered_set<{}>", self.owned(inner)),
			Type::List(_, inner) => format!("::std::vector<{}>", self.owned(inner)),
			Type::Waker => format!("::{}::waker", self.ns),
			Type::Option(inner) => format!("::std::optional<{}>", self.nested(inner)),
			Type::Box(inner) | Type::Ref(_, inner) => self.owned(inner),
			Type::Record(i) => self.q(&abi.record(*i)),
			Type::Enum(i) => self.q(&abi.enumeration(*i)),
			Type::Object(i) => self.q(&abi.object(*i)),
			Type::Callback(i, _) => format!("::std::unique_ptr<{}>", self.q(&abi.callback(*i))),
			Type::Payload => self.payload.clone(),
			Type::Closure(..) | Type::Future | Type::PayloadFuture(_) | Type::ValueFuture(_) | Type::Reader => {
				unreachable!("{ty:?} is a template parameter")
			}
			Type::Range(_) | Type::Bound(_) | Type::Bounds(_) => self.q(&abi.range(ty)),
			Type::Tuple(elements) => {
				let elements: Vec<String> = elements.iter().map(|e| self.owned(e)).collect();
				format!("::std::tuple<{}>", elements.join(", "))
			}
		}
	}

	/// The C++ type of `ty` inside an `Option`, which is a `std::optional`: an `Option` there
	/// is the runtime's `option`, so only the inner level wraps.
	fn nested(&self, ty: &Type) -> String {
		match ty {
			Type::Option(inner) => format!("::{}::option<{}>", self.ns, self.nested(inner)),
			Type::Box(inner) | Type::Ref(_, inner) => self.nested(inner),
			ty => self.owned(ty),
		}
	}

	/// The C++ type of a `Result`'s error `err`: `()` is the runtime's `unit`.
	fn error(&self, err: &Type) -> String {
		match err {
			Type::Unit => format!("::{}::unit", self.ns),
			err => self.owned(err),
		}
	}

	/// The C++ type of a parameter of type `ty`.
	fn param(&self, ty: &Type) -> String {
		let abi = self.abi;
		// A value Rust writes back, through the caller's own.
		if let Type::Ref(_, inner) = ty
			&& ty.written()
		{
			return format!("{} &", self.owned(inner));
		}
		// Passed by value, so a `buf` Rust made moves back without a copy.
		if Abi::is_buf(ty) {
			return format!("::{}::{}", self.ns, buffer(ty).input);
		}
		match ty {
			Type::Option(inner) if Abi::is_buf(inner) => {
				format!("::std::optional<::{}::{}>", self.ns, buffer(inner).input)
			}
			// Numbers lent in place, which Rust copies if it keeps them; an array's by its type,
			// whose length C++ checks as it compiles.
			Type::Option(inner) if inner.base().block().is_some() && !is_array(inner.base()) => {
				format!("::std::optional<{}>", self.slice(inner.base()))
			}
			Type::List(..) if ty.block().is_some() && is_array(ty) => format!("const {} &", self.owned(ty)),
			Type::List(..) if ty.block().is_some() => self.slice(ty),
			// Moved out of, each handle as a handle taken by value is.
			Type::Option(inner) if matches!(inner.base(), Type::List(_, elem) if moves(abi, elem)) => {
				format!("::std::optional<{}>", self.items(inner.base()))
			}
			Type::Option(inner) if matches!(inner.base(), Type::List(..)) => {
				format!("const ::std::optional<{}> &", self.items(inner.base()))
			}
			// Moved out of, each handle as a handle taken by value is.
			Type::List(_, inner) if moves(abi, inner) => self.items(ty),
			Type::List(..) => format!("const {} &", self.items(ty)),
			Type::Option(inner) => match &**inner {
				// Lent, or copied out: a pointer, null for none.
				Type::Ref(m, object) if matches!(**object, Type::Object(_)) => {
					let constant = match m {
						crate::ir::Mutability::Not => "const ",
						crate::ir::Mutability::Mut => "",
					};
					format!("{constant}{} *", self.owned(object))
				}
				Type::Object(i) if abi.api.objects[*i].copy => format!("const {} *", self.owned(inner)),
				// Lent, as a `&T` is.
				Type::Arc(object) => format!("const {} *", self.owned(object)),
				// Moved out of, as a handle taken by value is.
				_ if moves(abi, inner) => format!("::std::optional<{}>", self.held_option(inner)),
				_ => format!("const ::std::optional<{}> &", self.held_option(inner)),
			},
			Type::Waker => format!("const ::{}::waker &", self.ns),
			Type::Ref(m, inner) if matches!(**inner, Type::Object(_)) => match m {
				crate::ir::Mutability::Not => format!("const {} &", self.owned(inner)),
				crate::ir::Mutability::Mut => format!("{} &", self.owned(inner)),
			},
			// Lent, as a `&T` is: Rust shares the `Arc` it holds, or moves an owned value into one.
			Type::Arc(inner) => format!("const {} &", self.owned(inner)),
			Type::Ref(_, inner) | Type::Box(inner) => self.param(inner),
			Type::Object(i) if abi.api.objects[*i].copy => format!("const {} &", self.owned(ty)),
			// Moved out of, each handle as a handle taken by value is.
			Type::Result(..) if moves(abi, ty) => self.owned(ty),
			Type::Result(..) => format!("const {} &", self.owned(ty)),
			Type::Record(_) | Type::Array(_) | Type::Range(_) | Type::Bound(_) | Type::Bounds(_) => {
				format!("const {} &", self.owned(ty))
			}
			Type::Enum(i) if !abi.api.enums[*i].plain() => format!("const {} &", self.owned(ty)),
			// Moved out of, each handle as a handle taken by value is.
			Type::Tuple(_) if moves(abi, ty) => self.held(ty),
			Type::Tuple(_) => format!("const {} &", self.held(ty)),
			ty => self.owned(ty),
		}
	}

	/// The C++ type a `Vec` parameter of type `ty` takes: a vector, or, when its items hold
	/// views, the runtime's `items` lent or `taken` when they move handles, each of which
	/// also takes a returned vector of `buf`s as it is.
	fn items(&self, ty: &Type) -> String {
		let Type::List(_, inner) = ty else {
			unreachable!("{ty:?} is no Vec")
		};
		// A map or set takes only its own type, whose items are already distinct.
		if hashed(ty) {
			return self.owned(ty);
		}
		let held = self.held(inner);
		match (held == self.owned(inner), moves(self.abi, inner)) {
			(true, _) if is_array(ty) => self.owned(ty),
			(true, _) => format!("::std::vector<{held}>"),
			(false, true) => format!("::{}::taken<{held}>", self.ns),
			(false, false) => format!("::{}::items<{held}>", self.ns),
		}
	}

	/// The `slice` a parameter of the block `ty` takes.
	fn slice(&self, ty: &Type) -> String {
		let elem = ty.block().expect("a block");
		format!("::{}::slice<{}>", self.ns, self.owned(elem))
	}

	/// The C++ type a parameter's `Vec`, `Option`, or tuple holds a `ty` as: bytes as a view.
	fn held(&self, ty: &Type) -> String {
		match ty {
			ty if Abi::is_buf(ty) => format!("::{}::{}", self.ns, buffer(ty).view),
			Type::Tuple(elements) => {
				let elements: Vec<String> = elements.iter().map(|e| self.held(e)).collect();
				format!("::std::tuple<{}>", elements.join(", "))
			}
			ty => self.owned(ty),
		}
	}

	/// The C++ type a parameter's `Option` holds a `ty` as: an `Option` as the runtime's
	/// `option`, as [`Self::nested`] gives it, of what [`Self::held`] holds.
	fn held_option(&self, ty: &Type) -> String {
		match ty {
			Type::Option(inner) => format!("::{}::option<{}>", self.ns, self.held_option(inner)),
			Type::Box(inner) | Type::Ref(_, inner) => self.held_option(inner),
			ty => self.held(ty),
		}
	}

	/// Whether lowering a `ty` lowers a `Vec`, whose array lives in the arena `a_` until
	/// the call returns, or an `Arc` of an object whose copies share a handle, whose clone
	/// does.
	fn arena(&self, ty: &Type) -> bool {
		let api = self.abi.api;
		match ty {
			// A block crosses in place.
			Type::List(..) if ty.block().is_some() => false,
			Type::List(..) => true,
			Type::Arc(_) => self.shared_arc(ty),
			Type::Option(inner) | Type::Box(inner) | Type::Ref(_, inner) => self.arena(inner),
			Type::Result(ok, err) => self.arena(ok) || self.arena(err),
			Type::Tuple(elements) => elements.iter().any(|e| self.arena(e)),
			Type::Record(i) => api.records[*i].fields.iter().any(|f| self.arena(&f.ty)),
			Type::Enum(i) => (api.enums[*i].variants.iter()).any(|v| v.fields.iter().any(|f| self.arena(&f.ty))),
			_ => false,
		}
	}

	/// Whether `ty` is an `Arc` of an object whose copies share one handle, which a call
	/// taking the `Arc` is lent a clone of while another copy holds it.
	fn shared_arc(&self, ty: &Type) -> bool {
		matches!(ty, Type::Arc(inner) if matches!(**inner, Type::Object(i) if self.abi.api.objects[i].shared))
	}

	/// The arena a value's `lower` takes, if it lowers a `Vec`.
	fn arena_param(&self, ty: &Type) -> String {
		match self.arena(ty) {
			true => format!(", {}::arena &a_", self.d()),
			false => String::new(),
		}
	}

	/// The status a record's or enum's trait function `host` takes, if a handle in it is
	/// checked, as [`Self::status`] passes it.
	fn value_status(&self, ty: &Type, host: &str) -> String {
		match self.abi.value_status(ty) {
			true => self.status(host),
			false => String::new(),
		}
	}

	/// The status argument, after a comma, of a call of `host`, the C++ name of what calls
	/// it: a temporary that, once the call's full expression ends, aborts naming `host` if
	/// its check failed, as C++ throws nothing.
	fn status(&self, host: &str) -> String {
		format!(", {}::check{{\"{host}\"}}.at()", self.d())
	}

	/// The arena a body lowering each of `tys` declares, if one needs it.
	fn scope<'t>(&self, tys: impl IntoIterator<Item = &'t Type>) -> String {
		match tys.into_iter().any(|ty| self.arena(ty)) {
			true => format!(
				"	{}::arena a_;
",
				self.d()
			),
			false => String::new(),
		}
	}

	/// Whether [`Self::arg`] takes Rust's bytes from a parameter of type `ty`.
	fn takes(ty: &Type) -> bool {
		match ty {
			_ if Abi::is_buf(ty) => true,
			Type::Option(inner) => Abi::is_buf(inner),
			Type::Ref(_, inner) | Type::Box(inner) => matches!(inner.base(), Type::Option(o) if Abi::is_buf(o)),
			_ => false,
		}
	}

	/// The local class `name` a closure or future sets its output through:
	/// a static `set`, and for a `Result` a
	/// `fail`, each lowering its value as a parameter taken by value is.
	fn output_policy(&self, name: &str, output: &FutureOutput) -> String {
		let abi = self.abi;
		let stem = abi.output(output);
		let slot = Abi::output_slot(&stem);
		let mut text = format!("struct {name} {{\n");
		let setters = [
			Some((abi.slot_set(output), &output.ok)),
			(abi.slot_fail(output)).zip(output.err.as_ref()),
		];
		for (sig, ty) in setters.into_iter().flatten() {
			let verb = sig.name.rsplit('_').next().expect("a setter's verb");
			let mut params = vec![format!("::{slot} *slot_")];
			let mut args = vec!["slot_".to_string()];
			let mut body = String::new();
			if let Some((value, _)) = sig.params.get(1).filter(|_| *ty != Type::Unit) {
				params.push(declare(&self.param(ty), value));
				if self.arena(ty) {
					body.push_str(&format!("\t\t\t{}::arena a_;\n", self.d()));
				}
				args.push(self.arg(ty, value));
			} else if verb == "fail" {
				// A `()` error, which the future's `result` holds as the runtime's `unit`.
				params.push(format!("::{}::unit", self.ns));
			}
			// A failed check aborts with its message, as a throw from a poll would.
			if sig.status().is_some() {
				args.push("nullptr".to_string());
			}
			text.push_str(&format!(
				"\t\tstatic void {verb}({}) {{\n{body}\t\t\t::{}({});\n\t\t}}\n",
				params.join(", "),
				sig.name,
				args.join(", ")
			));
		}
		text.push_str("\t};");
		text
	}

	/// The C value of parameter `e` of type `ty`: a buffer's `input`, or a value passed for
	/// `&mut`, hands Rust's bytes over.
	fn arg(&self, ty: &Type, e: &str) -> String {
		let d = self.d();
		match ty {
			_ if Abi::is_buf(ty) => format!("{d}::access::take({e})"),
			Type::Option(inner) if Abi::is_buf(inner) => format!("({e} ? {d}::access::take(*{e}) : {d}::none())"),
			Type::Ref(_, inner) | Type::Box(inner) if matches!(inner.base(), Type::Option(o) if Abi::is_buf(o)) => {
				self.arg(inner.base(), e)
			}
			_ => self.lower(ty, e),
		}
	}

	/// The C value of the C++ value `e` of type `ty`, as a parameter or a field passes it.
	fn lower(&self, ty: &Type, e: &str) -> String {
		let abi = self.abi;
		let d = self.d();
		let ns = &self.ns;
		if Abi::is_buf(ty) {
			return format!("{d}::access::raw(::{ns}::view({e}))");
		}
		match ty {
			Type::Const(_) => unreachable!("a const argument is no value"),
			Type::Jni(_) => unreachable!("only Kotlin exports what takes a JNI value"),
			Type::Js(_) => unreachable!("only the web binding exports what takes or returns a JavaScript object"),
			Type::Array(n) => format!("{d}::lower_array<::{}>({e})", abi.array(*n)),
			Type::I128 => format!("{d}::lower_i128({e})"),
			Type::NonZero(_) | Type::NonZeroU128 => format!("{e}.get()"),
			Type::NonZeroI128 => format!("{d}::lower_i128({e}.get())"),
			// Lent, as a `&T` is, or as a clone when other copies share its handle, since Rust
			// moves an owned handle's value into the `Arc`.
			Type::Arc(_) if self.shared_arc(ty) => format!("{d}::access::arc({e}, a_)"),
			Type::Arc(_) => format!("{d}::access::raw({e})"),
			Type::Result(ok, err) => {
				let c = abi.result(ok, err);
				// Its fields but `()`'s, each zeroed but the one it holds.
				let fields = |ok_value: Option<String>, err_value: Option<String>| {
					let mut fields = vec![ok_value.is_some().to_string()];
					for (ty, value) in [(ok, ok_value), (err, err_value)] {
						if **ty != Type::Unit {
							fields.push(value.unwrap_or_else(|| "{}".to_string()));
						}
					}
					format!("::{c}{{{}}}", fields.join(", "))
				};
				let value = (**ok != Type::Unit).then(|| self.lower(ok, &format!("(*{e})")));
				let error = (**err != Type::Unit).then(|| self.lower(err, &format!("{e}.error()")));
				let held = fields(Some(value.unwrap_or_default()), None);
				let failed = fields(None, Some(error.unwrap_or_default()));
				format!("({e}.has_value() ? {held} : {failed})")
			}
			Type::Unit => unreachable!("no value is unit"),
			Type::Bool | Type::Int(_) | Type::F32 | Type::F64 => e.to_string(),
			Type::Char => format!("static_cast<uint32_t>({e}.get())"),
			Type::Duration => format!("{d}::access::raw({e})"),
			Type::U128 | Type::SocketAddr(_) | Type::IpAddr(_) | Type::Range(_) | Type::Bound(_) | Type::Bounds(_) => {
				e.to_string()
			}
			Type::Waker => format!("{d}::give({d}::access::raw({e}))"),
			Type::List(_, inner) if ty.block().is_some() => format!("{d}::block<::{}>({e})", abi.list(inner)),
			Type::List(c, inner) => {
				let x = format!("x{}_", lists(inner));
				// An array's items, which a range of another length could stand in for.
				let items = match c {
					Collection::Array(n) => format!("{d}::sized<{n}>({e})"),
					_ => e.to_string(),
				};
				format!(
					"a_.list<::{}>({items}, [&](auto &{x}) {{ return {}; }})",
					abi.list(inner),
					self.lower(inner, &x)
				)
			}
			Type::Option(inner) => match inner.base() {
				Type::Object(_) => format!("({e} ? {} : nullptr)", self.lower(inner, &format!("*{e}"))),
				base @ Type::List(_, elem) => format!(
					"({e} ? {} : ::{}{{}})",
					self.lower(base, &format!("(*{e})")),
					abi.list(elem)
				),
				// Through a view, so an empty buffer C++ made crosses as `Some`, not as null.
				_ if Abi::is_buf(inner) => format!("({e} ? {d}::access::raw(::{ns}::view(*{e})) : {d}::none())"),
				_ => {
					let c = abi.option(inner);
					let value = self.lower(inner, &format!("(*{e})"));
					format!("({e} ? ::{c}{{true, {value}}} : ::{c}{{}})")
				}
			},
			Type::Ref(_, inner) if matches!(inner.base(), Type::Object(_)) => format!("{d}::access::raw({e})"),
			Type::Box(inner) | Type::Ref(_, inner) => self.lower(inner, e),
			Type::Record(_) | Type::Enum(_) if self.arena(ty) => format!("{d}::lower({e}, a_)"),
			Type::Record(_) => format!("{d}::lower({e})"),
			Type::Enum(i) => match abi.api.enums[*i].plain() {
				true => format!("static_cast<::{}>({e})", abi.enumeration(*i)),
				false => format!("{d}::lower({e})"),
			},
			// A `Copy` value is copied out, and any other moved out.
			Type::Object(i) if abi.api.objects[*i].copy => format!("{d}::access::raw({e})"),
			Type::Object(_) => format!("{d}::access::own({e})"),
			Type::Callback(..) => format!("{d}::lower(::std::move({e}))"),
			Type::Closure(..) | Type::Future | Type::PayloadFuture(_) | Type::ValueFuture(_) | Type::Reader => {
				unreachable!("{ty:?} lowers through its template parameter")
			}
			Type::Payload => unreachable!("a payload is only returned"),
			Type::Str | Type::String | Type::Slice | Type::Vec | Type::Bytes | Type::Path | Type::PathBuf => {
				unreachable!("a buffer is above")
			}
			Type::Tuple(elements) => {
				let fields: Vec<String> = (0..elements.len())
					.map(|n| self.lower(&elements[n], &format!("::std::get<{n}>({e})")))
					.collect();
				format!("::{}{{{}}}", abi.tuple(elements), fields.join(", "))
			}
		}
	}

	/// The C++ value of the C value `e` of type `ty`, which it takes ownership of. `e` is
	/// named, so it may be read more than once.
	fn lift(&self, ty: &Type, e: &str) -> String {
		let abi = self.abi;
		let d = self.d();
		if Abi::is_buf(ty) {
			return format!("{d}::access::adopt<{}>({e})", self.owned(ty));
		}
		match ty {
			Type::Bool | Type::Int(_) | Type::F32 | Type::F64 => e.to_string(),
			// Rust's, so what each checks holds.
			Type::NonZero(_) | Type::NonZeroU128 => format!("{d}::access::made<{}>({e})", self.owned(ty)),
			Type::NonZeroI128 => format!("{d}::access::made<{}>({d}::lift_i128({e}))", self.owned(ty)),
			Type::Char => format!("{d}::access::made<{}>(static_cast<char32_t>({e}))", self.owned(ty)),
			Type::Duration => format!("{d}::access::made<{}>({e}.secs, {e}.nanos)", self.owned(ty)),
			Type::U128 | Type::SocketAddr(_) | Type::IpAddr(_) | Type::Range(_) | Type::Bound(_) | Type::Bounds(_) => {
				e.to_string()
			}
			Type::I128 => format!("{d}::lift_i128({e})"),
			// Marked as sharing its `Arc`, which a call taking one shares in turn.
			Type::Arc(inner) if self.shared_arc(ty) => format!("{d}::access::wrap_arc<{}>({e})", self.owned(inner)),
			Type::Arc(inner) => self.lift(inner, e),
			Type::Result(ok, err) => {
				let r = self.owned(ty);
				let value = match &**ok {
					Type::Unit => format!("{r}::ok()"),
					ok => format!("{r}::ok({})", self.lift(ok, &format!("{e}.value"))),
				};
				let error = match &**err {
					Type::Unit => format!("{r}::err(::{}::unit{{}})", self.ns),
					err => format!("{r}::err({})", self.lift(err, &format!("{e}.error"))),
				};
				format!("({e}.ok ? {value} : {error})")
			}
			// Exactly its `N` items, which Rust returned.
			Type::List(Collection::Array(n), inner) => {
				let owned = self.owned(inner);
				let free = abi::join(&abi.list(inner), "free");
				if ty.block().is_some() {
					return format!("{d}::fixed_block<{owned}, {n}>({e}, &::{free})");
				}
				let c = format!("c{}_", lists(inner));
				format!(
					"{d}::fixed_list<{owned}, {n}>({e}, [&](const auto &{c}) {{ return {}; }}, &::{free})",
					self.lift(inner, &c)
				)
			}
			// Rust's keys, distinct by an equality C++'s `==` keeps, so none merges.
			Type::List(c, inner) if hashed(ty) => {
				let x = format!("c{}_", lists(inner));
				let item = match (c, &**inner) {
					(Collection::HashMap, Type::Tuple(pair)) => format!(
						"::std::pair<{}, {}>({}, {})",
						self.owned(&pair[0]),
						self.owned(&pair[1]),
						self.lift(&pair[0], &format!("{x}._0")),
						self.lift(&pair[1], &format!("{x}._1"))
					),
					_ => self.lift(inner, &x),
				};
				format!(
					"{d}::lift_hashed<{}>({e}, [&](const auto &{x}) {{ return {item}; }}, &::{})",
					self.owned(ty),
					abi::join(&abi.list(inner), "free")
				)
			}
			Type::List(_, inner) if ty.block().is_some() => format!(
				"{d}::lift_block<{}>({e}, &::{})",
				self.owned(inner),
				abi::join(&abi.list(inner), "free")
			),
			Type::List(_, inner) => {
				let c = format!("c{}_", lists(inner));
				format!(
					"{d}::lift_list<{}>({e}, [&](const auto &{c}) {{ return {}; }}, &::{})",
					self.owned(inner),
					self.lift(inner, &c),
					abi::join(&abi.list(inner), "free")
				)
			}
			Type::Option(inner) => {
				let owned = self.nested(inner);
				match inner.base() {
					Type::Object(_) => format!(
						"({e} ? ::std::optional<{owned}>({}) : ::std::nullopt)",
						self.lift(inner, e)
					),
					Type::List(..) => format!(
						"({e}.ptr ? ::std::optional<{owned}>({}) : ::std::nullopt)",
						self.lift(inner, e)
					),
					_ if Abi::is_buf(inner) => format!("{d}::access::adopt_option<{owned}>({e})"),
					// An inner `std::optional`, as the runtime's `option`.
					Type::Option(_) => format!(
						"({e}.some ? ::std::optional<{owned}>({owned}({})) : ::std::nullopt)",
						self.lift(inner, &format!("{e}.value"))
					),
					_ => format!(
						"({e}.some ? ::std::optional<{owned}>({}) : ::std::nullopt)",
						self.lift(inner, &format!("{e}.value"))
					),
				}
			}
			Type::Box(inner) | Type::Ref(_, inner) => self.lift(inner, e),
			Type::Record(_) => format!("{d}::lift({e})"),
			Type::Enum(i) => match abi.api.enums[*i].plain() {
				true => format!("static_cast<{}>({e})", self.owned(ty)),
				false => format!("{d}::lift({e})"),
			},
			Type::Object(_) => format!("{d}::access::wrap<{}>({e})", self.owned(ty)),
			Type::Array(n) => format!("{d}::lift_array<{n}>({e})"),
			Type::Waker => format!("::{}::waker({d}::returned({e}))", self.ns),
			Type::Tuple(elements) => {
				let lifted: Vec<String> = (elements.iter().enumerate())
					.map(|(n, ty)| self.lift(ty, &format!("{e}._{n}")))
					.collect();
				format!("{}({})", self.owned(ty), lifted.join(", "))
			}
			other => unreachable!("{other:?} is never returned"),
		}
	}

	/// The C++ type of a callback's parameter of type `ty`, lent for the call.
	fn lent(&self, ty: &Type) -> String {
		match ty {
			ty if Abi::is_buf(ty) => format!("::{}::{}", self.ns, buffer(ty).view),
			Type::Option(inner) => format!("::std::optional<{}>", self.lent_nested(inner)),
			ty => self.owned(ty),
		}
	}

	/// [`Self::lent`] of `ty` inside an `Option`, as [`Self::nested`] gives it.
	fn lent_nested(&self, ty: &Type) -> String {
		match ty {
			Type::Option(inner) => format!("::{}::option<{}>", self.ns, self.lent_nested(inner)),
			ty => self.lent(ty),
		}
	}

	/// The C++ value of a callback's C parameter `e` of type `ty`, lent for the call.
	fn lift_lent(&self, ty: &Type, e: &str) -> String {
		match ty {
			ty if Abi::is_buf(ty) => format!("{}::access::view_of<{}>({e})", self.d(), self.lent(ty)),
			Type::Option(inner) if Abi::is_buf(inner) => format!(
				"({e}.ptr ? ::std::optional<{}>({}) : ::std::nullopt)",
				self.lent(inner),
				self.lift_lent(inner, e)
			),
			Type::Option(inner) => {
				let lent = self.lent_nested(inner);
				let value = self.lift_lent(inner, &format!("{e}.value"));
				let value = match &**inner {
					Type::Option(_) => format!("{lent}({value})"),
					_ => value,
				};
				format!("({e}.some ? ::std::optional<{lent}>({value}) : ::std::nullopt)")
			}
			ty => self.lift(ty, e),
		}
	}

	/// The C++ referent is distinct for each Rust type, even when C++ stores
	/// several (String, Vec<u8>, Bytes) as the same native buffer.
	fn referent(&self, lent: &abi::Lent) -> String {
		let name = match lent {
			abi::Lent::Object(i) => return self.q(&self.abi.object(*i)),
			abi::Lent::Value(ty) => &self.value_names[&self.abi.value_stem(ty)],
			abi::Lent::Str => "str",
			abi::Lent::Bytes => "slice_u8",
		};
		format!("::{}::values::{name}", self.ns)
	}

	fn view(&self, ty: &Type) -> String {
		match ty {
			_ if Abi::is_buf(ty) => format!("::rs::{}", buffer(ty).view),
			Type::List(_, item) if self.held(item) != self.owned(item) => self.items(ty),
			_ => self.param(ty),
		}
	}

	/// Define each owner where all of its native types and conversions are complete.
	fn value_home(&self, ty: &Type) -> String {
		let api = self.abi.api;
		let mut last = None;
		ir::each(ty, &mut |item| {
			let home = match item {
				Type::Record(i) => &api.records[*i].home,
				Type::Enum(i) => &api.enums[*i].home,
				Type::Object(i) => &api.objects[*i].home,
				_ => return,
			};
			last = last.max(api.crates.iter().position(|c| c == &home.krate));
		});
		last.map(|n| api.crates[n].clone()).unwrap_or_default()
	}

	fn owners(&mut self) {
		let abi = self.abi;
		let p = &abi.prefix;
		let d = self.d();
		let mut classes = Vec::new();
		if self.krate.is_empty() {
			for (ty, name, lend, field) in [
				(Type::Str, "str", "str", "bytes.raw"),
				(Type::Slice, "slice_u8", "buf", "raw"),
			] {
				let Buffer { owned, view, .. } = buffer(&ty);
				let status = self.status(name);
				classes.push(format!(
					r#"class {name} {{
	{d}::value<::std_buf, &::{p}_buf_free> raw_;
	::std_ref loan_;
	friend class ::rs::ref<{name}>;
	static ::std_ref reborrow_(::std_ref r) {{ return ::{p}_reborrow(r{status}); }}
	static ::rs::{owned} clone_ref_(::std_ref r) {{
		return {d}::access::adopt<::rs::{owned}>(::{p}_ref_bytes(::std_bytes_ref{{r}}{status}));
	}}
public:
	explicit {name}(::rs::{view} v) : raw_(::{p}_buf_copy({d}::access::raw(::rs::view(v)))),
	    loan_(::{p}_{lend}_as_ref(raw_.get()).{field}) {{}}
	::rs::ref<{name}> as_ref() const & RUST2_FFI_LIFETIMEBOUND {{
		(void)raw_.get();
		return {d}::access::borrow<{name}>(loan_);
	}}
	::rs::ref<{name}> as_ref() const && = delete;
	::rs::{owned} clone() const {{ return as_ref().clone(); }}
}};"#
				));
			}
		}
		for (stem, ty) in &abi.values {
			if self.value_home(ty) != self.krate {
				continue;
			}
			self.proxies(abi::Lent::Value(ty.clone()));
			let name = &self.value_names[stem];
			let native = self.owned(ty);
			let input = match ty {
				_ if abi.value_status(ty) => format!("{native} &&"),
				Type::List(Collection::Slice, _) | Type::String | Type::Bytes | Type::Vec => self.view(ty),
				Type::Option(inner) if Abi::is_buf(inner) => {
					format!("const ::std::optional<::rs::{}> &", buffer(inner).view)
				}
				_ => format!("const {native} &"),
			};
			let input = declare(&input, "v");
			let status = self.status(name);
			let checked = self.value_status(ty, name);
			let lower = self.lower(ty, "v");
			let arena = self.scope([ty]);
			let (shared, exclusive) = abi.value_conversions(ty);
			let (conversion, mutable) = if abi::mutable_value(ty) {
				(
					format!("::{stem}_{exclusive}({lower}{checked}).shared"),
					format!(
						r#"
	::rs::ref_mut<{name}> as_mut() & RUST2_FFI_LIFETIMEBOUND {{
		return {d}::access::borrow_mut<{name}>(::{stem}_lend_mut(raw_.get().raw{status}));
	}}"#
					),
				)
			} else {
				(format!("::{stem}_{shared}({lower}{checked})"), String::new())
			};
			let (read, clone) = if abi.clone_value(ty) {
				let lift = self.lift(ty, "c_");
				(
					format!(
						r#"
	static {native} clone_ref_(::std_ref r) {{
		auto c_ = ::{stem}_clone_ref(::{stem}_ref{{r}}{status});
		return {lift};
	}}"#
					),
					format!("\n\t{native} clone() const {{ return as_ref().clone(); }}"),
				)
			} else {
				(String::new(), String::new())
			};
			classes.push(format!(
				r#"class {name} {{
	{d}::value<::{stem}_ref, &::{stem}_ref_free> raw_;
	friend class ::rs::ref<{name}>;
	static ::std_ref reborrow_(::std_ref r) {{ return ::{p}_reborrow(r{status}); }}{read}
public:
	explicit {name}({input}) : raw_([&] {{
	{arena}	return {conversion};
	}}()) {{}}
	::rs::ref<{name}> as_ref() const & RUST2_FFI_LIFETIMEBOUND {{
		return {d}::access::borrow<{name}>(::{stem}_lend_ref(raw_.get().raw{status}));
	}}
	::rs::ref<{name}> as_ref() const && = delete;{mutable}{clone}
}};"#
			));
		}
		if !classes.is_empty() {
			self.line(format!(
				"namespace values {{\n\n{}\n\n}} // namespace values\n",
				classes.join("\n\n")
			));
		}
	}

	/// The shared header: the runtime, and every type declared, so any crate's signature
	/// may name any other's, as a method belonging to a later crate's instance does.
	fn shared(&mut self, packages: &str) -> String {
		let abi = self.abi;
		let api = abi.api;
		let p = abi.prefix.clone();
		let ns = self.ns.clone();
		let guard = format!("{}_HPP_RT", p.to_uppercase());
		self.line(format!(
			"// Generated by rust2-ffi: the runtime of the C++ over the C ABI of the pub API of {packages},\n// and every type it declares. Do not edit.\n"
		));
		self.line(format!("#ifndef {guard}\n#define {guard}\n"));
		self.line(format!("#include \"../{p}.h\"\n#include \"rust2/std.hpp\"\n#ifdef __ANDROID__\n#include <android/log.h>\n#include <android/set_abort_message.h>\n#endif\n"));
		self.line(format!(
			"extern \"C\" ::std_ref {p}_reborrow(::std_ref, ::std_status *);"
		));
		for i in 0..api.objects.len() {
			if abi.refable(i) {
				let c = abi.object(i);
				let stem = abi::stem(&c);
				self.line(format!("extern \"C\" ::std_ref {stem}_lend_ref(::std_ref, ::std_status *);\nextern \"C\" ::std_ref {stem}_lend_mut(::std_ref, ::std_status *);"));
			}
		}
		for (stem, ty) in &abi.values {
			self.line(format!(
				"extern \"C\" ::std_ref {stem}_lend_ref(::std_ref, ::std_status *);"
			));
			if abi::mutable_value(ty) {
				self.line(format!(
					"extern \"C\" ::std_ref {stem}_lend_mut(::std_ref, ::std_status *);"
				));
			}
		}
		for (function, owner) in self.functions() {
			if let Some(owner) = owner
				&& let Some(twin) = abi.twin(function, Some(&owner))
				&& let Some(native) = abi.native_receiver(function, &owner, &twin)
			{
				let call = native.export.call;
				let params = call
					.params
					.iter()
					.map(|(n, ty)| decl(abi, ty, n))
					.collect::<Vec<_>>()
					.join(", ");
				let signature = decl(abi, &call.ret, &format!("{}({params})", call.name));
				self.line(format!("extern \"C\" {signature};"));
			}
		}
		self.line(format!("namespace {ns} {{\n"));
		// rust2-std's runtime, shared by every export, read through this namespace as its own.
		self.line("using namespace ::rs;\n");
		// What a future's operations give the runtime of this library's threads: whether a call
		// makes a value that is not `Send`, whose thread an executor drains.
		let thread = match self.abi.api.unsent() {
			true => format!(
				"struct thread {{\n\tstatic constexpr bool drains = true;\n\n\tstatic void thread_wake(c_waker wake) noexcept {{\n\t\t::{p}_thread_wake(wake);\n\t}}\n\n\tstatic void thread_drain() noexcept {{\n\t\t::{p}_thread_drain();\n\t}}\n}};\n"
			),
			false => "struct thread {\n\tstatic constexpr bool drains = false;\n\n\tstatic void thread_wake(c_waker) noexcept {}\n\n\tstatic void thread_drain() noexcept {}\n};\n".to_string(),
		};
		self.line(format!(
			"namespace detail {{\n\nusing namespace ::rs::detail;\n\n{thread}}} // namespace detail\n"
		));
		if api.payloads() {
			self.out.push_str(&PAYLOAD.replace("RUST2_FFI_PREFIX", &p));
		}
		self.line(format!(
			"\nnamespace detail {{\n\n// Checked at load, before any other call: a header and a library from different builds\n// must not mix.\ninline const bool contract = ::{p}_contract() == {upper}_CONTRACT ||\n\t(::rs::detail::fail(\"{p}/rt.hpp and the library are from different builds\"), false);\n\n// Then its std ABI: the layout of what it shares with any other rust2 export's library.\ninline const bool std_abi = ::{p}_std_abi() == {upper}_STD_ABI ||\n\t(::rs::detail::fail(\"{p}/rt.hpp and the library use different std ABIs\"), false);\n\n\
			// What holds the borrow the check that failed last met, as `{p}_status_holder` names\n// it `c`: the call C++ made, or its C name for one C++ names no other way.\ninline const char *holder(const char *c) noexcept {{\n{HOLDERS}\treturn c;\n}}\n\n\
			// A call's status, which once the call's full expression ends aborts naming the call\n// `what` if its check failed, and what holds the borrow it met if known, as C++ throws\n// nothing.\nstruct check {{\n\tconst char *what;\n\t::std::int32_t s = 0;\n\n\t::std::int32_t *at() noexcept {{\n\t\treturn &s;\n\t}}\n\n\t~check() {{\n\t\tif (s != 0) {{\n\t\t\tfailed(what, s);\n\t\t}}\n\t}}\n\n\t[[noreturn]] static void failed(const char *what, ::std::int32_t s) noexcept {{\n\t\tconst char *held = ::{p}_status_holder();\n\t\tchar text[512];\n\t\t::std::snprintf(text, sizeof text, \"%s: %s%s%s\", what, ::{p}_status_message(static_cast<std_status>(s)), held != nullptr ? \" by \" : \"\", held != nullptr ? holder(held) : \"\");\n\t\t::std::fprintf(stderr, \"%s\\n\", text);\n#ifdef __ANDROID__\n\t\t// stderr goes nowhere there: logcat and bionic's abort message, as Rust's abort sets them.\n\t\t__android_log_write(ANDROID_LOG_FATAL, \"rust2-ffi\", text);\n\t\tandroid_set_abort_message(text);\n#endif\n\t\t::std::abort();\n\t}}\n}};\n\n}} // namespace detail\n",
			upper = p.to_uppercase()
		));
		let mut aliases = fixed_aliases(abi);
		aliases.extend(abi.ranges.keys().map(|name| (self.name(name), name.clone())));
		for (alias, c) in aliases {
			let alias = self.global(&alias);
			self.line(format!("using {alias} = ::{c};"));
		}
		self.line("");

		// Every type declared, so any signature may name it; a plain enum is complete at
		// once, as C++ gives one with no underlying type `int`'s.
		for i in (0..api.enums.len()).filter(|&i| api.enums[i].plain()) {
			let name = self.global(&self.name(&abi.enumeration(i)));
			self.line(format!("enum class {name};"));
		}

		// Every class and struct, declared so any signature may name it.
		for (i, record) in api.records.iter().enumerate() {
			let name = self.global(&self.name(&abi.record(i)));
			// The key its definition uses, which MSVC's C4099 and Clang's
			// `-Wmismatched-tags` require match.
			match record.opaque {
				Some(_) => self.line(format!("class {name};")),
				None => self.line(format!("struct {name};")),
			}
		}
		for i in 0..api.objects.len() {
			let name = self.global(&self.name(&abi.object(i)));
			self.line(format!("class {name};"));
		}
		for i in 0..api.callbacks.len() {
			let name = self.global(&self.name(&abi.callback(i)));
			self.line(format!("class {name};"));
		}
		for (i, e) in api.enums.iter().enumerate().filter(|(_, e)| !e.plain()) {
			let name = abi.enumeration(i);
			let payloads: Vec<String> = e
				.variants
				.iter()
				.map(|v| self.global(&self.name(&abi::payload(&name, &v.name))))
				.collect();
			for payload in &payloads {
				self.line(format!("struct {payload};"));
			}
			let alias = self.global(&self.name(&name));
			self.line(format!(
				"{}using {alias}{} = ::std::variant<{}>;",
				docs(&e.docs, ""),
				suffixed(e.deprecated.as_deref()),
				payloads.join(", ")
			));
		}
		self.line("");

		self.line("namespace values {");
		for name in self.value_names.values() {
			self.out.push_str(&format!("class {name};\n"));
		}
		self.line("} // namespace values");
		self.owners();
		// Each future's type, by the operations it polls with, which its crate's header
		// defines.
		for (function, owner) in &self.functions() {
			let export = abi.export(function, owner.as_ref());
			if let Some(abi::Future { handle, .. }) = &export.future {
				let name = self.global(&self.name(handle));
				// Of the output its input future produces, and whether that input may throw.
				self.line(match function.ok == Type::Payload {
					true => format!(
						"namespace detail {{\ntemplate <class T, bool Throws>\nstruct {name}_op;\n}}\ntemplate <class T, bool Throws = false>\nusing {name} = ::{ns}::future<detail::{name}_op<T, Throws>>;"
					),
					false => format!(
						"namespace detail {{\nstruct {name}_op;\n}}\nusing {name} = ::{ns}::future<detail::{name}_op>;"
					),
				});
			}
		}
		self.line("");
		// The constants each crate's header defines, which a parameter named alike would hide.
		for constant in &api.constants {
			self.global(&self.name(&abi.constant(&constant.path)));
		}
		self.line(format!("}} // namespace {ns}\n"));
		self.line(format!("#endif // {guard}"));
		std::mem::take(&mut self.out)
	}

	/// The header of `krate`: what belongs to it, after the headers of the crates it names.
	fn krate(&mut self, krate: &str, packages: &str) -> String {
		let abi = self.abi;
		let api = abi.api;
		let p = abi.prefix.clone();
		let ns = self.ns.clone();
		self.krate = krate.to_string();
		// Named by the crate's place, not its name, which upper case could make the runtime's
		// `RT` or another crate's.
		let n = api
			.crates
			.iter()
			.position(|k| k == krate)
			.expect("each crate is listed");
		let guard = format!("{}_HPP_CRATE{n}", p.to_uppercase());
		self.line(format!(
			"// Generated by rust2-ffi: C++ over the C ABI of the pub API of the crate {krate} in\n// {packages}. Do not edit.\n"
		));
		self.line(format!("#ifndef {guard}\n#define {guard}\n"));
		self.line("#include \"rt.hpp\"");
		for named in self.includes(krate) {
			self.line(format!("#include \"{}.hpp\"", self.files[&named]));
		}
		self.line(format!("\nnamespace {ns} {{\n"));
		let home = |h: &crate::ir::Home| h.krate == krate;

		for (i, e) in api.enums.iter().enumerate().filter(|(_, e)| e.plain() && home(&e.home)) {
			let name = self.name(&abi.enumeration(i));
			let variants: Vec<String> = (e.variants.iter())
				.zip(self.values(i))
				.map(|(v, value)| format!("\t{value} = {},", v.discriminant))
				.collect();
			self.line(format!(
				"{}enum class{} {name} {{\n{}\n}};\n",
				docs(&e.docs, ""),
				suffixed(e.deprecated.as_deref()),
				variants.join("\n")
			));
		}

		let constants: Vec<_> = api.constants.iter().filter(|c| home(&c.home)).collect();
		for constant in &constants {
			let ty = match constant.value {
				Literal::Bool(_) => "bool",
				Literal::Int(int, _) => cpp_int(int),
			};
			let name = self.name(&abi.constant(&constant.path));
			self.locked
				.insert(format!("const {}", constant.path.join("::")), name.clone());
			let declared = format!(
				"{}{}inline constexpr {ty} {name} = {};",
				docs(&constant.docs, ""),
				prefixed(constant.deprecated.as_deref()),
				abi.constant(&constant.path)
			);
			// Where the C header defines it.
			match rust2_c::header::gate(abi, constant.on) {
				rust2_c::gate::Gate::If(condition) => self.line(format!("#if {condition}\n{declared}\n#endif")),
				_ => self.line(declared),
			}
		}
		if !constants.is_empty() {
			self.line("");
		}

		for i in (0..api.objects.len()).filter(|&i| home(&api.objects[i].home)) {
			self.object(i);
		}
		for i in (0..api.callbacks.len()).filter(|&i| home(&api.callbacks[i].home)) {
			self.callback(i);
		}

		// Value types, each after the values it holds.
		for i in (0..api.records.len()).filter(|&i| home(&api.records[i].home)) {
			self.value(&Type::Record(i));
		}
		for (i, e) in api.enums.iter().enumerate().filter(|(_, e)| home(&e.home)) {
			match e.plain() {
				true => self.enumeration(i),
				false => self.value(&Type::Enum(i)),
			}
		}

		self.conversions();
		self.owners();
		for (function, owner) in &self.functions() {
			if home(&function.home) {
				self.future(function, owner.as_ref());
			}
		}

		let defs = std::mem::take(&mut self.defs);
		self.out.push_str(&defs);
		// The methods of another crate's types that belong here, as an instance naming this
		// crate's types does: declared in their class, defined here.
		for (i, object) in api.objects.iter().enumerate().filter(|(_, o)| !home(&o.home)) {
			let owner = Ty::Handle {
				name: abi.object(i),
				constant: false,
			};
			let taken = self.object_taken(i);
			let names = self.methods(&object.methods, &owner, &taken);
			for (method, name) in object.methods.iter().zip(&names).filter(|(m, _)| home(&m.home)) {
				self.function(method, Some(&owner), Some(Member { name, taken: &taken }));
			}
		}
		for (i, record) in api.records.iter().enumerate().filter(|(_, r)| !home(&r.home)) {
			let owner = Ty::Struct(abi.record(i));
			let (_, taken) = self.fields(i);
			let names = self.methods(&record.methods, &owner, &taken);
			for (method, name) in record.methods.iter().zip(&names).filter(|(m, _)| home(&m.home)) {
				self.function(method, Some(&owner), Some(Member { name, taken: &taken }));
			}
		}
		for (i, e) in api.enums.iter().enumerate().filter(|(_, e)| !home(&e.home)) {
			let owner = abi.ty(&Type::Enum(i));
			for method in e.methods.iter().filter(|m| home(&m.home)) {
				self.function(method, Some(&owner), None);
			}
		}
		for function in api.functions.iter().filter(|f| home(&f.home)) {
			self.function(function, None, None);
		}
		let defs = std::mem::take(&mut self.defs);
		self.out.push_str(&defs);
		self.line(format!("}} // namespace {ns}\n"));
		let hashes = std::mem::take(&mut self.hashes);
		self.out.push_str(&hashes);
		if let Some(proxies) = self.proxies.remove(krate) {
			self.line(format!(
				"\nnamespace rs::detail {{\n\n{}\n\n}} // namespace rs::detail\n",
				proxies.join("\n\n")
			));
		}
		self.line(format!("#endif // {guard}"));
		std::mem::take(&mut self.out)
	}

	/// The other crates whose types what belongs to `krate` names, each before it in
	/// dependency order, as [`crate::ir::Home`] places an instance.
	fn includes(&mut self, krate: &str) -> BTreeSet<String> {
		let api = self.abi.api;
		let mut tys: Vec<&Type> = self
			.abi
			.values
			.values()
			.filter(|ty| self.value_home(ty) == krate)
			.collect();
		let mut owners: Vec<Type> = Vec::new();
		for (i, r) in api.records.iter().enumerate() {
			if r.home.krate == krate {
				tys.extend(r.fields.iter().map(|f| &f.ty));
			}
			if r.methods.iter().any(|m| m.home.krate == krate) {
				owners.push(Type::Record(i));
			}
		}
		for (i, e) in api.enums.iter().enumerate() {
			if e.home.krate == krate {
				tys.extend(e.variants.iter().flat_map(|v| &v.fields).map(|f| &f.ty));
			}
			if e.methods.iter().any(|m| m.home.krate == krate) {
				owners.push(Type::Enum(i));
			}
		}
		for (i, o) in api.objects.iter().enumerate() {
			if o.methods.iter().any(|m| m.home.krate == krate) {
				owners.push(Type::Object(i));
			}
		}
		let methods = (api.records.iter().flat_map(|r| &r.methods))
			.chain(api.enums.iter().flat_map(|e| &e.methods))
			.chain(api.objects.iter().flat_map(|o| &o.methods))
			.chain(&api.functions)
			.filter(|f| f.home.krate == krate);
		let callbacks = (api.callbacks.iter())
			.filter(|c| c.home.krate == krate)
			.flat_map(|c| &c.methods);
		for function in methods.chain(callbacks) {
			tys.extend(function.params.iter().map(|p| &p.ty));
			tys.push(&function.ok);
			tys.extend(&function.err);
		}
		let rank = |k: &str| api.crates.iter().position(|c| c == k);
		let mut named = BTreeSet::new();
		for ty in tys.into_iter().chain(&owners) {
			crate::ir::each(ty, &mut |ty| {
				let home = match ty {
					Type::Record(i) => &api.records[*i].home,
					Type::Enum(i) => &api.enums[*i].home,
					Type::Object(i) => &api.objects[*i].home,
					Type::Callback(i, _) => &api.callbacks[*i].home,
					_ => return,
				};
				if home.krate != krate {
					named.insert(home.krate.clone());
				}
			});
		}
		for later in named.iter().filter(|k| rank(k) > rank(krate)) {
			self.errors.push(format!(
				"the crate {krate} names the types of {later}, a crate after it, which rust2-ffi should place with them"
			));
		}
		named
	}

	/// Every exported function, with the C type of its owner if a method.
	fn functions(&self) -> Vec<(&'a Function, Option<Ty>)> {
		let abi = self.abi;
		let api = abi.api;
		let mut functions = Vec::new();
		for (i, record) in api.records.iter().enumerate() {
			let owner = Ty::Struct(abi.record(i));
			functions.extend(record.methods.iter().map(|m| (m, Some(owner.clone()))));
		}
		for (i, e) in api.enums.iter().enumerate() {
			let owner = abi.ty(&Type::Enum(i));
			functions.extend(e.methods.iter().map(|m| (m, Some(owner.clone()))));
		}
		for (i, object) in api.objects.iter().enumerate() {
			let owner = Ty::Handle {
				name: abi.object(i),
				constant: false,
			};
			functions.extend(object.methods.iter().map(|m| (m, Some(owner.clone()))));
		}
		functions.extend(api.functions.iter().map(|f| (f, None)));
		functions
	}

	/// The member names of `methods`, of the type `owner`, independent of C linkage,
	/// kept apart from `taken` and each other as [`named`] keeps them.
	fn methods(&self, methods: &[Function], owner: &Ty, taken: &[String]) -> Vec<String> {
		let bare: Vec<String> = methods
			.iter()
			.map(|m| {
				let export = self.abi.export(m, Some(owner));
				rust2_c::abi::owner_method_name(Some(owner), &export.named)
					.expect("a method starts with its owner")
					.to_owned()
			})
			.collect();
		named(&bare, |n| taken.iter().any(|t| t == n))
	}

	/// The record `i`'s field names, kept apart from the members its traits export; and every
	/// name its methods keep apart from: those, its class's, its traits' as an object's would
	/// be, as they always have, and an opaque value's bytes `c_`.
	fn fields(&self, i: usize) -> (Vec<String>, Vec<String>) {
		let record = &self.abi.api.records[i];
		let name = self.name(&self.abi.record(i));
		let made = Self::made(record.traits, &name);
		// A record's traits give it no `clone` or `hash`, which only an object's give.
		let emitted = Traits {
			clone: false,
			hash: false,
			..record.traits
		};
		let rust: Vec<String> = record.fields.iter().map(|f| f.name.clone()).collect();
		let members = Self::made(emitted, &name);
		let fields = named(&rust, |n| members.iter().any(|t| t == n));
		let mut taken = fields.clone();
		taken.extend(made);
		taken.push(name);
		if record.opaque.is_some() {
			taken.push("c_".to_string());
		}
		(fields, taken)
	}

	/// The names the methods of the object `i` keep apart from: its traits' members, its
	/// class's, and its handle `raw_`.
	fn object_taken(&self, i: usize) -> Vec<String> {
		let name = self.name(&self.abi.object(i));
		let mut taken = Self::made(self.abi.api.objects[i].traits, &name);
		taken.push(name);
		taken.push("raw_".to_string());
		taken.extend(["lend_ref_", "lend_mut_", "reborrow_", "clone_ref_"].map(str::to_string));
		taken
	}

	/// The values of the plain enum `i`, each its variant's name in snake case.
	fn values(&self, i: usize) -> Vec<String> {
		let rust: Vec<String> = (self.abi.api.enums[i].variants.iter())
			.map(|v| abi::snake(&v.name))
			.collect();
		named(&rust, |_| false)
	}

	/// The members `traits` exports on the class `class`, which a method's name keeps apart
	/// from: an inherent `default`, which C renames `default_` beside the trait's, is
	/// otherwise the trait's `default_` too, as C++ escapes the keyword.
	fn made(traits: Traits, class: &str) -> Vec<String> {
		let names = [
			(traits.clone, "clone"),
			(traits.hash, "hash"),
			(traits.display, "to_string"),
			(traits.debug, "debug"),
			(traits.default, "default_"),
		];
		(names.into_iter())
			.filter(|(made, _)| *made)
			.map(|(_, bare)| apart(bare, class))
			.collect()
	}

	/// Check that no two members of `class`, the Rust type `rust`, share a name.
	fn distinct(&mut self, class: &str, rust: &str, members: &[String]) {
		let mut seen = BTreeSet::new();
		for member in members {
			if !seen.insert(member) {
				self.errors.push(format!(
					"two members of `{rust}` are both `{}::{class}::{member}` in C++, which rust2-ffi should keep apart",
					self.ns
				));
			}
		}
	}

	fn object(&mut self, i: usize) {
		let abi = self.abi;
		let object = &abi.api.objects[i];
		let c = abi.object(i);
		let c_ = rust2_c::abi::stem(&c);
		let name = self.name(&c);
		let t = object.traits;
		let text = format!("{}\n\n{}", abi.api.rust(&object.path, &object.args), object.docs);
		let d = self.d();
		// Copies share a handle only where no call tells that apart from a clone, but by an
		// `Arc`'s or `Rc`'s count, which counts one for every copy.
		let handle = match object.shared {
			true => {
				let status = self.status(&format!("{name}::{name}"));
				self.line(format!(
					"namespace detail {{\n\ninline ::{c} *{c_}_clone(const ::{c} *raw) noexcept {{\n\treturn ::{c_}_clone(raw{status});\n}}\n\n}} // namespace detail\n"
				));
				format!("{d}::shared<::{c}, &::{c_}_free, &{d}::{c_}_clone, &::{c_}_borrowed>")
			}
			false => format!("{d}::unique<::{c}, &::{c_}_free>"),
		};
		let mut body = vec![
			format!("\t{handle} raw_;\n"),
			format!("\texplicit {name}(decltype(raw_) raw) noexcept : raw_(::std::move(raw)) {{}}\n"),
			format!("\tfriend struct {d}::access;\n"),
			"public:".to_string(),
			// A move leaves the source consumed, which Clang's `-Wconsumed` then refuses to call.
			format!("\tRUST2_FFI_UNCONSUMED {name}({name} &&other RUST2_FFI_MOVED_FROM) noexcept = default;"),
			format!("\t{name} &operator=({name} &&other) noexcept = default;"),
		];
		if abi.refable(i) {
			let p = &abi.prefix;
			let status = self.status(&name);
			body.insert(0,format!("\tfriend class ::rs::ref<{name}>;\n\tfriend class ::rs::ref_mut<{name}>;\n\t::std_ref lend_ref_() const {{ return ::{c_}_lend_ref(::{c_}_as_ref(raw_.get()).raw{status}); }}\n\t::std_ref lend_mut_() {{ return ::{c_}_lend_mut(::{c_}_as_mut(raw_.get()).shared.raw{status}); }}\n\tstatic ::std_ref reborrow_(::std_ref r) {{ return ::{p}_reborrow(r{status}); }}"));
			if t.clone {
				body.insert(0,format!("\tstatic {name} clone_ref_(::std_ref r) {{ return {d}::access::wrap<{name}>(::{c_}_clone_ref(::{c_}_ref{{r}}{status})); }}"));
			}
		}
		if object.shared {
			body.push(format!("\tRUST2_FFI_UNCONSUMED {name}(const {name} &other) = default;"));
			body.push(format!("\t{name} &operator=(const {name} &other) = default;"));
		}
		let mut members = Vec::new();
		if t.clone && !object.shared {
			let clone = apart("clone", &name);
			rust2_c::keys::trait_member(&mut self.locked, &object.shown, "Clone", &clone);
			body.push(format!(
				"\t/// Rust's `Clone`, a value of its own: copies sharing one value could be told apart\n\t/// from clones, so it does not copy.\n\tRUST2_FFI_CALLABLE {name} {clone}() const;"
			));
			let status = self.status(&format!("{name}::{clone}"));
			self.def(format!(
				"inline {name} {name}::{clone}() const {{\n\treturn {d}::access::wrap<{name}>(::{c_}_clone(raw_.get(){status}));\n}}\n"
			));
			members.push(clone);
		}
		if t.eq {
			let (a, b) = self.operands();
			let status = self.status(&format!("{name}::operator=="));
			body.push(format!(
				"\tfriend bool operator==(const {name} &{a}, const {name} &{b}) {{\n\t\treturn ::{c_}_eq({a}.raw_.get(), {b}.raw_.get(){status});\n\t}}\n\tfriend bool operator!=(const {name} &{a}, const {name} &{b}) {{\n\t\treturn !({a} == {b});\n\t}}"
			));
		}
		if t.ord != Order::None {
			let (a, b) = self.operands();
			let status = self.status(&format!("{name}::operator<=>"));
			let ops = self.orders(t.ord, &format!("const {name} &{a}, const {name} &{b}"), &|suffix| {
				(
					String::new(),
					format!("::{c_}_{suffix}({d}::access::raw({a}), {d}::access::raw({b}){status})"),
				)
			});
			for op in ops {
				body.push(format!(
					"\tfriend {} {{\n\t{}\n\t}}",
					op.head,
					op.body.trim_end().replace('\n', "\n\t")
				));
			}
		}
		if t.hash {
			let hash = apart("hash", &name);
			rust2_c::keys::trait_member(&mut self.locked, &object.shown, "Hash", &hash);
			body.push(format!(
				"\t/// Rust's `Hash`, agreeing with `==`, as `std::hash` hashes it.\n\tRUST2_FFI_CALLABLE ::std::uint64_t {hash}() const;"
			));
			let status = self.status(&format!("{name}::{hash}"));
			self.def(format!(
				"inline ::std::uint64_t {name}::{hash}() const {{\n\treturn ::{c_}_hash(raw_.get(){status});\n}}\n"
			));
			members.push(hash.clone());
			let q = format!("::{}::{name}", self.ns);
			self.hashes.push_str(&format!(
				"namespace std {{\ntemplate <>\nstruct hash<{q}> {{\n\tsize_t operator()(const {q} &value) const noexcept {{\n\t\treturn static_cast<size_t>(value.{hash}());\n\t}}\n}};\n}} // namespace std\n\n"
			));
		}
		self.traits(&object.shown, &c, t, None, &mut body, &mut members);
		let owner = Ty::Handle {
			name: c.clone(),
			constant: false,
		};
		let taken = self.object_taken(i);
		for (method, name) in object.methods.iter().zip(self.methods(&object.methods, &owner, &taken)) {
			let (decl, member) = self.function(
				method,
				Some(&owner),
				Some(Member {
					name: &name,
					taken: &taken,
				}),
			);
			body.push(decl);
			members.push(member);
		}
		self.distinct(&name, &abi.api.rust(&object.path, &object.args), &members);
		self.line(format!(
			"{}class{} RUST2_FFI_CONSUMABLE {name} {{\n{}\n}};\n",
			docs(text.trim(), ""),
			suffixed(object.deprecated.as_deref()),
			body.join("\n")
		));
		if abi.refable(i) {
			self.proxies(abi::Lent::Object(i));
		}
	}

	/// Proxies use the same method bodies as owners, with a checked receiver.
	fn proxies(&mut self, lent: abi::Lent) {
		let abi = self.abi;
		let name = self.referent(&lent);
		let mut shared = Vec::new();
		let mut mutable = Vec::new();
		let (ty, methods, taken) = match &lent {
			abi::Lent::Object(i) => {
				let object = &abi.api.objects[*i];
				let c = abi.object(*i);
				let stem = abi::stem(&c);
				for (enabled, method) in [(object.traits.display, "to_string"), (object.traits.debug, "debug")] {
					if enabled {
						let member = apart(method, &self.name(&c));
						let status = self.status(&format!("{}::{member}", self.name(&c)));
						let text = format!(
							"::rs::str {member}() const {{ return ::rs::detail::access::adopt<::rs::str>(::{stem}_{method}_ref(::{stem}_ref{{raw_}}{status})); }}"
						);
						shared.push(text);
					}
				}
				(Type::Object(*i), &object.methods, self.object_taken(*i))
			}
			abi::Lent::Value(Type::Record(i)) => (Type::Record(*i), &abi.api.records[*i].methods, self.fields(*i).1),
			abi::Lent::Value(Type::Enum(i)) => (Type::Enum(*i), &abi.api.enums[*i].methods, Vec::new()),
			_ => return,
		};
		let owner = abi.ty(&ty);
		for (method, member) in methods.iter().zip(self.methods(methods, &owner, &taken)) {
			let Some(twin) = abi.twin(method, Some(&owner)) else {
				continue;
			};
			if twin.receiver.is_none() {
				continue;
			}
			let (text, _) = self.call(
				method,
				Some(&owner),
				Some(Member {
					name: &member,
					taken: &taken,
				}),
				Some(&name),
			);
			match method.receiver {
				Some(Receiver::Ref) => shared.push(text),
				Some(Receiver::Mut) => mutable.push(text),
				_ => {}
			}
		}
		if shared.is_empty() && mutable.is_empty() {
			return;
		}
		let methods = |lines: Vec<String>| {
			lines
				.into_iter()
				.map(|m| format!("\n\t{}", m.replace('\n', "\n\t")))
				.collect::<String>()
		};
		let shared = methods(shared);
		let mutable = methods(mutable);
		self.proxies.entry(self.krate.clone()).or_default().push(format!(
			r#"template <> struct ref_proxy<{name}> {{
protected:
	::std_ref raw_;
public:
	explicit ref_proxy(::std_ref raw) noexcept : raw_(raw) {{}}
	const ref_proxy *operator->() const noexcept {{ return this; }}{shared}
}};

template <> struct ref_mut_proxy<{name}> : ref_proxy<{name}> {{
	using ref_proxy<{name}>::ref_proxy;
	ref_mut_proxy *operator->() noexcept {{ return this; }}{mutable}
}};"#
		));
	}

	/// The members a type's std traits export beyond its operators: an object's, which
	/// holds a handle, or a record's, of type `value`, which is lowered. Each is recorded as
	/// a member of the type at `shown`.
	fn traits(
		&mut self,
		shown: &[String],
		c: &str,
		t: Traits,
		value: Option<&Type>,
		body: &mut Vec<String>,
		members: &mut Vec<String>,
	) {
		let c_ = rust2_c::abi::stem(c);
		let name = &self.name(c);
		let ns = self.ns.clone();
		let d = self.d();
		// Each names the call by its member.
		let status = |g: &Self, member: &str| match value {
			None => g.status(&format!("{name}::{member}")),
			Some(ty) => g.value_status(ty, &format!("{name}::{member}")),
		};
		let object = value.is_none();
		let callable = match object {
			true => "RUST2_FFI_CALLABLE ",
			false => "",
		};
		let (this, lower) = match value {
			None => ("raw_.get()", String::new()),
			Some(ty) => (
				"&c_self_",
				format!("{}\tauto c_self_ = {};\n", self.scope([ty]), self.lower(ty, "*this")),
			),
		};
		if t.display {
			let member = apart("to_string", name);
			rust2_c::keys::trait_member(&mut self.locked, shown, "Display", &member);
			body.push(format!("\t{callable}::{ns}::str {member}() const;"));
			let status = status(self, &member);
			self.def(format!(
				"inline ::{ns}::str {name}::{member}() const {{\n{lower}\treturn {d}::access::adopt<::{ns}::str>(::{c_}_to_string({this}{status}));\n}}\n"
			));
			members.push(member);
		}
		if t.debug {
			let member = apart("debug", name);
			rust2_c::keys::trait_member(&mut self.locked, shown, "Debug", &member);
			body.push(format!("\t{callable}::{ns}::str {member}() const;"));
			let status = status(self, &member);
			self.def(format!(
				"inline ::{ns}::str {name}::{member}() const {{\n{lower}\treturn {d}::access::adopt<::{ns}::str>(::{c_}_debug({this}{status}));\n}}\n"
			));
			members.push(member);
		}
		if t.default {
			let member = apart("default_", name);
			rust2_c::keys::trait_member(&mut self.locked, shown, "Default", &member);
			body.push(format!("\tstatic {name} {member}();"));
			members.push(member.clone());
			let make = match object {
				true => format!("{d}::access::wrap<{name}>(c_ret_)"),
				false => format!("{d}::lift(c_ret_)"),
			};
			self.def(format!(
				"inline {name} {name}::{member}() {{\n\tauto c_ret_ = ::{c_}_default();\n\treturn {make};\n}}\n"
			));
		}
	}

	fn callback(&mut self, i: usize) {
		let abi = self.abi;
		let callback = &abi.api.callbacks[i];
		let c = abi.callback(i);
		let c_ = rust2_c::abi::stem(&c);
		let name = self.name(&c);
		let text = format!(
			"{}: implemented in C++. Rust deletes it once it drops the implementation, and may\ncall its methods from any thread.\n\n{}",
			callback.path.join("::"),
			callback.docs
		);
		let mut body = vec!["public:".to_string(), format!("\tvirtual ~{name}() = default;")];
		let mut members = Vec::new();
		let mut trampolines = vec![format!(
			"\t\tstatic void free(void *data) noexcept {{\n\t\t\tdelete static_cast<::{}::{name} *>(data);\n\t\t}}",
			self.ns
		)];
		let mut table = vec!["&t::free".to_string()];
		let rust: Vec<String> = callback.methods.iter().map(|m| m.name().to_string()).collect();
		let names = named(&rust, |n| n == name);
		for (n, (method, member)) in callback.methods.iter().zip(names).enumerate() {
			rust2_c::keys::function(&mut self.locked, method, &member);
			members.push(member.clone());
			let constant = match method.receiver {
				Some(Receiver::Mut) => "",
				_ => " const",
			};
			let rust: Vec<String> = method.params.iter().map(|p| p.name.clone()).collect();
			let params: Vec<String> = (method.params.iter())
				.zip(named(&rust, |_| false))
				.map(|(p, param)| declare(&self.lent(&p.ty), &param))
				.collect();
			body.push(format!(
				"{}\t{}virtual {} {member}({}){constant} = 0;",
				docs(&self.function_docs(method, doc::sections(&method.docs).body), "\t"),
				prefixed(method.deprecated.as_deref()),
				self.owned(&method.ok),
				params.join(", ")
			));
			let c_params: Vec<String> = std::iter::once("void *data".to_string())
				.chain(
					method
						.params
						.iter()
						.enumerate()
						.map(|(k, p)| decl(abi, &abi.ty(&p.ty), &format!("p{k}"))),
				)
				.collect();
			let args: Vec<String> = method
				.params
				.iter()
				.enumerate()
				.map(|(k, p)| self.lift_lent(&p.ty, &format!("p{k}")))
				.collect();
			let call = format!(
				"static_cast<::{}::{name}{constant} *>(data)->{member}({})",
				self.ns,
				args.join(", ")
			);
			let ret = match &method.ok {
				Type::Unit => format!("{call};"),
				ok => format!("return {};", self.lower(ok, &call)),
			};
			trampolines.push(format!(
				"\t\tstatic {} m{n}({}) noexcept {{\n\t\t\t{ret}\n\t\t}}",
				decl(abi, &abi.ty(&method.ok), ""),
				c_params.join(", ")
			));
			table.push(format!("&t::m{n}"));
		}
		self.distinct(&name, &callback.path.join("::"), &members);
		self.line(format!(
			"{}class{} {name} {{\n{}\n}};\n",
			docs(text.trim(), ""),
			suffixed(callback.deprecated.as_deref()),
			body.join("\n")
		));
		self.def(format!(
			"namespace detail {{\n\ninline ::{c} lower(::std::unique_ptr<::{ns}::{name}> impl) {{\n\tif (!impl) {{\n\t\t::rs::detail::fail(\"{c}: a null implementation\");\n\t}}\n\tstruct t {{\n{}\n\t}};\n\tstatic const ::{c_}_vtable vtable = {{{}}};\n\treturn ::{c}{{&vtable, impl.release()}};\n}}\n\n}} // namespace detail\n",
			trampolines.join("\n"),
			table.join(", "),
			ns = self.ns,
		));
	}

	/// A record's struct or a data enum's payloads, after the values they hold.
	fn value(&mut self, ty: &Type) {
		let abi = self.abi;
		let c = match ty {
			Type::Record(i) => abi.record(*i),
			Type::Enum(i) if !abi.api.enums[*i].plain() => abi.enumeration(*i),
			Type::Option(inner) | Type::Box(inner) | Type::Ref(_, inner) | Type::List(_, inner) | Type::Arc(inner) => {
				return self.value(inner);
			}
			Type::Result(ok, err) => {
				self.value(ok);
				self.value(err);
				return;
			}
			Type::Tuple(elements) => {
				for element in elements {
					self.value(element);
				}
				return;
			}
			_ => return,
		};
		let c_ = rust2_c::abi::stem(&c);
		// Another crate's, which its header defines.
		let home = match ty {
			Type::Record(i) => &abi.api.records[*i].home,
			Type::Enum(i) => &abi.api.enums[*i].home,
			_ => unreachable!(),
		};
		if home.krate != self.krate || !self.defined.insert(c.clone()) {
			return;
		}
		match ty {
			Type::Record(i) => {
				let record = &abi.api.records[*i];
				for field in &record.fields {
					self.value(&field.ty);
				}
				let name = self.name(&c);
				let (fields, taken) = self.fields(*i);
				let mut body: Vec<String> = record
					.fields
					.iter()
					.zip(&fields)
					.map(|(f, field)| {
						format!(
							"{}\t{}{} {field}{};",
							docs(&f.docs, "\t"),
							prefixed(f.deprecated.as_deref()),
							self.owned(&f.ty),
							init(&f.ty)
						)
					})
					.collect();
				body.push(String::new());
				let mut members = fields.clone();
				let t = record.traits;
				if t.eq {
					// Friends, whose arguments, unlike a member's, shadow no field of any name.
					let (a, b) = self.operands();
					body.push(format!(
						"\tfriend bool operator==(const {name} &{a}, const {name} &{b});\n\tfriend bool operator!=(const {name} &{a}, const {name} &{b}) {{\n\t\treturn !({a} == {b});\n\t}}"
					));
					self.def(format!(
						"inline bool operator==(const {name} &{a}, const {name} &{b}) {{\n{}\tauto c_a_ = {};\n\tauto c_b_ = {};\n\treturn ::{c_}_eq(&c_a_, &c_b_{});\n}}\n",
						self.scope([ty]),
						self.lower(ty, &a),
						self.lower(ty, &b),
						self.value_status(ty, &format!("{name}::operator==")),
					));
				}
				if t.ord != Order::None {
					let (a, b) = self.operands();
					let (scope, status) = (self.scope([ty]), self.value_status(ty, &format!("{name}::operator<=>")));
					let (lower_a, lower_b) = (self.lower(ty, &a), self.lower(ty, &b));
					let ops = self.orders(t.ord, &format!("const {name} &{a}, const {name} &{b}"), &|suffix| {
						(
							format!("{scope}\tauto c_a_ = {lower_a};\n\tauto c_b_ = {lower_b};\n"),
							format!("::{c_}_{suffix}(&c_a_, &c_b_{status})"),
						)
					});
					for op in ops {
						body.push(format!("\tfriend {};", op.head));
						self.def(format!("{}\n", op.define("inline ")));
					}
				}
				self.traits(&record.shown, &c, t, Some(ty), &mut body, &mut members);
				let owner = Ty::Struct(c.clone());
				// An opaque value's bytes are its private member `c_`.
				if record.opaque.is_some() {
					members.push("c_".to_string());
				}
				for (method, name) in record.methods.iter().zip(self.methods(&record.methods, &owner, &taken)) {
					let member = Member {
						name: &name,
						taken: &taken,
					};
					let (decl, member) = self.function(method, Some(&owner), Some(member));
					body.push(decl);
					members.push(member);
				}
				self.distinct(&name, &abi.api.rust(&record.path, &record.args), &members);
				while body.last().is_some_and(String::is_empty) {
					body.pop();
				}
				match record.opaque {
					// Its bytes, which only Rust makes or reads: C++ copies them, but makes
					// none, as it has no public constructor.
					Some(_) => {
						let text = format!(
							"{}\n\nIts bytes, which only Rust makes or reads: copy it, but never make one.",
							record.docs
						);
						self.line(format!(
							"{}class{} {name} {{\npublic:\n{}\n\nprivate:\n\tfriend struct {d}::access;\n\n\texplicit {name}(const ::{c} &c) noexcept : c_(c) {{}}\n\n\t::{c} c_;\n}};\n",
							docs(text.trim(), ""),
							suffixed(record.deprecated.as_deref()),
							body.join("\n"),
							d = self.d()
						));
					}
					None => self.line(format!(
						"{}struct{} {name} {{\n{}\n}};\n",
						docs(&record.docs, ""),
						suffixed(record.deprecated.as_deref()),
						body.join("\n")
					)),
				}
			}
			Type::Enum(i) => {
				let e = &abi.api.enums[*i];
				for variant in &e.variants {
					for field in &variant.fields {
						self.value(&field.ty);
					}
				}
				for variant in &e.variants {
					let payload = self.name(&abi::payload(&c, &variant.name));
					rust2_c::keys::variant(&mut self.locked, &e.shown, &variant.name, &payload);
					let fields: Vec<String> = (variant.fields.iter())
						.zip(field_names(&variant.fields))
						.map(|(f, field)| format!("\t{} {field}{};", self.owned(&f.ty), init(&f.ty)))
						.collect();
					self.line(format!("struct {payload} {{\n{}\n}};\n", fields.join("\n")).replace("{\n\n}", "{}"));
				}
				self.enumeration(*i);
			}
			_ => unreachable!(),
		}
	}

	/// An enum's methods and std traits, as free functions taking it first: C++ enums
	/// hold no members.
	fn enumeration(&mut self, i: usize) {
		let abi = self.abi;
		let e = &abi.api.enums[i];
		let c = abi.enumeration(i);
		let c_ = rust2_c::abi::stem(&c);
		let name = self.name(&c);
		let ns = self.ns.clone();
		let ty = Type::Enum(i);
		let param = self.param(&ty);
		let lifted = self.lift(&ty, "c_ret_");
		let (a, b) = self.operands();
		let lower = |e: &str| self.lower(&ty, e);
		let (lower_a, lower_b, this) = (lower(&a), lower(&b), lower("self"));
		let scope = self.scope([&ty]);
		let t = e.traits;
		if t.eq {
			let (a_, b_) = (declare(&param, &a), declare(&param, &b));
			let status = self.value_status(&ty, &format!("{name}::operator=="));
			self.def(format!(
				"inline bool operator==({a_}, {b_}) {{\n{scope}\tauto c_a_ = {lower_a};\n\tauto c_b_ = {lower_b};\n\treturn ::{c_}_eq(&c_a_, &c_b_{status});\n}}\n\ninline bool operator!=({a_}, {b_}) {{\n\treturn !({a} == {b});\n}}\n"
			));
		}
		if t.ord != Order::None {
			let (a_, b_) = (declare(&param, &a), declare(&param, &b));
			let status = self.value_status(&ty, &format!("{name}::operator<=>"));
			let ops = self.orders(t.ord, &format!("{a_}, {b_}"), &|suffix| {
				(
					format!("{scope}\tauto c_a_ = {lower_a};\n\tauto c_b_ = {lower_b};\n"),
					format!("::{c_}_{suffix}(&c_a_, &c_b_{status})"),
				)
			});
			for op in ops {
				self.def(format!("{}\n", op.define("inline ")));
			}
		}
		for (on, key, trait_name) in [(t.display, "Display", "to_string"), (t.debug, "Debug", "debug")] {
			if on {
				let helper = self.name(&format!("{c_}_{trait_name}"));
				rust2_c::keys::trait_member(&mut self.locked, &e.shown, key, &helper);
				let status = self.value_status(&ty, &helper);
				self.def(format!(
					"inline ::{ns}::str {helper}({}) {{\n{scope}\tauto c_self_ = {this};\n\treturn {d}::access::adopt<::{ns}::str>(::{c_}_{trait_name}(&c_self_{status}));\n}}\n",
					declare(&param, "self"),
					d = self.d()
				));
			}
		}
		if t.default {
			let helper = self.name(&format!("{c_}_default"));
			rust2_c::keys::trait_member(&mut self.locked, &e.shown, "Default", &helper);
			self.def(format!(
				"inline {name} {helper}() {{\n\tauto c_ret_ = ::{c_}_default();\n\treturn {lifted};\n}}\n"
			));
		}
		let owner = abi.ty(&ty);
		for method in &e.methods {
			self.function(method, Some(&owner), None);
		}
	}

	/// Each record's and data enum's conversions to and from C.
	fn conversions(&mut self) {
		let abi = self.abi;
		let api = abi.api;
		let ns = self.ns.clone();
		let home = |h: &crate::ir::Home| h.krate == self.krate;
		let records: Vec<usize> = (0..api.records.len()).filter(|&i| home(&api.records[i].home)).collect();
		let enums: Vec<usize> = (0..api.enums.len())
			.filter(|&i| !api.enums[i].plain() && home(&api.enums[i].home))
			.collect();
		let callbacks: Vec<usize> = (0..api.callbacks.len())
			.filter(|&i| home(&api.callbacks[i].home))
			.collect();
		if records.is_empty() && enums.is_empty() && callbacks.is_empty() {
			return;
		}
		self.line("namespace detail {\n");
		for &i in &records {
			let c = abi.record(i);
			let name = self.name(&c);
			let arena = self.arena_param(&Type::Record(i));
			self.line(format!("inline ::{c} lower(const ::{ns}::{name} &v{arena});"));
			self.line(format!("inline ::{ns}::{name} lift(const ::{c} &c);"));
		}
		for &i in &enums {
			let c = abi.enumeration(i);
			let name = self.name(&c);
			let arena = self.arena_param(&Type::Enum(i));
			self.line(format!("inline ::{c} lower(const ::{ns}::{name} &v{arena});"));
			self.line(format!("inline ::{ns}::{name} lift(const ::{c} &c);"));
		}
		for &i in &callbacks {
			let c = abi.callback(i);
			let name = self.name(&c);
			self.line(format!("inline ::{c} lower(::std::unique_ptr<::{ns}::{name}> impl);"));
		}
		self.line("");
		for &i in &records {
			let record = &api.records[i];
			let c = abi.record(i);
			let name = self.name(&c);
			if record.opaque.is_some() {
				let d = self.d();
				self.line(format!(
					"inline ::{c} lower(const ::{ns}::{name} &v) {{\n\treturn {d}::access::bits(v);\n}}\n"
				));
				self.line(format!(
					"inline ::{ns}::{name} lift(const ::{c} &c) {{\n\treturn {d}::access::make<::{ns}::{name}>(c);\n}}\n"
				));
				continue;
			}
			let lowered: Vec<String> = (record.fields.iter())
				.zip(self.fields(i).0)
				.map(|(f, field)| self.lower(&f.ty, &format!("v.{field}")))
				.collect();
			let lifted: Vec<String> = record
				.fields
				.iter()
				.map(|f| self.lift(&f.ty, &format!("c.{}", abi::escape(&f.name))))
				.collect();
			let (v, cc) = match record.fields.is_empty() {
				true => ("", ""),
				false => (" &v", " &c"),
			};
			let arena = self.arena_param(&Type::Record(i));
			self.line(format!(
				"inline ::{c} lower(const ::{ns}::{name}{v}{arena}) {{\n\treturn ::{c}{{{}}};\n}}\n",
				lowered.join(", ")
			));
			self.line(format!(
				"inline ::{ns}::{name} lift(const ::{c}{cc}) {{\n\treturn ::{ns}::{name}{{{}}};\n}}\n",
				lifted.join(", ")
			));
		}
		for &i in &enums {
			let e = &api.enums[i];
			let c = abi.enumeration(i);
			let name = self.name(&c);
			let upper = c.to_uppercase();
			let mut lower = Vec::new();
			let mut lift = Vec::new();
			for (n, variant) in e.variants.iter().enumerate() {
				let tag = abi::join(&upper, &abi::snake(&variant.name).to_uppercase());
				let payload = self.name(&abi::payload(&c, &variant.name));
				let member = abi::variant_member(&variant.name);
				let mut set = vec![format!("c.tag = {tag};")];
				let mut fields = Vec::new();
				for (field, name) in variant.fields.iter().zip(field_names(&variant.fields)) {
					set.push(format!(
						"c.{member}.{} = {};",
						abi::escape(&field.name),
						self.lower(&field.ty, &format!("p.{name}"))
					));
					fields.push(self.lift(&field.ty, &format!("c.{member}.{}", abi::escape(&field.name))));
				}
				let bind = match variant.fields.is_empty() {
					true => String::new(),
					false => format!("const auto &p = *::std::get_if<{n}>(&v);\n\t\t"),
				};
				lower.push(format!(
					"\tcase {n}: {{\n\t\t{bind}{}\n\t\tbreak;\n\t}}",
					set.join("\n\t\t")
				));
				lift.push(format!(
					"\tcase {tag}:\n\t\treturn ::{ns}::{name}(::std::in_place_index<{n}>, ::{ns}::{payload}{{{}}});",
					fields.join(", ")
				));
			}
			let arena = self.arena_param(&Type::Enum(i));
			self.line(format!(
				"inline ::{c} lower(const ::{ns}::{name} &v{arena}) {{\n\t::{c} c{{}};\n\tswitch (v.index()) {{\n{}\n\t}}\n\treturn c;\n}}\n",
				lower.join("\n")
			));
			self.line(format!(
				"inline ::{ns}::{name} lift(const ::{c} &c) {{\n\tswitch (c.tag) {{\n{}\n\t}}\n\t::rs::detail::fail(\"{c}: an invalid tag\");\n}}\n",
				lift.join("\n")
			));
		}
		self.line("} // namespace detail\n");
	}

	/// Wrap a checked loan in the C type of this parameter or receiver.
	fn carrier(&self, ty: &Ty, lent: &abi::Lent, m: Mutability, raw: &str) -> String {
		let c = decl(self.abi, ty, "");
		let inner = match (lent, m) {
			(abi::Lent::Str, _) => format!("::std_bytes_ref{{{raw}}}"),
			(_, Mutability::Mut) => format!("::{}{{{raw}}}", decl(self.abi, &shared_ref_ty(self.abi, lent), "")),
			_ => raw.to_owned(),
		};
		format!("::{c}{{{inner}}}")
	}

	/// The type of a return slot, or its lifted expression when reading it.
	/// A tuple and its error can each name different lenders.
	fn slot(&self, ty: &Type, back: Option<&abi::Back>, expr: Option<&str>) -> String {
		let Some(back) = back else {
			return match expr {
				Some(e) => self.lift(&strip_refs(ty), e),
				None => self.owned(ty),
			};
		};
		let name = self.referent(&back.lent);
		let suffix = if back.m == Mutability::Mut { "_mut" } else { "" };
		let ty = format!("::rs::ref{suffix}<{name}>");
		let Some(e) = expr else {
			return if back.optional {
				format!("::std::optional<{ty}>")
			} else {
				ty
			};
		};
		let raw = match (&back.lent, back.m) {
			(abi::Lent::Str, Mutability::Not) => "bytes.raw",
			(abi::Lent::Str, Mutability::Mut) => "shared.bytes.raw",
			(_, Mutability::Mut) => "shared.raw",
			_ => "raw",
		};
		let value = format!("{}::access::borrow{suffix}<{name}>({e}.{raw})", self.d());
		if back.optional {
			format!("({e}.{raw}.ptr ? ::std::optional<{ty}>({value}) : ::std::nullopt)")
		} else {
			value
		}
	}

	fn success(&self, ok: &Type, backs: &[Option<abi::Back>], lift: bool) -> String {
		let back = |n| backs.get(n).and_then(Option::as_ref);
		match ok {
			Type::Tuple(elements) => {
				let parts = elements
					.iter()
					.enumerate()
					.map(|(n, ty)| self.slot(ty, back(n), lift.then_some(format!("c_out{n}_")).as_deref()))
					.collect::<Vec<_>>()
					.join(", ");
				if lift {
					format!("{}({parts})", self.success(ok, backs, false))
				} else {
					format!("::std::tuple<{parts}>")
				}
			}
			Type::Unit | Type::Payload if lift => String::new(),
			ty => self.slot(ty, back(0), lift.then_some("c_out_")),
		}
	}

	fn output(&self, function: &Function, backs: &[Option<abi::Back>]) -> String {
		let ok = self.success(&function.ok, backs, false);
		match &function.err {
			Some(err) => {
				let error = match backs.last().and_then(Option::as_ref) {
					Some(back) => self.slot(err, Some(back), None),
					None => self.error(err),
				};
				format!("::{}::result<{ok}, {error}>", self.ns)
			}
			None => ok,
		}
	}

	/// Declarations of the out values a C call writes through `outs`, and the C++ value they
	/// make, ok then error, for a result `output`.
	fn outs(
		&self,
		function: &Function,
		outs: &[(String, Ty)],
		output: &str,
		backs: &[Option<abi::Back>],
	) -> (Vec<String>, String, Option<String>) {
		let declared: Vec<String> = outs
			.iter()
			.map(|(name, ty)| {
				let Ty::Out(inner) = ty else {
					unreachable!("an out parameter is a pointer")
				};
				format!("{}{{}};", decl(self.abi, inner, &format!("c_{name}_")))
			})
			.collect();
		let ok = self.success(&function.ok, backs, true);
		let ok = match (function.err.is_some(), &function.ok) {
			// A payload unpacks into its result, which a `void` one passes nothing.
			(true, Type::Payload) => format!(
				"{}::unpack<{}>(c_out_, f->tag, [](auto &&...v_) {{ return {output}::ok(::std::forward<decltype(v_)>(v_)...); }})",
				self.d(),
				self.payload
			),
			(true, _) => format!("{output}::ok({ok})"),
			(false, _) => ok,
		};
		let err = function.err.as_ref().map(|err| match err {
			// No value, so C passes none: only the call's return says it failed.
			Type::Unit => format!("{output}::err(::{}::unit{{}})", self.ns),
			err => format!(
				"{output}::err({})",
				self.slot(err, backs.last().and_then(Option::as_ref), Some("c_err_"))
			),
		});
		(declared, ok, err)
	}

	/// `text`, a function's docs without its sections, then its `# Errors`, naming the
	/// error its `result` holds, and its `# Panics` as when it aborts.
	fn function_docs(&mut self, function: &Function, text: String) -> String {
		let sections = doc::sections(&function.docs);
		let mut text = text.trim().to_string();
		if let Some(errors) = &sections.errors {
			let what = match &function.err {
				Some(err) => format!("Its `result` holds a `{}` error: ", self.error(err)),
				None => String::new(),
			};
			text.push_str(&format!("\n\n# Errors\n\n{what}{errors}"));
		}
		if let Some(panics) = &sections.panics {
			text.push_str(&format!("\n\n# Aborts\n\n{panics}"));
		}
		text.trim().to_string()
	}

	/// What Doxygen links for `target`, if C++ has it.
	fn link(&self, target: doc::Target<'_>) -> Option<String> {
		let abi = self.abi;
		let ns = &self.ns;
		let owner = |owner: doc::Owner| match owner {
			doc::Owner::Record(i) => self.name(&abi.record(i)),
			doc::Owner::Enum(i) => self.name(&abi.enumeration(i)),
			doc::Owner::Object(i) => self.name(&abi.object(i)),
			doc::Owner::Callback(i) => self.name(&abi.callback(i)),
		};
		Some(match target {
			doc::Target::Record(i) => format!("{ns}::{}", owner(doc::Owner::Record(i))),
			doc::Target::Enum(i) => format!("{ns}::{}", owner(doc::Owner::Enum(i))),
			doc::Target::Object(i) => format!("{ns}::{}", owner(doc::Owner::Object(i))),
			doc::Target::Callback(i) => format!("{ns}::{}", owner(doc::Owner::Callback(i))),
			doc::Target::Variant(i, v) => {
				let e = &abi.api.enums[i];
				let variant = &e.variants[v].name;
				match e.plain() {
					true => format!("{ns}::{}::{}", owner(doc::Owner::Enum(i)), self.values(i)[v]),
					false => format!("{ns}::{}", self.name(&abi::payload(&abi.enumeration(i), variant))),
				}
			}
			doc::Target::Field(i, n) => format!("{ns}::{}::{}", owner(doc::Owner::Record(i)), self.fields(i).0[n]),
			doc::Target::Constant(c) => format!("{ns}::{}", self.locked.get(&format!("const {}", c.path.join("::")))?),
			doc::Target::Function(of, f) => {
				let member = self.locked.get(&rust2_c::keys::function_key(f))?;
				match of {
					// An enum's methods are free functions.
					Some(doc::Owner::Enum(_)) | None => format!("{ns}::{member}()"),
					Some(of) => format!("{ns}::{}::{member}()", owner(of)),
				}
			}
		})
	}

	/// `function`'s declaration in its class, and its member name, with its definition
	/// among the definitions; or as a free function if it has no class.
	fn function(&mut self, function: &Function, owner: Option<&Ty>, member: Option<Member<'_>>) -> (String, String) {
		self.call(function, owner, member, None)
	}

	fn call(
		&mut self,
		function: &Function,
		owner: Option<&Ty>,
		member: Option<Member<'_>>,
		proxy: Option<&str>,
	) -> (String, String) {
		let abi = self.abi;
		let export = abi.export(function, owner);
		let d = self.d();
		let owner_c = match owner {
			Some(Ty::Struct(n) | Ty::Enum(n) | Ty::Handle { name: n, .. }) => Some(n.clone()),
			_ => None,
		};
		let free = member.is_none();
		let (members, member) = match member {
			Some(Member { name, taken }) => (taken, name.to_string()),
			None => (&[][..], self.name(&export.call.name)),
		};
		if proxy.is_none() {
			rust2_c::keys::function(&mut self.locked, function, &member);
		}
		let twin = abi.twin(function, owner).and_then(|twin| {
			if proxy.is_none() && matches!(twin.receiver, Some(abi::Lent::Value(_))) {
				abi.native_receiver(function, owner.expect("a receiver"), &twin)
			} else {
				Some(twin)
			}
		});
		let export = twin.as_ref().map_or(&export, |t| &t.export);
		let backs = twin.as_ref().map_or(&[][..], |t| t.returns.as_slice());
		let loan = |n: usize| twin.as_ref().and_then(|t| t.params[n].as_ref());
		// Each input future whose payload the call returns, by its template parameter, which
		// each templated parameter takes in order: the first's output is what a returned
		// payload holds. An input whose payload Rust only drops produces any type of its own.
		let mut templated = 0;
		let mut inputs = Vec::new();
		for param in &function.params {
			match &param.ty {
				Type::PayloadFuture(true) => inputs.push(format!("F{templated}")),
				Type::PayloadFuture(false) => {}
				Type::Future | Type::ValueFuture(_) | Type::Closure(_) => {}
				Type::Ref(_, inner) if **inner == Type::Reader => {}
				_ => continue,
			}
			templated += 1;
		}
		let throws: Vec<String> = inputs.iter().map(|f| format!("{d}::payload_throws<{f}>")).collect();
		if let (Type::Payload, Some(first)) = (&function.ok, inputs.first()) {
			self.payload = format!("{d}::payload_t<{first}>");
		}
		let ret = match &export.future {
			Some(future) if function.ok == Type::Payload => {
				format!(
					"{}<{}, ({})>",
					self.q(&future.handle),
					self.payload,
					throws.join(" || ")
				)
			}
			Some(future) => self.q(&future.handle),
			None => self.output(function, backs),
		};
		let mut params: Vec<String> = Vec::new();
		let mut args: Vec<String> = Vec::new();
		let mut prelude = Vec::new();
		// What the call lowers, which may need an arena.
		let mut lowered: Vec<Type> = function
			.params
			.iter()
			.enumerate()
			.filter(|(n, _)| loan(*n).is_none() || abi.api.call_view(function, *n))
			.map(|(_, p)| p.ty.clone())
			.collect();
		let receiver = function.receiver.filter(|_| owner.is_some());
		let mut c_params = export.call.params.iter();
		if receiver.is_some() {
			let (_, ty) = c_params.next().expect("a method has its receiver");
			match (ty, free) {
				(Ty::Ref(c), _) => {
					let lent = twin
						.as_ref()
						.and_then(|t| t.receiver.as_ref())
						.expect("checked receiver");
					let m = if receiver == Some(Receiver::Mut) {
						Mutability::Mut
					} else {
						Mutability::Not
					};
					if proxy.is_some() {
						args.push(self.carrier(ty, lent, m, "raw_"));
					} else {
						let kind = if m == Mutability::Mut { "mut" } else { "ref" };
						let stem = c.strip_suffix(&format!("_{kind}")).unwrap();
						args.push(format!("::{stem}_as_{kind}(raw_.get())"));
					}
				}
				// Moved out of, as a handle taken by value is.
				(Ty::Handle { name, .. }, _) if receiver == Some(Receiver::Owned) && !copy(abi, name) => {
					args.push("raw_.own()".to_string())
				}
				(Ty::Handle { .. }, _) => args.push("raw_.get()".to_string()),
				(_, false) => {
					let ty = record(abi, owner_c.as_deref().expect("a member method has its record"));
					prelude.push(format!("auto c_self_ = {};", self.lower(&ty, "*this")));
					args.push("&c_self_".to_string());
					lowered.push(ty);
				}
				(_, true) => {
					let ty = enumeration(abi, owner_c.as_deref().expect("a free method has its enum"));
					// Written back through the caller's own for `&mut self`.
					let param = match receiver {
						Some(Receiver::Mut) => format!("{} &", self.owned(&ty)),
						_ => self.param(&ty),
					};
					params.push(declare(&param, "self"));
					prelude.push(format!("auto c_self_ = {};", self.lower(&ty, "self")));
					args.push("&c_self_".to_string());
					lowered.push(ty);
				}
			}
		}
		if lowered.iter().any(|ty| self.arena(ty)) {
			prelude.insert(0, format!("{d}::arena a_;"));
		}
		let mut templates = Vec::new();
		// Whether an argument takes Rust's bytes from its parameter, and the arguments that
		// may throw, by allocating.
		let mut taken = false;
		let mut throwing = Vec::new();
		// The allocations among them that Rust takes (a kept closure, a future), each by its
		// argument, its type, its `new`, and what passes the pointer, which a hoisted one holds
		// in a `unique_ptr` until the call, so a later throw frees it.
		let mut owned: Vec<(usize, String, String, Option<String>)> = Vec::new();
		let rust: Vec<String> = function.params.iter().map(|p| p.name.clone()).collect();
		let names = named(&rust, |name| {
			self.globals.contains(name) || members.iter().any(|n| n == name) || generated(name)
		});
		for (n, (param, name)) in function.params.iter().zip(&names).enumerate() {
			let (_, c_ty) = c_params.next().expect("each parameter has its C one");
			if let Some(lent) = loan(n) {
				let Type::Ref(m, inner) = &param.ty else { unreachable!() };
				let referent = self.referent(lent);
				if let Ty::View(c) = c_ty {
					let view = self.view(inner);
					params.push(format!("::rs::argument<{referent}, {view}> {name}"));
					let lower = self.lower(inner, "c_view_");
					let param = if view.ends_with('&') {
						view.clone()
					} else {
						format!("const {view} &")
					};
					if self.arena(inner) {
						throwing.push(args.len());
					}
					args.push(format!(
						"{d}::access::tagged<::{c}>({name}, [&]({param} c_view_) {{ return {lower}; }})"
					));
				} else {
					params.push(match m {
						Mutability::Mut => format!("const ::rs::ref_mut<{referent}> &{name}"),
						Mutability::Not => format!("::rs::ref<{referent}> {name}"),
					});
					args.push(self.carrier(c_ty, lent, *m, &format!("{d}::access::loan({name})")));
				}
				continue;
			}
			if matches!(c_ty, Ty::StaticStr | Ty::StaticBytes) {
				let kind = if *c_ty == Ty::StaticStr {
					"static_str"
				} else {
					"static_bytes"
				};
				params.push(format!("const ::rs::{kind} &{name}"));
				args.push(format!("{name}.raw()"));
				continue;
			}
			// Any future, such as a binding's `future`, moved in: of nothing, or of the
			// payload a function generic over its output passes through.
			if let Type::Future | Type::PayloadFuture(_) = param.ty {
				let f = format!("F{}", templates.len());
				params.push(format!("{f} {name}"));
				let new = format!("new {f}(::std::move({name}))");
				let wrap = match param.ty {
					Type::Future => format!("{d}::foreign_future"),
					_ => format!("{d}::payload_future"),
				};
				throwing.push(args.len());
				args.push(format!("{wrap}({new})"));
				owned.push((args.len() - 1, f.clone(), new, Some(wrap)));
				templates.push(format!("class {f}"));
				continue;
			}
			// A future of a value, moved in, whose ready poll's output crosses through the
			// setters a local class declares, as a parameter taken by value does.
			if let Type::ValueFuture(output) = &param.ty {
				let f = format!("F{}", templates.len());
				params.push(format!("{f} {name}"));
				let policy = format!("c_{}_", f.to_lowercase());
				prelude.push(self.output_policy(&policy, output));
				let new = format!("new {f}(::std::move({name}))");
				let wrap = format!(
					"{d}::value_future<::{}, {}, {}, {policy}>",
					Abi::output_future(&abi.output(output)),
					output.err.is_some(),
					output.ok == Type::Unit
				);
				throwing.push(args.len());
				args.push(format!("{wrap}({new})"));
				owned.push((args.len() - 1, f.clone(), new, Some(wrap)));
				templates.push(format!("class {f}"));
				continue;
			}
			// Any reader, lent for the call.
			if let Type::Ref(_, inner) = &param.ty
				&& **inner == Type::Reader
			{
				let f = format!("F{}", templates.len());
				params.push(format!("{f} &{name}"));
				args.push(format!("{d}::foreign_reader({name})"));
				templates.push(format!("class {f}"));
				continue;
			}
			if let (Type::Closure(closure_), Ty::Fn(c_lent, c_ret)) = (&param.ty, c_ty) {
				c_params.next().expect("a closure has its data");
				let f = format!("F{}", templates.len());
				params.push(format!("{f} &&{name}"));
				// Named by its type, not its parameter, so no renamed parameter takes the name.
				let trampoline = format!("c_{}_", f.to_lowercase());
				prelude.push(self.closure(&f, &trampoline, closure_, (c_lent, c_ret)));
				args.push(trampoline);
				match closure_.kept {
					// Moved or copied into a callable Rust owns, which it destroys through `free`.
					true => {
						c_params.next().expect("a kept closure has its free");
						let ty = format!("::std::decay_t<{f}>");
						let new = format!("new {ty}(::std::forward<{f}>({name}))");
						throwing.push(args.len());
						owned.push((args.len(), ty, new.clone(), None));
						args.push(new);
						args.push(format!(
							"[](void *data_) noexcept {{ delete static_cast<::std::decay_t<{f}> *>(data_); }}"
						));
					}
					false => args.push(format!(
						"const_cast<void *>(static_cast<const void *>(::std::addressof({name})))"
					)),
				}
				templates.push(format!("class {f}"));
				continue;
			}
			params.push(declare(&self.param(&param.ty), name));
			if Self::takes(&param.ty) {
				taken = true;
			} else if self.arena(&param.ty) {
				throwing.push(args.len());
			}
			args.push(self.arg(&param.ty, name));
		}
		// Arguments evaluate in no set order, so those that may throw run first, and the call
		// itself throws nothing: Rust's bytes are taken, and an allocation released to Rust,
		// only once nothing left before the call can throw and leak them.
		if taken || throwing.len() > 1 {
			for &i in &throwing {
				match owned.iter().find(|(k, ..)| *k == i) {
					Some((_, ty, new, wrap)) => {
						prelude.push(format!("::std::unique_ptr<{ty}> c_arg{i}_({new});"));
						args[i] = match wrap {
							Some(wrap) => format!("{wrap}(c_arg{i}_.release())"),
							None => format!("c_arg{i}_.release()"),
						};
					}
					None => {
						prelude.push(format!("auto c_arg{i}_ = {};", args[i]));
						args[i] = format!("c_arg{i}_");
					}
				}
			}
		}
		let outs: Vec<(String, Ty)> = c_params.filter(|(_, ty)| !abi::is_status(ty)).cloned().collect();
		// Each value passed for `&mut` takes what Rust wrote back, on every path, as does a
		// value's own `&mut self`, which Rust wrote back in place.
		let mut writes: Vec<String> = match (export.call.params.first(), free) {
			(Some((_, Ty::InOut(_))), false) => {
				let ty = record(abi, owner_c.as_deref().expect("a member method has its record"));
				vec![format!("*this = {};", self.lift(&ty, "c_self_"))]
			}
			// An enum's, whose methods are free functions taking it first.
			(Some((_, Ty::InOut(_))), true) => {
				let ty = enumeration(abi, owner_c.as_deref().expect("a free method has its enum"));
				vec![format!("self = {};", self.lift(&ty, "c_self_"))]
			}
			_ => Vec::new(),
		};
		writes.extend(
			(function.params.iter().zip(&names))
				.enumerate()
				.filter(|(n, (param, _))| loan(*n).is_none() && param.ty.written())
				.map(|(_, (param, name))| {
					let out = Abi::written(function, &abi::escape(&param.name));
					format!("{name} = {};", self.lift(param.ty.base(), &format!("c_{out}_")))
				}),
		);
		for (name, _) in &outs {
			args.push(format!("&c_{name}_"));
		}
		// A failed check aborts with its message, naming the call by its C++ name.
		// An enum's methods are free functions, which no class qualifies.
		let host = match (&owner_c, free) {
			(Some(c), false) => format!("{}::{member}", self.name(c)),
			_ => member.clone(),
		};
		if export.call.status().is_some() && abi::holds(function) {
			self.holders.insert(export.held.clone(), abi::holder(function, &host));
		}
		if export.call.status().is_some() {
			args.push(format!("{d}::check{{\"{host}\"}}.at()"));
		}
		let call = format!("::{}({})", export.call.name, args.join(", "));
		let mut body = prelude;
		// Rust may hand back the payload of any input it returns, so they hold one type.
		if function.ok == Type::Payload {
			for f in inputs.iter().skip(1) {
				body.insert(
					0,
					format!(
						"static_assert(::std::is_same_v<{d}::payload_t<{f}>, {}>, \"each input future produces one type, which Rust may hand back from any of them\");",
						self.payload
					),
				);
			}
		}
		if let Some(future) = &export.future {
			match function.ok == Type::Payload {
				// Tagged before the call, which may start work Rust cannot take back.
				true => {
					body.push(format!(
						"auto c_tagged_ = {d}::tag_call<{}, ::{}>();",
						self.payload, future.handle
					));
					body.push(format!("return {d}::access::wrap<{ret}>(c_tagged_.install({call}));"));
				}
				false => body.push(format!("return {d}::access::wrap<{ret}>({call});")),
			}
		} else {
			let (declared, ok, err) = self.outs(function, &outs, &ret, backs);
			body.extend(declared);
			match (&function.err, &function.ok) {
				(Some(_), _) if !writes.is_empty() => {
					body.push(format!("bool c_ok_ = {call};"));
					body.extend(writes);
					body.push(format!("if (c_ok_) {{\n\t\treturn {ok};\n\t}}"));
					body.push(format!("return {};", err.expect("an error lifts")));
				}
				(Some(_), _) => {
					body.push(format!("if ({call}) {{\n\t\treturn {ok};\n\t}}"));
					body.push(format!("return {};", err.expect("an error lifts")));
				}
				(None, Type::Tuple(_)) => {
					body.push(format!("{call};"));
					body.extend(writes);
					body.push(format!("return {ok};"));
				}
				(None, Type::Unit) => {
					body.push(format!("{call};"));
					body.extend(writes);
				}
				(None, _) => {
					body.push(format!("auto c_out_ = {call};"));
					body.extend(writes);
					body.push(format!("return {ok};"));
				}
			}
		}
		let mut qualifier = match (receiver, free) {
			(_, true) | (None, _) => String::new(),
			(Some(Receiver::Ref), _) => " const".to_string(),
			(Some(Receiver::Mut), _) => String::new(),
			(Some(Receiver::Owned), _) => match owner {
				Some(Ty::Handle { name, .. }) if !copy(abi, name) => " &&".to_string(),
				_ => " const".to_string(),
			},
		};
		let is_static = receiver.is_none() && !free;
		let class_name = owner_c.as_deref().map(|c| self.name(c));
		let scope = match (&class_name, free) {
			(Some(class), false) => format!("{class}::"),
			_ => String::new(),
		};
		let template = match templates.is_empty() {
			true => String::new(),
			false => format!("template <{}>\n", templates.join(", ")),
		};
		if let Some(referent) = proxy {
			self.payload = "T".to_owned();
			let signature = format!("{member}({}){qualifier}", params.join(", "));
			let body = body.join("\n\t");
			let method = if function.home.krate == self.krate {
				format!("{template}{ret} {signature} {{\n\t{body}\n}}")
			} else {
				let class = if receiver == Some(Receiver::Mut) {
					"ref_mut_proxy"
				} else {
					"ref_proxy"
				};
				self.proxies
					.entry(function.home.krate.clone())
					.or_default()
					.push(format!(
						"{template}inline {ret} {class}<{referent}>::{signature} {{\n\t{body}\n}}"
					));
				format!("{template}{ret} {signature};")
			};
			return (method, member);
		}
		// A proxy is a temporary copy of a loan. Only the owning receiver
		// bounds the lifetime of a result borrowed from it.
		if function
			.slots()
			.zip(backs)
			.any(|((_, lenders, _), back)| back.is_some() && lenders.contains(&ir::Arg::Receiver))
		{
			qualifier.push_str(" RUST2_FFI_LIFETIMEBOUND");
		}
		let mut text = doc::sections(&function.docs).body;
		for (param, name) in function.params.iter().zip(&names) {
			if let Type::Future = param.ty {
				text.push_str(&format!(
					"\n\nRust polls `{name}` from any thread until it is ready, and destroys it once done with it."
				));
			}
			if let Type::PayloadFuture(true) = param.ty {
				text.push_str(&format!(
					"\n\nRust polls `{name}` from any thread until it is ready, and destroys it once done with it. Its output, or the exception a poll threw, passes through Rust: rethrown by `get()`, `poll()`, or `co_await`, and passed to `then`'s error callback, which a `{name}` whose `poll` may throw needs."
				));
			}
			if let Type::ValueFuture(output) = &param.ty {
				let ns = &self.ns;
				let polled = match (&output.err, &output.ok) {
					(None, ok) => format!(
						"a value `{}` takes, which crosses as a parameter taken by value does",
						self.param(ok)
					),
					(Some(err), Type::Unit) => format!(
						"a `::{ns}::result` of `void` whose error `{}` takes, which crosses as a parameter taken by value does",
						self.param(err)
					),
					(Some(err), ok) => format!(
						"a `::{ns}::result` whose value `{}` takes and whose error `{}` takes, which cross as parameters taken by value do",
						self.param(ok),
						self.param(err)
					),
				};
				text.push_str(&format!(
					"\n\nRust polls `{name}` from any thread until it is ready, and destroys it once done with it. Its `poll` returns `std::nullopt` while pending, then {polled}; a throw aborts."
				));
			}
			if let Type::PayloadFuture(false) = param.ty {
				text.push_str(&format!(
					"\n\nRust polls `{name}` from any thread until it is ready, and destroys it once done with it, with its output, or the exception a poll threw, unseen."
				));
			}
			if let Type::Ref(_, inner) = &param.ty
				&& **inner == Type::Reader
			{
				text.push_str(&format!(
					"\n\nRust reads `{name}` only during the call, from any thread, one call at a time, through `read(uint8_t *, size_t)`, returning a `result` of how many bytes it read, at most the size it was given and none only at its end, and `seek(int64_t, std::ios_base::seekdir)`, returning one of the position from the start, or, from the start past `INT64_MAX`, `seek_start(uint64_t)`, which a reader without it fails. A failure's error is anything a `str_view` takes, which Rust raises as an `io::Error` of that message."
				));
			}
			if let Type::Closure(closure_) = &param.ty {
				let lent = &closure_.params;
				text.push_str(&match closure_.kept {
					true => format!(
						"\n\nRust keeps `{name}`, moved or copied, calls it from any thread, one call at a time, and destroys it once done with it, which may be before any call."
					),
					false => format!("\n\nRust calls `{name}` only during the call, from any thread."),
				});
				if closure_.err.is_some() {
					text.push_str(&format!(
						"\n`{name}` returns a `result`, or any type with its `operator bool`, `operator*`, and `error()`, such as `std::expected`, whose error is anything a `str_view` takes."
					));
				}
				if lent.iter().any(|p| matches!(p.base(), Type::Object(_))) {
					text.push_str(&format!(
						"\nAn object it lends lives only for that call of `{name}`: move none out of it."
					));
				}
			}
		}
		let text = self.function_docs(function, text);
		// Defined in the header of the crate it belongs to, which may follow its class's;
		// a free function's definition is its declaration, which carries its docs.
		if function.home.krate == self.krate {
			let docs = match scope.is_empty() {
				true => format!(
					"{}{template}{}",
					docs(&text, ""),
					prefixed(function.deprecated.as_deref())
				),
				false => template.clone(),
			};
			self.def(format!(
				"{docs}inline {ret} {scope}{member}({}){qualifier} {{\n\t{}\n}}\n",
				params.join(", "),
				body.join("\n\t")
			));
		}
		// An object's method is callable only before a move empties it, and one taking
		// `self` empties it.
		let prefix = match (is_static, free, owner) {
			(true, _, _) => "static ",
			(false, false, Some(Ty::Handle { .. })) if qualifier == " &&" => "RUST2_FFI_CONSUMES ",
			(false, false, Some(Ty::Handle { .. })) => "RUST2_FFI_CALLABLE ",
			_ => "",
		};
		let declaration = format!(
			"{}\t{}{}{prefix}{ret} {member}({}){qualifier};",
			docs(&text, "\t"),
			template.replace('\n', "\n\t"),
			prefixed(function.deprecated.as_deref()),
			params.join(", ")
		);
		self.payload = "T".to_string();
		(declaration, member)
	}

	/// The trampoline C calls for a closure parameter of type `f`, as the local `local`,
	/// which C declares as taking `c_lent` and returning `c_ret`: it lends each object as
	/// its class, and gives Rust what the closure returns, an error through its out.
	fn closure(&self, f: &str, local: &str, closure: &Closure, (c_lent, c_ret): (&[Ty], &Ty)) -> String {
		let d = self.d();
		let c_params: Vec<String> = std::iter::once("void *data_".to_string())
			.chain(
				c_lent
					.iter()
					.enumerate()
					.map(|(k, ty)| decl(self.abi, ty, &format!("p{k}_"))),
			)
			.collect();
		// A kept closure is Rust's own copy, and one lent for the call the caller's.
		let data = match closure.kept {
			true => format!("::std::decay_t<{f}>"),
			false => format!("::std::remove_reference_t<{f}>"),
		};
		let mut body = vec![format!("auto &f_ = *static_cast<{data} *>(data_);")];
		let mut args = Vec::new();
		for (k, (ty, c_ty)) in closure.params.iter().zip(c_lent).enumerate() {
			let p = format!("p{k}_");
			match (ty, c_ty) {
				(Type::Ref(..) | Type::Object(_), Ty::Handle { name: c, constant }) => {
					let object = match ty {
						Type::Ref(_, object) => object,
						_ => ty,
					};
					let constant = match constant {
						true => "const ",
						false => "",
					};
					body.push(format!(
						"{d}::lent<{}, {constant}::{c}> l{k}_({p});",
						self.owned(object)
					));
					args.push(match ty {
						Type::Ref(crate::ir::Mutability::Mut, _) => {
							format!("::{}::borrow<{}>(l{k}_.get())", self.ns, self.owned(object))
						}
						// A `Copy` object Rust copied for the call, which its class reads in place.
						_ => format!("::std::as_const(l{k}_.get())"),
					});
				}
				_ => args.push(self.lift_lent(ty, &p)),
			}
		}
		let call = format!("f_({})", args.join(", "));
		match (&closure.err, &closure.ok) {
			_ if let Some(output) = self.abi.closure_output(closure) => {
				let slot = format!("p{}_", closure.params.len());
				body.push(self.output_policy("output_", &output));
				if output.err.is_some() {
					body.push(format!("auto r_ = {call};"));
					body.push(format!(
						"if (r_) output_::set({slot}, ::std::move(*r_)); else output_::fail({slot}, ::std::move(r_.error()));"
					));
				} else {
					body.push(format!("output_::set({slot}, {call});"));
				}
			}
			(None, Type::Unit) => body.push(format!("{call};")),
			(None, ok) => {
				body.push(format!("auto r_ = {call};"));
				body.push(format!("return {};", self.returned(ok, "r_")));
			}
			(Some(_), ok) => {
				let err = format!("p{}_", c_lent.len() - 1);
				body.push(format!("auto r_ = {call};"));
				body.push(format!(
					"if (!r_) {{\n\t\t\t*{err} = {d}::copy_bytes<::rs::str_view>(r_.error());\n\t\t\treturn false;\n\t\t}}"
				));
				if *ok != Type::Unit {
					body.push(format!("*p{}_ = {};", closure.params.len(), self.returned(ok, "(*r_)")));
				}
				body.push("return true;".to_string());
			}
		}
		format!(
			"auto {local} = []({}) noexcept -> {} {{\n\t\t{}\n\t}};",
			c_params.join(", "),
			decl(self.abi, c_ret, ""),
			body.join("\n\t\t")
		)
	}

	/// The C value a closure returns Rust of the C++ value `e` of type `ty`, which Rust then
	/// owns: bytes as a buffer `<prefix>_buf_copy` made. `e` is named, so it may be read more
	/// than once.
	fn returned(&self, ty: &Type, e: &str) -> String {
		let d = self.d();
		match ty {
			ty if Abi::is_buf(ty) => format!("{d}::copy_bytes<{}>({e})", self.lent(ty)),
			Type::Option(inner) if Abi::is_buf(inner) => {
				format!("({e} ? {} : {d}::none())", self.returned(inner, &format!("*{e}")))
			}
			ty => self.lower(ty, e),
		}
	}

	/// The operations a future's type polls with.
	fn future(&mut self, function: &Function, owner: Option<&Ty>) {
		let abi = self.abi;
		let export = abi.export(function, owner);
		let Some(abi::Future { handle, poll, free, .. }) = &export.future else {
			return;
		};
		let name = self.name(handle);
		let output = self.output(function, &[]);
		let outs: Vec<(String, Ty)> = poll.params[2..]
			.iter()
			.filter(|(_, ty)| !abi::is_status(ty))
			.cloned()
			.collect();
		let (declared, ok, err) = self.outs(function, &outs, &output, &[]);
		let ok = match (&function.err, &function.ok) {
			(None, Type::Unit) => "out.emplace();".to_string(),
			// A payload of `void` emplaces nothing, which no argument expression can pass.
			(None, Type::Payload) => format!(
				"{}::unpack<{}>(c_out_, f->tag, [&](auto &&...v_) {{ out.emplace(::std::forward<decltype(v_)>(v_)...); }});",
				self.d(),
				self.payload
			),
			_ => format!("out.emplace({ok});"),
		};
		let payload = function.ok == Type::Payload;
		// A payload's future is Rust's beside the tag its payload is checked against.
		// A moved-from future's is null, which Rust's poll refuses.
		let f = if payload { "f ? f->f : nullptr" } else { "f" };
		let mut args = vec![f.to_string(), "w".to_string()];
		args.extend(outs.iter().map(|(name, _)| format!("&c_{name}_")));
		// A poll on another thread than a future's that is not `Send` aborts, as C++ throws
		// nothing.
		if poll.status().is_some() {
			args.push(self.status(&format!("{name}::poll"))[2..].to_string());
		}
		let mut cases = vec![format!("\t\tcase STD_POLL_READY:\n\t\t\t{ok}\n\t\t\tbreak;")];
		if let Some(err) = err {
			cases.push(format!(
				"\t\tcase STD_POLL_ERROR:\n\t\t\tout.emplace({err});\n\t\t\tbreak;"
			));
		}
		cases.push("\t\tdefault:\n\t\t\tbreak;".to_string());
		let declared: String = declared.iter().map(|d| format!("\t\t{d}\n")).collect();
		// Of the output its input future produces, whose exception a poll rethrows.
		let (template, throws, raw, freed) = match payload {
			true => (
				"template <class T, bool Throws>\n",
				"\tstatic constexpr bool throws = Throws;\n",
				format!("tagged<::{handle}>"),
				format!("if (f) {{\n\t\t\t::{}(f->f);\n\t\t\tf->release(f);\n\t\t}}", free.name),
			),
			false => ("", "", format!("::{handle}"), format!("::{}(f);", free.name)),
		};
		self.line(format!(
			"namespace detail {{\n\n{template}struct {name}_op : thread {{\n\tusing raw = {raw};\n\tusing output = {output};\n{throws}\n\tstatic void free(raw *f) noexcept {{\n\t\t{freed}\n\t}}\n\n\tstatic void poll(raw *f, c_waker w, slot<output> &out) {{\n{declared}\t\tswitch (::{}({})) {{\n{}\n\t\t}}\n\t}}\n}};\n\n}} // namespace detail\n",
			poll.name,
			args.join(", "),
			cases.join("\n")
		));
	}
}

/// The aliases `<prefix>/rt.hpp` declares in the namespace for std.h's types beyond those
/// `rust2/std.hpp` declares, each with its C name: a bound's, where a range uses it.
fn fixed_aliases(abi: &Abi<'_>) -> Vec<(String, String)> {
	match abi.ranges.values().any(|ty| matches!(ty, Type::Bound(_))) {
		true => vec![("bound".to_string(), rust2_c::abi::std_c("bound"))],
		false => Vec::new(),
	}
}

/// The names the runtime declares in the namespace, outside its `detail`, and `detail`.
fn runtime_names() -> impl Iterator<Item = &'static str> {
	let mut detail = false;
	let lines = rust2_c::header::STD_HPP.lines().filter(move |line| {
		match *line {
			"namespace detail {" => detail = true,
			"} // namespace detail" => detail = false,
			_ => {}
		}
		!detail
	});
	let names = lines.filter_map(|line| {
		let rest = ["class ", "struct ", "using "]
			.iter()
			.find_map(|kw| line.strip_prefix(kw))?;
		// Past the class's attributes, such as `[[nodiscard]]` and `RUST2_FFI_OWNER(T)`.
		let name = (rest.split(' ')).find(|word| !word.starts_with("[[") && !word.starts_with("RUST2_FFI_"))?;
		name.split(|c: char| !(c.is_ascii_alphanumeric() || c == '_')).next()
	});
	["detail", "values"].into_iter().chain(names)
}

/// The member `bare` a type's trait exports, in the class `class`, with `_` appended where
/// it is the class's name, which C++ would read as a constructor.
fn apart(bare: &str, class: &str) -> String {
	match bare == class {
		true => format!("{bare}_"),
		false => bare.to_string(),
	}
}

/// The C++ names of `rust`, the names of one scope, kept apart from each other and from those
/// `taken` holds or a header defines as a macro, by [`abi::named`]'s rule with C++'s
/// [`abi::stepped`]: a name escaping leaves as it is keeps it while `taken` lacks it, and every
/// other, escaped, steps in Rust's order of names. So a field `new_` stays `new_` beside
/// `new`, which becomes `new_2`, and no order of the source moves one.
fn named(rust: &[String], taken: impl Fn(&str) -> bool) -> Vec<String> {
	let rust: Vec<&str> = rust.iter().map(String::as_str).collect();
	let spelled = rust.iter().map(|name| abi::cpp_escape(name)).collect();
	let own = |rust: &str, name: &str| name == rust;
	abi::named(
		&rust,
		spelled,
		own,
		|_, name| taken(name) || abi::defined(name),
		abi::stepped,
	)
}

/// The C++ names of `fields`, a struct's with no other members: a data enum's payload's.
fn field_names(fields: &[crate::ir::Field]) -> Vec<String> {
	let rust: Vec<String> = fields.iter().map(|f| f.name.clone()).collect();
	named(&rust, |_| false)
}

/// The C++ name of the parameter `rust`, [`abi::stepped`] further while `taken` holds it, a header
/// defines it as a macro, or it is a name the header gives its own locals and members.
fn parameter(rust: &str, taken: impl Fn(&str) -> bool) -> String {
	let escaped = abi::cpp_escape(rust);
	let mut name = escaped.clone();
	let mut n = 0;
	while taken(&name) || generated(&name) || abi::defined(&name) {
		n += 1;
		name = abi::stepped(&escaped, n);
	}
	name
}

/// Whether the header names its own locals and members `name`: the arena `a_`, a handle's
/// `raw_`, a C value or a closure's trampoline `c_…_`, and a trampoline's or lambda's `f_`,
/// `data_`, `p0_`, `l0_`, `x0_`, or `c0_`.
fn generated(name: &str) -> bool {
	let Some(stem) = name.strip_suffix('_') else {
		return false;
	};
	let numbered = |prefix: char| {
		stem.strip_prefix(prefix)
			.is_some_and(|n| !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit()))
	};
	let c_value = stem.starts_with("c_") && !stem.ends_with('_');
	matches!(stem, "a" | "raw" | "f" | "data") || c_value || "xcpl".chars().any(numbered)
}

/// How many lists `ty` nests, which names the element of each list's lambda apart from
/// those of the lambdas around it.
fn lists(ty: &Type) -> usize {
	match ty {
		Type::List(_, inner) => 1 + lists(inner),
		Type::Option(inner) | Type::Box(inner) | Type::Ref(_, inner) => lists(inner),
		Type::Result(ok, err) => lists(ok).max(lists(err)),
		Type::Tuple(elements) => elements.iter().map(lists).max().unwrap_or(0),
		_ => 0,
	}
}

/// The enum named `c` in C.
fn enumeration(abi: &Abi<'_>, c: &str) -> Type {
	let i = abi.enum_named(c);
	Type::Enum(i.expect("a free method's owner is an enum"))
}

/// The record named `c` in C.
fn shared_ref_ty(abi: &Abi<'_>, lent: &abi::Lent) -> Ty {
	let name = match lent {
		abi::Lent::Object(i) => abi.object(*i),
		abi::Lent::Value(ty) => abi.value_stem(ty),
		abi::Lent::Str => return Ty::StrRef,
		abi::Lent::Bytes => return Ty::BytesRef,
	};
	Ty::Ref(abi::join(&name, "ref"))
}

fn record(abi: &Abi<'_>, c: &str) -> Type {
	let i = abi.record_named(c);
	Type::Record(i.expect("a member method's value is a record"))
}

/// Whether passing `ty` moves a handle out of a `Vec`, `Option`, or tuple, as a handle
/// taken by value is.
fn moves(abi: &Abi<'_>, ty: &Type) -> bool {
	match ty {
		Type::Object(i) => !abi.api.objects[*i].copy,
		Type::Option(inner) | Type::Box(inner) | Type::List(_, inner) => moves(abi, inner),
		Type::Result(ok, err) => moves(abi, ok) || moves(abi, err),
		Type::Tuple(elements) => elements.iter().any(|e| moves(abi, e)),
		// An `Arc`'s handle is lent.
		_ => false,
	}
}

/// Whether `ty` is a `HashMap` or `HashSet` that crosses as a `std::unordered_map` or
/// `std::unordered_set`: of a key whose `==` and `std::hash` agree with Rust's `Eq`, as a
/// `str`'s, of its bytes, do for a `String`. The C ABI passes its pairs or items as a list.
fn hashed(ty: &Type) -> bool {
	matches!(ty, Type::List(c, inner) if rust2_c::abi::native_key(c, inner, true).is_some())
}

/// Whether `ty` is a `[T; N]` of any `T` but `u8`, a `std::array` in C++.
fn is_array(ty: &Type) -> bool {
	matches!(ty, Type::List(Collection::Array(_), _))
}

/// Whether the object named `c` in C is `Copy`.
fn copy(abi: &Abi<'_>, c: &str) -> bool {
	(abi.types_named(c).iter()).any(|ty| matches!(ty, Type::Object(i) if abi.api.objects[*i].copy))
}

/// The runtime's types of a buffer: what owns it, lends it, and passes it to a call.
struct Buffer {
	owned: &'static str,
	view: &'static str,
	input: &'static str,
}

/// Those of the buffer `ty`: text and paths are checked as they are made, and bytes are any.
fn buffer(ty: &Type) -> Buffer {
	match ty.base() {
		Type::Str | Type::String => Buffer {
			owned: "str",
			view: "str_view",
			input: "str_input",
		},
		Type::Path | Type::PathBuf => Buffer {
			owned: "path",
			view: "path_view",
			input: "path_input",
		},
		Type::Slice | Type::Vec | Type::Bytes => Buffer {
			owned: "buf",
			view: "view",
			input: "input",
		},
		ty => unreachable!("{ty:?} is no buffer"),
	}
}

/// A parameter of C++ type `ty` named `name`.
fn declare(ty: &str, name: &str) -> String {
	match ty.ends_with('&') || ty.ends_with('*') {
		true => format!("{ty}{name}"),
		false => format!("{ty} {name}"),
	}
}

/// A field's initializer, so a default-constructed struct holds no garbage: none for a
/// type with no default constructor.
fn init(ty: &Type) -> &'static str {
	match ty {
		Type::Object(_) | Type::Enum(_) | Type::Record(_) | Type::Arc(_) => "",
		Type::Result(..) | Type::NonZero(_) | Type::NonZeroU128 | Type::NonZeroI128 => "",
		Type::Box(inner) | Type::List(Collection::Array(_), inner) => init(inner),
		Type::Tuple(elements) if elements.iter().any(|e| init(e).is_empty()) => "",
		_ => "{}",
	}
}

/// `header` with no warning of a use of a deprecated item between its include guard's
/// lines: the generated code's own uses, which a consumer's are not.
fn quiet(header: &str) -> String {
	const PUSH: &str = "#if defined(__GNUC__) || defined(__clang__)\n#pragma GCC diagnostic push\n#pragma GCC diagnostic ignored \"-Wdeprecated-declarations\"\n#elif defined(_MSC_VER)\n#pragma warning(push)\n#pragma warning(disable : 4996)\n#endif\n";
	const POP: &str = "#if defined(__GNUC__) || defined(__clang__)\n#pragma GCC diagnostic pop\n#elif defined(_MSC_VER)\n#pragma warning(pop)\n#endif\n";
	let (Some(start), Some(end)) = (header.find("\n#define "), header.rfind("\n#endif")) else {
		return header.to_string();
	};
	let start = start + header[start + 1..].find('\n').map_or(0, |n| n + 1) + 1;
	format!(
		"{}{PUSH}{}{POP}{}",
		&header[..start],
		&header[start..end + 1],
		&header[end + 1..]
	)
}

/// `[[deprecated]]` with `deprecated`'s note, where it has one.
fn attribute(deprecated: Option<&str>) -> String {
	match deprecated {
		Some("") => "[[deprecated]]".to_string(),
		Some(note) => format!("[[deprecated({})]]", cpp_string(note)),
		None => String::new(),
	}
}

/// A C++ string literal of `text`, its control characters in octal, which ends after
/// three digits where a hex escape would take the next character as its own.
fn cpp_string(text: &str) -> String {
	let mut out = String::from("\"");
	for c in text.chars() {
		match c {
			'"' | '\\' => {
				out.push('\\');
				out.push(c);
			}
			'\n' => out.push_str("\\n"),
			'\t' => out.push_str("\\t"),
			c if c.is_ascii_control() => out.push_str(&format!("\\{:03o}", c as u32)),
			c => out.push(c),
		}
	}
	out.push('"');
	out
}

/// [`attribute`] before a declaration, which a space then follows.
fn prefixed(deprecated: Option<&str>) -> String {
	match deprecated {
		Some(_) => format!("{} ", attribute(deprecated)),
		None => String::new(),
	}
}

/// [`attribute`] after a class's or alias's key word or name, which a space then precedes.
fn suffixed(deprecated: Option<&str>) -> String {
	match deprecated {
		Some(_) => format!(" {}", attribute(deprecated)),
		None => String::new(),
	}
}

/// C++ comments holding `docs`, each line indented by `indent`, or nothing for none. A line
/// ending in a backslash, as a string continued in clap's examples does, would continue a
/// `///` comment onto the next line, so such docs are a block comment instead.
fn docs(docs: &str, indent: &str) -> String {
	if docs.lines().any(|line| line.ends_with('\\')) {
		let docs = docs.replace("*/", "* /").replace("/*", "/ *");
		let body: String = (docs.lines())
			.map(|line| match line.is_empty() {
				true => format!("{indent} *\n"),
				false => format!("{indent} * {line}\n"),
			})
			.collect();
		return format!("{indent}/**\n{body}{indent} */\n");
	}
	docs.lines()
		.map(|line| match line.is_empty() {
			true => format!("{indent}///\n"),
			false => format!("{indent}/// {line}\n"),
		})
		.collect()
}

fn cpp_int(int: Int) -> &'static str {
	match int {
		Int::U8 => "::std::uint8_t",
		Int::U16 => "::std::uint16_t",
		Int::U32 => "::std::uint32_t",
		Int::U64 => "::std::uint64_t",
		Int::Usize => "::std::size_t",
		Int::I8 => "::std::int8_t",
		Int::I16 => "::std::int16_t",
		Int::I32 => "::std::int32_t",
		Int::I64 => "::std::int64_t",
		Int::Isize => "::std::ptrdiff_t",
	}
}

/// Whether C++ reserves `name` for the implementation in every scope: one holding `__`, or
/// starting with `_` and a capital.
#[cfg(test)]
fn reserved(name: &str) -> bool {
	name.contains("__") || abi::reserved(name)
}

#[cfg(test)]
mod test;
